//! One swing of the sword, thrown with the whole body.
//!
//! The arm, the blade, the cloak and the lean belong to the blow; the legs
//! belong to whatever the hero was doing. Every pairing is painted as one
//! figure, so nothing is ever laid on top of a hero who stands still.

use super::{body, frame, pose, Pose, APEX, DIVE, IDLE, RISE, RUN};
use crate::color::{fade, hex, step};
use crate::image::Image;
use crate::noise::lerp;
use crate::palette::*;
use crate::shape::{disc, limb, Pt};
use sim::{tune::SWING, Hero};

pub const W: i32 = 112;
pub const H: i32 = 80;

/// Where the blade begins and ends, measured from the hand.
const GUARD: f32 = 5.0;
const POINT: f32 = 31.0;

struct Blow {
    /// The share of the swing at which this moment is over.
    until: f32,
    lean: f32,
    drop: f32,
    trail: f32,
    lift: f32,
    /// Where the feet go, if they are free to.
    feet: [Pt; 2],
    /// The sword hand, from the middle of the ground, and where the blade
    /// points: 0 is ahead, and less than 0 is up.
    hand: Pt,
    blade: f32,
}

#[rustfmt::skip]
const BLOWS: [Blow; 8] = [
    // Coil on to the back foot, sword behind the shoulder.
    Blow { until: 0.10, lean: -4.0, drop: 2.5, trail: -3.0, lift: 0.0, feet: [(-6.0, 0.0), (3.0, -1.5)], hand: (-11.0, -27.0), blade: -2.75 },
    Blow { until: 0.20, lean: -2.0, drop: 0.5, trail: 0.0, lift: 0.5, feet: [(-6.0, 0.0), (6.0, -3.5)], hand: (-6.0, -37.0), blade: -2.0 },
    // Step in, and let the hips bring the arm over.
    Blow { until: 0.29, lean: 3.0, drop: 0.0, trail: 5.0, lift: 2.5, feet: [(-7.0, 0.0), (9.0, -2.0)], hand: (11.0, -34.0), blade: -1.1 },
    Blow { until: 0.39, lean: 6.5, drop: 2.5, trail: 8.5, lift: 4.0, feet: [(-8.0, 0.0), (10.0, 0.0)], hand: (18.0, -23.0), blade: -0.25 },
    // The weight arrives, and the cloak after it.
    Blow { until: 0.52, lean: 7.5, drop: 5.0, trail: 7.0, lift: 2.5, feet: [(-9.0, 0.0), (10.0, 0.0)], hand: (16.0, -13.0), blade: 0.30 },
    Blow { until: 0.68, lean: 6.5, drop: 4.5, trail: 2.0, lift: 0.5, feet: [(-9.0, 0.0), (10.0, 0.0)], hand: (14.0, -12.5), blade: 0.34 },
    // Draw the foot back, and the blade up towards the shoulder.
    Blow { until: 0.84, lean: 3.5, drop: 2.5, trail: -1.0, lift: 0.0, feet: [(-6.0, 0.0), (6.0, 0.0)], hand: (12.0, -17.0), blade: -0.55 },
    Blow { until: 1.00, lean: 1.0, drop: 1.0, trail: 0.0, lift: 0.0, feet: [(-4.0, 0.0), (4.0, 0.0)], hand: (8.0, -21.0), blade: -1.35 },
];

/// What the legs may be doing: standing, a stride of the run, or in the air.
const STANCES: i32 = 1 + RUN + 4;

fn stance(f: i32) -> i32 {
    match f {
        _ if (IDLE..RISE).contains(&f) => 1 + f - IDLE,
        RISE..=DIVE => 1 + RUN + f - RISE,
        super::DASH | super::CLING => 1 + RUN + APEX - RISE,
        _ => 0,
    }
}

/// The corner of the picture for this moment of a swing.
pub fn cell(h: &Hero, time: f32, swing: f32) -> (i32, i32) {
    let blow = BLOWS.iter().position(|b| swing / SWING < b.until).unwrap_or(BLOWS.len() - 1);
    (blow as i32 * W, stance(frame(h, time)) * H)
}

