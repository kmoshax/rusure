use super::Img;

/// OpenCV's bicubic coefficient.
const CUBIC_A: f32 = -0.75;

impl Img {
    /// Area averaging when shrinking (like cv2.INTER_AREA), Catmull-Rom cubic when growing.
    pub fn resize(&self, w: usize, h: usize) -> Img {
        resample_axis(&resample_axis(self, w, Axis::X), h, Axis::Y)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    X,
    Y,
}

fn cubic(x: f32) -> f32 {
    let a = CUBIC_A;
    let x = x.abs();
    if x < 1.0 {
        ((a + 2.0) * x - (a + 3.0)) * x * x + 1.0
    } else if x < 2.0 {
        ((a * x - 5.0 * a) * x + 8.0 * a) * x - 4.0 * a
    } else {
        0.0
    }
}

/// (source index, weight) pairs for one destination pixel.
type Taps = Vec<(usize, f32)>;

fn area_taps(i: usize, src: usize, scale: f32) -> Taps {
    let (a, b) = (i as f32 * scale, (i as f32 + 1.0) * scale);
    let mut taps = Vec::new();
    let mut j = a.floor() as usize;
    while (j as f32) < b && j < src {
        let overlap = (b.min(j as f32 + 1.0) - a.max(j as f32)).max(0.0);
        if overlap > 0.0 {
            taps.push((j, overlap / scale));
        }
        j += 1;
    }
    taps
}

fn cubic_taps(i: usize, src: usize, scale: f32) -> Taps {
    let centre = (i as f32 + 0.5) * scale - 0.5;
    let f = centre.floor() as isize;
    let mut taps = Vec::with_capacity(4);
    let mut total = 0.0;
    for k in f - 1..=f + 2 {
        let weight = cubic(centre - k as f32);
        taps.push((k.clamp(0, src as isize - 1) as usize, weight));
        total += weight;
    }
    for tap in &mut taps {
        tap.1 /= total;
    }
    taps
}

fn taps(src: usize, dst: usize) -> Vec<Taps> {
    let scale = src as f32 / dst as f32;
    (0..dst).map(|i| if scale > 1.0 { area_taps(i, src, scale) } else { cubic_taps(i, src, scale) }).collect()
}

fn resample_axis(im: &Img, n: usize, axis: Axis) -> Img {
    let (w, h, channels) = (im.w, im.h, im.channels);
    let along = if axis == Axis::X { w } else { h };
    if n == along {
        return im.clone();
    }
    let (ow, oh) = if axis == Axis::X { (n, h) } else { (w, n) };
    let taps = taps(along, n);
    let mut o = Img::new(ow, oh, channels, 0.0);
    for y in 0..oh {
        for x in 0..ow {
            for ch in 0..channels {
                let mut v = 0.0;
                match axis {
                    Axis::X => taps[x].iter().for_each(|&(j, k)| v += im.at(j, y, ch) * k),
                    Axis::Y => taps[y].iter().for_each(|&(j, k)| v += im.at(x, j, ch) * k),
                }
                o.set(x, y, ch, v);
            }
        }
    }
    o
}
