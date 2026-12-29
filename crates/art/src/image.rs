pub type Rgba = [u8; 4];
pub const CLEAR: Rgba = [0; 4];

/// A plain pixel buffer. Drawing outside it is ignored.
#[derive(Clone)]
pub struct Image {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
}

impl Image {
    pub fn new(w: i32, h: i32) -> Image {
        Image { w, h, px: vec![CLEAR; (w * h) as usize] }
    }

    /// Paints every pixel from a function.
    pub fn from_fn(w: i32, h: i32, mut f: impl FnMut(i32, i32) -> Rgba) -> Image {
        let px = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| f(x, y)).collect();
        Image { w, h, px }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    pub fn get(&self, x: i32, y: i32) -> Rgba {
        self.index(x, y).map_or(CLEAR, |i| self.px[i])
    }

    pub fn put(&mut self, x: i32, y: i32, c: Rgba) {
        if let Some(i) = self.index(x, y) {
            self.px[i] = c;
        }
    }

    /// Alpha blending over what is already there.
    pub fn over(&mut self, x: i32, y: i32, c: Rgba) {
        let Some(i) = self.index(x, y) else { return };
        let (a, d) = (c[3] as u32, self.px[i]);
        if a == 255 || (a > 0 && d[3] == 0) {
            self.px[i] = c;
        } else if a > 0 {
            let mix = |s: u8, d: u8| ((s as u32 * a + d as u32 * (255 - a) + 127) / 255) as u8;
            self.px[i] = [mix(c[0], d[0]), mix(c[1], d[1]), mix(c[2], d[2]), a.max(d[3] as u32) as u8];
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for py in y..y + h {
            for px in x..x + w {
                self.put(px, py, c);
            }
        }
    }

    pub fn stamp(&mut self, src: &Image, x: i32, y: i32) {
        for sy in 0..src.h {
            for sx in 0..src.w {
                self.over(x + sx, y + sy, src.get(sx, sy));
            }
        }
    }

    /// Surrounds everything drawn so far with a one pixel line.
    pub fn outline(&mut self, c: Rgba) {
        let src = self.clone();
        let full = |x, y| src.get(x, y)[3] > 0;
        for y in 0..self.h {
            for x in 0..self.w {
                if !full(x, y) && (full(x - 1, y) || full(x + 1, y) || full(x, y - 1) || full(x, y + 1)) {
                    self.put(x, y, c);
                }
            }
        }
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.px.concat()
    }
}
