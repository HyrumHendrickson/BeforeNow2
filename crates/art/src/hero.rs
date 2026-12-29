//! The hooded wanderer. Each frame is a pose; one painter dresses them all.

use crate::color::{hex, step};
use crate::image::{Image, Rgba};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};
use std::f32::consts::TAU;

/// Frame size. The feet rest on row `FEET`, centred on column 24.
pub const SIZE: i32 = 48;
pub const FEET: i32 = 47;

const IDLE: i32 = 8;
const RUN: i32 = 10;
const RISE: i32 = IDLE + RUN;
const APEX: i32 = RISE + 1;
const FALL: i32 = APEX + 1;
const DIVE: i32 = FALL + 1;
const LAND: i32 = DIVE + 1;
const SKID: i32 = LAND + 1;
const BLINK: i32 = SKID + 1;
const DASH: i32 = BLINK + 1;
const CLING: i32 = DASH + 1;
const FRAMES: i32 = CLING + 1;
/// Pixels of ground covered by one full run cycle.
const CYCLE: f32 = 58.0;

/// Picks the frame that suits what the hero is doing.
pub fn frame(h: &sim::Hero, time: f32) -> i32 {
    if h.dashing > 0.0 {
        return DASH;
    }
    if h.cling != 0.0 {
        return CLING;
    }
    if !h.grounded {
        return match h.vy {
            v if v < -110.0 => RISE,
            v if v < 60.0 => APEX,
            v if v < 260.0 => FALL,
            _ => DIVE,
        };
    }
    if h.vx.abs() > 12.0 && h.vx * h.facing < 0.0 {
        return SKID;
    }
    if h.vx.abs() > 25.0 {
        return IDLE + ((h.stride / CYCLE).fract() * RUN as f32) as i32 % RUN;
    }
    if h.landed < 0.09 {
        return LAND;
    }
    if time % 3.7 < 0.12 {
        BLINK
    } else {
        (time * 6.0) as i32 % IDLE
    }
}

struct Pose {
    /// Upper body offset; positive `drop` is a crouch.
    lean: f32,
    drop: f32,
    /// How far the hem and the hood's tip trail behind, and rise.
    trail: f32,
    lift: f32,
    /// Feet, relative to the centre and the ground.
    feet: [Pt; 2],
    open: bool,
}

const STAND: [Pt; 2] = [(-3.5, 0.0), (3.5, 0.0)];

fn pose(f: i32) -> Pose {
    let still = Pose { lean: 0.0, drop: 0.0, trail: 0.0, lift: 0.0, feet: STAND, open: true };
    match f {
        _ if f < IDLE => {
            let a = f as f32 / IDLE as f32 * TAU;
            Pose { drop: 0.5 + 0.5 * a.sin(), trail: 0.8 + 0.8 * (a - 1.0).sin(), ..still }
        }
        _ if f < RISE => {
            let a = (f - IDLE) as f32 / RUN as f32 * TAU;
            let foot = |a: f32| (1.0 + a.cos() * 8.0, -(a.sin().max(0.0)) * 6.5);
            let bounce = (a * 2.0 + 0.6).sin();
            Pose {
                lean: 3.6,
                drop: 0.6 + bounce * 1.2,
                trail: 6.0 + (a * 2.0 - 0.8).sin() * 1.4,
                lift: 2.6 - bounce * 1.3,
                feet: [foot(-a), foot(-a + TAU / 2.0)],
                open: true,
            }
        }
        RISE => Pose { lean: 1.6, drop: -1.5, trail: 3.5, lift: -2.5, feet: [(-5.0, -0.5), (3.5, -5.0)], ..still },
        APEX => Pose { lean: 1.0, drop: -1.0, trail: 3.0, lift: 1.5, feet: [(-4.0, -3.0), (4.0, -5.0)], ..still },
        FALL => Pose { lean: 0.6, drop: -0.5, trail: 3.5, lift: 5.0, feet: [(-3.5, -3.0), (4.5, -2.5)], ..still },
        DIVE => Pose { lean: 0.6, drop: 0.0, trail: 4.0, lift: 8.0, feet: [(-3.5, -1.5), (4.0, -3.0)], ..still },
        LAND => Pose { lean: 0.8, drop: 4.0, trail: -1.0, lift: 1.0, feet: [(-5.5, 0.0), (5.5, 0.0)], open: false },
        SKID => Pose { lean: -3.0, drop: 1.5, trail: -4.5, lift: 1.5, feet: [(-3.0, 0.0), (8.0, 0.0)], ..still },
        DASH => Pose { lean: 6.5, drop: 3.0, trail: 10.0, lift: 7.0, feet: [(-9.0, -5.0), (-4.0, -2.0)], ..still },
        CLING => Pose { lean: 2.4, drop: 0.0, trail: 1.0, lift: 4.0, feet: [(5.0, -8.0), (6.0, -1.0)], ..still },
        _ => Pose { drop: 0.5, trail: 0.8, open: false, ..still },
    }
}

pub fn sheet() -> Image {
    let mut img = Image::new(SIZE * FRAMES, SIZE);
    for f in 0..FRAMES {
        let mut one = Image::new(SIZE, SIZE);
        paint(&mut one, &pose(f));
        img.stamp(&one, f * SIZE, 0);
    }
    img
}

