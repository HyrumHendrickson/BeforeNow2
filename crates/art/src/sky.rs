//! Everything behind the playfield, furthest first. Each layer repeats
//! sideways every `WIDE` pixels.

use crate::color::{dither, fade, haze, mix, step};
use crate::foliage::{clump, foliage, Clump};
use crate::image::{Image, Rgba};
use crate::noise::{clods, fbm, rnd, smooth};
use crate::palette::*;

pub const WIDE: i32 = 1024;
/// How far up the sky picture the horizon sits.
pub const SKY_H: i32 = 640;

pub fn sky() -> Image {
    // Two in-between shades per colour keep the bands soft and the dither quiet.
    let fine: Vec<Rgba> = SKY.windows(2).flat_map(|p| [p[0], mix(p[0], p[1], 0.33), mix(p[0], p[1], 0.67)]).collect();
    Image::from_fn(64, SKY_H, |x, y| {
        let v = (y - 190) as f32 / 400.0;
        dither(&fine, v + 0.004 * (y as f32 * 0.31).sin(), x, y, 0.45)
    })
}

/// Cumulus: heaps of spheres lit from the upper left, melting away below.
pub fn clouds() -> Image {
    let mut img = Image::new(WIDE, 240);
    for (i, &(cx, base, size)) in [
        (130, 190.0, 1.25),
        (420, 215.0, 0.8),
        (640, 120.0, 0.5),
        (760, 200.0, 1.45),
        (990, 95.0, 0.42),
        (330, 70.0, 0.36),
    ]
    .iter()
    .enumerate()
    {
        let s = i as i32;
        let mut puffs: Vec<Clump> = (0..26)
            .map(|k| {
                let u = rnd(k, s, 1) * 2.0 - 1.0;
                let r = (14.0 + 20.0 * rnd(k, s, 2)) * (1.15 - u.abs() * 0.75) * size;
                let lift = rnd(k, s, 3) * (1.0 - u * u) * 78.0 * size;
                clump(cx as f32 + u * 105.0 * size, base - lift - r * 0.3, r)
            })
            .collect();
        puffs.sort_by(|a, b| a.y.total_cmp(&b.y));
        for p in &puffs {
            puff(&mut img, p, base);
        }
    }
    img
}

fn puff(img: &mut Image, c: &Clump, base: f32) {
    for y in (c.y - c.r) as i32..=(c.y + c.r) as i32 {
        for x in (c.x - c.r) as i32..=(c.x + c.r) as i32 {
            let (dx, dy) = ((x as f32 - c.x) / c.r, (y as f32 - c.y) / c.r);
            let rough = (smooth(x as f32 / 5.0, y as f32 / 5.0, WIDE, 9) - 0.5) * 0.25;
            let sink = (y as f32 - base) / 14.0;
            if dx * dx + dy * dy > 1.0 + rough || sink + crate::color::bayer(x, y) > 0.5 {
                continue;
            }
            let light = 0.60 - dy * 0.45 - dx * 0.28 + rough * 0.5;
            img.put(x.rem_euclid(WIDE), y, dither(&CLOUD, light, x, y, 0.5));
        }
    }
}

/// Mountains: each has a lit face, a shaded face, and spurs running down.
pub fn peaks() -> Image {
    let mut img = Image::new(WIDE, 200);
    for row in 0..2i32 {
        let count = 9 - row * 2;
        let mut order: Vec<i32> = (0..count).collect();
        order.sort_by_key(|&i| crate::noise::hash(i, row, 20));
        for i in order {
            let x = ((i as f32 + 0.7 * rnd(i, row, 21)) * WIDE as f32 / count as f32) as i32;
            let tall = 62.0 + 62.0 * rnd(i, row, 22) - row as f32 * 34.0;
            mountain(&mut img, x, 200.0 - tall - 60.0, 0.30 - row as f32 * 0.16, i + row * 50);
        }
    }
    img
}

