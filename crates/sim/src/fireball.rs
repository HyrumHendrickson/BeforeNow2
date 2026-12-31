//! A candle's whole flame, thrown at once. It bursts on the first thing in its
//! way, and everything near feels it.

use crate::{
    body,
    foe::{meet, Area},
    tune::*,
};
use world::Level;

#[derive(Clone, Debug)]
pub struct Fireball {
    pub x: f32,
    pub y: f32,
    vx: f32,
    pub time: f32,
    /// Seconds since it burst.
    pub burst: Option<f32>,
}

impl Fireball {
    pub fn cast(x: f32, y: f32, way: f32) -> Fireball {
        Fireball { x: x + way * 16.0, y, vx: way * FIREBALL_SPEED, time: 0.0, burst: None }
    }

    /// One step past whatever stands in `bodies`. Says whether it burst just
    /// now.
    pub fn step(&mut self, lv: &Level, bodies: &[Area]) -> bool {
        self.time += DT;
        if let Some(t) = &mut self.burst {
            *t += DT;
            return false;
        }
        self.x += self.vx * DT;
        let me = (self.x - 11.0, self.y - 11.0, self.x + 11.0, self.y + 11.0);
        let stopped =
            body::solid_at(lv, self.x + self.vx.signum() * 9.0, self.y) || bodies.iter().any(|&b| meet(me, b));
        if stopped || self.time > FIREBALL_LIFE {
            self.burst = Some(0.0);
        }
        self.burst.is_some()
    }

    pub fn leftward(&self) -> bool {
        self.vx < 0.0
    }

    pub fn gone(&self) -> bool {
        self.burst.is_some_and(|t| t > FIREBALL_BURST)
    }

    /// Everything the burst reaches.
    pub fn blast(&self) -> Area {
        let r = FIREBALL_REACH;
        (self.x - r, self.y - r, self.x + r, self.y + r)
    }
}
