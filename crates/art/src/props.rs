//! Things people made.

use crate::color::{fade, hex, step};
use crate::foliage::{clump, foliage};
use crate::image::Image;
use crate::noise::{clods, rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb};

pub fn fence() -> Image {
    let mut img = Image::new(36, 22);
    for y in [7.0, 14.0] {
        limb(&mut img, (0.0, y + 0.6), (36.0, y - 0.4), 1.6, 1.6, &BARK, 100 + y as u32);
    }
    for x in [6.0, 18.0, 30.0] {
        let top = 3.0 + 2.0 * rnd(x as i32, 0, 101);
        limb(&mut img, (x, 23.0), (x + rnd(x as i32, 1, 101) - 0.5, top), 2.4, 2.0, &BARK, 102 + x as u32);
        img.rect(x as i32 - 1, top as i32 - 1, 3, 1, BARK[5]);
    }
    img
}

pub fn lantern() -> Image {
    let mut img = Image::new(30, 58);
    limb(&mut img, (9.0, 60.0), (9.5, 5.0), 2.6, 1.8, &BARK, 110);
    limb(&mut img, (9.0, 7.0), (23.0, 6.0), 1.5, 1.2, &BARK, 111);
    limb(&mut img, (10.0, 17.0), (17.0, 8.0), 1.2, 1.0, &BARK, 112);
    img.rect(21, 8, 1, 4, INK);
    let frame = hex(0x3a2a38);
    img.rect(18, 12, 7, 1, frame);
    img.rect(17, 13, 9, 2, hex(0x5a4450));
    img.rect(18, 15, 7, 8, hex(0xffb84e));
    img.rect(19, 16, 5, 6, hex(0xffdf86));
    img.rect(20, 17, 3, 4, hex(0xfffbe0));
    for x in [18, 24] {
        img.rect(x, 15, 1, 8, frame);
    }
    img.rect(17, 23, 9, 1, hex(0x5a4450));
    img.rect(18, 24, 7, 1, frame);
    foliage(&mut img, &[clump(7.0, 54.0, 4.5), clump(12.0, 56.0, 3.5)], &LEAF, 113, false);
    img
}

/// An old standing stone. Its mark still remembers something.
pub fn runestone() -> Image {
    let mut img = Image::new(40, 60);
    let edge = curve(&[(8.0, 62.0), (6.0, 38.0), (10.0, 14.0), (19.0, 4.0), (28.0, 9.0), (33.0, 30.0), (34.0, 62.0)]);
    fill(&mut img, &edge, |x, y, u, v| {
        let c = clods(x as f32, y as f32, 15.0, 120);
        let chip = (smooth(x as f32 / 4.0, y as f32 / 4.0, FAR, 121) - 0.5) * 0.25;
        let crack = if c.inside < 0.5 && c.id % 3 == 0 { 0.25 } else { 0.0 };
        step(&ROCK, 0.95 - u * 0.62 - v * 0.22 + chip - crack)
    });
    // A spiral, cut deep enough to throw a shadow.
    for (shift, ramp) in [(1, &[ROCK[0], ROCK[0]]), (0, &RUNE)] {
        for k in 0..220 {
            let a = k as f32 / 220.0 * 13.5;
            let (x, y) = (20.0 + a.cos() * a * 0.62, 26.0 + a.sin() * a * 0.68);
            img.rect(x as i32 + shift, y as i32 + shift, 1, 1, ramp[usize::from(k < 110)]);
        }
        for y in [39, 42, 45] {
            img.rect(17 + shift, y + shift, 7 - (y - 39) / 3 * 2, 1, ramp[0]);
        }
    }
    foliage(&mut img, &[clump(9.0, 55.0, 6.0), clump(17.0, 58.0, 5.0), clump(33.0, 57.0, 5.0)], &LEAF, 122, false);
    for i in 0..70 {
        let (x, y) = (9 + (rnd(i, 0, 123) * 22.0) as i32, 5 + (rnd(i, 1, 123).powi(2) * 16.0) as i32);
        if img.get(x, y)[3] > 0 && img.get(x, y - 4)[3] == 0 {
            img.rect(x, y, 3, 1, step(&LEAF, 0.45 + 0.45 * rnd(i, 2, 123)));
        }
    }
    img
}

