//! A piece cut from a level: its tiles and what stands on them.

use crate::{Cmd, Entity, Kind, Level, Tag, Tile};

#[derive(Clone, PartialEq, Debug)]
pub struct Clip {
    pub w: i32,
    pub h: i32,
    /// Row by row. None where only the things were taken.
    pub tiles: Option<Vec<Tile>>,
    /// Places are counted from the corner of the piece.
    pub things: Vec<Entity>,
}

impl Clip {
    /// Everything in a rectangle.
    pub fn area(lv: &Level, [x, y, w, h]: [i32; 4]) -> Clip {
        let tiles = (y..y + h).flat_map(|ty| (x..x + w).map(move |tx| (tx, ty))).map(|(tx, ty)| lv.get(tx, ty));
        let inside = |e: &&Entity| (x..x + w).contains(&e.x) && (y..y + h).contains(&e.y);
        let things = lv.entities.iter().filter(inside).map(|e| Entity { x: e.x - x, y: e.y - y, ..*e });
        Clip { w, h, tiles: Some(tiles.collect()), things: things.collect() }
    }

    /// Only the things standing in these cells.
    pub fn things(lv: &Level, cells: &[(i32, i32)]) -> Clip {
        let all: Vec<Entity> = lv.entities.iter().filter(|e| cells.contains(&(e.x, e.y))).copied().collect();
        let (x, y) = (all.iter().map(|e| e.x).min().unwrap_or(0), all.iter().map(|e| e.y).min().unwrap_or(0));
        let (w, h) = (all.iter().map(|e| e.x - x + 1).max(), all.iter().map(|e| e.y - y + 1).max());
        let things = all.iter().map(|e| Entity { x: e.x - x, y: e.y - y, ..*e }).collect();
        Clip { w: w.unwrap_or(0), h: h.unwrap_or(0), tiles: None, things }
    }

    /// The edits that put it down with its corner at (x, y). A letter already
    /// used there is changed for a free one, and what there can only be one of
    /// stays where it is.
    pub fn put(&self, lv: &Level, x: i32, y: i32) -> Vec<Cmd> {
        let mut out = vec![];
        if let Some(tiles) = &self.tiles {
            for (row, line) in tiles.chunks(self.w.max(1) as usize).enumerate() {
                let mut from = 0;
                for run in line.chunk_by(|a, b| a == b) {
                    let (tx, ty, w) = (x + from, y + row as i32, run.len() as i32);
                    if tx < lv.w && ty < lv.h && tx + w > 0 && ty >= 0 {
                        out.push(Cmd::Fill { tile: run[0], x: tx, y: ty, w, h: 1 });
                    }
                    from += w;
                }
            }
        }
        for e in self.things.iter().filter(|e| lv.contains(e.x + x, e.y + y)) {
            if e.kind.single() && lv.find(e.kind).is_some() {
                continue;
            }
            let tag = match e.tag {
                Tag::Letter(c) if lv.way(c).is_some() => None,
                tag => Some(tag),
            };
            out.push(Cmd::Place { kind: e.kind, x: e.x + x, y: e.y + y, tag: tag.filter(|&t| t != Tag::None) });
        }
        out
    }
}

impl Kind {
    /// Of these a level has one at most.
    pub fn single(self) -> bool {
        matches!(self, Kind::Spawn | Kind::Campfire)
    }
}
