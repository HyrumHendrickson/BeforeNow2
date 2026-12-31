//! Sitting as the sun found him. The head is shared with the one who walks.

use crate::color::hex;
use crate::color::step;
use crate::fjord::snowfall_on;
use crate::image::Image;
use crate::noise::{clods, rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, fill, limb, Pt};

/// What his face is doing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mood {
    Stone,
    Awake,
    Roaring,
    Spent,
}

/// Where the middle of the skull is in the picture of the statue.
pub(super) const SKULL: (i32, i32) = (70, 45);

/// One rounded mass of the troll, outlined so that limbs stay limbs.
pub(super) fn mass(img: &mut Image, pts: &[Pt], bias: f32, seed: u32) {
    let mut one = Image::new(img.w, img.h);
    fill(&mut one, &curve(pts), |x, y, u, v| {
        let c = clods(x as f32, y as f32, 17.0, seed);
        let crack = if c.inside < 0.45 && c.id % 2 == 0 { 0.16 } else { 0.0 };
        let grain = (smooth(x as f32 / 5.0, y as f32 / 4.0, FAR, seed + 1) - 0.5) * 0.24;
        step(&GNEISS, (0.88 - u * 0.40 - v * 0.44 + grain - crack + bias).clamp(0.02, 0.98))
    });
    one.outline(CRAG[0]);
    img.stamp(&one, 0, 0);
}

/// He sat down to rest, and the sun came up.
pub fn statue() -> Image {
    let mut img = Image::new(134, 122);
    let m = &mut img;
    // The great back, the far knee, the near leg and foot.
    mass(
        m,
        &[(16.0, 124.0), (8.0, 92.0), (18.0, 60.0), (42.0, 44.0), (72.0, 50.0), (88.0, 78.0), (90.0, 124.0)],
        -0.12,
        1040,
    );
    mass(m, &[(76.0, 124.0), (80.0, 92.0), (94.0, 80.0), (110.0, 88.0), (114.0, 124.0)], -0.10, 1042);
    mass(m, &[(52.0, 124.0), (56.0, 96.0), (74.0, 80.0), (94.0, 88.0), (98.0, 108.0), (98.0, 124.0)], 0.0, 1044);
    mass(m, &[(84.0, 124.0), (86.0, 112.0), (104.0, 108.0), (122.0, 114.0), (124.0, 124.0)], 0.08, 1046);
    // One long arm thrown round the knees, and a heavy hand.
    mass(
        m,
        &[
            (22.0, 70.0),
            (34.0, 62.0),
            (48.0, 78.0),
            (68.0, 94.0),
            (90.0, 92.0),
            (92.0, 102.0),
            (66.0, 108.0),
            (38.0, 96.0),
        ],
        0.06,
        1048,
    );
    mass(m, &[(86.0, 90.0), (98.0, 88.0), (108.0, 94.0), (108.0, 104.0), (96.0, 108.0), (86.0, 103.0)], 0.12, 1050);
    for x in [95, 100, 105] {
        m.rect(x, 99, 1, 7, CRAG[0]);
    }
    head(m, Mood::Stone);
    moss(m);
    snowfall_on(m, 7.0, 1062);
    sprig(m);
    img
}

/// Skull, ear, heavy brow, and the nose of a much larger creature.
pub(super) fn head(m: &mut Image, mood: Mood) {
    mass(
        m,
        &[
            (44.0, 58.0),
            (40.0, 36.0),
            (50.0, 20.0),
            (70.0, 14.0),
            (88.0, 22.0),
            (94.0, 42.0),
            (92.0, 62.0),
            (78.0, 74.0),
            (56.0, 72.0),
        ],
        0.10,
        1052,
    );
    mass(m, &[(48.0, 44.0), (32.0, 28.0), (30.0, 40.0), (38.0, 54.0), (50.0, 56.0)], 0.02, 1054);
    // Hollow eyes. In stone the lids have dropped.
    for (x, w) in [(66, 11), (86, 8)] {
        m.rect(x, 39, w, 6, CRAG[0]);
        match mood {
            Mood::Stone | Mood::Spent => {
                m.rect(x, 41, w, 3, GNEISS[2]);
                m.rect(x, 41, w, 1, GNEISS[3]);
                m.rect(x + 1, 44, w - 2, 1, CRAG[0]);
            }
            Mood::Awake | Mood::Roaring => {
                m.rect(x + w / 2 - 1, 41, 4, 3, FLAME[2]);
                m.rect(x + w / 2, 41, 2, 2, FLAME[4]);
            }
        }
    }
    mass(m, &[(60.0, 34.0), (70.0, 30.0), (98.0, 33.0), (97.0, 40.0), (78.0, 40.0), (62.0, 41.0)], 0.10, 1056);
    mass(
        m,
        &[(78.0, 38.0), (87.0, 38.0), (98.0, 48.0), (104.0, 58.0), (96.0, 65.0), (82.0, 60.0), (77.0, 50.0)],
        0.22,
        1058,
    );
    if mood == Mood::Roaring {
        mass(m, &[(62.0, 65.0), (74.0, 62.0), (90.0, 64.0), (92.0, 74.0), (80.0, 84.0), (66.0, 78.0)], -0.02, 1059);
        m.rect(67, 67, 21, 9, CRAG[0]);
        m.rect(70, 74, 14, 3, CRAG[0]);
        for (x, y, h) in [(69, 67, 3), (76, 67, 2), (84, 67, 3), (72, 72, 5), (81, 73, 4)] {
            m.rect(x, y, 3, h, SNOW[5]);
            m.rect(x + 2, y, 1, h, SNOW[3]);
        }
        return;
    }
    // A mouth turned down, with one tooth that never fitted.
    m.rect(66, 66, 22, 2, CRAG[0]);
    m.rect(64, 67, 3, 2, CRAG[0]);
    m.rect(70, 62, 3, 4, SNOW[5]);
    m.rect(72, 62, 1, 4, SNOW[3]);
}

/// Lichen, wherever there is bare stone for it.
pub(super) fn moss(m: &mut Image) {
    for i in 0..210 {
        let (x, y) = ((rnd(i, 0, 1060) * 112.0) as i32 + 6, (rnd(i, 1, 1060) * 86.0) as i32 + 32);
        let stone = GNEISS[1..].contains(&m.get(x, y));
        if stone && smooth(x as f32 / 9.0, y as f32 / 9.0, FAR, 1061) > 0.60 {
            m.rect(x, y, 2, 1, [hex(0x5f7f5a), hex(0x88a05c), hex(0xb0a050)][i as usize % 3]);
        }
    }
}

/// A birch has seeded itself in his hair.
pub(super) fn sprig(m: &mut Image) {
    limb(m, (62.0, 18.0), (57.0, 4.0), 1.5, 0.9, &PALE_BARK, 1063);
    limb(m, (59.0, 10.0), (66.0, 2.0), 1.0, 0.6, &PALE_BARK, 1064);
    limb(m, (58.0, 8.0), (51.0, 2.0), 0.9, 0.6, &PALE_BARK, 1065);
}
