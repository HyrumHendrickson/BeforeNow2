//! A journey written down, to be taken up again at the last fire rested by.

use crate::{Item, Journey};
use std::collections::BTreeSet;
use world::{Level, Power, Powers};

#[derive(Clone, PartialEq, Debug)]
pub struct Saved {
    /// The room of the fire to wake beside.
    pub rest: String,
    pub held: Item,
    pub powers: Powers,
    pub lit: BTreeSet<String>,
    pub freed: BTreeSet<String>,
    pub time: f64,
}

impl Saved {
    pub fn of(j: &Journey) -> Saved {
        Saved {
            rest: j.rest.clone(),
            held: j.held,
            powers: j.hero.powers,
            lit: j.lit.clone(),
            freed: j.freed.clone(),
            time: j.time,
        }
    }

    /// Wakes beside the fire. `lv` is the level of the room it burns in.
    pub fn resume(&self, lv: &Level) -> Journey {
        let mut j = Journey::begin(lv, &self.rest);
        j.lit.extend(self.lit.clone());
        (j.held, j.freed, j.time) = (self.held, self.freed.clone(), self.time);
        j.hero.powers = self.powers;
        j.wake(lv);
        j
    }

    pub fn to_text(&self) -> String {
        let mut out = format!("rest {}\nheld {}\nseconds {:.0}\n", self.rest, self.held.name(), self.time);
        let powers = Power::ALL.into_iter().filter(|&p| self.powers.has(p)).map(|p| ("power", p.name()));
        let lit = self.lit.iter().map(|r| ("lit", r.as_str()));
        let freed = self.freed.iter().map(|r| ("freed", r.as_str()));
        powers.chain(lit).chain(freed).for_each(|(key, value)| out += &format!("{key} {value}\n"));
        out
    }

    /// Lines it does not know are left for whichever version wrote them.
    pub fn parse(text: &str) -> Result<Saved, String> {
        let (mut rest, mut held, mut time) = (None, Item::Sword, 0.0);
        let (mut powers, mut lit, mut freed) = (Powers::default(), BTreeSet::new(), BTreeSet::new());
        for (key, value) in text.lines().filter_map(|l| l.trim_end().split_once(' ')) {
            let odd = || format!("`{key} {value}` makes no sense");
            match key {
                "rest" => rest = Some(value.to_string()),
                "held" => held = Item::from_name(value).ok_or_else(odd)?,
                "seconds" => time = value.parse::<f64>().ok().filter(|t| t.is_finite()).ok_or_else(odd)?,
                "power" => powers.give(Power::from_name(value).ok_or_else(odd)?),
                "lit" => drop(lit.insert(value.to_string())),
                "freed" => drop(freed.insert(value.to_string())),
                _ => {}
            }
        }
        Ok(Saved { rest: rest.ok_or("it does not say where you rested")?, held, powers, lit, freed, time })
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
        j.freed.insert("meadow".into());
        j.hero.powers.give(Power::Dash);
        j.take(Item::Pipes);
        (j.rest, j.time, j.hearts) = ("fen".into(), 95.0, 2);
        let saved = Saved::parse(&Saved::of(&j).to_text()).unwrap();
        assert_eq!(saved, Saved::of(&j));
        let k = saved.resume(&lv);
        assert_eq!((k.room.as_str(), k.held, k.hearts), ("fen", Item::Pipes, 5));
        assert!(k.fire_burns() && k.hero.powers.has(Power::Dash) && k.freed.contains("meadow"));
    }

    #[test]
    fn nonsense_is_refused() {
        assert!(Saved::parse("").is_err());
        assert!(Saved::parse("rest fen\nheld spoon\n").is_err());
        assert!(Saved::parse("rest fen\nseconds NaN\n").is_err());
        assert!(Saved::parse("rest fen\nhat green\n").is_ok());
    }
}
