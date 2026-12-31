//! Gives any pose of the troll the same stone. Its grain belongs to the limb,
//! so it moves when he does.

use super::statue::{head, moss, sprig, Mood, SKULL};
use crate::color::{step, Ramp};
use crate::fjord::snowfall_on;
use crate::image::{Image, Rgba};
use crate::noise::{clods, lerp, rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, fill, Pt};
use std::sync::LazyLock;

/// Frame size, and how far down it his feet are. He faces right.
pub const W: i32 = 272;
pub const H: i32 = 200;
pub const FOOT: i32 = 196;

/// Joints, measured ahead of his feet and up from the ground.
#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub hip: Pt,
    pub chest: Pt,
    pub skull: Pt,
    /// Near, then far.
    pub hands: [Pt; 2],
    pub feet: [Pt; 2],
    pub mood: Mood,
}

pub(super) fn skull(mood: Mood) -> Image {
    let mut m = Image::new(134, 100);
    head(&mut m, mood);
    moss(&mut m);
    snowfall_on(&mut m, 3.0, 1062);
    sprig(&mut m);
    m
}

fn spot((x, y): Pt) -> Pt {
    (W as f32 / 2.0 + x, FOOT as f32 - y)
}

/// What a pose does not say.
#[derive(Clone, Copy, Default)]
pub(super) struct How {
    /// The stone has cracked, and a blade would get in.
    pub spent: bool,
    /// The near hand is spread to take hold of something.
    pub palm: bool,
}

pub(super) fn figure(p: &Pose, face: &Image, how: How) -> Image {
    let mut img = Image::new(W, H);
    let (hip, chest) = (spot(p.hip), spot(p.chest));
    let (near, far) = ((chest.0 - 10.0, chest.1 - 12.0), (chest.0 + 12.0, chest.1 - 14.0));
    arm(&mut img, far, spot(p.hands[1]), false, -0.20, 1070);
    leg(&mut img, (hip.0 + 6.0, hip.1 + 9.0), spot(p.feet[1]), -0.18, 1074);
    torso(&mut img, hip, chest);
    leg(&mut img, (hip.0 - 4.0, hip.1 + 9.0), spot(p.feet[0]), 0.0, 1078);
    pelt(&mut img, hip);
    let at = spot(p.skull);
    img.stamp(face, at.0.round() as i32 - SKULL.0, at.1.round() as i32 - SKULL.1);
    arm(&mut img, near, spot(p.hands[0]), how.palm, 0.08, 1082);
    if how.spent {
        cracks(&mut img, chest);
    }
    img
}

/// How rough the stone is from place to place. It is the same stone in every
/// frame, so it is worked out only once.
static GRAIN: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let rough = |i: i32| {
        let (x, y) = ((i % SLAB) as f32, (i / SLAB) as f32);
        let c = clods(x, y, 17.0, 1070);
        let crack = if c.inside < 0.45 && c.id % 2 == 0 { 0.16 } else { 0.0 };
        (smooth(x / 5.0, y / 4.0, FAR, 1071) - 0.5) * 0.24 - crack
    };
    (0..SLAB * SLAB).map(rough).collect()
});
const SLAB: i32 = 256;

/// Stone, lit from the upper left. `at` is where on the limb this is, and
/// every limb is cut from its own part of the slab.
fn stone(at: Pt, light: f32, seed: u32) -> Rgba {
    let (x, y) = (at.0 as i32 + seed as i32 * 37, at.1 as i32 + seed as i32 * 53);
    let rough = GRAIN[(y.rem_euclid(SLAB) * SLAB + x.rem_euclid(SLAB)) as usize];
    step(&GNEISS, (light + rough).clamp(0.02, 0.98))
}

