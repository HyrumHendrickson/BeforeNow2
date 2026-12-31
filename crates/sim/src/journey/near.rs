//! What is close enough to reach out to, and what comes of doing so.

use super::{foot, Deed, Event, Journey};
use crate::tune::*;
use world::{Item, Kind, Level};

/// What the hero could do here, if they reached out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Near {
    /// A dead fire, and nothing to light it with.
    Ashes,
    /// A dead fire, and a lit candle.
    Kindling,
    /// A lit fire, and a candle that has gone out.
    Flame,
    /// A lit fire to rest at.
    Fire,
    Ghost,
    /// A door that is locked, the same with the key in hand, and an open one.
    Shut,
    Lock,
    Door,
}

impl Journey {
    pub(super) fn beside(&self, cell: (i32, i32), within: f32) -> bool {
        let (x, y) = foot(cell);
        (self.hero.x - x).abs() < within && (self.hero.y - y).abs() < 40.0
    }

    pub fn near(&self, lv: &Level) -> Option<Near> {
        if self.ghost.is_some_and(|g| g.time > RISE && self.beside(g.grave, EARSHOT)) {
            return Some(Near::Ghost);
        }
        if let Some(e) = self.door(lv) {
            return Some(self.at_door(e));
        }
        let candle = self.holds(Item::Candle);
        let fire = lv.find(Kind::Campfire)?;
        self.beside(fire, 34.0).then_some(match (self.fire_burns(), candle, self.flame) {
            (true, true, false) => Near::Flame,
            (true, _, _) => Near::Fire,
            (false, true, true) => Near::Kindling,
            (false, _, _) => Near::Ashes,
        })
    }

    pub(super) fn reach_out(&mut self, lv: &Level, out: &mut Vec<Event>) {
        match self.near(lv) {
            Some(Near::Ghost) => out.push(Event::Speak),
            Some(Near::Flame) => {
                self.flame = true;
                self.stoop(lv, Deed::Catch);
                out.push(Event::CandleLit);
            }
            Some(Near::Kindling) => {
                self.lit.insert(self.room.clone());
                self.stoop(lv, Deed::Kindle);
                out.push(Event::FireLit);
            }
            Some(Near::Fire) if self.hero.grounded => self.deed = Some((Deed::Sit, 0.0)),
            Some(Near::Lock | Near::Door) => self.go_in(lv, out),
            Some(Near::Fire | Near::Ashes | Near::Shut) | None => {}
        }
    }

    fn stoop(&mut self, lv: &Level, deed: Deed) {
        if let Some((x, _)) = lv.find(Kind::Campfire).map(foot).filter(|_| self.hero.grounded) {
            self.hero.facing = if self.hero.x < x { 1.0 } else { -1.0 };
            self.deed = Some((deed, 0.0));
        }
    }
}
