//! Everything the editor knows: the level, its history, and what is chosen.

use super::gui::Gui;
use super::room::Neighbours;
use crate::{cli, picture};
use art::{Art, Image, Terrain};
use macroquad::prelude::*;
use review::Review;
use sim::{Hero, Journey};
use stage::{color, Play, Screen};
use std::{rc::Rc, sync::mpsc::Receiver};
use world::{Biome, Clip, Cmd, Issue, Kind, Level, Tag, Tile, TILE};

mod keys;
mod review;
mod select;

pub use keys::{ctrl, shift};
pub use select::count;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Select,
    Brush,
    Box,
    Flood,
    /// Takes up whatever is clicked, to go on with.
    Pick,
    /// Puts down the thing chosen in the palette.
    Thing,
}

/// What the next command is about.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum Chosen {
    #[default]
    Nothing,
    /// Things, by the cells they stand in.
    Things(Vec<(i32, i32)>),
    /// A rectangle: its tiles, and all that stands there.
    Area([i32; 4]),
}

/// What the pointer has been doing since the button went down.
#[derive(Clone, Debug)]
pub enum Drag {
    Paint {
        last: (i32, i32),
        erase: bool,
    },
    Box {
        from: (i32, i32),
        erase: bool,
    },
    /// Drawing a rectangle to choose what is in it.
    Band {
        from: (i32, i32),
    },
    Carry {
        from: (i32, i32),
        clip: Clip,
    },
}

/// Where to go from here.
pub enum Leave {
    List,
    Map,
    Room(String, Box<Level>),
}

pub struct Editor {
    pub path: String,
    pub lv: Level,
    pub art: Rc<Art>,
    pub terrain: Terrain,
    pub screen: Screen,
    pub gui: Gui,
    pub tool: Tool,
    pub tile: Tile,
    pub thing: (Kind, Tag),
    /// How many tiles wide the brush is.
    pub brush: i32,
    pub chosen: Chosen,
    pub clip: Option<Clip>,
    pub drag: Option<Drag>,
    /// Top left of the view, in game pixels, and screen pixels per game pixel.
    pub cam: Vec2,
    pub scale: f32,
    pub grid: bool,
    /// Shows a dark place as it will be, not as if by day.
    pub dark: bool,
    /// Shows which ledges ask for a power.
    pub reach: bool,
    pub help: bool,
    pub play: Option<Play>,
    pub message: String,
    pub issues: Vec<Issue>,
    /// Ledges out of reach: for everyone, and for a hero without powers.
    pub missed: Vec<(i32, i32, i32)>,
    pub gated: Vec<(i32, i32, i32)>,
    /// Set to leave this level.
    pub leave: Option<Leave>,
    /// The new name, while one is being typed.
    pub typing: Option<String>,
    pub near: Neighbours,
    pub backgrounds: Vec<(Biome, Texture2D)>,
    /// The whole level at a pixel a tile.
    pub mini: Texture2D,
    saved: Level,
    undo: Vec<Level>,
    redo: Vec<Level>,
    /// When to look the level over again, and the look being taken.
    stale: Option<f64>,
    review: Option<Receiver<Review>>,
    /// The zoom to go back to after trying the level out.
    zoomed: f32,
    closing: bool,
}

impl Editor {
    pub fn new(path: String, lv: Level, art: Rc<Art>) -> Editor {
        let (x, y) = lv.spawn().unwrap_or((0, lv.h));
        let texture = |img: &Image| {
            let t = Texture2D::from_rgba8(img.w as u16, img.h as u16, &img.bytes());
            t.set_filter(FilterMode::Nearest);
            t
        };
        Editor {
            screen: Screen::new(&art),
            terrain: Terrain::new(&lv),
            cam: vec2((x * TILE) as f32 - 180.0, (y * TILE) as f32 - 250.0),
            gui: Gui::default(),
            tool: Tool::Select,
            tile: Tile::Ground,
            thing: (Kind::Oak, Tag::None),
            brush: 1,
            chosen: Chosen::Nothing,
            clip: None,
            scale: 2.0,
            grid: true,
            dark: false,
            reach: false,
            help: false,
            play: None,
            drag: None,
            closing: false,
            leave: None,
            typing: None,
            message: "click a thing to select it, drag to move it. F1 lists every key".into(),
            issues: vec![],
            missed: vec![],
            gated: vec![],
            undo: vec![],
            redo: vec![],
            stale: Some(0.0),
            review: None,
            zoomed: 2.0,
            saved: lv.clone(),
            near: Neighbours::look(&path),
            backgrounds: Biome::ALL.map(|b| (b, texture(&picture::background(&art, b)))).to_vec(),
            mini: texture(&picture::small(&lv)),
            art,
            path,
            lv,
        }
    }

