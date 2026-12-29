//! A Norwegian fjord by night: stars, the pieces of the northern lights,
//! mountains standing in their own reflection, and snowy forest.

use crate::color::{bayer, dither, fade, haze, hex, mix, step};
use crate::fjord::spruce;
use crate::image::{Image, Rgba};
use crate::noise::{clods, fbm, hash, rnd};
use crate::palette::*;
use crate::sky::{SKY_H, WIDE};

pub fn night() -> Image {
    let fine: Vec<Rgba> = NIGHT.windows(2).flat_map(|p| [p[0], mix(p[0], p[1], 0.33), mix(p[0], p[1], 0.67)]).collect();
    let mut img = Image::from_fn(512, SKY_H, |x, y| dither(&fine, (y - 90) as f32 / 450.0, x, y, 0.45));
    // The Milky Way, a faint slanting drift of dust, then the smaller stars.
    for y in 0..430 {
        for x in 0..512 {
            let along = ((x as f32 * 0.42 + y as f32) / 512.0).rem_euclid(0.42) - 0.21;
            let dust = fbm(x as f32 / 32.0, y as f32 / 32.0, 16, 900) - 0.36 - along.abs() * 3.2;
            if dust > 0.0 && dust * 1.6 + bayer(x, y) * 0.3 > 0.16 {
                img.put(x, y, mix(img.get(x, y), hex(0x8fa8d8), 0.13));
            }
            let star = rnd(x, y, 901) + dust.max(0.0) * 0.003;
            if star > 0.9975 {
                let c = [hex(0xffffff), hex(0xcfe0ff), hex(0xffe9c8)][hash(x, y, 902) as usize % 3];
                img.put(x, y, mix(img.get(x, y), c, 0.35 + 0.5 * rnd(x, y, 903)));
            }
        }
    }
    img
}

/// Height of one ray of the lights, and of its reflection.
pub const RAY_H: i32 = 190;
pub const SHINE_H: i32 = 90;
/// Rays come in this many lengths, side by side, each `RAY_W` wide.
pub const RAYS: i32 = 16;
pub const RAY_W: i32 = 4;

/// Upper part: rays with a crisp hem, short to tall. Lower part: the broken
/// glitter each one lays on the water.
pub fn aurora() -> Image {
    Image::from_fn(RAYS * RAY_W, RAY_H + SHINE_H, |x, y| {
        let reach = 0.40 + 0.60 * (x / RAY_W) as f32 / (RAYS - 1) as f32;
        if y >= RAY_H {
            let d = (y - RAY_H) as f32 / (SHINE_H as f32 * reach);
            let gap = rnd(y / 2, x / RAY_W, 910) < 0.25 + d * 0.5;
            let a = if gap { 0.0 } else { (1.0 - d).max(0.0) * 150.0 };
            return fade(step(&AURORA[1..5], d), a as u8);
        }
        let up = (RAY_H - 1 - y) as f32 / (RAY_H as f32 * reach);
        let hem = ((RAY_H - 1 - y) as f32 / 4.0).min(1.0);
        // Brightest just above the hem, then a long climb into nothing.
        let a = hem * ((1.0 - up).max(0.0).powf(1.35) * 0.80 + (1.0 - up * 7.0).max(0.0) * 0.45).min(1.0);
        // Stepped, so the glow stays drawn and not airbrushed.
        let a = ((a * 12.0 + bayer(x, y) * 0.7).round() / 12.0).clamp(0.0, 1.0);
        let c = dither(&AURORA, up * 1.45 - 0.05, x, y, 0.8);
        fade(c, (a * 245.0) as u8)
    })
}

struct Crag {
    x: i32,
    top: f32,
    /// Pixels out for each pixel down.
    slope: f32,
    /// How far down the snow still lies thickly.
    snow: f32,
    air: f32,
    seed: i32,
}

/// Steep, glacier-cut rock: snow on every ledge, bare where it is sheer.
fn crag(img: &mut Image, c: &Crag, foot: i32) {
    let rough = |v: f32, k: i32| fbm(v, (c.seed * 9 + k) as f32, 1 << 16, 920) - 0.5;
    let (rock, snow) = (haze(&CRAG, NIGHT[6], c.air), haze(&SNOW[1..], NIGHT[6], c.air * 0.8));
    for y in c.top as i32..foot {
        let d = y as f32 - c.top;
        let reach = |k: i32| d * (c.slope + d / 520.0) + rough(d / 11.0, k) * d.min(34.0);
        let (l, r) = (reach(0) as i32, reach(1) as i32);
        let spine = rough(d / 40.0, 2) * d.min(80.0) * 0.9;
        for dx in -l..=r {
            let off = dx as f32 - spine;
            // Facets run down each face; the wandering spine only divides the
            // light, or its wobble would draw waves across the rock.
            let lean = off.signum() * d * c.slope * 0.55;
            let big = clods(dx as f32 - lean, d * 0.40, 14.0, 930 + c.seed as u32);
            let small = clods(dx as f32 - lean, d * 0.52, 5.0, 931 + c.seed as u32);
            let (a, b) = ((big.id % 97) as f32 / 97.0, (small.id % 97) as f32 / 97.0);
            let lit = if off < 0.0 { 0.70 } else { 0.30 };
            // Gullies hold snow far below the snow line.
            let cover = 1.15 - d / c.snow + (a - 0.5) * 0.9 + (b - 0.5) * 0.7 - big.dy * 0.3;
            let (px, py) = (c.x + dx, y);
            let col = if cover > 0.42 {
                dither(&snow, lit * 0.95 + (b - 0.5) * 0.28 + 0.12, px, py, 0.2)
            } else {
                dither(&rock, lit * 0.8 + (a - 0.5) * 0.5 + (b - 0.5) * 0.25, px, py, 0.2)
            };
            let sink = ((d / 210.0).min(1.0) * 6.0 + bayer(px, py) * 0.6).round() / 6.0;
            img.put(px.rem_euclid(WIDE), py, mix(col, NIGHT[5], sink * 0.38));
        }
    }
}

