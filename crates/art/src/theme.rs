//! What changes from one country to the next, apart from the backdrop.

use crate::color::{hex, Ramp};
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
    /// Petal, petal in shade and heart, for each flower.
    pub blooms: [[Rgba; 3]; 6],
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
    blooms: [
        bloom(0xfffbef, 0xd9d8e6, 0xf6c445),
        bloom(0xf2604a, 0xb8324a, 0x3a1c2c),
        bloom(0x8fa8f5, 0x5a6fd0, 0xfff0b8),
        bloom(0xffd95a, 0xe59a3c, 0xb86a30),
        bloom(0xf5a8cc, 0xc8699f, 0xfff0b8),
        bloom(0xc7a2f2, 0x8a66c8, 0xffe9a0),
    ],
};

const SWAMP_THEME: Theme = Theme {
    turf: &MOSS,
    earth: &PEAT,
    rock: &MIRE_ROCK,
    wood: &MIRE_BARK,
    deep: hex(0x10161c),
    stones: 13,
    drape: 22,
    blooms: [
        bloom(0xf4f3dc, 0xb9c4b4, 0xd8c65a),
        bloom(0xe8b0c8, 0xa8709a, 0xf6eab0),
        bloom(0x8f9be8, 0x5a62b8, 0xe8e0a0),
        bloom(0xf2d154, 0xbf8f3a, 0x8a5a2c),
        bloom(0xd8e8d8, 0x8fb0a8, 0xf0e090),
        bloom(0xb48ae0, 0x74509f, 0xf0dc90),
    ],
};

pub fn theme(b: Biome) -> &'static Theme {
    match b {
        Biome::Meadow => &MEADOW_THEME,
        Biome::Swamp => &SWAMP_THEME,
    }
}
