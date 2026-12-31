//! Grass and flowers, and the wind that moves them.

use super::{Scene, Tex};
use crate::nature::{BENDS, GRASSES, TUFTS, TUFT_H, TUFT_W};
use crate::noise::{hash, rnd, smooth, FAR};
use crate::theme::theme;
use crate::Id;
use world::{Biome, Kind, Tile, TILE};

impl Scene<'_> {
    /// Grass and flowers grow by themselves on every open stretch of turf.
    pub(super) fn tufts(&mut self, front: bool) {
        if theme(self.lv.biome).boards {
            return;
        }
        let (v, lv) = (self.view, self.lv);
        for ty in v.y.div_euclid(TILE)..=(v.y + v.h) / TILE + 1 {
            for tx in v.x.div_euclid(TILE) - 1..=(v.x + v.w) / TILE + 1 {
                if lv.get(tx, ty) == Tile::Ground && lv.get(tx, ty - 1) == Tile::Air && lv.contains(tx, ty - 1) {
                    self.tuft_tile(tx, ty, front);
                }
            }
        }
    }

    fn tuft_tile(&mut self, tx: i32, ty: i32, front: bool) {
        // The ground round a fire is trodden bare.
        if self.lv.find(Kind::Campfire).is_some_and(|(x, y)| y + 1 == ty && (x - tx).abs() <= 1) {
            return;
        }
        for i in 0..3 {
            let seed = tx * 4 + i;
            // Growth comes in drifts, thick here and thin there.
            let lush = smooth(tx as f32 / 5.0, ty as f32, FAR, 5);
            // Snow leaves only the hardiest showing.
            let thin = if self.lv.biome == Biome::Fjord { 0.5 } else { 1.0 };
            if rnd(seed, ty, 6) > (0.35 + lush * 0.6) * thin || (hash(seed, ty, 7) % 3 == 0) != front {
                continue;
            }
            let sheet = match self.lv.biome {
                Biome::Meadow | Biome::Indoors => Id::Tufts,
                Biome::Swamp => Id::MireTufts,
                Biome::Fjord => Id::FjordTufts,
            };
            let bloom = rnd(seed, ty, 8) < 0.42 * smooth(tx as f32 / 7.0, ty as f32, FAR, 9);
            let (first, count) = if bloom { (GRASSES, TUFTS - GRASSES) } else { (0, GRASSES) };
            let row = first + (hash(seed, ty, 10) % count as u32) as i32;
            let x = tx * TILE + (hash(seed, ty, 11) % 16) as i32;
            let col = self.sway(x as f32, (ty * TILE) as f32);
            let src = [col * TUFT_W, row * TUFT_H, TUFT_W, TUFT_H];
            self.put(Tex::Art(sheet), src, x - TUFT_W / 2, ty * TILE - TUFT_H + 1, false, 255);
            if bloom && sheet == Id::Tufts && hash(seed, ty, 12) % 9 == 0 {
                self.butterfly(x as f32, (ty * TILE) as f32, seed);
            }
        }
    }

    /// Which bend of a swaying picture to show here.
    pub(super) fn sway(&self, x: f32, y: f32) -> i32 {
        ((self.bend(x, y) + BENDS as f32 / 2.0) as i32).clamp(0, BENDS - 1)
    }

    /// Wind rolls across the field; grass also leans away from the hero.
    fn bend(&self, x: f32, y: f32) -> f32 {
        let t = self.view.time;
        let gust = smooth(x / 90.0 - t * 0.9, 0.0, FAR, 13) - 0.35;
        let wind = gust * 4.0 + (t * 2.6 + x * 0.09).sin() * 0.7;
        let push = self.hero.map_or(0.0, |h| {
            let (dx, dy) = (x - h.x, (y - h.y).abs());
            if dx.abs() < 15.0 && dy < 10.0 {
                dx.signum() * (15.0 - dx.abs()) * 0.36
            } else {
                0.0
            }
        });
        if self.view.calm {
            wind * 0.4 + push
        } else {
            wind + push
        }
    }

    fn butterfly(&mut self, x: f32, y: f32, seed: i32) {
        let t = self.view.time * 0.5 + seed as f32;
        let (bx, by) = (x + (t * 1.3).sin() * 26.0 + (t * 3.1).sin() * 6.0, y - 30.0 + (t * 1.9).sin() * 12.0);
        let wing = 2 + ((self.view.time * 9.0) as i32 + seed) % 2;
        self.mote(wing, bx, by, (t * 1.3).cos() < 0.0, 255.0);
    }
}
