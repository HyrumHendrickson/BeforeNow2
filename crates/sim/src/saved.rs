//! A journey written down, to be taken up again at the last fire rested by.

use crate::{tune::HEARTS, Journey};
use std::collections::BTreeSet;
use world::{Item, Items, Level, Power, Powers, Spell, Spells};

#[derive(Clone, PartialEq, Debug)]
pub struct Saved {
    /// The room of the fire to wake beside.
    pub rest: String,
    pub pack: Items,
    pub held: [Option<Item>; 2],
    pub powers: Powers,
    pub lit: BTreeSet<String>,
    pub life: i32,
    pub empty: BTreeSet<(String, i32, i32)>,
    pub bare: BTreeSet<(String, i32, i32)>,
    pub roused: BTreeSet<(String, i32, i32)>,
    pub felled: BTreeSet<(String, i32, i32)>,
    pub opened: BTreeSet<(String, i32, i32)>,
    pub known: Spells,
    pub chant: [Option<Spell>; 2],
    pub time: f64,
}

/// Lines that name places, in the order they are written.
const SPOTS: [&str; 5] = ["empty", "bare", "roused", "felled", "opened"];
/// How maps have grown at their left edge: the room, by how much, and in which
/// version. Places written down before that are moved along with them.
const GROWN: [(&str, i32, i32); 2] = [("fen", 64, 4), ("meadow", 48, 5)];

impl Saved {
    pub fn of(j: &Journey) -> Saved {
        Saved {
            rest: j.rest.clone(),
            pack: j.pack,
            held: j.held,
            powers: j.hero.powers,
            lit: j.lit.clone(),
            life: j.life,
            empty: j.empty.clone(),
            bare: j.bare.clone(),
            roused: j.roused.clone(),
            felled: j.felled.clone(),
            opened: j.opened.clone(),
            known: j.known,
            chant: j.chant,
            time: j.time,
        }
    }

    /// Wakes beside the fire. `lv` is the level of the room it burns in.
    pub fn resume(&self, lv: &Level) -> Journey {
        let mut j = Journey::begin(lv, &self.rest);
        j.lit.extend(self.lit.clone());
        (j.pack, j.held, j.life, j.time) = (self.pack, self.held, self.life, self.time);
        (j.empty, j.bare) = (self.empty.clone(), self.bare.clone());
        (j.roused, j.felled) = (self.roused.clone(), self.felled.clone());
        (j.opened, j.known, j.chant) = (self.opened.clone(), self.known, self.chant);
        j.hero.powers = self.powers;
        j.wake(lv);
        j
    }

    pub fn to_text(&self) -> String {
        let mut out = format!("version 5\nrest {}\nseconds {:.0}\nlife {}\n", self.rest, self.time, self.life);
        let found = self.pack.iter().map(|i| ("found", i.name()));
        let held = self.held.iter().flatten().map(|i| ("held", i.name()));
        let powers = Power::ALL.into_iter().filter(|&p| self.powers.has(p)).map(|p| ("power", p.name()));
        let lit = self.lit.iter().map(|r| ("lit", r.as_str()));
        let known = self.known.iter().map(|s| ("knows", s.name()));
        let chant = self.chant.iter().flatten().map(|s| ("chants", s.name()));
        found
            .chain(held)
            .chain(powers)
            .chain(known)
            .chain(chant)
            .chain(lit)
            .for_each(|(key, value)| out += &format!("{key} {value}\n"));
        let places = [&self.empty, &self.bare, &self.roused, &self.felled, &self.opened];
        for (key, spots) in SPOTS.into_iter().zip(places) {
            spots.iter().for_each(|(room, x, y)| out += &format!("{key} {x} {y} {room}\n"));
        }
        out
    }

