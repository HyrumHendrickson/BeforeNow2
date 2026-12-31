//! Murky water, marsh gas and ghost lights.

use super::{Scene, Tex};
use crate::marsh::{DEPTHS, FLAME_FRAMES, FLAME_H, FLAME_W, WATER_FRAMES, WATER_W, WISP_FRAMES, WISP_S};
use crate::noise::{hash, rnd};
use crate::Id;
use sim::{gas, vent_surface, Gas};
use world::{Biome, Kind, Tile, TILE};

impl Scene<'_> {
    pub(super) fn beat(&self, per_second: f32) -> i32 {
        (self.view.time * per_second) as i32
    }

    pub(super) fn water(&mut self) {
        let (v, lv) = (self.view, self.lv);
        let frozen = lv.biome == Biome::Fjord;
        let sheet = if frozen { Id::FjordWater } else { Id::Water };
        let frame = self.beat(if v.calm { 3.0 } else { 7.0 }) % WATER_FRAMES;
        for ty in v.y.div_euclid(TILE).max(0)..=((v.y + v.h) / TILE).min(lv.h - 1) {
            for tx in v.x.div_euclid(TILE).max(0)..=((v.x + v.w) / TILE).min(lv.w - 1) {
                let Some(top) = lv.water_top(tx, ty) else { continue };
                let depth = (ty - top).min(DEPTHS - 1);
                let sx = frame * WATER_W + (tx * TILE) % WATER_W;
                self.put(Tex::Art(sheet), [sx, depth * TILE, TILE, TILE], tx * TILE, ty * TILE, false, 255);
                if depth == 0 && lv.get(tx, ty - 1) == Tile::Air && hash(tx, ty, 30) % 5 < 2 {
                    self.afloat(if frozen { Id::Floes } else { Id::Lilies }, tx, ty);
                }
            }
        }
        self.wading();
    }

    /// Lily pads, or drift ice in the north.
    fn afloat(&mut self, id: Id, tx: i32, ty: i32) {
        let bob = ((self.view.time * 1.3 + tx as f32).sin() * 0.8).round() as i32;
        let form = (hash(tx, ty, 31) % 4) as i32;
        let x = tx * TILE + (hash(tx, ty, 32) % 9) as i32 - 8;
        self.put(Tex::Art(id), [form * 24, 0, 24, 12], x, ty * TILE - 5 + bob, tx % 2 == 0, 255);
    }

    /// Rings around the hero's legs, and drops thrown up on the way in or out.
    fn wading(&mut self) {
        let Some(h) = self.hero else { return };
        let (tx, ty) = (h.x as i32 / TILE, (h.y as i32 - 1) / TILE);
        let at = self.lv.water_top(tx, ty).or_else(|| self.lv.water_top(tx, ty + 1).filter(|_| h.splash < 0.5));
        let Some(top) = at.map(|row| row * TILE + 3) else { return };
        let (x, breaks) = (h.x as i32, h.y as i32 - 38 < top);
        if h.wet && breaks {
            let frame = self.beat(if h.vx.abs() > 20.0 { 14.0 } else { 6.0 }) % 8;
            self.put(Tex::Art(Id::Ripples), [frame * 40, 0, 40, 8], x - 20, top - 4, false, 255);
        }
        if h.splash < 0.5 {
            for i in 0..12 {
                let (side, lift) = ((rnd(i, 0, 33) - 0.5) * 150.0, 70.0 + 90.0 * rnd(i, 1, 33));
                let (t, dy) = (h.splash, |t: f32| -lift * t + 330.0 * t * t);
                if dy(t) < 2.0 {
                    self.mote(1, h.x + side * t, top as f32 + dy(t), false, 235.0);
                }
            }
        }
    }

    pub(super) fn gas_fires(&mut self) {
        if self.hero.is_some_and(|h| h.hushed) {
            return;
        }
        let vents = self.lv.entities.iter().filter(|e| e.kind == Kind::Vent);
        for e in vents {
            let (x, y) = vent_surface(self.lv, e);
            let (x, y) = (x as i32, y as i32);
            // A few bubbles always rise, so a vent can be known when quiet.
            let (rate, light) = match gas(e.x, self.view.time) {
                Gas::Quiet => (4.0, 0.0),
                Gas::Stirring(p) => (9.0 + 9.0 * p, 0.35 * p),
                Gas::Burning(p) => {
                    self.flame(x, y, p);
                    // Whatever can burn the hero is seen from the first flicker.
                    self.light(x as f32, y as f32 - 20.0, 80.0, 0.9);
                    (16.0, 1.0 - (p * 2.0 - 1.0).powi(4))
                }
            };
            let frame = self.beat(rate) % 6;
            self.put(Tex::Art(Id::Bubbles), [frame * 16, 0, 16, 10], x - 8, y - 8, false, 255);
            let flicker = if self.view.calm { 0.0 } else { (self.view.time * 23.0).sin() * 12.0 };
            let glow = (light * 235.0 + flicker * light).clamp(0.0, 255.0) as u8;
            self.shine(Id::Firelight, x, y - 20, glow, 170.0);
        }
    }

    fn flame(&mut self, x: i32, y: i32, p: f32) {
        // Catches, stands tall, and gutters out.
        let row = match p {
            _ if !(0.10..0.90).contains(&p) => 0,
            _ if !(0.20..0.78).contains(&p) => 1,
            _ => 2,
        };
        let frame = self.beat(if self.view.calm { 9.0 } else { 16.0 }) % FLAME_FRAMES;
        let src = [frame * FLAME_W, row * FLAME_H, FLAME_W, FLAME_H];
        self.put(Tex::Art(Id::Flames), src, x - FLAME_W / 2, y - FLAME_H + 2, false, 255);
        for i in 0..5 {
            let t = (p * 2.0 + rnd(i, x, 34)).fract();
            let ex = x as f32 + (rnd(i, x, 35) - 0.5) * 26.0 + (t * 8.0 + i as f32).sin() * 4.0;
            self.mote(1, ex, y as f32 - 34.0 - t * 52.0, false, 255.0 * (1.0 - t));
        }
    }

    pub(super) fn ghost_lights(&mut self) {
        let wisps = self.cast.wisps;
        for (i, w) in wisps.iter().enumerate() {
            if w.glow <= 0.01 {
                continue;
            }
            let (x, y) = (w.x.round() as i32, w.y.round() as i32);
            let pulse = 0.82 + 0.18 * (self.view.time * 2.1 + i as f32 * 2.0).sin();
            let halo = (w.glow * pulse * 255.0) as u8;
            self.shine(Id::Ghostlight, x, y, halo, 62.0);
            // It leaves a little of its light behind as it drifts.
            for k in 1..5 {
                let back = k as f32 * 0.16;
                let sway = (self.view.time * 2.0 - k as f32 * 0.8 + i as f32).sin() * 2.0;
                self.mote(8, w.x - w.vx * back, w.y - w.vy * back + sway, false, w.glow * (150.0 - k as f32 * 32.0));
            }
            let frame = (self.beat(8.0) + i as i32 * 7) % WISP_FRAMES;
            let src = [frame * WISP_S, 0, WISP_S, WISP_S];
            self.put(Tex::Art(Id::Wisps), src, x - WISP_S / 2, y - WISP_S / 2, false, (w.glow * 255.0) as u8);
        }
    }
}
