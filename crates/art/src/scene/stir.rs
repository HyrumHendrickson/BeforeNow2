//! Small things thrown up round the hero by what they do and what they meet.

use super::{quest::TAKES, Scene};
use crate::gear::HEART;
use crate::noise::rnd;
use crate::Id;
use sim::{
    tune::{KINDLE, SHOW},
    Deed, Find, Hero,
};
use std::f32::consts::{PI, TAU};
use world::TILE;

impl Scene<'_> {
    /// Small things thrown up round the hero by what they do.
    pub(super) fn stir(&mut self, h: &Hero) {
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
        if let Some((find, t)) = self.cast.journey.and_then(|j| j.find) {
            let sign = if let Find::Item(i) = find { i as usize } else { HEART };
            self.held_up(h, sign, t);
        }
        self.greening(h);
        self.sparks_and_bubbles(h);
        self.drips(h);
    }

    /// A find hangs over them for a moment, wherever they are off to.
    fn held_up(&mut self, h: &Hero, sign: usize, t: f32) {
        let k = (t / 0.22).min(1.0);
        let fade = ((SHOW - t) / 0.25).clamp(0.0, 1.0);
        let still = self.cast.journey.is_some_and(|j| j.doing(Deed::Show).is_some());
        let x = h.x + if still { h.facing * 7.0 } else { 0.0 };
        let y = h.y - 30.0 - 26.0 * k * (2.0 - k);
        self.shine(Id::Glow, x as i32, y as i32, (fade * 235.0) as u8, 120.0);
        self.sign(sign, x.round() as i32, y.round() as i32, (fade * 255.0) as u8);
        for i in 0..16 {
            let a = i as f32 / 16.0 * TAU + t * 0.8;
            let far = 17.0 + ((t * 1.4 + rnd(i, 0, 48)).fract()) * 15.0;
            self.mote(1, x + a.cos() * far, y + a.sin() * far, false, fade * 255.0 * (1.0 - (far - 17.0) / 15.0));
        }
    }

    /// What a cut gives back: leaves, from the blade to the heart.
    fn greening(&mut self, h: &Hero) {
        let Some(t) = self.cast.journey.map(|j| j.greened / 0.5).filter(|&t| t < 1.0) else { return };
        for i in 0..9 {
            let s = (t * 1.5 - rnd(i, 0, 62) * 0.5).clamp(0.0, 1.0);
            let from = (h.x + h.facing * (34.0 + 10.0 * rnd(i, 1, 62)), h.y - 12.0 - 26.0 * rnd(i, 2, 62));
            let (x, y) = (from.0 + (h.x - from.0) * s * s, from.1 + (h.y - 20.0 - from.1) * s);
            self.mote(4, x, y - (s * PI).sin() * 10.0, i % 2 == 0, 255.0 * (1.0 - s.powi(4)));
        }
    }

    /// What a shield strikes from whatever it stops, and breath going up.
    fn sparks_and_bubbles(&mut self, h: &Hero) {
        if h.parried < 0.22 {
            let t = h.parried / 0.22;
            for i in 0..9 {
                let a = (rnd(i, (self.view.time * 9.0) as i32, 49) - 0.5) * 2.6;
                let (x, y) = (h.x + h.facing * (17.0 + a.cos() * t * 22.0), h.y - 17.0 + a.sin() * (6.0 + t * 20.0));
                self.mote(1, x, y, false, 255.0 * (1.0 - t));
            }
        }
        let gasps = if h.drowning > 0.0 {
            12
        } else if h.deep {
            4
        } else {
            0
        };
        for i in 0..gasps {
            let t = (self.view.time * 1.1 + rnd(i, 0, 50)).fract();
            let x = h.x + h.facing * 5.0 + (rnd(i, 1, 50) - 0.5) * 14.0 + (t * 9.0 + i as f32).sin() * 2.0;
            let y = h.y - 26.0 - t * 30.0;
            if self.lv.water_top(x as i32 / TILE, y as i32 / TILE).is_some_and(|top| y > (top * TILE + 5) as f32) {
                self.mote(9, x, y, false, 230.0 * (1.0 - t * 0.5));
            }
        }
    }

    /// Fresh out of water, they drip.
    fn drips(&mut self, h: &Hero) {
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
