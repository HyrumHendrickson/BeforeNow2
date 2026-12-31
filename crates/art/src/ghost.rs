//! The ghosts: empty robes cut from the same cloth as the wanderer's, with a
//! round hood, a ragged cape, and torn tails that drift. One streams on the
//! wind, one hangs with its sleeves raised, one leans into the weather, one
//! lies out flat as on water, a broad one holds its sleeves full, and one
//! hangs straight, hands raised, as if about to sing.

use crate::color::{bayer, fade, hex, step};
use crate::image::{Image, Rgba};
use crate::noise::rnd;
use crate::shape::{fill, Pt};
use std::f32::consts::{PI, TAU};

pub const GHOST_W: i32 = 120;
pub const GHOST_H: i32 = 112;
pub const GHOST_FRAMES: i32 = 16;
/// Where each one's middle is, so that it can turn about without a jump.
pub const MIDDLE: [i32; 6] = [66, 60, 62, 64, 60, 60];

mod robe;

use robe::{capelet, hood, lantern_eyes, sleeves};

const LINE: Rgba = hex(0x222a52);
const ROBES: [[Rgba; 6]; 6] = [
    [hex(0x3a4a82), hex(0x5670a6), hex(0x7f9cc6), hex(0xacc4dc), hex(0xd6e4e6), hex(0xfdf8e6)],
    [hex(0x2a5468), hex(0x41807f), hex(0x6aa893), hex(0x9accab), hex(0xcbe8c6), hex(0xf8fbdf)],
    [hex(0x4a4486), hex(0x6c66ac), hex(0x968fcb), hex(0xbdb8e0), hex(0xdedcf0), hex(0xfffaf2)],
    [hex(0x1d4468), hex(0x2a6c92), hex(0x4499b8), hex(0x7cc6d6), hex(0xbce9ea), hex(0xf4fffa)],
    [hex(0x5a4262), hex(0x866068), hex(0xb58a70), hex(0xd8b68c), hex(0xf0dcb6), hex(0xfffaea)],
    [hex(0x5c2c4a), hex(0x8c4260), hex(0xb9657a), hex(0xdb95a0), hex(0xf2c8c8), hex(0xfff4ee)],
];

/// One row for each power, one column for each moment of a loop.
pub fn ghosts() -> Image {
    let mut img = Image::new(GHOST_W * GHOST_FRAMES, GHOST_H * ROBES.len() as i32);
    for who in 0..ROBES.len() as i32 {
        for f in 0..GHOST_FRAMES {
            img.stamp(&ghost(who, f as f32 / GHOST_FRAMES as f32), f * GHOST_W, who * GHOST_H);
        }
    }
    img
}

/// Paints one part with its own line round it, then lays it on the picture.
fn part(img: &mut Image, line: Rgba, f: impl FnOnce(&mut Image)) {
    let mut one = Image::new(img.w, img.h);
    f(&mut one);
    one.outline(line);
    img.stamp(&one, 0, 0);
}

struct Tail {
    root: Pt,
    from: f32,
    to: f32,
    long: f32,
    wide: f32,
    seed: i32,
    light: f32,
    sway: f32,
}

/// One torn tail of cloth, as an outline: down one side, a split end, back up.
fn tail(img: &mut Image, s: &Tail, robe: &[Rgba], t: f32) {
    let ph = rnd(s.seed, 0, 90) * TAU;
    let (mut x, mut y) = s.root;
    let (mut left, mut right) = (vec![], vec![]);
    let n = 28;
    let mut end = (0.0, 0.0, 0.0);
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let wave = (TAU * (t - u * 0.85) + ph).sin() * s.sway * u;
        let a = s.from + (s.to - s.from) * u.powf(0.8) + wave;
        x += a.cos() * s.long / n as f32;
        y += a.sin() * s.long / n as f32;
        let nick = |k: i32| if rnd(s.seed * 7 + k, i / 5, 91) > 0.55 { 2.2 } else { 0.0 };
        let w = s.wide * (1.0 - 0.60 * u) * (0.8 + 0.2 * (u * 6.0).min(1.0));
        let (nx, ny) = (-a.sin(), a.cos());
        left.push((x + nx * (w - nick(1) * u), y + ny * (w - nick(1) * u)));
        right.push((x - nx * (w - nick(2) * u), y - ny * (w - nick(2) * u)));
        end = (x, y, a);
    }
    let (ex, ey, a) = end;
    let w = s.wide * 0.48;
    let p =
        |along: f32, across: f32| (ex + a.cos() * along - a.sin() * across, ey + a.sin() * along + a.cos() * across);
    let mut poly = left;
    poly.extend([
        p(8.0 + rnd(s.seed, 3, 92) * 6.0, w * 0.6),
        p(-3.0, w * 0.1),
        p(3.0 + rnd(s.seed, 4, 92) * 6.0, -w * 0.9),
    ]);
    right.reverse();
    poly.extend(right);
    part(img, robe[0], |l| {
        fill(l, &poly, |_, py, u, _| {
            let d = ((py as f32 - s.root.1) / s.long).clamp(0.0, 1.0);
            let crease = if (u - 0.62).abs() < 0.12 { -0.17 } else { 0.0 };
            step(robe, s.light - (u - 0.3).abs() * 0.42 + crease - d * 0.10)
        })
    });
}