pub fn cottage() -> Image {
    let mut img = Image::new(172, 142);
    chimney(&mut img);
    walls(&mut img);
    door(&mut img, 82);
    window(&mut img, 45, 96);
    window(&mut img, 116, 96);
    thatch(&mut img);
    let garden = [
        clump(31.0, 134.0, 9.0),
        clump(20.0, 137.0, 7.0),
        clump(43.0, 138.0, 6.0),
        clump(140.0, 135.0, 9.0),
        clump(152.0, 138.0, 6.0),
        clump(139.0, 118.0, 6.0),
        clump(142.0, 105.0, 5.5),
        clump(138.0, 94.0, 5.0),
        clump(133.0, 126.0, 5.0),
    ];
    foliage(&mut img, &garden, &LEAF, 131, false);
    for i in 0..26 {
        let g = garden[i as usize % 9];
        let (x, y) = (g.x as i32 + (rnd(i, 0, 132) * 12.0) as i32 - 6, g.y as i32 + (rnd(i, 1, 132) * 9.0) as i32 - 6);
        img.rect(x, y, 2, 2, hex([0xf5a8cc, 0xfffbef, 0xf2604a][i as usize % 3]));
    }
    img
}

fn chimney(img: &mut Image) {
    for y in 4..60 {
        for x in 116..132 {
            let c = clods(x as f32, y as f32, 6.0, 133);
            let v = if c.inside < 0.6 { 0.2 } else { 0.95 - (x - 116) as f32 / 26.0 - c.dy * 0.3 };
            img.put(x, y, step(&ROCK, v));
        }
    }
    img.rect(114, 4, 20, 4, ROCK[3]);
    img.rect(114, 4, 20, 1, ROCK[5]);
    img.rect(114, 7, 20, 1, ROCK[1]);
}

fn walls(img: &mut Image) {
    const LIME: [crate::image::Rgba; 5] = [hex(0x9c8590), hex(0xc0a898), hex(0xdcc7a6), hex(0xf0dfb9), hex(0xfcf0cf)];
    for y in 72..142 {
        for x in 28..146 {
            let rough = (smooth(x as f32 / 7.0, y as f32 / 5.0, FAR, 134) - 0.5) * 0.3;
            let v = 0.94 - (x - 28) as f32 / 260.0 - if y < 90 { 0.36 } else { 0.0 } + rough;
            let c = clods(x as f32, y as f32, 8.0, 135);
            let stone = if c.inside < 0.7 { 0.15 } else { 0.72 - c.dy * 0.4 - c.dx * 0.3 };
            img.put(x, y, if y > 125 { step(&ROCK, stone) } else { step(&LIME, v) });
        }
    }
    for x in [28, 72, 104, 142] {
        limb(img, (x as f32 + 1.5, 74.0), (x as f32 + 1.5, 126.0), 2.0, 2.0, &BARK, 136 + x as u32);
    }
    limb(img, (28.0, 91.0), (146.0, 91.0), 1.8, 1.8, &BARK, 137);
}

fn door(img: &mut Image, x: i32) {
    let arch = |g: f32| {
        let (l, r, m) = (x as f32 - g, x as f32 + 13.0 + g, x as f32 + 6.5);
        [(l, 143.0), (l, 112.0), (l + 2.0, 105.0 - g), (m, 101.0 - g), (r - 2.0, 105.0 - g), (r, 112.0), (r, 143.0)]
    };
    fill(img, &arch(3.0), |px, py, _, _| step(&ROCK, 0.45 + 0.5 * rnd(px / 3, py / 3, 138)));
    fill(img, &arch(0.0), |px, _, u, v| {
        let seam = (px - x) % 4 == 0;
        step(
            &[hex(0x1f4a4c), hex(0x2f6a66), hex(0x4a8c7c), hex(0x74b096)],
            if seam { 0.05 } else { 0.95 - u * 0.5 - v * 0.3 },
        )
    });
    disc(img, x as f32 + 10.0, 124.0, 1.3, GOLD[2]);
    img.rect(x - 4, 139, 21, 3, ROCK[4]);
    img.rect(x - 4, 141, 21, 1, ROCK[1]);
}

fn window(img: &mut Image, x: i32, y: i32) {
    img.rect(x - 2, y - 2, 18, 18, BARK[1]);
    img.rect(x - 1, y - 1, 16, 16, BARK[4]);
    for py in 0..14 {
        for px in 0..14 {
            let v = 1.0 - ((px - 6i32).pow(2) + (py - 8i32).pow(2)) as f32 / 110.0;
            img.put(x + px, y + py, step(&[hex(0xe08a3c), hex(0xffb64e), hex(0xffd978), hex(0xfff3bd)], v));
        }
    }
    img.rect(x + 6, y, 2, 14, BARK[3]);
    img.rect(x, y + 6, 14, 2, BARK[3]);
    img.rect(x - 3, y + 15, 20, 4, BARK[2]);
    img.rect(x - 3, y + 15, 20, 1, BARK[5]);
    for i in 0..9 {
        let fx = x - 2 + i * 2;
        img.rect(fx, y + 12 + (i % 3), 2, 3, step(&LEAF, 0.4 + 0.1 * (i % 4) as f32));
        img.rect(fx, y + 11 + (i * 7 % 4), 2, 2, hex([0xf2604a, 0xffd95a, 0xf5a8cc][i as usize % 3]));
    }
}

