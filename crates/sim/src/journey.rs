//! Everything a player carries from room to room: the item in hand, the
//! candle's flame, their hearts, the fires they have lit and the ghosts they
//! have taken in. The rules live here, with no screens and no keys, so that a
//! test can play the whole game.

use crate::{tune::*, Hero, Input, Wisp};
use std::collections::BTreeSet;
use world::{Kind, Level, Power, TILE};

/// Only one can be held at a time, and only a lit fire lets it be changed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Item {
    Pipes,
    Candle,
    Sword,
}

impl Item {
    pub const ALL: [Item; 3] = [Item::Pipes, Item::Candle, Item::Sword];

    pub fn from_name(s: &str) -> Option<Item> {
        Self::ALL.into_iter().find(|i| i.name() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            Item::Pipes => "pipes",
            Item::Candle => "candle",
            Item::Sword => "sword",
        }
    }
}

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
}

/// Something the screens should answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    /// Down a well, and out of sight.
    Well(char),
    /// Seated by a fire, and mended.
    Rest,
    /// While seated: time to look through what can be carried.
    Pack,
    Speak,
    Hurt,
    /// The last heart is gone.
    Fall,
    CandleLit,
    FireLit,
    GhostRises,
    /// The ghost has come all the way in, and brought this.
    GhostTaken(Power),
}

#[derive(Clone, Debug)]
pub struct Journey {
    pub hero: Hero,
    pub wisps: Vec<Wisp>,
    pub room: String,
    pub held: Item,
    pub flame: bool,
    pub hearts: i32,
    /// Rooms whose fire burns, and rooms whose ghost has been taken in.
    pub lit: BTreeSet<String>,
    pub freed: BTreeSet<String>,
    /// The room of the fire last rested at.
    pub rest: String,
    /// Seconds played.
    pub time: f64,
    /// Seconds since the ghost of this room began to rise.
    pub ghost: Option<f32>,
    /// What a ghost on its way into the hero brings, and for how long it has
    /// been coming.
    pub taken: Option<(Power, f32)>,
    /// What the hero is in the middle of, and seconds into it.
    pub deed: Option<(Deed, f32)>,
    /// Wells work again once the hero has stood on the ground outside.
    clear: bool,
    act: bool,
    talk: bool,
}

/// Centre and foot of a cell, in pixels.
fn foot((x, y): (i32, i32)) -> (f32, f32) {
    ((x * TILE + TILE / 2) as f32, ((y + 1) * TILE) as f32)
}

impl Journey {
    /// Sets out from a level's spawn. Its fire is the only one burning.
    pub fn begin(lv: &Level, room: &str) -> Journey {
        Journey {
            hero: Hero::spawn(lv),
            wisps: Wisp::all(lv),
            room: room.into(),
            held: Item::Sword,
            flame: false,
            hearts: HEARTS,
            lit: BTreeSet::from([room.to_string()]),
            freed: BTreeSet::new(),
            rest: room.into(),
            time: 0.0,
            ghost: None,
            taken: None,
            deed: None,
            clear: false,
            act: true,
            talk: true,
        }
    }

    pub fn fire_burns(&self) -> bool {
        self.lit.contains(&self.room)
    }

    pub fn step(&mut self, lv: &Level, inp: Input) -> Vec<Event> {
        let mut out = vec![];
        self.time += f64::from(DT);
        let (falls, from) = (self.hero.falls, self.hero.y);
        let below = self.in_water(lv, &mut out);
        if !below {
            let legs = self.carry_on(lv, inp, &mut out);
            self.hero.step(lv, legs);
        }
        let at = (self.hero.x, self.hero.y);
        self.wisps.iter_mut().for_each(|w| w.step(at, self.hero.clock));
        if self.hero.falls != falls {
            self.harm(&mut out);
        }
        self.ghost = self.ghost.map(|t| t + DT);
        self.welcome(&mut out);
        if inp.talk && !self.talk && !below && self.doing(Deed::Sit).is_none() {
            self.reach_out(lv, &mut out);
        }
        (self.act, self.talk) = (inp.act, inp.talk);
        if !below {
            self.wells(lv, from);
        }
        out
    }

    fn harm(&mut self, out: &mut Vec<Event>) {
        self.hearts -= 1;
        self.flame = false;
        self.deed = None;
        out.push(if self.hearts > 0 { Event::Hurt } else { Event::Fall });
    }

    fn close(&self, lv: &Level, kind: Kind, within: f32) -> bool {
        lv.find(kind).map(foot).is_some_and(|(x, y)| (self.hero.x - x).abs() < within && (self.hero.y - y).abs() < 40.0)
    }

    pub fn near(&self, lv: &Level) -> Option<Near> {
        if self.ghost.is_some_and(|t| t > RISE) && self.close(lv, Kind::Grave, EARSHOT) {
            return Some(Near::Ghost);
        }
        let candle = self.held == Item::Candle;
        self.close(lv, Kind::Campfire, 34.0).then_some(match (self.fire_burns(), candle, self.flame) {
            (true, true, false) => Near::Flame,
            (true, _, _) => Near::Fire,
            (false, true, true) => Near::Kindling,
            (false, _, _) => Near::Ashes,
        })
    }

    fn reach_out(&mut self, lv: &Level, out: &mut Vec<Event>) {
        match self.near(lv) {
            Some(Near::Ghost) => out.push(Event::Speak),
            Some(Near::Flame) => {
                self.flame = true;
                self.stoop(lv, Deed::Catch);
                out.push(Event::CandleLit);
            }
            Some(Near::Kindling) => {
                self.lit.insert(self.room.clone());
                self.rest();
                self.stoop(lv, Deed::Kindle);
                out.push(Event::FireLit);
            }
            Some(Near::Fire) if self.hero.grounded => self.deed = Some((Deed::Sit, 0.0)),
            Some(Near::Fire | Near::Ashes) | None => {}
        }
    }

    fn stoop(&mut self, lv: &Level, deed: Deed) {
        if let Some((x, _)) = lv.find(Kind::Campfire).map(foot).filter(|_| self.hero.grounded) {
            self.hero.facing = if self.hero.x < x { 1.0 } else { -1.0 };
            self.deed = Some((deed, 0.0));
        }
    }

    /// Sitting by a lit fire mends every heart.
    fn rest(&mut self) {
        self.hearts = HEARTS;
        self.rest = self.room.clone();
    }

    /// Changes what is held. A candle put away goes out.
    pub fn take(&mut self, item: Item) {
        if self.held != item {
            self.held = item;
            self.flame = false;
        }
    }

    /// Opens their arms to the ghost of this room. What it could do is theirs
    /// once it has come in.
    pub fn absorb(&mut self, lv: &Level) {
        if let (Some(power), Some(_)) = (lv.ghost, self.ghost.take()) {
            self.taken = Some((power, 0.0));
            self.deed = Some((Deed::Take, 0.0));
            if let Some((x, _)) = lv.find(Kind::Grave).map(foot) {
                self.hero.facing = if self.hero.x < x { 1.0 } else { -1.0 };
            }
        }
    }

    /// After a menu, waits for every key to be pressed afresh.
    pub fn settle(&mut self) {
        (self.act, self.talk) = (true, true);
        self.hero.settle();
    }
}

mod deeds;
mod places;

pub use deeds::Deed;

#[cfg(test)]
mod tests;