struct Form {
    head: Pt,
    from: f32,
    to: f32,
    long: f32,
    spread: f32,
    wide: f32,
    n: i32,
    sway: f32,
    size: f32,
    tilt: f32,
}

fn ghost(who: i32, t: f32) -> Image {
    let mut img = Image::new(GHOST_W, GHOST_H);
    let robe = &ROBES[who as usize];
    let f = [
        Form {
            head: (76.0, 34.0),
            from: PI * 0.62,
            to: PI * 0.86,
            long: 62.0,
            spread: 5.6,
            wide: 4.0,
            n: 6,
            sway: 0.62,
            size: 0.80,
            tilt: 0.24,
        },
        Form {
            head: (60.0, 28.0),
            from: PI * 0.50,
            to: PI * 0.57,
            long: 68.0,
            spread: 5.4,
            wide: 3.7,
            n: 6,
            sway: 0.50,
            size: 0.78,
            tilt: 0.0,
        },
        Form {
            head: (64.0, 36.0),
            from: PI * 0.52,
            to: PI * 0.70,
            long: 58.0,
            spread: 6.8,
            wide: 4.2,
            n: 6,
            sway: 0.55,
            size: 0.84,
            tilt: 0.16,
        },
        Form {
            head: (80.0, 40.0),
            from: PI * 0.74,
            to: PI * 0.98,
            long: 60.0,
            spread: 5.4,
            wide: 3.8,
            n: 6,
            sway: 0.74,
            size: 0.80,
            tilt: 0.34,
        },
        Form {
            head: (60.0, 32.0),
            from: PI * 0.50,
            to: PI * 0.54,
            long: 58.0,
            spread: 8.6,
            wide: 4.8,
            n: 7,
            sway: 0.38,
            size: 0.92,
            tilt: 0.0,
        },
        Form {
            head: (60.0, 26.0),
            from: PI * 0.50,
            to: PI * 0.50,
            long: 74.0,
            spread: 6.2,
            wide: 4.4,
            n: 6,
            sway: 0.28,
            size: 0.80,
            tilt: -0.06,
        },
    ];
    let f = &f[who as usize];
    let (hx, hy) = f.head;
    let neck = (hx - 2.0 - f.tilt * 14.0, hy + 7.0 * f.size);
    // Tails behind, then tails before.
    for (layer, light, len) in [(0, 0.34, 1.0), (1, 0.66, 0.84)] {
        let n = f.n - layer;
        for i in 0..n {
            let k = i as f32 / (n - 1) as f32 * 2.0 - 1.0;
            let seed = who * 50 + layer * 10 + i;
            let s = Tail {
                root: (neck.0 + k * f.spread, neck.1 + 7.0 + k * f.spread * f.tilt),
                from: f.from - k * 0.20,
                to: f.to - k * 0.30,
                long: f.long * len * (0.62 + 0.55 * rnd(seed, 1, 93)),
                wide: f.wide,
                seed,
                light: light - k * 0.05,
                sway: f.sway,
            };
            tail(&mut img, &s, robe, t);
        }
    }
    sleeves(&mut img, neck, who, robe, t);
    capelet(&mut img, neck, f, robe, t);
    hood(&mut img, f, robe, t, who);
    img.outline(LINE);
    vanish(&mut img, neck, f);
    lantern_eyes(&mut img, f, t);
    img
}

/// The robe thins to nothing at the ends, in three clean steps.
fn vanish(img: &mut Image, (nx, ny): Pt, f: &Form) {
    let a = (f.from + f.to * 2.0) / 3.0;
    for y in 0..GHOST_H {
        for x in 0..GHOST_W {
            let c = img.get(x, y);
            if c[3] == 0 {
                continue;
            }
            let along = ((x as f32 - nx) * a.cos() + (y as f32 - ny) * a.sin() - 8.0) / f.long;
            let v = (along - 0.36) / 0.66 + bayer(x, y) * 0.16;
            let k = if v < 0.0 {
                1.0
            } else if v < 0.30 {
                0.86
            } else if v < 0.55 {
                0.66
            } else if v < 0.8 {
                0.42
            } else {
                0.20
            };
            img.put(x, y, fade(c, (c[3] as f32 * k) as u8));
        }
    }
}
