//! Paints one tile's worth of world at a time, but thinks in pixels, so no
//! two stretches of earth or turf ever repeat.

use crate::color::{hex, mix, step};
use crate::image::{Image, Rgba};
use crate::noise::{clods, fbm, hash, rnd, smooth, FAR};
use crate::theme::{theme, Theme};
use world::{Level, Tile, TILE};

/// How many tiles deep the earth keeps getting darker.
const DEPTH: i32 = 4;

pub fn paint_tile(img: &mut Image, lv: &Level, tx: i32, ty: i32, ox: i32, oy: i32) {
    let th = theme(lv.biome);
    let below = lv.get_clamped(tx, ty + 1);
    match lv.get_clamped(tx, ty) {
        Tile::Ground => earth(img, th, lv, tx, ty, ox, oy),
        Tile::Plank => plank(img, th, lv, tx, ty, ox, oy),
        Tile::Thorn => {
            if !lv.walled(tx, ty) {
                sprigs(img, th, tx, ty, ox, oy);
            }
            bramble(img, tx, ox, oy);
        }
        Tile::Air if below == Tile::Ground => sprigs(img, th, tx, ty, ox, oy),
        Tile::Air | Tile::Water | Tile::Hollow => {}
    }
    if lv.get_clamped(tx, ty) != Tile::Ground && lv.get_clamped(tx, ty - 1) == Tile::Ground {
        roots(img, th, tx, ty, ox, oy);
    }
}

/// How far turf hangs down the face of the earth in this column.
fn fringe(wx: i32) -> i32 {
    let blade = wx.div_euclid(5);
    let mid = blade * 5 + 1 + (hash(blade, 0, 1) % 3) as i32;
    let len = 3 + (hash(blade, 1, 1) % 6) as i32;
    let swell = (smooth(wx as f32 / 14.0, 0.0, FAR, 2) * 4.0) as i32;
    4 + swell + (len - (wx - mid).abs() * 2).max(0)
}

fn earth(img: &mut Image, th: &Theme, lv: &Level, tx: i32, ty: i32, ox: i32, oy: i32) {
    let solid = |dx: i32, dy: i32| lv.get_clamped(tx + dx, ty + dy) == Tile::Ground;
    let mut air = vec![];
    for dy in -DEPTH..=DEPTH {
        for dx in -DEPTH..=DEPTH {
            if !solid(dx, dy) {
                air.push((dx * TILE, dy * TILE));
            }
        }
    }
    let bare = lv.get_clamped(tx, ty - 1) == Tile::Water || lv.walled(tx, ty - 1);
    let far = (DEPTH * TILE) as f32;
    // Banks meet water cleanly; only faces open to the air crumble.
    let open = |dx: i32, dy: i32| !solid(dx, dy) && lv.get_clamped(tx + dx, ty + dy) != Tile::Water;
    let (up, down, left, right) = (!solid(0, -1), open(0, 1), open(-1, 0), open(1, 0));
    for py in 0..TILE {
        for px in 0..TILE {
            let (wx, wy) = (tx * TILE + px, ty * TILE + py);
            let gap = |p: i32, a: i32| (a - p).max(p - a - TILE + 1).max(0);
            let near = air.iter().map(|&(ax, ay)| (gap(px, ax).pow(2) + gap(py, ay).pow(2)) as f32);
            let edge = near.fold(far * far, f32::min).sqrt();
            // Faces are slightly eaten away and corners rounded.
            let (l, r) = (if left { px } else { 99 }, if right { TILE - 1 - px } else { 99 });
            let (u, d) = (if up { py } else { 99 }, if down { TILE - 1 - py } else { 99 });
            let bite = (smooth(wx as f32 / 5.0, wy as f32 / 5.0, FAR, 3) * 2.6) as i32;
            let side = l.min(r);
            if side < bite - i32::from(u < 6) || d < bite || side + d < 5 || side + u < 2 {
                continue;
            }
            // Nothing green grows under murky water, or in the dark of a cave.
            let hang = if th.boards && !bare {
                6
            } else if bare {
                0
            } else {
                fringe(wx) + (5 - side).max(0) * 2
            };
            let c = if u < hang { turf(th, wx, wy, u, hang) } else { soil(th, wx, wy, edge, u - hang, l, d) };
            img.put(ox + px, oy + py, c);
        }
    }
}

