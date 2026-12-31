//! Two places where time waits: beside a fire, and before a ghost.

use super::{App, Mode};
use art::{palette as pal, SPELLS};
use macroquad::prelude::*;
use stage::{color, Ui};
use world::{Item, Power, Spell};

/// What each item is for, in as few words as will do.
fn purpose(i: Item) -> &'static str {
    match i {
        Item::Pipes => "wake ghosts",
        Item::Candle => "carry fire",
        Item::Sword => "swing it",
        Item::Shield => "hold it up",
        Item::Boomerang => "throw it",
        Item::Key => "open doors",
        Item::Relic => "slowly mend",
    }
}

/// What is said when something is found.
pub(super) fn found(i: Item) -> &'static str {
    match i {
        Item::Pipes => "Pipes, worn smooth by other hands. Play them by a grave with X.",
        Item::Candle => "A candle. Light it at a fire that burns, and carry the flame to one that does not.",
        Item::Sword => "A sword. X swings it.",
        Item::Shield => "A shield. Hold X, and nothing ahead of you can do you harm.",
        Item::Boomerang => "A boomerang. X throws it, and it brings back what it finds.",
        Item::Key => "An iron key. Hold it at the door of a house, and press X.",
        Item::Relic => "A holy relic, warm to the touch. For as long as you hold it, your hearts mend one by one.",
    }
}

/// What an incantation does, and what it takes.
fn effect(s: Spell) -> &'static str {
    match s {
        Spell::Fireball => "spends a lit candle",
        Spell::Heartfire => "costs one heart",
        Spell::Ripening => "works by itself",
    }
}

/// What is said when one is learned.
pub(super) fn lesson(s: Spell) -> &'static str {
    match s {
        Spell::Fireball => {
            "You have the troll's word for the sun. With a lit candle in hand, Q throws its whole flame."
        }
        Spell::Heartfire => "You have learned what the deep burns. With a candle in hand, Q lights it, for one heart.",
        Spell::Ripening => {
            "You have the tree's long patience. While this is ready, each cut of your sword ripens a lost heart, berry by berry."
        }
    }
}

/// Why one cannot be said.
pub(super) fn lacking(s: Spell) -> &'static str {
    match s {
        Spell::Fireball => "The word wants a lit candle in your hand.",
        Spell::Heartfire => "The word wants an unlit candle in your hand, and more than your last heart.",
        Spell::Ripening => "This one is never said. Keep it ready, and let your sword do the asking.",
    }
}

/// PLACEHOLDER WORDS. Who they are and what they say is still to be written.
fn ghost(p: Power) -> (&'static str, [&'static str; 3], &'static str) {
    match p {
        Power::Dash => (
            "The Runner",
            [
                "[placeholder] You have old breath in you, piper. I had forgotten the sound.",
                "[placeholder] I ran messages between the hills, before there were roads to carry them.",
                "[placeholder] I am tired of lying still. Take me in, if you like, and I will run again.",
            ],
            "The Runner runs with you now. Press C to dash.",
        ),
        Power::Leap => (
            "The Drifter",
            [
                "[placeholder] Hush. You will wake the water.",
                "[placeholder] I stood in this fen until it learned to hold me up. Air is no different.",
                "[placeholder] Will you carry me? I should like to see over the trees.",
            ],
            "The Drifter is with you now. Jump again in the air.",
        ),
        Power::Cling => (
            "The Climber",
            [
                "[placeholder] Hah! Somebody climbed all this way to play a tune at me.",
                "[placeholder] I herded on these walls for sixty winters and fell only once.",
                "[placeholder] Take my grip. It is no use to me down here.",
            ],
            "The Climber climbs with you now. Press towards a wall to hold it, and jump to spring away.",
        ),
        Power::Swim => (
            "The Diver",
            [
                "[placeholder] Is that music? It sounds different up here, where it is dry.",
                "[placeholder] The water took me, and then it kept me, and then it taught me.",
                "[placeholder] Take what I learned. It would be a pity to learn it twice.",
            ],
            "The Diver swims with you now. Hold jump to rise, and down to dive.",
        ),
        Power::Carry => (
            "The Porter",
            [
                "[placeholder] Mind the step. There is a step. There was a step.",
                "[placeholder] Forty years I went up this hill, and never once with a hand free.",
                "[placeholder] You look like someone with too much to carry. Shall I take the other end?",
            ],
            "The Porter walks with you now. Hold two things at once: X uses one, and V the other.",
        ),
        Power::Chant => (
            "The Cantor",
            [
                "[placeholder] Hold that note. There. They built this roof for that note.",
                "[placeholder] I kept two hundred songs in my head, and room for the prayers besides.",
                "[placeholder] It is a large head to leave empty. Would you have it?",
            ],
            "The Cantor sings with you now. Keep two incantations ready: Q says one, and R the other.",
        ),
    }
}

