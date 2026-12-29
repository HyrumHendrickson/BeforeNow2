//! Curved outlines and tapering limbs, filled without anti-aliasing.

use crate::color::{step, Ramp};
use crate::image::{Image, Rgba};
use crate::noise::{lerp, rnd};

pub type Pt = (f32, f32);

/// A smooth closed curve through the points.
pub fn curve(p: &[Pt]) -> Vec<Pt> {
    let n = p.len();
    let spline = |a: f32, b: f32, c: f32, d: f32, t: f32| {
        0.5 * (2.0 * b
            + (c - a) * t
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
            + (3.0 * b - a - 3.0 * c + d) * t * t * t)
    };
    let mut out = vec![];
    for i in 0..n {
        let (a, b, c, d) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n], p[(i + 2) % n]);
        for k in 0..8 {
            let t = k as f32 / 8.0;
            out.push((spline(a.0, b.0, c.0, d.0, t), spline(a.1, b.1, c.1, d.1, t)));
        }
    }
    out
}

/// Fills a polygon. The painter gets the pixel, and how far across (`u`) and
/// down (`v`) the shape it is, both 0 to 1.
pub fn fill(img: &mut Image, poly: &[Pt], paint: impl Fn(i32, i32, f32, f32) -> Rgba) {
    let top = poly.iter().fold(f32::MAX, |m, p| m.min(p.1));
    let bottom = poly.iter().fold(f32::MIN, |m, p| m.max(p.1));
    for y in top.floor() as i32..=bottom.ceil() as i32 {
        let cy = y as f32 + 0.5;
        let mut hits: Vec<f32> = vec![];
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a.1 <= cy) != (b.1 <= cy) {
                hits.push(lerp(a.0, b.0, (cy - a.1) / (b.1 - a.1)));
            }
        }
        hits.sort_by(f32::total_cmp);
        for span in hits.as_chunks::<2>().0 {
            for x in (span[0] - 0.5).ceil() as i32..=(span[1] - 0.5).floor() as i32 {
                let u = (x as f32 + 0.5 - span[0]) / (span[1] - span[0]).max(1.0);
                img.put(x, y, paint(x, y, u, (cy - top) / (bottom - top).max(1.0)));
            }
        }
    }
}

/// A tapering branch with rounded shading and streaks of bark.
pub fn limb(img: &mut Image, a: Pt, b: Pt, ra: f32, rb: f32, ramp: &Ramp, seed: u32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(0.01);
    let r = ra.max(rb) + 1.0;
    for y in (a.1.min(b.1) - r) as i32..=(a.1.max(b.1) + r) as i32 {
        for x in (a.0.min(b.0) - r) as i32..=(a.0.max(b.0) + r) as i32 {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let t = ((px * dx + py * dy) / (len * len)).clamp(0.0, 1.0);
            let (ox, oy) = (px - dx * t, py - dy * t);
            let (d, rad) = ((ox * ox + oy * oy).sqrt(), lerp(ra, rb, t));
            if d > rad {
                continue;
            }
            // Light comes from the upper left.
            let side = (ox + oy * 0.6) / rad.max(1.0);
            let across = ((ox * dy - oy * dx) / len).round() as i32;
            let streak = rnd(across, (t * len / 7.0) as i32, seed) - 0.5;
            img.put(x, y, step(ramp, 0.55 - side * 0.42 + streak * 0.28));
        }
    }
}

pub fn disc(img: &mut Image, x: f32, y: f32, r: f32, c: Rgba) {
    for py in (y - r) as i32..=(y + r) as i32 {
        for px in (x - r) as i32..=(x + r) as i32 {
            let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
            if dx * dx + dy * dy <= r * r {
                img.put(px, py, c);
            }
        }
    }
}
