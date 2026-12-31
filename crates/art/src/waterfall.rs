//! Where a well comes out: water pouring from a heap of broken rock, with a
//! hollow behind it. The rock is painted once for each country; the water is
//! the same everywhere, and never still.

use crate::color::{fade, step};
use crate::image::{Image, CLEAR};
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::relics::each;
use crate::shape::{fill, Pt};
use crate::theme::Theme;
use std::f32::consts::TAU;

pub const ROCKS_W: i32 = 88;
pub const ROCKS_H: i32 = 128;
const MID: f32 = ROCKS_W as f32 / 2.0;

/// Each rock: its middle, from the middle of the ground, and its size. Great
/// slabs lean at the back; smaller ones have come to rest against them.
const HEAP: [(f32, f32, f32, f32); 14] = [
    (-20.0, -78.0, 19.0, 37.0),
    (22.0, -62.0, 20.0, 41.0),
    (3.0, -108.0, 27.0, 13.0),
    (-17.0, -101.0, 12.0, 15.0),
    (24.0, -94.0, 13.0, 11.0),
    (-27.0, -36.0, 17.0, 29.0),
    (17.0, -72.0, 9.0, 12.0),
    (-15.0, -56.0, 8.0, 11.0),
    (28.0, -25.0, 17.0, 25.0),
    (-19.0, -16.0, 12.0, 17.0),
    (17.0, -9.0, 10.0, 11.0),
    (-34.0, -8.0, 11.0, 11.0),
    (37.0, -5.0, 8.0, 8.0),
    (-14.0, -4.0, 8.0, 6.0),
];

pub fn rocks() -> Image {
    each(ROCKS_W, ROCKS_H, |img, th| {
        let base = (ROCKS_H - 2) as f32;
        // The hollow behind the water.
        img.rect(MID as i32 - 17, 22, 34, ROCKS_H - 24, th.deep);
        for (i, &(x, y, rx, ry)) in HEAP.iter().enumerate() {
            slab(img, th, (MID + x, base + y), (rx, ry), 1430 + i as u32);
        }
        for x in 2..ROCKS_W - 2 {
            for k in 0..(smooth(x as f32 / 4.0, 1.0, FAR, 1445) * 10.0) as i32 - 2 {
                img.put(x, ROCKS_H - 1 - k, step(th.turf, 0.42 + 0.09 * k as f32));
            }
        }
    })
}

fn slab(img: &mut Image, th: &Theme, at: Pt, r: Pt, seed: u32) {
    // Broken corners, not curves: few sides, unevenly spaced.
    let shape: Vec<Pt> = (0..8)
        .map(|i| ((i as f32 + rnd(i, 1, seed) * 0.75) / 8.0 * TAU, 0.86 + 0.26 * rnd(i, 0, seed)))
        .map(|(a, k)| (at.0 + a.cos() * r.0 * k, at.1 + a.sin() * r.1 * k))
        .collect();
    let mut one = Image::new(img.w, img.h);
    let lean = rnd(0, 2, seed) - 0.5;
    fill(&mut one, &shape, |x, y, u, v| {
        // Two faces meet along a ridge, and cracks run down them.
        let turned = u + (v - 0.5) * lean > 0.55;
        let grain = (smooth(x as f32 / 4.0, y as f32 / 7.0, FAR, seed) - 0.5) * 0.30;
        let crack = (smooth(x as f32 / 2.2, y as f32 / 15.0, FAR, seed + 20) - 0.5).abs() < 0.018;
        let v = 0.86 - f32::from(turned) * 0.30 - v * 0.30 + grain;
        step(th.rock, if crack { v - 0.34 } else { v })
    });
    // Moss, or snow, lies on whatever faces the sky.
    for x in 0..img.w {
        let Some(top) = (0..img.h).find(|&y| one.get(x, y)[3] > 0) else { continue };
        let flat = 1.0 - ((x as f32 - at.0) / r.0).abs();
        for k in 0..(smooth(x as f32 / 5.0, 0.0, FAR, seed + 40) * 9.0 * flat.max(0.0).sqrt()) as i32 {
            one.put(x, top + k, step(th.turf, 0.94 - 0.12 * k as f32));
        }
    }
    one.outline(th.deep);
    img.stamp(&one, 0, 0);
}

pub const FALL_W: i32 = 52;
pub const FALL_H: i32 = 116;
pub const FALL_FRAMES: i32 = 12;

/// The water, streaming over the lip and breaking on the ground.
pub fn cascade() -> Image {
    Image::from_fn(FALL_W * FALL_FRAMES, FALL_H, |sx, y| {
        let (x, f) = ((sx % FALL_W) as f32 + 0.5 - FALL_W as f32 / 2.0, sx / FALL_W);
        let turn = f as f32 / FALL_FRAMES as f32;
        let down = y as f32 / FALL_H as f32;
        // Streaks: long and thin, and one cell further down in every frame.
        let run = y as f32 / 10.0 - f as f32;
        let streak = smooth(run, x / 1.7, FALL_FRAMES, 1450) * 0.65 + smooth(run, x / 5.0, FALL_FRAMES, 1451) * 0.35;
        // It breaks into foam that jumps and falls back.
        let boil = smooth(x / 4.0, (TAU * turn).sin() * 1.3, FAR, 1452) * 0.6
            + smooth(x / 3.0, (TAU * turn).cos() * 1.3, FAR, 1453) * 0.4;
        let spray = (1.0 - (x / 25.0).powi(2)).max(0.0) * (4.0 + boil * 17.0);
        if (FALL_H - 1 - y) as f32 <= spray {
            let v = 0.62 + boil * 0.45 - ((FALL_H - 1 - y) as f32 / spray) * 0.12;
            return fade(step(&FALLS, v), 240);
        }
        let ragged = (smooth(run, 40.0 + x.signum() * 9.0, FALL_FRAMES, 1454) - 0.5) * 3.0;
        let half = 8.5 + down * 4.0 + ragged;
        if x.abs() > half {
            return CLEAR;
        }
        let round = 1.0 - (x / half).powi(2);
        let lip = (1.0 - y as f32 / 9.0).max(0.0) * 0.4;
        fade(step(&FALLS, streak * 0.95 + round * 0.16 + lip - x / half * 0.08 - 0.08), 236)
    })
}
