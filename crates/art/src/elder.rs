//! The elder tree. Its trunk and its crown are painted apart, so that the one
//! can strain while the other is shaken, and so that its leaves can turn and
//! fall as it weakens.

use crate::color::{hex, step, Ramp};
use crate::foliage::{clump, foliage, Clump};
use crate::image::Image;
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};

pub const W: i32 = 380;
pub const H: i32 = 300;
/// Sleeping in leaf, and dead with one green shoot.
pub const FORMS: i32 = 2;
/// Awake, straining, and dead.
pub const FACES: i32 = 3;
/// In leaf, turning, thinning, and bare.
pub const SEASONS: i32 = 4;
/// Picture cells for what it sends: roots coming up, acorns, and twigs.
pub const ROOT_W: i32 = 30;
pub const ROOT_H: i32 = 58;
pub const NUT: i32 = 18;
pub const TWIG: i32 = 56;

const MID: f32 = W as f32 / 2.0;
const FOOT: f32 = H as f32;

#[derive(Clone, Copy, PartialEq)]
enum Mood {
    Asleep,
    Awake,
    Straining,
    Dead,
}

fn at(x: f32, up: f32) -> Pt {
    (MID + x, FOOT - up)
}

/// The tree as it stands when nobody has woken it, and after it has fallen.
pub fn standing() -> Image {
    let mut img = Image::new(W * FORMS, H);
    for (i, (mood, season)) in [(Mood::Asleep, 0), (Mood::Dead, 3)].into_iter().enumerate() {
        let mut one = crown(season);
        one.stamp(&trunk(mood), 0, 0);
        one.stamp(&fringe(season), 0, 0);
        if mood == Mood::Dead {
            shoot(&mut one);
        }
        img.stamp(&one, i as i32 * W, 0);
    }
    img
}

pub fn trunks() -> Image {
    let mut img = Image::new(W * FACES, H);
    for (i, mood) in [Mood::Awake, Mood::Straining, Mood::Dead].into_iter().enumerate() {
        img.stamp(&trunk(mood), i as i32 * W, 0);
    }
    img
}

/// Two rows: what is behind the trunk, and what hangs before it.
pub fn crowns() -> Image {
    let mut img = Image::new(W * SEASONS, H * 2);
    for s in 0..SEASONS {
        img.stamp(&crown(s), s * W, 0);
        img.stamp(&fringe(s), s * W, H);
    }
    img
}

fn ramp(season: i32) -> &'static Ramp {
    match season {
        0 => &LEAF,
        1 => &TURNING,
        _ => &AUTUMN,
    }
}

/// How much of its leaf is left.
fn left(clumps: &[Clump], season: i32, seed: u32) -> Vec<Clump> {
    let share = [1.0, 1.0, 0.55, 0.0][season as usize];
    let kept = |i: usize| rnd(i as i32, 0, seed) < share;
    clumps.iter().enumerate().filter(|(i, _)| kept(*i)).map(|(_, c)| *c).collect()
}

/// Where the trunk parts into three.
fn forks() -> [(Pt, Pt, f32, f32); 3] {
    [
        (at(2.0, 116.0), at(4.0, 226.0), 15.0, 6.0),
        (at(-15.0, 112.0), at(-62.0, 186.0), 16.0, 7.0),
        (at(17.0, 112.0), at(60.0, 192.0), 16.0, 7.0),
    ]
}

