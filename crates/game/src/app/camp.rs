//! Two places where time waits: beside a fire, and before a ghost.

use super::{App, Mode};
use art::palette as pal;
use macroquad::prelude::*;
use sim::Item;
use stage::{color, Ui};
use world::Power;

const USES: [&str; 3] = ["wake the dead", "carry fire", "swing it"];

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
    }
}

/// What is said once a ghost has come in.
pub(super) fn gift(p: Power) -> &'static str {
    ghost(p).2
}

impl App {
    /// The pack: the three things there are to carry, side by side.
    pub(super) fn camp(&mut self) {
        Ui::shade(0.45);
        let (u, x, y) = (Ui::unit(), screen_width() / 2.0, screen_height() / 2.0);
        let (w, h) = (324.0 * u, 172.0 * u);
        Ui::plate(x, y - h / 2.0, w, h);
        self.ui.centred("your pack", x, y - h / 2.0 + 27.0 * u, 26.0 * u, pal::LIGHT);
        self.ui.centred("what will you carry?", x, y - h / 2.0 + 43.0 * u, 16.0 * u, pal::ROCK[4]);
        let held = self.room.play.journey.held;
        self.row = (self.row as i32 + self.ui.nav.dx).rem_euclid(3) as usize;
        let mut chosen = self.ui.nav.choose.then_some(self.row);
        for (i, item) in Item::ALL.into_iter().enumerate() {
            let (cw, top) = (102.0 * u, y - h / 2.0 + 54.0 * u);
            let r = Rect::new(x - w / 2.0 + 7.0 * u + i as f32 * 104.0 * u, top, cw, 108.0 * u);
            if r.contains(self.ui.nav.mouse) && (self.ui.nav.moved || self.ui.nav.click) {
                self.row = i;
                chosen = if self.ui.nav.click { Some(i) } else { chosen };
            }
            let on = self.row == i;
            draw_rectangle(r.x, r.y, r.w, r.h, color(if on { pal::EARTH[1] } else { pal::EARTH[0] }));
            if on {
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0 * u, color(pal::GOLD[1]));
            }
            self.icon(i, r.x + r.w / 2.0 - 24.0 * u, r.y + 8.0 * u, 2.0 * u, 1.0);
            let mid = r.x + r.w / 2.0;
            self.ui.centred(item.name(), mid, r.y + 74.0 * u, 20.0 * u, if on { pal::GOLD[2] } else { pal::LIGHT });
            let note = if held == item { "in hand" } else { USES[i] };
            self.ui.centred(
                note,
                mid,
                r.y + 92.0 * u,
                14.0 * u,
                if held == item { pal::GRASS[4] } else { pal::ROCK[4] },
            );
        }
        if let Some(i) = chosen {
            self.room.play.journey.take(Item::ALL[i]);
            self.keep();
            self.resume();
        } else if self.ui.nav.back {
            self.resume();
        }
    }

    /// The ghost speaks a line at a time; then there is a choice to make.
    pub(super) fn talk(&mut self, line: usize) {
        let Some((name, words, _)) = self.room.lv.ghost.map(ghost) else { return self.resume() };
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
                self.room.play.journey.absorb(&self.room.lv);
                self.resume();
            }
            Some(_) => self.resume(),
            None => {}
        }
    }
}
