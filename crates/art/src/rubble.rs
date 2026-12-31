//! Boulders in the air, and stone that runs through the ground.

use crate::color::step;
use crate::image::Image;
use crate::noise::rnd;
use crate::palette::*;
use crate::shape::{curve, fill, Pt};

/// Boulders turn over as they fly; the last cells are pieces of one.
pub const ROCK: i32 = 26;
pub const TURNS: i32 = 4;
pub const CHIPS: i32 = 3;
/// A ripple, rising and sinking.
pub const RIPPLE_W: i32 = 34;
pub const RIPPLE_H: i32 = 24;
pub const HEAVES: i32 = 4;

pub fn boulders() -> Image {
    let mut img = Image::new(ROCK * (TURNS + CHIPS), ROCK);
    for f in 0..TURNS + CHIPS {
        let mut one = Image::new(ROCK, ROCK);
        let r = if f < TURNS { 10.5 } else { 4.6 - (f - TURNS) as f32 };
        let turn = f as f32 / TURNS as f32 * std::f32::consts::TAU;
        let shape: Vec<Pt> = (0..8)
            .map(|i| {
                let a = i as f32 / 8.0 * std::f32::consts::TAU + turn;
                let far = r * (0.86 + 0.26 * rnd(i, if f < TURNS { 0 } else { f }, 1095));
                (13.0 + a.cos() * far, 13.0 + a.sin() * far)
            })
            .collect();
        fill(&mut one, &curve(&shape), |x, y, u, v| {
            step(&GNEISS, 0.98 - u * 0.42 - v * 0.44 + (rnd(x / 3, y / 3, 1096 + f as u32) - 0.5) * 0.2)
        });
        one.outline(CRAG[0]);
        img.stamp(&one, f * ROCK, 0);
    }
    img
}

pub fn ripples() -> Image {
    let mut img = Image::new(RIPPLE_W * HEAVES, RIPPLE_H);
    for f in 0..HEAVES {
        let mut one = Image::new(RIPPLE_W, RIPPLE_H);
        let up = [0.7, 1.0, 0.85, 0.6][f as usize];
        for (i, (x, tall, wide)) in
            [(7.0, 9.0, 4.0), (27.0, 8.0, 4.0), (12.0, 15.0, 5.0), (22.0, 13.0, 5.0), (17.0, 20.0, 6.0)]
                .into_iter()
                .enumerate()
        {
            let mut tooth = Image::new(RIPPLE_W, RIPPLE_H);
            let (foot, tip) = (RIPPLE_H as f32, x + (rnd(i as i32, f, 1097) - 0.5) * 6.0);
            let shape =
                [(x - wide, foot), (tip - 1.0, foot - tall * up), (tip + 1.5, foot - tall * up), (x + wide, foot)];
            fill(&mut tooth, &shape, |_, _, u, v| {
                step(&GNEISS, if u < 0.45 { 0.95 - v * 0.4 } else { 0.45 - v * 0.3 })
            });
            tooth.outline(CRAG[0]);
            one.stamp(&tooth, 0, 0);
        }
        img.stamp(&one, f * RIPPLE_W, 0);
    }
    img
}
