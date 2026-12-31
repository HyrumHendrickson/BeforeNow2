//! Which screen is up, and what leads where.

use crate::room::Room;
use crate::settings::Settings;
use art::{palette as pal, Art};
use macroquad::prelude::*;
use sim::{foe::Breed, Event, Find, Input, Journey};
use stage::{keys, load_links, shelf, Book, Nav, Pad, Picker, Screen, Ui};
use world::{End, Level, Links};

mod camp;
mod hud;
mod journeys;
mod menus;

enum Mode {
    Title,
    Settings {
        paused: bool,
    },
    /// The journeys kept, what to do with one, and whether to lose it.
    Journeys,
    Journey(usize),
    Delete(usize),
    Playing,
    Paused,
    /// Sitting by a fire with the pack open, choosing what to carry.
    Camp,
    /// Listening to a ghost, and how far they have got.
    Talk(usize),
}

pub struct App {
    art: Art,
    screen: Screen,
    ui: Ui,
    pad: Pad,
    set: Settings,
    room: Room,
    books: Vec<Book>,
    links: Links,
    picker: Picker,
    mode: Mode,
    /// Which journey is being played. A level given by name keeps none.
    slot: Option<usize>,
    /// The current row of whichever list is up.
    row: usize,
    /// Darkness left over from changing screens, 1 to 0.
    fade: f32,
    walked: f32,
    /// A line of news, and the seconds it has left.
    news: (String, f32),
    pub quit: bool,
}

impl App {
    /// Starts at the title, or straight in a level if given one.
    pub fn new(given: Option<(String, Level)>) -> App {
        let art = Art::paint();
        let (mut screen, set, books) = (Screen::new(&art), Settings::load(), shelf());
        let mode = if given.is_some() { Mode::Playing } else { Mode::Title };
        let first = given.or_else(|| books.iter().find_map(|b| Some((b.room().to_string(), b.level.clone().ok()?))));
        let (name, lv) = first.unwrap_or_else(|| ("nowhere".into(), Level::new("nowhere", 60, 30)));
        let (links, news) = load_links().map_or_else(|e| (Links::default(), (e, 8.0)), |l| (l, (String::new(), 0.0)));
        let journey = Journey::begin(&lv, &name);
        let room = Room::open(lv, journey, &links, &mut screen);
        if set.fullscreen {
            set_fullscreen(true);
        }
        let picker = Picker::new(vec![]);
        App {
            art,
            screen,
            ui: Ui::new(),
            pad: Pad::default(),
            set,
            room,
            books,
            links,
            news,
            picker,
            mode,
            slot: None,
            row: 0,
            fade: 1.0,
            walked: 0.0,
            quit: false,
        }
    }

    /// Changes screen. The press that caused it is spent, so the new screen
    /// cannot take it as its own and, say, close again at once.
    fn go(&mut self, mode: Mode) {
        self.ui.nav = Nav::default();
        self.mode = mode;
        self.row = 0;
        self.fade = 0.7;
    }

    pub fn frame(&mut self) {
        self.ui.listen();
        let dt = get_frame_time();
        let fingers = self.pad.read();
        if let Mode::Playing = self.mode {
            self.play(fingers, dt);
        }
        let stroll = matches!(
            self.mode,
            Mode::Title | Mode::Journeys | Mode::Journey(_) | Mode::Delete(_) | Mode::Settings { paused: false }
        )
        .then(|| get_time() as f32 + 3.0);
        self.room.draw(&self.art, &mut self.screen, &self.set, stroll);
        match self.mode {
            Mode::Title => self.title(),
            Mode::Settings { paused } => self.settings(paused),
            Mode::Journeys => self.journeys(),
            Mode::Journey(slot) => self.journey(slot),
            Mode::Delete(slot) => self.delete(slot),
            Mode::Playing => {
                let j = &self.room.play.journey;
                let extra =
                    [j.hero.powers.has(world::Power::Dash), j.hands() > 1, j.chant[0].is_some(), j.chant[1].is_some()];
                self.pad.draw(&self.ui, extra);
                self.hud();
                self.rival();
                self.prompt();
                self.hint();
                self.tell(dt);
            }
            Mode::Paused => self.pause(),
            Mode::Camp => self.camp(),
            Mode::Talk(line) => self.talk(line),
        }
        Ui::shade(self.fade);
        self.fade = (self.fade - dt * 3.0).max(0.0);
    }

