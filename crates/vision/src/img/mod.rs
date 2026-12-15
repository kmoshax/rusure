//! Image type and filters, pure Rust so it also builds for wasm32. Grey values are 0..255 floats.

mod binary;
mod blur;
mod contours;
mod distance;
mod resize;
mod skeleton;

pub use binary::{components, dilate, erode, fill_small_holes};
pub use blur::gauss;
pub use contours::contours;
pub use distance::distance;
pub use skeleton::{prune_spurs, skeletonize, trace};

#[derive(Clone, Debug)]
pub struct Img {
    pub w: usize,
    pub h: usize,
    /// 1 (grey) or 3 (RGB)
    pub channels: usize,
    pub data: Vec<f32>,
}

impl Img {
    pub fn new(w: usize, h: usize, channels: usize, v: f32) -> Self {
        Self { w, h, channels, data: vec![v; w * h * channels] }
    }

    pub fn from_rgba8(w: usize, h: usize, rgba: &[u8]) -> Self {
        let data = rgba.chunks_exact(4).flat_map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]).collect();
        Self { w, h, channels: 3, data }
    }

    pub fn from_rgb8(w: usize, h: usize, rgb: &[u8]) -> Self {
        Self { w, h, channels: 3, data: rgb.iter().map(|&v| v as f32).collect() }
    }

    #[inline]
    pub fn at(&self, x: usize, y: usize, ch: usize) -> f32 {
        self.data[(y * self.w + x) * self.channels + ch]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, ch: usize, v: f32) {
        self.data[(y * self.w + x) * self.channels + ch] = v;
    }

    pub fn gray(&self) -> Img {
        if self.channels == 1 {
            return self.clone();
        }
        let data = self.data.chunks_exact(3).map(|p| 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]).collect();
        Img { w: self.w, h: self.h, channels: 1, data }
    }

    pub fn map(&self, f: impl Fn(f32) -> f32) -> Img {
        Img { data: self.data.iter().map(|&v| f(v)).collect(), ..*self }
    }

    pub fn crop(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> Img {
        let (w, h) = (x1 - x0, y1 - y0);
        let mut data = Vec::with_capacity(w * h * self.channels);
        for y in y0..y1 {
            let row = (y * self.w + x0) * self.channels;
            data.extend_from_slice(&self.data[row..row + w * self.channels]);
        }
        Img { w, h, channels: self.channels, data }
    }

    pub fn rotate_clockwise(&self) -> Img {
        let mut o = Img::new(self.h, self.w, self.channels, 0.0);
        for y in 0..self.h {
            for x in 0..self.w {
                for ch in 0..self.channels {
                    o.set(self.h - 1 - y, x, ch, self.at(x, y, ch));
                }
            }
        }
        o
    }

    pub fn to_gray8(&self) -> Vec<u8> {
        self.gray().data.iter().map(|v| v.clamp(0.0, 255.0) as u8).collect()
    }
}

pub fn scaled(n: usize, k: f32) -> usize {
    ((n as f32 * k) as usize).max(1)
}

/// Pixels on the image border: top and bottom per column, then left and right per row.
pub fn border(w: usize, h: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..w).flat_map(move |x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(move |y| [(0, y), (w - 1, y)]))
}

pub fn median(v: &mut [f32]) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let m = v.len() / 2;
    v.select_nth_unstable_by(m, |a, b| a.total_cmp(b));
    v[m]
}