pub fn sheet() -> Image {
    let mut img = Image::new(W * BLOWS.len() as i32, H * STANCES);
    for row in 0..STANCES {
        // The first row stands; the rest follow the frames of the hero.
        let legs = (row > 0).then(|| pose(IDLE + row - 1));
        for i in 0..BLOWS.len() {
            img.stamp(&moment(i, legs.as_ref()), i as i32 * W, row * H);
        }
    }
    img
}

fn moment(i: usize, legs: Option<&Pose>) -> Image {
    let b = &BLOWS[i];
    let mut p = Pose { lean: b.lean, drop: b.drop, trail: b.trail, lift: b.lift, feet: b.feet, open: true };
    let mut ride = 0.0;
    if let Some(l) = legs {
        // Moving legs cannot crouch as far, and keep the cloak streaming.
        (p.lean, p.drop) = (b.lean * 0.8 + l.lean * 0.4, b.drop * 0.5 + l.drop);
        (p.trail, p.lift, p.feet) = (b.trail * 0.6 + l.trail * 0.7, b.lift * 0.5 + l.lift, l.feet);
        ride = p.drop - b.drop;
    }
    let mut img = Image::new(W, H);
    let mut figure = Image::new(W, H);
    body::paint(&mut figure, &p);
    let place = |b: &Blow| (W as f32 / 2.0 + b.hand.0, (H - 1) as f32 + b.hand.1 + ride);
    // Only the cut itself leaves a trail, not drawing back or recovering.
    if let Some(was) = i.checked_sub(1).map(|k| &BLOWS[k]).filter(|w| b.hand.0 > 0.0 && b.blade - w.blade > 0.3) {
        sweep(&mut img, (place(was), was.blade), (place(b), b.blade));
    }
    let shoulder = (W as f32 / 2.0 + p.lean * 0.7 + 1.0, (H - 1) as f32 - 19.5 + p.drop);
    let arm = arm(shoulder, place(b), b.blade);
    // Drawn back, the sword is behind the hero; brought round, before them.
    let (under, over) = if b.hand.0 < 0.0 { (&arm, &figure) } else { (&figure, &arm) };
    img.stamp(under, 0, 0);
    img.stamp(over, 0, 0);
    img
}

fn along(from: Pt, angle: f32, far: f32) -> Pt {
    (from.0 + angle.cos() * far, from.1 + angle.sin() * far)
}

fn arm(shoulder: Pt, hand: Pt, blade: f32) -> Image {
    let mut img = Image::new(W, H);
    limb(&mut img, along(hand, blade, GUARD), along(hand, blade, POINT), 1.9, 0.8, &STEEL[1..], 1541);
    let (gx, gy) = along(hand, blade, GUARD);
    let (nx, ny) = (-blade.sin() * 3.6, blade.cos() * 3.6);
    limb(&mut img, (gx - nx, gy - ny), (gx + nx, gy + ny), 1.2, 1.2, &GOLD, 1542);
    limb(&mut img, along(hand, blade, -3.0), along(hand, blade, 4.0), 1.3, 1.3, &BARK, 1543);
    limb(&mut img, shoulder, hand, 3.4, 2.4, &CLOAK[1..5], 1530);
    disc(&mut img, hand.0, hand.1, 1.9, hex(0xf0c8a0));
    img.outline(INK);
    img
}

/// The light left in the air between two moments, brightest at the blade.
fn sweep(img: &mut Image, (h0, a0): (Pt, f32), (h1, a1): (Pt, f32)) {
    const FINE: i32 = 96;
    for k in 0..FINE {
        let t = k as f32 / FINE as f32;
        let hand = (lerp(h0.0, h1.0, t), lerp(h0.1, h1.1, t));
        for far in (GUARD as i32 + 5) * 2..POINT as i32 * 2 {
            let far = far as f32 / 2.0;
            let edge = 1.0 - ((far - 24.0) / 12.0).abs().min(1.0);
            let v = t * 0.7 + edge * 0.45;
            if v > 0.4 {
                let (x, y) = along(hand, lerp(a0, a1, t), far);
                img.put(x as i32, y as i32, fade(step(&STEEL[2..], v), (v * 205.0) as u8));
            }
        }
    }
}
