//! It never moves while it is looked at. Turn your back, and it is nearer.
//! Cut it once, and it stops pretending.

use super::{Act, Blow, Foe};
use crate::{tune::*, Hero};

/// A hop: seconds for each, and the share of it spent off the ground.
pub const HOP: f32 = 0.44;
pub const ALOFT: f32 = 0.62;

impl Foe {
    /// Whether the hero is looking its way.
    fn watched(&self, hero: &Hero) -> bool {
        !self.roused && (self.x - hero.x) * hero.facing > 0.0
    }

    pub(super) fn haunt(&mut self, hero: &Hero) {
        let (dx, dy) = (hero.x - self.x, (hero.y - self.y).abs());
        let near = dx.abs() < CROW_SIGHT && dy < 72.0;
        if self.watched(hero) && matches!(self.act, Act::Walk | Act::Ready | Act::Wind(_)) {
            return self.begin(Act::Still);
        }
        match self.act {
            Act::Still if near && !self.watched(hero) && self.time > 0.25 => self.begin(Act::Walk),
            Act::Walk if !near => self.begin(Act::Still),
            Act::Walk => {
                self.turn_to(hero.x);
                let p = self.time % HOP / HOP;
                if dx.abs() < 32.0 && dy < 40.0 && p > ALOFT {
                    return self.begin(Act::Wind(Blow::Swipe));
                }
                if p < ALOFT && dx.abs() > 20.0 {
                    self.shift(self.facing * CROW_SPEED / ALOFT * DT);
                }
            }
            Act::Wind(b) if self.time > CROW_WIND => self.begin(Act::Strike(b)),
            Act::Strike(b) if self.time > 0.14 => self.begin(Act::Spent(b)),
            Act::Spent(_) if self.time > 0.75 => self.begin(Act::Walk),
            Act::Reel => {
                self.shift(-self.facing * 150.0 * (1.0 - self.time / 0.3).max(0.0) * DT);
                if self.time > 0.45 {
                    self.begin(Act::Walk);
                }
            }
            _ => {}
        }
    }
}
