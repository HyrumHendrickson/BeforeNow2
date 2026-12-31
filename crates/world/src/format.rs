//! The `.level` file: plain text that is pleasant to read, diff and hand-edit.

use crate::{Biome, Entity, Kind, Level, Power, Tile};
use std::fmt::Write;

impl Level {
    pub fn to_text(&self) -> String {
        let mut s = format!("name {}\nbiome {}\nsize {} {}\n", self.name, self.biome.name(), self.w, self.h);
        if let Some(p) = self.ghost {
            let _ = writeln!(s, "ghost {}", p.name());
        }
        for e in &self.entities {
            let letter = e.letter.map(|c| format!(" {c}")).unwrap_or_default();
            let _ = writeln!(s, "at {} {} {}{letter}", e.kind.name(), e.x, e.y);
        }
        s.push_str("map\n");
        for y in 0..self.h {
            s.extend((0..self.w).map(|x| self.get(x, y).glyph()));
            s.push('\n');
        }
        s
    }

    pub fn parse(text: &str) -> Result<Level, String> {
        let mut lv = Level::new("untitled", 1, 1);
        let mut sized = false;
        let mut lines = text.lines().enumerate();
        for (i, line) in lines.by_ref() {
            let fail = |why: &str| format!("line {}: {why}: {line}", i + 1);
            let mut words = line.split_whitespace();
            match words.next() {
                None => continue,
                Some("name") => lv.name = words.collect::<Vec<_>>().join(" "),
                Some("biome") => {
                    let biome = words.next().and_then(Biome::from_name);
                    lv.biome = biome.ok_or_else(|| fail("unknown biome"))?;
                }
                Some("ghost") => {
                    let power = words.next().and_then(Power::from_name);
                    lv.ghost = Some(power.ok_or_else(|| fail("unknown power"))?);
                }
                Some("size") => {
                    let [w, h] = ints(words).ok_or_else(|| fail("expected `size W H`"))?;
                    let ok = 1..=Level::MAX_SIDE;
                    if !ok.contains(&w) || !ok.contains(&h) {
                        return Err(fail("size out of range"));
                    }
                    lv.resize(w, h);
                    sized = true;
                }
                Some("at") => {
                    let kind = words.next().and_then(Kind::from_name);
                    let kind = kind.ok_or_else(|| fail("unknown kind"))?;
                    let (words, letter) =
                        lettered(kind, words).ok_or_else(|| fail("wells and waterfalls need a letter, a to z"))?;
                    let [x, y] = ints(words).ok_or_else(|| fail("expected `at KIND X Y`"))?;
                    if !lv.contains(x, y) {
                        return Err(fail("outside the level"));
                    }
                    lv.entities.push(Entity { kind, x, y, letter });
                }
                Some("map") => break,
                Some(_) => return Err(fail("unknown entry")),
            }
        }
        if !sized {
            return Err("missing `size W H`".into());
        }
        let mut rows = 0;
        for (y, (i, line)) in lines.filter(|(_, l)| !l.trim().is_empty()).enumerate() {
            let row = line.trim_end();
            if row.chars().count() != lv.w as usize {
                return Err(format!("line {}: expected {} tiles, found {}", i + 1, lv.w, row.chars().count()));
            }
            for (x, c) in row.chars().enumerate() {
                let t = Tile::from_glyph(c).ok_or_else(|| format!("line {}: unknown tile `{c}`", i + 1))?;
                lv.set(x as i32, y as i32, t);
            }
            rows += 1;
        }
        if rows != lv.h {
            return Err(format!("expected {} map rows, found {rows}", lv.h));
        }
        Ok(lv)
    }
}

/// Splits the letter of a well or waterfall from the numbers before it. Other kinds have none.
fn lettered<'a>(
    kind: Kind,
    words: impl Iterator<Item = &'a str>,
) -> Option<(std::vec::IntoIter<&'a str>, Option<char>)> {
    let mut words: Vec<&str> = words.collect();
    let letter = if kind.lettered() { Some(letter(words.pop()?)?) } else { None };
    Some((words.into_iter(), letter))
}

pub(crate) fn letter(word: &str) -> Option<char> {
    let mut chars = word.chars();
    chars.next().filter(|c| c.is_ascii_lowercase() && chars.next().is_none())
}

/// Reads exactly `N` whole numbers, or nothing.
pub(crate) fn ints<'a, const N: usize>(words: impl Iterator<Item = &'a str>) -> Option<[i32; N]> {
    let v: Vec<i32> = words.map(|w| w.parse().ok()).collect::<Option<_>>()?;
    v.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let mut lv = Level::new("Two Words", 5, 3);
        lv.biome = Biome::Swamp;
        lv.set(1, 2, Tile::Ground);
        lv.set(3, 1, Tile::Plank);
        lv.entities.push(Entity { kind: Kind::Oak, x: 1, y: 1, letter: None });
        lv.entities.push(Entity { kind: Kind::Well, x: 4, y: 0, letter: Some('b') });
        lv.ghost = Some(Power::Leap);
        assert_eq!(Level::parse(&lv.to_text()), Ok(lv));
    }

    #[test]
    fn explains_mistakes() {
        assert!(Level::parse("size 3 1\nmap\n.x.").unwrap_err().contains("unknown tile"));
        assert!(Level::parse("size 3 2\nmap\n...").unwrap_err().contains("map rows"));
        assert!(Level::parse("map\n").unwrap_err().contains("size"));
    }
}
