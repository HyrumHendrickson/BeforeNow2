//! Levels: what they are, how they are stored, and how they are edited.
//! No graphics and no dependencies, so every tool and test can use it.

mod clip;
mod cmd;
mod format;
mod item;
mod kinds;
mod level;
mod links;
mod lint;
mod power;
mod spell;
mod tag;

pub use clip::Clip;
pub use cmd::Cmd;
pub use item::{Item, Items};
pub use kinds::{Biome, Kind, Tile};
pub use level::{Entity, Level};
pub use links::{End, Links};
pub use lint::{lint, Issue};
pub use power::{Power, Powers};
pub use spell::{Spell, Spells};
pub use tag::Tag;

/// Width and height of one tile, in game pixels.
pub const TILE: i32 = 16;
