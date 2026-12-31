//! The swamp's backdrop: night behind mist, standing water, and rank after
//! rank of tall trees.

use crate::color::{bayer, dither, fade, haze, mix, step};
use crate::foliage::{clump, foliage, Clump};
use crate::image::{Image, Rgba};
use crate::noise::{fbm, rnd, smooth};
use crate::palette::*;
use crate::shape::limb;
use crate::sky::{SKY_H, WIDE};

pub fn gloom() -> Image {
    let fine: Vec<Rgba> = GLOOM.windows(2).flat_map(|p| [p[0], mix(p[0], p[1], 0.33), mix(p[0], p[1], 0.67)]).collect();
    Image::from_fn(512, SKY_H, |x, y| {
        let v = (y - 170) as f32 / 420.0;
        // A low moon, spread wide by the mist, and long bars of cloud.
        let (dx, dy) = ((x - 256) as f32 / 210.0, (y - 540) as f32 / 120.0);
        let moon = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0) * 0.22;
        let bars = (fbm(x as f32 / 128.0, y as f32 / 16.0, 4, 401) - 0.55).max(0.0) * 0.5;
        dither(&fine, v + moon - bars, x, y, 0.45)
    })
}

/// Open water at the far side of the marsh, with the sky lying on it.
pub fn fen() -> Image {
    let mut img = Image::new(WIDE, 340);
    for y in 14..img.h {
        for x in 0..WIDE {
            let d = (y - 14) as f32;
            let ripple =
                smooth(x as f32 / (16.0 + d.min(48.0)).round().max(16.0).log2().exp2(), d / 1.7, WIDE / 16, 402);
            let shine = 0.98 - d / 190.0 + (ripple - 0.5) * 0.22;
            let c = dither(&GLOOM, shine, x, y, 0.5);
            img.put(x, y, mix(c, FOG, 0.30));
        }
    }
    let leaf = haze(&MIRE_LEAF, FOG, 0.62);
    // The far shore, then islets of sedge.
    let shore: Vec<Clump> =
        (0..120).map(|i| clump(i as f32 * 8.6, 16.0 - 5.0 * rnd(i, 0, 403), 3.0 + 6.0 * rnd(i, 1, 403))).collect();
    foliage(&mut img, &shore, &leaf, 404, true);
    for i in 0..16 {
        let (x, y) = (rnd(i, 0, 405) * WIDE as f32, 26.0 + 90.0 * rnd(i, 1, 405).powi(2));
        let size = 5.0 + y / 9.0;
        for k in -(size as i32)..=size as i32 {
            let tall = (size * 0.8 * (1.0 - (k as f32 / size).powi(2)) * (0.5 + rnd(k, i, 406))) as i32;
            for up in 0..tall {
                img.put((x as i32 + k).rem_euclid(WIDE), y as i32 - up, step(&leaf, 0.15 + 0.6 * up as f32 / size));
            }
            for down in 0..tall / 2 {
                if (down + k) % 3 != 0 {
                    img.put((x as i32 + k).rem_euclid(WIDE), y as i32 + 1 + down, mix(leaf[1], FOG, 0.35));
                }
            }
        }
    }
    img
}