/// The waterline, measured from the top of the picture.
const SHORE: i32 = 190;

/// Far peaks across the water, a village at their feet, and all of it again
/// upside down in the fjord.
pub fn fjord() -> Image {
    let mut img = Image::new(WIDE, 470);
    for i in 0..11 {
        let x = ((i as f32 + 0.6 * rnd(i, 0, 940)) * WIDE as f32 / 11.0) as i32;
        let top = 34.0 + 78.0 * rnd(i, 1, 940);
        crag(&mut img, &Crag { x, top, slope: 0.50, snow: 130.0, air: 0.34, seed: i }, SHORE);
    }
    for i in 0..15 {
        hamlet_light(&mut img, 200 + i * 13 + (rnd(i, 2, 941) * 7.0) as i32, i);
        if i % 3 == 0 {
            hamlet_light(&mut img, 742 + i * 11, i + 40);
        }
    }
    let above = img.clone();
    for y in SHORE..img.h {
        for x in 0..WIDE {
            let d = (y - SHORE) as f32;
            // Ripples slide the image sideways more the nearer they are.
            let slide = ((y as f32 * 1.9).sin() * (1.0 + d * 0.05) + (rnd(y, 0, 942) - 0.5) * d * 0.10) as i32;
            let from = above.get((x + slide).rem_euclid(WIDE), SHORE - 1 - (d * 0.95) as i32);
            let sky = dither(&NIGHT[1..7], 0.92 - d / 170.0, x, y, 0.5);
            let base = if from[3] > 0 { mix(from, NIGHT[2], 0.42) } else { sky };
            let line = rnd(x / 9 + y * 7, y, 943) > 0.985 - d * 0.00004;
            img.put(x, y, if y == SHORE || line { mix(base, SNOW[3], 0.35) } else { base });
        }
    }
    img
}

/// A lit cabin on the far shore, small enough to be a promise.
fn hamlet_light(img: &mut Image, x: i32, i: i32) {
    let y = SHORE - (rnd(i, 3, 944) * 9.0) as i32;
    let wall = [hex(0x6e5a3a), hex(0x4c5a70), hex(0x7a7466)][i as usize % 3];
    img.rect(x, y - 5, 8, 5, mix(wall, NIGHT[4], 0.35));
    for r in 0..4 {
        img.rect(x - 1 + r, y - 6 - r, 10 - r * 2, 1, SNOW[if r == 3 { 4 } else { 3 }]);
    }
    img.rect(x + 2, y - 4, 2, 2, hex(0xffd27a));
    img.rect(x + 5, y - 4, 1, 2, hex(0xffb14e));
}

/// Great walls of rock on either hand, with open water between.
pub fn cliffs() -> Image {
    let mut img = Image::new(WIDE, 520);
    for (i, (x, top, slope)) in
        [(60, 84.0, 0.34), (170, 24.0, 0.40), (262, 118.0, 0.36), (690, 96.0, 0.34), (776, 40.0, 0.38)]
            .into_iter()
            .enumerate()
    {
        crag(&mut img, &Crag { x, top, slope, snow: 175.0, air: 0.10, seed: 60 + i as i32 }, 520);
    }
    img
}

/// A rank of snow-laden spruce with drifts between.
fn forest(count: i32, tall: f32, air: f32, seed: u32) -> Image {
    let mut img = Image::new(WIDE, 230);
    let (green, snow) = (haze(&SPRUCE, NIGHT[5], air), haze(&SNOW, NIGHT[5], air));
    let mut order: Vec<i32> = (0..count).collect();
    order.sort_by_key(|&i| hash(i, 0, seed));
    for i in order {
        let x = (i as f32 + 0.8 * rnd(i, 1, seed)) * WIDE as f32 / count as f32;
        let h = tall * (0.55 + 0.6 * rnd(i, 2, seed));
        let foot = 196.0 - 10.0 * rnd(i, 3, seed);
        for x in [x, x - WIDE as f32] {
            spruce(&mut img, x, foot, h, &green, &snow, seed + i as u32);
        }
    }
    for x in 0..WIDE {
        let top = 184 - (fbm(x as f32 / 64.0, 0.0, 16, seed) * 22.0) as i32;
        for y in top..img.h {
            let v = 0.72 - (y - top) as f32 / 70.0 + (fbm(x as f32 / 32.0, y as f32 / 9.0, 32, seed + 1) - 0.5) * 0.3;
            img.put(x, y, dither(&snow, v, x, y, 0.4));
        }
    }
    img
}

pub fn far_spruce() -> Image {
    forest(46, 74.0, 0.42, 950)
}

pub fn near_spruce() -> Image {
    forest(19, 132.0, 0.12, 960)
}
