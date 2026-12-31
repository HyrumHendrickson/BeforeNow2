//! What ghosts leave in the hero: the dash, the second jump, and the hold on
//! walls.

use super::{Hero, Input};
use crate::{body, tune::*};
use world::{Level, Power};

impl Hero {
    pub(super) fn start_dash(&mut self, inp: Input) {
        let able = self.powers.has(Power::Dash) && self.fresh.0 && self.dash_rest <= 0.0 && !self.wet;
        if inp.dash && !self.dash_held && able {
            // From a wall there is only one way to go.
            self.facing = if self.cling != 0.0 { -self.cling } else { self.facing };
            self.dashing = DASH_TIME;
            self.dash_rest = DASH_TIME + DASH_REST;
            self.fresh.0 = false;
            self.cling = 0.0;
        }
    }

    pub(super) fn dash(&mut self) {
        self.dashing -= DT;
        self.vy = 0.0;
        self.rising = false;
        self.vx = self.facing * if self.dashing > 0.0 { DASH_SPEED } else { RUN };
    }

    /// Pressing towards a wall while falling turns the fall into a slide.
    pub(super) fn hold_wall(&mut self, lv: &Level, axis: f32) {
        self.cling = 0.0;
        if !self.powers.has(Power::Cling) || self.grounded || self.wet || axis == 0.0 || self.lock > 0.0 {
            return;
        }
        let side = axis.signum();
        if self.vy > 0.0 && body::wall(lv, self.x, self.y, side) {
            self.cling = side;
            self.grip = (side, COYOTE);
            self.vy = self.vy.min(CLING_FALL);
            self.fresh = (true, true);
        }
    }

    pub(super) fn jump(&mut self, inp: Input) {
        if self.buffer <= 0.0 {
            return;
        }
        if self.coyote > 0.0 && inp.down {
            self.drop = DROP;
        } else if self.coyote > 0.0 {
            self.spring(if self.wet { WET_JUMP } else { 1.0 });
        } else if self.grip.1 > 0.0 {
            self.facing = -self.grip.0;
            self.vx = self.facing * SPRING_X;
            self.lock = SPRING_LOCK;
            self.spring(SPRING_Y);
        } else if self.powers.has(Power::Leap) && self.fresh.1 {
            self.fresh.1 = false;
            self.leapt = 0.0;
            self.spring(LEAP);
        } else {
            return;
        }
        (self.buffer, self.coyote, self.grip.1) = (0.0, 0.0, 0.0);
        self.grounded = false;
    }

    /// Out of a well or a waterfall, to land beside it.
    pub(crate) fn thrown(&mut self, vy: f32) {
        self.vx = self.facing * RUN * 0.6;
        self.lock = SPRING_LOCK;
        self.vy = vy;
        self.rising = false;
        self.settle();
    }

    pub(super) fn spring(&mut self, share: f32) {
        self.vy = -JUMP_SPEED * share;
        self.rising = true;
    }
}
