use crate::{body, gas, tune::*};
use world::{Level, TILE};

/// What the player is holding down this step.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// -1 left, 0 still, 1 right.
    pub axis: f32,
    pub jump: bool,
    pub down: bool,
}

#[derive(Clone, Debug)]
pub struct Hero {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub grounded: bool,
    /// Ground covered since starting to run: drives the footsteps.
    pub stride: f32,
    /// Seconds since last touching down.
    pub landed: f32,
    /// Times the hero has been sent back to safety.
    pub falls: u32,
    /// Seconds played. Marsh gas keeps time by it.
    pub clock: f32,
    pub wet: bool,
    /// Seconds since last breaking the surface of water.
    pub splash: f32,
    safe: (f32, f32),
    held: bool,
    rising: bool,
    coyote: f32,
    buffer: f32,
    drop: f32,
}

fn approach(v: f32, to: f32, by: f32) -> f32 {
    if v < to {
        (v + by).min(to)
    } else {
        (v - by).max(to)
    }
}

impl Hero {
    /// Standing in the given cell.
    pub fn at_cell(x: i32, y: i32) -> Hero {
        let (x, y) = ((x * TILE + TILE / 2) as f32, ((y + 1) * TILE) as f32);
        Hero {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            grounded: true,
            stride: 0.0,
            landed: 1.0,
            falls: 0,
            clock: 0.0,
            wet: false,
            splash: 9.0,
            safe: (x, y),
            held: false,
            rising: false,
            coyote: 0.0,
            buffer: 0.0,
            drop: 0.0,
        }
    }

    pub fn spawn(lv: &Level) -> Hero {
        let (x, y) = lv.spawn().unwrap_or((1, 1));
        Hero::at_cell(x, y)
    }

    /// Advances one fixed step of `tune::DT` seconds.
    pub fn step(&mut self, lv: &Level, inp: Input) {
        self.clock += DT;
        self.soak(lv);
        self.tick_timers(inp);
        self.run(inp.axis);
        self.jump(inp);
        self.fall(inp.jump);
        self.travel(lv);
        self.held = inp.jump;
        let hurt = body::pricked(lv, self.x, self.y) || gas::burnt(lv, self.x, self.y, self.clock);
        if hurt || self.y > (lv.h * TILE + 48) as f32 {
            self.retreat();
        }
    }

    fn soak(&mut self, lv: &Level) {
        let wet = body::wet(lv, self.x, self.y);
        self.splash = if wet != self.wet { 0.0 } else { self.splash + DT };
        self.wet = wet;
    }

    fn tick_timers(&mut self, inp: Input) {
        self.coyote = if self.grounded || self.wet { COYOTE } else { self.coyote - DT };
        self.buffer = if inp.jump && !self.held { BUFFER } else { self.buffer - DT };
        self.drop -= DT;
        self.landed += DT;
    }

    fn run(&mut self, axis: f32) {
        let want = axis.clamp(-1.0, 1.0) * RUN * if self.wet { WET_RUN } else { 1.0 };
        let braking = want == 0.0 || want * self.vx < 0.0;
        let rate = match (self.grounded, braking) {
            (true, true) => BRAKE,
            (true, false) => ACCEL,
            (false, true) => AIR_BRAKE.max(if want == 0.0 { 0.0 } else { AIR_ACCEL }),
            (false, false) => AIR_ACCEL,
        };
        self.vx = approach(self.vx, want, rate * DT);
        if axis != 0.0 {
            self.facing = axis.signum();
        }
    }

    fn jump(&mut self, inp: Input) {
        if self.buffer <= 0.0 || self.coyote <= 0.0 {
            return;
        }
        self.buffer = 0.0;
        self.coyote = 0.0;
        if inp.down {
            self.drop = DROP;
        } else {
            self.vy = -JUMP_SPEED * if self.wet { WET_JUMP } else { 1.0 };
            self.rising = true;
        }
        self.grounded = false;
    }

    fn fall(&mut self, holding: bool) {
        if self.rising && !holding && self.vy < 0.0 {
            self.vy *= JUMP_CUT;
            self.rising = false;
        }
        let scale = if holding && self.vy.abs() < APEX_SPEED {
            APEX_GRAVITY
        } else if self.vy > 0.0 {
            FALL_GRAVITY
        } else {
            1.0
        };
        let (drag, limit) = if self.wet { (WET_GRAVITY, WET_FALL) } else { (1.0, MAX_FALL) };
        self.vy = (self.vy + GRAVITY * scale * drag * DT).min(limit);
    }

    fn travel(&mut self, lv: &Level) {
        let (x, hit) = body::slide_x(lv, self.x, self.y, self.vx * DT);
        self.stride = if self.grounded && !hit && self.vx != 0.0 { self.stride + (x - self.x).abs() } else { 0.0 };
        self.x = x;
        if hit {
            self.vx = 0.0;
        }
        let was = self.grounded;
        let ny = self.y + self.vy * DT;
        self.grounded = false;
        if self.vy < 0.0 {
            self.rise(lv, ny);
        } else if let Some(top) = body::landing(lv, self.x, self.y, ny, self.drop <= 0.0) {
            self.y = top;
            self.vy = 0.0;
            self.rising = false;
            self.grounded = true;
            if !was {
                self.landed = 0.0;
            }
            self.remember(lv);
        } else {
            self.y = ny;
        }
    }

    fn rise(&mut self, lv: &Level, ny: f32) {
        if !body::blocked(lv, self.x, ny) {
            self.y = ny;
        } else if let Some(x) = body::corner_nudge(lv, self.x, ny) {
            self.x = x;
            self.y = ny;
        } else {
            self.y = body::ceiling(ny);
            self.vy = 0.0;
            self.rising = false;
        }
    }

    /// Safe ground is solid under both feet, with room either side.
    fn remember(&mut self, lv: &Level) {
        let (cx, cy) = ((self.x as i32).div_euclid(TILE), (self.y as i32).div_euclid(TILE));
        let firm = |x| lv.floor(x, cy) && !matches!(lv.get(x, cy - 1), world::Tile::Thorn);
        if (cx - 1..=cx + 1).all(firm) && !self.wet && !gas::near_vent(lv, self.x, self.y) {
            self.safe = (self.x, self.y);
        }
    }

    fn retreat(&mut self) {
        let falls = self.falls + 1;
        let (safe, facing, clock) = (self.safe, self.facing, self.clock);
        *self = Hero { x: safe.0, y: safe.1, falls, facing, safe, clock, ..Hero::at_cell(0, 0) };
        // Ignore a jump key still held from before the fall.
        self.held = true;
    }
}

#[cfg(test)]
mod tests;
