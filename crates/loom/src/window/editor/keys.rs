//! What each key does in the editor.

use super::{Editor, Leave, Tool};
use crate::report;
use macroquad::prelude::*;
use sim::{unreached, Item, Reach};
use world::{Cmd, Powers, Tile};

impl Editor {
    /// Letters go into the name until Enter keeps it or Escape forgets it.
    pub(super) fn type_name(&mut self, mut name: String) {
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && name.chars().count() < 40 {
                name.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            name.pop();
        }
        if is_key_pressed(KeyCode::Enter) && !name.trim().is_empty() {
            self.mark();
            self.apply(Cmd::Name(name.trim().into()));
        } else if !is_key_pressed(KeyCode::Escape) {
            self.typing = Some(name);
        }
    }

    /// Trying things out: 1 to 3 choose an item, and T gives every power.
    pub(super) fn play_keys(&mut self) {
        let Some(play) = &mut self.play else { return };
        for (key, item) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().zip(Item::ALL) {
            if is_key_pressed(key) {
                play.journey.take(item);
                self.message = format!("holding the {}", item.name());
            }
        }
        if is_key_pressed(KeyCode::T) {
            let on = play.journey.hero.powers != Powers::EVERY;
            play.journey.hero.powers = if on { Powers::EVERY } else { Powers::default() };
            self.message = if on { "every power" } else { "no powers" }.into();
        }
    }

    pub fn keys(&mut self) {
        // Checking plays thousands of jumps, so wait for a pause in the work.
        if self.stale.is_some_and(|t| get_time() > t) && self.drag.is_none() {
            self.stale = None;
            self.issues = report::check(&self.lv);
            self.missed = unreached(&self.lv, &Reach::from_spawn(&self.lv, Powers::EVERY));
        }
        if let Some(name) = self.typing.take() {
            return self.type_name(name);
        }
        if is_key_pressed(KeyCode::P) || (self.play.is_some() && is_key_pressed(KeyCode::Escape)) {
            return self.toggle_play();
        }
        if self.play.is_some() {
            return self.play_keys();
        }
        let ctrl = [KeyCode::LeftControl, KeyCode::RightControl, KeyCode::LeftSuper, KeyCode::RightSuper]
            .iter()
            .any(|&k| is_key_down(k));
        if ctrl {
            let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            if is_key_pressed(KeyCode::S) {
                self.save();
            } else if is_key_pressed(KeyCode::Y) || (shift && is_key_pressed(KeyCode::Z)) {
                self.step_back(true);
            } else if is_key_pressed(KeyCode::Z) {
                self.step_back(false);
            }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.leave = Some(Leave::List);
        }
        if is_key_pressed(KeyCode::M) {
            self.leave = Some(Leave::Map);
        }
        if is_key_pressed(KeyCode::T) {
            self.next_ghost();
        }
        if is_key_pressed(KeyCode::B) {
            self.next_biome();
        }
        if is_key_pressed(KeyCode::N) {
            while get_char_pressed().is_some() {}
            self.typing = Some(self.lv.name.clone());
        }
        if is_key_pressed(KeyCode::G) {
            self.grid = !self.grid;
        }
        for (key, tile) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5]
            .into_iter()
            .zip([Tile::Ground, Tile::Plank, Tile::Thorn, Tile::Water, Tile::Air])
        {
            if is_key_pressed(key) {
                self.tool = Tool::Tile(tile);
            }
        }
        let held = |a, b| f32::from(is_key_down(a) || is_key_down(b));
        let pan = vec2(
            held(KeyCode::Right, KeyCode::D) - held(KeyCode::Left, KeyCode::A),
            held(KeyCode::Down, KeyCode::S) - held(KeyCode::Up, KeyCode::W),
        );
        self.cam += pan * 520.0 * get_frame_time();
    }
}
