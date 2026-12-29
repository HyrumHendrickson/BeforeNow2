//! Repeatable randomness: the same place always looks the same.

pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h =
        (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// 0.0 up to (not including) 1.0.
pub fn rnd(x: i32, y: i32, seed: u32) -> f32 {
    (hash(x, y, seed) >> 8) as f32 / (1 << 24) as f32
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smooth value noise, one hill per unit. Repeats every `wrap` units across.
pub fn smooth(x: f32, y: f32, wrap: i32, seed: u32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (ease(x - ix as f32), ease(y - iy as f32));
    let at = |dx: i32, dy: i32| rnd((ix + dx).rem_euclid(wrap), iy + dy, seed);
    lerp(lerp(at(0, 0), at(1, 0), fx), lerp(at(0, 1), at(1, 1), fx), fy)
}

/// Not repeating within any level.
pub const FAR: i32 = 1 << 20;

/// Three octaves of `smooth`, still 0 to 1.
pub fn fbm(x: f32, y: f32, wrap: i32, seed: u32) -> f32 {
    (smooth(x, y, wrap, seed) * 4.0
        + smooth(x * 2.0, y * 2.0, wrap * 2, seed + 1) * 2.0
        + smooth(x * 4.0, y * 4.0, wrap * 4, seed + 2))
        / 7.0
}

pub struct Clod {
    /// Distance from the crack between clods: 0 at the crack.
    pub inside: f32,
    /// Where we are relative to the clod's centre.
    pub dx: f32,
    pub dy: f32,
    pub id: u32,
}

/// Packs the plane with irregular pebbles about `size` pixels across.
pub fn clods(x: f32, y: f32, size: f32, seed: u32) -> Clod {
    let (gx, gy) = (x / size, y / size);
    let (cx, cy) = (gx.floor() as i32, gy.floor() as i32);
    let (mut best, mut next) = ((9.0, 0.0, 0.0, 0), 9.0f32);
    for j in cy - 1..=cy + 1 {
        for i in cx - 1..=cx + 1 {
            let (px, py) = (i as f32 + 0.1 + 0.8 * rnd(i, j, seed), j as f32 + 0.1 + 0.8 * rnd(i, j, seed + 1));
            let (dx, dy) = (gx - px, (gy - py) * 1.25);
            let d = (dx * dx + dy * dy).sqrt();
            if d < best.0 {
                next = best.0;
                best = (d, dx, dy, hash(i, j, seed + 2));
            } else {
                next = next.min(d);
            }
        }
    }
    Clod { inside: (next - best.0) * size * 0.5, dx: best.1, dy: best.2, id: best.3 }
}