/// Paints one part with its own line round it, then lays it on the picture.
/// There are many parts and each is small, so only its own box is gone over.
fn part(img: &mut Image, f: impl FnOnce(&mut Image)) {
    let mut one = Image::new(img.w, img.h);
    f(&mut one);
    let (mut x0, mut y0, mut x1, mut y1) = (one.w, one.h, 0, 0);
    for (i, _) in one.px.iter().enumerate().filter(|(_, c)| c[3] > 0) {
        let (x, y) = (i as i32 % one.w, i as i32 / one.w);
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    let mut cut = Image::from_fn((x1 - x0 + 3).max(0), (y1 - y0 + 3).max(0), |x, y| one.get(x0 - 1 + x, y0 - 1 + y));
    cut.outline(CRAG[0]);
    img.stamp(&cut, x0 - 1, y0 - 1);
}

/// A tapering length of stone.
fn bone(img: &mut Image, a: Pt, b: Pt, (ra, rb): (f32, f32), bias: f32, seed: u32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy).max(0.01);
    let r = ra.max(rb) + 1.0;
    for y in (a.1.min(b.1) - r) as i32..=(a.1.max(b.1) + r) as i32 {
        for x in (a.0.min(b.0) - r) as i32..=(a.0.max(b.0) + r) as i32 {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let t = ((px * dx + py * dy) / (len * len)).clamp(0.0, 1.0);
            let (ox, oy) = (px - dx * t, py - dy * t);
            let across = (ox * dy - oy * dx) / len;
            let rad = lerp(ra, rb, t) + (rnd((t * len / 6.0) as i32, across.signum() as i32, seed) - 0.5) * 2.0;
            if ox.hypot(oy) <= rad {
                let side = (ox + oy * 0.8) / rad.max(1.0);
                img.put(x, y, stone((across + 40.0, t * len + 40.0), 0.56 - side * 0.34 + bias, seed));
            }
        }
    }
}

/// The joint between two lengths, bent towards `way`.
fn joint(a: Pt, b: Pt, (la, lb): (f32, f32), way: f32) -> Pt {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy).clamp(1.0, la + lb - 0.5);
    let along = (la * la - lb * lb + d * d) / (2.0 * d);
    let out = (la * la - along * along).max(0.0).sqrt() * way;
    (a.0 + dx / d * along - dy / d * out, a.1 + dy / d * along + dx / d * out)
}

fn arm(img: &mut Image, shoulder: Pt, hand: Pt, palm: bool, bias: f32, seed: u32) {
    // Elbows go out behind him when he reaches down, and before him reaching up.
    let elbow = joint(shoulder, hand, (47.0, 45.0), if hand.1 < shoulder.1 { -1.0 } else { 1.0 });
    part(img, |m| bone(m, shoulder, elbow, (17.0, 11.0), bias, seed));
    part(img, |m| bone(m, elbow, hand, (11.0, 13.0), bias + 0.02, seed + 1));
    if palm {
        return spread(img, elbow, hand, bias, seed + 2);
    }
    part(img, |m| {
        let fist = [(-14.0, -8.0), (-2.0, -14.0), (12.0, -10.0), (16.0, 2.0), (10.0, 13.0), (-6.0, 14.0), (-15.0, 5.0)];
        let fist = fist.map(|(x, y)| (hand.0 + x, hand.1 + y));
        fill(m, &curve(&fist), |x, y, u, v| {
            let grain = (x as f32 - hand.0 + 60.0, y as f32 - hand.1 + 60.0);
            stone(grain, 0.84 - u * 0.30 - v * 0.38 + bias, seed + 2)
        });
        let (x, y) = (hand.0 as i32, hand.1 as i32);
        for k in 0..3 {
            m.rect(x + 1 + k * 5, y - 2, 1, 9, CRAG[0]);
        }
    });
}

/// An open hand, with its fingers and thumb apart.
fn spread(img: &mut Image, elbow: Pt, hand: Pt, bias: f32, seed: u32) {
    let way = (hand.1 - elbow.1).atan2(hand.0 - elbow.0);
    let out = |a: f32, d: f32| (hand.0 + (way + a).cos() * d, hand.1 + (way + a).sin() * d);
    for (k, a) in [-0.95f32, -0.40, 0.10, 0.60, 1.45].into_iter().enumerate() {
        let long = if k == 4 { 20.0 } else { 27.0 };
        part(img, |m| {
            let knuckle = out(a, 13.0);
            bone(m, out(a, 5.0), knuckle, (6.0, 5.0), bias + 0.04, seed);
            // Each finger hooks inwards.
            let tip = out(a + if k == 4 { -0.35 } else { 0.22 }, long);
            bone(m, knuckle, tip, (5.0, 3.6), bias + 0.10, seed + 1);
        });
    }
    part(img, |m| bone(m, out(0.0, -4.0), out(0.0, 4.0), (12.0, 13.0), bias + 0.06, seed + 2));
}

