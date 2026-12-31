//! A coat on a pole, stuffed with last year's straw, and a sack for a head.

use crate::color::{hex, step};
use crate::image::{Image, Rgba};
use crate::noise::{lerp, rnd};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};
use sim::{
    foe::{Act, Blow, Foe, ALOFT, HOP},
    tune::CROW_WIND,
};

/// Frame size, and how far down it the ground is. It faces right.
pub const W: i32 = 96;
pub const H: i32 = 94;
pub const FOOT: i32 = 92;

/// How much of the pole shows under the coat.
const STAKE: f32 = 9.0;

const COAT: [Rgba; 5] = [hex(0x2a2742), hex(0x3d3b5e), hex(0x54577d), hex(0x737a9b), hex(0x9aa3b4)];
const SACK: [Rgba; 5] = [hex(0x6b4a3a), hex(0x94694a), hex(0xbb8f5e), hex(0xd8b57d), hex(0xefd9a6)];

#[derive(Clone, Copy)]
struct Pose {
    /// How far it leans, in radians, and how far off the ground it is.
    lean: f32,
    up: f32,
    /// How far down it has sunk on its pole.
    sunk: f32,
    /// The way each arm points: 0 is ahead, less than 0 is up.
    arms: [f32; 2],
    awake: bool,
}

const STILL: Pose = Pose { lean: 0.0, up: 0.0, sunk: 0.0, arms: [-0.08, 3.2], awake: false };

/// Standing, hopping, an arm going up, coming down, spent, knocked back, and
/// falling to pieces.
const FRAMES: [Pose; 13] = [
    STILL,
    Pose { lean: 0.10, sunk: 4.0, arms: [0.25, 2.9], awake: true, ..STILL },
    Pose { lean: 0.22, up: 7.0, arms: [-0.35, 3.5], awake: true, ..STILL },
    Pose { lean: 0.16, up: 4.0, arms: [-0.15, 3.3], awake: true, ..STILL },
    Pose { lean: -0.14, sunk: 2.0, arms: [-1.2, 2.8], awake: true, ..STILL },
    Pose { lean: -0.26, sunk: 3.0, arms: [-2.1, 2.6], awake: true, ..STILL },
    Pose { lean: 0.34, sunk: 2.0, arms: [0.25, 3.9], awake: true, ..STILL },
    Pose { lean: 0.40, sunk: 5.0, arms: [0.85, 3.7], awake: true, ..STILL },
    Pose { lean: -0.42, up: 2.0, arms: [-0.9, 3.9], awake: true, ..STILL },
    Pose { lean: 0.3, sunk: 8.0, arms: [0.6, 2.7], ..STILL },
    Pose { lean: 0.6, sunk: 18.0, arms: [0.9, 2.4], ..STILL },
    Pose { lean: 0.8, sunk: 30.0, arms: [0.5, 2.6], ..STILL },
    Pose { lean: 0.9, sunk: 40.0, arms: [0.1, 3.0], ..STILL },
];

/// How long it takes to come apart, and to be gone.
pub const APART: f32 = 0.5;

pub fn frame(f: &Foe) -> i32 {
    let t = f.time;
    match f.act {
        Act::Walk if t % HOP / HOP < ALOFT * 0.6 => 2,
        Act::Walk if t % HOP / HOP < ALOFT => 3,
        Act::Walk => 1,
        Act::Wind(_) if t < CROW_WIND * 0.35 => 4,
        Act::Wind(_) => 5,
        Act::Strike(Blow::Swipe) => 6,
        Act::Spent(_) => {
            if t < 0.45 {
                7
            } else {
                1
            }
        }
        Act::Reel => 8,
        Act::Beaten => 9 + ((t / APART * 4.0) as i32).min(3),
        _ => 0,
    }
}

pub fn sheet() -> Image {
    let mut img = Image::new(W * FRAMES.len() as i32, H);
    for (i, p) in FRAMES.iter().enumerate() {
        img.stamp(&figure(p), i as i32 * W, 0);
    }
    img
}

fn figure(p: &Pose) -> Image {
    // Straight up and down it is easy to think about; this leans it over.
    let at = |x: f32, y: f32| {
        let y = (y + STAKE - p.sunk).max(2.0 + y * 0.12);
        let (s, c) = p.lean.sin_cos();
        (W as f32 / 2.0 + x * c + y * s, FOOT as f32 - p.up - y * c + x * s * 0.6)
    };
    let mut img = Image::new(W, H);
    part(&mut img, |m| limb(m, at(0.0, -STAKE), at(0.0, 30.0), 1.6, 1.9, &BARK, 1100));
    let shoulders = [at(3.0, 38.0), at(-3.0, 38.0)];
    arm(&mut img, shoulders[1], p.arms[1] + p.lean, 1101);
    coat(&mut img, &at);
    arm(&mut img, shoulders[0], p.arms[0] + p.lean, 1105);
    head(&mut img, at(1.5, 47.0), p);
    img
}

fn part(img: &mut Image, f: impl FnOnce(&mut Image)) {
    let mut one = Image::new(img.w, img.h);
    f(&mut one);
    one.outline(INK);
    img.stamp(&one, 0, 0);
}

/// Wisps of straw, fanning out from a cuff or a collar.
fn straw(img: &mut Image, from: Pt, way: f32, long: f32, n: i32, seed: u32) {
    for i in 0..n {
        let a = way + (i as f32 / (n - 1) as f32 - 0.5) * 1.5 + (rnd(i, 0, seed) - 0.5) * 0.3;
        let far = long * (0.7 + 0.5 * rnd(i, 1, seed));
        for k in 0..(far * 2.0) as i32 {
            let d = k as f32 / 2.0;
            let droop = d * d * 0.02;
            img.put((from.0 + a.cos() * d) as i32, (from.1 + a.sin() * d + droop) as i32, WHEAT[(i % 4) as usize]);
        }
    }
}

