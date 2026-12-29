//! Growing things: trees, bushes, mushrooms, and the swaying grass.

use crate::color::{hex, step};
use crate::foliage::{clump, foliage, Clump};
use crate::image::Image;
use crate::noise::{hash, rnd};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};
use crate::theme::Theme;

pub fn oak() -> Image {
    let mut img = Image::new(196, 184);
    let foot = 184.0;
    let back: [Clump; 7] = [
        clump(62.0, 78.0, 28.0),
        clump(98.0, 86.0, 30.0),
        clump(136.0, 80.0, 27.0),
        clump(36.0, 86.0, 22.0),
        clump(162.0, 88.0, 21.0),
        clump(80.0, 56.0, 26.0),
        clump(120.0, 56.0, 26.0),
    ];
    foliage(&mut img, &back, &LEAF[..5], 5, false);
    let wood: [(Pt, Pt, f32, f32); 11] = [
        ((97.0, foot + 3.0), (95.0, 146.0), 13.0, 9.0),
        ((95.0, 146.0), (101.0, 96.0), 9.0, 4.5),
        ((97.0, 122.0), (70.0, 84.0), 6.5, 3.5),
        ((99.0, 112.0), (106.0, 72.0), 6.5, 4.0),
        ((99.0, 116.0), (134.0, 82.0), 6.0, 3.0),
        ((70.0, 86.0), (44.0, 78.0), 3.5, 2.0),
        ((96.0, 134.0), (126.0, 114.0), 3.5, 2.0),
        ((126.0, 114.0), (146.0, 108.0), 2.0, 1.5),
        ((90.0, 176.0), (72.0, 186.0), 6.0, 3.0),
        ((104.0, 176.0), (124.0, 186.0), 6.0, 3.0),
        ((98.0, 172.0), (106.0, 188.0), 6.0, 4.0),
    ];
    for (i, (a, b, ra, rb)) in wood.into_iter().enumerate() {
        limb(&mut img, a, b, ra, rb, &BARK, 40 + i as u32);
    }
    // A knot hole, and moss on the shaded side.
    disc(&mut img, 96.0, 141.0, 3.4, BARK[0]);
    disc(&mut img, 96.5, 141.8, 2.2, hex(0x150d18));
    for i in 0..90 {
        let (x, y) = (83 + (rnd(i, 0, 41) * 16.0) as i32, 150 + (rnd(i, 1, 41) * 34.0) as i32);
        if img.get(x, y)[3] > 0 {
            img.rect(x, y, 2, 1, step(&LEAF, 0.35 + 0.4 * rnd(i, 2, 41)));
        }
    }
    let front: [Clump; 15] = [
        clump(98.0, 28.0, 24.0),
        clump(68.0, 38.0, 23.0),
        clump(130.0, 38.0, 23.0),
        clump(44.0, 58.0, 21.0),
        clump(154.0, 58.0, 21.0),
        clump(98.0, 54.0, 23.0),
        clump(26.0, 80.0, 17.0),
        clump(172.0, 80.0, 16.0),
        clump(70.0, 68.0, 19.0),
        clump(128.0, 68.0, 19.0),
        clump(46.0, 90.0, 15.0),
        clump(152.0, 92.0, 15.0),
        clump(100.0, 78.0, 15.0),
        clump(140.0, 107.0, 10.0),
        clump(154.0, 109.0, 8.0),
    ];
    foliage(&mut img, &front, &LEAF, 7, false);
    img
}

pub fn birch() -> Image {
    let mut img = Image::new(104, 168);
    let trunks: [(Pt, Pt, f32, f32); 6] = [
        ((50.0, 170.0), (47.0, 110.0), 5.0, 3.8),
        ((47.0, 110.0), (54.0, 40.0), 3.8, 1.8),
        ((60.0, 170.0), (70.0, 96.0), 3.6, 2.6),
        ((70.0, 96.0), (76.0, 52.0), 2.6, 1.4),
        ((48.0, 96.0), (28.0, 72.0), 1.9, 1.0),
        ((51.0, 78.0), (66.0, 58.0), 1.6, 1.0),
    ];
    for (i, (a, b, ra, rb)) in trunks.into_iter().enumerate() {
        limb(&mut img, a, b, ra, rb, &PALE_BARK, 60 + i as u32);
    }
    for i in 0..34 {
        let y = 74 + (rnd(i, 0, 61) * 92.0) as i32;
        let x = 40 + (rnd(i, 1, 61) * 32.0) as i32;
        for dx in 0..2 + (hash(i, 2, 61) % 3) as i32 {
            if img.get(x + dx, y)[3] > 0 {
                img.put(x + dx, y, hex(0x4a4152));
            }
        }
    }
    // Loose tiers of small sprays, leaving sky and trunk showing between.
    let crown: Vec<Clump> = (0..42)
        .map(|i| {
            let (u, v) = (rnd(i, 3, 62) * 2.0 - 1.0, i as f32 / 42.0);
            let wide = 14.0 + 30.0 * (v * 2.6).sin().max(0.0);
            clump(54.0 + u * wide, 12.0 + v * 88.0 + u * u * 12.0, 4.0 + 5.5 * rnd(i, 4, 62))
        })
        .collect();
    foliage(&mut img, &crown, &BIRCH_LEAF, 63, false);
    img
}