/// One rank of forest. `air` is how much mist stands in front of it.
fn rank(count: i32, girth: f32, air: f32, seed: u32) -> Image {
    let mut img = Image::new(WIDE, 480);
    let h = img.h as f32;
    let (bark, leaf, moss) = (haze(&MIRE_BARK, FOG, air), haze(&MIRE_LEAF, FOG, air), haze(&DRAPE, FOG, air));
    for i in 0..count {
        let x = (i as f32 + 0.15 + 0.7 * rnd(i, 0, seed)) * WIDE as f32 / count as f32;
        let g = girth * (0.7 + 0.6 * rnd(i, 1, seed));
        let top = 40.0 + 70.0 * rnd(i, 2, seed);
        let lean = (rnd(i, 3, seed) - 0.5) * 34.0;
        // Trunks near the seam are painted twice, once on each side.
        for x in [x, x - WIDE as f32] {
            let mid = (x + lean * 0.4, h * 0.55);
            limb(&mut img, (x, h + 4.0), (x, h - g * 3.0), g * 1.25, g * 0.62, &bark, seed + i as u32);
            limb(&mut img, (x, h - g * 3.0), mid, g * 0.62, g * 0.46, &bark, seed + i as u32);
            limb(&mut img, mid, (x + lean, top), g * 0.46, g * 0.2, &bark, seed + i as u32);
            for k in 0..3 {
                let side = if (k + i) % 2 == 0 { 1.0 } else { -1.0 };
                let y = top + 55.0 + k as f32 * 34.0 * (0.6 + rnd(i, 20 + k, seed));
                let bx = x + lean * (1.0 - (y - top) / h);
                limb(&mut img, (bx, y), (bx + side * g * 3.2, y - g * 1.6), g * 0.2, 1.0, &bark, seed + k as u32);
            }
        }
        let crown: Vec<Clump> = (0..22)
            .map(|k| {
                let a = rnd(i, 30 + k, seed) * 2.0 - 1.0;
                let tier = (k % 4) as f32;
                let r = g * (0.42 + 0.5 * rnd(i, 50 + k, seed)) + 5.0;
                clump(x + lean + a * (g * 1.8 + tier * g * 0.95), top - 14.0 + tier * 30.0 + a.abs() * 10.0, r)
            })
            .collect();
        foliage(&mut img, &crown, &leaf, seed + 70 + i as u32, true);
        for (k, c) in crown.iter().enumerate() {
            for j in 0..2 {
                let r = rnd(k as i32 * 3 + j, i, seed + 5);
                drape(
                    &mut img,
                    c.x + (r - 0.5) * c.r * 1.7,
                    c.y + c.r * 0.5,
                    14.0 + 46.0 * rnd(j, i + k as i32, seed + 6),
                    &moss,
                    seed + j as u32,
                );
            }
        }
    }
    drown(&mut img, air);
    img
}

/// Mist gathers low between the trunks, in soft steps.
fn drown(img: &mut Image, air: f32) {
    for y in 0..img.h {
        let low = ((y as f32 / img.h as f32 - 0.45) / 0.55).max(0.0);
        for x in 0..img.w {
            let c = img.get(x, y);
            if c[3] > 0 {
                let puff = fbm(x as f32 / 128.0, y as f32 / 26.0, 8, 410) - 0.5;
                let t = ((low * (0.55 + air * 0.4) + puff * low * 0.8) * 9.0 + bayer(x, y) * 0.5).round() / 9.0;
                img.put(x, y, mix(c, FOG, t));
            }
        }
    }
}

/// A beard of hanging moss.
pub fn drape(img: &mut Image, x: f32, y: f32, long: f32, ramp: &[Rgba], seed: u32) {
    let mut x = x;
    for k in 0..long as i32 {
        let t = k as f32 / long;
        x += (rnd(k / 3, y as i32, seed) - 0.5) * 0.8;
        let wide = (3.4 * (1.0 - t)).ceil() as i32;
        for w in 0..wide {
            // Ragged edges and gaps keep it from looking like a ribbon.
            if w == 0 || rnd(k, w + x as i32, seed + 1) > 0.25 {
                let px = (x as i32 + w - wide / 2).rem_euclid(img.w);
                img.put(px, y as i32 + k, step(ramp, 0.85 - 0.55 * t - 0.18 * w as f32));
            }
        }
    }
}

pub fn far_trees() -> Image {
    rank(25, 8.0, 0.74, 420)
}

pub fn mid_trees() -> Image {
    rank(13, 14.0, 0.50, 440)
}

pub fn near_trees() -> Image {
    rank(6, 23.0, 0.26, 460)
}

/// Drifting banks of ground mist, laid over the water's edge.
pub fn mist() -> Image {
    Image::from_fn(WIDE, 120, |x, y| {
        let band = 1.0 - ((y - 66) as f32 / 54.0).abs();
        let puff = fbm(x as f32 / 128.0, y as f32 / 30.0, 8, 480);
        let a = (band.max(0.0) * (puff - 0.22).max(0.0) * 9.0 + bayer(x, y) * 0.5).floor().max(0.0);
        fade(mix(FOG, GLOOM[9], 0.35), (a * 16.0) as u8)
    })
}
