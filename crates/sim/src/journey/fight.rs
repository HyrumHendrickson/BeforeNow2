//! Where creatures and the hero meet: who strikes whom, and what comes of it.

use super::{Deed, Event, Find, Journey};
use crate::foe::{meet, Act, Area, Blow, Breed, Foe, Sort};
use crate::{tune::*, Input};
use world::{Entity, Level};

impl Journey {
    /// Puts every creature of this room in its place. The great ones stay as
    /// they were left: awake, or beaten.
    pub(super) fn muster(&mut self, lv: &Level) {
        self.foes = Foe::all(lv);
        self.shots.clear();
        self.foes.retain(|f| !self.felled.contains(&(self.room.clone(), f.home.0, f.home.1)));
        for f in &mut self.foes {
            if self.roused.contains(&(self.room.clone(), f.home.0, f.home.1)) {
                f.wait();
            }
        }
    }

    /// Whether something placed in the level has got up and is no longer
    /// where it was put.
    pub fn astir(&self, e: &Entity) -> bool {
        self.foes.iter().any(|f| f.home == (e.x, e.y) && (f.act != Act::Still || f.breed == Breed::Scarecrow))
    }

    /// A great creature within earshot that music would wake.
    pub fn dreamer(&self, within: f32) -> Option<usize> {
        self.foes.iter().position(|f| f.breed.great() && f.act == Act::Still && self.beside(f.home, within))
    }

    /// The great creature being fought, if there is one.
    pub fn rival(&self) -> Option<&Foe> {
        let near = |f: &&Foe| (f.x - self.hero.x).abs() < TROLL_SIGHT + 80.0 && (f.y - self.hero.y).abs() < 260.0;
        self.foes.iter().filter(|f| f.breed.great() && f.act != Act::Still).find(near)
    }

    pub(super) fn rouse(&mut self, which: usize, out: &mut Vec<Event>) {
        let f = &mut self.foes[which];
        f.wake();
        self.roused.insert((self.room.clone(), f.home.0, f.home.1));
        self.quake = 1.0;
        out.push(Event::Roused);
    }

    /// In a creature's fist, where legs are of no use. Says whether they are.
    pub(super) fn gripped(&mut self, inp: Input, out: &mut Vec<Event>) -> bool {
        if self.doing(Deed::Gripped).is_none() {
            return false;
        }
        self.hero.carry(inp);
        let holder = self.foes.iter().find(|f| matches!(f.act, Act::Wind(Blow::Hurl) | Act::Strike(Blow::Hurl)));
        let at = holder.and_then(|f| Some((f.act, f.facing, f.hand()?)));
        let Some((act, way, (x, y))) = at else {
            self.deed = None;
            return false;
        };
        if act == Act::Wind(Blow::Hurl) {
            (self.hero.x, self.hero.y, self.hero.facing) = (x, y + 14.0, way);
            return true;
        }
        self.deed = None;
        self.hero.knock(way * HURLED_X, HURLED_Y, 9.0);
        self.harm(out, Event::Struck);
        true
    }

    pub(super) fn fight(&mut self, lv: &Level, out: &mut Vec<Event>) {
        self.quake = (self.quake - DT * 2.2).max(0.0);
        for i in 0..self.foes.len() {
            let was = self.foes[i].act;
            self.foes[i].step(&self.hero, &mut self.shots);
            if self.foes[i].act == Act::Strike(Blow::Smash) && was != self.foes[i].act {
                self.quake = 0.8;
            }
            self.settle_score(i, out);
        }
        self.shots.retain_mut(|s| s.step(lv));
        self.strike_back();
        if !self.taken_up() {
            self.meet_blows(out);
        }
    }

    /// Down a well, in a fist, or not over the last blow yet.
    fn taken_up(&self) -> bool {
        let away = matches!(self.deed, Some((Deed::Sink(_) | Deed::Climb(_) | Deed::Pour(_) | Deed::Gripped, _)));
        away || self.hero.hurt < DAZE || self.hearts <= 0
    }

    fn hero_area(&self) -> Area {
        let h = &self.hero;
        (h.x - HALF_W, h.y - HEIGHT, h.x + HALF_W, h.y)
    }

    fn meet_blows(&mut self, out: &mut Vec<Event>) {
        let me = self.hero_area();
        let blows = self.foes.iter().position(|f| !f.landed && f.blow().is_some_and(|b| meet(b, me)));
        if let Some(i) = blows {
            let f = &mut self.foes[i];
            f.landed = true;
            if f.act == Act::Strike(Blow::Grab) {
                // A shield is no help against an open hand.
                f.grip();
                (self.deed, self.flame) = (Some((Deed::Gripped, 0.0)), false);
                return out.push(Event::Seized);
            }
            let from = (f.x, self.hero.y - HEIGHT / 2.0);
            return self.struck(from, out);
        }
        let shot = self.shots.iter().position(|s| s.area().is_some_and(|a| meet(a, me)));
        if let Some(i) = shot {
            let from = (self.shots[i].x, self.shots[i].y.min(self.hero.y - 2.0));
            self.shots[i].shatter();
            self.struck(from, out);
        }
    }

    /// Thrown back by a blow, unless a shield is in its way.
    fn struck(&mut self, from: (f32, f32), out: &mut Vec<Event>) {
        if self.hero.stops(from) {
            self.hero.parried = 0.0;
            return;
        }
        let way = if self.hero.x < from.0 { -1.0 } else { 1.0 };
        self.hero.knock(way * KNOCK_X, KNOCK_Y, REEL);
        self.harm(out, Event::Struck);
    }

    /// The sword and the boomerang, against creatures and what they throw.
    fn strike_back(&mut self) {
        let (h, way) = (&self.hero, self.hero.facing);
        let cutting = self.doing(Deed::Swing).is_some_and(|t| CUT.contains(&t));
        let (a, b) = (h.x - 4.0 * way, h.x + BLADE * way);
        let blade = cutting.then_some((a.min(b), h.y - 46.0, a.max(b), h.y));
        let thrown = self.boomerang.as_ref().map(|b| (b.x - 8.0, b.y - 8.0, b.x + 8.0, b.y + 8.0));
        // Long enough that one swing, or one pass, counts once.
        let again = |f: &Foe, wait: f32| f.struck > wait && f.rang > wait;
        let from = h.x;
        let asleep = |f: &Foe| f.breed.great() && matches!(f.act, Act::Still | Act::Waking);
        for f in self.foes.iter_mut().filter(|f| f.act != Act::Beaten && !asleep(f)) {
            let hit = blade.is_some_and(|b| meet(b, f.body()) && again(f, 0.22))
                || thrown.is_some_and(|b| meet(b, f.body()) && again(f, 0.5));
            if hit {
                f.hit(from);
            }
        }
        for s in &mut self.shots {
            let cut = s.area().is_some_and(|a| blade.is_some_and(|b| meet(a, b)));
            if cut && s.sort == Sort::Boulder {
                s.shatter();
            }
        }
    }

    /// Once a great creature has fallen, it leaves a life behind.
    fn settle_score(&mut self, i: usize, out: &mut Vec<Event>) {
        let f = &self.foes[i];
        if f.act != Act::Beaten || !f.breed.great() || f.time < TROLL_FALL {
            return;
        }
        if self.felled.insert((self.room.clone(), f.home.0, f.home.1)) {
            self.gain(Find::Life, out);
        }
    }
}
