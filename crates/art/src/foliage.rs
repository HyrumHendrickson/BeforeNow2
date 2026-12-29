//! Leafy masses: every bush and tree crown is built from round clumps, and
//! every clump from individually placed leaves, dark ones first.

use crate::color::{step, Ramp};
use crate::image::{Image, Rgba};
use crate::noise::{hash, rnd};

#[derive(Clone, Copy)]
pub struct Clump {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

pub const fn clump(x: f32, y: f32, r: f32) -> Clump {
    Clump { x, y, r }
}

/// Leaf shapes, as pixels around the stalk.
const LEAVES: [&[(i32, i32)]; 4] = [
    &[(0, 0), (1, 0), (2, 0), (1, 1)],
    &[(0, 0), (1, 0), (1, 1), (2, 1)],
    &[(0, 1), (1, 1), (1, 0), (2, 0)],
    &[(0, 0), (1, 0), (0, 1)],
];

/// Upper clumps are painted first so lower ones overlap them, bright tops
/// against dark undersides. `wrap` repeats the picture sideways.
pub fn foliage(img: &mut Image, clumps: &[Clump], ramp: &Ramp, seed: u32, wrap: bool) {
    let mut order: Vec<&Clump> = clumps.iter().collect();
    order.sort_by(|a, b| (a.y + a.r * 0.3).total_cmp(&(b.y + b.r * 0.3)));
    let top = clumps.iter().fold(f32::MAX, |m, c| m.min(c.y - c.r));
    let bottom = clumps.iter().fold(f32::MIN, |m, c| m.max(c.y + c.r));
    for (i, c) in order.iter().enumerate() {
        // The crown as a whole is lit from above too, not just each clump.
        let lift = 0.12 - 0.3 * (c.y - top) / (bottom - top).max(1.0);
        paint_clump(img, c, lift, ramp, hash(i as i32, 0, seed), wrap);
    }
}

fn paint_clump(img: &mut Image, c: &Clump, lift: f32, ramp: &Ramp, seed: u32, wrap: bool) {
    let mut put = |x: i32, y: i32, col: Rgba| {
        let x = if wrap { x.rem_euclid(img.w) } else { x };
        img.put(x, y, col);
    };
    let core = c.r * 0.84;
    for y in (c.y - core) as i32..=(c.y + core) as i32 {
        for x in (c.x - core) as i32..=(c.x + core) as i32 {
            let (dx, dy) = (x as f32 - c.x, y as f32 - c.y);
            if dx * dx + dy * dy < core * core {
                put(x, y, step(ramp, 0.2 + lift - 0.18 * dy / core));
            }
        }
    }
    let count = (c.r * c.r * 0.75) as i32;
    let mut leaves: Vec<(f32, i32, i32, usize)> = (0..count)
        .map(|i| {
            let (a, d) = (rnd(i, 1, seed) * std::f32::consts::TAU, rnd(i, 2, seed).sqrt());
            let (nx, ny) = (a.cos() * d, a.sin() * d);
            let light = 0.47 - 0.40 * ny - 0.24 * nx + (rnd(i, 3, seed) - 0.5) * 0.22 + lift;
            let at = |c: f32, n: f32| (c + n * core * 1.12).round() as i32;
            (light, at(c.x, nx), at(c.y, ny), (hash(i, 4, seed) % 4) as usize)
        })
        .collect();
    leaves.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (light, x, y, form) in leaves {
        for &(dx, dy) in LEAVES[form] {
            put(x + dx, y + dy, step(ramp, light));
        }
    }
}
