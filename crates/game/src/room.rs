//! A level being shown or played.

use crate::settings::Settings;
use art::{
    scene::{compose, Cast, View},
    Art, Terrain,
};
use macroquad::prelude::*;
use sim::Journey;
use stage::{Play, Screen};
use world::{End, Level, Links, TILE};

/// The least of the level to show, in game pixels, for each view setting.
const LEAST: [(f32, f32); 3] = [(320.0, 240.0), (400.0, 360.0), (560.0, 520.0)];

pub struct Room {
    pub lv: Level,
    pub play: Play,
    /// Doors that lead somewhere, which are drawn alight.
    open: Vec<char>,
    terrain: Terrain,
}

impl Room {
    pub fn open(lv: Level, journey: Journey, links: &Links, screen: &mut Screen) -> Room {
        let mut room = Room { terrain: Terrain::new(&lv), play: Play::new(journey), open: vec![], lv };
        room.show(links, screen);
        room
    }

    /// Puts another level round the same journey. `arrive` says where in it.
    pub fn travel(&mut self, lv: Level, links: &Links, screen: &mut Screen, arrive: impl Fn(&mut Journey, &Level)) {
        self.terrain = Terrain::new(&lv);
        self.lv = lv;
        arrive(&mut self.play.journey, &self.lv);
        self.play.cut();
        self.show(links, screen);
    }

    fn show(&mut self, links: &Links, screen: &mut Screen) {
        let leads = |c: char| links.beyond(&End::new(&self.play.journey.room, c)).is_some();
        self.open = self.lv.doors().map(|d| d.0).filter(|&c| leads(c)).collect();
        screen.forget();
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
        let time = stroll.unwrap_or(self.play.journey.hero.clock);
        let view = View { x, y, w, h, time, calm: set.calm, bright: false };
        screen.sync(&self.terrain);
        let hero = self.play.shown();
        let cast = Cast {
            hero: Some(&hero),
            wisps: &self.play.journey.wisps,
            journey: Some(&self.play.journey),
            open: &self.open,
        };
        screen.show(&compose(art, &self.terrain, &self.lv, view, cast), w, h, 0.0, 0.0, scale / dpi);
    }
}