/// A stick in a sleeve that is too wide for it, with straw where a hand goes.
fn arm(img: &mut Image, from: Pt, a: f32, seed: u32) {
    let along = |d: f32| (from.0 + a.cos() * d, from.1 + a.sin() * d);
    part(img, |m| {
        straw(m, along(19.0), a, 9.0, 7, seed);
        limb(m, along(16.0), along(24.0), 1.2, 0.8, &BARK[2..], seed + 1);
        limb(m, along(0.0), along(19.0), 3.4, 4.6, &COAT, seed + 2);
        // Tatters under the cuff.
        for k in 0..4 {
            let (x, y) = along(10.0 + k as f32 * 3.0);
            let hang = 4.0 + rnd(k, 0, seed + 3) * 5.0;
            for d in 0..hang as i32 {
                m.rect(x as i32, y as i32 + 2 + d, 2, 1, COAT[if k % 2 == 0 { 1 } else { 2 }]);
            }
        }
    });
}

fn coat(img: &mut Image, at: &impl Fn(f32, f32) -> Pt) {
    part(img, |m| {
        straw(m, at(0.0, 12.0), 1.57, 9.0, 11, 1110);
        let shape = [
            at(-6.0, 42.0),
            at(6.0, 42.0),
            at(8.5, 32.0),
            at(8.0, 22.0),
            at(11.5, 11.0),
            at(5.0, 12.5),
            at(1.0, 9.0),
            at(-4.0, 13.0),
            at(-11.0, 10.0),
            at(-8.0, 22.0),
            at(-8.5, 32.0),
        ];
        fill(m, &shape, |x, y, u, v| {
            let fold = ((u * 9.0) as i32 % 3 == 1) as i32 as f32 * 0.14 * v;
            step(&COAT, 0.86 - u * 0.5 - v * 0.18 - fold + (rnd(x / 2, y / 2, 1111) - 0.5) * 0.12)
        });
        // A rope for a belt, a patch, and two buttons that match nothing.
        for k in -7..=7 {
            let (x, y) = at(k as f32, 23.0);
            m.rect(x as i32, y as i32, 1, 2, SACK[if k % 2 == 0 { 2 } else { 3 }]);
        }
        let (x, y) = at(-5.0, 19.0);
        m.rect(x as i32, y as i32, 5, 4, SACK[1]);
        m.rect(x as i32, y as i32, 5, 1, SACK[2]);
        for (y, c) in [(35.0, GOLD[1]), (29.0, STEEL[2])] {
            let (x, y) = at(2.0, y);
            m.rect(x as i32, y as i32, 2, 2, c);
        }
    });
}

fn head(img: &mut Image, (x, y): Pt, p: &Pose) {
    let tip = p.lean * 7.0;
    part(img, |m| {
        straw(m, (x - 1.0, y + 7.0), 1.57, 7.0, 9, 1120);
        let sack = [(-7.0, -5.0), (0.0, -9.0), (7.0, -5.0), (8.0, 2.0), (4.0, 8.0), (-4.0, 8.0), (-8.0, 2.0)];
        let sack = sack.map(|(dx, dy)| (x + dx, y + dy));
        fill(m, &curve(&sack), |px, py, u, v| {
            let weave = if (px + py) % 3 == 0 { 0.07 } else { 0.0 };
            step(&SACK, 0.98 - u * 0.42 - v * 0.30 - weave)
        });
        let (ix, iy) = (x as i32, y as i32);
        for ex in [ix - 1, ix + 4] {
            m.rect(ex, iy - 2, 3, 3, INK);
            if p.awake {
                m.rect(ex + 1, iy - 1, 2, 2, FLAME[3]);
            }
        }
        // A mouth sewn shut by somebody in a hurry.
        for k in 0..9 {
            m.put(ix - 2 + k, iy + 4 + i32::from(k == 0 || k == 8), INK);
            if k % 2 == 1 {
                m.rect(ix - 2 + k, iy + 3, 1, 3, INK);
            }
        }
    });
    part(img, |m| {
        // The brim sags at both ends, and the crown has been sat on.
        for k in -13i32..=13 {
            let sag = (k as f32 / 13.0).powi(2) * 3.5;
            let (bx, by) = (x + k as f32, y - 6.0 + sag + tip * k as f32 / 26.0);
            for d in 0..3 {
                let light = 0.9 - d as f32 * 0.28 - (k + 13) as f32 / 80.0;
                m.put(bx as i32, by as i32 + d, step(&WHEAT, light - 0.25 * f32::from(rnd(k, d, 1130) > 0.8)));
            }
        }
        let crown = [(-7.0, -6.0), (-6.0, -14.0), (-1.0, -17.0), (3.0, -15.0), (6.0, -14.0), (7.5, -6.0)];
        let crown = crown.map(|(dx, dy)| (x + dx + tip * 0.3, y + dy));
        fill(m, &curve(&crown), |px, py, u, v| {
            let plait = if (px + py * 2) % 5 == 0 { 0.2 } else { 0.0 };
            let band = if v > 0.62 && v < 0.84 { 0.5 } else { 0.0 };
            step(&WHEAT, 0.96 - u * 0.5 - plait - band)
        });
        disc(m, x + lerp(3.0, 4.0, 0.5), y - 9.0, 1.4, hex(0x8f7fb8));
    });
}
