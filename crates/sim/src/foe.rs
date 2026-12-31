//! Creatures that mean harm. Whatever one does to the hero is a `Blow`, and
//! every blow goes the same way: a wind-up that can be read, the blow itself,
//! and then a moment in which the creature is spent and open to an answer.
//! What tells one breed from another is when it chooses which blow.

use crate::{tune::*, Hero};
use world::{Entity, Kind, Level, TILE};

mod scarecrow;
mod shot;
pub mod troll;

pub use scarecrow::{ALOFT, HOP};
pub use shot::{Shot, Sort, SHARDS};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breed {
    Scarecrow,
    Troll,
}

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
}

impl Foe {
    /// Every creature placed in a level, each where it was put.
    pub fn all(lv: &Level) -> Vec<Foe> {
        lv.entities.iter().filter_map(|e| Some(Foe::new(lv, e, Breed::of(e.kind)?))).collect()
    }

    fn new(lv: &Level, e: &Entity, breed: Breed) -> Foe {
        let (half, tall, range) = breed.build();
        let row = e.y;
        let open = |x: i32| lv.contains(x, row) && lv.floor(x, row + 1) && (0..tall).all(|k| !lv.solid(x, row - k));
        let walk = |way: i32| (1..=range).take_while(|d| open(e.x + way * d)).last().unwrap_or(0) * TILE;
        let x = (e.x * TILE + TILE / 2) as f32;
        Foe {
            breed,
            x,
            y: ((row + 1) * TILE) as f32,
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
            span: ((x - walk(-1) as f32 + half).min(x), (x + walk(1) as f32 - half).max(x)),
        }
    }

    pub fn step(&mut self, hero: &Hero, shots: &mut Vec<Shot>) {
        self.time += DT;
        self.struck += DT;
        self.rang += DT;
        match self.breed {
            Breed::Scarecrow => self.haunt(hero),
            Breed::Troll => self.rage(hero, shots),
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

    /// The part of it that can be struck.
    pub fn body(&self) -> Area {
        let (w, h) = if self.breed == Breed::Troll { (36.0, 124.0) } else { (11.0, 62.0) };
        (self.x - w, self.y - h, self.x + w, self.y)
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
            Blow::Hurl | Blow::Rock => return None,
        };
        let (a, b) = (self.x + near * self.facing, self.x + far * self.facing);
        Some((a.min(b), self.y - high, a.max(b), self.y - low))
    }

    /// Is hit by someone at `from`. It may only ring on it.
    pub(crate) fn hit(&mut self, from: f32) {
        if self.breed == Breed::Troll && !self.open() {
            self.rang = 0.0;
            return;
        }
        self.health -= 1;
        self.struck = 0.0;
        self.roused = true;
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
        }
    }

    pub fn whole(&self) -> f32 {
        self.health.max(0) as f32 / self.breed.health() as f32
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

impl Breed {
    pub fn of(kind: Kind) -> Option<Breed> {
        match kind {
            Kind::Scarecrow => Some(Breed::Scarecrow),
            Kind::Troll => Some(Breed::Troll),
            _ => None,
        }
    }

    /// One of a kind: it is woken once, and once beaten stays beaten.
    pub fn great(self) -> bool {
        self == Breed::Troll
    }

    fn health(self) -> i32 {
        match self {
            Breed::Scarecrow => CROW_HEALTH,
            Breed::Troll => TROLL_HEALTH,
        }
    }

    /// Half its width in pixels, its height in tiles, and how many tiles it
    /// will go from where it was placed.
    fn build(self) -> (f32, i32, i32) {
        match self {
            Breed::Scarecrow => (8.0, 3, 9),
            Breed::Troll => (24.0, 5, 40),
        }
    }
}
