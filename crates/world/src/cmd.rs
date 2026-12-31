//! Edits as data. The window, the command line and batch scripts all speak
//! this one language, so anything a person can do an agent can do too.

use crate::{
    format::{ints, letter},
    Biome, Entity, Kind, Level, Power, Tile,
};
use std::fmt;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Cmd {
    Fill {
        tile: Tile,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    },
    /// Wells and waterfalls take a letter: the one given, or the next one free.
    Place {
        kind: Kind,
        x: i32,
        y: i32,
        letter: Option<char>,
    },
    Remove {
        x: i32,
        y: i32,
    },
    Name(String),
    Biome(Biome),
    Ghost(Power),
    Resize {
        w: i32,
        h: i32,
    },
}

impl Cmd {
    pub const HELP: &'static str = "\
fill TILE X Y [W H]   paint a rectangle of tiles (one tile by default)
place KIND X Y        stand something on the bottom edge of a cell
place well X Y [A]    a way out, lettered a to z (the next free letter by default)
place waterfall X Y [A]
                      where a well elsewhere comes out, lettered in the same way
remove X Y            remove whatever stands in a cell
name WORDS...         rename the level
biome BIOME           change the country it lies in
ghost POWER           what the ghost in its grave has to give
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
                let mut v: Vec<&str> = words.collect();
                let named = (kind.lettered() && v.len() == 3).then(|| v.pop()).flatten();
                let letter = named.map(|w| letter(w).ok_or_else(bad)).transpose()?;
                let [x, y] = ints(v.into_iter()).ok_or_else(bad)?;
                Cmd::Place { kind, x, y, letter }
            }
            "remove" => {
                let [x, y] = ints(words).ok_or_else(bad)?;
                Cmd::Remove { x, y }
            }
            "name" => Cmd::Name(words.collect::<Vec<_>>().join(" ")),
            "biome" => Cmd::Biome(words.next().and_then(Biome::from_name).ok_or_else(bad)?),
            "ghost" => Cmd::Ghost(words.next().and_then(Power::from_name).ok_or_else(bad)?),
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
            Cmd::Place { kind, x, y, letter } => {
                if !lv.contains(x, y) {
                    return Err(outside(x, y));
                }
                // One thing per cell, and only one of some things per level.
                let single = matches!(kind, Kind::Spawn | Kind::Campfire | Kind::Grave);
                let clash = |e: &Entity| {
                    (e.x, e.y) == (x, y) || (single && e.kind == kind) || (letter.is_some() && e.letter == letter)
                };
                lv.entities.retain(|e| !clash(e));
                let free = || ('a'..='z').find(|&c| lv.way(c).is_none());
                let letter = if kind.lettered() { letter.or_else(free) } else { None };
                if kind.lettered() && letter.is_none() {
                    return Err("all 26 letters are in use".into());
                }
                lv.entities.push(Entity { kind, x, y, letter });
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
            Cmd::Ghost(p) => lv.ghost = Some(p),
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
            Cmd::Place { kind, x, y, letter: Some(c) } => write!(f, "place {} {x} {y} {c}", kind.name()),
            Cmd::Place { kind, x, y, .. } => write!(f, "place {} {x} {y}", kind.name()),
            Cmd::Remove { x, y } => write!(f, "remove {x} {y}"),
            Cmd::Name(n) => write!(f, "name {n}"),
            Cmd::Biome(b) => write!(f, "biome {}", b.name()),
            Cmd::Ghost(p) => write!(f, "ghost {}", p.name()),
            Cmd::Resize { w, h } => write!(f, "resize {w} {h}"),
        }
    }
}

#[cfg(test)]
mod tests;
