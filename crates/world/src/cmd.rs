//! Edits as data. The window, the command line and batch scripts all speak
//! this one language, so anything a person can do an agent can do too.

use crate::{format::ints, Biome, Entity, Kind, Level, Tile};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Cmd {
    Fill { tile: Tile, x: i32, y: i32, w: i32, h: i32 },
    Place { kind: Kind, x: i32, y: i32 },
    Remove { x: i32, y: i32 },
    Name(String),
    Biome(Biome),
    Resize { w: i32, h: i32 },
}

impl Cmd {
    pub const HELP: &'static str = "\
fill TILE X Y [W H]   paint a rectangle of tiles (one tile by default)
place KIND X Y        stand something on the bottom edge of a cell
remove X Y            remove whatever stands in a cell
name WORDS...         rename the level
biome BIOME           change the country it lies in
resize W H            crop or extend right and down";

    pub fn parse(line: &str) -> Result<Cmd, String> {
        let mut words = line.split_whitespace();
        let bad = || format!("cannot understand `{line}`\n{}", Cmd::HELP);
        let cmd = match words.next().unwrap_or("") {
            "fill" => {
                let tile = words.next().and_then(Tile::from_name).ok_or_else(bad)?;
                let v: Vec<&str> = words.collect();
                let [x, y, w, h] = match v.len() {
                    2 => ints(v.into_iter().chain(["1", "1"])),
                    _ => ints(v.into_iter()),
                }
                .ok_or_else(bad)?;
                Cmd::Fill { tile, x, y, w, h }
            }
            "place" => {
                let kind = words.next().and_then(Kind::from_name).ok_or_else(bad)?;
                let [x, y] = ints(words).ok_or_else(bad)?;
                Cmd::Place { kind, x, y }
            }
            "remove" => {
                let [x, y] = ints(words).ok_or_else(bad)?;
                Cmd::Remove { x, y }
            }
            "name" => Cmd::Name(words.collect::<Vec<_>>().join(" ")),
            "biome" => Cmd::Biome(words.next().and_then(Biome::from_name).ok_or_else(bad)?),
            "resize" => {
                let [w, h] = ints(words).ok_or_else(bad)?;
                Cmd::Resize { w, h }
            }
            _ => return Err(bad()),
        };
        Ok(cmd)
    }

    pub fn apply(&self, lv: &mut Level) -> Result<(), String> {
        let outside = |x, y| format!("{x} {y} is outside the level ({} x {})", lv.w, lv.h);
        match *self {
            Cmd::Fill { tile, x, y, w, h } => {
                if w < 1 || h < 1 {
                    return Err("width and height must be at least 1".into());
                }
                let (x1, y1) = (x.saturating_add(w).min(lv.w), y.saturating_add(h).min(lv.h));
                if x1 <= 0 || y1 <= 0 || x >= lv.w || y >= lv.h {
                    return Err(outside(x, y));
                }
                for ty in y.max(0)..y1 {
                    for tx in x.max(0)..x1 {
                        lv.set(tx, ty, tile);
                    }
                }
            }
            Cmd::Place { kind, x, y } => {
                if !lv.contains(x, y) {
                    return Err(outside(x, y));
                }
                // One thing per cell, and only one spawn per level.
                lv.entities.retain(|e| (e.x, e.y) != (x, y) && (kind != Kind::Spawn || e.kind != kind));
                lv.entities.push(Entity { kind, x, y });
            }
            Cmd::Remove { x, y } => {
                let before = lv.entities.len();
                lv.entities.retain(|e| (e.x, e.y) != (x, y));
                if lv.entities.len() == before {
                    return Err(format!("nothing stands at {x} {y}"));
                }
            }
            Cmd::Name(ref n) => lv.name = n.clone(),
            Cmd::Biome(b) => lv.biome = b,
            Cmd::Resize { w, h } => {
                let ok = 1..=Level::MAX_SIDE;
                if !ok.contains(&w) || !ok.contains(&h) {
                    return Err(format!("sides must be 1 to {}", Level::MAX_SIDE));
                }
                lv.resize(w, h);
            }
        }
        Ok(())
    }
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cmd::Fill { tile, x, y, w: 1, h: 1 } => write!(f, "fill {} {x} {y}", tile.name()),
            Cmd::Fill { tile, x, y, w, h } => write!(f, "fill {} {x} {y} {w} {h}", tile.name()),
            Cmd::Place { kind, x, y } => write!(f, "place {} {x} {y}", kind.name()),
            Cmd::Remove { x, y } => write!(f, "remove {x} {y}"),
            Cmd::Name(n) => write!(f, "name {n}"),
            Cmd::Biome(b) => write!(f, "biome {}", b.name()),
            Cmd::Resize { w, h } => write!(f, "resize {w} {h}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_what_it_parses() {
        for line in [
            "fill ground 1 2 3 4",
            "fill air 1 2",
            "place oak 3 4",
            "remove 3 4",
            "name A B",
            "biome swamp",
            "resize 9 9",
        ] {
            assert_eq!(Cmd::parse(line).unwrap().to_string(), line);
        }
        assert!(Cmd::parse("fill lava 1 2").is_err());
        assert!(Cmd::parse("place oak 1").is_err());
    }

    #[test]
    fn keeps_one_spawn_and_clips_fills() {
        let mut lv = Level::new("t", 4, 4);
        for line in ["place spawn 0 0", "place spawn 2 2", "fill ground -1 3 99 1"] {
            Cmd::parse(line).unwrap().apply(&mut lv).unwrap();
        }
        assert_eq!(lv.spawn(), Some((2, 2)));
        assert_eq!(lv.entities.len(), 1);
        assert!((0..4).all(|x| lv.solid(x, 3)));
        assert!(Cmd::parse("fill ground 4 0").unwrap().apply(&mut lv).is_err());
    }
}
