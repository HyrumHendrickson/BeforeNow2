use crate::cli;
use art::{Art, Terrain};
use macroquad::prelude::*;
use sim::Journey;
use stage::{Play, Screen};
use std::rc::Rc;
use world::{Biome, Cmd, Kind, Level, Power, Tile, TILE};

#[derive(Clone, Copy, PartialEq)]
pub enum Tool {
    Tile(Tile),
    Thing(Kind),
}

mod keys;

/// Where to go from here.
#[derive(Clone, Copy, PartialEq)]
pub enum Leave {
    List,
    Map,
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
    /// Set to leave this level.
    pub leave: Option<Leave>,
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
            leave: None,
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

    /// The next thing the ghost here might give.
    pub fn next_ghost(&mut self) {
        let at = self.lv.ghost.map_or(0, |p| p as usize + 1);
        self.mark();
        self.apply(Cmd::Ghost(Power::ALL[at % Power::ALL.len()]));
    }

    pub fn toggle_play(&mut self) {
        self.drag = None;
        self.message = "1 2 3 choose an item, T gives every power, X uses, E lights and talks".into();
        self.play = if self.play.is_some() { None } else { Some(Play::new(Journey::begin(&self.lv, "here"))) };
    }
}
