//! Fire that is thrown: by the hero all at once, and by worse things in
//! mouthfuls.

use crate::color::{fade, step};
use crate::image::{Image, CLEAR};
use crate::noise::{smooth, FAR};
use crate::palette::*;

/// A ball of flame with its tail behind it, flying right.
pub const BALL_W: i32 = 56;
pub const BALL_H: i32 = 36;
pub const BALLS: i32 = 6;
/// The burst, opening and going out.
pub const BLAST: i32 = 144;
pub const BLASTS: i32 = 7;
/// One mouthful, burning down.
pub const PUFF: i32 = 24;
pub const PUFFS: i32 = 6;

pub fn balls() -> Image {
    Image::from_fn(BALL_W * BALLS, BALL_H, |sx, y| {
        let (x, f) = ((sx % BALL_W) as f32 - 38.0, sx / BALL_W);
        let y = y as f32 + 0.5 - BALL_H as f32 / 2.0;
        let lick = smooth((x + f as f32 * 13.0) / 6.0, y / 4.0 + f as f32 * 7.0, FAR, 1750) - 0.5;
        // Round in front, and drawn out behind.
        let long = if x < 0.0 { 34.0 } else { 14.0 };
        let wide = 14.0 * if x < 0.0 { (1.0 + x / 40.0).max(0.05) } else { 1.0 };
        let d = (x / long).hypot(y / wide) - lick * 0.7 * (0.3 - x / 40.0).clamp(0.2, 1.0);
        if d > 1.0 {
            CLEAR
        } else {
            step(&FLAME, 1.12 - d * 0.95)
        }
    })
}

pub fn blasts() -> Image {
    Image::from_fn(BLAST * BLASTS, BLAST, |sx, y| {
        let f = sx / BLAST;
        let t = (f as f32 + 0.6) / BLASTS as f32;
        let (x, y) = ((sx % BLAST) as f32 + 0.5 - 72.0, y as f32 + 0.5 - 72.0);
        let (far, a) = (x.hypot(y), y.atan2(x));
        let lobes = smooth(a.cos() * 2.6 + 9.0, a.sin() * 2.6 + f as f32 * 0.35, FAR, 1752) - 0.5;
        let r = 70.0 * (1.0 - (1.0 - t).powi(3)) * (0.82 + lobes * 0.55);
        // A hole opens in the middle and eats it from inside.
        let hole = 66.0 * ((t - 0.35) / 0.65).max(0.0).powf(0.8) * (0.9 + lobes * 0.6);
        let churn = smooth(x / 9.0, y / 9.0 + f as f32 * 3.0, FAR, 1753) - 0.5;
        if far > r || far < hole {
            return CLEAR;
        }
        let v = 1.18 - far / r * 0.75 - t * 0.55 + churn * 0.5;
        if v < 0.10 {
            fade(DEEP, 150)
        } else {
            step(&FLAME, v)
        }
    })
}

pub fn puffs() -> Image {
    Image::from_fn(PUFF * PUFFS, PUFF, |sx, y| {
        let f = sx / PUFF;
        let (x, y) = ((sx % PUFF) as f32 + 0.5 - 12.0, y as f32 + 0.5 - 12.0);
        let r = [6.5, 9.0, 10.5, 10.0, 8.0, 5.0][f as usize];
        let lick = smooth(x / 4.0 + f as f32 * 5.0, y / 4.0, FAR, 1755) - 0.5;
        let d = x.hypot(y) / r - lick * 0.6;
        if d > 1.0 {
            CLEAR
        } else {
            step(&FLAME, 1.15 - d * 0.7 - f as f32 * 0.10)
        }
    })
}