    fn play(&mut self, fingers: Input, dt: f32) {
        if self.ui.nav.pause || self.pad.paused() {
            return self.go(Mode::Paused);
        }
        let k = keys();
        let input = Input {
            axis: (k.axis + fingers.axis).clamp(-1.0, 1.0),
            jump: k.jump || fingers.jump,
            down: k.down || fingers.down,
            act: k.act || fingers.act,
            act2: k.act2 || fingers.act2,
            cast: k.cast || fingers.cast,
            cast2: k.cast2 || fingers.cast2,
            guard: false,
            talk: k.talk || fingers.talk,
            dash: k.dash || fingers.dash,
        };
        self.room.play.calm = self.set.calm;
        for event in self.room.play.update(&self.room.lv, input, dt) {
            self.answer(event);
        }
        self.walked += if self.room.play.journey.hero.vx != 0.0 { dt } else { 0.0 };
    }

    fn answer(&mut self, event: Event) {
        match event {
            Event::Well(letter) => self.pass(letter),
            Event::Fall => {
                self.wake();
                self.say("You wake beside the last fire you sat by.");
            }
            Event::Hurt => self.fade = 0.45,
            Event::Struck | Event::Seized | Event::Smothered => {}
            Event::Roused(breed) => self.say(match breed {
                Breed::Leviathan => "The water goes flat. Then it stands up.",
                Breed::Elder => "Every bird in the valley goes up at once.",
                _ => "The stone draws breath.",
            }),
            Event::Learned(spell) => {
                let ready = if self.room.play.journey.chant.contains(&Some(spell)) {
                    ""
                } else {
                    " Make it ready when you next sit by a fire."
                };
                self.say(&format!("{}{ready}", camp::lesson(spell)));
                self.news.1 = 10.0;
                self.keep();
            }
            Event::Unable(spell) => self.say(camp::lacking(spell)),
            Event::Unlocked => {
                self.say("The lock turns. It will stay open now.");
                self.keep();
            }
            Event::Door(letter) => self.pass(letter),
            Event::Rest => self.keep(),
            Event::Pack => {
                self.go(Mode::Camp);
                self.row = self.room.play.journey.held[0].map_or(0, |i| i as usize);
            }
            Event::Speak => self.go(Mode::Talk(0)),
            Event::CandleLit => self.say("The candle is lit. Any harm will put it out."),
            Event::FireLit => {
                self.say("The fire is lit. Sit by it, and this is where you will wake.");
                self.keep();
            }
            Event::Found(Find::Life) => {
                self.say("Rowan berries, which keep harm away. You have one more heart, and every one is whole.");
                self.news.1 = 7.0;
                self.keep();
            }
            Event::Found(Find::Item(item)) => {
                let packed = if self.room.play.journey.holds(item) { "" } else { " It is in your pack." };
                self.say(&format!("{}{packed}", camp::found(item)));
                self.news.1 = 7.0;
                self.keep();
            }
            Event::GhostTaken(power) => {
                self.say(camp::gift(power));
                self.news.1 = 8.0;
                self.keep();
            }
            Event::GhostRises => self.say("Something stirs in the grave."),
        }
    }

    fn pass(&mut self, letter: char) {
        let here = End::new(&self.room.play.journey.room, letter);
        match self.links.beyond(&here).cloned() {
            Some(End { room, way }) => self.move_to(&room, |j, lv| j.enter(lv, &room, way)),
            None => self.say("This leads nowhere yet."),
        }
    }

    fn wake(&mut self) {
        let rest = self.room.play.journey.rest.clone();
        self.move_to(&rest, |j, lv| j.wake(lv));
    }

    fn move_to(&mut self, room: &str, arrive: impl Fn(&mut Journey, &Level)) {
        match self.books.iter().find(|b| b.room() == room).map(|b| b.level.clone()) {
            Some(Ok(lv)) => {
                self.room.travel(lv, &self.links, &mut self.screen, arrive);
                self.fade = 1.0;
            }
            _ => self.say(&format!("The room `{room}` cannot be found.")),
        }
    }

    fn say(&mut self, text: &str) {
        self.news = (text.into(), 4.5);
    }

    /// Back to playing, with every key let go.
    fn resume(&mut self) {
        self.room.play.journey.settle();
        self.go(Mode::Playing);
    }

    /// Steps into the game with a journey, new or taken up again.
    fn set_out(&mut self, lv: Level, journey: Journey) {
        self.room = Room::open(lv, journey, &self.links, &mut self.screen);
        self.walked = 0.0;
        self.go(Mode::Playing);
    }

    /// The controls, until the player has found their feet.
    fn hint(&self) {
        let text =
            "arrows to walk    space to jump    X to use what you hold    E to talk, light and rest    esc to pause";
        let (u, a) = (Ui::unit(), (2.0 - self.walked).clamp(0.0, 1.0));
        let size = (15.0 * u).min(screen_width() / 32.0);
        if self.set.hints && self.room.play.journey.rival().is_none() && a > 0.0 && screen_width() > 560.0 {
            let tint = |c| art::color::fade(c, (a * 255.0) as u8);
            self.ui.centred(text, screen_width() / 2.0, screen_height() - 10.0 * u, size, tint(pal::LIGHT));
        }
    }
}
