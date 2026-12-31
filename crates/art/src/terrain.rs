use crate::cave::paint_backs;
use crate::ground::paint_tile;
use crate::image::Image;
use world::{Level, TILE};

/// Side of a terrain chunk in pixels.
pub const CHUNK: i32 = 256;
pub const SPAN: i32 = CHUNK / TILE;

/// The painted ground of a level, in chunks so that an edit repaints little.
pub struct Terrain {
    pub cols: i32,
    pub rows: i32,
    pub chunks: Vec<Image>,
    /// What lies behind each chunk, where there are caves.
    pub backs: Vec<Option<Image>>,
    walls: Vec<bool>,
    /// Goes up whenever a chunk is repainted, so windows know to re-upload.
    pub version: Vec<u32>,
}

impl Terrain {
    pub fn new(lv: &Level) -> Terrain {
        let (cols, rows) = ((lv.w + SPAN - 1) / SPAN, (lv.h + SPAN - 1) / SPAN);
        let chunks = (0..cols * rows).map(|i| paint(lv, i % cols, i / cols)).collect();
        let backs = (0..cols * rows).map(|i| paint_backs(lv, i % cols, i / cols)).collect();
        Terrain { cols, rows, chunks, backs, walls: walls(lv), version: vec![0; (cols * rows) as usize] }
    }

    /// Repaints what a change to these tiles can affect.
    pub fn refresh(&mut self, lv: &Level, x: i32, y: i32, w: i32, h: i32) {
        let near = 4;
        let mut stale = vec![false; self.chunks.len()];
        let mut touch = |x0: i32, y0: i32, x1: i32, y1: i32| {
            for cy in y0.max(0) / SPAN..=(y1 / SPAN).min(self.rows - 1) {
                for cx in x0.max(0) / SPAN..=(x1 / SPAN).min(self.cols - 1) {
                    stale[(cy * self.cols + cx) as usize] = true;
                }
            }
        };
        touch(x - near, y - near, x + w - 1 + near, y + h - 1 + near);
        // Opening a cave onto a lake puts a wall behind all of the lake.
        let walls = walls(lv);
        for (i, _) in walls.iter().zip(&self.walls).enumerate().filter(|(_, (a, b))| a != b) {
            let (x, y) = (i as i32 % lv.w, i as i32 / lv.w);
            touch(x - 1, y - 1, x + 1, y + 1);
        }
        self.walls = walls;
        for i in (0..stale.len()).filter(|&i| stale[i]) {
            let (cx, cy) = (i as i32 % self.cols, i as i32 / self.cols);
            self.chunks[i] = paint(lv, cx, cy);
            self.backs[i] = paint_backs(lv, cx, cy);
            self.version[i] += 1;
        }
    }
}

fn paint(lv: &Level, cx: i32, cy: i32) -> Image {
    let mut img = Image::new(CHUNK, CHUNK);
    for y in -1..=SPAN {
        for x in -1..=SPAN {
            let (tx, ty) = (cx * SPAN + x, cy * SPAN + y);
            if lv.contains(tx, ty) {
                paint_tile(&mut img, lv, tx, ty, x * TILE, y * TILE);
            }
        }
    }
    img
}

/// Which cells have a cave's wall behind them, over the whole level.
fn walls(lv: &Level) -> Vec<bool> {
    (0..lv.w * lv.h).map(|i| lv.walled(i % lv.w, i / lv.w)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Tile;

    /// Repainting only what changed must look the same as painting afresh.
    #[test]
    fn refresh_matches_a_full_repaint() {
        let mut lv = Level::new("t", 40, 20);
        (0..40).for_each(|x| lv.set(x, 15, Tile::Ground));
        (4..38).for_each(|x| lv.set(x, 18, Tile::Water));
        let mut patched = Terrain::new(&lv);
        for (x, y, t) in [
            (15, 14, Tile::Ground),
            (16, 15, Tile::Air),
            (31, 9, Tile::Plank),
            (0, 0, Tile::Thorn),
            (17, 15, Tile::Hollow),
            (3, 18, Tile::Hollow),
        ] {
            lv.set(x, y, t);
            patched.refresh(&lv, x, y, 1, 1);
        }
        let fresh = Terrain::new(&lv);
        for (a, b) in patched.chunks.iter().zip(&fresh.chunks) {
            assert!(a.px == b.px);
        }
        let px = |t: &Terrain| t.backs.iter().map(|b| b.as_ref().map(|b| b.px.clone())).collect::<Vec<_>>();
        assert!(px(&patched) == px(&fresh) && patched.backs[1].is_some());
    }
}
