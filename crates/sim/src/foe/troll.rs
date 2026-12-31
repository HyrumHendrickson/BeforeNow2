//! He sat down to rest and the sun came up. Music gets him to his feet. His
//! hide is stone, except in the moment after a blow, when he is spent.

use super::{ease, Act, Blow, Breed, Foe, Shot};
use crate::{tune::*, Hero};

/// How long each part of a blow takes: winding up, striking, and spent.
pub fn timing(blow: Blow) -> (f32, f32, f32) {
    match blow {
        Blow::Smash => (0.80, 0.12, 1.70),
        Blow::Grab => (0.65, 0.30, 1.10),
        Blow::Hurl => (0.80, 0.16, 1.20),
        Blow::Rock => (1.05, 0.16, 0.80),
        Blow::Swipe => (0.5, 0.1, 0.5),
        Blow::Lash => (0.85, 0.22, 1.75),
        Blow::Drown => (2.1, 0.22, 0.7),
        Blow::Bite => (0.70, 0.22, 1.50),
        Blow::Breath => (1.05, 1.90, 2.60),
        Blow::Roots => (0.60, 1.00, 0.90),
        Blow::Shed => (0.75, 0.50, 0.90),
        Blow::Rake => (0.85, 0.95, 1.10),
    }
}

/// Where the hand that matters is, ahead of his feet and above them, when it
/// holds something or is about to. `t` is the share of the act that is past.
pub fn hand(act: Act, t: f32) -> Option<(f32, f32)> {
    Some(match act {
        Act::Wind(Blow::Grab) => (ease(38.0, -30.0, t * 1.6), ease(22.0, 34.0, t * 1.6)),
        Act::Strike(Blow::Grab) => (ease(-10.0, 104.0, t), ease(30.0, 20.0, t * 2.0)),
        // Up into the light for a look, then back behind the shoulder.
        Act::Wind(Blow::Hurl) if t < 0.62 => (ease(104.0, 66.0, t * 2.4), ease(20.0, 104.0, t * 2.4)),
        Act::Wind(Blow::Hurl) => (ease(66.0, -22.0, (t - 0.62) / 0.38), ease(104.0, 138.0, (t - 0.62) / 0.38)),
        // Fingers into the ground, and a piece of it overhead.
        Act::Wind(Blow::Rock) if t < 0.45 => (ease(40.0, 56.0, t / 0.45), ease(22.0, 8.0, t / 0.45)),
        Act::Wind(Blow::Rock) => (ease(56.0, -4.0, (t - 0.45) / 0.42), ease(8.0, 150.0, (t - 0.45) / 0.42)),
        Act::Strike(Blow::Hurl | Blow::Rock) => (ease(-4.0, 74.0, t), ease(150.0, 78.0, t)),
        _ => return None,
    })
}

impl Foe {
    /// Everything is quicker once he has had half of what he can take.
    pub(super) fn haste(&self) -> f32 {
        if self.breed == Breed::Bough {
            self.pace
        } else if self.whole() <= 0.5 {
            0.78
        } else {
            1.0
        }
    }

    /// How far through his act he is, from 0 to 1.
    pub fn share(&self) -> f32 {
        let span = match self.act {
            Act::Waking => TROLL_WAKING,
            Act::Beaten => TROLL_FALL,
            Act::Wind(b) => timing(b).0 * self.haste(),
            Act::Strike(b) => timing(b).1,
            Act::Spent(b) => timing(b).2,
            _ => return 0.0,
        };
        (self.time / span).min(1.0)
    }

    pub fn hand(&self) -> Option<(f32, f32)> {
        if self.breed == Breed::Tentacle {
            return Some(self.tip);
        }
        hand(self.act, self.share()).map(|(x, y)| (self.x + x * self.facing, self.y - y))
    }

    pub(super) fn rage(&mut self, hero: &Hero, shots: &mut Vec<Shot>) {
        let done = self.share() >= 1.0;
        match self.act {
            Act::Waking | Act::Spent(_) if done => self.begin(Act::Ready),
            Act::Ready => self.choose(hero),
            Act::Walk => {
                self.turn_to(hero.x);
                let dx = (hero.x - self.x).abs();
                let on = dx > 60.0 && self.shift(self.facing * TROLL_SPEED / self.haste() * DT);
                if !on || self.time > 1.1 || (dx < 84.0 && self.time > 0.3) {
                    self.begin(Act::Ready);
                }
            }
            // He goes on turning after them until his arm is up, and no longer.
            Act::Wind(Blow::Smash | Blow::Grab | Blow::Rock) if self.share() < 0.5 => self.turn_to(hero.x),
            Act::Wind(b) if done => {
                self.begin(Act::Strike(b));
                match b {
                    Blow::Rock => {
                        let (x, y) = self.hand().unwrap_or((self.x, self.y));
                        shots.push(Shot::lobbed((x, y), (hero.x, hero.y - 14.0)));
                    }
                    Blow::Smash => {
                        let x = self.x + 72.0 * self.facing;
                        let speed = RIPPLE_SPEED / self.haste();
                        shots.extend([-1.0, 1.0].map(|way| Shot::ripple(x, self.y, way * speed)));
                    }
                    _ => {}
                }
            }
            Act::Strike(b) if done => self.begin(Act::Spent(b)),
            _ => {}
        }
    }

    fn choose(&mut self, hero: &Hero) {
        let (dx, up) = ((hero.x - self.x).abs(), self.y - hero.y);
        if dx > TROLL_SIGHT || !(-40.0..200.0).contains(&up) {
            return;
        }
        self.turn_to(hero.x);
        if self.time < 0.35 * self.haste() {
            return;
        }
        let odd = self.turns % 2 == 1;
        self.begin(match () {
            () if up > 60.0 => Act::Wind(Blow::Rock),
            () if dx < 100.0 => Act::Wind(if odd { Blow::Grab } else { Blow::Smash }),
            () if dx < 190.0 && self.turns % 3 == 2 => Act::Wind(Blow::Smash),
            () if dx > 150.0 && !self.landed => Act::Wind(Blow::Rock),
            () => Act::Walk,
        });
        // After a throw he comes closer before he throws again.
        self.landed = self.act == Act::Wind(Blow::Rock);
    }

    /// Has the hero in its grasp. The troll throws them where there is most
    /// room; an arm does one thing or the other by turns.
    pub(crate) fn grip(&mut self) {
        if self.breed == Breed::Tentacle {
            return self.begin(Act::Wind(if self.turns % 2 == 0 { Blow::Drown } else { Blow::Hurl }));
        }
        self.begin(Act::Wind(Blow::Hurl));
        self.facing = if self.x - self.span.0 > self.span.1 - self.x { -1.0 } else { 1.0 };
    }
}