/// What is said once a ghost has come in.
pub(super) fn gift(p: Power) -> &'static str {
    ghost(p).2
}

/// One thing that can be chosen: its sign, its name, a note, and whether the
/// player has it, and has it ready.
struct Choice {
    sign: usize,
    name: &'static str,
    note: String,
    have: bool,
    ready: bool,
}

impl App {
    fn items(&self) -> Vec<Choice> {
        let j = &self.room.play.journey;
        let note = |i: Item| match j.held.iter().position(|&h| h == Some(i)) {
            Some(slot) if j.hands() > 1 => format!("in hand: {}", ["X", "V"][slot]),
            Some(_) => "in hand".into(),
            None => purpose(i).into(),
        };
        let choice =
            |i| Choice { sign: i as usize, name: Item::name(i), note: note(i), have: j.pack.has(i), ready: j.holds(i) };
        Item::ALL.map(choice).into()
    }

    fn spells(&self) -> Vec<Choice> {
        let j = &self.room.play.journey;
        let note = |s: Spell| match j.chant.iter().position(|&c| c == Some(s)) {
            Some(slot) if j.slots() > 1 => format!("ready: {}", ["Q", "R"][slot]),
            Some(_) => "ready: Q".into(),
            None => effect(s).into(),
        };
        let choice = |s| Choice {
            sign: SPELLS + s as usize,
            name: Spell::name(s),
            note: note(s),
            have: j.known.has(s),
            ready: j.chant.contains(&Some(s)),
        };
        Spell::ALL.map(choice).into()
    }

    /// The pack: a place for everything there is to find, what is in hand, and
    /// under it whatever incantations have been learned.
    pub(super) fn camp(&mut self) {
        Ui::shade(0.45);
        let (items, spells) = (self.items(), self.spells());
        let learned = spells.iter().any(|s| s.have);
        let (n, rows) = (items.len(), if learned { 2.0 } else { 1.0 });
        // As large as fits, however narrow the window.
        let u = Ui::unit().min(screen_width() / (n as f32 * 68.0 + 30.0));
        let (x, y) = (screen_width() / 2.0, screen_height() / 2.0);
        let (w, h) = (n as f32 * 68.0 * u + 12.0 * u, (58.0 + rows * 98.0) * u);
        let plate = Rect::new(x - w / 2.0, y - h / 2.0, w, h);
        Ui::plate(x, plate.y, w, h);
        self.ui.centred("your pack", x, plate.y + 24.0 * u, 26.0 * u, pal::LIGHT);
        // Rows are counted through: first everything carried, then the rest.
        let all = if learned { n + spells.len() } else { n };
        let nav = &self.ui.nav;
        let below = self.row >= n;
        self.row = match nav.dy {
            1 if learned && !below => n,
            -1 if below => 0,
            _ => (self.row as i32 + nav.dx).rem_euclid(all as i32) as usize,
        };
        let mut chosen = self.ui.nav.choose.then_some(self.row);
        for (i, c) in items.iter().chain(spells.iter().filter(|_| learned)).enumerate() {
            let (col, count, down) = if i < n { (i, n, 34.0) } else { (i - n, spells.len(), 132.0) };
            let left = x - count as f32 * 34.0 * u + col as f32 * 68.0 * u;
            let r = Rect::new(left, plate.y + down * u, 66.0 * u, 92.0 * u);
            if r.contains(self.ui.nav.mouse) && (self.ui.nav.moved || self.ui.nav.click) {
                self.row = i;
                chosen = if self.ui.nav.click { Some(i) } else { chosen };
            }
            self.choice(c, r, self.row == i, u);
        }
        let j = &self.room.play.journey;
        let hint = match (j.pack.iter().next().is_some() || learned, j.hands() > 1) {
            (false, _) => "Empty, so far. There are things out there to be found.",
            (true, false) => "Choose what to carry. Esc when done.",
            (true, true) => "Choose two. The newest goes to X. Esc when done.",
        };
        self.ui.centred(hint, x, plate.y + h - 10.0 * u, 15.0 * u, pal::ROCK[4]);
        let away = self.ui.nav.click && !plate.contains(self.ui.nav.mouse);
        let have = |i: &usize| items.iter().chain(&spells).nth(*i).is_some_and(|c| c.have);
        if let Some(i) = chosen.filter(have) {
            let j = &mut self.room.play.journey;
            match i.checked_sub(n) {
                Some(s) => j.ready(Spell::ALL[s]),
                None => j.take(Item::ALL[i]),
            }
            let done = !learned && j.hands() < 2;
            self.keep();
            // With one hand and nothing else to choose, that was all.
            if done {
                self.resume();
            }
        } else if self.ui.nav.back || away {
            self.resume();
        }
    }

