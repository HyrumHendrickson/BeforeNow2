use sim::{tune::DT, Event, Hero, Input, Journey};
use world::{Level, TILE};

/// A hero being played: fixed physics steps, smooth drawing between them,
/// and a camera that looks where the hero is going.
pub struct Play {
    pub journey: Journey,
    /// Keep the camera steady rather than looking ahead.
    pub calm: bool,
    before: Hero,
    owed: f32,
    cam: (f32, f32),
    look: f32,
}

impl Play {
    pub fn new(journey: Journey) -> Play {
        let hero = &journey.hero;
        Play { calm: false, cam: (hero.x, hero.y), before: hero.clone(), journey, owed: 0.0, look: 0.0 }
    }

    /// Runs as many physics steps as `dt` calls for, and stops early if
    /// something happens that takes the player elsewhere.
    pub fn update(&mut self, lv: &Level, input: Input, dt: f32) -> Vec<Event> {
        // After a long stall, carry on from here rather than racing to catch up.
        self.owed += dt.min(0.1);
        let mut events = vec![];
        while self.owed >= DT && events.is_empty() {
            self.owed -= DT;
            self.before = self.journey.hero.clone();
            events = self.journey.step(lv, input);
        }
        self.owed = self.owed.min(DT);
        self.follow(dt);
        events
    }

    /// Looks straight at the hero, after they have been moved elsewhere.
    pub fn cut(&mut self) {
        self.before = self.journey.hero.clone();
        (self.cam, self.look, self.owed) = ((self.before.x, self.before.y), 0.0, 0.0);
    }

    fn follow(&mut self, dt: f32) {
        let ease = |rate: f32| 1.0 - (-rate * dt).exp();
        let h = &self.journey.hero;
        self.look += (if self.calm { 0.0 } else { h.vx * 0.42 } - self.look) * ease(2.2);
        self.cam.0 += (h.x + self.look - self.cam.0) * ease(9.0);
        // Hold still through small hops; keep up with real climbs and falls.
        let rate = if h.grounded {
            6.0
        } else if h.vy > 250.0 {
            9.0
        } else {
            1.6
        };
        self.cam.1 += (h.y - self.cam.1) * ease(rate);
    }

    /// The hero part-way between the last two physics steps.
    pub fn shown(&self) -> Hero {
        let mut h = self.journey.hero.clone();
        if h.falls == self.before.falls {
            let t = (self.owed / DT).min(1.0);
            h.x = self.before.x + (h.x - self.before.x) * t;
            h.y = self.before.y + (h.y - self.before.y) * t;
        }
        h
    }

    /// Top left corner of a `w` x `h` view, kept inside the level.
    pub fn corner(&self, lv: &Level, w: i32, h: i32) -> (i32, i32) {
        let keep = |v: f32, view: i32, level: i32| {
            if view >= level {
                (level - view) / 2
            } else {
                (v.round() as i32).clamp(0, level - view)
            }
        };
        let x = keep(self.cam.0 - w as f32 / 2.0, w, lv.w * TILE);
        let y = if h >= lv.h * TILE { lv.h * TILE - h } else { keep(self.cam.1 - h as f32 * 0.62, h, lv.h * TILE) };
        (x, y + self.tremor())
    }

    /// The ground shaking, for a moment, if it is.
    fn tremor(&self) -> i32 {
        let j = &self.journey;
        let strong = if self.calm { 0.0 } else { j.quake * j.quake * 5.0 };
        ((j.hero.clock * 55.0).sin() * strong).round() as i32
    }
}