fn paint(img: &mut Image, p: &Pose) {
    let ground = FEET as f32;
    let hip = (24.0 + p.lean * 0.3, ground - 9.0 + p.drop * 0.6);
    // The far leg, then the near one.
    for (i, &(fx, fy)) in p.feet.iter().enumerate() {
        leg(img, (hip.0 + fx.signum(), hip.1), (24.0 + fx, ground + fy), i == 1);
    }
    cloak(img, p, ground);
    hood(img, p, ground);
    img.outline(INK);
}

fn leg(img: &mut Image, hip: Pt, foot: Pt, near: bool) {
    const LEG: [Rgba; 3] = [hex(0x2c1f30), hex(0x43303f), hex(0x5a4350)];
    let shade = if near { &BARK[2..] } else { &BARK[1..4] };
    limb(img, hip, (foot.0, foot.1 - 3.0), 2.0, 1.7, &LEG, 150);
    let (x, y) = (foot.0.round() as i32, foot.1.round() as i32);
    img.rect(x - 2, y - 4, 4, 4, step(shade, 0.4));
    img.rect(x - 2, y - 1, 6, 1, step(shade, 0.05));
    img.rect(x - 2, y - 3, 5, 2, step(shade, 0.45));
    img.rect(x - 1, y - 5, 3, 1, step(shade, 0.8));
    img.rect(x + 1, y - 3, 2, 1, step(shade, 0.8));
}

fn cloak(img: &mut Image, p: &Pose, g: f32) {
    let (cx, d) = (24.0 + p.lean * 0.55, p.drop);
    let neck = g - 22.0 + d;
    let hem = g - 5.5 - p.lift * 0.35 + d * 0.3;
    let back = (24.0 - 9.5 - p.trail, hem - p.lift);
    let front = (24.0 + 9.0 - p.trail * 0.25, hem - p.lift * 0.25);
    let mid = 24.0 - p.trail * 0.6;
    let shape = curve(&[
        (cx - 5.5, neck),
        (cx + 5.0, neck),
        (cx + 8.0, neck + 7.0),
        front,
        (front.0 - 4.0, hem + 1.2),
        (mid, hem + 0.4),
        (back.0 + 3.5, back.1 + 1.6),
        back,
        (cx - 8.8 - p.trail * 0.35, neck + 7.0),
    ]);
    fill(img, &shape, |_, _, u, v| {
        let fold = ((u * 3.1 + 0.12 + p.trail * 0.05) * TAU * (0.75 + 0.25 * v)).sin();
        let light = 0.80 - (u - 0.42).abs() * 0.75 + fold * 0.17 * (0.3 + v) - (1.0 - v).powi(3) * 0.45;
        step(&CLOAK, light)
    });
    trim(img);
}

/// A stitched gold line just above the hem.
fn trim(img: &mut Image) {
    let src = img.clone();
    let red = |x, y| CLOAK.contains(&src.get(x, y));
    for x in 0..SIZE {
        let Some(low) = (0..SIZE).rev().find(|&y| red(x, y)) else { continue };
        if red(x, low - 2) {
            img.put(x, low - 1, GOLD[if x % 3 == 0 { 0 } else { 1 }]);
        }
    }
}

fn hood(img: &mut Image, p: &Pose, g: f32) {
    let (x, y) = (24.0 + p.lean, g - 26.5 + p.drop);
    let tip = (x - 13.5 - p.trail * 0.7, y - 1.0 - p.lift * 0.9);
    let cowl = curve(&[
        (x + 1.5, y - 10.2),
        (x + 8.2, y - 5.5),
        (x + 9.8, y + 1.5),
        (x + 7.0, y + 7.6),
        (x, y + 8.8),
        (x - 7.0, y + 7.0),
        (x - 9.6, y + 1.0),
        (tip.0 + 1.0, tip.1 + 1.6),
        tip,
        (x - 7.5, y - 7.2),
    ]);
    fill(img, &cowl, |px, py, _, _| {
        let (dx, dy) = ((px as f32 + 0.5 - x) / 10.0, (py as f32 + 0.5 - y) / 10.0);
        let crease = if (dx + 0.45 + dy * 0.35).abs() < 0.07 && dy > -0.6 { 0.2 } else { 0.0 };
        step(&CLOAK, 0.60 - dy * 0.42 - (dx + 0.1).abs() * 0.22 - crease)
    });
    // The rim of the hood catches the light around a face lost in shadow.
    let (fx, fy) = (x + 3.6, y + 1.0);
    let oval = |r: f32| -> Vec<Pt> {
        (0..24).map(|i| i as f32 / 24.0 * TAU).map(|a| (fx + a.cos() * (4.9 + r), fy + a.sin() * (5.3 + r))).collect()
    };
    fill(img, &oval(1.3), |_, _, _, v| step(&CLOAK, 1.05 - v * 0.6));
    fill(img, &oval(0.0), |_, _, _, v| if v < 0.3 { hex(0x140a16) } else { hex(0x24132a) });
    for ex in [fx - 1.6, fx + 2.4] {
        let (ex, ey) = (ex.floor() as i32, (fy - 0.5).round() as i32);
        if p.open {
            img.rect(ex, ey - 1, 2, 3, LIGHT);
            img.put(ex, ey - 1, hex(0xfffbe8));
        } else {
            img.rect(ex, ey + 1, 2, 1, GOLD[1]);
        }
    }
    disc(img, x + 2.5, y + 9.0, 1.6, GOLD[1]);
    img.put(x as i32 + 2, y as i32 + 8, GOLD[2]);
}
