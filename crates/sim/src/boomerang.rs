//! The boomerang in flight. It slows, turns, and comes home to the hand that
//! threw it, whatever is in the way.

use crate::{body, tune::*};
use world::Level;

#[derive(Clone, Debug, PartialEq)]
pub struct Boomerang {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    /// Seconds in the air, and whether it has turned for home.
    pub time: f32,
    pub homing: bool,
}

impl Boomerang {
    pub fn thrown(x: f32, y: f32, way: f32) -> Boomerang {
        Boomerang { x: x + way * 8.0, y, vx: way * HURL, vy: 0.0, time: 0.0, homing: false }
    }

    /// One step. Says whether it is back in the hand held at `to`.
    pub fn step(&mut self, lv: &Level, to: (f32, f32)) -> bool {
        self.time += DT;
        let (dx, dy) = (to.0 - self.x, to.1 - self.y);
        let far = (dx * dx + dy * dy).sqrt();
        if self.homing {
            // It has to outrun whoever runs from it.
            let speed = (self.vx.hypot(self.vy) + RECALL * DT).min(HOME);
            (self.vx, self.vy) = (dx / far.max(1.0) * speed, dy / far.max(1.0) * speed);
        } else {
            let slower = self.vx.abs() - RECALL * DT;
            self.homing = slower <= 0.0 || body::solid_at(lv, self.x + self.vx.signum() * 6.0, self.y);
            self.vx = if self.homing { 0.0 } else { self.vx.signum() * slower };
        }
        self.x += self.vx * DT;
        self.y += self.vy * DT;
        self.homing && far < CATCH
    }
}
