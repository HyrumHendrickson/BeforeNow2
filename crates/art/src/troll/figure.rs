//! The troll on his feet: what he does, as poses, and which picture shows it.

use super::statue::Mood;
use super::stone::{figure, skull, How, Pose, H, W};
use crate::image::Image;
use crate::noise::lerp;
use crate::shape::Pt;
use sim::foe::{troll::hand, Act, Blow, Foe};
use std::f32::consts::{PI, TAU};

const ACROSS: i32 = 10;
/// Pixels of ground for one full stride.
const STRIDE: f32 = 88.0;

const STAND: Pose = Pose {
    hip: (-4.0, 46.0),
    chest: (4.0, 84.0),
    skull: (30.0, 104.0),
    hands: [(38.0, 22.0), (-20.0, 24.0)],
    feet: [(17.0, 0.0), (-19.0, 0.0)],
    mood: Mood::Awake,
};
/// Bent right over, with both fists on the ground.
const BOWED: Pose = Pose {
    hip: (-14.0, 42.0),
    chest: (14.0, 64.0),
    skull: (44.0, 66.0),
    hands: [(72.0, 10.0), (60.0, 12.0)],
    feet: [(18.0, 0.0), (-28.0, 0.0)],
    mood: Mood::Spent,
};
const REARED: Pose = Pose {
    hip: (-4.0, 48.0),
    chest: (-6.0, 90.0),
    skull: (12.0, 114.0),
    hands: [(6.0, 158.0), (-18.0, 152.0)],
    feet: [(20.0, 0.0), (-22.0, 0.0)],
    mood: Mood::Roaring,
};
const REACHED: Pose = Pose {
    hip: (0.0, 40.0),
    chest: (24.0, 70.0),
    skull: (52.0, 82.0),
    hands: [(104.0, 20.0), (-24.0, 40.0)],
    feet: [(34.0, 0.0), (-30.0, 0.0)],
    mood: Mood::Awake,
};
const CROUCHED: Pose = Pose {
    hip: (-14.0, 24.0),
    chest: (-6.0, 58.0),
    skull: (20.0, 76.0),
    hands: [(40.0, 14.0), (22.0, 14.0)],
    feet: [(30.0, 0.0), (6.0, 0.0)],
    mood: Mood::Spent,
};

fn between(a: Pose, b: Pose, t: f32) -> Pose {
    let t = t.clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let p = |a: Pt, b: Pt| (lerp(a.0, b.0, t), lerp(a.1, b.1, t));
    Pose {
        hip: p(a.hip, b.hip),
        chest: p(a.chest, b.chest),
        skull: p(a.skull, b.skull),
        hands: [p(a.hands[0], b.hands[0]), p(a.hands[1], b.hands[1])],
        feet: [p(a.feet[0], b.feet[0]), p(a.feet[1], b.feet[1])],
        mood: if t < 0.5 { a.mood } else { b.mood },
    }
}

/// Everything he does that is worth a picture, and in how many. The rest of
/// the program knows the rows only by what they show.
const ROWS: [(Act, i32); 14] = [
    (Act::Ready, 4),
    (Act::Walk, 8),
    (Act::Waking, 6),
    (Act::Beaten, 6),
    (Act::Wind(Blow::Smash), 5),
    (Act::Strike(Blow::Smash), 2),
    (Act::Spent(Blow::Smash), 4),
    (Act::Wind(Blow::Grab), 4),
    (Act::Strike(Blow::Grab), 3),
    (Act::Spent(Blow::Grab), 3),
    (Act::Wind(Blow::Hurl), 11),
    (Act::Strike(Blow::Hurl), 2),
    (Act::Spent(Blow::Hurl), 3),
    (Act::Wind(Blow::Rock), 6),
];

