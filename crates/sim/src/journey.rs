//! Everything a player carries from room to room: what they have found and
//! what they hold, the candle's flame, their hearts, the fires they have lit
//! and the ghosts they have taken in. The rules live here, with no screens and
//! no keys, so that a test can play the whole game.

use crate::{
    foe::{Breed, Foe, Shot},
    tune::*,
    Boomerang, Fireball, Hero, Input, Wisp,
};
use std::collections::BTreeSet;
use world::{Item, Items, Level, Power, Spell, Spells, TILE};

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
    /// Hurt by the place, and set back on safe ground.
    Hurt,
    /// Hurt by a creature, and thrown back.
    Struck,
    /// In a creature's fist.
    Seized,
    /// Music has woken something great.
    Roused(Breed),
    /// Held under water for too long.
    Smothered,
    /// Something great has been beaten, and this was learned from it.
    Learned(Spell),
    /// This cannot be said just now.
    Unable(Spell),
    Unlocked,
    /// Through the door with this letter.
    Door(char),
    /// The last heart is gone.
    Fall,
    CandleLit,
    FireLit,
    GhostRises,
    /// The ghost has come all the way in, and brought this.
    GhostTaken(Power),
    /// Something was picked up for the first time.
    Found(Find),
}

/// What can be picked up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Find {
    Item(Item),
    /// One more heart, for good.
    Life,
}

/// What is to be seen where a level has put an item or a grave.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stands {
    /// Just what the level says.
    Itself,
    /// The player has another like it already, so a life waits here instead.
    Life,
    Nothing,
}

/// A ghost that has been called up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Risen {
    /// The cell of its grave.
    pub grave: (i32, i32),
    pub power: Power,
    /// Seconds since it began to rise, or to come in.
    pub time: f32,
}

#[derive(Clone, Debug)]
pub struct Journey {
    pub hero: Hero,
    pub wisps: Vec<Wisp>,
    pub foes: Vec<Foe>,
    pub shots: Vec<Shot>,
    /// How hard the ground is shaking, 1 to 0.
    pub quake: f32,
    pub room: String,
    /// What has been found, and what is in each hand. The second hand is of no
    /// use without the power to `Carry`.
    pub pack: Items,
    pub held: [Option<Item>; 2],
    pub boomerang: Option<Boomerang>,
    /// What has been learned from the great, and what is kept ready. The second
    /// slot is of no use without the power to `Chant`.
    pub known: Spells,
    pub chant: [Option<Spell>; 2],
    pub fireballs: Vec<Fireball>,
    /// The last find, and seconds since.
    pub find: Option<(Find, f32)>,
    pub flame: bool,
    pub hearts: i32,
    /// How many hearts there are when all are whole.
    pub life: i32,
    /// How far the next lost heart has ripened, out of `RIPE`, and seconds since
    /// a cut last brought it on.
    pub sap: f32,
    pub greened: f32,
    /// Rooms whose fire burns.
    pub lit: BTreeSet<String>,
    /// Graves whose ghost was taken in there, which keep their stone.
    pub empty: BTreeSet<Spot>,
    /// Places where an item or a life was picked up, which are bare now.
    pub bare: BTreeSet<Spot>,
    /// Great creatures that have been woken, and those that were beaten too.
    pub roused: BTreeSet<Spot>,
    pub felled: BTreeSet<Spot>,
    /// Buildings whose door has been unlocked.
    pub opened: BTreeSet<Spot>,
    /// The room of the fire last sat by, which is where the fallen wake.
    pub rest: String,
    /// Seconds played.
    pub time: f64,
    /// The ghost standing over its grave, and the one on its way into the hero.
    pub ghost: Option<Risen>,
    pub taken: Option<Risen>,
    /// What the hero is in the middle of, and seconds into it.
    pub deed: Option<(Deed, f32)>,
    /// Wells work again once the hero has stood on the ground outside.
    clear: bool,
    act: [bool; 2],
    cast: [bool; 2],
    talk: bool,
}

/// A room, and a cell in it.
pub type Spot = (String, i32, i32);

/// Centre and foot of a cell, in pixels.
fn foot((x, y): (i32, i32)) -> (f32, f32) {
    ((x * TILE + TILE / 2) as f32, ((y + 1) * TILE) as f32)
}

impl Journey {
    /// Sets out from a level's spawn with nothing at all. Its fire is the only
    /// one burning.
    pub fn begin(lv: &Level, room: &str) -> Journey {
        Journey {
            hero: Hero::spawn(lv),
            wisps: Wisp::all(lv),
            foes: Foe::all(lv),
            shots: vec![],
            quake: 0.0,
            room: room.into(),
            pack: Items::default(),
            held: [None; 2],
            boomerang: None,
            known: Spells::default(),
            chant: [None; 2],
            fireballs: vec![],
            find: None,
            flame: false,
            hearts: HEARTS,
            life: HEARTS,
            sap: 0.0,
            greened: 9.0,
            lit: BTreeSet::from([room.to_string()]),
            empty: BTreeSet::new(),
            bare: BTreeSet::new(),
            roused: BTreeSet::new(),
            felled: BTreeSet::new(),
            opened: BTreeSet::new(),
            rest: room.into(),
            time: 0.0,
            ghost: None,
            taken: None,
            deed: None,
            clear: false,
            act: [true; 2],
            cast: [true; 2],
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
        let below = self.in_water(lv, &mut out) || self.gripped(lv, inp, &mut out);
        if !below {
            let legs = self.carry_on(lv, inp, &mut out);
            self.hero.step(lv, legs);
        }
        let at = (self.hero.x, self.hero.y);
        self.wisps.iter_mut().for_each(|w| w.step(at, self.hero.clock));
        if self.hero.falls != falls {
            self.harm(&mut out, Event::Hurt);
        }
        self.fight(lv, &mut out);
        self.ghost = self.ghost.map(|g| Risen { time: g.time + DT, ..g });
        self.welcome(&mut out);
        self.fly(lv);
        self.mend();
        self.pick_up(lv, &mut out);
        if inp.talk && !self.talk && !below && self.doing(Deed::Sit).is_none() {
            self.reach_out(lv, &mut out);
        }
        (self.act, self.cast, self.talk) = ([inp.act, inp.act2], [inp.cast, inp.cast2], inp.talk);
        if !below {
            self.wells(lv, from);
        }
        out
    }

    fn harm(&mut self, out: &mut Vec<Event>, how: Event) {
        self.hearts -= 1;
        self.flame = false;
        self.deed = None;
        out.push(if self.hearts > 0 { how } else { Event::Fall });
    }

    /// Sitting by a lit fire mends every heart, and every creature with it.
    fn rest(&mut self, lv: &Level) {
        self.muster(lv);
        (self.hearts, self.sap) = (self.life, 0.0);
        self.rest = self.room.clone();
    }

    /// After a menu, waits for every key to be pressed afresh.
    pub fn settle(&mut self) {
        (self.act, self.cast, self.talk) = ([true; 2], [true; 2], true);
        self.hero.settle();
    }
}

mod deeds;
mod doors;
mod fight;
mod graves;
mod near;
mod pack;
mod places;
mod spells;

pub use deeds::Deed;
pub use near::Near;

#[cfg(test)]
mod tests;
