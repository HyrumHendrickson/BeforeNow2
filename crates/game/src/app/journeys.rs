//! Three journeys can be kept side by side. Each is written down whenever a
//! fire is lit or rested by, and whenever a ghost is taken in.

use super::{App, Mode};
use macroquad::prelude::*;
use sim::{Journey, Saved};
use stage::{load_links, shelf, store, Card, Pick, Picker, Ui};
use world::{Level, Power};

const SLOTS: usize = 3;

fn file(slot: usize) -> String {
    format!("journey-{}.txt", slot + 1)
}

/// What was kept there, if anything.
fn read(slot: usize) -> Option<Result<Saved, String>> {
    store::read(&file(slot)).map(|text| Saved::parse(&text))
}

/// "5 hearts, 2 ghosts, 12 min"
fn sum_up(s: &Saved) -> String {
    let ghosts = match Power::ALL.into_iter().filter(|&p| s.powers.has(p)).count() {
        0 => String::new(),
        1 => ", 1 ghost".into(),
        n => format!(", {n} ghosts"),
    };
    let minutes = (s.time / 60.0) as u32;
    let time = if minutes < 60 { format!("{minutes} min") } else { format!("{} h {} min", minutes / 60, minutes % 60) };
    format!("{} hearts{ghosts}, {time}", s.life)
}

impl App {
    fn level(&self, room: &str) -> Option<Level> {
        self.books.iter().find(|b| b.room() == room)?.level.clone().ok()
    }

    /// Looks at the folder afresh, so new levels appear without a restart.
    pub(super) fn choose_journey(&mut self) {
        self.books = shelf();
        match load_links() {
            Ok(links) => self.links = links,
            Err(e) => self.say(&e),
        }
        self.picker = Picker::new((0..SLOTS).map(|slot| self.card(slot)).collect());
        self.go(Mode::Journeys);
    }

    fn card(&self, slot: usize) -> Card {
        let broken = |note: String| Card {
            title: format!("journey {}", slot + 1),
            note,
            view: None,
            broken: true,
            delete: true,
        };
        match read(slot) {
            None => {
                Card { title: "a new journey".into(), note: String::new(), view: None, broken: false, delete: false }
            }
            Some(Err(e)) => broken(e),
            Some(Ok(saved)) => match self.level(&saved.rest) {
                Some(lv) => Card::resting(&self.art, &lv, lv.name.clone(), sum_up(&saved)),
                None => broken(format!("the room `{}` cannot be found", saved.rest)),
            },
        }
    }

    pub(super) fn journeys(&mut self) {
        Ui::shade(0.55);
        match self.picker.show(&self.ui, "whose journey?", Some("back")) {
            Some(Pick::Back) => self.go(Mode::Title),
            Some(Pick::Delete(slot)) => self.go(Mode::Delete(slot)),
            Some(Pick::Card(slot)) if read(slot).is_some() => self.go(Mode::Journey(slot)),
            Some(Pick::Card(slot)) => self.begin(slot),
            None => {}
        }
    }

    /// Every new journey starts in the first room there is.
    fn begin(&mut self, slot: usize) {
        let first = self.books.iter().find_map(|b| Some((b.room().to_string(), b.level.clone().ok()?)));
        if let Some((room, lv)) = first {
            let journey = Journey::begin(&lv, &room);
            self.slot = Some(slot);
            self.set_out(lv, journey);
            self.keep();
        }
    }

    pub(super) fn journey(&mut self, slot: usize) {
        let broken = self.picker.cards.get(slot).is_none_or(|c| c.broken);
        let first = if broken { "this one cannot be opened" } else { "carry on" };
        let items = [first, "delete", "back"].map(String::from);
        match self.menu(&format!("journey {}", slot + 1), &items) {
            Some((0, _)) => self.take_up(slot),
            Some((1, _)) => self.go(Mode::Delete(slot)),
            Some(_) => self.go(Mode::Journeys),
            None if self.ui.nav.back => self.go(Mode::Journeys),
            None => {}
        }
    }

    fn take_up(&mut self, slot: usize) {
        let kept = read(slot).and_then(Result::ok);
        if let Some((lv, saved)) = kept.and_then(|s| Some((self.level(&s.rest)?, s))) {
            let journey = saved.resume(&lv);
            self.slot = Some(slot);
            self.set_out(lv, journey);
        }
    }

    pub(super) fn delete(&mut self, slot: usize) {
        let items = ["keep it", "delete it for good"].map(String::from);
        match self.menu(&format!("delete journey {}?", slot + 1), &items) {
            Some((1, _)) => {
                let gone = store::remove(&file(slot));
                self.choose_journey();
                if let Err(e) = gone {
                    self.say(&format!("It could not be deleted: {e}"));
                }
            }
            Some(_) => self.go(Mode::Journeys),
            None if self.ui.nav.back => self.go(Mode::Journeys),
            None => {}
        }
    }

    /// Writes the journey down.
    pub(super) fn keep(&mut self) {
        let Some(slot) = self.slot else { return };
        if let Err(e) = store::write(&file(slot), &Saved::of(&self.room.play.journey).to_text()) {
            self.say(&format!("This journey was not kept: {e}"));
        }
    }
}
