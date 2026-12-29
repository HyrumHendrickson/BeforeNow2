//! What the hero carries, in the hand and as signs in the corner of the screen.

use crate::color::{fade, hex, step};
use crate::image::{Image, Rgba};
use crate::noise::rnd;
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};

const STEEL: [Rgba; 5] = [hex(0x3a4458), hex(0x6d7b90), hex(0xa7b6c2), hex(0xdbe6e6), hex(0xffffff)];
const REED: [Rgba; 5] = [hex(0x5a3a26), hex(0x8f6236), hex(0xc4934e), hex(0xe6c27a), hex(0xfbe8b0)];
const WAX: [Rgba; 4] = [hex(0xb0946e), hex(0xdcc598), hex(0xf6e8c4), hex(0xfffbea)];

pub const ICON: i32 = 24;

/// Signs: pipes, candle, sword, whole heart, lost heart, dash, leap, cling.
pub fn icons() -> Image {
    let mut img = Image::new(ICON * 8, ICON);
    let painters: [fn(&mut Image); 8] = [pan_pipes, candle_sign, sword_sign, berry, bare_twig, dash, leap, cling];
    for (i, paint) in painters.into_iter().enumerate() {
        let mut one = Image::new(ICON, ICON);
        paint(&mut one);
        one.outline(INK);
        img.stamp(&one, i as i32 * ICON, 0);
    }
    img
}

fn pan_pipes(img: &mut Image) {
    for i in 0..6 {
        let (x, long) = (3 + i * 3, 17 - i * 2);
        for y in 0..long {
            img.put(x, 3 + y, REED[if y < 2 { 1 } else { 3 }]);
            img.put(x + 1, 3 + y, REED[if y < 2 { 0 } else { 2 }]);
        }
        img.put(x, 3, REED[4]);
    }
    img.rect(2, 8, 19, 2, CLOAK[3]);
    img.rect(2, 9, 19, 1, CLOAK[1]);
}

fn candle_sign(img: &mut Image) {
    img.rect(5, 20, 14, 2, GOLD[1]);
    img.rect(6, 19, 12, 1, GOLD[2]);
    img.rect(9, 9, 6, 10, WAX[2]);
    img.rect(13, 9, 2, 10, WAX[1]);
    img.rect(9, 9, 2, 7, WAX[3]);
    img.rect(8, 11, 1, 4, WAX[2]);
    img.rect(11, 6, 1, 3, INK);
}

fn sword_sign(img: &mut Image) {
    for k in 0..14 {
        img.rect(20 - k, 2 + k, 2, 2, STEEL[3]);
        img.put(21 - k, 3 + k, STEEL[1]);
        img.put(20 - k, 2 + k, STEEL[4]);
    }
    limb(img, (4.0, 13.0), (11.0, 20.0), 1.3, 1.3, &GOLD, 1500);
    limb(img, (6.0, 18.0), (3.0, 21.0), 1.5, 1.5, &BARK, 1501);
}

/// Hearts are rowan berries, which keep harm away.
fn berry(img: &mut Image) {
    twig(img);
    for (x, y, r) in [(8.0, 14.0, 5.2), (15.5, 13.0, 5.4), (12.0, 18.0, 4.6)] {
        disc(img, x, y, r, CLOAK[1]);
        disc(img, x - 0.4, y - 0.5, r - 0.9, CLOAK[3]);
        disc(img, x - 1.2, y - 1.4, r * 0.45, CLOAK[4]);
        img.put(x as i32 - 2, y as i32 - 3, hex(0xffe0c8));
    }
}

fn twig(img: &mut Image) {
    limb(img, (12.0, 12.0), (13.0, 3.0), 1.1, 0.8, &BARK, 1510);
    let leaf = curve(&[(13.0, 6.0), (17.0, 2.0), (22.0, 3.0), (18.0, 7.0)]);
    fill(img, &leaf, |_, _, u, v| step(&LEAF[2..], 0.9 - v * 0.6 - u * 0.1));
}

