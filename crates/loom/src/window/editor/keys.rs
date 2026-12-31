//! What each key does in the editor.

use super::{Chosen, Editor, Leave, Tool};
use crate::window::canvas;
use macroquad::prelude::*;
use world::{Cmd, Item, Powers, Tile};

const DIGITS: [KeyCode; 6] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6];

pub fn shift() -> bool {
    is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)
}

pub fn ctrl() -> bool {
    [KeyCode::LeftControl, KeyCode::RightControl, KeyCode::LeftSuper, KeyCode::RightSuper]
        .iter()
        .any(|&k| is_key_down(k))
}

impl Editor {
    pub fn start_typing(&mut self) {
        while get_char_pressed().is_some() {}
        self.typing = Some(self.lv.name.clone());
    }

    /// Letters go into the name until Enter keeps it or Escape forgets it.
    fn type_name(&mut self, mut name: String) {
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && name.chars().count() < 40 {
                name.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            name.pop();
        }
        if is_key_pressed(KeyCode::Enter) && !name.trim().is_empty() {
            self.once(Cmd::Name(name.trim().into()));
        } else if !is_key_pressed(KeyCode::Escape) {
            self.typing = Some(name);
        }
    }

    /// Trying things out: 1 to 5 choose an item, and T gives every power.
    fn play_keys(&mut self) {
        let Some(play) = &mut self.play else { return };
        for (key, item) in DIGITS.into_iter().zip(Item::ALL) {
            if is_key_pressed(key) {
                play.journey.pack.give(item);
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
        self.look_over();
        if let Some(name) = self.typing.take() {
            return self.type_name(name);
        }
        if is_key_pressed(KeyCode::F1) || (self.help && is_key_pressed(KeyCode::Escape)) {
            self.help = !self.help;
            return;
        }
        if is_key_pressed(KeyCode::P) && !ctrl() {
            return self.toggle_play(shift().then(|| canvas::cell(self)));
        }
        if self.play.is_some() && is_key_pressed(KeyCode::Escape) {
            return self.toggle_play(None);
        }
        if self.play.is_some() {
            return self.play_keys();
        }
        if ctrl() {
            return self.commands();
        }
        self.tools();
        self.arrows();
    }

    fn commands(&mut self) {
        let at = canvas::pointed(self);
        for key in get_keys_pressed() {
            match key {
                KeyCode::S => self.save(),
                KeyCode::Y => self.step_back(true),
                KeyCode::Z => self.step_back(shift()),
                KeyCode::C => self.copy(),
                KeyCode::X => self.cut(),
                KeyCode::V => self.paste(at),
                KeyCode::D => self.duplicate(),
                KeyCode::A => self.choose_all(),
                _ => {}
            }
        }
    }

    fn tools(&mut self) {
        for key in get_keys_pressed() {
            match key {
                KeyCode::V => self.tool = Tool::Select,
                KeyCode::B => self.tool = Tool::Brush,
                KeyCode::R => self.tool = Tool::Box,
                KeyCode::F => self.tool = Tool::Flood,
                KeyCode::I => self.tool = Tool::Pick,
                KeyCode::LeftBracket => self.brush = (self.brush - 1).max(1),
                KeyCode::RightBracket => self.brush = (self.brush + 1).min(12),
                KeyCode::Delete | KeyCode::Backspace => self.delete(),
                KeyCode::T => self.turn(),
                KeyCode::G => self.grid = !self.grid,
                KeyCode::L => self.dark = !self.dark,
                KeyCode::K => self.reach = !self.reach,
                KeyCode::Key0 | KeyCode::Home => self.look_at_all(),
                KeyCode::N => self.start_typing(),
                KeyCode::M => self.leave = Some(Leave::Map),
                // Esc lets go of one thing at a time, and leaves last of all.
                KeyCode::Escape if self.chosen != Chosen::Nothing => self.chosen = Chosen::Nothing,
                KeyCode::Escape if self.tool != Tool::Select => self.tool = Tool::Select,
                KeyCode::Escape => self.leave = Some(Leave::List),
                _ => {}
            }
        }
        let tiles = [Tile::Ground, Tile::Plank, Tile::Thorn, Tile::Water, Tile::Air, Tile::Hollow];
        for (key, tile) in DIGITS.into_iter().zip(tiles) {
            if is_key_pressed(key) {
                self.hold_tile(tile);
            }
        }
    }

    /// Takes a tile up, with the last tool that can lay it.
    pub fn hold_tile(&mut self, tile: Tile) {
        self.tile = tile;
        if !matches!(self.tool, Tool::Brush | Tool::Box | Tool::Flood) {
            self.tool = Tool::Brush;
        }
    }

    /// Arrows nudge what is chosen, or else move the view. WASD always does.
    fn arrows(&mut self) {
        let pressed = |a: KeyCode| i32::from(is_key_pressed(a));
        let held = |a: KeyCode| f32::from(is_key_down(a));
        let mut pan = vec2(held(KeyCode::D) - held(KeyCode::A), held(KeyCode::S) - held(KeyCode::W));
        if self.chosen == Chosen::Nothing {
            pan.x += held(KeyCode::Right) - held(KeyCode::Left);
            pan.y += held(KeyCode::Down) - held(KeyCode::Up);
        } else {
            let far = if shift() { 5 } else { 1 };
            let dx = pressed(KeyCode::Right) - pressed(KeyCode::Left);
            let dy = pressed(KeyCode::Down) - pressed(KeyCode::Up);
            if (dx, dy) != (0, 0) {
                self.move_by(dx * far, dy * far);
            }
        }
        self.cam += pan * 1040.0 / self.scale * get_frame_time();
    }
}