fn crown(season: i32) -> Image {
    let mut img = Image::new(W, H);
    let back = [
        clump(MID - 70.0, 130.0, 44.0),
        clump(MID, 138.0, 46.0),
        clump(MID + 72.0, 130.0, 44.0),
        clump(MID - 120.0, 128.0, 34.0),
        clump(MID + 122.0, 126.0, 34.0),
        clump(MID - 40.0, 92.0, 44.0),
        clump(MID + 44.0, 92.0, 44.0),
    ];
    let shade = ramp(season);
    foliage(&mut img, &left(&back, season, 1800), &shade[..shade.len() - 2], 1801, false);
    // Branches, which are all there is in the end.
    let wood: [(Pt, Pt, f32, f32); 12] = [
        (at(-62.0, 186.0), at(-112.0, 206.0), 7.0, 3.0),
        (at(-62.0, 186.0), at(-74.0, 244.0), 6.0, 2.5),
        (at(60.0, 192.0), at(114.0, 208.0), 7.0, 3.0),
        (at(60.0, 192.0), at(70.0, 246.0), 6.0, 2.5),
        (at(4.0, 226.0), at(-22.0, 272.0), 5.0, 2.0),
        (at(4.0, 226.0), at(30.0, 276.0), 5.0, 2.0),
        (at(-112.0, 206.0), at(-150.0, 198.0), 3.0, 1.2),
        (at(-112.0, 206.0), at(-128.0, 236.0), 3.0, 1.2),
        (at(114.0, 208.0), at(152.0, 202.0), 3.0, 1.2),
        (at(114.0, 208.0), at(126.0, 240.0), 3.0, 1.2),
        (at(-74.0, 244.0), at(-96.0, 268.0), 2.5, 1.0),
        (at(70.0, 246.0), at(92.0, 270.0), 2.5, 1.0),
    ];
    let mut limbs = Image::new(W, H);
    for (i, (a, b, ra, rb)) in forks().into_iter().chain(wood).enumerate() {
        limb(&mut limbs, a, b, ra, rb, &BARK, 1810 + i as u32);
    }
    limbs.outline(BARK[0]);
    img.stamp(&limbs, 0, 0);
    let front = [
        clump(MID, 44.0, 40.0),
        clump(MID - 48.0, 58.0, 38.0),
        clump(MID + 50.0, 58.0, 38.0),
        clump(MID - 92.0, 84.0, 35.0),
        clump(MID + 94.0, 84.0, 35.0),
        clump(MID, 84.0, 36.0),
        clump(MID - 132.0, 112.0, 29.0),
        clump(MID + 134.0, 110.0, 29.0),
        clump(MID - 160.0, 136.0, 21.0),
        clump(MID + 162.0, 134.0, 21.0),
        clump(MID - 58.0, 106.0, 32.0),
        clump(MID + 60.0, 106.0, 32.0),
        clump(MID - 104.0, 140.0, 25.0),
        clump(MID + 106.0, 140.0, 25.0),
    ];
    foliage(&mut img, &left(&front, season, 1802), shade, 1803, false);
    img
}

/// Leaves that hang in front of the top of the trunk.
fn fringe(season: i32) -> Image {
    let mut img = Image::new(W, H);
    // With the leaves gone it can be seen how the trunk parts.
    if season > 1 {
        for (i, (a, b, ra, rb)) in forks().into_iter().enumerate() {
            limb(&mut img, a, b, ra, rb, &BARK, 1810 + i as u32);
        }
    }
    let low = [
        clump(MID - 30.0, 132.0, 24.0),
        clump(MID + 30.0, 134.0, 24.0),
        clump(MID, 124.0, 26.0),
        clump(MID + 2.0, 147.0, 19.0),
        clump(MID - 66.0, 146.0, 20.0),
        clump(MID + 68.0, 146.0, 20.0),
    ];
    foliage(&mut img, &left(&low, season, 1805), ramp(season), 1806, false);
    img
}

