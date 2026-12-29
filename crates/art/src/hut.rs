//! Somebody lives in the swamp, and keeps a light on.

use crate::color::{hex, step};
use crate::foliage::{clump, foliage};
use crate::image::Image;
use crate::mire_sky::drape;
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb};

/// Row of the deck: exactly three tiles above the hut's feet, so that planks
/// laid there in a level can be stood on.
const DECK: i32 = 118;

pub fn hut() -> Image {
    let mut img = Image::new(168, 168);
    stilts(&mut img);
    limb(&mut img, (112.0, 40.0), (113.0, 14.0), 4.0, 4.0, &MIRE_ROCK, 600);
    img.rect(107, 9, 12, 3, MIRE_ROCK[1]);
    img.rect(108, 6, 10, 2, MIRE_ROCK[3]);
    walls(&mut img);
    door(&mut img);
    window(&mut img);
    roof(&mut img);
    deck(&mut img);
    ladder(&mut img);
    lamp(&mut img, 24, 78);
    let damp = [clump(38.0, 166.0, 6.0), clump(128.0, 165.0, 7.0), clump(140.0, 167.0, 5.0), clump(133.0, 114.0, 5.0)];
    foliage(&mut img, &damp, &MIRE_LEAF, 601, false);
    img
}

fn stilts(img: &mut Image) {
    for (i, (top, foot)) in [(34.0, 28.0), (62.0, 64.0), (104.0, 101.0), (134.0, 141.0)].into_iter().enumerate() {
        limb(img, (top, DECK as f32), (foot, 175.0), 3.6, 4.4, &MIRE_BARK, 610 + i as u32);
    }
    limb(img, (32.0, 126.0), (63.0, 154.0), 1.6, 1.6, &MIRE_BARK, 615);
    limb(img, (136.0, 126.0), (102.0, 154.0), 1.6, 1.6, &MIRE_BARK, 616);
}

fn walls(img: &mut Image) {
    // Mismatched boards, a little out of true.
    let shape = [(36.0, 64.0), (131.0, 60.0), (134.0, 119.0), (33.0, 119.0)];
    fill(img, &shape, |x, y, u, v| {
        let board = (y as f32 + (x as f32 * 0.03).sin() * 2.0) as i32 / 7;
        let seam = (y as f32 + (x as f32 * 0.03).sin() * 2.0) as i32 % 7 == 0;
        let grain = (smooth(x as f32 / 12.0, y as f32 / 1.6, FAR, 620) - 0.5) * 0.35;
        let butt = (x + board * 23) % 41 == 0;
        let shade = if v < 0.2 { 0.32 } else { 0.0 };
        let tone = 0.80 + (rnd(board, 0, 621) - 0.5) * 0.24 - u * 0.24 + grain - shade;
        step(&WALL, if seam || butt { 0.1 } else { tone })
    });
    for x in [35.0, 131.0] {
        limb(img, (x, 62.0), (x + 0.5, 119.0), 2.4, 2.4, &MIRE_BARK, 622);
    }
}

const WALL: [crate::image::Rgba; 6] =
    [hex(0x2a2430), hex(0x46383d), hex(0x66504a), hex(0x876b55), hex(0xa88a64), hex(0xc8aa79)];

fn door(img: &mut Image) {
    let arch = |g: f32| {
        [
            (84.0 - g, 120.0),
            (84.0 - g, 88.0),
            (87.0 - g, 81.0 - g),
            (94.0, 78.0 - g),
            (101.0 + g, 81.0 - g),
            (104.0 + g, 88.0),
            (104.0 + g, 120.0),
        ]
    };
    fill(img, &arch(2.6), |x, y, _, _| step(&MIRE_BARK, 0.62 + 0.3 * rnd(x / 3, y / 3, 630)));
    fill(img, &arch(0.0), |x, _, u, v| {
        const TEAL: [crate::image::Rgba; 4] = [hex(0x2a1f3a), hex(0x453260), hex(0x67508a), hex(0x8f7ab0)];
        step(&TEAL, if (x - 84) % 5 == 0 { 0.05 } else { 0.95 - u * 0.45 - v * 0.35 })
    });
    // A crescent cut in the door lets the firelight out.
    for (dx, y, w) in [(1, 89, 4), (0, 90, 3), (0, 91, 2), (0, 92, 2), (0, 93, 3), (1, 94, 4)] {
        img.rect(91 + dx, y, w, 1, FLAME[3]);
    }
    disc(img, 101.0, 105.0, 1.3, GOLD[1]);
}

