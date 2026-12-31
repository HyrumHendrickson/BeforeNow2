//! Poses for everything done standing or sitting in one place: resting by a
//! fire, stooping to it, playing the pipes, and taking a ghost in.

use super::{body, Pose, FEET, SIZE, STAND};
use crate::image::Image;
use crate::noise::lerp;
use sim::{tune::*, Deed};
use std::f32::consts::{PI, TAU};

/// Moments in each row.
const LONG: i32 = 8;
const ROWS: [fn(f32) -> Pose; 5] = [sitting_down, sitting, stooping, playing, welcoming];

/// Which row and moment show a deed `t` seconds in, if this is where it is.
pub fn cell(deed: Deed, t: f32) -> Option<(i32, i32)> {
    let once = |span: f32| ((t / span * LONG as f32) as i32).min(LONG - 1);
    let round = |rate: f32| (t * rate) as i32 % LONG;
    Some(match deed {
        // Until the clock starts they are still walking to their seat.
        Deed::Sit if t == 0.0 => return None,
        Deed::Sit if t < SIT_DOWN => (once(SIT_DOWN), 0),
        Deed::Sit => (round(4.0), 1),
        Deed::Kindle | Deed::Catch => (once(KINDLE), 2),
        Deed::Tune => (round(7.0), 3),
        Deed::Take if t < 0.24 => ((t / 0.12) as i32, 4),
        Deed::Take if t < TAKE => (2 + (t * 9.0) as i32 % 4, 4),
        Deed::Take => (if t < TAKE + 0.28 { 6 } else { 7 }, 4),
        Deed::Swing | Deed::Sink(_) | Deed::Climb(_) | Deed::Pour(_) => return None,
    })
}

/// How far a moment carries what is in the hands, across and down.
pub fn shift((f, row): (i32, i32)) -> (i32, i32) {
    let p = ROWS[row as usize](f as f32 / LONG as f32);
    ((p.lean * 0.55).round() as i32, p.drop.round() as i32)
}

pub fn sheet() -> Image {
    let mut img = Image::new(SIZE * LONG, SIZE * ROWS.len() as i32);
    for (row, pose) in ROWS.iter().enumerate() {
        for f in 0..LONG {
            let mut one = Image::new(SIZE, FEET + 1);
            body::paint(&mut one, &pose(f as f32 / LONG as f32));
            img.stamp(&one, f * SIZE, row as i32 * SIZE);
        }
    }
    img
}

/// Down on the ground, knees up, a hand held out to the warmth.
fn sitting(t: f32) -> Pose {
    let breath = (t * TAU).sin();
    Pose {
        lean: -2.0,
        drop: 11.5 + breath * 0.5,
        trail: 2.5,
        lift: -1.0,
        feet: [(9.0, 0.0), (13.0, 0.0)],
        open: !(0.70..0.80).contains(&t),
        hands: [Some((15.0, -10.0 + breath * 0.7)), None],
    }
}

/// From standing into `sitting`, slowing as they arrive.
fn sitting_down(t: f32) -> Pose {
    let k = (t * PI / 2.0).sin();
    let to = sitting(0.0);
    let foot = |i: usize| (lerp(STAND[i].0, to.feet[i].0, k), -(t * PI).sin() * i as f32 * 2.0);
    Pose {
        lean: to.lean * k + (t * PI).sin() * 3.0,
        drop: to.drop * k,
        trail: to.trail * k - (t * PI).sin() * 2.0,
        lift: (t * PI).sin() * 3.0 + to.lift * k,
        feet: [foot(0), foot(1)],
        open: true,
        hands: [None; 2],
    }
}

/// Down on one knee and up again, one arm reaching into the fire's ring.
fn stooping(t: f32) -> Pose {
    let k = (t * PI).sin().sqrt();
    Pose {
        lean: 6.0 * k,
        drop: 7.0 * k,
        trail: 2.0 * k,
        lift: 0.5 * k,
        feet: [(-7.0 * k - 2.0, 0.0), (5.0, 0.0)],
        open: true,
        hands: [None, Some((lerp(6.0, 18.0, k), lerp(-15.0, -9.0, k)))],
    }
}

/// The whole body follows the tune; the pipes are held in front of it.
fn playing(t: f32) -> Pose {
    let (sway, dip) = ((t * TAU).sin(), (t * TAU * 2.0).sin());
    Pose {
        lean: 1.0 + sway * 2.2,
        drop: 1.2 + dip * 1.0,
        trail: 1.0 - sway * 2.0,
        lift: 0.4,
        feet: [(-3.5, 0.0), (4.5, if dip > 0.3 { -1.0 } else { 0.0 })],
        open: t < 0.6,
        hands: [None; 2],
    }
}

/// Arms thrown wide while the wind of it takes the cloak; then hands to the
/// heart, to hold it there.
fn welcoming(t: f32) -> Pose {
    let f = (t * LONG as f32) as i32;
    let gust = (f as f32 / 4.0 * TAU).sin();
    match f {
        0 | 1 => {
            let k = (f + 1) as f32 / 3.0;
            Pose {
                lean: -2.0 * k,
                drop: 1.5 * (1.0 - k),
                trail: 3.0 * k,
                lift: 2.0 * k,
                feet: STAND,
                open: true,
                hands: [Some((6.0 + 10.0 * k, -16.0 - 9.0 * k)), Some((-6.0 - 8.0 * k, -15.0 - 8.0 * k))],
            }
        }
        2..=5 => Pose {
            lean: -3.5 + gust * 0.6,
            drop: -1.5,
            trail: 6.5 + gust * 1.8,
            lift: 5.0 - gust * 2.0,
            feet: [(-5.0, 0.0), (4.0, 0.0)],
            open: true,
            hands: [Some((17.0, -28.0 + gust)), Some((-16.0, -25.0 - gust))],
        },
        _ => {
            let k = if f == 6 { 1.0 } else { 0.4 };
            Pose {
                lean: 1.5 * k,
                drop: 3.5 * k,
                trail: -1.0,
                lift: 0.0,
                feet: STAND,
                open: false,
                hands: [None, Some((5.0, -13.0 + 2.0 * k))],
            }
        }
    }
}
