use crate::ground::paint_tile;
use crate::image::Image;
use world::{Level, TILE};

/// Side of a terrain chunk in pixels.
pub const CHUNK: i32 = 256;
const SPAN: i32 = CHUNK / TILE;

/// The painted ground of a level, in chunks so that an edit repaints little.
pub struct Terrain {
    pub cols: i32,
    pub rows: i32,
    pub chunks: Vec<Image>,
    /// Goes up whenever a chunk is repainted, so windows know to re-upload.
    pub version: Vec<u32>,
}

impl Terrain {
    pub fn new(lv: &Level) -> Terrain {
        let (cols, rows) = ((lv.w + SPAN - 1) / SPAN, (lv.h + SPAN - 1) / SPAN);
        let chunks = (0..cols * rows).map(|i| paint(lv, i % cols, i / cols)).collect();
        Terrain { cols, rows, chunks, version: vec![0; (cols * rows) as usize] }
    }

    /// Repaints what a change to these tiles can affect.
    pub fn refresh(&mut self, lv: &Level, x: i32, y: i32, w: i32, h: i32) {
        let near = 4;
        for cy in (y - near).max(0) / SPAN..=((y + h - 1 + near) / SPAN).min(self.rows - 1) {
            for cx in (x - near).max(0) / SPAN..=((x + w - 1 + near) / SPAN).min(self.cols - 1) {
                let i = (cy * self.cols + cx) as usize;
                self.chunks[i] = paint(lv, cx, cy);
                self.version[i] += 1;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use world::Tile;

    /// Repainting only what changed must look the same as painting afresh.
    #[test]
    fn refresh_matches_a_full_repaint() {
        let mut lv = Level::new("t", 40, 20);
        (0..40).for_each(|x| lv.set(x, 15, Tile::Ground));
        let mut patched = Terrain::new(&lv);
        for (x, y, t) in [(15, 14, Tile::Ground), (16, 15, Tile::Air), (31, 9, Tile::Plank), (0, 0, Tile::Thorn)] {
            lv.set(x, y, t);
            patched.refresh(&lv, x, y, 1, 1);
        }
        let fresh = Terrain::new(&lv);
        for (a, b) in patched.chunks.iter().zip(&fresh.chunks) {
            assert!(a.px == b.px);
        }
    }
}