fn window(img: &mut Image) {
    let (cx, cy) = (58.0, 91.0);
    disc(img, cx, cy, 12.5, MIRE_BARK[1]);
    disc(img, cx, cy, 11.5, MIRE_BARK[4]);
    for y in 80..103 {
        for x in 47..70 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            if d < 9.3 {
                img.put(x, y, step(&[hex(0xd97a38), hex(0xf9a03f), hex(0xffcb62), hex(0xfff0b4)], 1.08 - d / 10.5));
            }
        }
    }
    img.rect(57, 82, 2, 19, MIRE_BARK[2]);
    img.rect(49, 90, 19, 2, MIRE_BARK[2]);
    // Bottles on the sill.
    for (x, h, c) in [(50, 5, 0x5a8f7c), (54, 7, 0x8a5a9a), (62, 6, 0xc8784a)] {
        img.rect(x, 100 - h, 3, h, hex(c));
        img.rect(x + 1, 98 - h, 1, 2, hex(c));
        img.put(x, 100 - h, hex(0xf6ecc8));
    }
    img.rect(46, 100, 25, 2, MIRE_BARK[5]);
    img.rect(46, 102, 25, 1, MIRE_BARK[1]);
}

/// Steep, sagging and shingled, with more moss than shingle.
fn roof(img: &mut Image) {
    let shape = curve(&[
        (18.0, 73.0),
        (34.0, 52.0),
        (58.0, 30.0),
        (80.0, 14.0),
        (88.0, 12.0),
        (106.0, 28.0),
        (130.0, 48.0),
        (150.0, 69.0),
        (140.0, 73.0),
        (112.0, 67.0),
        (84.0, 66.0),
        (54.0, 69.0),
        (28.0, 77.0),
    ]);
    const SLATE: [crate::image::Rgba; 6] =
        [hex(0x1c2030), hex(0x2d3344), hex(0x434c5a), hex(0x5f6a6e), hex(0x828b80), hex(0xaeb096)];
    fill(img, &shape, |x, y, u, v| {
        let sag = (y as f32 - ((x - 84) as f32 / 26.0).powi(2) + 20.0).max(0.0);
        let row = (sag / 7.0) as i32;
        let col = (x + (row % 2) * 5).div_euclid(10);
        let edge = sag % 7.0 > 5.7 || (x + (row % 2) * 5).rem_euclid(10) == 0;
        let tone = 0.86 - u * 0.42 - v * 0.2 + (rnd(col, row, 640) - 0.5) * 0.34;
        if smooth(x as f32 / 13.0, y as f32 / 9.0, FAR, 641) + rnd(x / 2, y, 642) * 0.14 > 0.68 {
            step(&MOSS, 0.92 - u * 0.4 - v * 0.3 + (rnd(x, y, 643) - 0.5) * 0.2)
        } else {
            step(&SLATE, if edge { 0.12 } else { tone })
        }
    });
    limb(img, (22.0, 74.0), (52.0, 70.0), 1.8, 1.8, &MIRE_BARK, 644);
    limb(img, (52.0, 70.0), (112.0, 68.0), 1.8, 1.8, &MIRE_BARK, 645);
    limb(img, (112.0, 68.0), (147.0, 72.0), 1.8, 1.8, &MIRE_BARK, 646);
    for i in 0..15 {
        let x = 24.0 + i as f32 * 8.4;
        drape(img, x, 73.0, 5.0 + 15.0 * rnd(i, 0, 647).powi(2), &DRAPE, 648 + i as u32);
    }
}

fn deck(img: &mut Image) {
    for x in 12..158 {
        let grain = (smooth(x as f32 / 10.0, 0.0, FAR, 650) - 0.5) * 0.3;
        for y in 0..7 {
            let v = [0.95, 0.72, 0.6, 0.48, 0.3, 0.12, 0.05][y as usize] + if y < 4 { grain } else { 0.0 };
            img.put(x, DECK + y, if x % 19 == 0 { MIRE_BARK[0] } else { step(&MIRE_BARK, v) });
        }
        if smooth(x as f32 / 7.0, 0.0, FAR, 651) > 0.62 {
            img.rect(x, DECK, 1, 3, MOSS[4]);
        }
    }
    for x in [13.0, 28.0, 140.0, 155.0] {
        limb(img, (x, 119.0), (x, 104.0), 1.6, 1.4, &MIRE_BARK, 652);
    }
    limb(img, (13.0, 106.0), (28.0, 106.5), 1.2, 1.2, &MIRE_BARK, 653);
    limb(img, (140.0, 106.0), (155.0, 105.0), 1.2, 1.2, &MIRE_BARK, 654);
}

fn ladder(img: &mut Image) {
    limb(img, (84.0, 119.0), (80.0, 174.0), 1.5, 1.5, &MIRE_BARK, 660);
    limb(img, (98.0, 119.0), (95.0, 174.0), 1.5, 1.5, &MIRE_BARK, 661);
    for i in 0..6 {
        let y = 129 + i * 8;
        img.rect(82, y, 15, 2, MIRE_BARK[4]);
        img.rect(82, y + 2, 15, 1, MIRE_BARK[0]);
    }
}

fn lamp(img: &mut Image, x: i32, y: i32) {
    img.rect(x, y - 3, 1, 4, INK);
    img.rect(x - 3, y + 1, 7, 2, MIRE_BARK[2]);
    img.rect(x - 2, y + 3, 5, 7, FLAME[2]);
    img.rect(x - 1, y + 4, 3, 5, FLAME[4]);
    img.rect(x - 3, y + 10, 7, 1, MIRE_BARK[1]);
}
