//! Every picture in the game, painted in code at start-up.
//!
//! `Art` holds the sprites and backdrops, `Terrain` the ground of one level,
//! and `scene::compose` arranges them into a flat list of blits. A window
//! sends that list to the graphics card; `soft::render` draws it to memory.
//! Both show exactly the same pixels.

pub mod color;
mod foliage;
mod ground;
mod hero;
mod hut;
mod image;
mod logo;
mod marsh;
mod mire;
mod mire_sky;
mod nature;
mod noise;
pub mod palette;
mod props;
pub mod scene;
mod shape;
mod sheet;
mod sky;
pub mod soft;
mod terrain;
mod theme;

pub use image::Image;
pub use sheet::{Art, Id};
pub use terrain::{Terrain, CHUNK};
