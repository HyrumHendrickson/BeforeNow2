//! How the hero moves. Pure and deterministic: same level and same inputs
//! give the same result, which is what lets tools and tests play the game.

mod body;
mod boomerang;
mod fireball;
pub mod foe;
mod gas;
mod hero;
mod journey;
mod reach;
mod saved;
pub mod tune;
mod wisp;

pub use boomerang::Boomerang;
pub use fireball::Fireball;
pub use gas::{gas, vent_surface, Gas};
pub use hero::{Hero, Input};
pub use journey::{Deed, Event, Find, Journey, Near, Risen, Stands};
pub use reach::{unreached, Reach};
pub use saved::Saved;
pub use wisp::Wisp;
