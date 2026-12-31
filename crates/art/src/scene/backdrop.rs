//! What lies behind the playfield, and the air in front of it.

use super::{Scene, Tex};
use crate::indoors::{WALL_H, WALL_W};
use crate::noise::rnd;
use crate::sky::SKY_H;
use crate::Id;
use world::Biome;

impl Scene<'_> {
    /// Paints it all, and says which picture was the sky.
    pub(super) fn backdrop(&mut self) -> Id {
        match self.lv.biome {
            Biome::Meadow => self.meadow(),
            Biome::Swamp => self.swamp(),
            Biome::Fjord => self.fjord(),
            Biome::Indoors => self.walls(),
        }
    }

    fn meadow(&mut self) -> Id {
        let (h, t) = (self.view.h as f32, self.view.time);
        // In very tall windows the hills stay close enough to meet the woods.
        let horizon = (h * 0.60).max(h - 330.0);
        self.layer(Id::Sky, horizon - (SKY_H - 60) as f32, 0.0, 0.0);
        self.layer(Id::Clouds, horizon - 218.0, 0.04, t * 2.2);
        self.layer(Id::Peaks, horizon - 142.0, 0.09, 0.0);
        self.layer(Id::Hills, horizon - 58.0, 0.18, 0.0);
        self.layer(Id::Woods, h - 192.0, 0.34, 0.0);
        self.layer(Id::Thicket, h - 192.0, 0.55, 0.0);
        Id::Sky
    }

    /// A wall is part of the room, and moves with it.
    fn walls(&mut self) -> Id {
        let v = self.view;
        for y in (v.y.div_euclid(WALL_H)..=(v.y + v.h).div_euclid(WALL_H)).map(|r| r * WALL_H) {
            for x in (v.x.div_euclid(WALL_W)..=(v.x + v.w).div_euclid(WALL_W)).map(|c| c * WALL_W) {
                self.put(Tex::Art(Id::Timbers), [0, 0, WALL_W, WALL_H], x, y, false, 255);
            }
        }
        Id::Timbers
    }

    fn swamp(&mut self) -> Id {
        let h = self.view.h as f32;
        let horizon = (h * 0.62).max(h - 300.0);
        self.layer(Id::Gloom, horizon - 545.0, 0.02, 0.0);
        self.layer(Id::Fen, horizon - 14.0, 0.10, 0.0);
        self.layer(Id::FarTrees, h - 505.0, 0.16, 0.0);
        self.layer(Id::MidTrees, h - 485.0, 0.32, 0.0);
        self.layer(Id::NearTrees, h - 470.0, 0.52, 0.0);
        Id::Gloom
    }

    fn fjord(&mut self) -> Id {
        let h = self.view.h as f32;
        let horizon = (h * 0.60).max(h - 320.0).round();
        self.layer(Id::Night, horizon - 520.0, 0.01, 0.0);
        self.stars(horizon);
        self.northern_lights(horizon);
        self.layer(Id::FjordPeaks, horizon - 190.0, 0.05, 0.0);
        self.lights_on_water(horizon);
        self.layer(Id::Cliffs, horizon - 196.0, 0.12, 0.0);
        self.layer(Id::FarSpruce, h - 200.0, 0.28, 0.0);
        self.layer(Id::NearSpruce, h - 190.0, 0.50, 0.0);
        Id::Night
    }

    /// Slow flakes, the near ones larger and quicker.
    fn snowfall(&mut self) {
        let (v, t) = (self.view, self.view.time);
        for i in 0..if v.calm { 40 } else { 110 } {
            let near = 0.6 + 0.8 * rnd(i, 2, 15);
            let sway = (t * (0.6 + rnd(i, 3, 15)) + i as f32).sin() * 10.0;
            let (px, py) = (rnd(i, 0, 15) * 1900.0, rnd(i, 1, 15) * 1100.0);
            let x = (px + sway - t * 9.0 * near - v.x as f32 * near).rem_euclid(v.w as f32 + 16.0) - 8.0;
            let y = (py + t * 26.0 * near - v.y as f32 * near).rem_euclid(v.h as f32 + 16.0) - 8.0;
            self.mote(if near > 1.1 { 7 } else { 6 }, x + v.x as f32, y + v.y as f32, false, 90.0 + 150.0 * near);
        }
    }

    /// Sunbeams, mist or snow between the hero and the viewer.
    pub(super) fn weather(&mut self) {
        let (h, t) = (self.view.h as f32, self.view.time);
        match self.lv.biome {
            Biome::Meadow => self.layer(Id::Beams, -20.0, 0.25, t * 3.0),
            Biome::Swamp => {
                self.layer(Id::Mist, h - 176.0, 0.7, t * 5.0);
                self.layer(Id::Mist, h - 130.0, 1.15, 300.0 - t * 8.0);
            }
            Biome::Fjord => self.snowfall(),
            Biome::Indoors => {}
        }
    }

    /// Pollen by day; in the dark fireflies, which blink and are not dimmed.
    pub(super) fn motes(&mut self) {
        if self.lv.biome == Biome::Fjord {
            return;
        }
        let (v, t) = (self.view, self.view.time);
        // Indoors it is only dust, however dark.
        let dark = self.lv.biome == Biome::Swamp;
        for i in 0..36 {
            let (px, py) = (rnd(i, 0, 14) * 900.0, rnd(i, 1, 14) * 600.0);
            let near = 0.8 + 0.5 * rnd(i, 2, 14);
            let x = (px + t * (6.0 + 8.0 * near) - v.x as f32 * near).rem_euclid(v.w as f32 + 16.0) - 8.0;
            let y = (py + (t * 0.7 + i as f32).sin() * 9.0 - t * 3.0 - v.y as f32 * near).rem_euclid(v.h as f32 + 16.0)
                - 8.0;
            let shine = 130.0 + 110.0 * (t * 1.7 + i as f32 * 2.0).sin();
            let shine = if dark { shine * 2.0 - 190.0 } else { shine };
            self.mote(i32::from(dark || i % 7 == 0), x + v.x as f32, y + v.y as f32, false, shine);
        }
    }
}
