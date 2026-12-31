//! The vocabulary of a level: tiles fill the grid, kinds stand on it.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Air,
    /// Solid earth. Grass grows wherever its top is open to the air.
    Ground,
    /// One-way platform: jump up through it, hold down and jump to drop.
    Plank,
    /// Brambles. Touching them sends the hero back to safe ground.
    Thorn,
    /// Murky water. Slows the hero, who can always kick back up out of it.
    Water,
    /// Air with earth behind it: the inside of a cave. No grass grows there.
    Hollow,
}

impl Tile {
    pub const ALL: [Tile; 6] = [Tile::Air, Tile::Ground, Tile::Plank, Tile::Thorn, Tile::Water, Tile::Hollow];

    pub fn name(self) -> &'static str {
        match self {
            Tile::Air => "air",
            Tile::Ground => "ground",
            Tile::Plank => "plank",
            Tile::Thorn => "thorn",
            Tile::Water => "water",
            Tile::Hollow => "hollow",
        }
    }

    /// The character used in level files.
    pub fn glyph(self) -> char {
        match self {
            Tile::Air => '.',
            Tile::Ground => '#',
            Tile::Plank => '=',
            Tile::Thorn => '^',
            Tile::Water => '~',
            Tile::Hollow => ':',
        }
    }

    pub fn from_name(s: &str) -> Option<Tile> {
        Self::ALL.into_iter().find(|t| t.name() == s)
    }

    pub fn from_glyph(c: char) -> Option<Tile> {
        Self::ALL.into_iter().find(|t| t.glyph() == c)
    }
}

/// Things placed in a level. Each stands on the bottom edge of its cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Spawn,
    Oak,
    Birch,
    Bush,
    Mushroom,
    Fence,
    Lantern,
    Runestone,
    Cottage,
    Cypress,
    Reeds,
    Log,
    Hut,
    /// A will o' the wisp. It floats here, now and then, and flees the hero.
    Wisp,
    /// Marsh gas. It bubbles, then burns for a moment.
    Vent,
    Spruce,
    /// A stave church, tarred black and hung with dragons.
    Stavkirke,
    /// A farm's storehouse, raised on pillars away from the mice.
    Stabbur,
    Longship,
    Cairn,
    /// One who stayed out until sunrise, and is stone, unless he hears music.
    Troll,
    /// Straw on a pole. It moves when nobody is looking.
    Scarecrow,
    /// A tree older than the valley's name, and not as deaf as it looks.
    Elder,
    /// What lies in the lake here, if anyone should call it. Its home is where
    /// a hero would stand to face it, over the water.
    Leviathan,
    Table,
    Shelf,
    Bed,
    Altar,
    /// A resting place. Lit, it is where items are changed and the fallen wake.
    Campfire,
    /// An old grave. Pipes played beside it wake whoever lies
    /// there. Once a ghost is taken in, its other graves give way.
    Grave,
    /// The way out of a room. Whoever drops into one is poured out of a
    /// waterfall elsewhere. Each has a letter; `world.links` joins them.
    Well,
    /// Where wells come out. Nobody goes back up one.
    Waterfall,
    /// Something to be found. Once it is, every other one like it gives
    /// way to a life.
    Item,
    /// The way out of a building, seen from inside. The way in is the building.
    Doorway,
}

impl Kind {
    pub const ALL: [Kind; 34] = [
        Kind::Spawn,
        Kind::Oak,
        Kind::Birch,
        Kind::Bush,
        Kind::Mushroom,
        Kind::Fence,
        Kind::Lantern,
        Kind::Runestone,
        Kind::Cottage,
        Kind::Cypress,
        Kind::Reeds,
        Kind::Log,
        Kind::Hut,
        Kind::Wisp,
        Kind::Vent,
        Kind::Spruce,
        Kind::Stavkirke,
        Kind::Stabbur,
        Kind::Longship,
        Kind::Cairn,
        Kind::Troll,
        Kind::Scarecrow,
        Kind::Elder,
        Kind::Leviathan,
        Kind::Table,
        Kind::Shelf,
        Kind::Bed,
        Kind::Altar,
        Kind::Campfire,
        Kind::Grave,
        Kind::Well,
        Kind::Waterfall,
        Kind::Item,
        Kind::Doorway,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Spawn => "spawn",
            Kind::Oak => "oak",
            Kind::Birch => "birch",
            Kind::Bush => "bush",
            Kind::Mushroom => "mushroom",
            Kind::Fence => "fence",
            Kind::Lantern => "lantern",
            Kind::Runestone => "runestone",
            Kind::Cottage => "cottage",
            Kind::Cypress => "cypress",
            Kind::Reeds => "reeds",
            Kind::Log => "log",
            Kind::Hut => "hut",
            Kind::Wisp => "wisp",
            Kind::Vent => "vent",
            Kind::Spruce => "spruce",
            Kind::Stavkirke => "stavkirke",
            Kind::Stabbur => "stabbur",
            Kind::Longship => "longship",
            Kind::Cairn => "cairn",
            Kind::Troll => "troll",
            Kind::Scarecrow => "scarecrow",
            Kind::Elder => "elder",
            Kind::Leviathan => "leviathan",
            Kind::Table => "table",
            Kind::Shelf => "shelf",
            Kind::Bed => "bed",
            Kind::Altar => "altar",
            Kind::Campfire => "campfire",
            Kind::Grave => "grave",
            Kind::Well => "well",
            Kind::Waterfall => "waterfall",
            Kind::Item => "item",
            Kind::Doorway => "doorway",
        }
    }

    /// Something people live, pray or keep their stores in. With a letter, it
    /// can be entered.
    pub fn building(self) -> bool {
        matches!(self, Kind::Cottage | Kind::Hut | Kind::Stavkirke | Kind::Stabbur)
    }

    /// How many tiles above its foot its door is.
    pub fn doorstep(self) -> i32 {
        if self == Kind::Hut {
            3
        } else {
            0
        }
    }

    /// The kind that passages out of this one lead to, if any do.
    pub fn leads_to(self, to: Kind) -> bool {
        match self {
            Kind::Well => to == Kind::Waterfall,
            Kind::Doorway => to.building(),
            _ => self.building() && to == Kind::Doorway,
        }
    }

    pub fn from_name(s: &str) -> Option<Kind> {
        // What some things were called at first, in levels made then.
        let s = match s {
            "barrow" => "grave",
            "door" => "well",
            _ => s,
        };
        Self::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// The kind of country a level lies in. It decides colours and backdrop.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome {
    Meadow,
    Swamp,
    Fjord,
    /// Within four walls, wherever they stand.
    Indoors,
}

impl Biome {
    pub const ALL: [Biome; 4] = [Biome::Meadow, Biome::Swamp, Biome::Fjord, Biome::Indoors];

    pub fn name(self) -> &'static str {
        match self {
            Biome::Meadow => "meadow",
            Biome::Swamp => "swamp",
            Biome::Fjord => "fjord",
            Biome::Indoors => "indoors",
        }
    }

    pub fn from_name(s: &str) -> Option<Biome> {
        Self::ALL.into_iter().find(|b| b.name() == s)
    }
}
