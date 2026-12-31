//! How rooms join: which well comes out of which waterfall, and which building
//! has which doorway inside it. Each passage goes one way. They are kept in one file beside the levels.

use crate::tag::letter;
use std::fmt;

/// One side of a passage: a well, a waterfall or a door in a room. Rooms go by their file's name.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct End {
    pub room: String,
    pub way: char,
}

impl End {
    pub fn new(room: &str, way: char) -> End {
        End { room: room.into(), way }
    }

    pub fn parse(room: &str, way: &str) -> Option<End> {
        letter(way).map(|w| End::new(room, w))
    }
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", self.room, self.way)
    }
}

#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Links(Vec<[End; 2]>);

/// What the file says of itself.
const HEAD: &str = "\
# Which way leads to which: ROOM WAY > ROOM WAY. Wells lead one way, to
# waterfalls. Buildings and the doorways inside them lead to each other.
";

impl Links {
    /// The file these are kept in.
    pub const FILE: &'static str = "world.links";

    /// Every passage: where it starts, and where it comes out.
    pub fn pairs(&self) -> &[[End; 2]] {
        &self.0
    }

    /// Where a well or a door comes out.
    pub fn beyond(&self, from: &End) -> Option<&End> {
        self.0.iter().find(|[a, _]| a == from).map(|[_, b]| b)
    }

    /// Whether any well comes out here.
    pub fn fed(&self, to: &End) -> bool {
        self.0.iter().any(|[_, b]| b == to)
    }

    /// Leads one end to another, in place of wherever it led before. Several
    /// wells may share a waterfall.
    pub fn join(&mut self, from: End, to: End) -> Result<(), String> {
        if from == to {
            return Err("a well cannot lead to itself".into());
        }
        self.0.retain(|[a, _]| *a != from);
        self.0.push([from, to]);
        Ok(())
    }

    /// Closes every passage that starts or ends here. Says whether any did.
    pub fn part(&mut self, end: &End) -> bool {
        let before = self.0.len();
        self.0.retain(|pair| !pair.contains(end));
        self.0.len() != before
    }

    pub fn to_text(&self) -> String {
        let mut s = String::from(HEAD);
        s.extend(self.0.iter().map(|[a, b]| format!("{a} > {b}\n")));
        s
    }

    pub fn parse(text: &str) -> Result<Links, String> {
        let mut links = Links::default();
        for (i, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
            let bad = || format!("line {}: expected `ROOM WELL > ROOM WATERFALL`: {line}", i + 1);
            let words: Vec<&str> = line.split_whitespace().collect();
            // Passages once went both ways, and were written with a dash.
            let [room, way, ">" | "-", room2, way2] = words[..] else { return Err(bad()) };
            let (a, b) = (End::parse(room, way).ok_or_else(bad)?, End::parse(room2, way2).ok_or_else(bad)?);
            if links.beyond(&a).is_some() {
                return Err(format!("line {}: a well is used twice: {line}", i + 1));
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
    fn passages_lead_one_way_and_wells_only_to_one_place() {
        let mut l = Links::parse("# note\nmeadow b > fen a\nfjord b - fen a\n").unwrap();
        let (m, f) = (End::new("meadow", 'b'), End::new("fen", 'a'));
        assert_eq!((l.beyond(&m), l.beyond(&f)), (Some(&f), None));
        l.join(m.clone(), End::new("fjord", 'c')).unwrap();
        assert!(l.fed(&f), "the other well still comes out there");
        assert_eq!(Links::parse(&l.to_text()), Ok(l.clone()));
        assert!(l.part(&m) && !l.part(&m));
        assert!(l.join(m.clone(), m).is_err());
        assert!(Links::parse("a b > c d\na b > e f").is_err());
        assert!(Links::parse("a bb > c d").is_err());
    }
}