fn bare_twig(img: &mut Image) {
    twig(img);
    for (x, y) in [(8, 14), (15, 13), (12, 18)] {
        limb(img, (12.0, 9.0), (x as f32, y as f32), 0.7, 0.7, &BARK[1..4], 1511);
        disc(img, x as f32 + 0.5, y as f32 + 0.5, 1.8, BARK[2]);
        img.put(x, y, BARK[4]);
    }
}

fn stroke(img: &mut Image, pts: &[Pt]) {
    const MINT: [Rgba; 4] = [hex(0x3f9f9a), hex(0x7fe0c8), hex(0xc6fbe4), hex(0xffffff)];
    for p in pts.windows(2) {
        limb(img, p[0], p[1], 1.5, 1.5, &MINT, 1520);
    }
}

fn dash(img: &mut Image) {
    stroke(img, &[(11.0, 5.0), (19.0, 12.0), (11.0, 19.0)]);
    [(3.0, 8.0, 8.0), (2.0, 12.0, 12.0), (3.0, 16.0, 8.0)].iter().for_each(|&(a, y, b)| stroke(img, &[(a, y), (b, y)]));
}

fn leap(img: &mut Image) {
    stroke(img, &[(5.0, 12.0), (12.0, 4.0), (19.0, 12.0)]);
    stroke(img, &[(5.0, 20.0), (12.0, 12.0), (19.0, 20.0)]);
}

fn cling(img: &mut Image) {
    img.rect(17, 2, 4, 20, ROCK[3]);
    img.rect(17, 2, 1, 20, ROCK[5]);
    stroke(img, &[(14.0, 6.0), (6.0, 11.0), (14.0, 16.0)]);
    stroke(img, &[(14.0, 6.0), (14.0, 16.0)]);
}

pub const HAND: i32 = 32;

/// In hand, facing right: candle, pipes at the belt, pipes being played, the
/// sword slung behind, three moments of candle flame, and two notes of music.
pub fn in_hand() -> Image {
    let mut img = Image::new(HAND * 9, HAND);
    let mut put = |i: i32, line: bool, paint: &dyn Fn(&mut Image)| {
        let mut one = Image::new(HAND, HAND);
        paint(&mut one);
        if line {
            one.outline(INK);
        }
        img.stamp(&one, i * HAND, 0);
    };
    let sleeve = |img: &mut Image, from: Pt, to: Pt| {
        limb(img, from, to, 2.7, 2.2, &CLOAK[1..5], 1530);
        disc(img, to.0 + 1.0, to.1, 1.7, hex(0xf0c8a0));
    };
    put(0, true, &|img| {
        img.rect(18, 11, 4, 8, WAX[2]);
        img.rect(21, 11, 1, 8, WAX[1]);
        img.rect(18, 11, 1, 6, WAX[3]);
        img.rect(16, 19, 8, 2, GOLD[1]);
        img.rect(16, 19, 8, 1, GOLD[2]);
        sleeve(img, (9.0, 20.0), (17.0, 22.0));
    });
    put(1, true, &|img| {
        for i in 0..4 {
            img.rect(12 + i * 2, 15, 1, 8 - i, REED[3]);
            img.rect(13 + i * 2, 15, 1, 8 - i, REED[1]);
        }
        img.rect(11, 17, 9, 1, CLOAK[2]);
    });
    put(2, true, &|img| {
        for i in 0..5 {
            img.rect(14 + i * 2, 12, 1, 10 - i, REED[4]);
            img.rect(15 + i * 2, 12, 1, 10 - i, REED[2]);
        }
        img.rect(13, 15, 12, 1, CLOAK[2]);
        sleeve(img, (9.0, 23.0), (17.0, 19.0));
    });
    put(3, true, &|img| {
        for k in 0..22 {
            img.rect(6 + k * 3 / 5, 27 - k, 2, 1, BARK[if k % 5 == 0 { 4 } else { 2 }]);
        }
        limb(img, (16.0, 6.0), (23.0, 9.0), 1.2, 1.2, &GOLD, 1531);
        limb(img, (20.0, 7.0), (23.0, 2.0), 1.3, 1.3, &BARK, 1532);
        disc(img, 23.5, 1.8, 1.4, GOLD[2]);
    });
    for f in 0..3 {
        put(4 + f, false, &|img| {
            let lean = f as f32 - 1.0;
            let tongue = curve(&[(20.0, 10.5), (17.4, 7.0), (19.4 + lean, 1.5 + f as f32 * 0.6), (22.6, 7.0)]);
            fill(img, &tongue, |_, _, u, v| step(&FLAME[1..], 0.35 + v * 0.75 - (u - 0.5).abs() * 0.6));
        });
    }
    for (i, lift) in [(7, 0), (8, 3)] {
        put(i, true, &|img| {
            disc(img, 13.0, 19.0, 2.5, WISP[2]);
            img.rect(15, 8 + lift, 1, 11 - lift, WISP[3]);
            img.rect(16, 8 + lift, 3, 2, WISP[3]);
            if lift > 0 {
                disc(img, 20.0, 18.0, 2.2, WISP[2]);
                img.rect(21, 9, 1, 9, WISP[3]);
            }
        });
    }
    img
}

