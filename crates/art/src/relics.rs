//! Resting fires, and how to paint what every country has in its own colours.

use crate::color::{hex, step};
use crate::image::{Image, CLEAR};
use crate::noise::{rnd, smooth};
use crate::palette::*;
use crate::shape::{curve, fill, limb, Pt};
use crate::theme::{theme, Theme};
use std::f32::consts::TAU;
use world::Biome;

/// One picture for each biome, in a row.
pub fn each(w: i32, h: i32, paint: impl Fn(&mut Image, &Theme)) -> Image {
    let mut img = Image::new(w * Biome::ALL.len() as i32, h);
    for (i, b) in Biome::ALL.into_iter().enumerate() {
        let mut one = Image::new(w, h);
        paint(&mut one, theme(b));
        img.stamp(&one, i as i32 * w, 0);
    }
    img
}

/// A ring of stones round half-burnt logs. The flame is drawn over it.
pub fn campfire() -> Image {
    let mut img = Image::new(44, 22);
    for (i, x) in [5.0, 13.0, 31.0, 39.0].into_iter().enumerate() {
        stone(&mut img, &ROCK, (x, 15.0 - (i % 2) as f32), (5.0, 4.0), 1300 + i as u32);
    }
    for (a, b) in [((12.0, 19.0), (30.0, 9.0)), ((32.0, 19.0), (14.0, 9.0)), ((21.0, 20.0), (23.0, 6.0))] {
        limb(&mut img, a, b, 2.6, 1.9, &BARK, 1310);
        // Charred towards the middle.
        for k in 0..60 {
            let t = 0.45 + rnd(k, 0, 1311) * 0.55;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + rnd(k, 1, 1311) * 4.0 - 2.0);
            if img.get(x as i32, y as i32)[3] > 0 {
                img.put(x as i32, y as i32, if k % 3 == 0 { hex(0x4a3a42) } else { INK });
            }
        }
    }
    for (i, x) in [9.0, 18.0, 27.0, 35.0].into_iter().enumerate() {
        stone(&mut img, &ROCK, (x, 18.5), (5.2, 3.8), 1320 + i as u32);
    }
    img.outline(INK);
    img
}

fn stone(img: &mut Image, ramp: &[crate::image::Rgba], at: Pt, r: Pt, seed: u32) {
    let shape: Vec<Pt> = (0..8)
        .map(|i| (i as f32 / 8.0 * TAU, 0.86 + 0.24 * rnd(i, 0, seed)))
        .map(|(a, k)| (at.0 + a.cos() * r.0 * k, at.1 + a.sin() * r.1 * k))
        .collect();
    fill(img, &curve(&shape), |_, _, u, v| step(ramp, 0.98 - u * 0.4 - v * 0.55));
}

pub const CAMP_W: i32 = 32;
pub const CAMP_H: i32 = 44;
pub const CAMP_FRAMES: i32 = 12;

/// A friendly fire: three tongues that never quite repeat within the loop.
pub fn camp_flame() -> Image {
    Image::from_fn(CAMP_W * CAMP_FRAMES, CAMP_H, |sx, y| {
        let x = (sx % CAMP_W) as f32 - 15.5;
        let frame = (sx / CAMP_W) as f32 / CAMP_FRAMES as f32;
        let mut heat = 0.0f32;
        for (i, (cx, tall, wide)) in [(-5.0, 20.0, 5.0), (5.5, 23.0, 5.0), (0.0, 38.0, 8.0)].into_iter().enumerate() {
            let turn = TAU * (frame + i as f32 * 0.37);
            let up = (CAMP_H - 1 - y) as f32 / (tall * (0.88 + 0.12 * turn.sin()));
            let sway = (TAU * (up * 0.8 - frame) + i as f32 * 2.0).sin() * 3.4 * up;
            let half = wide * (up * 6.0 + 0.45).min(1.0) * (1.0 - up).max(0.0).powf(0.75);
            let lick = smooth(y as f32 / 6.0 + frame * 4.0, (x + i as f32 * 9.0) / 4.0, 4, 1330) - 0.5;
            if up < 1.0 {
                heat = heat.max(1.0 - ((x - cx - sway) / half.max(0.5)).abs() - up * 0.42 + lick * 0.5);
            }
        }
        if heat < 0.10 {
            CLEAR
        } else {
            step(&FLAME, 0.12 + heat * 1.05)
        }
    })
}
