//! Poses for everything done in one place: resting by a fire, stooping to it,
//! playing the pipes, holding up a find, taking a ghost in. And for water,
//! where the whole body is busy keeping afloat.

use super::{body, Pose, FEET, SIZE, STAND};
use crate::image::Image;
use crate::noise::lerp;
use sim::{tune::*, Deed, Hero};
use std::f32::consts::{PI, TAU};
use world::Power;

/// Moments in each row.
const LONG: i32 = 8;
const ROWS: [fn(f32) -> Pose; 11] =
    [sitting_down, sitting, stooping, playing, welcoming, showing, swimming, treading, drowning, chanting, leaving];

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
        Deed::Show => (round(5.0).min((t / 0.07) as i32), 5),
        // Kicking, and getting nowhere.
        Deed::Gripped => (round(15.0), 8),
        Deed::Cast(_) => (once(CAST), 9),
        Deed::Enter(_) => (once(ENTER), 10),
        Deed::Swing | Deed::Throw | Deed::Sink(_) | Deed::Climb(_) | Deed::Pour(_) => return None,
    })
}

/// Which row and moment show a hero in water, unless they are only wading.
pub fn afloat(h: &Hero, time: f32) -> Option<(i32, i32)> {
    let round = |rate: f32| (time * rate) as i32 % LONG;
    if h.drowning > 0.0 {
        return Some((round(15.0), 8));
    }
    if !h.wet || (h.grounded && !h.deep) || !h.powers.has(Power::Swim) {
        return None;
    }
    Some(if h.vx.abs() > 30.0 || h.vy.abs() > 70.0 { (round(12.0), 6) } else { (round(6.0), 7) })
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

/// One arm straight up, with the find in the hand above it.
fn showing(t: f32) -> Pose {
    let (k, sway) = ((t * 5.0).min(1.0), (t * TAU).sin());
    Pose {
        lean: -1.5 * k,
        drop: 1.0 - 2.0 * k,
        trail: 1.5 + sway * 0.8,
        lift: 1.0 * k,
        feet: [(-4.0, 0.0), (4.0, 0.0)],
        open: true,
        hands: [None, Some((8.0, lerp(-18.0, -40.0, k)))],
    }
}

/// Drawn in, and then thrown wide, with the word.
fn chanting(t: f32) -> Pose {
    let k = if t < 0.35 { -t / 0.35 } else { ((1.0 - t) / 0.65 * PI / 2.0).sin() };
    Pose {
        lean: 5.0 * k,
        drop: 2.0 - k,
        trail: 6.0 * k,
        lift: 4.0 * k.max(0.0),
        feet: [(-6.0, 0.0), (6.0, 0.0)],
        open: true,
        hands: [Some((-6.0 - 6.0 * k, -22.0 - 5.0 * k)), Some((9.0 + 9.0 * k, -21.0 - 6.0 * k))],
    }
}

/// A hand to the door, and a step through it.
fn leaving(t: f32) -> Pose {
    let k = (t * PI).sin();
    Pose {
        lean: 3.0 * k,
        drop: 0.5,
        trail: 2.0 * k,
        lift: 0.5,
        feet: [(-3.5 - 2.0 * k, 0.0), (3.5 + 3.0 * k, -2.0 * k)],
        open: true,
        hands: [None, Some((7.0 + 7.0 * k, -19.0 - 4.0 * k))],
    }
}

/// Stretched out, with long strokes and a kick to follow each.
fn swimming(t: f32) -> Pose {
    let a = t * TAU;
    let kick = |a: f32| (-12.0 + a.cos() * 2.0, -9.0 + a.sin() * 4.0);
    let reach = |a: f32| Some((9.0 + a.cos() * 10.0, -19.0 + a.sin() * 8.0));
    Pose {
        lean: 9.0,
        drop: 3.0 + (a * 2.0).sin() * 0.8,
        trail: 9.0 + a.sin(),
        lift: 9.0 + a.cos() * 1.5,
        feet: [kick(a * 2.0), kick(a * 2.0 + PI)],
        open: true,
        hands: [reach(a + PI), reach(a)],
    }
}

/// Upright and in no hurry, hands sculling out to the sides.
fn treading(t: f32) -> Pose {
    let a = t * TAU;
    Pose {
        lean: 0.5,
        drop: 0.5 + a.sin(),
        trail: 2.0 + a.cos(),
        lift: 4.0 + a.sin() * 1.5,
        feet: [(-4.0 + a.cos() * 2.0, -3.0), (4.0 - a.cos() * 2.0, -2.0)],
        open: true,
        hands: [Some((14.0 + a.cos() * 2.5, -19.0)), Some((-13.0 - a.cos() * 2.5, -18.0))],
    }
}

/// Reaching for the surface with everything they have.
fn drowning(t: f32) -> Pose {
    let a = t * TAU;
    Pose {
        lean: a.sin() * 2.5,
        drop: 1.0 + a.cos(),
        trail: a.cos() * 3.0,
        lift: 8.0,
        feet: [(-4.0 + a.sin() * 3.0, -4.0), (4.0 + a.cos() * 3.0, -1.0)],
        open: t < 0.75,
        hands: [
            Some((10.0 + a.sin() * 3.0, -38.0 + a.cos() * 3.0)),
            Some((-9.0 + a.cos() * 3.0, -37.0 - a.sin() * 3.0)),
        ],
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
