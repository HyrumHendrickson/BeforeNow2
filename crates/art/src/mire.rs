//! Growing and rotting things of the swamp.

use crate::color::{hex, step};
use crate::foliage::{clump, foliage, Clump};
use crate::image::Image;
use crate::mire_sky::drape;
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, fill, limb, Pt};

/// Three trees side by side, each `TREE_W` wide.
pub const TREE_W: i32 = 176;
pub const TREE_H: i32 = 352;

pub fn cypress() -> Image {
    let mut img = Image::new(TREE_W * 3, TREE_H);
    for v in 0..3 {
        let mut one = Image::new(TREE_W, TREE_H);
        tree(&mut one, v);
        img.stamp(&one, v * TREE_W, 0);
    }
    img
}

fn tree(img: &mut Image, v: i32) {
    let h = TREE_H as f32;
    let r = |i: i32| rnd(i, v, 500);
    let lean = [-10.0, 14.0, 4.0][v as usize];
    let at = |t: f32| (88.0 + lean * t + (t * 5.0 + v as f32 * 2.0).sin() * 5.0, h - t * (h - 60.0));
    let seed = 510 + v as u32 * 20;
    // Crown behind the trunk.
    let tier = |i: i32, dark: bool| -> Clump {
        let level = (i % 5) as f32;
        let u = rnd(i, v, if dark { 501 } else { 502 }) * 2.0 - 1.0;
        let reach = if dark { 16.0 + level * 8.0 } else { 20.0 + level * 13.0 };
        clump(at(0.95).0 + u * reach, 24.0 + level * 23.0 + u.abs() * 9.0, 10.0 + 9.0 * rnd(i, v, 503))
    };
    let behind: Vec<Clump> = (0..16).map(|i| tier(i, true)).collect();
    foliage(img, &behind, &MIRE_LEAF[..5], seed, false);
    // Buttressed foot: ridges that flare out and sink into the mud.
    for (i, dx) in [-34.0, 31.0, -21.0, 19.0, -8.0, 7.0].into_iter().enumerate() {
        let start = at(0.20 + 0.02 * i as f32);
        limb(img, (start.0 + dx * 0.1, start.1), (88.0 + dx * 0.55, h - 24.0), 5.5, 6.5, &MIRE_BARK, seed + i as u32);
        limb(img, (88.0 + dx * 0.55, h - 24.0), (88.0 + dx, h + 5.0), 6.5, 4.0, &MIRE_BARK, seed + i as u32);
    }
    trunk(img, at, seed);
    // Boughs, bare below and leafy at the ends.
    let mut tufts = vec![];
    for i in 0..5 {
        let t = 0.52 + 0.09 * i as f32;
        let side = if (i + v) % 2 == 0 { 1.0 } else { -1.0 };
        let (a, long) = (at(t), 36.0 + 26.0 * r(i) - i as f32 * 3.0);
        let elbow = (a.0 + side * long * 0.55, a.1 - 9.0);
        let end = (a.0 + side * long, a.1 - 22.0 - 10.0 * r(i + 9));
        limb(img, a, elbow, 4.2, 2.8, &MIRE_BARK, seed + 8);
        limb(img, elbow, end, 2.8, 1.2, &MIRE_BARK, seed + 9);
        tufts.push(clump(end.0, end.1, 11.0 + 4.0 * r(i + 20)));
        tufts.push(clump(end.0 - side * 14.0, end.1 - 3.0, 9.0 + 3.0 * r(i + 30)));
        drape(img, elbow.0, elbow.1 + 1.0, 22.0 + 40.0 * r(i + 40), &DRAPE, seed + i as u32);
    }
    tufts.extend((0..20).map(|i| tier(i, false)));
    foliage(img, &tufts, &MIRE_LEAF, seed + 10, false);
    for (i, c) in tufts.iter().enumerate() {
        let i = i as i32;
        drape(
            img,
            c.x + (r(i + 50) - 0.5) * c.r * 1.5,
            c.y + c.r * 0.55,
            18.0 + 48.0 * r(i + 80),
            &DRAPE,
            seed + i as u32,
        );
    }
    // Moss climbs the damp side; bracket fungus steps up the other.
    for i in 0..260 {
        let (x, y) = (56 + (r(i + 200) * 64.0) as i32, (h - 130.0 * r(i + 500).powf(1.6)) as i32);
        if img.get(x, y)[3] > 0 && smooth(x as f32 / 7.0, y as f32 / 12.0, FAR, seed) > 0.45 {
            img.rect(x, y, 2, 1, step(&MOSS, 0.4 + 0.45 * r(i + 800)));
        }
    }
    for i in 0..3 {
        let (x, y) = at(0.27 + i as f32 * 0.03);
        shelf(img, x as i32 + [7, 3, 9][i as usize], y as i32, [11, 8, 7][i as usize]);
    }
    for i in 0..4 {
        let x = 88.0 + [-50.0, -41.0, 43.0, 52.0][i as usize] + 6.0 * r(i + 60);
        limb(img, (x, h + 3.0), (x + 1.0, h - 7.0 - 12.0 * r(i + 70)), 4.0, 1.6, &MIRE_BARK, seed + 11);
    }
}

