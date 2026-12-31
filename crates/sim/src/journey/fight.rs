//! Where creatures and the hero meet: who strikes whom, and what comes of it.

use super::{Deed, Event, Find, Journey};
use crate::foe::{elder, leviathan::conduct, meet, Act, Area, Blow, Breed, Foe, Sort};
use crate::{tune::*, Input};
use world::{Entity, Kind, Level};

impl Journey {
    /// Puts every creature of this room back in its place, whole again. The
    /// great ones that were beaten stay beaten, and those once woken wait.
    pub(super) fn muster(&mut self, lv: &Level) {
        self.foes = Foe::all(lv);
        self.shots.clear();
        self.foes.retain(|f| !self.felled.contains(&(self.room.clone(), f.home.0, f.home.1)));
        for f in &mut self.foes {
            if self.roused.contains(&(self.room.clone(), f.home.0, f.home.1)) {
                f.wait();
            }
        }
        // Whoever beat one before it had anything to teach has learned it since.
        for (e, breed) in lv.entities.iter().filter_map(|e| Some((e, Breed::of(e.kind)?))) {
            if let Some(spell) = breed.teaches().filter(|_| self.felled.contains(&(self.room.clone(), e.x, e.y))) {
                self.learn(spell);
            }
        }
        self.hero.hushed =
            lv.find(Kind::Leviathan).is_some_and(|(x, y)| self.felled.contains(&(self.room.clone(), x, y)));
    }

    /// Whether something placed in the level has got up and is no longer
    /// where it was put.
    pub fn astir(&self, e: &Entity) -> bool {
        self.foes.iter().any(|f| f.home == (e.x, e.y) && (f.act != Act::Still || !f.breed.stands()))
    }

    /// Whether what was placed here has been beaten for good.
    pub fn beaten(&self, e: &Entity) -> bool {
        self.felled.contains(&(self.room.clone(), e.x, e.y))
    }

    /// A great creature within earshot that music would wake.
    pub fn dreamer(&self, within: f32) -> Option<usize> {
        let hears = |f: &Foe| self.beside(f.home, within * f.breed.earshot() / EARSHOT);
        self.foes.iter().position(|f| f.breed.great() && f.act == Act::Still && hears(f))
    }

    /// The great creature being fought, if there is one, and how much of it is
    /// left, arms and all.
    pub fn rival(&self) -> Option<(Breed, f32)> {
        let near = |f: &&Foe| (f.x - self.hero.x).abs() < TROLL_SIGHT + 80.0 && (f.y - self.hero.y).abs() < 260.0;
        let f = self.foes.iter().filter(|f| f.breed.great() && f.act != Act::Still).find(near)?;
        let all = self.foes.iter().filter(|o| o.home == f.home);
        let (left, most) = all.fold((0, 0), |(l, m), o| (l + o.health.max(0), m + o.breed.health()));
        Some((f.breed, left as f32 / most as f32))
    }

    pub(super) fn rouse(&mut self, which: usize, out: &mut Vec<Event>) {
        let home = self.foes[which].home;
        self.foes.iter_mut().filter(|f| f.home == home).for_each(Foe::wake);
        self.roused.insert((self.room.clone(), home.0, home.1));
        self.quake = 1.0;
        out.push(Event::Roused(self.foes[which].breed));
    }

    /// In a creature's grasp, where legs are of no use. Says whether they are.
    pub(super) fn gripped(&mut self, lv: &Level, inp: Input, out: &mut Vec<Event>) -> bool {
        let Some(t) = self.doing(Deed::Gripped) else { return false };
        self.hero.carry(lv, inp);
        let holding = |b: Blow| matches!(b, Blow::Hurl | Blow::Drown);
        let holds = |f: &&Foe| matches!(f.act, Act::Wind(b) | Act::Strike(b) if holding(b));
        let holder = self.foes.iter().find(holds).and_then(|f| Some((f.act, f.facing, f.x, f.y, f.hand()?)));
        let Some((act, way, base, ground, (x, y))) = holder else {
            self.deed = None;
            return false;
        };
        self.deed = Some((Deed::Gripped, t + DT));
        if let Act::Wind(blow) = act {
            (self.hero.x, self.hero.y, self.hero.facing) = (x, y + 14.0, way);
            if blow == Blow::Drown && t < SMOTHERED && t + DT >= SMOTHERED {
                self.harm(out, Event::Smothered);
                self.deed = (self.hearts > 0).then_some((Deed::Gripped, t + DT));
            }
            return true;
        }
        self.deed = None;
        if act == Act::Strike(Blow::Drown) {
            // Let go, they come up through the surface, and over it.
            (self.hero.x, self.hero.y) = (base, ground - 1.0);
            self.hero.knock(way * 70.0, SPAT_Y, 0.2);
            return true;
        }
        self.hero.knock(way * HURLED_X, HURLED_Y, 9.0);
        self.harm(out, Event::Struck);
        true
    }

