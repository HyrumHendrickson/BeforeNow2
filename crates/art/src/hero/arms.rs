//! What the arms can do while the legs do something else: swing the sword,
//! hold up the shield, throw the boomerang.
//!
//! The arm, what it holds, the cloak and the lean belong to the act; the legs
//! belong to however the hero is moving. Every pairing is painted as one
//! figure, so nothing is ever laid on top of a hero who stands still.

use super::{body, frame, pose, Pose, APEX, DIVE, IDLE, RISE, RUN};
use crate::color::{fade, step};
use crate::gear::{boomerang, shield};
use crate::image::Image;
use crate::noise::lerp;
use crate::palette::*;
use crate::shape::{limb, Pt};
use sim::{
    tune::{SWING, THROW},
    Deed, Hero,
};

pub const W: i32 = 112;
pub const H: i32 = 80;

/// Where the blade begins and ends, measured from the hand.
const GUARD: f32 = 5.0;
const POINT: f32 = 31.0;

struct Act {
    /// The share of the deed at which this moment is over.
    until: f32,
    lean: f32,
    drop: f32,
    trail: f32,
    lift: f32,
    /// Where the feet go, if they are free to.
    feet: [Pt; 2],
    /// The hand, from the middle of the ground, and what is in it.
    hand: Pt,
    with: With,
}

/// Blades have a way they point: 0 is ahead, and less than 0 is up.
#[derive(Clone, Copy)]
enum With {
    Sword(f32),
    Shield,
    Boomerang,
    Nothing,
}

impl With {
    fn blade(self) -> Option<f32> {
        if let With::Sword(a) = self {
            Some(a)
        } else {
            None
        }
    }
}

#[rustfmt::skip]
const ACTS: [Act; 12] = [
    // Coil on to the back foot, sword behind the shoulder.
    Act { until: 0.10, lean: -4.0, drop: 2.5, trail: -3.0, lift: 0.0, feet: [(-6.0, 0.0), (3.0, -1.5)], hand: (-11.0, -27.0), with: With::Sword(-2.75) },
    Act { until: 0.20, lean: -2.0, drop: 0.5, trail: 0.0, lift: 0.5, feet: [(-6.0, 0.0), (6.0, -3.5)], hand: (-6.0, -37.0), with: With::Sword(-2.0) },
    // Step in, and let the hips bring the arm over.
    Act { until: 0.29, lean: 3.0, drop: 0.0, trail: 5.0, lift: 2.5, feet: [(-7.0, 0.0), (9.0, -2.0)], hand: (11.0, -34.0), with: With::Sword(-1.1) },
    Act { until: 0.39, lean: 6.5, drop: 2.5, trail: 8.5, lift: 4.0, feet: [(-8.0, 0.0), (10.0, 0.0)], hand: (18.0, -23.0), with: With::Sword(-0.25) },
    // The weight arrives, and the cloak after it.
    Act { until: 0.52, lean: 7.5, drop: 5.0, trail: 7.0, lift: 2.5, feet: [(-9.0, 0.0), (10.0, 0.0)], hand: (16.0, -13.0), with: With::Sword(0.30) },
    Act { until: 0.68, lean: 6.5, drop: 4.5, trail: 2.0, lift: 0.5, feet: [(-9.0, 0.0), (10.0, 0.0)], hand: (14.0, -12.5), with: With::Sword(0.34) },
    // Draw the foot back, and the blade up towards the shoulder.
    Act { until: 0.84, lean: 3.5, drop: 2.5, trail: -1.0, lift: 0.0, feet: [(-6.0, 0.0), (6.0, 0.0)], hand: (12.0, -17.0), with: With::Sword(-0.55) },
    Act { until: 1.00, lean: 1.0, drop: 1.0, trail: 0.0, lift: 0.0, feet: [(-4.0, 0.0), (4.0, 0.0)], hand: (8.0, -21.0), with: With::Sword(-1.35) },
    // Low behind the shield, which covers them from hood to knee.
    Act { until: 1.00, lean: 1.5, drop: 4.0, trail: -0.5, lift: 0.0, feet: [(-6.0, 0.0), (5.0, 0.0)], hand: (13.0, -17.0), with: With::Shield },
    // Arm back, arm through, and a moment to watch it go.
    Act { until: 0.22, lean: -4.0, drop: 2.0, trail: -2.5, lift: 0.0, feet: [(-6.0, 0.0), (4.0, -1.5)], hand: (-14.0, -34.0), with: With::Boomerang },
    Act { until: 0.60, lean: 6.0, drop: 2.0, trail: 7.0, lift: 3.0, feet: [(-8.0, 0.0), (8.0, 0.0)], hand: (18.0, -25.0), with: With::Nothing },
    Act { until: 1.00, lean: 3.0, drop: 1.0, trail: 2.0, lift: 0.5, feet: [(-6.0, 0.0), (6.0, 0.0)], hand: (15.0, -22.0), with: With::Nothing },
];
const SWINGING: std::ops::Range<usize> = 0..8;
const GUARDING: usize = 8;
const THROWING: std::ops::Range<usize> = 9..12;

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

