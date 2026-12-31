//! Incantations: learned from the great, kept ready in slots, and cast.

use super::{Deed, Event, Journey};
use crate::{tune::*, Fireball};
use world::{Item, Power, Spell};

impl Journey {
    /// How many incantations can be kept ready at once.
    pub fn slots(&self) -> usize {
        if self.hero.powers.has(Power::Chant) {
            2
        } else {
            1
        }
    }

    /// Makes one ready. What was first moves to the second slot, if there is
    /// one, just as with what is held.
    pub fn ready(&mut self, spell: Spell) {
        if self.known.has(spell) && self.chant[0] != Some(spell) {
            self.chant = [Some(spell), self.chant[0].filter(|_| self.slots() > 1)];
        }
    }

    pub(super) fn learn(&mut self, spell: Spell) -> bool {
        let new = !self.known.has(spell);
        self.known.give(spell);
        let slots = self.slots();
        if let Some(slot) = self.chant[..slots].iter_mut().find(|s| s.is_none()).filter(|_| new) {
            *slot = Some(spell);
        }
        new
    }

    /// Whether it could be said just now.
    pub fn able(&self, spell: Spell) -> bool {
        let candle = self.holds(Item::Candle);
        match spell {
            Spell::Fireball => candle && self.flame,
            // The last heart is not theirs to give.
            Spell::Heartfire => candle && !self.flame && self.hearts > 1,
            Spell::Ripening => self.holds(Item::Sword),
        }
    }

    pub(super) fn cast(&mut self, spell: Spell, out: &mut Vec<Event>) {
        if self.deed.is_some() || self.hero.wet || self.hero.dashing > 0.0 {
            return;
        }
        // Ripening is never said. It works for as long as it is kept in mind.
        if !self.able(spell) || spell == Spell::Ripening {
            return out.push(Event::Unable(spell));
        }
        match spell {
            Spell::Fireball => {
                self.flame = false;
                self.fireballs.push(Fireball::cast(self.hero.x, self.hero.y - 20.0, self.hero.facing));
            }
            Spell::Heartfire => {
                (self.flame, self.hearts) = (true, self.hearts - 1);
                out.push(Event::CandleLit);
            }
            Spell::Ripening => return,
        }
        self.deed = Some((Deed::Cast(spell), 0.0));
    }

    /// Each cut brings the next lost heart on by half a berry. What has ripened
    /// is kept, whatever else is lost meanwhile.
    pub(super) fn ripen(&mut self, cuts: i32) {
        self.greened += DT;
        if cuts == 0 || self.hearts >= self.life || !self.chant.contains(&Some(Spell::Ripening)) {
            return;
        }
        self.greened = 0.0;
        self.grow(cuts as f32);
    }

    /// The relic mends one heart after another, for as long as it is held.
    pub(super) fn mend(&mut self) {
        if self.holds(Item::Relic) {
            self.grow(RIPE * DT / GRACE);
        }
    }

    /// Whatever heals over time does it here, so that every kind adds to the
    /// same berries.
    fn grow(&mut self, by: f32) {
        if self.hearts < self.life {
            self.sap += by;
        }
        if self.sap >= RIPE {
            (self.sap, self.hearts) = (self.sap - RIPE, self.hearts + 1);
        }
        if self.hearts >= self.life {
            self.sap = 0.0;
        }
    }
}
