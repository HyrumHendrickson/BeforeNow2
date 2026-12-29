//! A stave church: tarred timber, roof upon roof, and dragons at the gables.

use crate::color::{hex, step};
use crate::image::{Image, Rgba};
use crate::noise::{clods, rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{fill, limb, Pt};

const MID: f32 = 100.0;
const W: i32 = 200;
const H: i32 = 262;

pub fn stavkirke() -> Image {
    let mut img = Image::new(W, H);
    // From the spire downwards, so that each roof overlaps what is above it.
    spire(&mut img);
    wall(&mut img, 44, 62, 11);
    roof(&mut img, 58.0, 84.0, 12.0, 34.0, 1);
    wall(&mut img, 85, 104, 26);
    louvres(&mut img, 89);
    roof(&mut img, 101.0, 132.0, 28.0, 56.0, 2);
    wall(&mut img, 133, 160, 46);
    windows(&mut img, 138);
    roof(&mut img, 156.0, 195.0, 48.0, 84.0, 3);
    wall(&mut img, 196, 252, 68);
    gallery(&mut img, 208);
    porch(&mut img);
    footing(&mut img);
    img
}

fn wall(img: &mut Image, top: i32, bottom: i32, half: i32) {
    for y in top..bottom {
        for x in 100 - half..100 + half {
            let plank = x.div_euclid(6);
            let grain = (smooth(x as f32 / 1.4, y as f32 / 11.0, FAR, 1100) - 0.5) * 0.3;
            let across = (x - 100 + half) as f32 / (half * 2) as f32;
            let v = 0.66 - across * 0.34 + (rnd(plank, half, 1101) - 0.5) * 0.18 + grain;
            // The eaves above throw a deep shadow.
            let shade = 0.45 * (1.0 - (y - top) as f32 / 26.0).max(0.0);
            img.put(x, y, if x.rem_euclid(6) == 0 { TAR[0] } else { step(&TAR, (v - shade).max(0.02)) });
        }
    }
    for side in [-1.0, 1.0] {
        let x = MID + side * (half as f32 - 2.0);
        limb(img, (x, top as f32), (x, bottom as f32), 2.6, 2.6, &TAR, 1102);
    }
}

/// A steep roof of pointed shingles. `ridge` and `eave` are rows; the roof is
/// `narrow` wide at the top and `wide` at the bottom, each side of the middle.
fn roof(img: &mut Image, ridge: f32, eave: f32, narrow: f32, wide: f32, seed: u32) {
    let rise = eave - ridge;
    // The sides sweep outwards near the eaves.
    let side = |s: f32| {
        (0..=10)
            .map(move |i| i as f32 / 10.0)
            .map(move |t| (MID + s * (narrow + (wide - narrow) * t.powf(1.35)), ridge + rise * t))
    };
    let shape: Vec<Pt> = side(1.0).chain(side(-1.0).rev()).collect();
    fill(img, &shape, |x, y, u, v| {
        let row = ((y as f32 - ridge) / 6.0) as i32;
        let (cx, cy) = ((x + row % 2 * 3).rem_euclid(6), (y as f32 - ridge) as i32 % 6);
        // Each shingle ends in a point.
        let point = cy >= 4 && (cx - 3).abs() >= 6 - cy;
        let tone = 0.70 - u * 0.40 + (rnd(x.div_euclid(6) + row, row, 1110 + seed) - 0.5) * 0.24 - v * 0.08;
        let drift = smooth(x as f32 / 13.0, y as f32 / 7.0, FAR, 1112 + seed);
        // Snow slides off the lower courses and stays along the ridge.
        let ledge = 0.10 + 0.22 * smooth(x as f32 / 8.0, 0.0, FAR, 1116 + seed);
        if v < ledge || (drift > 0.70 && !point) {
            step(&SNOW, 0.95 - u * 0.42 - v * 0.30 + (rnd(x, y, 1113) - 0.5) * 0.08)
        } else {
            step(&TAR, if point || cx == 0 { 0.06 } else { tone.max(0.1) })
        }
    });
    // A lip of snow along the eaves, hung with ice.
    for x in (MID - wide) as i32..=(MID + wide) as i32 {
        let across = (x as f32 - MID + wide) / (wide * 2.0);
        img.put(x, eave as i32 - 1, step(&SNOW, 0.92 - across * 0.4));
        img.put(x, eave as i32, step(&SNOW, 0.6 - across * 0.35));
        img.put(x, eave as i32 + 1, TAR[0]);
        if rnd(x, seed as i32, 1114) > 0.72 {
            for k in 0..2 + (rnd(x, 7, 1115) * 6.0) as i32 {
                img.put(x, eave as i32 + 1 + k, SNOW[4]);
            }
        }
    }
    dragon(img, MID - narrow, ridge, -1.0);
    dragon(img, MID + narrow, ridge, 1.0);
}

/// A carved head on an arched neck, looking out from the end of a ridge.
fn dragon(img: &mut Image, x: f32, y: f32, s: f32) {
    let mut one = Image::new(30, 30);
    let (ox, oy) = (6.0, 24.0);
    for (a, b, ra, rb) in [((-1.0, 3.0), (3.0, -3.0), 2.0, 1.7), ((3.0, -3.0), (4.0, -8.0), 1.7, 1.5)] {
        limb(&mut one, (ox + a.0, oy + a.1), (ox + b.0, oy + b.1), ra, rb, &TAR[1..], 1120);
    }
    // Crest, brow and snout, then the jaw hanging open below.
    let head = [(1.0, -13.5), (5.0, -12.0), (8.0, -10.5), (13.0, -9.0), (12.0, -7.0), (7.0, -6.5), (3.0, -6.0)];
    fill(&mut one, &head.map(|(dx, dy)| (ox + dx, oy + dy)), |_, _, _, v| step(&TAR[2..], 0.98 - v * 0.6));
    let jaw = [(5.0, -6.0), (9.5, -4.6), (9.0, -3.4), (4.0, -4.0)];
    fill(&mut one, &jaw.map(|(dx, dy)| (ox + dx, oy + dy)), |_, _, _, _| TAR[3]);
    one.rect(ox as i32 + 6, oy as i32 - 11, 1, 1, GOLD[2]);
    one.outline(TAR[0]);
    for py in 0..30 {
        for px in 0..30 {
            let away = px as f32 - ox;
            img.over((x + s * away) as i32, y as i32 + py - oy as i32, one.get(px, py));
        }
    }
}

fn spire(img: &mut Image) {
    limb(img, (MID, 16.0), (MID, 1.0), 0.9, 0.5, &TAR, 1130);
    // A gilded vane.
    img.rect(101, 4, 6, 3, GOLD[1]);
    img.rect(101, 4, 6, 1, GOLD[2]);
    let shape = [(MID, 11.0), (MID + 6.0, 34.0), (MID + 13.0, 46.0), (MID - 13.0, 46.0), (MID - 6.0, 34.0)];
    fill(img, &shape, |x, y, u, v| {
        if u < 0.38 && smooth(y as f32 / 4.0, 0.0, FAR, 1131) > 0.35 {
            step(&SNOW, 0.95 - v * 0.3)
        } else {
            step(&TAR, if (x + y) % 5 == 0 { 0.1 } else { 0.72 - u * 0.45 })
        }
    });
}

fn louvres(img: &mut Image, y: i32) {
    for x in [84, 97, 110] {
        img.rect(x, y, 7, 12, TAR[0]);
        for k in 0..4 {
            img.rect(x + 1, y + 1 + k * 3, 5, 1, TAR[3]);
        }
    }
}

const GLASS: [Rgba; 4] = [hex(0xd9803a), hex(0xffb14e), hex(0xffd67a), hex(0xfff2bd)];

fn windows(img: &mut Image, y: i32) {
    for x in [66, 81, 96, 111, 126] {
        img.rect(x - 1, y - 1, 9, 17, TAR[0]);
        for py in 0..15 {
            for px in 0..7 {
                let arch = py < 3 && (px - 3i32).abs() > py + 1;
                if !arch {
                    let v = 1.0 - ((px - 3i32).pow(2) + (py - 9i32).pow(2)) as f32 / 90.0;
                    img.put(x + px, y + py, step(&GLASS, v));
                }
            }
        }
        img.rect(x + 3, y, 1, 15, TAR[2]);
        img.rect(x, y + 7, 7, 1, TAR[2]);
    }
}

/// The covered walk round the foot of the church, with its little arches.
fn gallery(img: &mut Image, y: i32) {
    for i in 0..9 {
        let x = 35 + i * 15;
        for py in 0..18 {
            for px in 0..11 {
                if py >= 4 || (px - 5i32).pow(2) + (py - 5i32).pow(2) <= 27 {
                    img.put(x + px, y + 6 + py, step(&TAR[..3], 0.1 + 0.03 * py as f32));
                }
            }
        }
        limb(img, (x as f32 - 2.0, y as f32 + 4.0), (x as f32 - 2.0, y as f32 + 38.0), 1.7, 1.9, &TAR[1..], 1140);
    }
    for x in 30..170 {
        for (k, v) in [0.85, 0.6, 0.3].into_iter().enumerate() {
            img.put(x, y + 24 + k as i32, step(&TAR, v - (x - 30) as f32 / 500.0));
        }
    }
}

/// The west door: a small steep porch, and carving that never quite ends.
fn porch(img: &mut Image) {
    for y in 206..252 {
        for x in 80..120 {
            img.put(x, y, step(&TAR, 0.52 - (x - 80) as f32 / 130.0 + (rnd(x / 3, 0, 1150) - 0.5) * 0.2));
        }
    }
    for y in 212..252 {
        for x in 88..112 {
            let (dx, dy) = ((x as f32 + 0.5 - MID) / 12.0, (y - 222) as f32 / 10.0);
            if dy > 0.0 || dx * dx + dy * dy < 1.0 {
                let glow = 1.0 - dx * dx * 0.5 - ((y - 234) as f32 / 26.0).powi(2);
                img.put(x, y, step(&GLASS, glow));
            }
        }
    }
    // Door leaves stand open; a rood of light falls between them.
    for (x0, x1) in [(88, 94), (106, 112)] {
        for y in 214..252 {
            for x in x0..x1 {
                if img.get(x, y) != TAR[0] {
                    img.put(x, y, step(&TAR, if (y - 214) % 9 == 0 { 0.85 } else { 0.45 }));
                }
            }
        }
    }
    // Twining beasts, cut round the frame.
    for k in 0..150 {
        let t = k as f32 / 149.0;
        let turn = std::f32::consts::PI * (1.0 + t);
        let (x, y) = if t < 0.3 {
            (85.0, 251.0 - t / 0.3 * 29.0)
        } else if t > 0.7 {
            (114.0, 222.0 + (t - 0.7) / 0.3 * 29.0)
        } else {
            let a = std::f32::consts::PI * (1.0 + (t - 0.3) / 0.4);
            (MID - 0.5 + a.cos() * 14.5, 222.0 + a.sin() * 13.0)
        };
        let weave = (turn * 22.0).sin() * 1.6;
        img.put((x + weave) as i32, y as i32, TAR[5]);
        img.put((x - weave) as i32, y as i32, TAR[4]);
    }
    let gable = [
        (MID, 184.0),
        (MID + 11.0, 198.0),
        (MID + 26.0, 212.0),
        (MID + 22.0, 215.0),
        (MID, 196.0),
        (MID - 22.0, 215.0),
        (MID - 26.0, 212.0),
        (MID - 11.0, 198.0),
    ];
    fill(img, &gable, |x, _, u, v| {
        if v < 0.75 {
            step(&SNOW, 0.98 - u * 0.35 - v * 0.2)
        } else {
            step(&TAR, 0.6 - (x % 3) as f32 * 0.1)
        }
    });
    dragon(img, MID - 1.0, 186.0, -1.0);
    dragon(img, MID + 1.0, 186.0, 1.0);
}

fn footing(img: &mut Image) {
    for y in 251..H {
        for x in 26..174 {
            let c = clods(x as f32, y as f32, 9.0, 1160);
            let v = if c.inside < 0.7 { 0.1 } else { 0.72 - (x - 26) as f32 / 400.0 - c.dy * 0.4 - c.dx * 0.25 };
            img.put(x, y, step(&GNEISS, v));
        }
    }
    for x in 18..184 {
        let away = ((x as f32 - MID).abs() - 14.0).max(0.0) / 70.0;
        let heap = (smooth(x as f32 / 11.0, 0.0, FAR, 1161) * 9.0 * away.min(1.0)) as i32;
        for k in 0..heap {
            img.put(x, H - 1 - k, step(&SNOW, 0.55 + 0.07 * k as f32));
        }
    }
    img.rect(84, 251, 32, 3, GNEISS[4]);
    img.rect(80, 255, 40, 3, GNEISS[3]);
    img.rect(84, 251, 32, 1, SNOW[5]);
    img.rect(80, 255, 40, 1, SNOW[4]);
}
