//! Water, fire and ghost light: the swamp's moving pictures.

use crate::color::{bayer, fade, hex, step};
use crate::image::{Image, CLEAR};
use crate::noise::{rnd, smooth};
use crate::palette::*;
use std::f32::consts::TAU;

/// Water repeats every four tiles, and moves through this many frames.
pub const WATER_W: i32 = 64;
pub const WATER_FRAMES: i32 = 12;
/// Rows of the sheet: the surface, then three darker depths.
pub const DEPTHS: i32 = 4;

pub fn water() -> Image {
    Image::from_fn(WATER_W * WATER_FRAMES, 16 * DEPTHS, |sx, y| {
        let (x, f) = ((sx % WATER_W) as f32 / WATER_W as f32, (sx / WATER_W) as f32 / WATER_FRAMES as f32);
        let wave = (TAU * (x * 2.0 + f)).sin() + 0.7 * (TAU * (x * 3.0 - f)).sin();
        let top = 3 + (wave * 0.75).round() as i32;
        if y < top {
            return CLEAR;
        }
        let d = (y - top) as f32;
        if d < 1.0 {
            return if wave > -0.3 { MURK[5] } else { MURK[4] };
        }
        // Lazy streaks of light that thin out with depth.
        let streak = (TAU * (x * 2.0 + f) + d * 1.3).sin() + (TAU * (x - f) - d * 0.7).sin();
        let glint = streak > 1.55 && (y % 3 == 0) && d < 26.0;
        let v = 0.62 - d / 74.0 + if glint { 0.17 } else { 0.0 };
        let c = step(&MURK[..5], v + bayer(sx, y) * 0.07);
        fade(c, (216.0 + d * 1.2).min(250.0) as u8)
    })
}

/// Lily pads: three plain, one in flower. 24 x 12 each.
pub fn lilies() -> Image {
    let mut img = Image::new(96, 12);
    for i in 0..4 {
        let (cx, w) = (i * 24 + 12, [9.0, 7.0, 10.0, 9.0][i as usize]);
        for dx in -10i32..=10 {
            for dy in 0..4 {
                let edge = (dx as f32 / w).powi(2) + ((dy as f32 - 1.5) / 2.1).powi(2);
                let notch = dx > 1 && dx < 5 && dy < 2 && i != 2;
                if edge <= 1.0 && !notch {
                    img.put(cx + dx, 7 + dy, step(&MOSS, 0.86 - dy as f32 * 0.17 - (dx as f32 / w) * 0.12));
                }
            }
        }
        if i == 3 {
            for (dx, dy, w, h, c) in [
                (-4, 5, 9, 2, 0xd99ac0),
                (-3, 3, 2, 3, 0xf6cfe0),
                (2, 3, 2, 3, 0xf6cfe0),
                (-1, 2, 3, 4, 0xfff2f4),
                (0, 4, 1, 2, 0xf2d154),
            ] {
                img.rect(cx + dx, dy, w, h, hex(c));
            }
        }
    }
    img
}

pub const FLAME_W: i32 = 48;
pub const FLAME_H: i32 = 72;
pub const FLAME_FRAMES: i32 = 12;

/// Three heights of fire, one per row, each looping without a seam.
pub fn flames() -> Image {
    Image::from_fn(FLAME_W * FLAME_FRAMES, FLAME_H * 3, |sx, sy| {
        let (x, y, row) = (sx % FLAME_W, sy % FLAME_H, sy / FLAME_H);
        let frame = (sx / FLAME_W) as f32 / FLAME_FRAMES as f32;
        let tall = [26.0, 46.0, 66.0][row as usize];
        let up = (FLAME_H - 1 - y) as f32 / tall;
        // Noise climbs four of its own units in one loop, so it joins up.
        let lick = smooth(y as f32 / 9.0 + frame * 4.0, x as f32 / 6.0, 4, 700 + row as u32) - 0.5;
        let fine = smooth(y as f32 / 4.5 + frame * 8.0, x as f32 / 3.5, 8, 705) - 0.5;
        let sway = (TAU * (up * 0.9 - frame)).sin() * 4.0 * up;
        let half = (4.0 + 13.0 * (up * 5.0).min(1.0) * (1.0 - up * 0.75)) * (0.7 + tall / 220.0);
        let across = ((x - FLAME_W / 2) as f32 + 0.5 - sway).abs() / half;
        let heat = 1.0 - across.powf(1.4) - up.powf(1.5) * 0.85 + lick * 0.95 * (0.35 + up) + fine * 0.3;
        if heat < 0.12 || up > 1.0 {
            return CLEAR;
        }
        let blue = 0.24 + lick * 0.12 - heat * 0.09;
        if up < blue {
            fade(step(&GASFIRE, heat), 215)
        } else {
            step(&FLAME, heat * 1.05)
        }
    })
}

