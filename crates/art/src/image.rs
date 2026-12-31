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
                let c = src.px[(sy * src.w + sx) as usize];
                if c[3] > 0 {
                    self.over(x + sx, y + sy, c);
                }
            }
        }
    }

    /// Surrounds everything drawn so far with a one pixel line.
    pub fn outline(&mut self, c: Rgba) {
        let (w, h) = (self.w as usize, self.h as usize);
        let full = |i: usize| self.px[i][3] > 0;
        let beside = |i: usize| {
            let (x, y) = (i % w, i / w);
            (x > 0 && full(i - 1)) || (x + 1 < w && full(i + 1)) || (y > 0 && full(i - w)) || (y + 1 < h && full(i + w))
        };
        let edge: Vec<usize> = (0..self.px.len()).filter(|&i| !full(i) && beside(i)).collect();
        edge.into_iter().for_each(|i| self.px[i] = c);
    }

    /// Made `k` times smaller, by averaging. For pictures of pictures, never
    /// for sprites.
    pub fn shrunk(&self, k: i32) -> Image {
        Image::from_fn(self.w / k, self.h / k, |x, y| {
            let mut sum = [0u32; 3];
            for i in 0..k * k {
                let c = self.get(x * k + i % k, y * k + i / k);
                (0..3).for_each(|j| sum[j] += c[j] as u32);
            }
            let [r, g, b] = sum.map(|s| (s / (k * k) as u32) as u8);
            [r, g, b, 255]
        })
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.px.concat()
    }
}
