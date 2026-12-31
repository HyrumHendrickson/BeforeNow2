//! The `.level` file: plain text that is pleasant to read, diff and hand-edit.

use crate::{Biome, Entity, Kind, Level, Power, Tag, Tile};
use std::fmt::Write;

impl Level {
    pub fn to_text(&self) -> String {
        let mut s = format!("name {}\nbiome {}\nsize {} {}\n", self.name, self.biome.name(), self.w, self.h);
        for e in &self.entities {
            let _ = writeln!(s, "{}", format!("at {} {} {} {}", e.kind.name(), e.x, e.y, e.tag).trim_end());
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
        // Levels once had a single grave, and one line to say who lay in it.
        let mut lone = Power::Dash;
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
                    lone = power.ok_or_else(|| fail("unknown power"))?;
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
                    let words: Vec<&str> = words.collect();
                    let (place, rest) = words.split_at(words.len().min(2));
                    let [x, y] = ints(place.iter().copied()).ok_or_else(|| fail("expected `at KIND X Y`"))?;
                    if !lv.contains(x, y) {
                        return Err(fail("outside the level"));
                    }
                    let tag = match rest {
                        [] if Tag::choices(kind).is_empty() => Tag::None,
                        [] if kind == Kind::Grave => Tag::Ghost(lone),
                        [] => return Err(fail("one more word is needed, to say which")),
                        [word] => Tag::parse(kind, word).ok_or_else(|| fail("the last word is unknown"))?,
                        _ => return Err(fail("too many words")),
                    };
                    lv.entities.push(Entity { kind, x, y, tag });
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
        lv.entities.push(Entity { kind: Kind::Oak, x: 1, y: 1, tag: Tag::None });
        lv.entities.push(Entity { kind: Kind::Well, x: 4, y: 0, tag: Tag::Letter('b') });
        lv.entities.push(Entity { kind: Kind::Grave, x: 2, y: 0, tag: Tag::Ghost(Power::Leap) });
        lv.entities.push(Entity { kind: Kind::Item, x: 3, y: 0, tag: Tag::Item(crate::Item::Shield) });
        assert_eq!(Level::parse(&lv.to_text()), Ok(lv));
    }

    #[test]
    fn opens_levels_from_before_graves_were_told_apart() {
        let lv = Level::parse("size 3 1\nghost leap\nat grave 1 0\nmap\n...").unwrap();
        assert_eq!(lv.entities[0].ghost(), Some(Power::Leap));
    }

    #[test]
    fn explains_mistakes() {
        assert!(Level::parse("size 3 1\nat item 1 0 spoon\nmap\n...").unwrap_err().contains("last word"));
        assert!(Level::parse("size 3 1\nat item 1 0\nmap\n...").unwrap_err().contains("which"));
        assert!(Level::parse("size 3 1\nmap\n.x.").unwrap_err().contains("unknown tile"));
        assert!(Level::parse("size 3 2\nmap\n...").unwrap_err().contains("map rows"));
        assert!(Level::parse("map\n").unwrap_err().contains("size"));
    }
}
