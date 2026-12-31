//! Graves, and whoever lies in them. A ghost may have graves in many places.
//! Taking it in at one of them empties them all.

use super::{foot, Deed, Event, Journey, Risen};
use crate::tune::*;
use world::{Entity, Level};

impl Journey {
    /// The grave within earshot where somebody still sleeps.
    pub fn sleeper<'a>(&self, lv: &'a Level, within: f32) -> Option<&'a Entity> {
        let asleep = |e: &&Entity| {
            let risen = self.ghost.or(self.taken);
            e.ghost().is_some_and(|p| !self.hero.powers.has(p) && risen.is_none_or(|g| g.power != p))
        };
        let far = |e: &Entity| (foot((e.x, e.y)).0 - self.hero.x).abs();
        lv.entities
            .iter()
            .filter(asleep)
            .filter(|e| self.beside((e.x, e.y), within))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// A tune played to its end is heard below ground.
    pub(super) fn heard(&mut self, lv: &Level, out: &mut Vec<Event>) {
        let Some(e) = self.sleeper(lv, EARSHOT).filter(|_| self.ghost.is_none() && self.taken.is_none()) else {
            if let Some(which) = self.dreamer(EARSHOT) {
                self.rouse(which, out);
            }
            return;
        };
        if let Some(power) = e.ghost() {
            self.ghost = Some(Risen { grave: (e.x, e.y), power, time: 0.0 });
            out.push(Event::GhostRises);
        }
    }

    /// Opens their arms to the ghost that has risen. What it could do is
    /// theirs once it has come in.
    pub fn absorb(&mut self) {
        if let Some(g) = self.ghost.take() {
            self.taken = Some(Risen { time: 0.0, ..g });
            self.deed = Some((Deed::Take, 0.0));
            self.hero.facing = if self.hero.x < foot(g.grave).0 { 1.0 } else { -1.0 };
        }
    }

    /// A ghost on its way in arrives whatever the hero does meanwhile.
    pub(super) fn welcome(&mut self, out: &mut Vec<Event>) {
        self.taken = self.taken.map(|g| Risen { time: g.time + DT, ..g });
        if let Some(g) = self.taken.filter(|g| g.time >= TAKE) {
            self.receive();
            out.push(Event::GhostTaken(g.power));
        }
    }

    pub(super) fn receive(&mut self) {
        if let Some(g) = self.taken.take() {
            self.hero.powers.give(g.power);
            self.empty.insert((self.room.clone(), g.grave.0, g.grave.1));
        }
    }
}