    /// Lines it does not know are left for whichever version wrote them.
    pub fn parse(text: &str) -> Result<Saved, String> {
        let (mut rest, mut time, mut version, mut life) = (None, 0.0, 1, None);
        let mut places = [(); 5].map(|()| BTreeSet::new());
        let (mut pack, mut held) = (Items::default(), vec![]);
        let (mut powers, mut lit) = (Powers::default(), BTreeSet::new());
        let (mut known, mut chant) = (Spells::default(), vec![]);
        for (key, value) in text.lines().filter_map(|l| l.trim_end().split_once(' ')) {
            let odd = || format!("`{key} {value}` makes no sense");
            match key {
                "rest" => rest = Some(value.to_string()),
                "version" => version = value.parse().map_err(|_| odd())?,
                "life" => life = Some(value.parse::<i32>().ok().filter(|l| (1..=99).contains(l)).ok_or_else(odd)?),
                "found" => pack.give(Item::from_name(value).ok_or_else(odd)?),
                "held" => held.push(Item::from_name(value).ok_or_else(odd)?),
                "seconds" => time = value.parse::<f64>().ok().filter(|t| t.is_finite()).ok_or_else(odd)?,
                "power" => powers.give(Power::from_name(value).ok_or_else(odd)?),
                "knows" => known.give(Spell::from_name(value).ok_or_else(odd)?),
                "chants" => chant.push(Spell::from_name(value).ok_or_else(odd)?),
                "lit" => drop(lit.insert(value.to_string())),
                _ if SPOTS.contains(&key) => {
                    let mut words = value.splitn(3, ' ');
                    let mut next = || words.next().ok_or_else(odd);
                    let (x, y, room) = (next()?, next()?, next()?);
                    let whole = |w: &str| w.parse::<i32>().map_err(|_| odd());
                    let which = SPOTS.iter().position(|&s| s == key).unwrap_or(0);
                    let since = GROWN.iter().filter(|g| g.0 == room && version < g.2);
                    let moved: i32 = since.map(|g| g.1).sum();
                    places[which].insert((room.to_string(), whole(x)? + moved, whole(y)?));
                }
                _ => {}
            }
        }
        if version < 2 {
            // Everyone once set out with these.
            [Item::Pipes, Item::Candle, Item::Sword].into_iter().for_each(|i| pack.give(i));
        }
        // Before lives could be found, everyone had five.
        let life = life.unwrap_or(if version < 3 { 5 } else { HEARTS });
        let rest = rest.ok_or("it does not say where you rested")?;
        let mut hands = held.into_iter().filter(|&i| pack.has(i));
        let [empty, bare, roused, felled, opened] = places;
        let mut said = chant.into_iter().filter(|&s| known.has(s));
        let chant = [said.next(), said.next()];
        Ok(Saved {
            rest,
            pack,
            held: [hands.next(), hands.next()],
            powers,
            lit,
            life,
            empty,
            bare,
            roused,
            felled,
            opened,
            known,
            chant,
            time,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_journey_is_taken_up_where_it_was_left() {
        let lv = Level::new("t", 40, 12);
        let mut j = Journey::begin(&lv, "meadow");
        j.lit.insert("fen".into());
        j.empty.insert(("the old mill".into(), 4, 9));
        j.hero.powers.give(Power::Dash);
        j.pack.give(Item::Pipes);
        j.pack.give(Item::Shield);
        j.take(Item::Pipes);
        j.bare.insert(("fen".into(), 1, 2));
        j.roused.insert(("fjord".into(), 3, 4));
        j.felled.insert(("fjord".into(), 3, 4));
        j.opened.insert(("meadow".into(), 21, 39));
        j.known.give(Spell::Heartfire);
        j.chant = [Some(Spell::Heartfire), None];
        (j.rest, j.time, j.hearts, j.life) = ("fen".into(), 95.0, 2, 6);
        let saved = Saved::parse(&Saved::of(&j).to_text()).unwrap();
        assert_eq!(saved, Saved::of(&j));
        let k = saved.resume(&lv);
        assert_eq!((k.room.as_str(), k.held, k.hearts), ("fen", [Some(Item::Pipes), None], 6));
        assert!(
            k.fire_burns()
                && k.hero.powers.has(Power::Dash)
                && k.empty == j.empty
                && k.bare == j.bare
                && k.pack == j.pack
        );
    }

    #[test]
    fn older_journeys_keep_what_everyone_once_had() {
        let s = Saved::parse("rest fen\nheld candle\nseconds 9\nfreed fen\n").unwrap();
        assert_eq!((s.held, s.life), ([Some(Item::Candle), None], 5));
        assert!(s.pack.has(Item::Pipes) && s.pack.has(Item::Sword) && !s.pack.has(Item::Shield));
    }

    #[test]
    fn places_move_with_their_maps() {
        let bare = |v: i32| {
            Saved::parse(&format!("version {v}\nrest fen\nbare 40 37 fen\nbare 3 4 fjord\nbare 1 2 meadow\n"))
                .unwrap()
                .bare
        };
        assert!(bare(3).contains(&("fen".into(), 104, 37)) && bare(3).contains(&("fjord".into(), 3, 4)));
        assert!(bare(4).contains(&("fen".into(), 40, 37)) && bare(4).contains(&("meadow".into(), 49, 2)));
        assert!(bare(5).contains(&("meadow".into(), 1, 2)));
    }

    #[test]
    fn nonsense_is_refused() {
        assert!(Saved::parse("").is_err());
        assert!(Saved::parse("rest fen\nheld spoon\n").is_err());
        assert!(Saved::parse("rest fen\nseconds NaN\n").is_err());
        assert!(Saved::parse("rest fen\nhat green\n").is_ok());
    }
}