pub const SLASH: i32 = 80;
pub const SLASH_FRAMES: i32 = 7;

/// The blade's whole arc, over the shoulder and down, with light behind it.
pub fn slashes() -> Image {
    let mut img = Image::new(SLASH * SLASH_FRAMES, SLASH);
    for f in 0..SLASH_FRAMES {
        let mut one = Image::new(SLASH, SLASH);
        // Quick in the middle, slow at either end.
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let at = |f: f32| -2.25 + 3.1 * ease((f / (SLASH_FRAMES - 2) as f32).clamp(0.0, 1.0));
        let (now, was) = (at(f as f32), at(f as f32 - 1.6));
        let hilt = (34.0, 48.0);
        for y in 0..SLASH {
            for x in 0..SLASH {
                let (dx, dy) = (x as f32 + 0.5 - hilt.0, y as f32 + 0.5 - hilt.1);
                let (d, a) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx));
                if a > was && a < now && (13.0..36.0).contains(&d) {
                    let fresh = (a - was) / (now - was).max(0.01);
                    let edge = 1.0 - ((d - 27.0) / 10.0).abs().min(1.0);
                    let v = fresh * 0.7 + edge * 0.5 - rnd((d * 1.3) as i32, f, 1540) * 0.3;
                    if v > 0.32 {
                        one.put(x, y, fade(step(&STEEL[2..], v), (v * 210.0).min(235.0) as u8));
                    }
                }
            }
        }
        if f < SLASH_FRAMES - 1 {
            let tip = |r: f32| (hilt.0 + now.cos() * r, hilt.1 + now.sin() * r);
            let mut blade = Image::new(SLASH, SLASH);
            limb(&mut blade, tip(7.0), tip(33.0), 2.0, 0.9, &STEEL[1..], 1541);
            let (cx, cy) = tip(7.5);
            let (nx, ny) = (-now.sin() * 4.0, now.cos() * 4.0);
            limb(&mut blade, (cx - nx, cy - ny), (cx + nx, cy + ny), 1.2, 1.2, &GOLD, 1542);
            limb(&mut blade, tip(1.0), tip(6.0), 1.4, 1.4, &BARK, 1543);
            disc(&mut blade, hilt.0 + now.cos() * 2.0, hilt.1 + now.sin() * 2.0, 2.2, CLOAK[3]);
            blade.outline(INK);
            one.stamp(&blade, 0, 0);
        }
        img.stamp(&one, f * SLASH, 0);
    }
    img
}
