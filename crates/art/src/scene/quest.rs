//! The hero and what they carry; fires, ghosts, and the light in a gateway.

use super::{Scene, Tex};
use crate::gear::{HAND, SLASH, SLASH_FRAMES};
use crate::ghost::{GHOST_FRAMES, GHOST_H, GHOST_W, MIDDLE};
use crate::hero::{frame, FEET, SIZE};
use crate::noise::{rnd, smooth, FAR};
use crate::relics::{CAMP_FRAMES, CAMP_H, CAMP_W};
use crate::Id;
use sim::{
    tune::{DASH_TIME, DAZE, RISE, SWING},
    Hero, Item,
};
use world::{Kind, TILE};

impl Scene<'_> {
    pub(super) fn wanderer(&mut self, alpha: u8) {
        let Some(h) = self.hero else { return };
        // Hurt, they flicker; or merely fade, for those who asked for calm.
        let hidden = h.hurt < DAZE && (self.view.calm || (h.hurt * 14.0) as i32 % 2 == 0);
        let alpha = if hidden { alpha / 3 } else { alpha };
        let src = [frame(h, self.view.time) * SIZE, 0, SIZE, SIZE];
        let (x, y) = (h.x.round() as i32 - SIZE / 2, h.y.round() as i32 - FEET);
        let left = h.facing < 0.0;
        if h.dashing > 0.0 {
            // Red shadows of where they have just been.
            for k in 1..4 {
                let back = (h.facing * k as f32 * 15.0 * (1.0 - h.dashing / DASH_TIME * 0.5)) as i32;
                self.put(Tex::Art(Id::Hero), src, x - back, y, left, 130 - k as u8 * 32);
            }
        }
        self.carried(h, true, alpha);
        self.put(Tex::Art(Id::Hero), src, x, y, left, alpha);
        self.carried(h, false, alpha);
        if h.leapt < 0.35 {
            for i in 0..10 {
                let (t, a) = (h.leapt / 0.35, i as f32 / 10.0 * std::f32::consts::TAU);
                let (dx, dy) = (a.cos() * (6.0 + t * 20.0), a.sin() * (2.0 + t * 6.0) + t * 14.0);
                self.mote(1, h.x + dx, h.y + 6.0 + dy, false, 255.0 * (1.0 - t));
            }
        }
    }

    /// The item in hand, or its part that lies behind the hero.
    fn carried(&mut self, h: &Hero, behind: bool, alpha: u8) {
        let Some(j) = self.cast.journey else { return };
        let (hx, hy, left) = (h.x.round() as i32, h.y.round() as i32, h.facing < 0.0);
        let way = if left { -1 } else { 1 };
        let bob = if h.grounded && h.vx.abs() > 25.0 { ((h.stride / 7.0).sin() * 1.2).round() as i32 } else { 0 };
        let hand = |s: &mut Self, cell: i32, dx: i32, dy: i32, flip: bool, a: u8| {
            s.put(Tex::Art(Id::InHand), [cell * HAND, 0, HAND, HAND], hx - HAND / 2 + dx * way, hy + dy + bob, flip, a);
        };
        match (j.held, behind) {
            (Item::Sword, true) if j.swing.is_none() => hand(self, 3, 0, -42, !left, alpha),
            (Item::Sword, false) => {
                if let Some(t) = j.swing {
                    let f = ((t / SWING * SLASH_FRAMES as f32) as i32).min(SLASH_FRAMES - 1);
                    let x = if left { hx - (SLASH - 34) - 2 } else { hx - 34 + 2 };
                    self.put(Tex::Art(Id::Slash), [f * SLASH, 0, SLASH, SLASH], x, hy - 66, left, alpha);
                }
            }
            (Item::Pipes, false) if j.tune.is_some() => {
                hand(self, 2, 2, -39, left, alpha);
                self.music(h, j.tune.unwrap_or(0.0));
            }
            (Item::Pipes, false) => hand(self, 1, 0, -30, left, alpha),
            (Item::Candle, false) => {
                hand(self, 0, 6, -36, left, alpha);
                if j.flame {
                    let f = 4 + self.beat(9.0) % 3;
                    hand(self, f, 6, -36, left, alpha);
                    let (x, y) = (hx + way * 10, hy - 31);
                    let flicker = 200.0 + 45.0 * smooth(self.view.time * 6.0, 7.0, FAR, 37);
                    self.put(Tex::Art(Id::Glow), [0, 0, 128, 128], x - 64, y - 64, false, flicker as u8);
                }
            }
            _ => {}
        }
    }

    fn music(&mut self, h: &Hero, t: f32) {
        for i in 0..7 {
            let age = t - i as f32 * 0.24;
            if (0.0..1.2).contains(&age) {
                let x = h.x + h.facing * (14.0 + age * 26.0) + (age * 6.0 + i as f32).sin() * 5.0;
                let y = h.y - 30.0 - age * 34.0 - rnd(i, 0, 38) * 8.0;
                let src = [(7 + i % 2) * HAND, 0, HAND, HAND];
                let fade = 255.0 * (1.0 - age / 1.2);
                self.put(Tex::Art(Id::InHand), src, x as i32 - HAND / 2, y as i32 - HAND / 2, false, fade as u8);
            }
        }
    }

    pub(super) fn campfire(&mut self, x: i32, foot: i32) {
        if !self.cast.journey.is_none_or(|j| j.fire_burns()) {
            // A last thread of smoke, so that a dead fire can be found.
            for i in 0..5 {
                let t = (self.view.time * 0.12 + i as f32 / 5.0).fract();
                let sway = (t * 9.0 + i as f32).sin() * 3.0;
                self.mote(5, x as f32 + sway, foot as f32 - 14.0 - t * 46.0, false, 170.0 * (1.0 - t));
            }
            return;
        }
        let f = self.beat(if self.view.calm { 7.0 } else { 12.0 }) % CAMP_FRAMES;
        let glow = 205.0 + 40.0 * smooth(self.view.time * 4.0, x as f32, FAR, 39);
        self.put(Tex::Art(Id::Firelight), [0, 0, 160, 160], x - 80, foot - 98, false, glow as u8);
        self.put(
            Tex::Art(Id::CampFlame),
            [f * CAMP_W, 0, CAMP_W, CAMP_H],
            x - CAMP_W / 2,
            foot - CAMP_H - 7,
            false,
            255,
        );
        for i in 0..6 {
            let t = (self.view.time * 0.45 + i as f32 / 6.0).fract();
            let sway = (t * 7.0 + i as f32 * 2.0).sin() * 7.0;
            self.mote(1, x as f32 + sway, foot as f32 - 28.0 - t * 52.0, false, 230.0 * (1.0 - t));
        }
    }

    /// Light between the stones of a gate that leads somewhere.
    pub(super) fn gateway(&mut self, x: i32, foot: i32) {
        let pulse = 190.0 + 50.0 * (self.view.time * 1.6 + x as f32).sin();
        self.put(Tex::Art(Id::GateLight), [0, 0, 28, 68], x - 14, foot - 66, false, pulse as u8);
        for i in 0..5 {
            let t = (self.view.time * 0.22 + rnd(i, x, 40)).fract();
            let sx = x as f32 + (rnd(i, x, 41) - 0.5) * 30.0;
            self.mote(1, sx, foot as f32 - 4.0 - t * 62.0, false, 220.0 * (t * 3.0).min(1.0 - t).max(0.0));
        }
    }

    pub(super) fn ghost(&mut self) {
        let Some(t) = self.cast.journey.and_then(|j| j.ghost) else { return };
        let (Some((cx, cy)), Some(power)) = (self.lv.find(Kind::Grave), self.lv.ghost) else { return };
        let up = (t / RISE).min(1.0);
        let ease = up * up * (3.0 - 2.0 * up);
        let bob = (self.view.time * 1.7).sin() * 3.0;
        let (x, foot) = (cx * TILE + TILE / 2, (cy + 1) * TILE);
        let y = foot - 134 + ((1.0 - ease) * 70.0 + bob * ease) as i32;
        self.dusk(ease);
        let shine = (ease * (205.0 + 40.0 * (self.view.time * 2.3).sin())) as u8;
        self.put(Tex::Art(Id::Ghostlight), [0, 0, 112, 112], x - 56, y - 14, false, shine);
        let src = [
            self.beat(if self.view.calm { 4.0 } else { 9.0 }) % GHOST_FRAMES * GHOST_W,
            power as i32 * GHOST_H,
            GHOST_W,
            GHOST_H,
        ];
        // They turn to look at whoever called them.
        let left = self.hero.is_some_and(|h| h.x < x as f32);
        let mid = MIDDLE[power as usize];
        let from = if left { GHOST_W - mid } else { mid };
        self.put(Tex::Art(Id::Ghost), src, x - from, y, left, (ease * 255.0) as u8);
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