/// One unbroken bole, with long furrows that follow its sway.
fn trunk(img: &mut Image, at: impl Fn(f32) -> Pt, seed: u32) {
    let thick = |t: f32| 15.0 * (1.0 - t).powf(0.8) + 3.0 + 6.0 * (1.0 - t * 5.0).max(0.0);
    let edge = |side: f32| (0..=24).map(move |k| k as f32 / 24.0).map(move |t| (t, side));
    let mut outline: Vec<Pt> =
        edge(-1.0).chain(edge(1.0).rev()).map(|(t, s)| (at(t).0 + s * thick(t), at(t).1)).collect();
    outline.push((at(0.0).0, TREE_H as f32 + 4.0));
    fill(img, &outline, |_, y, u, v| {
        let furrow = smooth(u * (4.0 + 5.0 * v), y as f32 / 21.0, FAR, seed) - 0.5;
        let split = smooth(u * 11.0, y as f32 / 9.0, FAR, seed + 1) - 0.5;
        step(&MIRE_BARK, 0.86 - (u - 0.22).abs() * 0.80 + furrow * 0.42 + split * 0.26)
    });
}

/// A bracket fungus: `w` wide, growing out of the bark.
fn shelf(img: &mut Image, x: i32, y: i32, w: i32) {
    for (row, trim, c) in [(0, 2, 0xd8bf8e), (1, 0, 0xb98d64), (2, 0, 0x94664f), (3, 1, 0x5c4040), (4, 3, 0x3a2b32)] {
        img.rect(x + trim, y + row, w - trim * 2, 1, hex(c));
    }
}

/// Cattails and sedge, one picture for each bend of the wind.
pub const REED_W: i32 = 48;

pub fn reeds() -> Image {
    let mut img = Image::new(REED_W * crate::nature::BENDS, 52);
    for col in 0..crate::nature::BENDS {
        let bend = (col - crate::nature::BENDS / 2) as f32;
        let mut one = Image::new(REED_W, 52);
        for i in 0..22 {
            let r = |k: i32| rnd(i, k, 520);
            let (x, tall) = (24.0 + (r(0) - 0.5) * 26.0, 16.0 + 30.0 * r(1));
            let lean = (r(2) - 0.5) * 13.0 + bend * tall / 24.0;
            let cattail = i % 4 == 0;
            for k in 0..tall as i32 {
                let t = k as f32 / tall;
                let (px, py) = ((x + lean * t * t) as i32, 51 - k);
                one.put(px, py, step(&MOSS, 0.22 + 0.62 * t + 0.1 * (r(3) - 0.5)));
                if t < 0.55 {
                    one.put(px + 1, py, step(&MOSS, 0.14 + 0.4 * t));
                }
                if cattail && (0.68..0.92).contains(&t) {
                    one.rect(px - 1, py, 3, 1, hex(0x6b3f33));
                    one.put(px - 1, py, hex(0xa8683f));
                    one.put(px + 1, py, hex(0x43262b));
                }
            }
        }
        img.stamp(&one, col * REED_W, 0);
    }
    img
}

/// A fallen trunk, half given back to the moss.
pub fn log() -> Image {
    let mut img = Image::new(78, 32);
    limb(&mut img, (58.0, 18.0), (68.0, 3.0), 3.0, 1.6, &MIRE_BARK, 530);
    limb(&mut img, (12.0, 22.0), (72.0, 23.0), 9.0, 7.0, &MIRE_BARK, 531);
    let end: Vec<Pt> = curve(&[(12.0, 12.5), (18.5, 22.0), (12.0, 31.5), (5.5, 22.0)]);
    fill(&mut img, &end, |x, y, _, _| {
        let d = (((x as f32 - 11.5) * 1.45).powi(2) + (y as f32 - 21.5).powi(2)).sqrt();
        if d > 8.3 {
            MIRE_BARK[1]
        } else {
            step(&MIRE_BARK, if d as i32 % 3 == 0 { 0.6 } else { 0.92 - d * 0.02 })
        }
    });
    for x in 10..76 {
        let deep = (smooth(x as f32 / 6.0, 0.0, FAR, 532) * 8.0) as i32 - 1;
        let top = (0..32).find(|&y| img.get(x, y)[3] > 0 && y > 9).unwrap_or(14);
        for k in 0..deep {
            img.put(x, top + k, step(&MOSS, 0.88 - 0.13 * k as f32));
        }
        if deep > 4 && rnd(x, 1, 533) > 0.55 {
            img.put(x, top - 1, MOSS[5]);
        }
    }
    for (x, y, w) in [(34, 20, 8), (41, 24, 6), (60, 19, 6)] {
        shelf(&mut img, x, y, w);
    }
    img
}
