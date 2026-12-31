use crate::{body, gas, tune::*};
use world::{Level, Power, Powers, TILE};

/// What the player is holding down this step.
#[derive(Clone, Copy, Default, Debug)]
pub struct Input {
    /// -1 left, 0 still, 1 right.
    pub axis: f32,
    pub jump: bool,
    pub down: bool,
    /// Use whatever is in hand, or in the other one.
    pub act: bool,
    pub act2: bool,
    /// Speak, light, rest: whatever is close by.
    pub talk: bool,
    pub dash: bool,
    /// Say the first incantation, or the second.
    pub cast: bool,
    pub cast2: bool,
    /// A shield is held up. Decided by the journey, never by a key.
    pub guard: bool,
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
    pub powers: Powers,
    /// Seconds of dash left to run.
    pub dashing: f32,
    /// Which side the hero clings to: -1, 1, or 0 for neither.
    pub cling: f32,
    /// Seconds since the second jump, and since last being hurt.
    pub leapt: f32,
    pub hurt: f32,
    /// Behind a raised shield, and seconds since it last stopped something.
    pub guard: bool,
    pub parried: f32,
    /// The chest is under water, and seconds spent drowning in it.
    pub deep: bool,
    pub drowning: f32,
    /// Whatever fed the fires under this water is gone.
    pub hushed: bool,
    safe: (f32, f32),
    held: bool,
    rising: bool,
    coyote: f32,
    buffer: f32,
    drop: f32,
    dash_held: bool,
    dash_rest: f32,
    /// Whether the dash and second jump are still to be had in this flight.
    fresh: (bool, bool),
    /// The last wall touched, and how long it can still be sprung from.
    grip: (f32, f32),
    lock: f32,
    /// Seconds left of being thrown about by a blow.
    reel: f32,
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
            powers: Powers::default(),
            dashing: 0.0,
            cling: 0.0,
            leapt: 9.0,
            hurt: 9.0,
            guard: false,
            parried: 9.0,
            deep: false,
            drowning: 0.0,
            hushed: false,
            safe: (x, y),
            held: false,
            rising: false,
            coyote: 0.0,
            buffer: 0.0,
            drop: 0.0,
            dash_held: false,
            dash_rest: 0.0,
            fresh: (true, true),
            grip: (0.0, 0.0),
            lock: 0.0,
            reel: 0.0,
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
        self.guard = inp.guard && !self.wet && self.dashing <= 0.0;
        // Nobody who cannot swim gets anywhere by struggling.
        let inp = if self.drowning > 0.0 { Input { axis: inp.axis * 0.3, ..Input::default() } } else { inp };
        self.tick_timers(inp);
        self.start_dash(inp);
        if self.dashing > 0.0 {
            self.dash();
        } else {
            self.run(inp.axis);
            self.jump(inp);
            if self.swims() {
                self.swim(inp);
            } else {
                self.fall(inp.jump);
            }
            self.hold_wall(lv, inp.axis);
        }
        self.travel(lv);
        (self.held, self.dash_held) = (inp.jump, inp.dash);
        let harms = body::thorns(lv, self.x, self.y).into_iter().chain(gas::fires(
            lv,
            self.x,
            self.y,
            if self.hushed { -1.0 } else { self.clock },
        ));
        let (stopped, hurt): (Vec<_>, Vec<_>) = harms.partition(|&from| self.stops(from));
        if !stopped.is_empty() {
            self.parried = 0.0;
        }
        if !hurt.is_empty() || self.drowning > DROWN || self.y > (lv.h * TILE + 48) as f32 {
            self.retreat();
        }
    }

    fn soak(&mut self, lv: &Level) {
        let wet = body::wet(lv, self.x, self.y);
        self.splash = if wet != self.wet { 0.0 } else { self.splash + DT };
        self.wet = wet;
        self.deep = wet && body::deep(lv, self.x, self.y);
        let sinking = self.deep && !self.powers.has(Power::Swim);
        self.drowning = if sinking { self.drowning + DT } else { 0.0 };
    }

    /// A raised shield stops whatever comes from ahead, level with the body.
    pub(crate) fn stops(&self, (x, y): (f32, f32)) -> bool {
        self.guard && (x - self.x) * self.facing > 0.0 && (self.y - HEIGHT - 8.0..self.y).contains(&y)
    }

    fn tick_timers(&mut self, inp: Input) {
        self.coyote = if self.grounded || (self.wet && self.drowning == 0.0) { COYOTE } else { self.coyote - DT };
        self.buffer = if inp.jump && !self.held { BUFFER } else { self.buffer - DT };
        self.drop -= DT;
        self.landed += DT;
        self.leapt += DT;
        self.hurt += DT;
        self.parried += DT;
        self.dash_rest -= DT;
        self.lock -= DT;
        self.reel = if self.grounded { 0.0 } else { self.reel - DT };
        self.grip.1 -= DT;
        if self.grounded || self.wet {
            self.fresh = (true, true);
        }
    }

    fn run(&mut self, axis: f32) {
        if self.reel > 0.0 {
            return;
        }
        let axis = if self.lock > 0.0 { self.facing } else { axis };
        let want = axis.clamp(-1.0, 1.0) * RUN * self.pace();
        let braking = want == 0.0 || want * self.vx < 0.0;
        let rate = match (self.grounded, braking) {
            (true, true) => BRAKE,
            (true, false) => ACCEL,
            (false, true) => AIR_BRAKE.max(if want == 0.0 { 0.0 } else { AIR_ACCEL }),
            (false, false) => AIR_ACCEL,
        };
        self.vx = approach(self.vx, want, rate * DT);
        // Behind a shield they keep facing the danger, even backing away.
        if axis != 0.0 && !self.guard {
            self.facing = axis.signum();
        }
    }

    /// How fast they run here, as a share of their best.
    fn pace(&self) -> f32 {
        match (self.wet, self.swims(), self.guard) {
            (true, true, _) => SWIM_RUN,
            (true, false, _) => WET_RUN,
            (_, _, true) => GUARD_RUN,
            _ => 1.0,
        }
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
            self.cling = 0.0;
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
        self.wake_at(self.safe.0, self.safe.1);
        self.falls += 1;
        self.hurt = 0.0;
    }

    /// Standing still somewhere new, with nothing left over from before but
    /// what the hero is: their powers, their count of falls and their clock.
    pub fn wake_at(&mut self, x: f32, y: f32) {
        let fresh = Hero::at_cell(0, 0);
        let (falls, facing, clock, powers) = (self.falls, self.facing, self.clock, self.powers);
        *self = Hero { x, y, safe: (x, y), falls, facing, clock, powers, hushed: self.hushed, ..fresh };
        self.settle();
    }

    /// Whether this input asks for a jump or a dash that was not being held.
    pub(crate) fn pressed(&self, inp: Input) -> bool {
        (inp.jump && !self.held) || (inp.dash && !self.dash_held)
    }

    /// Ignores keys still held from before, until they are pressed again.
    pub fn settle(&mut self) {
        (self.held, self.dash_held) = (true, true);
    }
}

mod gifts;

#[cfg(test)]
mod tests;
