//! Inside: walls of old timber, and what people keep between them.

use crate::color::{hex, step};
use crate::image::{Image, Rgba};
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb};

pub const WALL_W: i32 = 704;
pub const WALL_H: i32 = 480;

const PLANKS: [Rgba; 6] = [hex(0x1c1418), hex(0x2b1e20), hex(0x3d2a28), hex(0x523830), hex(0x6a4a3a), hex(0x836046)];

/// Boards laid one over the other, with posts to hold them. One wall is large
/// enough for a whole room, so nothing in it is seen twice.
pub fn wall() -> Image {
    Image::from_fn(WALL_W, WALL_H, |x, y| {
        let row = y / 13;
        let shift = (rnd(row, 0, 1760) * 160.0) as i32;
        let board = (x + shift) / 118;
        let (px, py) = ((x + shift) % 118, y % 13);
        let post = (x + 40) % 176;
        if post < 14 {
            let grain = (smooth(x as f32 / 2.0, y as f32 / 26.0, FAR, 1761) - 0.5) * 0.4;
            return step(&PLANKS, 0.80 - post as f32 / 26.0 + grain);
        }
        let shade = if post < 20 { 0.16 } else { 0.0 };
        if py == 0 || px == 0 {
            return PLANKS[0];
        }
        let tone = (rnd(board, row, 1762) - 0.5) * 0.18;
        let grain = (smooth(x as f32 / 17.0, y as f32 / 1.6, FAR, 1763) - 0.5) * 0.36;
        let nail = (px == 3 || px == 114) && py == 6;
        let light = if py == 1 { 0.14 } else { 0.0 } - if py == 12 { 0.12 } else { 0.0 };
        if nail {
            PLANKS[0]
        } else {
            step(&PLANKS, 0.47 + tone + grain + light - shade)
        }
    })
}

/// The way out, with the day or the night just beyond it.
pub fn doorway() -> Image {
    let mut img = Image::new(48, 64);
    let arch = |r: f32| -> Vec<(f32, f32)> {
        let mut p = vec![(24.0 - r, 66.0)];
        p.extend(
            (0..=14)
                .map(|i| std::f32::consts::PI * (1.0 - i as f32 / 14.0))
                .map(|a| (24.0 + a.cos() * r, 26.0 - a.sin() * r)),
        );
        p.push((24.0 + r, 66.0));
        p
    };
    fill(&mut img, &arch(21.0), |x, y, u, _| step(&BARK, 0.72 - u * 0.4 + (rnd(x / 3, y / 7, 1770) - 0.5) * 0.2));
    fill(&mut img, &arch(16.0), |_, _, _, _| BARK[0]);
    fill(&mut img, &arch(14.5), |x, y, _, v| {
        let ray = if (x + y / 3) % 9 < 3 { 0.10 } else { 0.0 };
        step(&[GOLD[0], GOLD[1], GOLD[2], LIGHT], 0.95 - v * 0.55 + ray)
    });
    for y in [12, 30, 48] {
        img.rect(3, y, 6, 3, STEEL[0]);
        img.rect(3, y, 6, 1, STEEL[1]);
    }
    img.outline(INK);
    img
}

pub fn table() -> Image {
    let mut img = Image::new(54, 34);
    for x in [9.0, 45.0] {
        limb(&mut img, (x, 17.0), (x + if x < 20.0 { -2.0 } else { 2.0 }, 35.0), 2.4, 1.8, &BARK, 1772);
    }
    img.rect(3, 13, 48, 5, BARK[2]);
    img.rect(3, 13, 48, 2, BARK[4]);
    for x in (6..50).step_by(11) {
        img.rect(x, 15, 1, 3, BARK[1]);
    }
    // A loaf, a jug, and a bowl somebody has not finished.
    let loaf = curve(&[(10.0, 13.0), (11.0, 8.0), (17.0, 6.5), (23.0, 8.5), (24.0, 13.0)]);
    fill(&mut img, &loaf, |_, _, u, v| step(&WHEAT, 0.8 - v * 0.6 - u * 0.2));
    img.rect(31, 5, 6, 8, STEEL[1]);
    img.rect(31, 5, 2, 8, STEEL[2]);
    img.rect(37, 7, 2, 4, STEEL[0]);
    img.rect(42, 10, 8, 3, BARK[5]);
    img.rect(43, 9, 6, 1, CLOAK[3]);
    img.outline(INK);
    img
}

/// Shelves, each stocked by somebody else.
pub const SHELF_W: i32 = 46;
pub const SHELF_H: i32 = 62;
pub const SHELVES: i32 = 5;

