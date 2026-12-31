//! What creatures send across a room: boulders through the air, and ripples
//! along the ground.

use super::{
    elder::{RUSTLE, STAND, STIR, SUNK},
    Area,
};
use crate::{body, tune::*};
use world::{Level, TILE};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Boulder,
    Ripple,
    /// Breath, burning. It lies for a moment where it lands.
    Flame,
    /// Out of the ground, where the earth was stirring.
    Root,
    /// Out of the crown, after a rustle.
    Acorn,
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

    /// A mouthful of fire, straight from a mouth to where it is aimed.
    pub(super) fn flame((x, y): (f32, f32), at: (f32, f32)) -> Shot {
        let far = (at.0 - x).hypot(at.1 - y).max(1.0);
        let (vx, vy) = ((at.0 - x) / far * FLAME_SPEED, (at.1 - y) / far * FLAME_SPEED);
        Shot { sort: Sort::Flame, x, y, vx, vy, time: 0.0, broken: None }
    }

    /// It comes up at `x`, from the ground at `y`.
    pub(super) fn root(x: f32, y: f32) -> Shot {
        Shot { sort: Sort::Root, x, y, vx: 0.0, vy: 0.0, time: 0.0, broken: None }
    }

    /// It hangs there for a while, and `late` for a little longer.
    pub(super) fn acorn(x: f32, y: f32, late: f32) -> Shot {
        Shot { sort: Sort::Acorn, x, y, vx: 0.0, vy: 0.0, time: -late, broken: None }
    }

    /// One step. Says whether there is anything left of it.
    pub fn step(&mut self, lv: &Level) -> bool {
        self.time += DT;
        if let Some(t) = &mut self.broken {
            *t += DT;
            return *t < SHARDS;
        }
        if self.sort == Sort::Root {
            return self.time < SUNK;
        }
        self.x += self.vx * DT;
        if self.sort == Sort::Boulder || (self.sort == Sort::Acorn && self.time > RUSTLE) {
            self.vy += ROCK_GRAVITY * DT;
        }
        self.y += self.vy * DT;
        let gone = match self.sort {
            Sort::Boulder | Sort::Acorn => body::solid_at(lv, self.x, self.y + 7.0),
            Sort::Root => false,
            Sort::Flame => self.time > 1.6 || lv.floor(self.x as i32 / TILE, (self.y + 4.0) as i32 / TILE),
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
            Sort::Flame => (7.0, 8.0, 7.0),
            Sort::Root if (STIR..STIR + STAND).contains(&self.time) => (8.0, 44.0, 0.0),
            Sort::Acorn if self.time > RUSTLE => (6.0, 7.0, 7.0),
            Sort::Root | Sort::Acorn => return None,
        };
        self.broken.is_none().then_some((self.x - w, self.y - up, self.x + w, self.y + down))
    }
}
