//! What creatures send across a room: boulders through the air, and ripples
//! along the ground.

use super::Area;
use crate::{body, tune::*};
use world::Level;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Boulder,
    Ripple,
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub sort: Sort,
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub time: f32,
    /// Seconds since it broke. Broken, it is only something to look at.
    pub broken: Option<f32>,
}

/// How long the pieces lie about.
pub const SHARDS: f32 = 0.6;

impl Shot {
    /// Thrown in an arc that comes down on `at`.
    pub(super) fn lobbed((x, y): (f32, f32), at: (f32, f32)) -> Shot {
        let t = ((at.0 - x).abs() / ROCK_SPEED).clamp(0.45, 1.1);
        let (vx, vy) = ((at.0 - x) / t, (at.1 - y - 0.5 * ROCK_GRAVITY * t * t) / t);
        Shot { sort: Sort::Boulder, x, y, vx, vy, time: 0.0, broken: None }
    }

    pub(super) fn ripple(x: f32, y: f32, vx: f32) -> Shot {
        Shot { sort: Sort::Ripple, x, y, vx, vy: 0.0, time: 0.0, broken: None }
    }

    /// One step. Says whether there is anything left of it.
    pub fn step(&mut self, lv: &Level) -> bool {
        self.time += DT;
        if let Some(t) = &mut self.broken {
            *t += DT;
            return *t < SHARDS;
        }
        self.x += self.vx * DT;
        if self.sort == Sort::Boulder {
            self.vy += ROCK_GRAVITY * DT;
            self.y += self.vy * DT;
        }
        let gone = match self.sort {
            Sort::Boulder => body::solid_at(lv, self.x, self.y + 7.0),
            // It dies away, or runs out of ground, or into a wall.
            Sort::Ripple => {
                let (ahead, on) = (body::solid_at(lv, self.x, self.y - 4.0), body::solid_at(lv, self.x, self.y + 4.0));
                self.time > RIPPLE_LIFE || ahead || !on
            }
        };
        if gone {
            self.shatter();
        }
        true
    }

    pub fn shatter(&mut self) {
        self.broken = Some(0.0);
    }

    /// The part of it that hurts.
    pub fn area(&self) -> Option<Area> {
        let (w, up, down) = match self.sort {
            Sort::Boulder => (9.0, 9.0, 9.0),
            Sort::Ripple => (7.0, 13.0, 0.0),
        };
        self.broken.is_none().then_some((self.x - w, self.y - up, self.x + w, self.y + down))
    }
}
