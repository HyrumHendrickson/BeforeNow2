//! Draws a scene without a window or a graphics card.

use crate::scene::{Frame, Tex};
use crate::{Art, Image, Terrain};

pub fn render(art: &Art, terrain: &Terrain, frame: &Frame, w: i32, h: i32) -> Image {
    let mut img = Image::from_fn(w, h, |_, _| frame.sky);
    for b in &frame.blits {
        let src = match b.tex {
            Tex::Art(id) => art.get(id),
            Tex::Chunk(i) => &terrain.chunks[i],
            Tex::Back(i) => terrain.backs[i].as_ref().expect("only caves have backs"),
            Tex::Shade => frame.shade.as_ref().expect("a frame that lays down the dark carries it"),
        };
        let [sx, sy, sw, sh] = b.src;
        for y in (-b.y).max(0)..sh.min(h - b.y) {
            for x in (-b.x).max(0)..sw.min(w - b.x) {
                let mut c = src.get(sx + if b.flip { sw - 1 - x } else { x }, sy + y);
                c[3] = (c[3] as u32 * b.alpha as u32 / 255) as u8;
                img.over(b.x + x, b.y + y, c);
            }
        }
    }
    img
}

/// Enlarges without blurring.
pub fn zoom(src: &Image, by: i32) -> Image {
    Image::from_fn(src.w * by, src.h * by, |x, y| src.get(x / by, y / by))
}
