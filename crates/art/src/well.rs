//! Wells, the ways between rooms. A ring of old stones, a post with a rope,
//! and somewhere else at the bottom. Painted once for each country.

use crate::color::{bayer, fade, hex, step};
use crate::image::Image;
use crate::noise::{rnd, smooth, FAR};
use crate::palette::*;
use crate::relics::each;
use crate::shape::{fill, limb};
use crate::theme::Theme;
use sim::tune::WELL_RIM;

pub const WELL_W: i32 = 76;
pub const WELL_H: i32 = 62;
const MID: f32 = WELL_W as f32 / 2.0;
/// The ground, two rows up so that the stones sit in the grass, and the rim.
const BASE: f32 = (WELL_H - 2) as f32;
const RIM: f32 = BASE - WELL_RIM;
/// Half the width of the ring, and of its mouth.
const RING: f32 = 22.0;
const MOUTH: f32 = 17.0;

pub fn wells() -> Image {
    each(WELL_W, WELL_H, |img, th| {
        post(img, th);
        let mut ring = Image::new(img.w, img.h);
        wall(&mut ring, th);
        rim(&mut ring, th);
        ring.outline(th.deep);
        img.stamp(&ring, 0, 0);
        bucket(img, th);
        growth(img, th);
    })
}

/// A leaning post and its arm, with the rope going down beside the mouth.
fn post(img: &mut Image, th: &Theme) {
    let mut one = Image::new(img.w, img.h);
    limb(&mut one, (11.0, BASE), (13.0, 5.0), 2.8, 2.1, th.wood, 1400);
    limb(&mut one, (7.0, 9.0), (24.0, 6.5), 1.7, 1.4, th.wood, 1401);
    limb(&mut one, (12.0, 20.0), (19.0, 8.0), 1.2, 1.2, th.wood, 1402);
    one.outline(INK);
    for y in 8..RIM as i32 + 2 {
        one.put(23, y, if y % 3 == 0 { GOLD[0] } else { WHEAT[0] });
    }
    img.stamp(&one, 0, 0);
}

/// Courses of rounded blocks that follow the curve of the ring.
fn wall(img: &mut Image, th: &Theme) {
    for x in 0..WELL_W {
        let u = (x as f32 + 0.5 - MID) / RING;
        if u.abs() >= 1.0 {
            continue;
        }
        let bow = (1.0 - u * u).sqrt() * 5.0;
        for y in RIM as i32..=(BASE + bow - 4.0) as i32 {
            let down = y as f32 - RIM - bow + 5.0;
            let course = (down / 6.5).floor();
            // Blocks look narrower as the wall turns away.
            let round = u.asin() * 3.1 + course * 0.5 + rnd(course as i32, 0, 1405) * 0.3;
            let (block, across, up) = (round.floor(), round.fract().rem_euclid(1.0), (down / 6.5).fract());
            let joint = !(0.09..0.92).contains(&across) || up > 0.86;
            let tone = rnd(block as i32, course as i32, 1406) * 0.26;
            let grain = (smooth(x as f32 / 3.0, y as f32 / 3.0, FAR, 1407) - 0.5) * 0.18;
            let v = 0.66 - u * 0.34 + tone + grain - up * 0.18;
            img.put(x, y, if joint { th.rock[0] } else { step(th.rock, v) });
        }
    }
}

/// Worn capstones round a dark mouth.
fn rim(img: &mut Image, th: &Theme) {
    let oval = |x: i32, y: i32, rx: f32, ry: f32| {
        ((x as f32 + 0.5 - MID) / rx).powi(2) + ((y as f32 + 0.5 - RIM) / ry).powi(2) < 1.0
    };
    for y in RIM as i32 - 8..RIM as i32 + 9 {
        for x in 0..WELL_W {
            let (dx, dy) = (x as f32 + 0.5 - MID, y as f32 + 0.5 - RIM);
            if oval(x, y, MOUTH, 4.0) {
                // The far side of the shaft shows a little, then nothing.
                let far = !oval(x, y - 2, MOUTH, 4.0) && dy < 0.0;
                img.put(x, y, if far { th.rock[0] } else { th.deep });
            } else if oval(x, y, RING + 1.0, 6.6) {
                let turn = (dy * 3.2).atan2(dx) * 2.2 + 0.3;
                let joint = turn.rem_euclid(1.0) < 0.10;
                let v = 0.90 - dx / RING * 0.18 - f32::from(dy > 4.0) * 0.22 + rnd(turn.floor() as i32, 0, 1408) * 0.14;
                img.put(x, y, if joint { th.rock[1] } else { step(th.rock, v) });
            }
        }
    }
}

fn bucket(img: &mut Image, th: &Theme) {
    let mut one = Image::new(img.w, img.h);
    let (x, y) = (65.0, BASE);
    fill(&mut one, &[(x - 5.0, y - 9.0), (x + 5.0, y - 9.0), (x + 3.8, y), (x - 3.8, y)], |px, _, u, _| {
        step(th.wood, 0.86 - u * 0.5 - if px % 3 == 0 { 0.16 } else { 0.0 })
    });
    one.rect(x as i32 - 5, y as i32 - 7, 10, 1, th.rock[3]);
    one.rect(x as i32 - 4, y as i32 - 3, 8, 1, th.rock[2]);
    one.rect(x as i32 - 4, y as i32 - 9, 8, 1, th.deep);
    one.outline(INK);
    img.stamp(&one, 0, 0);
}

/// Moss over the stones, or snow, and grass about the foot.
fn growth(img: &mut Image, th: &Theme) {
    for x in 15..62 {
        let u = (x as f32 + 0.5 - MID) / (RING + 1.0);
        if u.abs() < 1.0 {
            let edge = RIM + (1.0 - u * u).sqrt() * 6.0;
            let deep = (smooth(x as f32 / 6.0, 0.0, FAR, 1410) * 9.0) as i32 - 3;
            for k in 0..deep {
                img.put(x, edge as i32 - 2 + k, step(th.turf, 0.92 - 0.11 * k as f32));
            }
        }
    }
    for x in 6..72 {
        for k in 0..(smooth(x as f32 / 4.0, 1.0, FAR, 1411) * 9.0) as i32 - 2 {
            img.put(x, WELL_H - 1 - k, step(th.turf, 0.42 + 0.09 * k as f32));
        }
    }
}

pub const SHAFT_W: i32 = 34;
pub const SHAFT_H: i32 = 58;

/// Light from elsewhere, standing in the mouth of a well that leads there.
pub fn shaft() -> Image {
    Image::from_fn(SHAFT_W, SHAFT_H, |x, y| {
        let dx = (x as f32 + 0.5 - MOUTH) / MOUTH;
        // Its foot is the front half of the mouth.
        let low = (SHAFT_H - 4) as f32 + (1.0 - dx * dx).max(0.0).sqrt() * 3.6;
        if y as f32 > low {
            return fade(LIGHT, 0);
        }
        let up = 1.0 - y as f32 / SHAFT_H as f32;
        let ripple = (smooth(x as f32 / 3.0, y as f32 / 15.0, FAR, 1412) - 0.5) * 0.45;
        let v = (1.0 - dx * dx * 0.7 - up * 1.05 + ripple * (1.0 - up)).clamp(0.0, 1.0);
        let a = ((v * 7.0 + bayer(x, y) * 0.6).round() / 7.0).clamp(0.0, 1.0);
        fade(step(&[hex(0xf2c879), hex(0xffe3a4), hex(0xfff7dc)], v), (a * 190.0) as u8)
    })
}
