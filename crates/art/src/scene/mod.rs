//! Turns a level and a moment in time into a list of blits, back to front.

mod backdrop;
mod marsh;
mod plants;
mod things;

use crate::hero::{frame, FEET, SIZE};
use crate::{Art, Id, Terrain, CHUNK};
use sim::{Hero, Wisp};
use world::{Level, TILE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tex {
    Art(Id),
    Chunk(usize),
}

/// Copy the `src` rectangle (x, y, w, h) of a picture to (x, y) on screen.
#[derive(Clone, Copy, Debug)]
pub struct Blit {
    pub tex: Tex,
    pub src: [i32; 4],
    pub x: i32,
    pub y: i32,
    pub flip: bool,
    pub alpha: u8,
}

/// The window onto the level: top left corner and size, in game pixels.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub time: f32,
    /// Less drifting, flickering and swaying.
    pub calm: bool,
}

/// Everyone on stage.
#[derive(Clone, Copy)]
pub struct Cast<'a> {
    pub hero: Option<&'a Hero>,
    pub wisps: &'a [Wisp],
}

struct Scene<'a> {
    art: &'a Art,
    lv: &'a Level,
    view: View,
    hero: Option<&'a Hero>,
    wisps: &'a [Wisp],
    out: Vec<Blit>,
}

pub fn compose(art: &Art, terrain: &Terrain, lv: &Level, view: View, cast: Cast) -> Vec<Blit> {
    let mut s = Scene { art, lv, view, hero: cast.hero, wisps: cast.wisps, out: vec![] };
    s.backdrop();
    s.things();
    s.tufts(false);
    // A wading hero is behind the murk and the banks, but never lost in them.
    let wading = s.hero.is_some_and(|h| h.wet);
    if wading {
        s.wanderer(255);
    }
    s.water();
    if wading {
        s.wanderer(105);
    }
    s.ground(terrain);
    if !wading {
        s.wanderer(255);
    }
    s.tufts(true);
    s.gas_fires();
    s.ghost_lights();
    s.air();
    s.out
}

impl Scene<'_> {
    /// Adds a blit in level coordinates, unless it is out of sight.
    fn put(&mut self, tex: Tex, src: [i32; 4], x: i32, y: i32, flip: bool, alpha: u8) {
        let (x, y) = (x - self.view.x, y - self.view.y);
        if x < self.view.w && y < self.view.h && x + src[2] > 0 && y + src[3] > 0 {
            self.out.push(Blit { tex, src, x, y, flip, alpha });
        }
    }

    /// A layer that repeats sideways, following the camera by `follow`.
    fn layer(&mut self, id: Id, y: f32, follow: f32, drift: f32) {
        let img = self.art.get(id);
        let rise = (self.lv.h * TILE - self.view.h - self.view.y).max(0) as f32;
        let y = (y + rise * follow * 0.6) as i32;
        let mut x = -((self.view.x as f32 * follow + drift) as i32).rem_euclid(img.w);
        while x < self.view.w {
            self.out.push(Blit { tex: Tex::Art(id), src: [0, 0, img.w, img.h], x, y, flip: false, alpha: 255 });
            x += img.w;
        }
    }

    fn ground(&mut self, terrain: &Terrain) {
        for i in 0..terrain.chunks.len() {
            let (cx, cy) = (i as i32 % terrain.cols, i as i32 / terrain.cols);
            self.put(Tex::Chunk(i), [0, 0, CHUNK, CHUNK], cx * CHUNK, cy * CHUNK, false, 255);
        }
    }

    fn wanderer(&mut self, alpha: u8) {
        if let Some(h) = self.hero {
            let src = [frame(h, self.view.time) * SIZE, 0, SIZE, SIZE];
            let (x, y) = (h.x.round() as i32 - SIZE / 2, h.y.round() as i32 - FEET);
            self.put(Tex::Art(Id::Hero), src, x, y, h.facing < 0.0, alpha);
        }
    }
}