pub fn shelves() -> Image {
    let mut img = Image::new(SHELF_W * SHELVES, SHELF_H);
    (0..SHELVES).for_each(|k| img.stamp(&shelf(k * 40), k * SHELF_W, 0));
    img
}

fn shelf(seed: i32) -> Image {
    let mut img = Image::new(SHELF_W, SHELF_H);
    img.rect(3, 3, 40, 60, BARK[1]);
    img.rect(5, 5, 36, 56, PLANKS[1]);
    for (row, y) in [20, 39, 58].into_iter().enumerate() {
        img.rect(3, y, 40, 3, BARK[3]);
        img.rect(3, y, 40, 1, BARK[5]);
        let mut x = 6;
        let mut i = 0;
        while x < 37 {
            let k = rnd(seed + i, row as i32, 1775);
            let (w, h) = (3 + (k * 4.0) as i32, 7 + (rnd(seed + i, row as i32, 1776) * 7.0) as i32);
            let ramp: &[Rgba] = [&MOSS[2..], &FALLS[..], &BARK[2..], &GNEISS[1..], &WHEAT[..]][(k * 97.0) as usize % 5];
            img.rect(x, y - h, w, h, step(ramp, 0.45));
            img.rect(x, y - h, 1, h, step(ramp, 0.75));
            if i % 3 == 1 {
                // A jar, with a neck and a cork.
                img.rect(x, y - h, w, 2, PLANKS[1]);
                img.rect(x + 1, y - h, (w - 2).max(1), 2, BARK[5]);
            }
            x += w + 1 + i32::from(k > 0.7) * 2;
            i += 1;
        }
    }
    img.outline(INK);
    img
}

pub fn bed() -> Image {
    let mut img = Image::new(72, 36);
    for (x, tall) in [(4.0, 30.0), (67.0, 20.0)] {
        limb(&mut img, (x, 37.0), (x, 36.0 - tall), 2.6, 2.2, &BARK, 1780);
        disc(&mut img, x, 35.0 - tall, 3.0, BARK[4]);
    }
    img.rect(5, 26, 62, 5, BARK[2]);
    img.rect(5, 26, 62, 1, BARK[4]);
    let quilt = curve(&[(20.0, 27.0), (20.0, 16.0), (40.0, 13.5), (62.0, 16.0), (65.0, 27.0), (40.0, 29.0)]);
    fill(&mut img, &quilt, |x, y, u, v| {
        let patch = (x / 8 + y / 6) % 3;
        step([&FALLS[..], &MOSS[2..], &WHEAT[..]][patch as usize], 0.72 - v * 0.35 - u * 0.15)
    });
    let pillow = curve(&[(7.0, 24.0), (8.0, 15.0), (18.0, 14.0), (21.0, 20.0), (18.0, 26.0)]);
    fill(&mut img, &pillow, |_, _, u, v| step(&SNOW[3..], 0.9 - u * 0.4 - v * 0.3));
    img.outline(INK);
    img
}

pub fn altar() -> Image {
    let mut img = Image::new(68, 46);
    fill(&mut img, &[(10.0, 47.0), (12.0, 18.0), (56.0, 18.0), (58.0, 47.0)], |x, y, u, v| {
        let joint = (y - 18) % 10 == 0 || (x + (y - 18) / 10 * 9) % 19 == 0;
        step(&GNEISS, 0.80 - u * 0.35 - v * 0.25 - if joint { 0.25 } else { 0.0 })
    });
    img.rect(7, 13, 54, 6, GNEISS[4]);
    img.rect(7, 13, 54, 1, GNEISS[5]);
    img.rect(7, 18, 54, 1, GNEISS[1]);
    // A cloth with a stitched hem, and two tapers.
    fill(&mut img, &[(22.0, 13.0), (46.0, 13.0), (46.0, 32.0), (34.0, 38.0), (22.0, 32.0)], |_, y, u, v| {
        if y > 29 && (y + (u * 24.0) as i32) % 3 == 0 {
            GOLD[1]
        } else {
            step(&SNOW[2..], 0.95 - v * 0.4 - u * 0.2)
        }
    });
    for x in [12, 53] {
        img.rect(x, 5, 3, 8, WHEAT[3]);
        img.rect(x + 2, 5, 1, 8, WHEAT[1]);
        img.rect(x + 1, 2, 1, 3, FLAME[3]);
        img.put(x + 1, 1, FLAME[4]);
    }
    img.outline(INK);
    img
}