fn turf(th: &Theme, wx: i32, wy: i32, u: i32, hang: i32) -> Rgba {
    if th.boards {
        // Floorboards, seen along their edge.
        let end = (wx + (hash(wx.div_euclid(46), 0, 12) % 9) as i32).rem_euclid(46) == 0;
        let worn = (smooth(wx as f32 / 12.0, 0.0, FAR, 13) - 0.5) * 0.3;
        return step(th.turf, if end || u == hang - 1 { 0.05 } else { 0.92 - u as f32 * 0.12 + worn });
    }
    let patch = smooth(wx as f32 / 22.0, 0.0, FAR, 5) - 0.5;
    let blade = (rnd(wx + wy / 3, 0, 6) - 0.5) * 0.24;
    let v = 0.92 - 0.72 * u as f32 / hang as f32 + patch * 0.22 + blade;
    if u + 1 >= hang {
        th.turf[1]
    } else {
        step(th.turf, v)
    }
}

pub fn soil(th: &Theme, wx: i32, wy: i32, edge: f32, under: i32, left: i32, down: i32) -> Rgba {
    // Packed soil: soft crumbs, with proper stones only here and there.
    let c = clods(wx as f32, wy as f32, 12.0, 7);
    let stony = c.id % th.stones == 0 && c.inside > 0.9;
    let crumb = clods(wx as f32, wy as f32 * 1.2, 7.0, 24);
    let loose = smooth(wx as f32 / 11.0, wy as f32 / 8.0, FAR, 25);
    let drift = fbm(wx as f32 / 34.0, wy as f32 / 16.0, FAR, 9) - 0.5;
    let mut v = if stony {
        0.62 - c.dx * 0.5 - c.dy * 0.6
    } else {
        let gap = if crumb.inside < 0.55 && loose > 0.45 { 0.15 } else { 0.0 };
        let speck = if rnd(wx / 2, wy, 26) > 0.93 { 0.14 } else { 0.0 };
        let cast = if c.id % th.stones == 0 { 0.2 } else { 0.0 };
        0.54 + drift * 0.8 - (crumb.dy * 0.3 + crumb.dx * 0.18) * loose - gap - cast + speck
    };
    if under < 3 {
        v -= 0.34; // shade cast by the turf
    }
    if left < 2 {
        v += 0.16; // lit face
    }
    if down < 3 {
        v -= 0.2;
    }
    let ramp = if stony { th.rock } else { th.earth };
    let dark = (edge - 12.0) / 52.0 + (fbm(wx as f32 / 30.0, wy as f32 / 30.0, FAR, 10) - 0.5) * 0.35;
    // Darkness falls in bands, so the depths stay pixel art.
    let band = ((dark.clamp(0.0, 1.0) + crate::color::bayer(wx, wy) * 0.12) * 6.0).round() / 6.0;
    mix(step(ramp, v.clamp(0.04, 0.96)), th.deep, band * 0.86)
}

/// Short grass standing on the turf, in the cell above it.
fn sprigs(img: &mut Image, th: &Theme, tx: i32, ty: i32, ox: i32, oy: i32) {
    if th.boards {
        return;
    }
    for px in 0..TILE {
        let wx = tx * TILE + px;
        let tall = (rnd(wx, ty, 11).powi(2) * 6.0) as i32;
        for k in 0..tall {
            img.put(ox + px, oy + TILE - 1 - k, step(th.turf, 0.62 + 0.09 * k as f32));
        }
    }
}

/// Loose roots under an overhang, or icicles where it freezes.
fn roots(img: &mut Image, th: &Theme, tx: i32, ty: i32, ox: i32, oy: i32) {
    if th.boards {
        return;
    }
    if th.ice {
        return icicles(img, th, tx, ty, ox, oy);
    }
    for i in 0..3 {
        if rnd(tx, ty * 8 + i, 12) < 0.45 {
            continue;
        }
        let mut x = 2.0 + 12.0 * rnd(tx, ty * 8 + i, 13);
        let long = 4 + (hash(tx, ty * 8 + i, 14) % th.drape) as i32;
        let green = hash(tx, i, 15) % 3 == 0;
        for y in -2..long {
            x += (rnd(tx + i, ty * 32 + y, 16) - 0.5) * 1.3;
            let t = y as f32 / long as f32;
            img.put(
                ox + x as i32,
                oy + y,
                if green { step(th.turf, 0.25 + 0.4 * t) } else { step(th.earth, 0.55 - 0.3 * t) },
            );
        }
    }
}