fn trunk(mood: Mood) -> Image {
    let mut img = Image::new(W, H);
    let lean = if mood == Mood::Straining { 4.0 } else { 0.0 };
    // Roots first, going off into the ground on every side.
    for (i, (x, far, ra)) in
        [(-26.0, -78.0, 11.0), (28.0, 80.0, 11.0), (-14.0, -48.0, 10.0), (16.0, 50.0, 10.0), (0.0, 8.0, 12.0)]
            .into_iter()
            .enumerate()
    {
        limb(&mut img, at(x, 26.0), at(far, -4.0), ra, 3.5, &BARK, 1820 + i as u32);
    }
    let shape = [
        at(-46.0, -4.0),
        at(-32.0, 24.0),
        at(-27.0 - lean, 62.0),
        at(-29.0 - lean, 104.0),
        at(-37.0, 136.0),
        at(-20.0, 146.0),
        at(2.0, 140.0),
        at(24.0, 146.0),
        at(39.0, 136.0),
        at(30.0 + lean, 104.0),
        at(28.0 + lean, 62.0),
        at(34.0, 24.0),
        at(48.0, -4.0),
    ];
    fill(&mut img, &curve(&shape), |x, y, u, _| {
        // Ridges run up the trunk and wander as they go.
        let wander = smooth(y as f32 / 26.0, x as f32 / 40.0, FAR, 1825) * 16.0;
        let ridge = ((x as f32 + wander) / 3.4).sin();
        let gash = smooth((x as f32 + wander) / 3.0, y as f32 / 15.0, FAR, 1826) - 0.5;
        let round = 0.78 - (u - 0.30).abs() * 0.85;
        step(&BARK, round + ridge * 0.09 + gash * 0.34)
    });
    if mood != Mood::Dead {
        for i in 0..260 {
            let (x, up) = (rnd(i, 0, 1827) * 90.0 - 50.0, rnd(i, 1, 1827).powi(2) * 90.0);
            let (px, py) = (at(x, up).0 as i32, at(x, up).1 as i32);
            if BARK.contains(&img.get(px, py)) && smooth(x / 9.0, up / 12.0, FAR, 1828) > 0.5 {
                img.rect(px, py, 2, 1, step(&LEAF, 0.35 + 0.45 * rnd(i, 2, 1827)));
            }
        }
    }
    img.outline(BARK[0]);
    face(&mut img, mood);
    img
}

/// Two hollows and a split, which anyone might take for a face.
fn face(img: &mut Image, mood: Mood) {
    let dark = hex(0x150d18);
    let open = mood == Mood::Straining;
    for side in [-1.0f32, 1.0] {
        let (x, up) = (side * 12.0 + 1.0, 88.0);
        let hole = [
            at(x - side * 7.0, up + 1.0),
            at(x, up + if open { 8.0 } else { 5.0 }),
            at(x + side * 8.0, up + 7.0),
            at(x + side * 7.0, up - 3.0),
            at(x - side * 2.0, up - 5.0),
        ];
        fill(img, &curve(&hole), |_, _, _, _| dark);
        // A heavy fold of bark for a brow.
        limb(img, at(x - side * 9.0, up + 5.0), at(x + side * 11.0, up + 12.0), 2.6, 2.0, &BARK[2..], 1830);
        match mood {
            Mood::Asleep | Mood::Dead => {
                limb(img, at(x - side * 6.0, up), at(x + side * 6.0, up + 1.0), 1.2, 1.0, &BARK[1..4], 1831)
            }
            Mood::Awake | Mood::Straining => {
                let r = if open { 3.6 } else { 2.8 };
                let (ex, ey) = at(x + side, up + 1.0);
                disc(img, ex, ey, r, GOLD[0]);
                disc(img, ex, ey, r - 1.0, GOLD[2]);
                img.rect(ex as i32, ey as i32 - 1, 1, 2, LIGHT);
            }
        }
    }
    let gape = match mood {
        Mood::Asleep => 2.0,
        Mood::Awake => 5.0,
        Mood::Straining => 14.0,
        Mood::Dead => 9.0,
    };
    let mouth = [
        at(-14.0, 60.0),
        at(-4.0, 60.0 + gape * 0.35),
        at(8.0, 58.0 + gape * 0.3),
        at(16.0, 62.0),
        at(8.0, 57.0 - gape * 0.7),
        at(-5.0, 58.0 - gape * 0.7),
    ];
    fill(img, &curve(&mouth), |_, _, _, _| dark);
    if gape > 4.0 {
        // Splinters, top and bottom.
        for k in 0..5 {
            let x = -10.0 + k as f32 * 5.4;
            limb(img, at(x, 61.0), at(x + 1.0, 61.0 - gape * 0.5), 1.4, 0.5, &BARK[3..], 1832 + k as u32);
        }
    }
}