fn mountain(img: &mut Image, cx: i32, top: f32, air: f32, seed: i32) {
    let rough = |v: f32, k: i32| fbm(v, (seed * 9 + k) as f32, 1 << 16, 23) - 0.5;
    for y in top as i32..img.h {
        let d = y as f32 - top;
        // Flanks flare outwards towards the foot, and the spine wanders.
        let reach = |k: i32| d * (0.75 + d / 170.0) + rough(d / 9.0, k) * d.min(26.0);
        let (l, r) = (reach(0) as i32, reach(1) as i32);
        let spine = rough(d / 22.0, 2) * d.min(60.0) * 0.9;
        for dx in -l..=r {
            let off = dx as f32 - spine;
            // Rock faces: tall facets that lean the way the slope falls.
            let lean = off.signum() * d * 0.55;
            let big = clods(off - lean, d * 0.42, 15.0, 24 + seed as u32);
            let small = clods(off - lean, d * 0.5, 6.0, 25 + seed as u32);
            let face = (big.id % 97) as f32 / 97.0 - 0.5 + ((small.id % 97) as f32 / 97.0 - 0.5) * 0.5;
            let lit = if off < 0.0 { 0.66 } else { 0.27 };
            let snow = if d + ((big.id % 31) as f32) < 34.0 { 0.32 } else { 0.0 };
            let c = dither(&PEAK, lit + face * 0.42 - big.dx * 0.12 + snow, cx + dx, y, 0.2);
            let sink = ((d / 150.0) * 7.0 + crate::color::bayer(cx + dx, y) * 0.6).round() / 7.0;
            img.put((cx + dx).rem_euclid(WIDE), y, mix(c, HAZE, air + sink * 0.75));
        }
    }
}

/// Rolling farmland: three swells of hill with fields, hedges and hamlets.
pub fn hills() -> Image {
    let mut img = Image::new(WIDE, 340);
    for k in 0..3i32 {
        let (air, foot) = ([0.52, 0.34, 0.16][k as usize], 50 + k * 34);
        let green = haze(&MEADOW, HAZE, air);
        let wheat = haze(&WHEAT, HAZE, air);
        let hedge = haze(&LEAF, HAZE, air + 0.1);
        let ridge = |x: i32| foot - (fbm(x as f32 / 256.0, k as f32 * 7.0, 4, 50) * 74.0 - 30.0) as i32;
        for x in 0..WIDE {
            let top = ridge(x);
            let slope = (ridge(x + 5) - ridge(x - 5)) as f32 * 0.03;
            for y in top.max(0)..img.h {
                let d = (y - top) as f32;
                img.put(x, y, field(x, y, d, slope, k, &green, &wheat));
            }
        }
        for i in 0..90 {
            let x = (rnd(i, k, 60) * WIDE as f32) as i32;
            let y = ridge(x) as f32 + rnd(i, k, 61).powi(2) * 44.0;
            let r = 2.5 + rnd(i, k, 62) * 2.5 + k as f32;
            let row: Vec<Clump> = (0..3).map(|j| clump(x as f32 + j as f32 * r * 1.3, y - r * 0.5, r)).collect();
            foliage(&mut img, &row, &hedge, i as u32, true);
        }
        for i in 0..3 {
            let x = 90 + i * 330 + k * 120;
            hamlet(&mut img, x, ridge(x) + 9 + k * 3, k, air);
        }
    }
    img
}

/// Patchwork: warped plots of pasture and wheat with mown stripes.
fn field(x: i32, y: i32, d: f32, slope: f32, k: i32, green: &[Rgba], wheat: &[Rgba]) -> Rgba {
    let bend = smooth(x as f32 / 64.0, k as f32, 16, 70) * 26.0;
    let row = ((d + bend) / 17.0).floor() as i32;
    let col = ((x as f32 + row as f32 * 37.0 + d * 0.8) / 64.0).floor().rem_euclid(16.0) as i32;
    let kind = rnd(col, row, 71 + k as u32);
    let stripe = if ((d + bend) as i32 / 2) % 2 == 0 { 0.05 } else { -0.05 };
    let light = 0.72 + slope - d / 130.0 + (kind - 0.5) * 0.22;
    let ramp = if kind > 0.74 { wheat } else { green };
    dither(ramp, light + if kind > 0.5 { stripe } else { 0.0 }, x, y, 0.7)
}