    pub(super) fn fight(&mut self, lv: &Level, out: &mut Vec<Event>) {
        self.quake = (self.quake - DT * 2.2).max(0.0);
        conduct(&mut self.foes, &self.hero);
        elder::conduct(&mut self.foes);
        for i in 0..self.foes.len() {
            let was = self.foes[i].act;
            self.foes[i].step(&self.hero, &mut self.shots);
            if was != self.foes[i].act {
                let shock = match self.foes[i].act {
                    Act::Strike(Blow::Smash) => 0.8,
                    Act::Spent(Blow::Lash) | Act::Strike(Blow::Roots | Blow::Shed) => 0.55,
                    Act::Waking | Act::Spent(Blow::Bite) => 0.7,
                    _ => 0.0,
                };
                self.quake = self.quake.max(shock);
            }
            self.settle_score(i, lv, out);
        }
        self.shots.retain_mut(|s| s.step(lv));
        self.strike_back();
        self.burn(lv);
        if !self.taken_up() {
            self.meet_blows(out);
        }
    }

    /// Down a well, in a fist, or not over the last blow yet.
    fn taken_up(&self) -> bool {
        let away = matches!(
            self.deed,
            Some((Deed::Sink(_) | Deed::Climb(_) | Deed::Pour(_) | Deed::Enter(_) | Deed::Gripped, _))
        );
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
            // A root is not stopped by whoever it catches.
            if self.shots[i].sort != Sort::Root {
                self.shots[i].shatter();
            }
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
        let mut cuts = 0;
        for f in self.foes.iter_mut().filter(|f| f.about()) {
            let met = |b: Area| f.body().into_iter().any(|a| meet(a, b));
            let cut = blade.is_some_and(met) && again(f, 0.22);
            if cut || thrown.is_some_and(met) && again(f, 0.5) {
                f.hit(from, 1, false);
                cuts += i32::from(cut && f.struck == 0.0);
            }
        }
        self.ripen(cuts);
        for s in &mut self.shots {
            let cut = s.area().is_some_and(|a| blade.is_some_and(|b| meet(a, b)));
            if cut && matches!(s.sort, Sort::Boulder | Sort::Acorn) {
                s.shatter();
            }
        }
    }

    /// Fireballs on their way, and what they come to.
    fn burn(&mut self, lv: &Level) {
        let mut balls = std::mem::take(&mut self.fireballs);
        for ball in &mut balls {
            let bodies: Vec<Area> = self.foes.iter().filter(|f| f.about()).flat_map(Foe::body).collect();
            if !ball.step(lv, &bodies) {
                continue;
            }
            self.quake = self.quake.max(0.6);
            let near = |a: Area| meet(a, ball.blast());
            for f in self.foes.iter_mut().filter(|f| f.about() && f.body().into_iter().any(near)) {
                f.hit(ball.x, FIREBALL_CUTS, true);
            }
            self.shots.iter_mut().filter(|s| s.area().is_some_and(near)).for_each(|s| s.shatter());
        }
        balls.retain(|b| !b.gone());
        self.fireballs = balls;
    }

    /// Once a great creature has fallen, it leaves a life behind, and what it
    /// knew.
    fn settle_score(&mut self, i: usize, lv: &Level, out: &mut Vec<Event>) {
        let f = &self.foes[i];
        if f.act != Act::Beaten || !f.breed.great() || f.time < TROLL_FALL {
            return;
        }
        let (breed, home) = (f.breed, f.home);
        if self.felled.insert((self.room.clone(), home.0, home.1)) {
            self.gain(Find::Life, out);
            if let Some(spell) = breed.teaches().filter(|&s| self.learn(s)) {
                out.push(Event::Learned(spell));
            }
            self.hero.hushed |= lv.find(Kind::Leviathan) == Some(home);
        }
    }
}
