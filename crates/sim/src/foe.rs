//! Creatures that mean harm. Whatever one does to the hero is a `Blow`, and
//! every blow goes the same way: a wind-up that can be read, the blow itself,
//! and then a moment in which the creature is spent and open to an answer.
//! What tells one breed from another is when it chooses which blow.

use crate::{tune::*, Hero};
use world::{Entity, Level, TILE};

mod breed;
pub mod elder;
pub mod leviathan;
mod scarecrow;
mod shot;
pub mod troll;

pub use breed::Breed;
pub use scarecrow::{ALOFT, HOP};
pub use shot::{Shot, Sort, SHARDS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blow {
    /// A swing of the arm.
    Swipe,
    /// Both fists into the ground, which answers with a ripple either way.
    Smash,
    /// An open hand. Whoever it closes on is next to be hurled.
    Grab,
    Hurl,
    /// A boulder, thrown.
    Rock,
    /// An arm brought down along the ground.
    Lash,
    /// Pulled under, held there, and let go.
    Drown,
    Bite,
    /// Fire, drawn along the ground towards itself.
    Breath,
    /// Spikes out of the earth, under whoever stands on it.
    Roots,
    /// A crown shaken until something falls out.
    Shed,
    /// A bough brought down, and dragged in along the ground.
    Rake,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Not yet a creature, as far as anyone can tell.
    Still,
    Waking,
    Ready,
    Walk,
    Wind(Blow),
    Strike(Blow),
    Spent(Blow),
    /// Knocked back.
    Reel,
    Beaten,
}

pub(crate) fn ease(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    a + (b - a) * t * t * (3.0 - 2.0 * t)
}

/// A box in the level: left, top, right, bottom.
pub type Area = (f32, f32, f32, f32);

pub fn meet(a: Area, b: Area) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

#[derive(Clone, Debug)]
pub struct Foe {
    pub breed: Breed,
    /// The middle of its feet.
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub act: Act,
    /// Seconds into that act.
    pub time: f32,
    pub health: i32,
    /// Seconds since something hurt it, and since something only rang on it.
    pub struck: f32,
    pub rang: f32,
    /// Where the end of an arm is, or a head on a long neck.
    pub tip: (f32, f32),
    /// Seconds since it was put here.
    pub life: f32,
    /// Where its blow is meant to land.
    aim: f32,
    /// The cell it was placed in.
    pub home: (i32, i32),
    /// Whether this blow has already landed.
    pub(crate) landed: bool,
    /// Struck once, it no longer minds being looked at.
    roused: bool,
    /// How many blows it has begun, which is how it varies them.
    turns: u32,
    /// The level ground it keeps to.
    span: (f32, f32),
    /// For a limb: how long its blows take, as a share of the usual.
    pace: f32,
}

impl Foe {
    /// Every creature placed in a level, each where it was put.
    pub fn all(lv: &Level) -> Vec<Foe> {
        let mut all = vec![];
        for (e, breed) in lv.entities.iter().filter_map(|e| Some((e, Breed::of(e.kind)?))) {
            all.push(Foe::new(lv, e, breed));
            if breed == Breed::Leviathan {
                all.extend(leviathan::ARMS.map(|dx| {
                    let mut arm = Foe::new(lv, e, Breed::Tentacle);
                    arm.x += dx;
                    arm.surface();
                    arm
                }));
            }
            if breed == Breed::Elder {
                all.extend([-1.0, 1.0].map(|way| {
                    let mut bough = Foe::new(lv, e, Breed::Bough);
                    bough.facing = way;
                    bough.tip = (bough.x + way * 96.0, bough.y - 130.0);
                    bough
                }));
            }
        }
        all
    }

    fn new(lv: &Level, e: &Entity, breed: Breed) -> Foe {
        let (half, tall, range) = breed.build();
        let row = e.y;
        let open = |x: i32| lv.contains(x, row) && lv.floor(x, row + 1) && (0..tall).all(|k| !lv.solid(x, row - k));
        let walk = |way: i32| (1..=range).take_while(|d| open(e.x + way * d)).last().unwrap_or(0) * TILE;
        let x = (e.x * TILE + TILE / 2) as f32;
        let y = ((row + 1) * TILE) as f32;
        let mut foe = Foe {
            breed,
            x,
            y,
            tip: (x, y),
            life: 0.0,
            aim: x,
            facing: if breed == Breed::Scarecrow { -1.0 } else { 1.0 },
            act: Act::Still,
            time: 0.0,
            health: breed.health(),
            struck: 9.0,
            rang: 9.0,
            home: (e.x, e.y),
            landed: false,
            roused: false,
            turns: 0,
            pace: 1.0,
            span: ((x - walk(-1) as f32 + half).min(x), (x + walk(1) as f32 - half).max(x)),
        };
        foe.surface();
        foe
    }

    pub fn step(&mut self, hero: &Hero, shots: &mut Vec<Shot>) {
        self.time += DT;
        self.life += DT;
        self.struck += DT;
        self.rang += DT;
        match self.breed {
            Breed::Scarecrow => self.haunt(hero),
            Breed::Troll => self.rage(hero, shots),
            Breed::Leviathan => self.loom(hero, shots),
            Breed::Tentacle => self.writhe(hero),
            Breed::Elder => self.brood(hero, shots),
            Breed::Bough => self.reach_up(),
        }
    }

    pub(crate) fn begin(&mut self, act: Act) {
        (self.act, self.time) = (act, 0.0);
        if let Act::Wind(_) = act {
            (self.landed, self.turns) = (false, self.turns + 1);
        }
    }

    fn turn_to(&mut self, x: f32) {
        if (x - self.x).abs() > 4.0 {
            self.facing = (x - self.x).signum();
        }
    }

    /// Moves along its ground, and says whether there was any left.
    fn shift(&mut self, by: f32) -> bool {
        let to = (self.x + by).clamp(self.span.0, self.span.1);
        let moved = (to - self.x).abs() > 0.01;
        self.x = to;
        moved
    }

    /// The parts of it that can be struck.
    pub fn body(&self) -> Vec<Area> {
        let round = |(x, y): (f32, f32), w: f32, h: f32| (x - w, y - h, x + w, y + h);
        let (x, y) = (self.x, self.y);
        match self.breed {
            Breed::Troll => vec![(x - 36.0, y - 124.0, x + 36.0, y)],
            Breed::Scarecrow => vec![(x - 11.0, y - 62.0, x + 11.0, y)],
            Breed::Elder => vec![(x - 34.0, y - 100.0, x + 34.0, y)],
            Breed::Bough => vec![],
            Breed::Leviathan => vec![round(self.tip, 40.0, 34.0)],
            // What stands out of the water, and what lies along the ground.
            Breed::Tentacle => {
                let (a, b) = (x.min(self.tip.0), x.max(self.tip.0));
                let low = self.tip.1 > y - 40.0 && self.tip.1 < y + 8.0;
                let mut all = vec![(x - 15.0, self.tip.1.max(y - 70.0).min(y), x + 15.0, y)];
                all.extend(low.then_some((a, y - 30.0, b, y)));
                all
            }
        }
    }

    /// Where its blow lands at this moment, if it does.
    pub fn blow(&self) -> Option<Area> {
        let Act::Strike(blow) = self.act else { return None };
        let (near, far, high, low) = match blow {
            Blow::Swipe => (0.0, 38.0, 46.0, 4.0),
            Blow::Smash => (18.0, 100.0, 46.0, 0.0),
            Blow::Grab => {
                let (x, y) = self.hand()?;
                return Some((x - 17.0, y - 17.0, x + 17.0, y + 17.0));
            }
            Blow::Lash if self.share() > 0.45 => (10.0, 138.0, 24.0, 0.0),
            Blow::Bite => {
                let (x, y) = self.tip;
                return Some((x - 36.0, y - 24.0, x + 36.0, y + 30.0));
            }
            Blow::Rake if self.breed == Breed::Bough && self.share() > 0.16 => {
                return Some((self.tip.0 - 20.0, self.y - 32.0, self.tip.0 + 20.0, self.y));
            }
            Blow::Roots | Blow::Shed | Blow::Rake => return None,
            Blow::Hurl | Blow::Rock | Blow::Lash | Blow::Drown | Blow::Breath => return None,
        };
        let (a, b) = (self.x + near * self.facing, self.x + far * self.facing);
        Some((a.min(b), self.y - high, a.max(b), self.y - low))
    }

    /// Is hit by someone at `from`, for `much`. It may only ring on it,
    /// unless it is the kind of blow that goes `through`.
    pub(crate) fn hit(&mut self, from: f32, much: i32, through: bool) {
        // Nothing gets at the head while it has an arm to put in the way.
        if !(self.open() || through && self.breed == Breed::Troll) {
            self.rang = 0.0;
            return;
        }
        // Old wood burns well.
        self.health -= if through && self.breed == Breed::Elder { much * 2 } else { much };
        self.struck = 0.0;
        if self.breed == Breed::Scarecrow {
            self.roused = true;
        }
        if self.health <= 0 {
            self.begin(Act::Beaten);
        } else if self.breed == Breed::Scarecrow {
            self.turn_to(from);
            self.begin(Act::Reel);
        }
    }

    /// Whether a hit would do it harm just now.
    pub fn open(&self) -> bool {
        match self.breed {
            Breed::Scarecrow => self.act != Act::Beaten,
            Breed::Troll => matches!(self.act, Act::Spent(_)),
            Breed::Bough => false,
            Breed::Tentacle | Breed::Elder => !matches!(self.act, Act::Still | Act::Waking | Act::Beaten),
            Breed::Leviathan => self.roused && !matches!(self.act, Act::Waking | Act::Beaten),
        }
    }

    /// Whether it can be met with at all: neither asleep nor beaten.
    pub(crate) fn about(&self) -> bool {
        self.act != Act::Beaten
            && self.breed != Breed::Bough
            && (self.breed == Breed::Scarecrow || !matches!(self.act, Act::Still | Act::Waking))
    }

    pub fn whole(&self) -> f32 {
        self.health.max(0) as f32 / self.breed.health() as f32
    }

    #[cfg(test)]
    pub(crate) fn set_turns(&mut self, n: u32) {
        self.turns = n;
    }

    /// Begins to wake, whatever it was before.
    pub(crate) fn wake(&mut self) {
        self.begin(Act::Waking);
    }

    /// Awake already, and waiting.
    pub(crate) fn wait(&mut self) {
        self.begin(Act::Ready);
    }
}