fn hamlet(img: &mut Image, x: i32, y: i32, k: i32, air: f32) {
    let tint = |c: u32| mix(crate::color::hex(c), HAZE, air * 0.7);
    for (i, dx) in [0, 13 + k * 3, 27 + k * 5].into_iter().enumerate() {
        let (w, h, x) = (7 + k * 2, 4 + k, x + dx);
        let y = y + (i as i32 % 2) * 2;
        img.rect(x, y - h, w, h, tint(0xf6e6c4));
        img.rect(x + w / 2, y - h + 1, 1, 2, tint(0x7a5a50));
        for r in 0..=h {
            let inset = r / 2;
            img.rect(x - 1 + inset, y - h - r, w + 2 - inset * 2, 1, tint(if r < 2 { 0x9a4f42 } else { 0xc9735a }));
        }
        img.rect(x + w - 2, y - h * 2 - 2, 1, 3, tint(0x7a5a50));
    }
}

/// A line of woodland. Used twice: hazy and far, then rich and near.
fn trees(h: i32, count: i32, size: f32, air: f32, seed: u32) -> Image {
    let mut img = Image::new(WIDE, h);
    let ramp = haze(&LEAF, crate::color::hex(0xb9d6c0), air);
    let trunk = mix(ramp[0], BARK[1], 0.25);
    for i in 0..count {
        let x = (i as f32 + rnd(i, 0, seed) * 0.8) * WIDE as f32 / count as f32;
        let s = size * (0.65 + 0.6 * rnd(i, 1, seed));
        let foot = h as f32 - s * 0.5;
        let tall = 1.0 + rnd(i, 2, seed) * 0.6;
        for y in (foot - s * tall) as i32..h {
            for dx in -1..=(s / 14.0) as i32 {
                img.put((x as i32 + dx).rem_euclid(WIDE), y, trunk);
            }
        }
        let crown: Vec<Clump> = (0..9)
            .map(|k| {
                let a = k as f32 * 0.7 + rnd(i, 10 + k, seed);
                let r = s * (0.34 + 0.16 * rnd(i, 20 + k, seed));
                clump(x + a.cos() * s * 0.5, foot - s * tall + a.sin() * s * 0.42 * tall, r)
            })
            .collect();
        foliage(&mut img, &crown, &ramp, seed + i as u32, true);
    }
    // Undergrowth closes the gaps along the bottom.
    let brush: Vec<Clump> = (0..count * 3)
        .map(|i| {
            let r = size * (0.22 + 0.2 * rnd(i, 3, seed));
            clump(i as f32 * WIDE as f32 / (count * 3) as f32, h as f32 - r * 0.7, r)
        })
        .collect();
    foliage(&mut img, &brush, &ramp, seed + 99, true);
    img
}

pub fn woods() -> Image {
    trees(150, 26, 34.0, 0.52, 200)
}

pub fn thicket() -> Image {
    trees(190, 15, 50.0, 0.3, 300)
}

/// Slanting sunbeams, laid over everything.
pub fn beams() -> Image {
    Image::from_fn(512, 400, |x, y| {
        let across = (x as f32 + y as f32 * 0.55).rem_euclid(512.0) / 32.0;
        let beam = (smooth(across, 0.0, 16, 80) - 0.52).max(0.0) * 2.0;
        let a = beam * (1.0 - y as f32 / 400.0) * 70.0;
        fade(LIGHT, (a / 4.0 + crate::color::bayer(x, y)).round().max(0.0) as u8 * 4)
    })
}

/// A round pool of lamplight in stepped rings.
pub fn glow() -> Image {
    Image::from_fn(128, 128, |x, y| {
        let (dx, dy) = (x as f32 - 63.5, y as f32 - 63.5);
        let v = (1.0 - (dx * dx + dy * dy).sqrt() / 64.0).max(0.0);
        let ring = (v * v * 9.0 + crate::color::bayer(x, y) * 0.5).floor().max(0.0);
        fade(step(&[hex_gold(), LIGHT], v), (ring * 13.0) as u8)
    })
}

fn hex_gold() -> Rgba {
    crate::color::hex(0xffc46a)
}
