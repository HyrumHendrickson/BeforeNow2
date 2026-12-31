//! Light and dark, the same everywhere. Anything that shines calls `shine` or
//! `light`; a country is dark if its `Theme` says so. Neither knows of the
//! other, so a new fire lights every dark room and a new dark room needs only
//! a colour.

use super::{Blit, Scene, Tex, View};
use crate::color::{bayer, fade};
use crate::image::{Image, Rgba};
use crate::noise::{smooth, FAR};
use crate::theme::theme;
use crate::Id;

/// How far the hero sees by themselves, and by a candle, in pixels.
const BARE: f32 = 78.0;
const CANDLE: f32 = 190.0;
/// Light fades in steps, so that it stays drawn and not airbrushed.
const STEPS: f32 = 14.0;

/// A place that is lit: its centre in the level, how far it reaches, and how
/// much of the dark it clears at its heart, up to 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct Light {
    x: f32,
    y: f32,
    reach: f32,
    power: f32,
}

impl Scene<'_> {
    pub(super) fn light(&mut self, x: f32, y: f32, reach: f32, power: f32) {
        if power > 0.0 && reach > 0.0 {
            self.lights.push(Light { x, y, reach, power: power.min(1.0) });
        }
    }

    /// Puts a round picture of light in place, and pushes back the dark there.
    pub(super) fn shine(&mut self, halo: Id, x: i32, y: i32, alpha: u8, reach: f32) {
        let (w, h) = (self.art.get(halo).w, self.art.get(halo).h);
        self.put(Tex::Art(halo), [0, 0, w, h], x - w / 2, y - h / 2, false, alpha);
        self.light(x as f32, y as f32, reach, alpha as f32 / 215.0);
    }

    /// The hero can always see a little, and much further by a candle.
    pub(super) fn hero_light(&mut self) {
        let Some(h) = self.hero else { return };
        if self.cast.journey.is_some_and(|j| j.flame) {
            let flicker = if self.view.calm { 0.5 } else { smooth(self.view.time * 6.0, 7.0, FAR, 37) };
            self.light(h.x + h.facing * 10.0, h.y - 31.0, CANDLE - 8.0 + 16.0 * flicker, 1.0);
        } else {
            self.light(h.x, h.y - 20.0, BARE, 0.80);
        }
    }

    /// Lays the dark over everything so far, except where there is light.
    pub(super) fn darkness(&mut self) {
        if let Some(dark) = theme(self.lv.biome).dark.filter(|_| !self.view.bright) {
            let shade = shade(dark, &self.lights, self.view);
            let src = [0, 0, shade.w, shade.h];
            self.shade = Some(shade);
            self.out.push(Blit { tex: Tex::Shade, src, x: 0, y: 0, flip: false, alpha: 255 });
        }
    }
}

fn shade(dark: Rgba, lights: &[Light], v: View) -> Image {
    // How much of the dark is left at each pixel. Lights that meet add up.
    let mut left = vec![1.0f32; (v.w * v.h) as usize];
    for l in lights {
        let (cx, cy) = (l.x - v.x as f32, l.y - v.y as f32);
        let span = |c: f32, most: i32| {
            (((c - l.reach) as i32).clamp(0, most) as usize, ((c + l.reach) as i32 + 1).clamp(0, most) as usize)
        };
        let ((x0, x1), (y0, y1)) = (span(cx, v.w), span(cy, v.h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                let near = 1.0 - (dx * dx + dy * dy) / (l.reach * l.reach);
                if near > 0.0 {
                    left[y * v.w as usize + x] *= 1.0 - l.power * near * near * (3.0 - 2.0 * near);
                }
            }
        }
    }
    Image::from_fn(v.w, v.h, |x, y| {
        let t = left[(y * v.w + x) as usize];
        let t = if t < 1.0 { ((t * STEPS + bayer(x, y) * 0.6).round() / STEPS).clamp(0.0, 1.0) } else { 1.0 };
        fade(dark, (dark[3] as f32 * t) as u8)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Rgba = [1, 2, 3, 200];
    const VIEW: View = View { x: 100, y: 50, w: 300, h: 200, time: 0.0, calm: true, bright: false };

    #[test]
    fn light_clears_the_dark_around_it_and_nowhere_else() {
        let img = shade(DARK, &[Light { x: 200.0, y: 150.0, reach: 60.0, power: 1.0 }], VIEW);
        assert_eq!(img.get(100, 100)[3], 0, "the heart of a light is clear");
        assert_eq!(img.get(180, 100), DARK, "beyond its reach nothing changes");
        let ring = img.get(140, 100)[3];
        assert!(ring > 0 && ring < DARK[3], "and between them it fades: {ring}");
    }

    #[test]
    fn a_light_out_of_sight_is_harmless_and_two_are_brighter_than_one() {
        let far = Light { x: -900.0, y: 9000.0, reach: 60.0, power: 1.0 };
        assert!(shade(DARK, &[far], VIEW).px.iter().all(|&c| c == DARK));
        let dim = Light { x: 200.0, y: 150.0, reach: 60.0, power: 0.5 };
        let at = |l: &[Light]| shade(DARK, l, VIEW).get(100, 100)[3];
        assert!(at(&[dim, dim]) < at(&[dim]));
    }
}
