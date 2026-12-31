//! The hooded wanderer. Each frame is a pose; one painter dresses them all.

mod arms;
mod body;
mod deeds;

use crate::image::Image;
use crate::shape::Pt;
use crate::Id;
use sim::{Deed, Hero};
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

/// How the hero appears: a picture, the part of it, and how far this pose has
/// moved whatever is in their hands.
pub struct Look {
    pub id: Id,
    pub src: [i32; 4],
    pub shift: (i32, i32),
}

pub fn look(h: &Hero, time: f32, deed: Option<(Deed, f32)>) -> Look {
    if let Some(((x, y), shift)) = arms::cell(h, time, deed) {
        return Look { id: Id::HeroArms, src: [x, y, arms::W, arms::H], shift };
    }
    if let Some(at) = deed.and_then(|(d, t)| deeds::cell(d, t)).or(deeds::afloat(h, time)) {
        return Look { id: Id::HeroDeeds, src: [at.0 * SIZE, at.1 * SIZE, SIZE, SIZE], shift: deeds::shift(at) };
    }
    Look { id: Id::Hero, src: [frame(h, time) * SIZE, 0, SIZE, SIZE], shift: (0, 0) }
}

pub const ARMS: (i32, i32) = (arms::W, arms::H);

pub fn deeds() -> Image {
    deeds::sheet()
}

pub fn arms() -> Image {
    arms::sheet()
}

/// Picks the frame that suits how the hero is moving.
fn frame(h: &Hero, time: f32) -> i32 {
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
    if h.vx.abs() > 12.0 && h.vx * h.facing < 0.0 && !h.guard {
        return SKID;
    }
    if h.vx.abs() > 25.0 {
        // Backing away behind a shield, the steps run backwards.
        let stride = if h.vx * h.facing < 0.0 { -h.stride } else { h.stride };
        return IDLE + ((stride / CYCLE).rem_euclid(1.0) * RUN as f32) as i32 % RUN;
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
    /// Hands held out, far and near, measured like the feet.
    hands: [Option<Pt>; 2],
}

const STAND: [Pt; 2] = [(-3.5, 0.0), (3.5, 0.0)];

fn pose(f: i32) -> Pose {
    let still = Pose { lean: 0.0, drop: 0.0, trail: 0.0, lift: 0.0, feet: STAND, open: true, hands: [None; 2] };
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
                ..still
            }
        }
        RISE => Pose { lean: 1.6, drop: -1.5, trail: 3.5, lift: -2.5, feet: [(-5.0, -0.5), (3.5, -5.0)], ..still },
        APEX => Pose { lean: 1.0, drop: -1.0, trail: 3.0, lift: 1.5, feet: [(-4.0, -3.0), (4.0, -5.0)], ..still },
        FALL => Pose { lean: 0.6, drop: -0.5, trail: 3.5, lift: 5.0, feet: [(-3.5, -3.0), (4.5, -2.5)], ..still },
        DIVE => Pose { lean: 0.6, drop: 0.0, trail: 4.0, lift: 8.0, feet: [(-3.5, -1.5), (4.0, -3.0)], ..still },
        LAND => {
            Pose { lean: 0.8, drop: 4.0, trail: -1.0, lift: 1.0, feet: [(-5.5, 0.0), (5.5, 0.0)], open: false, ..still }
        }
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
        body::paint(&mut one, &pose(f));
        img.stamp(&one, f * SIZE, 0);
    }
    img
}
