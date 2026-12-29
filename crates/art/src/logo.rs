//! The game's name, bent out of birch twigs and still in leaf.

use crate::foliage::{clump, foliage};
use crate::image::Image;
use crate::noise::{lerp, rnd};
use crate::palette::*;
use crate::shape::{disc, Pt};
use std::f32::consts::TAU;

const BASE: f32 = 66.0;
const MID: f32 = 38.0;
const TALL: f32 = 14.0;

/// Part of an oval, as turns of a circle clockwise from the right.
fn arc(c: Pt, r: Pt, from: f32, to: f32) -> Vec<Pt> {
    (0..=16)
        .map(|i| (from + (to - from) * i as f32 / 16.0) * TAU)
        .map(|a| (c.0 + a.cos() * r.0, c.1 + a.sin() * r.1))
        .collect()
}

/// The strokes of a letter whose left edge is at `x`, and its width.
/// Only the letters of the name are here.
fn letter(c: char, x: f32) -> (Vec<Vec<Pt>>, f32) {
    let y = (BASE + MID) / 2.0;
    let half = (BASE - MID) / 2.0;
    match c {
        'B' => {
            let stem = vec![(x + 4.0, TALL - 1.0), (x + 5.0, 40.0), (x + 4.0, BASE + 1.0)];
            let upper = arc((x + 6.0, 27.0), (14.0, 12.5), 0.72, 1.25);
            (vec![stem, upper, arc((x + 6.0, 53.0), (17.0, 13.0), 0.75, 1.28)], 31.0)
        }
        'e' => {
            let mut s = vec![(x + 2.0, y + 1.0), (x + 22.0, y - 2.0)];
            s.extend(arc((x + 12.0, y), (11.0, half), 0.97, 0.12));
            (vec![s], 30.0)
        }
        'f' => {
            let mut stem = arc((x + 14.0, TALL + 7.0), (8.0, 8.0), 0.93, 0.5);
            stem.push((x + 6.0, BASE + 1.0));
            (vec![stem, vec![(x, MID + 1.0), (x + 16.0, MID - 1.0)]], 22.0)
        }
        'o' => (vec![arc((x + 12.0, y), (11.0, half), 0.0, 1.0)], 29.0),
        'r' => {
            let shoulder = arc((x + 13.0, MID + 10.0), (9.0, 10.0), 0.5, 0.9);
            (vec![vec![(x + 4.0, MID - 1.0), (x + 4.0, BASE + 1.0)], shoulder], 24.0)
        }
        'N' => {
            let zig = [(3.0, BASE + 1.0), (4.0, TALL), (27.0, BASE), (28.0, TALL - 2.0)];
            (vec![zig.map(|(dx, y)| (x + dx, y)).into()], 37.0)
        }
        'w' => {
            let zig = [(2.0, MID), (9.0, BASE), (17.0, MID + 7.0), (25.0, BASE), (32.0, MID - 1.0)];
            (vec![zig.map(|(dx, y)| (x + dx, y)).into()], 40.0)
        }
        '2' => {
            let mut s = arc((x + 14.0, TALL + 12.0), (12.0, 12.5), 0.52, 1.1);
            s.extend([(x + 3.0, BASE), (x + 29.0, BASE - 1.0)]);
            (vec![s], 32.0)
        }
        _ => (vec![], 12.0),
    }
}

pub fn logo() -> Image {
    let mut img = Image::new(346, 80);
    let mut x = 10.0;
    for c in "Before Now 2".chars() {
        let (strokes, wide) = letter(c, x);
        // Rounded wood: shade first, then body, then a lit upper edge.
        for (grow, lift, tone) in [(3.6, 0.0, 1), (2.7, 0.8, 3), (1.2, 1.7, 4)] {
            for s in &strokes {
                for p in s.windows(2) {
                    let steps = ((p[1].0 - p[0].0).hypot(p[1].1 - p[0].1) * 3.0).ceil().max(1.0);
                    for k in 0..=steps as i32 {
                        let t = k as f32 / steps;
                        let (px, py) = (lerp(p[0].0, p[1].0, t), lerp(p[0].1, p[1].1, t));
                        disc(&mut img, px - lift * 0.8, py - lift, grow, PALE_BARK[tone]);
                    }
                }
            }
        }
        x += wide;
    }
    // Bark marks, cut only into the wood itself.
    for i in 0..64 {
        let (x, y) = ((rnd(i, 0, 810) * 346.0) as i32, (rnd(i, 1, 810) * 80.0) as i32);
        for dx in 0..3 {
            if img.get(x + dx, y)[3] > 0 {
                img.put(x + dx, y, BARK[2]);
            }
        }
    }
    img.outline(INK);
    img.outline(INK);
    let sprigs = [
        (13.0, 13.0, 5.5),
        (20.0, 11.0, 3.5),
        (12.0, 67.0, 4.0),
        (91.0, 17.0, 4.5),
        (78.0, 67.0, 3.5),
        (125.0, 37.0, 4.0),
        (191.0, 12.0, 5.0),
        (217.0, 11.0, 4.0),
        (256.0, 37.0, 4.0),
        (286.0, 36.0, 4.5),
        (336.0, 65.0, 5.0),
        (307.0, 67.0, 3.5),
    ];
    for (i, (x, y, r)) in sprigs.into_iter().enumerate() {
        foliage(&mut img, &[clump(x, y, r), clump(x + r, y + 1.0, r * 0.7)], &LEAF, 820 + i as u32, false);
    }
    // Somebody has hung a small light in the second o.
    let dot = (236, 51);
    for (dx, dy, w, h, c) in
        [(-3, -2, 8, 6, GOLD[1]), (-2, -3, 6, 8, GOLD[1]), (-2, -2, 6, 6, GOLD[2]), (-1, -1, 4, 4, LIGHT)]
    {
        img.rect(dot.0 + dx, dot.1 + dy, w, h, c);
    }
    img
}
