use crate::{cli, report};
use art::{Art, Terrain};
use macroquad::prelude::*;
use sim::{unreached, Reach};
use stage::{Play, Screen};
use std::rc::Rc;
use world::{Biome, Cmd, Kind, Level, Tile, TILE};

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Tile(Tile),
    Thing(Kind),
}

pub struct Editor {
    path: String,
    pub lv: Level,
    pub art: Rc<Art>,
    pub terrain: Terrain,
    pub screen: Screen,
    pub tool: Tool,
    /// Top left of the view, in game pixels, and screen pixels per game pixel.
    pub cam: Vec2,
    pub scale: f32,
    pub grid: bool,
    pub play: Option<Play>,
    /// Cell where the current drag began, and the last cell it visited.
    pub drag: Option<((i32, i32), (i32, i32))>,
    pub message: String,
    pub issues: Vec<String>,
    pub missed: Vec<(i32, i32, i32)>,
    /// Set to go back to the list of levels.
    pub leave: bool,
    /// The new name, while one is being typed.
    pub typing: Option<String>,
    saved: Level,
    undo: Vec<Level>,
    redo: Vec<Level>,
    stale: Option<f64>,
    closing: bool,
}

impl Editor {
    pub fn new(path: String, lv: Level, art: Rc<Art>) -> Editor {
        let (x, y) = lv.spawn().unwrap_or((0, lv.h));
        Editor {
            screen: Screen::new(&art),
            terrain: Terrain::new(&lv),
            cam: vec2((x * TILE) as f32 - 180.0, (y * TILE) as f32 - 250.0),
            tool: Tool::Tile(Tile::Ground),
            scale: 2.0,
            grid: true,
            play: None,
            drag: None,
            closing: false,
            leave: false,
            typing: None,
            message: "left paints, right erases, shift drags a box, space or middle drags the view".into(),
            issues: vec![],
            missed: vec![],
            undo: vec![],
            redo: vec![],
            stale: Some(0.0),
            saved: lv.clone(),
            art,
            path,
            lv,
        }
    }

    pub fn changed(&self) -> bool {
        self.lv != self.saved
    }

    /// Remembers the level as it is now, so the next edits undo together.
    pub fn mark(&mut self) {
        if self.undo.last() != Some(&self.lv) {
            self.undo.push(self.lv.clone());
        }
        if self.undo.len() > 200 {
            self.undo.remove(0);
        }
    }

    /// Every change made in this window goes through here, as a command.
    pub fn apply(&mut self, cmd: Cmd) {
        let before = self.lv.clone();
        match cmd.apply(&mut self.lv) {
            Ok(()) if self.lv != before => {
                self.message = cmd.to_string();
                self.redo.clear();
                self.closing = false;
                self.repaint(&before);
            }
            Ok(()) => {}
            Err(e) => self.message = e,
        }
    }

    /// Repaints only the tiles that differ from `before`.
    fn repaint(&mut self, before: &Level) {
        self.stale = Some(get_time() + 0.35);
        if (before.w, before.h, before.biome) != (self.lv.w, self.lv.h, self.lv.biome) {
            self.terrain = Terrain::new(&self.lv);
            return self.screen.forget();
        }
        let cells = (0..self.lv.h).flat_map(|y| (0..self.lv.w).map(move |x| (x, y)));
        let diff = cells.filter(|&(x, y)| self.lv.get(x, y) != before.get(x, y));
        let area = diff.fold(None, |a: Option<[i32; 4]>, (x, y)| {
            let [x0, y0, x1, y1] = a.unwrap_or([x, y, x, y]);
            Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)])
        });
        if let Some([x0, y0, x1, y1]) = area {
            self.terrain.refresh(&self.lv, x0, y0, x1 - x0 + 1, y1 - y0 + 1);
        }
    }

    fn step_back(&mut self, forward: bool) {
        let (from, to) = if forward { (&mut self.redo, &mut self.undo) } else { (&mut self.undo, &mut self.redo) };
        // A stroke that changed nothing leaves a twin behind; skip it.
        while from.last() == Some(&self.lv) {
            from.pop();
        }
        if let Some(lv) = from.pop() {
            let before = std::mem::replace(&mut self.lv, lv);
            to.push(before.clone());
            self.repaint(&before);
            self.message = if forward { "redo" } else { "undo" }.into();
        }
    }

    fn save(&mut self) {
        self.message = match cli::save(&self.path, &self.lv) {
            Ok(()) => {
                self.saved = self.lv.clone();
                format!("saved {}", self.path)
            }
            Err(e) => e,
        };
    }

    /// Unsaved work has to be thrown away on purpose, by asking twice.
    pub fn may_leave(&mut self) -> bool {
        let ok = !self.changed() || self.closing;
        self.closing = true;
        self.message = "not saved! ctrl+S saves; ask again to throw the changes away".into();
        ok
    }

    /// The same level in the next kind of country.
    pub fn next_biome(&mut self) {
        let at = Biome::ALL.iter().position(|&b| b == self.lv.biome).unwrap_or(0);
        self.mark();
        self.apply(Cmd::Biome(Biome::ALL[(at + 1) % Biome::ALL.len()]));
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
            self.mark();
            self.apply(Cmd::Name(name.trim().into()));
        } else if !is_key_pressed(KeyCode::Escape) {
            self.typing = Some(name);
        }
    }

    pub fn toggle_play(&mut self) {
        self.drag = None;
        self.play = if self.play.is_some() { None } else { Some(Play::new(&self.lv)) };
    }

    pub fn keys(&mut self) {
        // Checking plays thousands of jumps, so wait for a pause in the work.
        if self.stale.is_some_and(|t| get_time() > t) && self.drag.is_none() {
            self.stale = None;
            self.issues = report::check(&self.lv);
            self.missed = unreached(&self.lv, &Reach::from_spawn(&self.lv));
        }
        if let Some(name) = self.typing.take() {
            return self.type_name(name);
        }
        if is_key_pressed(KeyCode::P) || (self.play.is_some() && is_key_pressed(KeyCode::Escape)) {
            return self.toggle_play();
        }
        if self.play.is_some() {
            return;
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
            self.leave = true;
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