    pub fn changed(&self) -> bool {
        self.lv != self.saved
    }

    pub fn can_step(&self, forward: bool) -> bool {
        let from = if forward { &self.redo } else { &self.undo };
        from.iter().any(|l| *l != self.lv)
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

    /// Every change made in this window goes through here, as a command. Says
    /// whether it could be done.
    pub fn apply(&mut self, cmd: Cmd) -> bool {
        let before = self.lv.clone();
        match cmd.apply(&mut self.lv) {
            Ok(()) if self.lv != before => {
                self.message = cmd.to_string();
                self.redo.clear();
                self.closing = false;
                self.repaint(&before);
                true
            }
            Ok(()) => true,
            Err(e) => {
                self.message = e.lines().next().unwrap_or_default().into();
                false
            }
        }
    }

    /// One command on its own, undone on its own.
    pub fn once(&mut self, cmd: Cmd) -> bool {
        self.mark();
        self.apply(cmd)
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

    pub fn step_back(&mut self, forward: bool) {
        let (from, to) = if forward { (&mut self.redo, &mut self.undo) } else { (&mut self.undo, &mut self.redo) };
        // A stroke that changed nothing leaves a twin behind; skip it.
        while from.last() == Some(&self.lv) {
            from.pop();
        }
        if let Some(lv) = from.pop() {
            let before = std::mem::replace(&mut self.lv, lv);
            to.push(before.clone());
            self.repaint(&before);
            self.settle();
            self.message = if forward { "redo" } else { "undo" }.into();
        }
    }

    pub fn save(&mut self) {
        self.message = match cli::save(&self.path, &self.lv) {
            Ok(()) => {
                self.saved = self.lv.clone();
                self.near = Neighbours::look(&self.path);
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

    /// Tries the level out, from its spawn or from a cell.
    pub fn toggle_play(&mut self, from: Option<(i32, i32)>) {
        self.drag = None;
        if self.play.take().is_some() {
            self.scale = self.zoomed;
            self.message = "back to editing".into();
            return;
        }
        let mut journey = Journey::begin(&self.lv, "here");
        if let Some((x, y)) = from.filter(|&(x, y)| self.lv.contains(x, y)) {
            journey.hero = Hero::at_cell(x, y);
        }
        self.zoomed = self.scale;
        self.scale = self.scale.clamp(2.0, 4.0);
        self.play = Some(Play::new(journey));
        self.message = "1 to 5 put an item in hand, T gives every power, P or Esc stops".into();
    }

    /// Brings a cell to the middle of the canvas.
    pub fn look_at(&mut self, x: i32, y: i32) {
        let half = super::canvas::size() / self.scale / 2.0;
        self.cam = vec2((x * TILE) as f32, (y * TILE) as f32) - half;
    }

    /// The whole level at once, or as much of it as can be.
    pub fn look_at_all(&mut self) {
        let (room, all) = (super::canvas::size(), vec2((self.lv.w * TILE) as f32, (self.lv.h * TILE) as f32));
        self.scale = (room / all).min_element().clamp(0.25, 5.0);
        self.cam = (all - room / self.scale) / 2.0;
    }

    /// Redraws the small picture of the whole level.
    fn redraw_mini(&mut self) {
        let img = picture::small(&self.lv);
        self.mini = Texture2D::from_rgba8(img.w as u16, img.h as u16, &img.bytes());
        self.mini.set_filter(FilterMode::Nearest);
    }
}

/// A line round a rectangle, dark under light so that it shows on anything.
pub fn frame(r: Rect, c: [u8; 4]) {
    draw_rectangle_lines(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, 6.0, color(art::palette::INK));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, color(c));
}
