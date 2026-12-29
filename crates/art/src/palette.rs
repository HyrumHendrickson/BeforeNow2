//! The whole colour scheme: a warm, late afternoon in early summer.
//! Shadows lean blue and violet, light leans gold.

use crate::color::hex;
use crate::image::Rgba;

pub const SKY: [Rgba; 11] = [
    hex(0x4a83b8),
    hex(0x5b95c4),
    hex(0x70a7ce),
    hex(0x87b8d6),
    hex(0x9fc8db),
    hex(0xb7d6dd),
    hex(0xcfe1da),
    hex(0xe4e8d2),
    hex(0xf3e9c6),
    hex(0xfbe3b4),
    hex(0xfdd9a2),
];
pub const CLOUD: [Rgba; 6] = [hex(0x9fb6d2), hex(0xb6c6dc), hex(0xd0d6e2), hex(0xe9e2dd), hex(0xfaf0dc), hex(0xfffaea)];
pub const HAZE: Rgba = hex(0xdfe6d0);
pub const PEAK: [Rgba; 5] = [hex(0x7c9dc0), hex(0x8eaecb), hex(0xa5c1d3), hex(0xc3d5d9), hex(0xe6ebdf)];

pub const MEADOW: [Rgba; 6] =
    [hex(0x3f7f62), hex(0x569668), hex(0x74ad6c), hex(0x95c272), hex(0xb7d480), hex(0xd6e39a)];
pub const WHEAT: [Rgba; 4] = [hex(0xb39a58), hex(0xcdb466), hex(0xe2cb7c), hex(0xf2e09c)];

pub const LEAF: [Rgba; 7] =
    [hex(0x173b3a), hex(0x1f5443), hex(0x2f7046), hex(0x4b8f47), hex(0x76ae4c), hex(0xa9cc5a), hex(0xdce67f)];
pub const BIRCH_LEAF: [Rgba; 6] =
    [hex(0x2b5a3f), hex(0x437a45), hex(0x6b9b4a), hex(0x9bbb52), hex(0xcbd668), hex(0xf0ec98)];

pub const GRASS: [Rgba; 7] =
    [hex(0x17423d), hex(0x1f5e44), hex(0x2f8048), hex(0x4ea34a), hex(0x7dc24f), hex(0xb0dc60), hex(0xe4f28c)];
pub const EARTH: [Rgba; 6] = [hex(0x2c1c2b), hex(0x432a35), hex(0x603d3f), hex(0x80554a), hex(0xa27354), hex(0xc49763)];
pub const DEEP: Rgba = hex(0x1b1828);
pub const ROCK: [Rgba; 6] = [hex(0x2f3346), hex(0x48505f), hex(0x667277), hex(0x88958e), hex(0xadb7a4), hex(0xd3d8bd)];
pub const BARK: [Rgba; 6] = [hex(0x2a1b28), hex(0x432b33), hex(0x61413c), hex(0x835c47), hex(0xa67d57), hex(0xc9a26f)];
pub const PALE_BARK: [Rgba; 5] = [hex(0x6b6a7c), hex(0x9a9a9f), hex(0xc6c3b8), hex(0xe6e0cd), hex(0xfaf5e2)];

pub const CLOAK: [Rgba; 6] = [hex(0x4a1530), hex(0x761d38), hex(0xa32c3f), hex(0xcc4540), hex(0xe86f4d), hex(0xf9a46c)];
pub const INK: Rgba = hex(0x26121f);
pub const GOLD: [Rgba; 3] = [hex(0xa8663a), hex(0xe5a94a), hex(0xffe08a)];
pub const LIGHT: Rgba = hex(0xffe9a8);
pub const RUNE: [Rgba; 2] = [hex(0x5fd0c0), hex(0xd2fff0)];

// The swamp: the sun going down behind mist. Shadows lean teal, light leans
// old gold, and anything uncanny is pale mint.

pub const DUSK: [Rgba; 10] = [
    hex(0x1f3a48),
    hex(0x294a55),
    hex(0x365d62),
    hex(0x47726d),
    hex(0x5d8877),
    hex(0x789e80),
    hex(0x98b288),
    hex(0xb9c48e),
    hex(0xd6d093),
    hex(0xe9d894),
];
pub const FOG: Rgba = hex(0xaabf98);
pub const MIRE_LEAF: [Rgba; 7] =
    [hex(0x10252b), hex(0x17363a), hex(0x204a45), hex(0x32624b), hex(0x527c4f), hex(0x82995a), hex(0xbdbd74)];
pub const DRAPE: [Rgba; 5] = [hex(0x2c4a47), hex(0x456358), hex(0x67816a), hex(0x92a37c), hex(0xc2c494)];
pub const MOSS: [Rgba; 7] =
    [hex(0x122b2f), hex(0x1b413c), hex(0x2a5b43), hex(0x44764a), hex(0x6b9250), hex(0x9cae5c), hex(0xd3cf7e)];
pub const PEAT: [Rgba; 6] = [hex(0x16171f), hex(0x24232b), hex(0x373135), hex(0x4d423d), hex(0x675645), hex(0x847050)];
pub const MIRE_ROCK: [Rgba; 6] =
    [hex(0x1e2a33), hex(0x31424a), hex(0x4a5e5e), hex(0x687c71), hex(0x8c9b83), hex(0xb7bf98)];
pub const MIRE_BARK: [Rgba; 6] =
    [hex(0x1a1a24), hex(0x2c2a33), hex(0x443d40), hex(0x62564e), hex(0x85755d), hex(0xad9a72)];
pub const MURK: [Rgba; 6] = [hex(0x0f1c20), hex(0x182a2a), hex(0x253b33), hex(0x3b5340), hex(0x647a4d), hex(0xb9bd76)];
pub const WISP: [Rgba; 4] = [hex(0x2f9a96), hex(0x62dcc0), hex(0xaaffd6), hex(0xf2fff2)];
/// Marsh gas burns blue at the foot and gold at the tip.
pub const GASFIRE: [Rgba; 4] = [hex(0x2c50b8), hex(0x3f86e0), hex(0x7cc4f2), hex(0xd2f2ff)];
pub const FLAME: [Rgba; 5] = [hex(0xa83a34), hex(0xe2683a), hex(0xf9a03f), hex(0xffd560), hex(0xfff6c4)];
