use crate::{Biome, Item, Kind, Power, Tag, Tile};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entity {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub tag: Tag,
}

impl Entity {
    /// The letter on a well, a waterfall or a door.
    pub fn letter(&self) -> Option<char> {
        if let Tag::Letter(c) = self.tag {
            Some(c)
        } else {
            None
        }
    }

    /// Who lies in this grave.
    pub fn ghost(&self) -> Option<Power> {
        if let Tag::Ghost(p) = self.tag {
            Some(p)
        } else {
            None
        }
    }

    /// The cell where someone at its door stands.
    pub fn door(&self) -> (i32, i32) {
        (self.x, self.y - self.kind.doorstep())
    }

    pub fn item(&self) -> Option<Item> {
        if let Tag::Item(i) = self.tag {
            Some(i)
        } else {
            None
        }
    }
}

/// A grid of tiles plus the things standing on it. (0, 0) is top left.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Level {
    pub name: String,
    pub biome: Biome,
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

    /// Whether there is earth behind this cell. Whatever lies in a cave, such
    /// as water or a plank, has the cave's wall behind it.
    pub fn walled(&self, x: i32, y: i32) -> bool {
        let t = self.get(x, y);
        if matches!(t, Tile::Air | Tile::Ground) {
            return t == Tile::Ground;
        }
        let ends_in_cave = |dx: i32, dy: i32| {
            let mut run = (1..=Level::MAX_SIDE).map(|n| self.get(x + dx * n, y + dy * n)).skip_while(|&n| n == t);
            run.next() == Some(Tile::Hollow)
        };
        t == Tile::Hollow || ends_in_cave(0, -1) || ends_in_cave(-1, 0) || ends_in_cave(1, 0)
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

    /// The wells, waterfalls and doors, with their letters.
    pub fn ways(&self) -> impl Iterator<Item = (char, &Entity)> {
        self.entities.iter().filter_map(|e| Some((e.letter()?, e)))
    }

    pub fn way(&self, letter: char) -> Option<&Entity> {
        self.ways().find(|w| w.0 == letter).map(|w| w.1)
    }

    /// What stands in a cell.
    pub fn at(&self, x: i32, y: i32) -> Option<&Entity> {
        self.entities.iter().find(|e| (e.x, e.y) == (x, y))
    }

    /// Adds rows and columns at each side, or takes them away if less than 0.
    pub fn grow(&mut self, [left, top, right, bottom]: [i32; 4]) {
        let mut next = Level::new(&self.name, self.w + left + right, self.h + top + bottom);
        for y in 0..next.h {
            for x in 0..next.w {
                // What was already there runs on to the new edge.
                let (ox, oy) = (x - left, y - top);
                let t = if oy < 0 { Tile::Air } else { self.get_clamped(ox, oy) };
                next.set(x, y, t);
            }
        }
        next.biome = self.biome;
        let moved = self.entities.iter().map(|e| Entity { x: e.x + left, y: e.y + top, ..*e });
        next.entities = moved.filter(|e| next.contains(e.x, e.y)).collect();
        *self = next;
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        let mut next = Level::new(&self.name, w, h);
        for y in 0..next.h {
            for x in 0..next.w {
                next.set(x, y, self.get(x, y));
            }
        }
        next.biome = self.biome;
        next.entities = self.entities.iter().copied().filter(|e| next.contains(e.x, e.y)).collect();
        *self = next;
    }
}
