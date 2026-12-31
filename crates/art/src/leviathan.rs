//! What lies in the lake. Its long parts are strung from round segments along
//! a curve that is worked out afresh each frame, so they bend as they like and
//! no picture is ever turned. The head is painted whole.

use crate::color::{step, Ramp};
use crate::image::{Image, Rgba};
use crate::noise::{clods, rnd, smooth, FAR};
use crate::palette::*;
use crate::shape::{curve, disc, fill, limb, Pt};

/// Segments of every size from `THIN` to `THICK`, one in each cell, with the
/// line that goes round them in the row below.
pub const CELL: i32 = 64;
pub const THIN: i32 = 3;
pub const THICK: i32 = 29;
/// Suckers, and an open grasp, beside each other on one sheet.
pub const GRASP: i32 = 48;

pub const HEAD_W: i32 = 210;
pub const HEAD_H: i32 = 170;
/// The middle of the head in its picture. It faces right.
pub const HEAD_AT: (i32, i32) = (96, 82);
/// Shut, breathing in, breathing out, and spent.
pub const HEADS: i32 = 4;

pub fn segments() -> Image {
    beads(&ABYSS, 1700)
}

/// Round segments in the colours of `skin`, for anything long that bends.
pub fn beads(skin: &Ramp, seed: u32) -> Image {
    let n = THICK - THIN + 1;
    let mut img = Image::new(CELL * n, CELL * 2);
    for i in 0..n {
        let (r, mid) = ((THIN + i) as f32, (CELL / 2) as f32);
        let mut one = Image::new(CELL, CELL);
        for y in 0..CELL {
            for x in 0..CELL {
                let (dx, dy) = ((x as f32 + 0.5 - mid) / r, (y as f32 + 0.5 - mid) / r);
                let d = dx.hypot(dy);
                if d <= 1.0 {
                    let mottle = (smooth(x as f32 / 4.0, y as f32 / 4.0, FAR, seed + i as u32) - 0.5) * 0.30;
                    let rim = (d - 0.75).max(0.0) * 0.7;
                    one.put(x, y, step(skin, 0.60 - dx * 0.26 - dy * 0.34 - rim + mottle));
                }
            }
        }
        img.stamp(&one, i * CELL, 0);
        disc(&mut one, mid, mid, r + 1.3, skin[0]);
        img.stamp(&one, i * CELL, CELL);
    }
    img
}

pub fn grasps() -> Image {
    let mut img = Image::new(GRASP * 2, GRASP);
    // A sucker: a pale ring with a dark heart.
    let mid = GRASP as f32 / 2.0;
    disc(&mut img, mid, mid, 4.0, BRUISE[1]);
    disc(&mut img, mid - 0.3, mid - 0.3, 3.0, BRUISE[4]);
    disc(&mut img, mid, mid, 1.5, BRUISE[0]);
    // Three hooked fingers and what is between them.
    let mut one = Image::new(GRASP, GRASP);
    for (a, long) in [(0.55f32, 19.0), (1.57, 21.0), (2.60, 19.0)] {
        let knee = (mid + a.cos() * long * 0.6, mid + a.sin() * long * 0.6);
        let in_a = a + (1.57 - a) * 0.9;
        limb(&mut one, (mid, mid), knee, 6.5, 5.0, &ABYSS[1..], 1705);
        limb(&mut one, knee, (knee.0 + in_a.cos() * 10.0, knee.1 + in_a.sin() * 10.0), 4.5, 1.6, &ABYSS[1..], 1706);
        disc(&mut one, knee.0, knee.1, 1.8, BRUISE[4]);
    }
    disc(&mut one, mid, mid, 8.0, ABYSS[2]);
    disc(&mut one, mid, mid + 1.0, 4.5, BRUISE[2]);
    disc(&mut one, mid, mid + 1.0, 2.0, BRUISE[0]);
    one.outline(ABYSS[0]);
    img.stamp(&one, GRASP, 0);
    img
}

pub fn heads() -> Image {
    let mut img = Image::new(HEAD_W * HEADS, HEAD_H);
    for (i, (gape, heat, awake)) in
        [(2.0, 0, true), (15.0, 1, true), (30.0, 2, true), (18.0, 0, false)].into_iter().enumerate()
    {
        img.stamp(&head(gape, heat, awake), i as i32 * HEAD_W, 0);
    }
    img
}

