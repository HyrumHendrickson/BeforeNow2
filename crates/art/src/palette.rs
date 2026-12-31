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
pub const STEEL: [Rgba; 5] = [hex(0x3a4458), hex(0x6d7b90), hex(0xa7b6c2), hex(0xdbe6e6), hex(0xffffff)];
pub const RUNE: [Rgba; 2] = [hex(0x5fd0c0), hex(0xd2fff0)];

// The swamp: deep night, with a moon somewhere above the mist. Shadows lean
// blue-green, and anything uncanny is pale mint. Leaves and earth keep the
// colours they have by candlelight; the dark is laid over them.

pub const GLOOM: [Rgba; 10] = [
    hex(0x060d1a),
    hex(0x081220),
    hex(0x0a1727),
    hex(0x0d1d2e),
    hex(0x112435),
    hex(0x162c3d),
    hex(0x1c3545),
    hex(0x23404e),
    hex(0x2b4b57),
    hex(0x355860),
];
pub const FOG: Rgba = hex(0x1b3442);
pub const MIRE_LEAF: [Rgba; 7] =
    [hex(0x0d2128), hex(0x133035), hex(0x1b413f), hex(0x2a5645), hex(0x456d49), hex(0x6d8753), hex(0x9fa66b)];
pub const DRAPE: [Rgba; 5] = [hex(0x213d3c), hex(0x34514b), hex(0x4e6a5a), hex(0x6f8669), hex(0x93a17e)];
pub const MOSS: [Rgba; 7] =
    [hex(0x0f262b), hex(0x173a37), hex(0x24513e), hex(0x3a6944), hex(0x5c824a), hex(0x869b55), hex(0xb5b874)];
pub const PEAT: [Rgba; 6] = [hex(0x13141c), hex(0x1f1e27), hex(0x2f2a30), hex(0x423937), hex(0x594a3e), hex(0x726048)];
pub const MIRE_ROCK: [Rgba; 6] =
    [hex(0x19252e), hex(0x293943), hex(0x3e5255), hex(0x576c66), hex(0x768776), hex(0x9aa689)];
pub const MIRE_BARK: [Rgba; 6] =
    [hex(0x161620), hex(0x25242d), hex(0x393439), hex(0x524945), hex(0x706353), hex(0x918365)];
pub const MURK: [Rgba; 6] = [hex(0x0b161c), hex(0x122224), hex(0x1c2f2c), hex(0x2d4237), hex(0x4c6242), hex(0x8d9765)];
pub const WISP: [Rgba; 4] = [hex(0x2f9a96), hex(0x62dcc0), hex(0xaaffd6), hex(0xf2fff2)];
/// Falling water, from its hollows to its foam. The same in every country.
pub const FALLS: [Rgba; 6] = [hex(0x2c5f8a), hex(0x3f80aa), hex(0x62a6c6), hex(0x96cddd), hex(0xc9ebee), hex(0xf6fffb)];
/// Marsh gas burns blue at the foot and gold at the tip.
pub const GASFIRE: [Rgba; 4] = [hex(0x2c50b8), hex(0x3f86e0), hex(0x7cc4f2), hex(0xd2f2ff)];
pub const FLAME: [Rgba; 5] = [hex(0xa83a34), hex(0xe2683a), hex(0xf9a03f), hex(0xffd560), hex(0xfff6c4)];

// The fjord: a clear winter night. Shadows lean indigo, light is the cold
// green of the sky, and every window is warm.

pub const NIGHT: [Rgba; 9] = [
    hex(0x0a0d2b),
    hex(0x0e143a),
    hex(0x131e4a),
    hex(0x192c5a),
    hex(0x203d69),
    hex(0x2a5277),
    hex(0x3a6a85),
    hex(0x528692),
    hex(0x77a59f),
];
/// From the sharp lower hem of the lights up to where they fade out.
pub const AURORA: [Rgba; 7] =
    [hex(0xe4ffc8), hex(0x9dffae), hex(0x55f0a0), hex(0x35cfae), hex(0x3f95c4), hex(0x7a62cc), hex(0xb25cc4)];
pub const CRAG: [Rgba; 5] = [hex(0x141b3d), hex(0x1f2c54), hex(0x30446e), hex(0x486289), hex(0x6985a4)];
pub const SNOW: [Rgba; 7] =
    [hex(0x2a3a72), hex(0x446099), hex(0x6d8fc0), hex(0x9dbcdb), hex(0xc6ddec), hex(0xe5f2f6), hex(0xffffff)];
pub const SLATE: [Rgba; 6] = [hex(0x151a30), hex(0x222944), hex(0x343d59), hex(0x4a546e), hex(0x646f85), hex(0x87919f)];
pub const GNEISS: [Rgba; 6] =
    [hex(0x232a42), hex(0x3a4560), hex(0x58657e), hex(0x7b889b), hex(0xa3aeb8), hex(0xcfd6d8)];
pub const SPRUCE: [Rgba; 5] = [hex(0x0b1a2c), hex(0x112a3a), hex(0x1a3f47), hex(0x28574f), hex(0x41745c)];
pub const TAR: [Rgba; 6] = [hex(0x16111d), hex(0x2a1d29), hex(0x452e2f), hex(0x654635), hex(0x8a6540), hex(0xb48f5c)];
pub const COLD: [Rgba; 6] = [hex(0x0b1533), hex(0x122549), hex(0x1b3a60), hex(0x2a5a78), hex(0x4f9a98), hex(0xc4f5da)];

// What is older than any country: hide the colour of deep water, and the
// bruised violet of whatever is soft in it. Its eyes are the mint of all that
// is uncanny.
pub const ABYSS: [Rgba; 7] =
    [hex(0x080c18), hex(0x101c2c), hex(0x182f3f), hex(0x23474f), hex(0x35655f), hex(0x568a72), hex(0x92b98a)];
pub const BRUISE: [Rgba; 5] = [hex(0x1a1026), hex(0x35203f), hex(0x5a3557), hex(0x8a5a78), hex(0xc79aa6)];

/// Leaves on the turn, and when they have turned.
pub const TURNING: [Rgba; 7] =
    [hex(0x2a3a30), hex(0x45552f), hex(0x6f7030), hex(0xa08a34), hex(0xcfab40), hex(0xecca5c), hex(0xfbea98)];
pub const AUTUMN: [Rgba; 7] =
    [hex(0x35242c), hex(0x5e3a2c), hex(0x8d562a), hex(0xbc7a2e), hex(0xdd9f3e), hex(0xf0c25c), hex(0xfbe59a)];