fn icicles(img: &mut Image, th: &Theme, tx: i32, ty: i32, ox: i32, oy: i32) {
    for i in 0..4 {
        let long = (rnd(tx, ty * 8 + i, 27).powi(2) * th.drape as f32) as i32;
        let x = ox + i * 4 + (hash(tx, ty * 8 + i, 28) % 3) as i32;
        for y in -2..long {
            let t = y as f32 / long as f32;
            img.put(x, oy + y, step(th.turf, 0.62 + 0.36 * t));
            if t < 0.5 {
                img.put(x + 1, oy + y, step(th.turf, 0.30 + 0.3 * t));
            }
        }
    }
}

/// Mossy boards. A run of them gets a bracket at each end.
fn plank(img: &mut Image, th: &Theme, lv: &Level, tx: i32, ty: i32, ox: i32, oy: i32) {
    let run = |dx| lv.get_clamped(tx + dx, ty) == Tile::Plank;
    let (first, last) = (!run(-1), !run(1));
    for px in 0..TILE {
        let wx = tx * TILE + px;
        let board = wx.div_euclid(TILE * 2);
        let seam = wx.rem_euclid(TILE * 2) == 0;
        let drop = (hash(board, ty, 17) % 2) as i32;
        let trim = (first && px == 0) || (last && px == TILE - 1);
        for py in 0..7 {
            if (trim && (py == 0 || py == 6)) || (py == 6 && drop == 0) {
                continue;
            }
            let grain = (smooth(wx as f32 / 9.0, (ty * TILE + py) as f32 * 0.9, FAR, 18) - 0.5) * 0.5;
            let v = [0.92, 0.72, 0.6, 0.5, 0.36, 0.14, 0.08][py as usize] + if py < 5 { grain } else { 0.0 };
            img.put(ox + px, oy + py, if seam { th.wood[0] } else { step(th.wood, v) });
        }
        let moss = (smooth(wx as f32 / 8.0, ty as f32, FAR, 19) * 7.0) as i32 - 2;
        for py in 0..moss {
            img.put(ox + px, oy + py, step(th.turf, 0.8 - 0.17 * py as f32));
        }
        if moss > 2 && rnd(wx, ty, 20) > 0.6 {
            img.put(ox + px, oy - 1, th.turf[5]);
        }
    }
    for (end, x, dir) in [(first, 3, 1), (last, TILE - 4, -1)] {
        if end {
            for k in 0..7 {
                let x = ox + x + dir * k;
                img.rect(x, oy + 13 - k, 1, 3, th.wood[2]);
                img.put(x, oy + 13 - k, th.wood[4]);
                img.put(x, oy + 15 - k, th.wood[0]);
            }
            img.rect(ox + x - 1, oy + 6, 3, 10, th.wood[2]);
            img.rect(ox + x - 1, oy + 6, 1, 10, th.wood[4]);
            img.rect(ox + x + 1, oy + 6, 1, 10, th.wood[1]);
        }
    }
}

/// Looping briar stems with hooked thorns and a few berries.
fn bramble(img: &mut Image, tx: i32, ox: i32, oy: i32) {
    let stem = [hex(0x3a1c3a), hex(0x6b3150), hex(0xa3506a)];
    for i in 0..4 {
        let (cx, r) = (1.0 + 14.0 * rnd(tx, i, 21), 4.5 + 5.0 * rnd(tx, i, 22));
        for k in 0..40 {
            let a = std::f32::consts::PI * (1.0 + k as f32 / 39.0);
            let (x, y) = ((cx + a.cos() * r) as i32, (15.0 + a.sin() * r * 1.35) as i32);
            img.put(ox + x, oy + y, stem[1 + (k < 20) as usize]);
            img.put(ox + x, oy + y + 1, stem[0]);
            if k % 7 == 3 {
                let out = if k < 20 { -1 } else { 1 };
                img.put(ox + x + out, oy + y - 1, hex(0xe9c7b0));
            }
        }
        if hash(tx, i, 23) % 2 == 0 {
            let (x, y) = (ox + cx as i32, oy + 15 - (r * 1.35) as i32 + 2);
            img.rect(x, y, 2, 2, hex(0xd23a4a));
            img.put(x, y, hex(0xff9a8a));
        }
    }
}
