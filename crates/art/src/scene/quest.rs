//! The hero and what they carry; fires, and the light in a well.

use super::{Scene, Tex};
use crate::gear::HAND;
use crate::hero::{look, Look, FEET, SIZE};
use crate::noise::{rnd, smooth, FAR};
use crate::relics::{CAMP_FRAMES, CAMP_H, CAMP_W};
use crate::well::{SHAFT_H, SHAFT_W};
use crate::Id;
use sim::{
    tune::{DASH_TIME, DAZE, HIDDEN, KINDLE, POUR, WELL_RIM},
    Deed, Hero, Item, Journey,
};
use std::f32::consts::PI;
use world::TILE;

/// The share of a stoop at which the flame passes from one to the other.
const TAKES: f32 = 0.45;

impl Scene<'_> {
    pub(super) fn wanderer(&mut self, alpha: u8) {
        let Some(h) = self.hero else { return };
        // Hurt, they flicker; or merely fade, for those who asked for calm.
        let hidden = h.hurt < DAZE && (self.view.calm || (h.hurt * 14.0) as i32 % 2 == 0);
        let alpha = if hidden { alpha / 3 } else { alpha };
        let deed = self.cast.journey.and_then(|j| j.deed);
        // They come out of a waterfall by degrees.
        let alpha = match deed {
            Some((Deed::Pour(_), t)) => (alpha as f32 * ((t - HIDDEN) / POUR).clamp(0.0, 1.0)) as u8,
            _ => alpha,
        };
        // Whatever is held is part of the pose, and moves with it.
        let Look { id, src, shift } = look(h, self.view.time, deed);
        self.clip = self.lip();
        let (x, y) = (h.x.round() as i32 - src[2] / 2, h.y.round() as i32 - (src[3] - SIZE) - FEET);
        let left = h.facing < 0.0;
        if h.dashing > 0.0 {
            // Red shadows of where they have just been.
            for k in 1..4 {
                let back = (h.facing * k as f32 * 15.0 * (1.0 - h.dashing / DASH_TIME * 0.5)) as i32;
                self.put(Tex::Art(id), src, x - back, y, left, 130 - k as u8 * 32);
            }
        }
        self.carried(h, true, shift, alpha);
        self.put(Tex::Art(id), src, x, y, left, alpha);
        self.carried(h, false, shift, alpha);
        self.clip = None;
        self.stir(h);
        if h.leapt < 0.35 {
            for i in 0..10 {
                let (t, a) = (h.leapt / 0.35, i as f32 / 10.0 * std::f32::consts::TAU);
                let (dx, dy) = (a.cos() * (6.0 + t * 20.0), a.sin() * (2.0 + t * 6.0) + t * 14.0);
                self.mote(1, h.x + dx, h.y + 6.0 + dy, false, 255.0 * (1.0 - t));
            }
        }
    }

    /// The item in hand, or its part that lies behind the hero.
    fn carried(&mut self, h: &Hero, behind: bool, shift: (i32, i32), alpha: u8) {
        let Some(j) = self.cast.journey else { return };
        let (hx, hy, left) = (h.x.round() as i32, h.y.round() as i32, h.facing < 0.0);
        let way = if left { -1 } else { 1 };
        let bob = if h.grounded && h.vx.abs() > 25.0 { ((h.stride / 7.0).sin() * 1.2).round() as i32 } else { 0 };
        let hand = |s: &mut Self, cell: i32, dx: i32, dy: i32, flip: bool, a: u8| {
            s.put(
                Tex::Art(Id::InHand),
                [cell * HAND, 0, HAND, HAND],
                hx - HAND / 2 + (dx + shift.0) * way,
                hy + dy + bob + shift.1,
                flip,
                a,
            );
        };
        match (j.held, behind) {
            (Item::Sword, true) if j.doing(Deed::Swing).is_none() => hand(self, 3, 0, -42, !left, alpha),
            (Item::Pipes, false) if j.doing(Deed::Tune).is_some() => {
                hand(self, 2, 2, -39, left, alpha);
                self.music(h, j.doing(Deed::Tune).unwrap_or(0.0));
            }
            (Item::Pipes, false) => hand(self, 1, 0, -30, left, alpha),
            (Item::Candle, false) => {
                // Stooping, the wick is held right into the fire.
                let t = j.doing(Deed::Kindle).or(j.doing(Deed::Catch)).unwrap_or(0.0) / KINDLE;
                let dip = (t * PI).sin().max(0.0).sqrt();
                let (dx, dy) = (6 + (dip * 6.0) as i32, -36 + (dip * 5.0) as i32);
                hand(self, 0, dx, dy, left, alpha);
                if j.flame && j.doing(Deed::Catch).is_none_or(|_| t > TAKES) {
                    let f = 4 + self.beat(9.0) % 3;
                    hand(self, f, dx, dy, left, alpha);
                    let (x, y) = (hx + way * (dx + 4 + shift.0), hy + dy + 5 + shift.1);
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
        // It catches when the candle reaches it, not before.
        let coming = |j: &Journey| j.doing(Deed::Kindle).is_some_and(|t| t < KINDLE * TAKES);
        if !self.cast.journey.is_none_or(|j| j.fire_burns() && !coming(j)) {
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
        self.shine(Id::Firelight, x, foot - 18, glow as u8, 230.0);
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

    /// Light standing in a well that leads somewhere.
    pub(super) fn well_light(&mut self, x: i32, foot: i32) {
        let rim = foot - WELL_RIM as i32;
        let pulse = 190.0 + 50.0 * (self.view.time * 1.6 + x as f32).sin();
        let src = [0, 0, SHAFT_W, SHAFT_H];
        self.put(Tex::Art(Id::WellLight), src, x - SHAFT_W / 2, rim + 4 - SHAFT_H, false, pulse as u8);
        self.light(x as f32, rim as f32 - 8.0, 78.0, pulse / 290.0);
        for i in 0..6 {
            let t = (self.view.time * 0.22 + rnd(i, x, 40)).fract();
            let sx = x as f32 + (rnd(i, x, 41) - 0.5) * 26.0;
            self.mote(1, sx, rim as f32 - t * 58.0, false, 220.0 * (t * 3.0).min(1.0 - t).max(0.0));
        }
    }

    /// The height below which a hero in a well is hidden by its near side.
    fn lip(&self) -> Option<i32> {
        let Some((Deed::Sink(c) | Deed::Climb(c), _)) = self.cast.journey?.deed else { return None };
        self.lv.way(c).map(|e| (e.y + 1) * TILE - WELL_RIM as i32 + 3)
    }

    /// Small things thrown up round the hero by what they do.
    fn stir(&mut self, h: &Hero) {
        match self.cast.journey.and_then(|j| j.deed) {
            Some((Deed::Sink(_), t)) if t > 0.2 => {
                if let Some(lip) = self.lip() {
                    let t = t - 0.2;
                    for i in 0..12 {
                        let (side, lift) = ((rnd(i, 0, 42) - 0.5) * 70.0, 90.0 + 90.0 * rnd(i, 1, 42));
                        let dy = 330.0 * t * t - lift * t;
                        self.mote(9, h.x + side * t, lip as f32 - 2.0 + dy.min(0.0), false, 235.0);
                    }
                }
            }
            // Sparks, as the flame passes over.
            Some((Deed::Kindle | Deed::Catch, t)) if t > KINDLE * TAKES => {
                let s = (t / KINDLE - TAKES) / (1.0 - TAKES);
                for i in 0..12 {
                    let (side, up) = ((rnd(i, 0, 44) - 0.5) * 40.0, 14.0 + 26.0 * rnd(i, 1, 44));
                    let (x, y) = (h.x + h.facing * 21.0 + side * s, h.y - 22.0 - up * s);
                    self.mote(1, x, y, false, 255.0 * (1.0 - s));
                }
            }
            // Warmth going in, as the hearts mend.
            Some((Deed::Sit, t)) if t > 0.0 && t < 1.7 => {
                for i in 0..14 {
                    let s = (t - rnd(i, 0, 43) * 0.8) / 0.9;
                    if (0.0..1.0).contains(&s) {
                        let x = h.x + (rnd(i, 1, 43) - 0.5) * 34.0 + (s * 6.0 + i as f32).sin() * 2.0;
                        self.mote(1, x, h.y - 4.0 - s * 38.0, false, 255.0 * (s * PI).sin());
                    }
                }
            }
            _ => {}
        }
        // Fresh out of water, they drip.
        if h.splash < 1.1 && !h.wet {
            for i in 0..14 {
                let t = h.splash - rnd(i, 0, 45) * 0.7;
                if (0.0..0.4).contains(&t) {
                    let (x, y) = (h.x + (rnd(i, 1, 45) - 0.5) * 22.0, h.y - 8.0 - 26.0 * rnd(i, 2, 45));
                    self.mote(9, x, (y + 260.0 * t * t).min(h.y), false, 235.0);
                }
            }
        }
    }
}
