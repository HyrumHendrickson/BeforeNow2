//! Turns a level and a moment in time into a list of blits, back to front.

mod aurora;
mod backdrop;
mod elder;
mod foes;
mod ghost;
mod leviathan;
mod light;
mod marsh;
mod plants;
mod quest;
mod stir;
mod things;

use crate::image::Rgba;
use crate::{Art, Id, Image, Terrain, CHUNK};
use light::Light;
use sim::{Hero, Journey, Wisp};
use world::{Level, TILE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tex {
    Art(Id),
    Chunk(usize),
    /// The wall of the caves in that chunk.
    Back(usize),
    /// The dark of this one frame.
    Shade,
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
    /// Shows a dark place as if by day, for whoever is building it.
    pub bright: bool,
}

/// A finished picture: what to draw, in order, and the dark to lay over it.
pub struct Frame {
    pub blits: Vec<Blit>,
    pub shade: Option<Image>,
    /// What there is above the backdrop, in views taller than it.
    pub sky: Rgba,
}

/// Everyone on stage.
#[derive(Clone, Copy)]
pub struct Cast<'a> {
    pub hero: Option<&'a Hero>,
    pub wisps: &'a [Wisp],
    /// What the player carries. Without it, fires burn and graves sleep.
    pub journey: Option<&'a Journey>,
    /// Letters of the wells that lead somewhere.
    pub open: &'a [char],
}

struct Scene<'a> {
    art: &'a Art,
    lv: &'a Level,
    view: View,
    hero: Option<&'a Hero>,
    cast: Cast<'a>,
    /// Nothing is drawn below this height in the level, while it is set.
    clip: Option<i32>,
    lights: Vec<Light>,
    shade: Option<Image>,
    out: Vec<Blit>,
}

pub fn compose(art: &Art, terrain: &Terrain, lv: &Level, view: View, cast: Cast) -> Frame {
    let mut s = Scene { art, lv, view, hero: cast.hero, cast, clip: None, lights: vec![], shade: None, out: vec![] };
    let sky = art.get(s.backdrop()).get(0, 0);
    s.caves(terrain);
    s.things();
    s.tufts(false);
    s.deep_ones();
    // A wading hero is behind the murk and the banks, but never lost in them.
    let wading = s.hero.is_some_and(|h| h.wet);
    if wading {
        s.wanderer(255);
    }
    s.water();
    if wading {
        // Whoever swims has to be followed with the eye.
        s.wanderer(if s.hero.is_some_and(|h| h.deep) { 185 } else { 105 });
    }
    s.ground(terrain);
    s.finds();
    s.foes();
    s.ghost();
    if !wading {
        s.wanderer(255);
    }
    s.boomerang();
    s.fireballs();
    s.tufts(true);
    s.gas_fires();
    s.ghost_lights();
    s.weather();
    s.hero_light();
    s.darkness();
    s.motes();
    Frame { blits: s.out, shade: s.shade, sky }
}

impl Scene<'_> {
    /// Adds a blit in level coordinates, unless it is out of sight.
    fn put(&mut self, tex: Tex, mut src: [i32; 4], x: i32, y: i32, flip: bool, alpha: u8) {
        if let Some(low) = self.clip {
            src[3] = src[3].min(low - y);
        }
        let (x, y) = (x - self.view.x, y - self.view.y);
        if x < self.view.w && y < self.view.h && x + src[2] > 0 && y + src[3] > 0 && src[3] > 0 {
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

    fn caves(&mut self, terrain: &Terrain) {
        for i in (0..terrain.backs.len()).filter(|&i| terrain.backs[i].is_some()) {
            let (cx, cy) = (i as i32 % terrain.cols, i as i32 / terrain.cols);
            self.put(Tex::Back(i), [0, 0, CHUNK, CHUNK], cx * CHUNK, cy * CHUNK, false, 255);
        }
    }

    fn ground(&mut self, terrain: &Terrain) {
        for i in 0..terrain.chunks.len() {
            let (cx, cy) = (i as i32 % terrain.cols, i as i32 / terrain.cols);
            self.put(Tex::Chunk(i), [0, 0, CHUNK, CHUNK], cx * CHUNK, cy * CHUNK, false, 255);
        }
    }
}
