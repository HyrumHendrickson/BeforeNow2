//! What is written over the game while it is played.

use super::App;
use art::{palette as pal, Id, HEART, ICON, RIPENING, SPELLS, STAGES};
use macroquad::prelude::*;
use sim::{
    foe::Breed,
    tune::{RIPE, SIT_DOWN},
    Deed, Near,
};
use stage::Ui;
use world::Item;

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

    /// Hearts, and what is in each hand.
    pub(super) fn hud(&self) {
        let (u, j) = (Ui::unit(), &self.room.play.journey);
        // Ten to a row, for those who have found many.
        const ROW: i32 = 10;
        let down = ((j.life - 1) / ROW) as f32 * 18.0;
        // A cut swells its berry in a moment, not at once.
        let shown = (j.sap - (1.0 - j.greened / 0.35).max(0.0)).max(0.0);
        let stage = (shown / RIPE * STAGES as f32) as usize;
        for i in 0..j.life {
            let whole = i < j.hearts;
            // The heart just lost shakes.
            let shake = if i == j.hearts && j.hero.hurt < 0.4 { (j.hero.hurt * 60.0).sin() * 2.0 * u } else { 0.0 };
            self.icon(
                match i {
                    _ if whole => HEART,
                    // Only the next one ripens.
                    _ if i == j.hearts && stage > 0 => RIPENING + stage - 1,
                    _ => HEART + 1,
                },
                (6.0 + (i % ROW) as f32 * 20.0) * u + shake,
                (5.0 + (i / ROW) as f32 * 18.0) * u,
                u,
                1.0,
            );
        }
        for (hand, item) in j.held.iter().take(j.hands()).enumerate() {
            let x = (6.0 + hand as f32 * 30.0) * u;
            // An empty hand is still a hand.
            draw_rectangle(x - u, (30.0 + down) * u, 26.0 * u, 26.0 * u, stage::color(art::color::fade(pal::DEEP, 90)));
            if let Some(item) = *item {
                let away = item == Item::Boomerang && j.boomerang.is_some();
                let dim = if away || (item == Item::Candle && !j.flame) { 0.5 } else { 1.0 };
                self.icon(item as usize, x, (31.0 + down) * u, u, dim);
            }
            if j.hands() > 1 {
                self.ui.text(["X", "V"][hand], x + 17.0 * u, (57.0 + down) * u, 13.0 * u, pal::LIGHT);
            }
        }
        // Incantations stand apart from what is held, once there are any.
        let first = 14.0 + j.hands() as f32 * 30.0;
        for (slot, spell) in j.chant.iter().take(j.slots()).enumerate() {
            let x = (first + slot as f32 * 30.0) * u;
            if j.known.iter().next().is_none() {
                break;
            }
            draw_circle(x + 12.0 * u, (43.0 + down) * u, 13.0 * u, stage::color(art::color::fade(pal::DEEP, 90)));
            if let Some(spell) = *spell {
                self.icon(SPELLS + spell as usize, x, (31.0 + down) * u, u, if j.able(spell) { 1.0 } else { 0.5 });
            }
            self.ui.text(["Q", "R"][slot], x + 18.0 * u, (57.0 + down) * u, 13.0 * u, pal::LIGHT);
        }
    }

    /// How much is left in whatever great thing is being fought.
    pub(super) fn rival(&self) {
        let Some((breed, left)) = self.room.play.journey.rival() else { return };
        let u = Ui::unit();
        let (w, x, y) = (220.0 * u, screen_width() / 2.0, screen_height() - 22.0 * u);
        let bar = |wide: f32, c| draw_rectangle((x - w / 2.0).round(), y, wide, 6.0 * u, stage::color(c));
        draw_rectangle((x - w / 2.0).round() - u, y - u, w + 2.0 * u, 8.0 * u, stage::color(pal::DEEP));
        bar(w, pal::GNEISS[1]);
        let (name, tint) = match breed {
            Breed::Leviathan => ("the leviathan", pal::WISP[1]),
            Breed::Elder => ("the elder tree", pal::GRASS[4]),
            _ => ("the troll", pal::FLAME[2]),
        };
        bar(w * left, tint);
        self.ui.centred(name, x, y - 5.0 * u, 16.0 * u, pal::LIGHT);
    }

    /// What E, or the pipes, would do here.
    pub(super) fn prompt(&self) {
        let (lv, j) = (&self.room.lv, &self.room.play.journey);
        let key = if self.pad.seen() { "talk" } else { "E" };
        if j.doing(Deed::Sit).is_some_and(|t| t > SIT_DOWN) {
            return self.ribbon(&format!("{key}: open your pack. Move to get up."), screen_height() * 0.74);
        }
        if j.deed.is_some_and(|d| d.0 != Deed::Swing) {
            return;
        }
        let sleeping = j.ghost.is_none() && j.taken.is_none() && j.sleeper(lv, 60.0).is_some();
        let pipes = j.held.iter().position(|&h| h == Some(Item::Pipes));
        let dreamer = j.dreamer(70.0).map(|i| j.foes[i].breed);
        let stone = dreamer.is_some();
        let text = match j.near(lv) {
            Some(Near::Ghost) => format!("{key}: speak with the ghost"),
            Some(Near::Door) => format!("{key}: go through"),
            Some(Near::Lock) => format!("{key}: turn the key"),
            Some(Near::Shut) if j.pack.has(Item::Key) => "Locked. You would need the key in your hand.".into(),
            Some(Near::Shut) => "Locked. Somewhere there is a key.".into(),
            Some(Near::Fire) => format!("{key}: sit by the fire"),
            Some(Near::Flame) => format!("{key}: light the candle"),
            Some(Near::Kindling) => format!("{key}: light the fire"),
            Some(Near::Ashes) => "Cold ashes. A lit candle would wake them.".into(),
            None if (sleeping || stone) && pipes.is_some() => {
                let keys = if self.pad.seen() { ["use", "use 2"] } else { ["X", "V"] };
                format!("{}: play the pipes", keys[pipes.unwrap_or(0)])
            }
            None if sleeping => "An old grave. Someone sleeps here who once loved music.".into(),
            None if dreamer == Some(Breed::Leviathan) => {
                "No wind, no frogs, not one ring on the water. It is listening.".into()
            }
            None if dreamer == Some(Breed::Elder) => {
                "It leans a little, as if to hear better. Nothing grows in its shade.".into()
            }
            None if stone => "He sat down here one night, and the sun came up. They say his kind love music.".into(),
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
