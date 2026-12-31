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
}

impl Tile {
    pub const ALL: [Tile; 5] = [Tile::Air, Tile::Ground, Tile::Plank, Tile::Thorn, Tile::Water];

    pub fn name(self) -> &'static str {
        match self {
            Tile::Air => "air",
            Tile::Ground => "ground",
            Tile::Plank => "plank",
            Tile::Thorn => "thorn",
            Tile::Water => "water",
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
    /// One who stayed out until sunrise, and is stone.
    Troll,
    /// A resting place. Lit, it is where items are changed and the fallen wake.
    Campfire,
    /// An old grave. Pipes played beside it wake whoever lies there.
    Grave,
    /// The way out of a room. Whoever drops into one is poured out of a
    /// waterfall elsewhere. Each has a letter; `world.links` joins them.
    Well,
    /// Where wells come out. Nobody goes back up one.
    Waterfall,
}

impl Kind {
    pub const ALL: [Kind; 25] = [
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
        Kind::Campfire,
        Kind::Grave,
        Kind::Well,
        Kind::Waterfall,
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
            Kind::Campfire => "campfire",
            Kind::Grave => "grave",
            Kind::Well => "well",
            Kind::Waterfall => "waterfall",
        }
    }

    /// Whether it is one side of a passage, and so has a letter.
    pub fn lettered(self) -> bool {
        matches!(self, Kind::Well | Kind::Waterfall)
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
}

impl Biome {
    pub const ALL: [Biome; 3] = [Biome::Meadow, Biome::Swamp, Biome::Fjord];

    pub fn name(self) -> &'static str {
        match self {
            Biome::Meadow => "meadow",
            Biome::Swamp => "swamp",
            Biome::Fjord => "fjord",
        }
    }

    pub fn from_name(s: &str) -> Option<Biome> {
        Self::ALL.into_iter().find(|b| b.name() == s)
    }
}
