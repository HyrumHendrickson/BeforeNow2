//! Two places where time waits: beside a fire, and before a ghost.

use super::{App, Mode};
use art::palette as pal;
use macroquad::prelude::*;
use stage::{color, Ui};
use world::{Item, Power};

/// What each item is for, in as few words as will do.
fn purpose(i: Item) -> &'static str {
    match i {
        Item::Pipes => "wake ghosts",
        Item::Candle => "carry fire",
        Item::Sword => "swing it",
        Item::Shield => "hold it up",
        Item::Boomerang => "throw it",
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
    }
}

/// What is said once a ghost has come in.
pub(super) fn gift(p: Power) -> &'static str {
    ghost(p).2
}

impl App {
    /// The pack: a place for everything there is to find, and what is in hand.
    pub(super) fn camp(&mut self) {
        Ui::shade(0.45);
        let (u, x, y) = (Ui::unit(), screen_width() / 2.0, screen_height() / 2.0);
        let count = Item::ALL.len();
        let (cell, gap) = (66.0 * u, 2.0 * u);
        let (w, h) = (count as f32 * (cell + gap) + 12.0 * u, 156.0 * u);
        Ui::plate(x, y - h / 2.0, w, h);
        let j = &self.room.play.journey;
        let (pack, held, two) = (j.pack, j.held, j.hands() > 1);
        self.ui.centred("your pack", x, y - h / 2.0 + 24.0 * u, 26.0 * u, pal::LIGHT);
        self.row = (self.row as i32 + self.ui.nav.dx).rem_euclid(count as i32) as usize;
        let mut chosen = self.ui.nav.choose.then_some(self.row);
        for (i, item) in Item::ALL.into_iter().enumerate() {
            let left = x - w / 2.0 + 7.0 * u + i as f32 * (cell + gap);
            let r = Rect::new(left, y - h / 2.0 + 34.0 * u, cell, 92.0 * u);
            if r.contains(self.ui.nav.mouse) && (self.ui.nav.moved || self.ui.nav.click) {
                self.row = i;
                chosen = if self.ui.nav.click { Some(i) } else { chosen };
            }
            let (on, have, mid) = (self.row == i, pack.has(item), r.x + r.w / 2.0);
            draw_rectangle(r.x, r.y, r.w, r.h, color(if on { pal::EARTH[1] } else { pal::EARTH[0] }));
            if on {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0 * u, color(pal::GOLD[1]));
            }
            if !have {
                self.ui.centred("?", mid, r.y + 44.0 * u, 34.0 * u, pal::EARTH[2]);
                self.ui.centred("not found", mid, r.y + 80.0 * u, 13.0 * u, pal::EARTH[3]);
                continue;
            }
            self.icon(i, mid - 24.0 * u, r.y + 5.0 * u, 2.0 * u, 1.0);
            self.ui.centred(item.name(), mid, r.y + 66.0 * u, 16.0 * u, if on { pal::GOLD[2] } else { pal::LIGHT });
            let (note, tint) = match held.iter().position(|&h| h == Some(item)) {
                Some(0) if two => ("in hand: X", pal::GRASS[4]),
                Some(1) => ("in hand: V", pal::GRASS[4]),
                Some(_) => ("in hand", pal::GRASS[4]),
                None => (purpose(item), pal::ROCK[4]),
            };
            self.ui.centred(note, mid, r.y + 82.0 * u, 13.0 * u, tint);
        }
        let hint = match (pack.iter().next().is_some(), two) {
            (false, _) => "Empty, so far. There are things out there to be found.",
            (true, false) => "Choose what to carry.",
            (true, true) => "Choose two. The newest goes to X. Esc when done.",
        };
        self.ui.centred(hint, x, y + h / 2.0 - 12.0 * u, 15.0 * u, pal::ROCK[4]);
        let plate = Rect::new(x - w / 2.0, y - h / 2.0, w, h);
        let away = self.ui.nav.click && !plate.contains(self.ui.nav.mouse);
        if let Some(item) = chosen.map(|i| Item::ALL[i]).filter(|&i| pack.has(i)) {
            self.room.play.journey.take(item);
            self.keep();
            // With one hand there is nothing more to decide.
            if !two {
                self.resume();
            }
        } else if self.ui.nav.back || away {
            self.resume();
        }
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
