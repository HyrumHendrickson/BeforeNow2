//! Everything a player carries from room to room: the item in hand, the
//! candle's flame, their hearts, the fires they have lit and the ghosts they
//! have taken in. The rules live here, with no screens and no keys, so that a
//! test can play the whole game.

use crate::{tune::*, Hero, Input, Wisp};
use std::collections::BTreeSet;
use world::{Kind, Level, TILE};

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
    Door(char),
    Rest,
    Speak,
    Hurt,
    /// The last heart is gone.
    Fall,
    CandleLit,
    FireLit,
    GhostRises,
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
    /// Seconds into a tune on the pipes, or a swing of the sword.
    pub tune: Option<f32>,
    pub swing: Option<f32>,
    /// Doors work again once the hero has stepped clear of them.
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
            tune: None,
            swing: None,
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
        self.act(inp);
        let falls = self.hero.falls;
        self.hero.step(lv, inp);
        let at = (self.hero.x, self.hero.y);
        self.wisps.iter_mut().for_each(|w| w.step(at, self.hero.clock));
        if self.hero.falls != falls {
            self.harm(&mut out);
        }
        self.play_on(lv, inp, &mut out);
        if inp.talk && !self.talk {
            self.reach_out(lv, &mut out);
        }
        (self.act, self.talk) = (inp.act, inp.talk);
        self.doors(lv, &mut out);
        out
    }

    fn act(&mut self, inp: Input) {
        self.swing = self.swing.map(|t| t + DT).filter(|&t| t < SWING);
        if !inp.act || self.act {
            return;
        }
        match self.held {
            Item::Sword if self.swing.is_none() => self.swing = Some(0.0),
            Item::Pipes if self.tune.is_none() && self.hero.grounded => self.tune = Some(0.0),
            _ => {}
        }
    }

    fn harm(&mut self, out: &mut Vec<Event>) {
        self.hearts -= 1;
        self.flame = false;
        (self.tune, self.swing) = (None, None);
        out.push(if self.hearts > 0 { Event::Hurt } else { Event::Fall });
    }

    /// A tune has to be finished, standing still, to be heard below ground.
    fn play_on(&mut self, lv: &Level, inp: Input, out: &mut Vec<Event>) {
        self.ghost = self.ghost.map(|t| t + DT);
        let Some(t) = self.tune else { return };
        if inp.axis != 0.0 || inp.jump || !self.hero.grounded {
            self.tune = None;
        } else if t < TUNE {
            self.tune = Some(t + DT);
        } else {
            self.tune = None;
            let heard = lv.ghost.is_some() && self.close(lv, Kind::Grave, EARSHOT);
            if heard && self.ghost.is_none() && !self.freed.contains(&self.room) {
                self.ghost = Some(0.0);
                out.push(Event::GhostRises);
            }
        }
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
                out.push(Event::CandleLit);
            }
            Some(Near::Kindling) => {
                self.lit.insert(self.room.clone());
                self.rest();
                out.push(Event::FireLit);
            }
            Some(Near::Fire) => {
                self.rest();
                out.push(Event::Rest);
            }
            Some(Near::Ashes) | None => {}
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

    /// Takes the ghost of this room in, and with it what it could do.
    pub fn absorb(&mut self, lv: &Level) {
        if let (Some(power), Some(_)) = (lv.ghost, self.ghost.take()) {
            self.hero.powers.give(power);
            self.freed.insert(self.room.clone());
        }
    }

    /// After a menu, waits for every key to be pressed afresh.
    pub fn settle(&mut self) {
        (self.act, self.talk) = (true, true);
        self.hero.settle();
    }
}

mod places;

#[cfg(test)]
mod tests;