fn pose(act: Act, t: f32) -> Pose {
    let mut p = match act {
        Act::Walk => {
            let a = t * TAU;
            let foot = |a: f32| (a.cos() * 22.0, a.sin().max(0.0) * 11.0);
            let bob = (a * 2.0).cos() * 2.5;
            Pose {
                hip: (-2.0, 45.0 + bob),
                chest: (8.0, 83.0 + bob),
                skull: (35.0, 101.0 + bob * 1.4),
                hands: [(26.0 - a.cos() * 22.0, 25.0), (-2.0 + a.cos() * 20.0, 26.0)],
                feet: [foot(-a), foot(-a + PI)],
                mood: Mood::Awake,
            }
        }
        Act::Waking => {
            let up = between(CROUCHED, STAND, t * 1.5);
            // On his feet, he tells the valley so.
            if t < 0.6 {
                up
            } else {
                let wide = Pose { hands: [(58.0, 92.0), (-56.0, 88.0)], skull: (20.0, 114.0), ..REARED };
                between(up, wide, (t - 0.6) * 4.0)
            }
        }
        Act::Beaten if t < 0.4 => between(STAND, BOWED, t / 0.4),
        Act::Beaten => between(BOWED, CROUCHED, (t - 0.4) / 0.5),
        Act::Wind(Blow::Smash) => between(STAND, REARED, t * 1.5),
        Act::Strike(Blow::Smash) => between(REARED, BOWED, 0.55 + t),
        Act::Spent(Blow::Smash) if t > 0.8 => between(BOWED, STAND, (t - 0.8) * 3.0),
        Act::Spent(Blow::Smash) => {
            let heave = (t * TAU * 1.25).sin() * 2.5;
            Pose { chest: (14.0, 64.0 + heave), skull: (44.0, 66.0 + heave * 1.5), ..BOWED }
        }
        Act::Wind(Blow::Grab) => {
            let back = Pose { hip: (-10.0, 42.0), chest: (-4.0, 78.0), skull: (24.0, 94.0), ..STAND };
            between(STAND, back, t * 1.6)
        }
        Act::Strike(Blow::Grab) => between(STAND, REACHED, 0.3 + t),
        Act::Spent(Blow::Grab) => {
            let low = Pose { hands: [(92.0, 12.0), (-16.0, 30.0)], skull: (54.0, 74.0), mood: Mood::Spent, ..REACHED };
            between(low, STAND, (t - 0.7) * 2.0)
        }
        Act::Wind(Blow::Hurl) => between(REACHED, Pose { mood: Mood::Awake, ..REARED }, t * 1.8),
        Act::Strike(Blow::Hurl) => between(REARED, REACHED, 0.4 + t),
        Act::Spent(_) => {
            let after = Pose { hands: [(64.0, 34.0), (-26.0, 44.0)], mood: Mood::Spent, ..REACHED };
            between(after, STAND, (t - 0.6) * 1.8)
        }
        Act::Wind(Blow::Rock) if t < 0.45 => between(STAND, Pose { mood: Mood::Awake, ..BOWED }, t / 0.4),
        Act::Wind(Blow::Rock) => between(BOWED, REARED, (t - 0.45) / 0.42),
        _ => {
            let breath = (t * TAU).sin();
            Pose {
                chest: (4.0, 84.0 + breath * 1.6),
                skull: (30.0, 104.0 + breath * 2.4),
                hands: [(38.0, 22.0 + breath), (-20.0, 24.0 + breath)],
                ..STAND
            }
        }
    };
    if let Some(at) = hand(act, t) {
        p.hands[0] = at;
        // A boulder takes both.
        if act == Act::Wind(Blow::Rock) {
            p.hands[1] = (at.0 - 18.0, at.1 - 3.0);
        }
    }
    p
}

/// The corner of the picture that shows what he is doing now. He gets up
/// only once the share `sat` of his waking is past.
pub fn cell(f: &Foe, time: f32, sat: f32) -> (i32, i32) {
    let act = match f.act {
        Act::Strike(Blow::Rock) => Act::Strike(Blow::Hurl),
        Act::Spent(Blow::Rock) => Act::Spent(Blow::Hurl),
        act => act,
    };
    let row = ROWS.iter().position(|r| r.0 == act).unwrap_or(0);
    let (first, n) = (ROWS[..row].iter().map(|r| r.1).sum::<i32>(), ROWS[row].1);
    let t = match act {
        Act::Ready => (time * 0.45).fract(),
        Act::Walk => (f.x * f.facing / STRIDE).rem_euclid(1.0),
        Act::Waking => (f.share() - sat) / (1.0 - sat),
        _ => f.share(),
    };
    let i = first + ((t * n as f32) as i32).min(n - 1);
    (i % ACROSS * W, i / ACROSS * H)
}

pub fn sheet() -> Image {
    let count: i32 = ROWS.iter().map(|r| r.1).sum();
    let mut img = Image::new(W * ACROSS, H * (count as u32).div_ceil(ACROSS as u32) as i32);
    let heads = [Mood::Stone, Mood::Awake, Mood::Roaring, Mood::Spent].map(|mood| (mood, skull(mood)));
    let frames = ROWS.iter().flat_map(|&(act, n)| {
        // What goes round never shows its last moment; the rest end on it.
        let whole = if matches!(act, Act::Ready | Act::Walk) { n } else { (n - 1).max(1) };
        (0..n).map(move |i| (act, i as f32 / whole as f32))
    });
    for (i, (act, t)) in frames.enumerate() {
        let p = pose(act, t);
        let face = &heads.iter().find(|h| h.0 == p.mood).unwrap_or(&heads[0]).1;
        let how = match act {
            Act::Spent(_) => How { spent: true, palm: act == Act::Spent(Blow::Grab) },
            Act::Wind(Blow::Grab) | Act::Strike(Blow::Grab) => How { spent: false, palm: true },
            _ => How::default(),
        };
        img.stamp(&figure(&p, face, how), i as i32 % ACROSS * W, i as i32 / ACROSS * H);
    }
    img
}
