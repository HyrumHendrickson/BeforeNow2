//! What is found, what is held, and the boomerang when it is neither.

use super::{foot, Boomerang, Deed, Event, Find, Journey, Stands};
use crate::tune::*;
use world::{Entity, Item, Level, Power};

impl Journey {
    /// How many things can be held at once.
    pub fn hands(&self) -> usize {
        if self.hero.powers.has(Power::Carry) {
            2
        } else {
            1
        }
    }

    pub fn holds(&self, item: Item) -> bool {
        self.held.contains(&Some(item))
    }

    /// Takes something out of the pack. What was in the hand moves to the
    /// other, if there is one, and what no longer fits goes back. A candle put
    /// away goes out.
    pub fn take(&mut self, item: Item) {
        if !self.pack.has(item) || self.held[0] == Some(item) {
            return;
        }
        self.held = [Some(item), self.held[0].filter(|_| self.hands() > 1)];
        self.flame &= self.holds(Item::Candle);
    }

    /// What is left to be seen of an item or a grave. Each kind is found only
    /// once; whatever stands elsewhere of the same kind gives way to a life.
    pub fn stands(&self, e: &Entity) -> Stands {
        let had = e.item().is_some_and(|i| self.pack.has(i)) || e.ghost().is_some_and(|p| self.hero.powers.has(p));
        let here = (self.room.clone(), e.x, e.y);
        match had {
            false => Stands::Itself,
            _ if self.bare.contains(&here) => Stands::Nothing,
            _ if self.empty.contains(&here) => Stands::Itself,
            _ => Stands::Life,
        }
    }

    /// Finds are picked up by walking into them, or by the boomerang.
    pub(super) fn pick_up(&mut self, lv: &Level, out: &mut Vec<Event>) {
        self.find = self.find.map(|(i, t)| (i, t + DT)).filter(|&(_, t)| t < SHOW);
        // Once they stand still, they hold it up for a proper look.
        let still = self.hero.grounded && self.hero.vx == 0.0 && self.deed.is_none() && !self.hero.guard;
        if still && self.find.is_some_and(|(_, t)| t < SHOW * 0.6) {
            self.deed = Some((Deed::Show, 0.0));
        }
        let hero = (self.hero.x, self.hero.y - 14.0, 13.0, 20.0);
        let thrown = self.boomerang.as_ref().map(|b| (b.x, b.y, 11.0, 14.0));
        let touched = |e: &&Entity| {
            let (x, y) = foot((e.x, e.y));
            [Some(hero), thrown]
                .into_iter()
                .flatten()
                .any(|(hx, hy, w, h)| (hx - x).abs() < w && (hy - (y - 12.0)).abs() < h)
        };
        let find = |e: &Entity| match self.stands(e) {
            Stands::Itself => e.item().map(Find::Item),
            Stands::Life => Some(Find::Life),
            Stands::Nothing => None,
        };
        let found = lv.entities.iter().filter(touched).find_map(|e| Some(((e.x, e.y), find(e)?)));
        let Some(((x, y), find)) = found else { return };
        self.bare.insert((self.room.clone(), x, y));
        self.gain(find, out);
    }

    pub(super) fn gain(&mut self, find: Find, out: &mut Vec<Event>) {
        match find {
            Find::Item(item) => self.keep(item),
            Find::Life => {
                self.life += 1;
                self.hearts = self.life;
            }
        }
        self.find = Some((find, 0.0));
        out.push(Event::Found(find));
    }

    /// Into an empty hand if there is one; otherwise it waits in the pack.
    fn keep(&mut self, item: Item) {
        self.pack.give(item);
        let hands = self.hands();
        if let Some(hand) = self.held[..hands].iter_mut().find(|h| h.is_none()) {
            *hand = Some(item);
        }
    }

    pub(super) fn throw(&mut self) {
        let (x, y) = self.palm();
        self.boomerang = Some(Boomerang::thrown(x, y, self.hero.facing));
    }

    fn palm(&self) -> (f32, f32) {
        (self.hero.x, self.hero.y - 18.0)
    }

    pub(super) fn fly(&mut self, lv: &Level) {
        let palm = self.palm();
        if self.boomerang.as_mut().is_some_and(|b| b.step(lv, palm)) {
            self.boomerang = None;
        }
    }
}