/// Which moment shows this deed, or the shield if it is up.
fn moment_of(h: &Hero, deed: Option<(Deed, f32)>) -> Option<usize> {
    let (acts, t) = match deed {
        Some((Deed::Swing, t)) => (SWINGING, t / SWING),
        Some((Deed::Throw, t)) => (THROWING, t / THROW),
        _ => return h.guard.then_some(GUARDING),
    };
    let last = acts.end - 1;
    acts.into_iter().find(|&i| t < ACTS[i].until).or(Some(last))
}

/// The corner of the picture to show, if the arms are busy, and how far the
/// other hand is carried.
pub fn cell(h: &Hero, time: f32, deed: Option<(Deed, f32)>) -> Option<((i32, i32), (i32, i32))> {
    let act = moment_of(h, deed)?;
    let shift = ((ACTS[act].lean * 0.55).round() as i32, ACTS[act].drop.round() as i32);
    Some(((act as i32 * W, stance(frame(h, time)) * H), shift))
}

pub fn sheet() -> Image {
    let mut img = Image::new(W * ACTS.len() as i32, H * STANCES);
    for row in 0..STANCES {
        // The first row stands; the rest follow the frames of the hero.
        let legs = (row > 0).then(|| pose(IDLE + row - 1));
        for i in 0..ACTS.len() {
            img.stamp(&moment(i, legs.as_ref()), i as i32 * W, row * H);
        }
    }
    img
}

fn moment(i: usize, legs: Option<&Pose>) -> Image {
    let b = &ACTS[i];
    let mut p =
        Pose { lean: b.lean, drop: b.drop, trail: b.trail, lift: b.lift, feet: b.feet, open: true, hands: [None; 2] };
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
    let place = |b: &Act| (W as f32 / 2.0 + b.hand.0, (H - 1) as f32 + b.hand.1 + ride);
    // Only the cut itself leaves a trail, not drawing back or recovering.
    // Only the cut itself leaves a trail, not drawing back or recovering.
    let was = i.checked_sub(1).map(|k| &ACTS[k]);
    if let (Some(was), Some(to)) = (was.filter(|_| b.hand.0 > 0.0), b.with.blade()) {
        if let Some(from) = was.with.blade().filter(|from| to - from > 0.3) {
            sweep(&mut img, (place(was), from), (place(b), to));
        }
    }
    let shoulder = (W as f32 / 2.0 + p.lean * 0.7 + 1.0, (H - 1) as f32 - 19.5 + p.drop);
    let arm = arm(shoulder, place(b), b.with);
    // Drawn back, the arm is behind the hero; brought round, before them.
    let (under, over) = if b.hand.0 < 0.0 { (&arm, &figure) } else { (&figure, &arm) };
    img.stamp(under, 0, 0);
    img.stamp(over, 0, 0);
    img
}

fn along(from: Pt, angle: f32, far: f32) -> Pt {
    (from.0 + angle.cos() * far, from.1 + angle.sin() * far)
}

fn arm(shoulder: Pt, hand: Pt, with: With) -> Image {
    let mut img = Image::new(W, H);
    if let With::Sword(blade) = with {
        limb(&mut img, along(hand, blade, GUARD), along(hand, blade, POINT), 1.9, 0.8, &STEEL[1..], 1541);
        let (gx, gy) = along(hand, blade, GUARD);
        let (nx, ny) = (-blade.sin() * 3.6, blade.cos() * 3.6);
        limb(&mut img, (gx - nx, gy - ny), (gx + nx, gy + ny), 1.2, 1.2, &GOLD, 1542);
        limb(&mut img, along(hand, blade, -3.0), along(hand, blade, 4.0), 1.3, 1.3, &BARK, 1543);
    }
    body::sleeve(&mut img, shoulder, hand);
    match with {
        // Edge half turned to the enemy, and the arm behind it.
        With::Shield => shield(&mut img, (hand.0 + 1.0, hand.1), (6.5, 12.0)),
        With::Boomerang => boomerang(&mut img, (hand.0 - 2.0, hand.1 - 3.0), -2.4),
        _ => {}
    }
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
