//! The upper part of a ghost: sleeves, cape, hood, and what is in the hood.

use super::{part, Form, GHOST_H, GHOST_W};
use crate::color::{fade, hex, step};
use crate::image::{Image, Rgba};
use crate::noise::rnd;
use crate::shape::{curve, disc, fill, Pt};
use std::f32::consts::TAU;

/// Wide, empty sleeves.
pub(super) fn sleeves(img: &mut Image, (x, y): Pt, who: i32, robe: &[Rgba], t: f32) {
    let lift = (TAU * t + 1.0).sin() * 1.6;
    // Elbow and cuff, for each side.
    let arms = [
        [((6.0, 10.0), (13.0, 18.0)), ((-6.0, 9.0), (-13.0, 14.0))],
        [((9.0, 7.0), (20.0, 2.0)), ((-9.0, 7.0), (-20.0, 2.0))],
        [((8.0, 11.0), (12.0, 21.0)), ((-8.0, 11.0), (-12.0, 20.0))],
        [((10.0, 5.0), (22.0, 4.0)), ((5.0, 11.0), (14.0, 18.0))],
        [((12.0, 11.0), (17.0, 14.0)), ((-12.0, 11.0), (-17.0, 14.0))],
        [((9.0, 8.0), (15.0, -6.0)), ((-9.0, 8.0), (-15.0, -6.0))],
    ][who as usize];
    for (e, c) in arms {
        let (cx, cy) = (x + c.0, y + c.1 + lift);
        let (ex, ey) = (x + e.0, y + e.1 + lift * 0.5);
        let (dx, dy) = (cx - ex, cy - ey);
        let d = (dx * dx + dy * dy).sqrt();
        let (nx, ny) = (-dy / d, dx / d);
        let side = if ny > 0.0 { 1.0 } else { -1.0 };
        let sway = (TAU * t + e.0).sin() * 1.5;
        part(img, robe[0], |l| {
            let s = [
                (x + e.0 * 0.3, y + 1.0),
                (ex - nx * side * 2.6, ey - ny * side * 2.6),
                (cx - nx * side * 2.8, cy - ny * side * 2.8),
                (cx + nx * side * 2.4, cy + ny * side * 3.6),
                (cx - dx * 0.10 + sway * 0.5, cy + 11.0),
                (cx - dx * 0.35, cy + 7.0),
                (cx - dx * 0.55 + sway, cy + 14.0),
                (ex, ey + 5.0),
                (x + e.0 * 0.3, y + 10.0),
            ];
            fill(l, &s, |_, _, u, v| step(robe, 0.82 - v * 0.42 - (u - 0.4).abs() * 0.2));
        });
        if who == 1 {
            disc(img, cx + dx / d * 0.5, cy + 0.6, 2.3, robe[0]);
        }
    }
}

/// A short cape with a zigzag hem and a stitched line, like the wanderer's.
pub(super) fn capelet(img: &mut Image, (x, y): Pt, f: &Form, robe: &[Rgba], t: f32) {
    let w = f.spread + 3.2;
    part(img, robe[0], |l| {
        let mut s = vec![(x - 4.0, y - 5.0), (x + 4.0, y - 5.0), (x + w, y + 7.0 + w * f.tilt)];
        let m = 9;
        for i in 0..=m {
            let k = 1.0 - i as f32 / m as f32 * 2.0;
            let sway = (TAU * t + k * 2.5).sin() * 1.1;
            let drop = 12.0 - k * k * 3.0 + if i % 2 == 0 { 3.2 } else { 0.0 } + k * w * f.tilt;
            s.push((x + k * (w + 1.0) + sway - f.tilt * 8.0, y + drop));
        }
        s.push((x - w - f.tilt * 6.0, y + 6.0 - w * f.tilt));
        fill(l, &s, |_, _, u, v| {
            let fold = ((u * 2.5 + 0.1) * TAU).sin() * 0.13 * v;
            step(robe, 0.98 - v * 0.30 - (u - 0.36).abs() * 0.55 + fold)
        });
        let src = l.clone();
        for px in 0..GHOST_W {
            if let Some(low) = (0..GHOST_H).rev().find(|&py| src.get(px, py)[3] > 0) {
                if px % 3 != 0 && src.get(px, low - 3)[3] > 0 {
                    l.put(px, low - 2, robe[1]);
                }
            }
        }
    });
}