    fn choice(&self, c: &Choice, r: Rect, on: bool, u: f32) {
        let mid = r.x + r.w / 2.0;
        draw_rectangle(r.x, r.y, r.w, r.h, color(if on { pal::EARTH[1] } else { pal::EARTH[0] }));
        if on {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0 * u, color(pal::GOLD[1]));
        }
        if !c.have {
            self.ui.centred("?", mid, r.y + 44.0 * u, 34.0 * u, pal::EARTH[2]);
            self.ui.centred("not found", mid, r.y + 80.0 * u, 13.0 * u, pal::EARTH[3]);
            return;
        }
        self.icon(c.sign, mid - 24.0 * u, r.y + 5.0 * u, 2.0 * u, 1.0);
        self.ui.centred(c.name, mid, r.y + 66.0 * u, 16.0 * u, if on { pal::GOLD[2] } else { pal::LIGHT });
        // Notes are kept inside their box, however long.
        let size = (13.0 * u).min(13.0 * u * (r.w - 4.0 * u) / self.ui.width(&c.note, 13.0 * u).max(1.0));
        self.ui.centred(&c.note, mid, r.y + 82.0 * u, size, if c.ready { pal::GRASS[4] } else { pal::ROCK[4] });
    }

    /// The ghost speaks a line at a time; then there is a choice to make.
    pub(super) fn talk(&mut self, line: usize) {
        let Some((name, words, _)) = self.room.play.journey.ghost.map(|g| ghost(g.power)) else { return self.resume() };
        let (u, x) = (Ui::unit(), screen_width() / 2.0);
        let (w, h) = ((screen_width() - 28.0 * u).min(430.0 * u), 104.0 * u);
        let top = screen_height() - h - 16.0 * u;
        Ui::plate(x, top, w, h);
        let left = x - w / 2.0 + 14.0 * u;
        self.ui.text(name, left, top + 22.0 * u, 22.0 * u, pal::WISP[2]);
        if self.ui.nav.back {
            return self.resume();
        }
        if let Some(text) = words.get(line) {
            for (i, part) in self.ui.wrap(text, 17.0 * u, w - 28.0 * u).iter().enumerate() {
                self.ui.text(part, left, top + (42.0 + i as f32 * 18.0) * u, 17.0 * u, pal::LIGHT);
            }
            let on = if self.pad.seen() { "tap to go on" } else { "E to go on" };
            let wide = self.ui.width(on, 14.0 * u);
            self.ui.text(on, x + w / 2.0 - wide - 12.0 * u, top + h - 9.0 * u, 14.0 * u, pal::ROCK[4]);
            if self.ui.nav.choose || self.ui.nav.click {
                self.mode = Mode::Talk(line + 1);
                self.row = 0;
            }
            return;
        }
        let choices = ["take the ghost in".to_string(), "let them rest".into()];
        match self.ui.list(&choices, &mut self.row, x, top + 34.0 * u) {
            Some((0, _)) => {
                self.room.play.journey.absorb();
                self.resume();
            }
            Some(_) => self.resume(),
            None => {}
        }
    }
}
