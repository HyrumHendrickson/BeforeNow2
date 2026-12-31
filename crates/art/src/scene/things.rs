//! Whatever has been placed in the level, and the smoke and light it gives.

use super::{Scene, Tex};
use crate::gear::{HEART, ICON};
use crate::indoors::SHELVES;
use crate::noise::{hash, rnd, smooth, FAR};
use crate::props::MOTE;
use crate::waterfall::{FALL_FRAMES, FALL_H, FALL_W};
use crate::Id;
use sim::Stands;
use std::f32::consts::PI;
use world::{Entity, Kind, TILE};

impl Scene<'_> {
    pub(super) fn things(&mut self) {
        let lv = self.lv;
        // Big things stand behind small ones.
        for tall in [true, false] {
            for e in &lv.entities {
                let Some(id) = Id::of(e.kind) else { continue };
                let up = self.cast.journey.is_some_and(|j| j.astir(e));
                if up || self.stands(e) != Stands::Itself {
                    continue;
                }
                let img = self.art.get(id);
                let (w, h) = id.frame().unwrap_or((img.w, img.h));
                if (h > 100) != tall || matches!(e.kind, Kind::Wisp | Kind::Vent | Kind::Item) {
                    continue;
                }
                let (cx, foot) = (e.x * TILE + TILE / 2, (e.y + 1) * TILE);
                let mirrored =
                    matches!(e.kind, Kind::Oak | Kind::Birch | Kind::Bush | Kind::Cypress | Kind::Log | Kind::Spruce);
                let flip = mirrored && hash(e.x, e.y, 1) % 2 == 0;
                let form = match e.kind {
                    Kind::Cypress | Kind::Spruce => (hash(e.x, e.y, 36) % 3) as i32,
                    Kind::Elder => i32::from(self.cast.journey.is_some_and(|j| j.beaten(e))),
                    Kind::Shelf => (hash(e.x, e.y, 58) % SHELVES as u32) as i32,
                    Kind::Reeds => self.sway(cx as f32, foot as f32),
                    Kind::Grave | Kind::Well | Kind::Waterfall => lv.biome as i32,
                    _ => 0,
                };
                self.put(Tex::Art(id), [form * w, 0, w, h], cx - w / 2, foot - h + 2, flip, 255);
                match e.kind {
                    Kind::Well if e.letter().is_some_and(|c| self.cast.open.contains(&c)) => self.well_light(cx, foot),
                    Kind::Waterfall => self.cascade(cx, foot),
                    Kind::Doorway => self.shine(Id::Glow, cx, foot - 28, 230, 120.0),
                    Kind::Altar => [-21, 20].iter().for_each(|dx| self.lamp(cx + dx, foot - 42, e.x + dx)),
                    Kind::Lantern => self.lamp(cx + 6, foot - 37, e.x),
                    Kind::Cottage => self.smoke(cx + 38, foot - 140),
                    Kind::Hut => {
                        self.lamp(cx - 60, foot - 83, e.x);
                        self.lamp(cx - 26, foot - 75, e.x + 1);
                        self.smoke(cx + 28, foot - 162);
                    }
                    Kind::Stavkirke => {
                        self.lamp(cx, foot - 30, e.x);
                        self.lamp(cx, foot - 114, e.x + 1);
                    }
                    Kind::Stabbur => self.lamp(cx, foot - 52, e.x),
                    Kind::Campfire => self.campfire(cx, foot),
                    Kind::Runestone => self.sparks(cx, foot, e.x),
                    _ => {}
                }
            }
        }
    }

    fn lamp(&mut self, x: i32, y: i32, seed: i32) {
        let flicker = 215.0 + 40.0 * smooth(self.view.time * 5.0, seed as f32, FAR, 2);
        self.shine(Id::Glow, x, y, flicker as u8, 105.0);
    }

    /// What is there for this player. Without one, everything is.
    fn stands(&self, e: &Entity) -> Stands {
        self.cast.journey.map_or(Stands::Itself, |j| j.stands(e))
    }

    /// Finds hang in the air, turning up a little light of their own.
    pub(super) fn finds(&mut self) {
        let lv = self.lv;
        for e in &lv.entities {
            let sign = match self.stands(e) {
                Stands::Itself => e.item().map(|i| i as usize),
                Stands::Life => Some(HEART),
                Stands::Nothing => None,
            };
            let Some(sign) = sign else { continue };
            let bob = (self.view.time * 2.2 + e.x as f32).sin() * 2.0;
            let (x, y) = (e.x * TILE + TILE / 2, (e.y + 1) * TILE - 14 + bob.round() as i32);
            self.shine(Id::Glow, x, y, 165, 74.0);
            self.sign(sign, x, y, 255);
            for i in 0..5 {
                let t = (self.view.time * 0.35 + rnd(i, e.x, 46)).fract();
                let sx = x as f32 + (rnd(i, e.x, 47) - 0.5) * 30.0;
                self.mote(1, sx, y as f32 + 12.0 - t * 30.0, false, 255.0 * (t * PI).sin());
            }
        }
    }

    /// One sign from the sheet, around a point.
    pub(super) fn sign(&mut self, which: usize, x: i32, y: i32, alpha: u8) {
        let src = [which as i32 * ICON, 0, ICON, ICON];
        self.put(Tex::Art(Id::Icons), src, x - ICON / 2, y - ICON / 2, false, alpha);
    }

    fn cascade(&mut self, x: i32, foot: i32) {
        let frame = self.beat(if self.view.calm { 9.0 } else { 18.0 }) % FALL_FRAMES;
        let src = [frame * FALL_W, 0, FALL_W, FALL_H];
        self.put(Tex::Art(Id::Cascade), src, x - FALL_W / 2, foot - FALL_H + 2, false, 255);
        // Broken water is pale enough to be found in the dark.
        self.light(x as f32, foot as f32 - 40.0, 88.0, 0.5);
        for i in 0..12 {
            let t = (self.view.time * (0.8 + 0.4 * rnd(i, 0, 1460)) + rnd(i, 1, 1460)).fract();
            let side = (rnd(i, 2, 1460) - 0.5) * 64.0;
            let up = 26.0 * rnd(i, 3, 1460) + 12.0;
            let y = foot as f32 - 6.0 - up * 4.0 * t * (1.0 - t);
            self.mote(9, x as f32 + side * (0.3 + 0.7 * t), y, false, 230.0 * (1.0 - t * t));
        }
    }

    pub(super) fn mote(&mut self, kind: i32, x: f32, y: f32, flip: bool, alpha: f32) {
        let half = (MOTE / 2) as f32;
        let src = [kind * MOTE, 0, MOTE, MOTE];
        self.put(Tex::Art(Id::Motes), src, (x - half) as i32, (y - half) as i32, flip, alpha.clamp(0.0, 255.0) as u8);
    }

    fn smoke(&mut self, x: i32, y: i32) {
        for i in 0..14 {
            let t = (self.view.time * 0.09 + i as f32 / 14.0).fract();
            let sway = (t * 7.0 + i as f32).sin() * 3.0 * t + t * t * 34.0;
            self.mote(5, x as f32 + sway, y as f32 - t * 62.0, false, 255.0 * (1.0 - t * t));
        }
    }

    fn sparks(&mut self, x: i32, y: i32, seed: i32) {
        self.light(x as f32, y as f32 - 24.0, 56.0, 0.55);
        for i in 0..6 {
            let t = (self.view.time * 0.12 + rnd(i, seed, 3)).fract();
            let sx = x as f32 + (rnd(i, seed, 4) - 0.5) * 44.0 + (t * 9.0 + i as f32).sin() * 3.0;
            self.mote(1, sx, y as f32 - 6.0 - t * 64.0, false, 255.0 * (t * PI).sin());
        }
    }
}
