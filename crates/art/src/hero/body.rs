//! Dresses a pose: legs, cloak and hood, on a picture of any size.

use super::Pose;
use crate::color::{hex, step};
use crate::image::{Image, Rgba};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};
use std::f32::consts::TAU;

/// Paints a pose with the feet on the bottom row, in the middle of the picture.
pub fn paint(img: &mut Image, p: &Pose) {
    let (mid, ground) = (img.w as f32 / 2.0, (img.h - 1) as f32);
    let hip = (mid + p.lean * 0.3, ground - 9.0 + p.drop * 0.6);
    let shoulder = (mid + p.lean * 0.7 + 1.0, ground - 19.5 + p.drop);
    let mut figure = Image::new(img.w, img.h);
    // The far leg, then the near one.
    for (i, &(fx, fy)) in p.feet.iter().enumerate() {
        leg(&mut figure, (hip.0 + fx.signum(), hip.1), (mid + fx, ground + fy), i == 1);
    }
    cloak(&mut figure, p, mid, ground);
    hood(&mut figure, p, mid, ground);
    figure.outline(INK);
    // One arm behind the cloak and one across it, each with its own line.
    let [far, near] = p.hands.map(|hand| {
        let mut arm = Image::new(img.w, img.h);
        if let Some((x, y)) = hand {
            sleeve(&mut arm, shoulder, (mid + x, ground + y));
            arm.outline(INK);
        }
        arm
    });
    [far, figure, near].iter().for_each(|part| img.stamp(part, 0, 0));
}

pub fn sleeve(img: &mut Image, shoulder: Pt, hand: Pt) {
    limb(img, shoulder, hand, 3.4, 2.4, &CLOAK[1..5], 1530);
    disc(img, hand.0, hand.1, 1.9, hex(0xf0c8a0));
}

fn leg(img: &mut Image, hip: Pt, foot: Pt, near: bool) {
    const LEG: [Rgba; 3] = [hex(0x2c1f30), hex(0x43303f), hex(0x5a4350)];
    let shade = if near { &BARK[2..] } else { &BARK[1..4] };
    limb(img, hip, (foot.0, foot.1 - 3.0), 2.0, 1.7, &LEG, 150);
    let (x, y) = (foot.0.round() as i32, foot.1.round() as i32);
    img.rect(x - 2, y - 4, 4, 4, step(shade, 0.4));
    img.rect(x - 2, y - 1, 6, 1, step(shade, 0.05));
    img.rect(x - 2, y - 3, 5, 2, step(shade, 0.45));
    img.rect(x - 1, y - 5, 3, 1, step(shade, 0.8));
    img.rect(x + 1, y - 3, 2, 1, step(shade, 0.8));
}

fn cloak(img: &mut Image, p: &Pose, c: f32, g: f32) {
    let (cx, d) = (c + p.lean * 0.55, p.drop);
    let neck = g - 22.0 + d;
    let hem = g - 5.5 - p.lift * 0.35 + d * 0.3;
    let back = (c - 9.5 - p.trail, hem - p.lift);
    let front = (c + 9.0 - p.trail * 0.25, hem - p.lift * 0.25);
    let mid = c - p.trail * 0.6;
    let shape = curve(&[
        (cx - 5.5, neck),
        (cx + 5.0, neck),
        (cx + 8.0, neck + 7.0),
        front,
        (front.0 - 4.0, hem + 1.2),
        (mid, hem + 0.4),
        (back.0 + 3.5, back.1 + 1.6),
        back,
        (cx - 8.8 - p.trail * 0.35, neck + 7.0),
    ]);
    fill(img, &shape, |_, _, u, v| {
        let fold = ((u * 3.1 + 0.12 + p.trail * 0.05) * TAU * (0.75 + 0.25 * v)).sin();
        let light = 0.80 - (u - 0.42).abs() * 0.75 + fold * 0.17 * (0.3 + v) - (1.0 - v).powi(3) * 0.45;
        step(&CLOAK, light)
    });
    trim(img);
}

/// A stitched gold line just above the hem.
fn trim(img: &mut Image) {
    let src = img.clone();
    let red = |x, y| CLOAK.contains(&src.get(x, y));
    for x in 0..img.w {
        let Some(low) = (0..img.h).rev().find(|&y| red(x, y)) else { continue };
        if red(x, low - 2) {
            img.put(x, low - 1, GOLD[if x % 3 == 0 { 0 } else { 1 }]);
        }
    }
}

fn hood(img: &mut Image, p: &Pose, c: f32, g: f32) {
    let (x, y) = (c + p.lean, g - 26.5 + p.drop);
    let tip = (x - 13.5 - p.trail * 0.7, y - 1.0 - p.lift * 0.9);
    let cowl = curve(&[
        (x + 1.5, y - 10.2),
        (x + 8.2, y - 5.5),
        (x + 9.8, y + 1.5),
        (x + 7.0, y + 7.6),
        (x, y + 8.8),
        (x - 7.0, y + 7.0),
        (x - 9.6, y + 1.0),
        (tip.0 + 1.0, tip.1 + 1.6),
        tip,
        (x - 7.5, y - 7.2),
    ]);
    fill(img, &cowl, |px, py, _, _| {
        let (dx, dy) = ((px as f32 + 0.5 - x) / 10.0, (py as f32 + 0.5 - y) / 10.0);
        let crease = if (dx + 0.45 + dy * 0.35).abs() < 0.07 && dy > -0.6 { 0.2 } else { 0.0 };
        step(&CLOAK, 0.60 - dy * 0.42 - (dx + 0.1).abs() * 0.22 - crease)
    });
    // The rim of the hood catches the light around a face lost in shadow.
    let (fx, fy) = (x + 3.6, y + 1.0);
    let oval = |r: f32| -> Vec<Pt> {
        (0..24).map(|i| i as f32 / 24.0 * TAU).map(|a| (fx + a.cos() * (4.9 + r), fy + a.sin() * (5.3 + r))).collect()
    };
    fill(img, &oval(1.3), |_, _, _, v| step(&CLOAK, 1.05 - v * 0.6));
    fill(img, &oval(0.0), |_, _, _, v| if v < 0.3 { hex(0x140a16) } else { hex(0x24132a) });
    for ex in [fx - 1.6, fx + 2.4] {
        let (ex, ey) = (ex.floor() as i32, (fy - 0.5).round() as i32);
        if p.open {
            img.rect(ex, ey - 1, 2, 3, LIGHT);
            img.put(ex, ey - 1, hex(0xfffbe8));
        } else {
            img.rect(ex, ey + 1, 2, 1, GOLD[1]);
        }
    }
    disc(img, x + 2.5, y + 9.0, 1.6, GOLD[1]);
    img.put(x as i32 + 2, y as i32 + 8, GOLD[2]);
}
