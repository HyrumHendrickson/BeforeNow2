//! Edits as data. The window, the command line and batch scripts all speak
//! this one language, so anything a person can do an agent can do too.

use crate::{format::ints, Biome, Clip, Entity, Kind, Level, Tag, Tile};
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
    /// Changes every joined tile of the kind found there.
    Flood {
        tile: Tile,
        x: i32,
        y: i32,
    },
    /// Some things take a last word: the one given, or the usual one.
    Place {
        kind: Kind,
        x: i32,
        y: i32,
        tag: Option<Tag>,
    },
    /// Changes the last word of whatever stands there.
    Set {
        x: i32,
        y: i32,
        tag: String,
    },
    Move {
        from: (i32, i32),
        to: (i32, i32),
    },
    Remove {
        x: i32,
        y: i32,
    },
    /// Takes away every tile and thing in a rectangle.
    Clear {
        area: [i32; 4],
    },
    Copy {
        area: [i32; 4],
        to: (i32, i32),
    },
    Name(String),
    Biome(Biome),
    Resize {
        w: i32,
        h: i32,
    },
    /// How much to add at the left, top, right and bottom.
    Grow([i32; 4]),
}

impl Cmd {
    pub const HELP: &'static str = "\
fill TILE X Y [W H]   paint a rectangle of tiles (one tile by default)
flood TILE X Y        change every joined tile of the kind found there
place KIND X Y [WHICH]
                      stand something on the bottom edge of a cell. WHICH is the
                      ghost in a grave, which item, or the letter of a well or
                      waterfall (the next free letter by default)
set X Y WHICH         change which ghost, item or letter it is
move X Y X2 Y2        move whatever stands in a cell to another
remove X Y            remove whatever stands in a cell
clear X Y W H         remove every tile and thing in a rectangle
copy X Y W H X2 Y2    copy a rectangle, tiles and things, to a new corner
name WORDS...         rename the level
biome BIOME           change its background: the country it lies in
resize W H            crop or extend right and down
grow L T R B          add columns and rows at each side; less than 0 takes away";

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
            "flood" => {
                let tile = words.next().and_then(Tile::from_name).ok_or_else(bad)?;
                let [x, y] = ints(words).ok_or_else(bad)?;
                Cmd::Flood { tile, x, y }
            }
            "place" => {
                let kind = words.next().and_then(Kind::from_name).ok_or_else(bad)?;
                let mut v: Vec<&str> = words.collect();
                let tag = if v.len() == 3 { v.pop() } else { None };
                let tag = tag.map(|w| Tag::parse(kind, w).ok_or_else(bad)).transpose()?;
                let [x, y] = ints(v.into_iter()).ok_or_else(bad)?;
                Cmd::Place { kind, x, y, tag }
            }
            "set" => {
                let v: Vec<&str> = words.collect();
                let [x, y, tag] = v[..] else { return Err(bad()) };
                let [x, y] = ints([x, y].into_iter()).ok_or_else(bad)?;
                Cmd::Set { x, y, tag: tag.into() }
            }
            "move" => {
                let [x, y, x2, y2] = ints(words).ok_or_else(bad)?;
                Cmd::Move { from: (x, y), to: (x2, y2) }
            }
            "remove" => {
                let [x, y] = ints(words).ok_or_else(bad)?;
                Cmd::Remove { x, y }
            }
            "clear" => Cmd::Clear { area: ints(words).ok_or_else(bad)? },
            "copy" => {
                let [x, y, w, h, x2, y2] = ints(words).ok_or_else(bad)?;
                Cmd::Copy { area: [x, y, w, h], to: (x2, y2) }
            }
            "name" => Cmd::Name(words.collect::<Vec<_>>().join(" ")),
            "biome" => Cmd::Biome(words.next().and_then(Biome::from_name).ok_or_else(bad)?),
            "resize" => {
                let [w, h] = ints(words).ok_or_else(bad)?;
                Cmd::Resize { w, h }
            }
            "grow" => Cmd::Grow(ints(words).ok_or_else(bad)?),
            _ => return Err(bad()),
        };
        Ok(cmd)
    }
}

mod apply;

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cmd::Fill { tile, x, y, w: 1, h: 1 } => write!(f, "fill {} {x} {y}", tile.name()),
            Cmd::Fill { tile, x, y, w, h } => write!(f, "fill {} {x} {y} {w} {h}", tile.name()),
            Cmd::Flood { tile, x, y } => write!(f, "flood {} {x} {y}", tile.name()),
            Cmd::Place { kind, x, y, tag: Some(t) } => write!(f, "place {} {x} {y} {t}", kind.name()),
            Cmd::Place { kind, x, y, .. } => write!(f, "place {} {x} {y}", kind.name()),
            Cmd::Set { x, y, tag } => write!(f, "set {x} {y} {tag}"),
            Cmd::Move { from: (x, y), to: (x2, y2) } => write!(f, "move {x} {y} {x2} {y2}"),
            Cmd::Remove { x, y } => write!(f, "remove {x} {y}"),
            Cmd::Clear { area: [x, y, w, h] } => write!(f, "clear {x} {y} {w} {h}"),
            Cmd::Copy { area: [x, y, w, h], to: (x2, y2) } => write!(f, "copy {x} {y} {w} {h} {x2} {y2}"),
            Cmd::Name(n) => write!(f, "name {n}"),
            Cmd::Biome(b) => write!(f, "biome {}", b.name()),
            Cmd::Resize { w, h } => write!(f, "resize {w} {h}"),
            Cmd::Grow([l, t, r, b]) => write!(f, "grow {l} {t} {r} {b}"),
        }
    }
}

#[cfg(test)]
mod tests;
