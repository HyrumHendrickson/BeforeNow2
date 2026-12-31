//! The far wall of caves: what shows behind hollow ground.

use crate::color::{bayer, mix};
use crate::ground::soil;
use crate::image::Image;
use crate::noise::{fbm, smooth, FAR};
use crate::terrain::{CHUNK, SPAN};
use crate::theme::theme;
use world::{Level, Tile, TILE};

/// The cave wall behind one chunk of ground, if any of it is hollow.
pub fn paint_backs(lv: &Level, cx: i32, cy: i32) -> Option<Image> {
    let cells = || (0..SPAN * SPAN).map(|i| (i % SPAN, i / SPAN));
    if !cells().any(|(x, y)| in_cave(lv, cx * SPAN + x, cy * SPAN + y)) {
        return None;
    }
    let mut img = Image::new(CHUNK, CHUNK);
    for (x, y) in cells() {
        paint_back(&mut img, lv, cx * SPAN + x, cy * SPAN + y, x * TILE, y * TILE);
    }
    Some(img)
}

/// Whether a cave's far wall shows in this cell. It runs on behind the edges
/// of the earth around it, which crumble.
fn in_cave(lv: &Level, tx: i32, ty: i32) -> bool {
    let cave = |x: i32, y: i32| lv.get(x, y) != Tile::Ground && lv.walled(x, y);
    let around = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)];
    let n = if lv.get(tx, ty) == Tile::Ground { around.len() } else { 1 };
    around[..n].iter().any(|(dx, dy)| cave(tx + dx, ty + dy))
}

/// The far wall of a cave: the same earth, further from the light.
fn paint_back(img: &mut Image, lv: &Level, tx: i32, ty: i32, ox: i32, oy: i32) {
    if !in_cave(lv, tx, ty) {
        return;
    }
    let th = theme(lv.biome);
    let roof = lv.get_clamped(tx, ty - 1) == Tile::Ground;
    // Where it opens on the day, the wall breaks off unevenly.
    let day = |dx: i32| lv.contains(tx + dx, ty) && lv.get(tx + dx, ty) == Tile::Air;
    let (left, right) = (day(-1), day(1));
    for py in 0..TILE {
        for px in 0..TILE {
            let (wx, wy) = (tx * TILE + px, ty * TILE + py);
            let side = (if left { px } else { 99 }).min(if right { TILE - 1 - px } else { 99 });
            if side < (smooth(wy as f32 / 6.0, 3.0, FAR, 28) * 11.0) as i32 {
                continue;
            }
            let far = soil(th, wx, wy, 8.0, 9, 9, 9);
            let shade = if roof { 0.16 * (1.0 - py as f32 / TILE as f32) } else { 0.0 };
            let patch = (fbm(wx as f32 / 40.0, wy as f32 / 24.0, FAR, 29) - 0.5) * 0.22;
            let dark = ((0.72 + shade + patch) * 12.0 + bayer(wx, wy) * 0.5).round() / 12.0;
            img.put(ox + px, oy + py, mix(far, th.deep, dark));
        }
    }
}
