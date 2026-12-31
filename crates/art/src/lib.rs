//! Every picture in the game, painted in code at start-up.
//!
//! `Art` holds the sprites and backdrops, `Terrain` the ground of one level,
//! and `scene::compose` arranges them into a `Frame`: a flat list of blits. A window
//! sends that list to the graphics card; `soft::render` draws it to memory.
//! Both show exactly the same pixels.

mod cave;
pub mod color;
mod elder;
mod fjord;
mod fjord_sky;
mod flare;
mod foliage;
mod gear;
mod ghost;
mod grave;
mod ground;
mod hero;
mod hut;
mod image;
mod indoors;
mod leviathan;
mod logo;
mod marsh;
mod mire;
mod mire_sky;
mod nature;
mod noise;
mod norse;
pub mod palette;
mod props;
mod relics;
mod rubble;
mod scarecrow;
pub mod scene;
mod shape;
mod sheet;
mod sky;
pub mod soft;
mod stavkirke;
mod terrain;
mod theme;
mod troll;
mod waterfall;
mod well;

pub use gear::{HEART, ICON, RIPENING, SPELLS, STAGES};
pub use ghost::{GHOST_H, MIDDLE};
pub use image::Image;
pub use sheet::{Art, Id};
pub use terrain::{Terrain, CHUNK};
