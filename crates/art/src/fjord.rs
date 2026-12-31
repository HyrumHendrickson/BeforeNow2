//! What grows and what waits beside the fjord.

use crate::color::{step, Ramp};
use crate::image::Image;
use crate::noise::{clods, hash, rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, fill, limb, Pt};

/// One spruce, from its snowy tip to its skirts. Boughs hang in tiers: dark
/// inside, snow along their backs, and a shadow under each.
pub fn spruce(img: &mut Image, cx: f32, foot: f32, tall: f32, green: &Ramp, snow: &Ramp, seed: u32) {
    let tiers = (tall / 11.0).clamp(5.0, 15.0);
    for y in (foot - tall) as i32..=foot as i32 {
        let t = 1.0 - (foot - y as f32) / tall;
        // Tiers crowd together near the tip.
        let place = t.powf(0.85) * tiers;
        let (tier, p) = (place as i32, place.fract());
        for side in [-1.0f32, 1.0] {
            let stretch = 0.85 + 0.3 * rnd(tier, side as i32, seed);
            let half = tall * 0.235 * t.powf(0.8) * (0.50 + 0.62 * p) * stretch + 0.8;
            for k in 0..=(half as i32) {
                let out = k as f32 / half.max(1.0);
                let x = (cx + side * k as f32) as i32;
                // Bough ends droop, and break up into needles.
                let sag = (p + out * 0.22).min(1.2);
                if out > 0.72 && rnd(x, y, seed + 1) < (out - 0.72) * 2.4 {
                    continue;
                }
                let light = if side < 0.0 { 0.16 } else { -0.10 };
                let clump = smooth(x as f32 / 3.2, y as f32 / 2.4, FAR, seed + 2);
                let laden = sag > 0.42 && sag < 0.98 && clump + out * 0.25 > 0.52;
                let c = if laden {
                    step(snow, 0.62 + light * 1.3 + (sag - 0.6) * -0.6 + (clump - 0.5) * 0.4)
                } else if sag >= 0.98 {
                    green[0]
                } else {
                    step(green, 0.34 + light + (sag - 0.4) * 0.5 + (clump - 0.5) * 0.6)
                };
                img.put(x, y, c);
            }
        }
    }
}

/// Three trees side by side.
pub const TREE_W: i32 = 128;
pub const TREE_H: i32 = 236;

pub fn spruces() -> Image {
    let mut img = Image::new(TREE_W * 3, TREE_H);
    for (i, tall) in [226.0, 186.0, 144.0].into_iter().enumerate() {
        let mut one = Image::new(TREE_W, TREE_H);
        let h = TREE_H as f32;
        limb(&mut one, (64.0, h + 3.0), (64.0, h - 40.0), 6.0, 4.0, &TAR, 1000 + i as u32);
        spruce(&mut one, 64.0, h - 13.0, tall - 13.0, &SPRUCE, &SNOW, 1003 + i as u32 * 7);
        // Snow banked against the foot.
        for x in 40..90 {
            let rise = (7.0 * (1.0 - ((x - 64) as f32 / 25.0).powi(2))) as i32;
            for k in 0..rise {
                one.put(x, TREE_H - 1 - k, step(&SNOW, 0.45 + 0.09 * k as f32));
            }
        }
        img.stamp(&one, i as i32 * TREE_W, 0);
    }
    img
}

/// A boulder with a cap of snow.
fn boulder(img: &mut Image, x: f32, y: f32, rx: f32, ry: f32, seed: u32) {
    let shape: Vec<Pt> = (0..9)
        .map(|i| {
            let (a, r) = (i as f32 / 9.0 * std::f32::consts::TAU, 0.88 + 0.22 * rnd(i, 0, seed));
            (x + a.cos() * rx * r, y + a.sin() * ry * r)
        })
        .collect();
    fill(img, &curve(&shape), |px, py, u, v| {
        let c = clods(px as f32, py as f32, 7.0, seed);
        let deep = 0.20 + 0.10 * smooth(px as f32 / 4.0, 0.0, FAR, seed + 1);
        if v < deep {
            return step(&SNOW, 0.98 - u * 0.22 - v);
        }
        step(&GNEISS, 0.86 - u * 0.44 - v * 0.42 + (rnd(c.id as i32, 0, seed) - 0.5) * 0.22)
    });
}

/// Stones piled by travellers, one each.
pub fn cairn() -> Image {
    let mut img = Image::new(46, 56);
    for (i, (x, y, rx, ry)) in [
        (13.0, 50.0, 11.0, 7.0),
        (33.0, 50.0, 11.0, 7.0),
        (23.0, 42.0, 14.0, 6.5),
        (17.0, 33.0, 8.5, 5.0),
        (30.0, 33.0, 7.5, 5.0),
        (23.0, 25.0, 9.0, 4.8),
        (24.0, 17.0, 6.0, 4.2),
        (22.5, 10.0, 4.0, 3.6),
    ]
    .into_iter()
    .enumerate()
    {
        boulder(&mut img, x, y, rx, ry, 1020 + i as u32);
    }
    img.outline(CRAG[0]);
    img
}

/// Settles snow on every top edge of a finished picture, up to `deep` pixels.
pub fn snowfall_on(img: &mut Image, deep: f32, seed: u32) {
    let src = img.clone();
    let full = |x: i32, y: i32| src.get(x, y)[3] > 0;
    for x in 0..src.w {
        for y in 0..src.h {
            if full(x, y) && !full(x, y - 1) {
                // Steep edges shed most of theirs.
                let flat = i32::from(!full(x - 2, y - 3)) + i32::from(!full(x + 2, y - 3));
                let heap = (deep * (0.45 + 0.7 * smooth(x as f32 / 6.0, 0.0, FAR, seed)) * flat as f32 / 2.0) as i32;
                for k in -1..heap {
                    if k < 0 || full(x, y + k) {
                        let ragged = 0.98 - 0.42 * k as f32 / deep - 0.1 * (hash(x, k, seed) % 2) as f32;
                        img.put(x, y + k, step(&SNOW, ragged));
                    }
                }
            }
        }
    }
}