fn leg(img: &mut Image, hip: Pt, foot: Pt, bias: f32, seed: u32) {
    let ankle = (foot.0 - 4.0, foot.1 - 11.0);
    let knee = joint(hip, ankle, (20.0, 19.0), -1.0);
    part(img, |m| {
        bone(m, hip, knee, (20.0, 15.0), bias, seed);
        bone(m, knee, ankle, (15.0, 12.0), bias, seed + 1);
    });
    part(img, |m| {
        let sole = [(-18.0, 0.0), (-17.0, -12.0), (-4.0, -17.0), (12.0, -13.0), (23.0, -5.0), (24.0, 1.0)];
        let sole = sole.map(|(x, y)| (foot.0 + x, foot.1 + y));
        fill(m, &curve(&sole), |x, y, u, v| {
            let grain = (x as f32 - foot.0 + 60.0, y as f32 - foot.1 + 60.0);
            stone(grain, 0.80 - u * 0.22 - v * 0.40 + bias, seed + 2)
        });
        for k in [9, 15, 20] {
            m.rect((foot.0 + k as f32) as i32, foot.1 as i32 - 4, 1, 5, CRAG[0]);
        }
    });
}

/// One great hump from the seat to the shoulders, with moss along its back.
fn torso(img: &mut Image, hip: Pt, chest: Pt) {
    let c = |x: f32, y: f32| (chest.0 + x, chest.1 + y);
    let h = |x: f32, y: f32| (hip.0 + x, hip.1 + y);
    let shape = [
        c(-40.0, 2.0),
        c(-34.0, -26.0),
        c(-8.0, -36.0),
        c(22.0, -28.0),
        c(33.0, -4.0),
        h(34.0, -12.0),
        h(24.0, 16.0),
        h(-24.0, 16.0),
        h(-34.0, -8.0),
    ];
    part(img, |m| {
        fill(m, &curve(&shape), |x, y, u, v| {
            let grain = (x as f32 - chest.0 + 90.0, y as f32 - chest.1 + 90.0);
            stone(grain, 0.86 - u * 0.40 - v * 0.42, 1066)
        });
        let bare = m.clone();
        for y in 1..m.h {
            for x in 0..m.w {
                let (gx, gy) = ((x as f32 - chest.0) / 7.0, (y as f32 - chest.1) / 6.0);
                let depth = (0..12).take_while(|k| bare.get(x, y - k)[3] > 0).count() as f32;
                if bare.get(x, y)[3] > 0 && depth < 11.0 * smooth(gx, gy, FAR, 1067) {
                    m.put(x, y, step(&MIRE_LEAF[2..], 0.95 - depth * 0.09));
                }
            }
        }
    });
}

/// A skin about his middle, older than the road.
fn pelt(img: &mut Image, hip: Pt) {
    const FUR: &Ramp = &TAR;
    part(img, |m| {
        for x in -33..=33 {
            let fall = 25.0 - (x as f32 / 33.0).powi(2) * 9.0 + rnd(x / 3, 0, 1068) * 9.0;
            for y in -7..fall as i32 {
                let hair = rnd(x + y / 6, y / 7, 1069) - 0.5;
                let light = 0.66 - y as f32 / 60.0 - x as f32 / 150.0 + hair * 0.34;
                m.put(hip.0 as i32 + x, hip.1 as i32 + y, step(FUR, if y < -4 { 0.2 } else { light }));
            }
        }
    });
}

/// Where the stone has given, and what is under it shows.
fn cracks(img: &mut Image, chest: Pt) {
    let from = [(-22.0, 6.0), (-20.0, 4.0), (-24.0, 8.0), (2.0, -10.0), (0.0, -8.0), (4.0, 14.0), (6.0, 12.0)];
    let ways = [2.6f32, 0.4, 4.4, 5.6, 2.2, 1.2, 5.9];
    for (i, (from, way)) in from.into_iter().zip(ways).enumerate() {
        let (mut x, mut y) = (chest.0 + from.0, chest.1 + from.1);
        for k in 0..30 {
            let turn = way + (rnd(k / 4, i as i32, 1090) - 0.5) * 2.4;
            (x, y) = (x + turn.cos(), y + turn.sin());
            let (px, py) = (x as i32, y as i32);
            for (dx, dy, c) in [(0, 1, FLAME[1]), (1, 0, FLAME[2]), (0, 0, FLAME[if k < 18 { 4 } else { 3 }])] {
                if img.get(px + dx, py + dy)[3] > 0 {
                    img.put(px + dx, py + dy, c);
                }
            }
        }
    }
}