fn at(x: f32, y: f32) -> Pt {
    (HEAD_AT.0 as f32 + x, HEAD_AT.1 as f32 + y)
}

fn part(img: &mut Image, f: impl FnOnce(&mut Image)) {
    let mut one = Image::new(img.w, img.h);
    f(&mut one);
    one.outline(ABYSS[0]);
    img.stamp(&one, 0, 0);
}

/// Wet hide, plated like old bark, lit from the upper left.
fn hide(x: i32, y: i32, light: f32, seed: u32) -> Rgba {
    let c = clods(x as f32, y as f32 * 1.4, 9.0, seed);
    let seam = if c.inside < 0.55 { 0.15 } else { 0.0 };
    let wet = if c.dx + c.dy < -0.62 { 0.16 } else { 0.0 };
    let mottle = (smooth(x as f32 / 9.0, y as f32 / 7.0, FAR, seed + 1) - 0.5) * 0.26;
    step(&ABYSS, light + mottle - seam + wet)
}

/// `gape` is how far the jaw has dropped, and `heat` how much fire shows.
fn head(gape: f32, heat: usize, awake: bool) -> Image {
    let mut img = Image::new(HEAD_W, HEAD_H);
    let m = &mut img;
    // A crown of spines, with torn skin strung between them.
    let spines = [
        (2.0, -48.0, 1.80f32, 34.0),
        (-18.0, -44.0, 2.10, 40.0),
        (-34.0, -34.0, 2.45, 38.0),
        (-46.0, -16.0, 2.85, 36.0),
        (-50.0, 4.0, 3.15, 30.0),
    ];
    part(m, |m| {
        let out = |(x, y, a, long): (f32, f32, f32, f32), k: f32| at(x + a.cos() * long * k, y - a.sin() * long * k);
        let mut web: Vec<Pt> = vec![at(6.0, -30.0), out(spines[0], 0.86)];
        for pair in spines.windows(2) {
            // It sags between one spine and the next.
            let (a, b) = (out(pair[0], 0.45), out(pair[1], 0.45));
            web.extend([((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0), out(pair[1], 0.86)]);
        }
        web.push(at(-30.0, 20.0));
        fill(m, &web, |x, y, _, v| step(&BRUISE[..4], 0.62 - v * 0.3 + (rnd(x / 3, y / 5, 1711) - 0.5) * 0.4));
    });
    for (i, (x, y, a, long)) in spines.into_iter().enumerate() {
        part(m, |m| {
            limb(m, at(x, y), at(x + a.cos() * long, y - a.sin() * long), 3.6, 0.8, &ABYSS[1..], 1712 + i as u32);
        });
    }
    let drop = |k: f32| gape * k;
    // The throat, and whatever is in it.
    let throat = [
        at(-22.0, 8.0),
        at(30.0, 4.0),
        at(74.0, 2.0),
        at(70.0, 12.0 + drop(1.0)),
        at(20.0, 22.0 + drop(0.7)),
        at(-20.0, 24.0),
    ];
    fill(m, &throat, |x, y, u, _| {
        let glow = heat as f32 * 0.34 + 0.5 - (u - 0.25).abs() * 1.1 + (rnd(x / 2, y / 2, 1720) - 0.5) * 0.25;
        if heat == 0 {
            step(&BRUISE[..3], 0.7 - u)
        } else {
            step(&FLAME, glow)
        }
    });
    // Lower jaw.
    let jaw = [
        at(-34.0, 10.0),
        at(-18.0, 20.0 + drop(0.2)),
        at(18.0, 20.0 + drop(0.75)),
        at(66.0, 10.0 + drop(1.05)),
        at(74.0, 13.0 + drop(1.05)),
        at(58.0, 25.0 + drop(1.0)),
        at(16.0, 37.0 + drop(0.7)),
        at(-26.0, 36.0),
        at(-42.0, 24.0),
    ];
    part(m, |m| fill(m, &curve(&jaw), |x, y, u, v| hide(x, y, 0.54 - v * 0.34 - u * 0.10, 1722)));
    // Teeth like needles, which never fitted together.
    let tooth = |m: &mut Image, x: f32, y: f32, long: f32| {
        let lean = (rnd(x as i32, y as i32, 1724) - 0.5) * 4.0;
        limb(m, at(x, y), at(x + lean, y + long), 1.5, 0.5, &SNOW[3..], 1725);
    };
    for k in 0..9 {
        let x = 2.0 + k as f32 * 8.0;
        let up = 19.0 + drop(0.55 + k as f32 * 0.058) - k as f32 * 0.9;
        tooth(m, x, up, -(6.0 + 5.0 * rnd(k, 0, 1726)));
    }
    // Upper skull.
    let skull = [
        at(-48.0, 22.0),
        at(-58.0, -4.0),
        at(-46.0, -34.0),
        at(-14.0, -52.0),
        at(20.0, -48.0),
        at(46.0, -28.0),
        at(72.0, -14.0),
        at(84.0, -2.0),
        at(76.0, 7.0),
        at(40.0, 8.0),
        at(4.0, 10.0),
        at(-22.0, 18.0),
    ];
    part(m, |m| fill(m, &curve(&skull), |x, y, u, v| hide(x, y, 0.86 - v * 0.52 - u * 0.16, 1728)));
    for k in 0..10 {
        tooth(m, 6.0 + k as f32 * 7.6, 7.0 - k as f32 * 0.2, 7.0 + 6.0 * rnd(k, 1, 1726));
    }
    // A brow ridge over more eyes than anything needs.
    part(m, |m| {
        let ridge =
            [at(-30.0, -30.0), at(0.0, -40.0), at(34.0, -32.0), at(58.0, -16.0), at(34.0, -23.0), at(2.0, -31.0)];
        fill(m, &curve(&ridge), |x, y, u, v| hide(x, y, 0.92 - v * 0.4 - u * 0.2, 1730));
    });
    for (i, (x, y, r)) in [
        (14.0, -15.0, 8.5),
        (36.0, -13.0, 6.0),
        (-6.0, -20.0, 5.5),
        (52.0, -8.0, 4.0),
        (-22.0, -14.0, 4.0),
        (0.0, -3.0, 3.5),
        (-34.0, -4.0, 3.0),
    ]
    .into_iter()
    .enumerate()
    {
        eye(m, at(x, y), r, if awake { 1.0 } else { 0.35 }, i as i32);
    }
    // Feelers about the mouth, and shells that settled long ago.
    for i in 0..9 {
        let x = -26.0 + i as f32 * 10.0;
        let foot = 33.0 + drop((x + 30.0) / 95.0) - (x - 10.0).abs() * 0.10;
        let long = 20.0 + 16.0 * rnd(i, 2, 1732);
        let sway = (i as f32 * 1.7).sin() * 7.0;
        part(m, |m| {
            limb(m, at(x, foot), at(x + sway, foot + long * 0.6), 2.6, 1.8, &ABYSS[1..], 1733);
            limb(m, at(x + sway, foot + long * 0.6), at(x + sway * 0.2, foot + long), 1.8, 0.7, &ABYSS[1..], 1734);
        });
    }
    for i in 0..16 {
        let (x, y) = at(-50.0 + rnd(i, 3, 1735) * 70.0, -40.0 + rnd(i, 4, 1735) * 50.0);
        if ABYSS[1..].contains(&m.get(x as i32, y as i32)) {
            disc(m, x, y, 2.6, BRUISE[1]);
            disc(m, x - 0.4, y - 0.4, 1.8, PALE_BARK[2]);
            m.put(x as i32, y as i32, BRUISE[0]);
        }
    }
    img
}

/// Pale, slit, and not looking at anything in particular.
fn eye(img: &mut Image, (x, y): Pt, r: f32, open: f32, seed: i32) {
    disc(img, x, y, r + 1.8, ABYSS[0]);
    for py in -(r as i32) - 1..=r as i32 + 1 {
        for px in -(r as i32) - 1..=r as i32 + 1 {
            let d = (px as f32).hypot(py as f32) / r;
            if d <= 1.0 && (py as f32 / r).abs() <= open {
                img.put(x as i32 + px, y as i32 + py, step(&WISP, 1.05 - d * 0.85));
            }
        }
    }
    let slit = (rnd(seed, 0, 1740) * 3.0) as i32 - 1;
    let half = (r * 0.72 * open) as i32;
    img.rect(x as i32 + slit, y as i32 - half, if r > 5.0 { 2 } else { 1 }, half * 2 + 1, ABYSS[0]);
}