pub(super) fn hood(img: &mut Image, f: &Form, robe: &[Rgba], t: f32, who: i32) {
    let ((x, y), z) = (f.head, f.size);
    let flick = (TAU * t).sin() * 2.2;
    let q =
        |a: f32, b: f32| (x + (a * f.tilt.cos() - b * f.tilt.sin()) * z, y + (a * f.tilt.sin() + b * f.tilt.cos()) * z);
    // One cut of cloth, from the brow back into a long soft tip.
    let to = [(-31.0, -5.0), (-27.0, -4.0), (-27.0, 0.0), (-31.0, -8.0), (-22.0, 3.0), (-20.0, 6.0)][who as usize];
    let tip = (to.0 - flick * 0.4, to.1 + flick);
    part(img, robe[0], |l| {
        let mut cowl = curve(&[
            q(2.5, -13.5),
            q(10.0, -8.5),
            q(12.4, 1.0),
            q(9.4, 9.6),
            q(0.5, 12.5),
            q(-8.5, 10.0),
            q(-12.5, 3.5),
            q(-18.0, 1.5 + tip.1 * 0.3),
            q(tip.0 + 3.0, tip.1 + 3.6),
            q(tip.0, tip.1),
            q(tip.0 + 6.0, tip.1 - 2.6),
            q(-16.0, -7.5 + flick * 0.3),
            q(-7.0, -12.0),
        ]);
        // Frayed where the wind has had it longest.
        for (k, e) in cowl.iter_mut().enumerate() {
            if e.0 < x - 17.0 * z {
                e.1 += (rnd(k as i32 / 2, who, 95) - 0.5) * 3.4;
            }
        }
        fill(l, &cowl, |px, py, _, _| {
            let (dx, dy) = ((px as f32 + 0.5 - x) / (13.0 * z), (py as f32 + 0.5 - y) / (13.0 * z));
            let crease = if (dx + 0.45 + dy * 0.35).abs() < 0.07 && dy > -0.6 { 0.17 } else { 0.0 };
            step(robe, 0.70 - dy * 0.36 - (dx + 0.15).abs() * 0.24 - crease)
        });
        let oval = |r: f32| -> Vec<Pt> {
            (0..28)
                .map(|i| i as f32 / 28.0 * TAU)
                .map(|a| q(4.0 + a.cos() * (6.4 + r), 1.6 + a.sin() * (7.0 + r)))
                .collect()
        };
        fill(l, &oval(1.2), |_, _, _, v| step(robe, 1.02 - v * 0.75));
        const DARK: [Rgba; 3] = [hex(0x12142e), hex(0x1a2044), hex(0x263060)];
        fill(l, &oval(0.0), |_, _, _, v| {
            DARK[if v < 0.4 {
                0
            } else if v < 0.78 {
                1
            } else {
                2
            }]
        });
    });
    // One mended place.
    let (px, py) = q(-6.5, 2.0);
    img.rect(px as i32 - 2, py as i32 - 2, 5, 5, robe[2]);
    for k in [-1, 1, 3] {
        img.put(px as i32 - 3, py as i32 + k - 1, robe[0]);
        img.put(px as i32 + 3, py as i32 + k - 1, robe[0]);
    }
}

/// Not a face: two soft lights, low as embers, that come and go.
pub(super) fn lantern_eyes(img: &mut Image, f: &Form, t: f32) {
    let ((x, y), z) = (f.head, f.size);
    let g = 0.80 + 0.20 * (TAU * t).sin();
    for (ex, r) in [(1.4, 0.9f32), (7.0, 0.75)] {
        let (cx, cy) =
            (x + (ex * f.tilt.cos() - 2.0 * f.tilt.sin()) * z, y + (ex * f.tilt.sin() + 2.0 * f.tilt.cos()) * z);
        for py in -4..=4 {
            for px in -4..=4 {
                let d = ((px * px + py * py) as f32).sqrt() / r;
                let a = if d < 0.8 {
                    1.0
                } else if d < 1.5 {
                    0.62
                } else if d < 2.4 {
                    0.26
                } else if d < 3.4 {
                    0.10
                } else {
                    0.0
                };
                if a > 0.0 {
                    img.over(
                        cx as i32 + px,
                        cy as i32 + py,
                        fade(if d < 0.8 { hex(0xfff6cf) } else { hex(0xffd98a) }, (a * g * 255.0) as u8),
                    );
                }
            }
        }
    }
}
