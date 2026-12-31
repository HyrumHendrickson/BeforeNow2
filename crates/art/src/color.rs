use crate::image::Rgba;

pub const fn hex(c: u32) -> Rgba {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

pub const fn fade(c: Rgba, a: u8) -> Rgba {
    [c[0], c[1], c[2], a]
}

pub fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let m = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t.clamp(0.0, 1.0)).round() as u8;
    [m(0), m(1), m(2), m(3)]
}

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Ordered dither threshold, -0.5 to 0.5.
pub fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.0 - 0.5
}

/// Colours from darkest to lightest. Everything is painted from ramps, which
/// is what keeps the picture looking like pixel art and not like a photo.
pub type Ramp = [Rgba];

/// Hard steps between colours.
pub fn step(ramp: &Ramp, v: f32) -> Rgba {
    let i = (v.clamp(0.0, 0.999) * ramp.len() as f32) as usize;
    ramp[i]
}

/// Dithered steps: `amount` 1.0 is a full checker pattern between colours.
pub fn dither(ramp: &Ramp, v: f32, x: i32, y: i32, amount: f32) -> Rgba {
    step(ramp, v + bayer(x, y) * amount / ramp.len() as f32)
}

/// A ramp pushed towards the haze, for things further away.
pub fn haze(ramp: &Ramp, air: Rgba, t: f32) -> Vec<Rgba> {
    ramp.iter().map(|&c| mix(c, air, t)).collect()
}
