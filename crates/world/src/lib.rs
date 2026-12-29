//! Levels: what they are, how they are stored, and how they are edited.
//! No graphics and no dependencies, so every tool and test can use it.

mod cmd;
mod format;
mod kinds;
mod level;
mod links;
mod lint;
mod power;

pub use cmd::Cmd;
pub use kinds::{Biome, Kind, Tile};
pub use level::{Entity, Level};
pub use links::{End, Links};
pub use lint::lint;
pub use power::{Power, Powers};

/// Width and height of one tile, in game pixels.
pub const TILE: i32 = 16;
