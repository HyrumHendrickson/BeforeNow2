//! A level being shown or played.

use crate::settings::Settings;
use art::{
    scene::{compose, Cast, View},
    Art, Terrain,
};
use macroquad::prelude::*;
use stage::{Play, Screen};
use world::{Level, TILE};

/// The least of the level to show, in game pixels, for each view setting.
const LEAST: [(f32, f32); 3] = [(320.0, 240.0), (400.0, 360.0), (560.0, 520.0)];

pub struct Room {
    pub lv: Level,
    pub play: Play,
    terrain: Terrain,
}

impl Room {
    pub fn open(lv: Level, screen: &mut Screen) -> Room {
        screen.forget();
        Room { terrain: Terrain::new(&lv), play: Play::new(&lv), lv }
    }

    /// Draws the room to fill the window. Without a player the camera strolls.
    pub fn draw(&self, art: &Art, screen: &mut Screen, set: &Settings, stroll: Option<f32>) {
        let dpi = screen_dpi_scale();
        let (pw, ph) = (screen_width() * dpi, screen_height() * dpi);
        let (wide, tall) = LEAST[set.view];
        let scale = (ph / tall).min(pw / wide).round().max(1.0);
        let (w, h) = ((pw / scale).ceil() as i32, (ph / scale).ceil() as i32);
        let (mut x, y) = self.play.corner(&self.lv, w, h);
        if let Some(t) = stroll {
            let room = (self.lv.w * TILE - w).max(0) as f32;
            x = (room * (0.5 - 0.5 * (t * if set.calm { 0.0 } else { 0.021 }).cos())) as i32;
        }
        let time = stroll.unwrap_or(self.play.hero.clock);
        let view = View { x, y, w, h, time, calm: set.calm };
        screen.sync(&self.terrain);
        let hero = self.play.shown();
        let cast = Cast { hero: Some(&hero), wisps: &self.play.wisps };
        screen.show(&compose(art, &self.terrain, &self.lv, view, cast), w, h, 0.0, 0.0, scale / dpi);
    }
}
