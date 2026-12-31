//! What is written over the game while it is played.

use super::App;
use art::{palette as pal, Id, ICON};
use macroquad::prelude::*;
use sim::{
    tune::{HEARTS, SIT_DOWN},
    Deed, Item, Near,
};
use stage::Ui;
use world::{Kind, Power, TILE};

impl App {
    /// One sign from the sheet, enlarged `scale` times.
    pub(super) fn icon(&self, which: usize, x: f32, y: f32, scale: f32, alpha: f32) {
        let side = ICON as f32;
        let params = DrawTextureParams {
            source: Some(Rect::new(which as f32 * side, 0.0, side, side)),
            dest_size: Some(vec2(side * scale, side * scale)),
            ..Default::default()
        };
        let tint = Color::new(1.0, 1.0, 1.0, alpha);
        draw_texture_ex(self.screen.texture(Id::Icons), x.round(), y.round(), tint, params);
    }

    /// Hearts, what is in hand, and the powers taken in.
    pub(super) fn hud(&self) {
        let (u, j) = (Ui::unit(), &self.room.play.journey);
        for i in 0..HEARTS {
            let whole = i < j.hearts;
            // The heart just lost shakes.
            let shake = if i == j.hearts && j.hero.hurt < 0.4 { (j.hero.hurt * 60.0).sin() * 2.0 * u } else { 0.0 };
            self.icon(if whole { 3 } else { 4 }, (6.0 + i as f32 * 20.0) * u + shake, 5.0 * u, u, 1.0);
        }
        let dim = if j.held == Item::Candle && !j.flame { 0.5 } else { 1.0 };
        self.icon(j.held as usize, 6.0 * u, 31.0 * u, u, dim);
        for (n, p) in Power::ALL.into_iter().filter(|&p| j.hero.powers.has(p)).enumerate() {
            self.icon(5 + p as usize, (34.0 + n as f32 * 22.0) * u, 31.0 * u, u, 1.0);
        }
    }

    /// What E, or the pipes, would do here.
    pub(super) fn prompt(&self) {
        let (lv, j) = (&self.room.lv, &self.room.play.journey);
        let key = if self.pad.seen() { "talk" } else { "E" };
        let at_grave = lv.find(Kind::Grave).is_some_and(|(x, y)| {
            let (dx, dy) = (j.hero.x - (x * TILE + 8) as f32, j.hero.y - ((y + 1) * TILE) as f32);
            dx.abs() < 60.0 && dy.abs() < 40.0
        });
        if j.doing(Deed::Sit).is_some_and(|t| t > SIT_DOWN) {
            return self.ribbon(&format!("{key}: open your pack. Move to get up."), screen_height() * 0.74);
        }
        if j.deed.is_some_and(|d| d.0 != Deed::Swing) {
            return;
        }
        let sleeping = at_grave && j.ghost.is_none() && j.taken.is_none() && !j.freed.contains(&j.room);
        let text = match j.near(lv) {
            Some(Near::Ghost) => format!("{key}: speak with the ghost"),
            Some(Near::Fire) => format!("{key}: sit by the fire"),
            Some(Near::Flame) => format!("{key}: light the candle"),
            Some(Near::Kindling) => format!("{key}: light the fire"),
            Some(Near::Ashes) => "Cold ashes. A lit candle would wake them.".into(),
            None if sleeping && j.held == Item::Pipes => {
                format!("{}: play the pipes", if self.pad.seen() { "use" } else { "X" })
            }
            None if sleeping => "An old grave. Someone sleeps here who once loved music.".into(),
            None => return,
        };
        self.ribbon(&text, screen_height() * 0.74);
    }

    /// News fades out as its time runs down.
    pub(super) fn tell(&mut self, dt: f32) {
        self.news.1 -= dt;
        if self.news.1 > 0.0 {
            self.ribbon(&self.news.0.clone(), 66.0 * Ui::unit());
        }
    }

    fn ribbon(&self, text: &str, y: f32) {
        let u = Ui::unit();
        let size = 17.0 * u;
        let lines = self.ui.wrap(text, size, screen_width() - 40.0 * u);
        let wide = lines.iter().map(|l| self.ui.width(l, size)).fold(0.0, f32::max) + 22.0 * u;
        let (x, h) = (screen_width() / 2.0, lines.len() as f32 * size + 9.0 * u);
        let shade = art::color::fade(pal::DEEP, 205);
        draw_rectangle((x - wide / 2.0).round(), y, wide, h, stage::color(shade));
        draw_rectangle((x - wide / 2.0).round(), y, wide, u, stage::color(pal::GOLD[0]));
        for (i, line) in lines.iter().enumerate() {
            self.ui.centred(line, x, y + (i as f32 + 0.86) * size + 3.0 * u, size, pal::LIGHT);
        }
    }
}