/// Where one leaf has come out of dead wood.
fn shoot(img: &mut Image) {
    limb(img, at(-30.0, 112.0), at(-42.0, 126.0), 1.4, 1.0, &LEAF[2..5], 1840);
    for (x, up, tip) in [(-42.0, 126.0, -50.0), (-41.0, 127.0, -34.0), (-36.0, 120.0, -46.0)] {
        limb(img, at(x, up), at(tip, up + 6.0), 2.2, 0.8, &LEAF[3..], 1841);
    }
}

/// Roots breaking out, then standing, in three moments.
pub fn roots() -> Image {
    let mut img = Image::new(ROOT_W * 3, ROOT_H);
    for f in 0..3 {
        let mut one = Image::new(ROOT_W, ROOT_H);
        let (foot, tall) = (ROOT_H as f32, 50.0 - f as f32 * 2.0);
        for (i, (x, high, r)) in [(8.0, 0.55, 3.6), (22.0, 0.62, 3.6), (15.0, 1.0, 5.6)].into_iter().enumerate() {
            let sway = (rnd(i as i32, f, 1845) - 0.5) * 7.0;
            let knee = (x + sway, foot - tall * high * 0.55);
            limb(&mut one, (x, foot + 2.0), knee, r, r * 0.7, &BARK[1..], 1846 + i as u32);
            limb(&mut one, knee, (x - sway * 0.4, foot - tall * high), r * 0.7, 0.6, &BARK[1..], 1849 + i as u32);
        }
        one.outline(BARK[0]);
        img.stamp(&one, f * ROOT_W, 0);
    }
    img
}

/// An acorn, and beside it the twigs at the end of a bough: in leaf, turning,
/// thinning, and bare.
pub fn acorn() -> Image {
    let mut img = Image::new(NUT, NUT);
    let nut = curve(&[(4.5, 8.0), (13.5, 8.0), (12.5, 13.5), (9.0, 17.0), (5.5, 13.5)]);
    fill(&mut img, &nut, |_, _, u, v| step(&WHEAT, 0.85 - u * 0.55 - v * 0.2));
    let cup = curve(&[(3.0, 8.5), (5.0, 4.0), (9.0, 3.0), (13.0, 4.0), (15.0, 8.5), (9.0, 9.5)]);
    fill(&mut img, &cup, |x, y, u, _| step(&BARK[1..], 0.85 - u * 0.5 - if (x + y) % 3 == 0 { 0.2 } else { 0.0 }));
    img.rect(8, 1, 2, 3, BARK[2]);
    img.outline(INK);
    img
}

pub fn twigs() -> Image {
    let mut img = Image::new(TWIG * SEASONS, TWIG);
    let mid = TWIG as f32 / 2.0;
    for s in 0..SEASONS {
        let mut one = Image::new(TWIG, TWIG);
        for i in 0..7 {
            let a = i as f32 / 7.0 * std::f32::consts::TAU + 0.3;
            let far = 15.0 + 7.0 * rnd(i, 0, 1855);
            limb(&mut one, (mid, mid), (mid + a.cos() * far, mid + a.sin() * far), 2.8, 0.7, &BARK[1..], 1856);
        }
        one.outline(BARK[0]);
        let tufts: Vec<Clump> = (0..6)
            .map(|i| (i as f32 / 6.0 * std::f32::consts::TAU, 8.0 + 6.0 * rnd(i, 1, 1857)))
            .map(|(a, far)| clump(mid + a.cos() * far, mid + a.sin() * far, 9.5))
            .collect();
        foliage(&mut one, &left(&tufts, s, 1858), ramp(s), 1859, false);
        img.stamp(&one, s * TWIG, 0);
    }
    img
}
