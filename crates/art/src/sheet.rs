use crate::palette::{FLAME, WISP};
use crate::theme::theme;
use crate::{hero, hut, logo, marsh, mire, mire_sky, nature, props, sky, Image};
use world::{Biome, Kind};

/// Names for every picture that is not level terrain.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    Sky,
    Clouds,
    Peaks,
    Hills,
    Woods,
    Thicket,
    Beams,
    Glow,
    Tufts,
    Motes,
    Hero,
    Oak,
    Birch,
    Bush,
    Mushroom,
    Fence,
    Lantern,
    Runestone,
    Cottage,
    Dusk,
    Fen,
    FarTrees,
    MidTrees,
    NearTrees,
    Mist,
    MireTufts,
    Cypress,
    Reeds,
    Log,
    Hut,
    Water,
    Lilies,
    Flames,
    Bubbles,
    Ripples,
    Wisps,
    Ghostlight,
    Firelight,
    Logo,
}

impl Id {
    pub const ALL: [Id; 39] = [
        Id::Sky,
        Id::Clouds,
        Id::Peaks,
        Id::Hills,
        Id::Woods,
        Id::Thicket,
        Id::Beams,
        Id::Glow,
        Id::Tufts,
        Id::Motes,
        Id::Hero,
        Id::Oak,
        Id::Birch,
        Id::Bush,
        Id::Mushroom,
        Id::Fence,
        Id::Lantern,
        Id::Runestone,
        Id::Cottage,
        Id::Dusk,
        Id::Fen,
        Id::FarTrees,
        Id::MidTrees,
        Id::NearTrees,
        Id::Mist,
        Id::MireTufts,
        Id::Cypress,
        Id::Reeds,
        Id::Log,
        Id::Hut,
        Id::Water,
        Id::Lilies,
        Id::Flames,
        Id::Bubbles,
        Id::Ripples,
        Id::Wisps,
        Id::Ghostlight,
        Id::Firelight,
        Id::Logo,
    ];

    /// The picture for something placed in a level. The spawn has none.
    pub fn of(kind: Kind) -> Option<Id> {
        Some(match kind {
            Kind::Spawn => return None,
            Kind::Oak => Id::Oak,
            Kind::Birch => Id::Birch,
            Kind::Bush => Id::Bush,
            Kind::Mushroom => Id::Mushroom,
            Kind::Fence => Id::Fence,
            Kind::Lantern => Id::Lantern,
            Kind::Runestone => Id::Runestone,
            Kind::Cottage => Id::Cottage,
            Kind::Cypress => Id::Cypress,
            Kind::Reeds => Id::Reeds,
            Kind::Log => Id::Log,
            Kind::Hut => Id::Hut,
            Kind::Wisp => Id::Wisps,
            Kind::Vent => Id::Flames,
        })
    }

    /// Size of a single frame, for pictures that hold several.
    pub fn frame(self) -> Option<(i32, i32)> {
        Some(match self {
            Id::Hero => (hero::SIZE, hero::SIZE),
            Id::Cypress => (mire::TREE_W, mire::TREE_H),
            Id::Reeds => (mire::REED_W, 52),
            Id::Wisps => (marsh::WISP_S, marsh::WISP_S),
            Id::Flames => (marsh::FLAME_W, marsh::FLAME_H),
            _ => return None,
        })
    }

    fn paint(self) -> Image {
        match self {
            Id::Sky => sky::sky(),
            Id::Clouds => sky::clouds(),
            Id::Peaks => sky::peaks(),
            Id::Hills => sky::hills(),
            Id::Woods => sky::woods(),
            Id::Thicket => sky::thicket(),
            Id::Beams => sky::beams(),
            Id::Glow => sky::glow(),
            Id::Tufts => nature::tufts(theme(Biome::Meadow)),
            Id::Motes => props::motes(),
            Id::Hero => hero::sheet(),
            Id::Oak => nature::oak(),
            Id::Birch => nature::birch(),
            Id::Bush => nature::bush(),
            Id::Mushroom => nature::mushrooms(),
            Id::Fence => props::fence(),
            Id::Lantern => props::lantern(),
            Id::Runestone => props::runestone(),
            Id::Cottage => props::cottage(),
            Id::Dusk => mire_sky::dusk(),
            Id::Fen => mire_sky::fen(),
            Id::FarTrees => mire_sky::far_trees(),
            Id::MidTrees => mire_sky::mid_trees(),
            Id::NearTrees => mire_sky::near_trees(),
            Id::Mist => mire_sky::mist(),
            Id::MireTufts => nature::tufts(theme(Biome::Swamp)),
            Id::Cypress => mire::cypress(),
            Id::Reeds => mire::reeds(),
            Id::Log => mire::log(),
            Id::Hut => hut::hut(),
            Id::Water => marsh::water(),
            Id::Lilies => marsh::lilies(),
            Id::Flames => marsh::flames(),
            Id::Bubbles => marsh::bubbles(),
            Id::Ripples => marsh::ripples(),
            Id::Wisps => marsh::wisps(),
            Id::Ghostlight => marsh::halo(WISP[2], WISP[0], 112),
            Id::Firelight => marsh::halo(FLAME[3], FLAME[1], 160),
            Id::Logo => logo::logo(),
        }
    }
}

/// All pictures, painted once.
pub struct Art(Vec<Image>);

impl Art {
    pub fn paint() -> Art {
        Art(Id::ALL.into_iter().map(Id::paint).collect())
    }

    pub fn get(&self, id: Id) -> &Image {
        &self.0[id as usize]
    }
}
