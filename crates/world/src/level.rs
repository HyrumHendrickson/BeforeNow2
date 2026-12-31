use crate::{Biome, Kind, Power, Tile};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entity {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    /// The letter on a well or a waterfall. Nothing else has one.
    pub letter: Option<char>,
}

/// A grid of tiles plus the things standing on it. (0, 0) is top left.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Level {
    pub name: String,
    pub biome: Biome,
    /// What the ghost in this level's grave has to give.
    pub ghost: Option<Power>,
    pub w: i32,
    pub h: i32,
    tiles: Vec<Tile>,
    pub entities: Vec<Entity>,
}

impl Level {
    pub const MAX_SIDE: i32 = 1024;

    pub fn new(name: &str, w: i32, h: i32) -> Level {
        let (w, h) = (w.clamp(1, Self::MAX_SIDE), h.clamp(1, Self::MAX_SIDE));
        Level {
            name: name.into(),
            biome: Biome::Meadow,
            ghost: None,
            w,
            h,
            tiles: vec![Tile::Air; (w * h) as usize],
            entities: vec![],
        }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    /// Cells outside the level read as air.
    pub fn get(&self, x: i32, y: i32) -> Tile {
        if self.contains(x, y) {
            self.tiles[(y * self.w + x) as usize]
        } else {
            Tile::Air
        }
    }

    /// Like `get`, but the border tiles repeat forever. Used for painting.
    pub fn get_clamped(&self, x: i32, y: i32) -> Tile {
        self.get(x.clamp(0, self.w - 1), y.clamp(0, self.h - 1))
    }

    pub fn set(&mut self, x: i32, y: i32, t: Tile) {
        if self.contains(x, y) {
            self.tiles[(y * self.w + x) as usize] = t;
        }
    }

    /// Solid from every side. The left and right borders are walls.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        x < 0 || x >= self.w || self.get(x, y) == Tile::Ground
    }

    /// Something to stand on: earth or a plank.
    pub fn floor(&self, x: i32, y: i32) -> bool {
        matches!(self.get(x, y), Tile::Ground | Tile::Plank)
    }

    /// The topmost row of the water that fills this cell, if any does.
    pub fn water_top(&self, x: i32, y: i32) -> Option<i32> {
        (self.get(x, y) == Tile::Water)
            .then(|| (0..=y).rev().take_while(|&r| self.get(x, r) == Tile::Water).last().unwrap_or(y))
    }

    pub fn spawn(&self) -> Option<(i32, i32)> {
        self.find(Kind::Spawn)
    }

    /// Where the first thing of this kind stands.
    pub fn find(&self, kind: Kind) -> Option<(i32, i32)> {
        self.entities.iter().find(|e| e.kind == kind).map(|e| (e.x, e.y))
    }

    /// The wells and waterfalls, with their letters.
    pub fn ways(&self) -> impl Iterator<Item = (char, &Entity)> {
        self.entities.iter().filter_map(|e| Some((e.letter?, e)))
    }

    pub fn way(&self, letter: char) -> Option<&Entity> {
        self.ways().find(|w| w.0 == letter).map(|w| w.1)
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        let mut next = Level::new(&self.name, w, h);
        for y in 0..next.h {
            for x in 0..next.w {
                next.set(x, y, self.get(x, y));
            }
        }
        next.biome = self.biome;
        next.ghost = self.ghost;
        next.entities = self.entities.iter().copied().filter(|e| next.contains(e.x, e.y)).collect();
        *self = next;
    }
}
