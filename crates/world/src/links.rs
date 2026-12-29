//! How rooms join: which door leads to which. Kept in one file beside the
//! levels, so that a passage can never lead somewhere that does not lead back.

use crate::format::letter;
use std::fmt;

/// One side of a passage: a door in a room. Rooms go by their file's name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct End {
    pub room: String,
    pub door: char,
}

impl End {
    pub fn new(room: &str, door: char) -> End {
        End { room: room.into(), door }
    }

    pub fn parse(room: &str, door: &str) -> Option<End> {
        letter(door).map(|d| End::new(room, d))
    }
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.room, self.door)
    }
}

#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Links(Vec<[End; 2]>);

impl Links {
    /// The file these are kept in.
    pub const FILE: &'static str = "world.links";

    pub fn pairs(&self) -> &[[End; 2]] {
        &self.0
    }

    /// Where a door comes out.
    pub fn beyond(&self, from: &End) -> Option<&End> {
        self.0.iter().find_map(|[a, b]| if a == from { Some(b) } else { (b == from).then_some(a) })
    }

    /// Joins two doors, undoing whatever either was joined to before.
    pub fn join(&mut self, a: End, b: End) -> Result<(), String> {
        if a == b {
            return Err("a door cannot lead to itself".into());
        }
        self.part(&a);
        self.part(&b);
        self.0.push([a, b]);
        Ok(())
    }

    /// Closes the passage through a door. Says whether there was one.
    pub fn part(&mut self, end: &End) -> bool {
        let before = self.0.len();
        self.0.retain(|pair| !pair.contains(end));
        self.0.len() != before
    }

    pub fn to_text(&self) -> String {
        let mut s = String::from("# Which door leads to which: ROOM DOOR - ROOM DOOR\n");
        s.extend(self.0.iter().map(|[a, b]| format!("{a} - {b}\n")));
        s
    }

    pub fn parse(text: &str) -> Result<Links, String> {
        let mut links = Links::default();
        for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
            let bad = || format!("line {}: expected `ROOM DOOR - ROOM DOOR`: {line}", i + 1);
            let words: Vec<&str> = line.split_whitespace().collect();
            let [room, door, "-", room2, door2] = words[..] else { return Err(bad()) };
            let (a, b) = (End::parse(room, door).ok_or_else(bad)?, End::parse(room2, door2).ok_or_else(bad)?);
            if links.beyond(&a).or(links.beyond(&b)).is_some() {
                return Err(format!("line {}: a door is used twice: {line}", i + 1));
            }
            links.join(a, b)?;
        }
        Ok(links)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passages_lead_both_ways_and_never_twice() {
        let mut l = Links::parse("# note\nmeadow b - fen a\n").unwrap();
        let (m, f) = (End::new("meadow", 'b'), End::new("fen", 'a'));
        assert_eq!((l.beyond(&m), l.beyond(&f)), (Some(&f), Some(&m)));
        l.join(m.clone(), End::new("fjord", 'c')).unwrap();
        assert_eq!(l.beyond(&f), None);
        assert_eq!(Links::parse(&l.to_text()), Ok(l.clone()));
        assert!(l.part(&m) && !l.part(&m));
        assert!(l.join(m.clone(), m).is_err());
        assert!(Links::parse("a b - c d\na b - e f").is_err());
        assert!(Links::parse("a bb - c d").is_err());
    }
}
