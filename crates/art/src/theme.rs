//! What changes from one country to the next, apart from the backdrop.

use crate::color::{fade, hex, Ramp};
use crate::image::Rgba;
use crate::palette::*;
use world::Biome;

pub struct Theme {
    pub turf: &'static Ramp,
    pub earth: &'static Ramp,
    pub rock: &'static Ramp,
    pub wood: &'static Ramp,
    pub deep: Rgba,
    /// One clod of earth in this many is a stone.
    pub stones: u32,
    /// How far roots and moss hang from an overhang, in pixels.
    pub drape: u32,
    /// Overhangs carry icicles in place of roots.
    pub ice: bool,
    /// Laid floors: boards along the top of the earth, and nothing growing.
    pub boards: bool,
    /// Petal, petal in shade and heart, for each flower.
    pub blooms: [[Rgba; 3]; 6],
    /// What the dark looks like where no light falls, if it is dark here. Its
    /// opacity is how little can be seen. Light needs nothing more: whatever
    /// shines anywhere already pushes it back.
    pub dark: Option<Rgba>,
}

const fn bloom(petal: u32, shade: u32, heart: u32) -> [Rgba; 3] {
    [hex(petal), hex(shade), hex(heart)]
}

const MEADOW_THEME: Theme = Theme {
    turf: &GRASS,
    earth: &EARTH,
    rock: &ROCK,
    wood: &BARK,
    deep: DEEP,
    stones: 7,
    drape: 9,
    ice: false,
    boards: false,
    blooms: [
        bloom(0xfffbef, 0xd9d8e6, 0xf6c445),
        bloom(0xf2604a, 0xb8324a, 0x3a1c2c),
        bloom(0x8fa8f5, 0x5a6fd0, 0xfff0b8),
        bloom(0xffd95a, 0xe59a3c, 0xb86a30),
        bloom(0xf5a8cc, 0xc8699f, 0xfff0b8),
        bloom(0xc7a2f2, 0x8a66c8, 0xffe9a0),
    ],
    dark: None,
};

const SWAMP_THEME: Theme = Theme {
    turf: &MOSS,
    earth: &PEAT,
    rock: &MIRE_ROCK,
    wood: &MIRE_BARK,
    deep: hex(0x10161c),
    stones: 13,
    drape: 22,
    ice: false,
    boards: false,
    blooms: [
        bloom(0xf4f3dc, 0xb9c4b4, 0xd8c65a),
        bloom(0xe8b0c8, 0xa8709a, 0xf6eab0),
        bloom(0x8f9be8, 0x5a62b8, 0xe8e0a0),
        bloom(0xf2d154, 0xbf8f3a, 0x8a5a2c),
        bloom(0xd8e8d8, 0x8fb0a8, 0xf0e090),
        bloom(0xb48ae0, 0x74509f, 0xf0dc90),
    ],
    dark: Some(fade(hex(0x050b16), 218)),
};

const FJORD_THEME: Theme = Theme {
    turf: &SNOW,
    earth: &SLATE,
    rock: &GNEISS,
    wood: &TAR,
    deep: hex(0x0b0e1e),
    stones: 4,
    drape: 15,
    ice: true,
    boards: false,
    // Heather that kept its colour, frost flowers, and a little cotton grass.
    blooms: [
        bloom(0xf6fbff, 0xb4cbe6, 0xdff3ff),
        bloom(0xd9a0e0, 0x9563b4, 0xf6e2ff),
        bloom(0xc08ade, 0x7a52a8, 0xf0d8ff),
        bloom(0xf4ecd2, 0xc0b49c, 0xe0c070),
        bloom(0xe0b4e8, 0xa070bc, 0xfff0ff),
        bloom(0xb87ad2, 0x70489c, 0xf0d0ff),
    ],
    dark: None,
};

const INDOORS_THEME: Theme = Theme {
    turf: &BARK,
    earth: &TAR,
    rock: &ROCK,
    wood: &BARK,
    deep: hex(0x0d0a10),
    stones: 211,
    drape: 0,
    ice: false,
    boards: true,
    blooms: MEADOW_THEME.blooms,
    dark: Some(fade(hex(0x0d0812), 128)),
};

pub fn theme(b: Biome) -> &'static Theme {
    match b {
        Biome::Meadow => &MEADOW_THEME,
        Biome::Swamp => &SWAMP_THEME,
        Biome::Fjord => &FJORD_THEME,
        Biome::Indoors => &INDOORS_THEME,
    }
}