/// Deep thatch, combed downwards and trimmed in scallops.
fn thatch(img: &mut Image) {
    const STRAW: [crate::image::Rgba; 7] =
        [hex(0x4a3038), hex(0x6e4a3f), hex(0x94694a), hex(0xb98b55), hex(0xd8ad66), hex(0xeecb82), hex(0xfbe6a8)];
    let roof = curve(&[
        (12.0, 86.0),
        (24.0, 62.0),
        (42.0, 32.0),
        (58.0, 19.0),
        (86.0, 16.0),
        (114.0, 19.0),
        (130.0, 32.0),
        (148.0, 62.0),
        (162.0, 86.0),
        (152.0, 91.0),
        (120.0, 85.0),
        (87.0, 83.0),
        (54.0, 85.0),
        (20.0, 91.0),
    ]);
    fill(img, &roof, |x, y, u, v| {
        let flow = x as f32 + (u - 0.5) * -v * 40.0;
        let comb = smooth(flow / 1.7, y as f32 / 13.0, FAR, 140) - 0.5;
        let course = ((y as f32 + 3.0 * (flow * 0.35).sin()) / 17.0).fract();
        step(&STRAW, 0.88 - u * 0.36 - course * 0.34 + comb * 0.42 - if v > 0.93 { 0.3 } else { 0.0 })
    });
    // The ridge cap, pegged with crossed hazel.
    let cap = curve(&[
        (46.0, 34.0),
        (56.0, 18.0),
        (86.0, 12.0),
        (116.0, 18.0),
        (126.0, 34.0),
        (106.0, 29.0),
        (86.0, 33.0),
        (66.0, 29.0),
    ]);
    fill(img, &cap, |x, y, u, v| {
        let cross = (x + y) % 9 == 0 || (x - y).rem_euclid(9) == 0;
        step(&STRAW, if cross && v > 0.35 { 0.3 } else { 1.0 - u * 0.3 - v * 0.25 })
    });
    for i in 0..130 {
        let (x, y) = (18 + (rnd(i, 0, 141) * 60.0) as i32, 40 + (rnd(i, 1, 141) * 48.0) as i32);
        if smooth(x as f32 / 9.0, y as f32 / 7.0, FAR, 142) > 0.58 && img.get(x, y)[3] > 0 {
            img.rect(x, y, 3, 1, step(&LEAF, 0.45 + 0.4 * rnd(i, 2, 141)));
        }
    }
}

/// Small drifting things, 8 x 8 each: pollen, spark, two butterfly wingbeats,
/// a leaf, a puff of smoke, and two sizes of snowflake,
/// and a grain of wisplight.
pub const MOTE: i32 = 8;

pub fn motes() -> Image {
    let mut img = Image::new(MOTE * 12, MOTE);
    img.put(3, 3, fade(LIGHT, 220));
    for (x, y, a) in
        [(11, 3, 255), (12, 3, 255), (11, 4, 255), (12, 4, 255), (10, 3, 90), (13, 4, 90), (11, 2, 90), (12, 5, 90)]
    {
        img.put(x, y, fade(LIGHT, a));
    }
    let (wing, dark) = (hex(0xffd27a), hex(0xe07a4a));
    for (x, y, w, h) in [(17, 2, 2, 2), (20, 2, 2, 2), (18, 4, 1, 1), (20, 4, 1, 1)] {
        img.rect(x, y, w, h, wing);
        img.put(x, y + h - 1, dark);
    }
    img.rect(19, 3, 1, 2, BARK[1]);
    img.rect(26, 1, 2, 3, wing);
    img.rect(26, 3, 1, 1, dark);
    img.rect(27, 4, 1, 1, BARK[1]);
    img.rect(33, 3, 4, 2, LEAF[5]);
    img.rect(34, 4, 4, 1, LEAF[4]);
    disc(&mut img, 44.0, 4.0, 3.0, fade(hex(0xf4f0ea), 110));
    img.put(52, 4, SNOW[5]);
    img.rect(59, 3, 2, 2, SNOW[6]);
    img.put(61, 4, fade(SNOW[4], 150));
    img.rect(67, 3, 2, 2, WISP[2]);
    img.rect(75, 3, 2, 2, FALLS[4]);
    img.put(75, 2, FALLS[3]);
    img.rect(81, 3, 4, 2, AUTUMN[4]);
    img.rect(82, 4, 4, 1, AUTUMN[3]);
    img.rect(90, 3, 3, 3, EARTH[3]);
    img.rect(90, 3, 2, 1, EARTH[5]);
    img
}
