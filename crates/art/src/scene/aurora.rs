//! The northern lights. Three curtains, each drawn as hundreds of thin rays
//! whose height, length and brightness drift with time, so they ripple.

use super::{Blit, Scene, Tex};
use crate::fjord_sky::{RAYS, RAY_H, RAY_W, SHINE_H};
use crate::noise::{hash, rnd, smooth, FAR};
use crate::Id;

/// Screen pixels between rays.
const EVERY: i32 = 2;

/// Where one ray hangs, how long it is and how bright, both 0 to 1.
struct Ray {
    hem: f32,
    long: f32,
    glow: f32,
}

impl Scene<'_> {
    /// The lights move slowly, and more slowly still when calm is asked for.
    fn drift(&self) -> f32 {
        self.view.time * if self.view.calm { 0.25 } else { 1.0 }
    }

    fn ray(&self, curtain: i32, x: i32) -> Ray {
        let (t, c) = (self.drift(), curtain as f32);
        // Distances are in screen pixels, so wide windows show more sky.
        let u = x as f32 + self.view.x as f32 * 0.02 + c * 411.0;
        let sway = (u / 118.0 + t * 0.10 + c * 2.0).sin() * 30.0 + (u / 47.0 - t * 0.16).sin() * 11.0;
        // Where the curtain turns edge-on to us, its rays crowd and brighten.
        let turn = ((u / 118.0 + t * 0.10 + c * 2.0).cos() * 0.7 + (u / 47.0 - t * 0.16).cos() * 0.6).abs();
        let streak =
            smooth(u / 9.0 - t * 0.35, c * 5.0, FAR, 971) * 0.65 + smooth(u / 3.1 + t * 0.5, c, FAR, 972) * 0.35;
        // Whole stretches of sky brighten and go dark over half a minute.
        let breath = smooth(u / 260.0 - t * 0.045, c * 3.0 + t * 0.07, FAR, 973);
        let glow = (breath * 2.3 - 0.55).clamp(0.0, 1.0) * (0.30 + 0.60 * turn) * (0.25 + 1.05 * streak);
        Ray { hem: sway, long: (0.15 + 0.45 * turn + 0.6 * streak).min(1.0), glow: glow.min(1.0) }
    }

    pub(super) fn northern_lights(&mut self, horizon: f32) {
        // Furthest first: low and faint, then the great one overhead.
        for (curtain, lift, strength) in [(0, 58.0, 0.5), (1, 138.0, 0.85), (2, 78.0, 1.0)] {
            for x in (0..self.view.w).step_by(EVERY as usize) {
                let r = self.ray(curtain, x);
                let alpha = (r.glow * strength * 255.0) as u8;
                if alpha > 6 {
                    let src = [(r.long * (RAYS - 1) as f32) as i32 * RAY_W + (x / EVERY % 2) * EVERY, 0, EVERY, RAY_H];
                    let y = (horizon - lift + r.hem) as i32 - RAY_H;
                    self.raw(src, x, y, alpha);
                }
            }
        }
    }

    /// The same rays, mirrored as glitter across the fjord.
    pub(super) fn lights_on_water(&mut self, horizon: f32) {
        for x in (0..self.view.w).step_by(EVERY as usize) {
            let (a, b) = (self.ray(1, x), self.ray(2, x));
            let alpha = ((a.glow * 0.5 + b.glow * 0.6).min(1.0) * 190.0) as u8;
            if alpha > 6 {
                let long = (a.long.max(b.long) * (RAYS - 1) as f32) as i32;
                self.raw([long * RAY_W + (x / EVERY % 2) * EVERY, RAY_H, EVERY, SHINE_H], x, horizon as i32 + 1, alpha);
            }
        }
    }

    /// The brightest stars, which twinkle.
    pub(super) fn stars(&mut self, horizon: f32) {
        for i in 0..46 {
            let (x, y) = (
                (rnd(i, 0, 974) * 1900.0) as i32 % self.view.w.max(1),
                horizon as i32 - 90 - (rnd(i, 1, 974) * 330.0) as i32,
            );
            let beat = (self.drift() * (1.2 + rnd(i, 2, 974)) + i as f32).sin();
            let kind = 6 + i32::from(hash(i, 3, 974) % 4 == 0);
            self.out.push(Blit {
                tex: Tex::Art(Id::Motes),
                src: [kind * 8, 0, 8, 8],
                x,
                y,
                flip: false,
                alpha: (170.0 + 80.0 * beat) as u8,
            });
        }
    }

    /// A slice of the aurora picture, placed in screen coordinates.
    fn raw(&mut self, src: [i32; 4], x: i32, y: i32, alpha: u8) {
        self.out.push(Blit { tex: Tex::Art(Id::Aurora), src, x, y, flip: false, alpha });
    }
}