/// Bubbles swelling and bursting on the surface, 16 x 10 a frame.
pub fn bubbles() -> Image {
    let mut img = Image::new(16 * 6, 10);
    for f in 0..6 {
        let ox = f * 16;
        for (i, x) in [3, 8, 12].into_iter().enumerate() {
            let age = (f + i as i32 * 2) % 6;
            let r = [1, 2, 3, 3, 0, 0][age as usize];
            for dx in -r..=r {
                let h = (((r * r - dx * dx) as f32).sqrt()).round() as i32;
                img.put(ox + x + dx, 9 - h, if dx < 0 { MURK[5] } else { MURK[4] });
                for y in 10 - h..10 {
                    img.put(ox + x + dx, y, fade(MURK[3], 190));
                }
            }
            if age == 4 {
                for (dx, y) in [(-3, 5), (3, 5), (0, 3)] {
                    img.put(ox + x + dx, y, MURK[5]);
                }
            }
        }
    }
    img
}

pub const WISP_S: i32 = 32;
pub const WISP_FRAMES: i32 = 10;

/// A cold little flame with a bright heart.
pub fn wisps() -> Image {
    Image::from_fn(WISP_S * WISP_FRAMES, WISP_S, |sx, y| {
        let frame = (sx / WISP_S) as f32 / WISP_FRAMES as f32;
        let (dx, dy) = ((sx % WISP_S) as f32 - 15.5, y as f32 - 20.0);
        // Round below, drawn out to a wavering tip above.
        let rise = (-dy / 15.0).clamp(0.0, 1.0);
        let sway = (TAU * (rise * 0.8 - frame)).sin() * 3.0 * rise;
        let half = 6.6 * (1.0 - rise).powf(0.8);
        let d = if dy > 0.0 { (dx * dx + dy * dy).sqrt() / 6.6 } else { (dx - sway).abs() / half.max(0.4) };
        let flick = (rnd(sx, y, 720) - 0.5) * 0.12;
        match d + flick + rise * 0.25 {
            _ if dy < -15.0 => CLEAR,
            v if v < 0.42 => WISP[3],
            v if v < 0.70 => WISP[2],
            v if v < 0.95 => WISP[1],
            v if v < 1.12 => fade(WISP[0], 170),
            _ => CLEAR,
        }
    })
}

/// Pools of light: mint around a wisp, orange around a fire.
pub fn halo(inner: crate::image::Rgba, outer: crate::image::Rgba, size: i32) -> Image {
    Image::from_fn(size, size, |x, y| {
        let c = (size - 1) as f32 / 2.0;
        let v = (1.0 - ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt() / (c + 0.5)).max(0.0);
        let ring = (v * v * 9.0 + bayer(x, y) * 0.5).floor().max(0.0);
        fade(step(&[outer, inner], v), (ring * 14.0) as u8)
    })
}

/// Rings spreading from whatever breaks the surface. 40 x 8 a frame.
pub fn ripples() -> Image {
    let mut img = Image::new(40 * 8, 8);
    for f in 0..8 {
        for start in [0, 4] {
            let age = (f + start) % 8;
            let half = 5.0 + age as f32 * 1.9;
            let a = 220 - age as u8 * 26;
            for k in 0..48 {
                let t = k as f32 / 48.0 * TAU;
                let (x, y) = (20.0 + t.cos() * half, 4.0 + t.sin() * (1.0 + age as f32 * 0.28));
                img.put(f * 40 + x as i32, y as i32, fade(MURK[5], a));
            }
        }
    }
    img
}
