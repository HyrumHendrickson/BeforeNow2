//! What the hero carries, in the hand and as signs in the corner of the screen.

use crate::color::{hex, step};
use crate::image::{Image, Rgba, CLEAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};
use world::{Item, Spell};

const REED: [Rgba; 5] = [hex(0x5a3a26), hex(0x8f6236), hex(0xc4934e), hex(0xe6c27a), hex(0xfbe8b0)];
const WAX: [Rgba; 4] = [hex(0xb0946e), hex(0xdcc598), hex(0xf6e8c4), hex(0xfffbea)];

pub const ICON: i32 = 24;

/// Where the signs stand on the sheet: every item in its order, then a whole
/// heart and a lost one, then every incantation in its order, then a heart as
/// it ripens, from one green berry to all but whole.
pub const HEART: usize = Item::ALL.len();
pub const SPELLS: usize = HEART + 2;
pub const RIPENING: usize = SPELLS + Spell::ALL.len();
/// Steps from a bare twig to a whole heart. Neither end is among the pictures.
pub const STAGES: usize = 24;

pub fn icons() -> Image {
    let mut img = Image::new(ICON * (RIPENING + STAGES - 1) as i32, ICON);
    let painters: [fn(&mut Image); RIPENING] = [
        pan_pipes,
        candle_sign,
        sword_sign,
        shield_sign,
        boomerang_sign,
        key_sign,
        relic_sign,
        berry,
        bare_twig,
        fireball_sign,
        heartfire_sign,
        ripening_sign,
    ];
    for i in 0..RIPENING + STAGES - 1 {
        let mut one = Image::new(ICON, ICON);
        match painters.get(i) {
            Some(paint) => paint(&mut one),
            None => ripening(&mut one, (i + 1 - RIPENING) as f32 / STAGES as f32),
        }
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

fn shield_sign(img: &mut Image) {
    shield(img, (12.0, 12.0), (9.0, 9.6));
}

fn boomerang_sign(img: &mut Image) {
    boomerang(img, (7.5, 16.5), 2.3);
}

/// An iron key, older than the locks it opens.
pub fn key(img: &mut Image, (x, y): Pt, long: f32) {
    let ring = 4.2;
    disc(img, x, y, ring, GOLD[1]);
    disc(img, x - 0.6, y - 0.6, ring - 1.4, GOLD[2]);
    disc(img, x, y, ring - 2.2, CLEAR);
    let end = (x + long * 0.71, y + long * 0.71);
    limb(img, (x + 2.8, y + 2.8), end, 1.3, 1.3, &GOLD, 1514);
    for back in [0.0, 3.6] {
        let (bx, by) = (end.0 - back * 0.71, end.1 - back * 0.71);
        limb(img, (bx, by), (bx + 3.0, by - 3.0), 1.0, 1.0, &GOLD, 1515);
    }
}

fn key_sign(img: &mut Image) {
    key(img, (7.0, 7.0), 17.0);
}

/// A little house of gold and glass, with something in it that shines.
pub fn relic(img: &mut Image, (x, y): Pt) {
    let (x, y) = (x as i32, y as i32);
    for k in 0..5 {
        img.rect(x - k, y - 9 + k, k * 2 + 1, 1, GOLD[if k % 2 == 0 { 2 } else { 1 }]);
    }
    img.rect(x, y - 11, 1, 3, GOLD[2]);
    img.rect(x - 1, y - 10, 3, 1, GOLD[2]);
    img.rect(x - 4, y - 4, 9, 9, GOLD[1]);
    img.rect(x - 3, y - 3, 7, 7, hex(0xbfeee2));
    img.rect(x - 2, y - 2, 4, 5, WISP[3]);
    img.rect(x, y - 3, 1, 7, GOLD[0]);
    img.rect(x - 5, y + 5, 11, 2, GOLD[0]);
    img.rect(x - 5, y + 5, 11, 1, GOLD[2]);
}

fn relic_sign(img: &mut Image) {
    relic(img, (12.0, 13.0));
}

/// Incantations are signs burnt into bark.
fn rune(img: &mut Image) {
    disc(img, 12.0, 12.0, 9.6, BARK[1]);
    disc(img, 11.6, 11.6, 8.4, BARK[2]);
}

fn fireball_sign(img: &mut Image) {
    rune(img);
    let flame = curve(&[(4.5, 17.5), (9.0, 9.0), (17.0, 5.0), (18.5, 11.0), (14.0, 16.5), (8.0, 17.0)]);
    fill(img, &flame, |_, _, u, v| step(&FLAME, 0.25 + u * 0.75 - v * 0.1));
}

fn heartfire_sign(img: &mut Image) {
    rune(img);
    for (x, y, r) in [(9.0, 14.0, 3.6), (14.6, 14.0, 3.6), (11.8, 17.0, 3.0)] {
        disc(img, x, y, r, CLOAK[2]);
        disc(img, x - 0.8, y - 0.9, r * 0.55, CLOAK[4]);
    }
    let flame = curve(&[(9.0, 10.5), (9.5, 6.5), (12.5, 2.0), (14.0, 6.0), (15.0, 10.5), (12.0, 12.0)]);
    fill(img, &flame, |_, _, u, v| step(&FLAME[1..], 0.3 + v * 0.7 - (u - 0.5).abs() * 0.5));
}

fn ripening_sign(img: &mut Image) {
    rune(img);
    limb(img, (6.0, 18.0), (16.5, 7.5), 1.2, 1.0, &STEEL[1..], 1516);
    limb(img, (6.0, 13.6), (10.4, 18.0), 1.0, 1.0, &GOLD, 1517);
    fruit(img, (16.0, 15.0, 3.6), RED);
    fruit(img, (9.5, 7.5, 2.8), GREEN);
}

/// A round shield: planks, an iron rim, and a boss that catches the light.
pub fn shield(img: &mut Image, (x, y): Pt, (rx, ry): Pt) {
    for py in (y - ry) as i32 - 1..=(y + ry) as i32 + 1 {
        for px in (x - rx) as i32 - 1..=(x + rx) as i32 + 1 {
            let (dx, dy) = ((px as f32 + 0.5 - x) / rx, (py as f32 + 0.5 - y) / ry);
            let d = (dx * dx + dy * dy).sqrt();
            let light = 0.62 - (dx + dy) * 0.30;
            let c = match d {
                _ if d > 1.0 => continue,
                _ if d > 0.80 => step(&STEEL[..4], light),
                _ if d < 0.30 => step(&GOLD, light + 0.15),
                // A pale cross, so that it is known at a glance.
                _ if dx.abs() < 0.16 || dy.abs() < 0.13 => step(&WHEAT, light),
                _ => step(&BARK[1..], light - if px % 4 == 0 { 0.2 } else { 0.0 }),
            };
            img.put(px, py, c);
        }
    }
}

/// Two arms from an elbow, which points along `turn`.
pub fn boomerang(img: &mut Image, elbow: Pt, turn: f32) {
    for side in [-1.0, 1.0] {
        let a = turn + std::f32::consts::PI + side * 0.85;
        let tip = (elbow.0 + a.cos() * 9.5, elbow.1 + a.sin() * 9.5);
        limb(img, elbow, tip, 2.3, 1.5, &WHEAT, 1512);
        // A band near each end.
        let (bx, by) = (elbow.0 + a.cos() * 7.0, elbow.1 + a.sin() * 7.0);
        img.put(bx as i32, by as i32, FALLS[1]);
        img.put(bx as i32, by as i32 + 1, FALLS[0]);
    }
}

pub const SPIN: i32 = 24;
pub const SPINS: i32 = 8;

/// The boomerang in the air, through one turn.
pub fn spinning() -> Image {
    let mut img = Image::new(SPIN * SPINS, SPIN);
    for f in 0..SPINS {
        let turn = f as f32 / SPINS as f32 * std::f32::consts::TAU;
        let mut one = Image::new(SPIN, SPIN);
        boomerang(&mut one, (12.0 + turn.cos() * 3.5, 12.0 + turn.sin() * 3.5), turn);
        one.outline(INK);
        img.stamp(&one, f * SPIN, 0);
    }
    img
}

/// Where the three berries of a heart hang.
const BERRIES: [(f32, f32, f32); 3] = [(8.0, 14.0, 5.2), (15.5, 13.0, 5.4), (12.0, 18.0, 4.6)];
const RED: [Rgba; 4] = [CLOAK[1], CLOAK[3], CLOAK[4], hex(0xffe0c8)];
const GREEN: [Rgba; 4] = [LEAF[1], LEAF[4], LEAF[5], LEAF[6]];

/// Hearts are rowan berries, which keep harm away.
fn berry(img: &mut Image) {
    twig(img);
    BERRIES.iter().for_each(|&b| fruit(img, b, RED));
}

fn fruit(img: &mut Image, (x, y, r): (f32, f32, f32), [rim, skin, light, gleam]: [Rgba; 4]) {
    disc(img, x, y, r, rim);
    disc(img, x - 0.4, y - 0.5, r - 0.9, skin);
    disc(img, x - 1.2, y - 1.4, r * 0.45, light);
    img.put(x as i32 - 2, y as i32 - 3, gleam);
}

/// A lost heart coming back, from 0 to 1. Each berry in turn buds and swells
/// green for the first half of its time, then turns and fills out red.
fn ripening(img: &mut Image, whole: f32) {
    bare_twig(img);
    for (i, &(x, y, r)) in BERRIES.iter().enumerate() {
        let t = (whole * 3.0 - i as f32).clamp(0.0, 1.0);
        let skin = match t {
            _ if t == 0.0 => continue,
            _ if t <= 0.5 => GREEN,
            _ if t <= 0.7 => [TURNING[1], TURNING[4], TURNING[5], TURNING[6]],
            _ if t < 1.0 => [AUTUMN[1], AUTUMN[3], AUTUMN[4], AUTUMN[6]],
            _ => RED,
        };
        let size = if t <= 0.5 { 1.6 + (r - 2.8) * t * 2.0 } else { r - 1.2 + 1.2 * (t * 2.0 - 1.0) };
        fruit(img, (x, y, size), skin);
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

pub const HAND: i32 = 32;

/// Worn or in hand, facing right: candle, pipes at the belt, pipes being played, the
/// sword slung behind, three moments of candle flame, two notes of music, the
/// shield on the back, the boomerang in the belt, a key, and the relic.
pub fn in_hand() -> Image {
    let mut img = Image::new(HAND * 13, HAND);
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
    put(9, true, &|img| shield(img, (16.0, 16.0), (7.5, 9.5)));
    put(10, true, &|img| boomerang(img, (16.0, 11.0), -1.6));
    put(11, true, &|img| {
        key(img, (17.0, 14.0), 11.0);
        sleeve(img, (9.0, 20.0), (15.0, 17.0));
    });
    put(12, true, &|img| {
        relic(img, (20.0, 13.0));
        sleeve(img, (9.0, 21.0), (17.0, 21.0));
    });
    img
}