pub fn bush() -> Image {
    let mut img = Image::new(56, 34);
    let mass = [
        clump(28.0, 15.0, 13.0),
        clump(14.0, 22.0, 11.0),
        clump(43.0, 21.0, 11.0),
        clump(24.0, 26.0, 10.0),
        clump(37.0, 27.0, 9.0),
    ];
    foliage(&mut img, &mass, &LEAF, 71, false);
    for i in 0..13 {
        let (x, y) = (8 + (rnd(i, 0, 72) * 40.0) as i32, 8 + (rnd(i, 1, 72) * 20.0) as i32);
        if img.get(x, y)[3] > 0 && img.get(x + 2, y + 2)[3] > 0 {
            img.rect(x, y, 2, 2, hex(0xc8385a));
            img.put(x, y, hex(0xffa9a0));
        }
    }
    img
}

pub fn mushrooms() -> Image {
    let mut img = Image::new(26, 22);
    for (x, h, r) in [(17.0, 9.0, 4.0), (9.0, 14.0, 6.5), (21.5, 5.0, 2.5)] {
        let top = 22.0 - h;
        limb(&mut img, (x, 23.0), (x, top), r * 0.32, r * 0.26, &PALE_BARK, 80);
        let cap = curve(&[
            (x - r, top + 1.0),
            (x - r * 0.7, top - r * 0.7),
            (x, top - r),
            (x + r * 0.7, top - r * 0.7),
            (x + r, top + 1.0),
            (x, top + 2.0),
        ]);
        fill(&mut img, &cap, |_, _, u, v| step(&CLOAK, 1.05 - u * 0.5 - v * 0.45));
        for (dx, dy) in [(-0.45, -0.25), (0.15, -0.6), (0.5, -0.1)] {
            let (px, py) = ((x + dx * r) as i32, (top + dy * r) as i32);
            img.rect(px, py, if r > 5.0 { 2 } else { 1 }, 1, hex(0xfff3dc));
        }
    }
    img.outline(INK);
    img
}

/// The swaying plants: one row per plant, one column per bend.
pub const TUFT_W: i32 = 24;
pub const TUFT_H: i32 = 24;
pub const BENDS: i32 = 9;
pub const TUFTS: i32 = 12;
/// The first rows are plain grass, the rest are flowers.
pub const GRASSES: i32 = 6;

pub fn tufts(th: &Theme) -> Image {
    let mut img = Image::new(TUFT_W * BENDS, TUFT_H * TUFTS);
    for row in 0..TUFTS {
        for col in 0..BENDS {
            let mut one = Image::new(TUFT_W, TUFT_H);
            tuft(&mut one, th, row, col - BENDS / 2);
            img.stamp(&one, col * TUFT_W, row * TUFT_H);
        }
    }
    img
}

fn tuft(img: &mut Image, th: &Theme, row: i32, bend: i32) {
    let flower = row >= GRASSES;
    let blades = if flower { 5 } else { 6 + row };
    for i in 0..blades {
        let x = 12.0 + (rnd(i, row, 90) - 0.5) * 9.0;
        let tall = 5.0 + rnd(i, row, 91) * (4.0 + row.min(5) as f32 * 1.3);
        let lean = (rnd(i, row, 92) - 0.5) * 7.0;
        stalk(img, th, x, tall, lean + bend as f32 * 1.1, 0.30 + 0.25 * rnd(i, row, 93));
    }
    if flower {
        let kind = row - GRASSES;
        for i in 0..1 + (kind + 1) % 3 {
            let x = 12.0 + (i as f32 - 0.7) * 4.5;
            let tall = 10.0 + rnd(i, row, 94) * 8.0;
            let (tx, ty) = stalk(img, th, x, tall, (rnd(i, row, 95) - 0.5) * 4.0 + bend as f32 * 1.3, 0.4);
            bloom(img, th, tx, ty, kind);
        }
    }
}

/// Draws one blade and returns where its tip ended up.
fn stalk(img: &mut Image, th: &Theme, x: f32, tall: f32, lean: f32, shade: f32) -> (i32, i32) {
    let mut tip = (0, 0);
    for k in 0..tall as i32 {
        let t = k as f32 / tall;
        tip = ((x + lean * t * t) as i32, TUFT_H - 1 - k);
        img.put(tip.0, tip.1, step(th.turf, shade + 0.5 * t));
        if t < 0.35 {
            img.put(tip.0 + 1, tip.1, step(th.turf, shade));
        }
    }
    tip
}

fn bloom(img: &mut Image, th: &Theme, x: i32, y: i32, kind: i32) {
    let [petal, shade, heart] = th.blooms[kind as usize % 6];
    match kind {
        // Bells hang in a row down the stalk.
        2 | 5 => {
            for k in 0..4 {
                let side = if k % 2 == 0 { -1 } else { 1 };
                img.rect(x + side, y + k * 2, 2, 2, petal);
                img.put(x + side + 1, y + k * 2 + 1, shade);
            }
        }
        _ => {
            img.rect(x - 1, y - 2, 3, 1, petal);
            img.rect(x - 2, y - 1, 5, 2, petal);
            img.rect(x - 1, y + 1, 3, 1, shade);
            img.put(x + 2, y, shade);
            img.rect(x, y - 1, 1, 1, heart);
            img.put(x, y, heart);
        }
    }
}
