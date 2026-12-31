//! Moving a box through the tile grid. `x` is its centre, `y` its feet.

use crate::tune::*;
use world::{Level, Tile, TILE};

const T: f32 = TILE as f32;
/// Keeps a box resting against a tile from counting as inside it.
const SKIN: f32 = 0.01;

fn cell(v: f32) -> i32 {
    (v / T).floor() as i32
}

/// Visits every cell the box overlaps until `f` says yes.
fn any_cell(x: f32, y: f32, mut f: impl FnMut(i32, i32) -> bool) -> bool {
    let (x0, x1) = (cell(x - HALF_W + SKIN), cell(x + HALF_W - SKIN));
    let (y0, y1) = (cell(y - HEIGHT + SKIN), cell(y - SKIN));
    (y0..=y1).any(|cy| (x0..=x1).any(|cx| f(cx, cy)))
}

pub fn solid_at(lv: &Level, x: f32, y: f32) -> bool {
    lv.solid(cell(x), cell(y))
}

pub fn blocked(lv: &Level, x: f32, y: f32) -> bool {
    any_cell(x, y, |cx, cy| lv.solid(cx, cy))
}

/// The middle of every bramble that pricks.
pub fn thorns(lv: &Level, x: f32, y: f32) -> Vec<(f32, f32)> {
    let mut out = vec![];
    any_cell(x, y, |cx, cy| {
        // Only the lower part of a bramble hurts, so grazing the tips is safe.
        if lv.get(cx, cy) == Tile::Thorn && y > cy as f32 * T + 5.0 {
            out.push(((cx as f32 + 0.5) * T, (cy as f32 + 0.5) * T));
        }
        false
    });
    out
}

/// Whether the knees are under water.
pub fn wet(lv: &Level, x: f32, y: f32) -> bool {
    lv.get(cell(x), cell(y - 9.0)) == Tile::Water
}

/// Whether the chest is under water, and not only the legs.
pub fn deep(lv: &Level, x: f32, y: f32) -> bool {
    lv.get(cell(x), cell(y - 22.0)) == Tile::Water
}

/// Whether there is earth to hold to, close by on one side of the chest.
pub fn wall(lv: &Level, x: f32, y: f32, side: f32) -> bool {
    let at = cell(x + side * (HALF_W + 2.0));
    [y - 10.0, y - 24.0].into_iter().all(|py| lv.get(at, cell(py)) == Tile::Ground)
}

/// Returns the new x, and whether a wall was hit.
pub fn slide_x(lv: &Level, x: f32, y: f32, dx: f32) -> (f32, bool) {
    let nx = x + dx;
    if !blocked(lv, nx, y) {
        return (nx, false);
    }
    let edge = if dx > 0.0 {
        cell(nx + HALF_W - SKIN) as f32 * T - HALF_W
    } else {
        (cell(nx - HALF_W + SKIN) + 1) as f32 * T + HALF_W
    };
    (if blocked(lv, edge, y) { x } else { edge }, true)
}

/// The floor surface crossed when the feet move down from `y` to `ny`.
pub fn landing(lv: &Level, x: f32, y: f32, ny: f32, planks: bool) -> Option<f32> {
    let row = cell(ny);
    let top = row as f32 * T;
    if y > top + SKIN {
        return None;
    }
    let (x0, x1) = (cell(x - HALF_W + SKIN), cell(x + HALF_W - SKIN));
    let holds = |cx| lv.solid(cx, row) || (planks && lv.floor(cx, row));
    (x0..=x1).any(holds).then_some(top)
}

/// A sideways nudge that would clear a clipped corner overhead.
pub fn corner_nudge(lv: &Level, x: f32, ny: f32) -> Option<f32> {
    (1..=CORNER).flat_map(|d| [d as f32, -d as f32]).find(|d| !blocked(lv, x + d, ny)).map(|d| x + d)
}

pub fn ceiling(ny: f32) -> f32 {
    (cell(ny - HEIGHT + SKIN) + 1) as f32 * T + HEIGHT
}
