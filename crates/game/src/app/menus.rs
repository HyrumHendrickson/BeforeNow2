//! Title, settings and pause.

use super::{App, Mode};
use art::{palette as pal, Id};
use macroquad::prelude::*;
use stage::{color, Ui};

impl App {
    pub(super) fn title(&mut self) {
        Ui::shade(0.18);
        let (u, sw, sh) = (Ui::unit(), screen_width(), screen_height());
        let logo = self.art.get(Id::Logo);
        let fit = u.min(sw / logo.w as f32); // The narrowest phones need it a little smaller.
        let (w, h) = (logo.w as f32 * fit, logo.h as f32 * fit);
        let y = sh * 0.08;
        let params = DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() };
        draw_texture_ex(self.screen.texture(Id::Logo), ((sw - w) / 2.0).round(), y.round(), WHITE, params);
        let mut items = vec!["play".to_string(), "settings".into()];
        if cfg!(not(target_arch = "wasm32")) {
            items.push("quit".into());
        }
        let top = y + h + 16.0 * u;
        Ui::plate(sw / 2.0, top - 6.0 * u, 150.0 * u, (items.len() as f32 * 25.0 + 14.0) * u);
        match self.ui.list(&items, &mut self.row, sw / 2.0, top) {
            Some((0, _)) => self.choose_journey(),
            Some((1, _)) => self.go(Mode::Settings { paused: false }),
            Some(_) => self.quit = true,
            None => {}
        }
    }

    pub(super) fn settings(&mut self, paused: bool) {
        let rows = self.set.rows();
        let chosen = self.menu("settings", &rows);
        let leave = self.ui.nav.back || chosen.is_some_and(|(i, way)| !self.set.turn(i, way));
        if leave {
            self.go(if paused { Mode::Paused } else { Mode::Title });
        }
    }

    pub(super) fn pause(&mut self) {
        let items = ["carry on", "go back to the last fire", "settings", "title"].map(String::from);
        let name = self.room.lv.name.clone();
        match self.menu(&name, &items) {
            Some((0, _)) => self.resume(),
            Some((1, _)) => {
                self.wake();
                self.resume();
            }
            Some((2, _)) => self.go(Mode::Settings { paused: true }),
            Some(_) => self.go(Mode::Title),
            None if self.ui.nav.back || self.ui.nav.pause => self.resume(),
            None => {}
        }
    }

    pub(super) fn menu(&mut self, heading: &str, items: &[String]) -> Option<(usize, i32)> {
        Ui::shade(0.55);
        let (u, x) = (Ui::unit(), screen_width() / 2.0);
        let top = (screen_height() - (items.len() as f32 * 25.0 + 50.0) * u) / 2.0;
        self.ui.centred(heading, x, top + 28.0 * u, 34.0 * u, pal::LIGHT);
        draw_rectangle(x - 40.0 * u, top + 38.0 * u, 80.0 * u, u, color(pal::GOLD[1]));
        self.ui.list(items, &mut self.row, x, top + 50.0 * u)
    }
}
