//! Levels: what they are, how they are stored, and how they are edited.
//! No graphics and no dependencies, so every tool and test can use it.

mod cmd;
mod format;
mod kinds;
mod level;
mod lint;

pub use cmd::Cmd;
pub use kinds::{Biome, Kind, Tile};
pub use level::{Entity, Level};
pub use lint::lint;

/// Width and height of one tile, in game pixels.
pub const TILE: i32 = 16;
