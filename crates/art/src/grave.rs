//! Gravestones: one plain stone, a spiral, and whatever the weather brings.

use crate::color::{step, Ramp};
use crate::image::Image;
use crate::noise::{rnd, smooth, FAR};
use crate::shape::{curve, fill, Pt};
use crate::theme::{theme, Theme};
use std::f32::consts::TAU;
use world::Biome;

pub const GRAVE_W: i32 = 60;
pub const GRAVE_H: i32 = 50;
const G: f32 = GRAVE_H as f32;

/// One stone for each biome, side by side.
pub fn graves() -> Image {
    let mut img = Image::new(GRAVE_W * Biome::ALL.len() as i32, GRAVE_H);
    for (i, b) in Biome::ALL.into_iter().enumerate() {
        let (mut one, th) = (Image::new(GRAVE_W, GRAVE_H), theme(b));
        stone(&mut one, th, [-0.05, 0.10, -0.02, 0.03][i], 1600 + i as u32);
        cover(&mut one, th, 1610 + i as u32);
        mound(&mut one, th, 1620 + i as u32);
        img.stamp(&one, i as i32 * GRAVE_W, 0);
    }
    img
}

/// A round-headed slab, settled a little to one side.
fn stone(img: &mut Image, th: &Theme, lean: f32, seed: u32) {
    let at = |x: f32, up: f32, back: f32| (28.0 + x + up * lean + back, G - up - back * 0.3);
    let shape = |back: f32| -> Vec<Pt> {
        let mut p = vec![at(-11.5, -2.0, back), at(-12.0, 26.0, back)];
        p.extend((0..=12).map(|i| std::f32::consts::PI * (1.0 - i as f32 / 12.0)).map(|a| {
            let chip = (rnd((a * 5.0) as i32, 0, seed) - 0.5) * 0.9;
            at(a.cos() * 12.0, 28.0 + a.sin() * (11.5 + chip), back)
        }));
        p.extend([at(12.0, 26.0, back), at(11.5, -2.0, back)]);
        p
    };
    // Its thickness first, then its face.
    let mut one = Image::new(img.w, img.h);
    fill(&mut one, &shape(4.0), |_, _, _, v| step(&th.rock[..3], 0.75 - v * 0.6));
    fill(&mut one, &shape(0.0), |x, y, u, v| {
        let grain = (smooth(x as f32 / 5.0, y as f32 / 4.0, FAR, seed) - 0.5) * 0.24;
        step(&th.rock[1..], 0.80 - u * 0.24 - v * 0.30 + grain)
    });
    let rim = shape(0.0);
    for p in rim[1..11].windows(2) {
        // Light catches the shoulder.
        (0..6).for_each(|k| {
            let t = k as f32 / 6.0;
            one.put((p[0].0 + (p[1].0 - p[0].0) * t) as i32, (p[0].1 + (p[1].1 - p[0].1) * t) as i32, th.rock[5]);
        });
    }
    carve(&mut one, th, at(0.0, 25.0, 0.0), lean);
    one.outline(th.deep);
    img.stamp(&one, 0, 0);
}

/// The same spiral on every stone, and two lines too worn to read.
fn carve(img: &mut Image, th: &Theme, (x, y): Pt, lean: f32) {
    for k in 0..60 {
        let a = k as f32 / 60.0 * TAU * 1.9;
        let (px, py) = ((x + a.cos() * a * 0.46) as i32, (y + a.sin() * a * 0.46) as i32);
        img.put(px, py + 1, th.rock[5]);
        img.put(px, py, th.rock[0]);
    }
    for (row, half) in [(10.0, 6), (14.0, 4)] {
        for dx in -half..=half {
            if rnd(dx, row as i32, 1630) > 0.25 {
                img.put((x - row * lean) as i32 + dx, (y + row) as i32, th.rock[1]);
            }
        }
    }
}

/// Moss, or snow, on the stone's head.
fn cover(img: &mut Image, th: &Theme, seed: u32) {
    for x in 14..46 {
        let Some(top) = (0..30).find(|&y| img.get(x, y)[3] > 0) else { continue };
        let deep =
            smooth(x as f32 / 4.0, 0.0, FAR, seed) * if th.ice { 6.0 } else { 7.0 } - if th.ice { 0.0 } else { 2.0 };
        for k in 0..deep as i32 {
            img.put(x, top + k, step(th.turf, 0.88 - k as f32 * 0.11));
        }
    }
}

/// A low rise of turf at the foot, with a few flowers in it.
fn mound(img: &mut Image, th: &Theme, seed: u32) {
    let heap =
        curve(&[(3.0, G + 3.0), (12.0, G - 4.5), (28.0, G - 7.5), (45.0, G - 5.0), (57.0, G + 3.0), (30.0, G + 6.0)]);
    let ramp: &Ramp = th.turf;
    fill(img, &heap, |x, y, u, v| step(ramp, 0.70 - v * 0.45 - u * 0.14 + (rnd(x, y / 2, seed) - 0.5) * 0.16));
    for i in 0..50 {
        let x = 5 + i;
        let Some(top) = (30..GRAVE_H).find(|&y| ramp.contains(&img.get(x, y))) else { continue };
        for k in 0..(rnd(i, 1, seed).powi(2) * 6.0) as i32 {
            img.put(x, top - 1 - k, step(ramp, 0.62 + k as f32 * 0.07));
        }
    }
    for (i, x) in [10, 16, 41, 47].into_iter().enumerate() {
        let up = 6 + (rnd(i as i32, 2, seed) * 5.0) as i32;
        let (y, [petal, shade, heart]) = (GRAVE_H - 3 - up, th.blooms[(i * 2 + 1) % 6]);
        (0..up).for_each(|k| img.put(x, y + 1 + k, step(ramp, 0.42)));
        img.rect(x - 1, y, 3, 1, petal);
        img.rect(x, y - 1, 1, 3, petal);
        img.put(x + 1, y + 1, shade);
        img.put(x, y, heart);
    }
}
