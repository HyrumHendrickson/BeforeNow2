//! A ghost above its grave, and on its way into whoever took it in.

use super::{Scene, Tex};
use crate::ghost::{GHOST_FRAMES, GHOST_H, GHOST_W, MIDDLE};
use crate::marsh::{WISP_FRAMES, WISP_S};
use crate::noise::{lerp, rnd};
use crate::Id;
use sim::{
    tune::{RISE, TAKE},
    Deed,
};
use std::f32::consts::{PI, TAU};
use world::{Kind, Power, TILE};

impl Scene<'_> {
    pub(super) fn ghost(&mut self) {
        let Some(j) = self.cast.journey else { return };
        let Some((cx, cy)) = self.lv.find(Kind::Grave) else { return };
        let bob = (self.view.time * 1.7).sin() * 3.0;
        let (x, y) = ((cx * TILE + TILE / 2) as f32, ((cy + 1) * TILE - 134) as f32);
        if let (Some(t), Some(power)) = (j.ghost, self.lv.ghost) {
            let up = (t / RISE).min(1.0);
            let ease = up * up * (3.0 - 2.0 * up);
            self.dusk(ease);
            self.spirit(power, x, y + (1.0 - ease) * 70.0 + bob * ease, ease);
        }
        if let Some((power, t)) = j.taken {
            self.coming_in(power, t / TAKE, (x, y + bob));
        }
        if let Some(t) = j.doing(Deed::Take).map(|t| (t - TAKE) / 0.4).filter(|t| (0.0..1.0).contains(t)) {
            self.arrival(t);
        }
    }

    /// The robe itself, `there` from 0 to 1.
    fn spirit(&mut self, power: Power, x: f32, y: f32, there: f32) {
        let (x, y) = (x.round() as i32, y.round() as i32);
        let shine = (there * (205.0 + 40.0 * (self.view.time * 2.3).sin())) as u8;
        self.shine(Id::Ghostlight, x, y + 42, shine, 150.0);
        let frame = self.beat(if self.view.calm { 4.0 } else { 9.0 }) % GHOST_FRAMES;
        let src = [frame * GHOST_W, power as i32 * GHOST_H, GHOST_W, GHOST_H];
        // They turn to look at whoever called them.
        let left = self.hero.is_some_and(|h| h.x < x as f32);
        let mid = MIDDLE[power as usize];
        let from = if left { GHOST_W - mid } else { mid };
        self.put(Tex::Art(Id::Ghost), src, x - from, y, left, (there * 255.0) as u8);
    }

    /// It leans towards the hero, comes apart into lights, and they stream to
    /// the hero's heart wherever the hero goes. `k` runs from 0 to 1.
    fn coming_in(&mut self, power: Power, k: f32, (x, y): (f32, f32)) {
        let Some(h) = self.hero else { return };
        let heart = (h.x, h.y - 20.0);
        let near = k * k * 0.55;
        let (gx, gy) = (lerp(x, heart.0, near), lerp(y, heart.1 - 42.0, near));
        self.dusk(1.0 - k * k);
        self.spirit(power, gx, gy, ((0.80 - k) / 0.50).clamp(0.0, 1.0));
        for i in 0..if self.view.calm { 36 } else { 90 } {
            let s = (k - 0.08 - rnd(i, 0, 1420) * 0.56) / 0.36;
            if !(0.0..1.0).contains(&s) {
                continue;
            }
            let (sx, sy) = (gx + (rnd(i, 1, 1420) - 0.5) * 50.0, gy + 12.0 + rnd(i, 2, 1420) * 70.0);
            let (pull, swirl) = (s * s, (s * PI).sin() * (rnd(i, 3, 1420) - 0.5) * 56.0);
            let (px, py) = (lerp(sx, heart.0, pull) + swirl * 0.5, lerp(sy, heart.1, pull) + swirl);
            self.mote(if i % 4 == 0 { 1 } else { 8 }, px, py, false, 255.0 * (s * 6.0).min(1.0));
        }
        // What is left when the robe has gone: a small bright core.
        let core = ((k - 0.45) / 0.55).clamp(0.0, 1.0);
        if core > 0.0 {
            let dive = core * core;
            for back in 0..6 {
                let d = (dive - back as f32 * 0.035).max(0.0);
                let (ox, oy) = (lerp(gx, heart.0, d), lerp(gy + 24.0, heart.1, d));
                if back == 0 {
                    let src = [self.beat(12.0) % WISP_FRAMES * WISP_S, 0, WISP_S, WISP_S];
                    let (ox, oy) = (ox as i32 - WISP_S / 2, oy as i32 - WISP_S / 2);
                    self.put(Tex::Art(Id::Wisps), src, ox, oy, false, ((core * 5.0).min(1.0) * 255.0) as u8);
                } else {
                    self.mote(8, ox, oy, false, 210.0 - back as f32 * 32.0);
                }
            }
        }
        let glow = ((k - 0.35) / 0.65).clamp(0.0, 1.0);
        self.shine(Id::Ghostlight, heart.0 as i32, heart.1 as i32, (glow * 235.0) as u8, 60.0 + 110.0 * glow);
    }

    /// The light it leaves as it settles.
    fn arrival(&mut self, t: f32) {
        let Some(h) = self.hero else { return };
        let (x, y) = (h.x, h.y - 20.0);
        self.shine(Id::Ghostlight, x as i32, y as i32, ((1.0 - t) * 255.0) as u8, 190.0 - 80.0 * t);
        for i in 0..44 {
            let a = i as f32 / 44.0 * TAU;
            let reach = if i % 2 == 0 { 50.0 } else { 34.0 };
            let far = 8.0 + reach * (1.0 - (1.0 - t).powi(2));
            self.mote(
                if i % 4 == 1 { 1 } else { 8 },
                x + a.cos() * far,
                y + a.sin() * far * 0.8,
                false,
                255.0 * (1.0 - t),
            );
        }
    }

    /// The day dims while the dead are up.
    fn dusk(&mut self, much: f32) {
        let side = self.art.get(Id::Veil).w;
        for y in (0..self.view.h).step_by(side as usize) {
            for x in (0..self.view.w).step_by(side as usize) {
                let (x, y) = (x + self.view.x, y + self.view.y);
                self.put(Tex::Art(Id::Veil), [0, 0, side, side], x, y, false, (much * 74.0) as u8);
            }
        }
    }
}
