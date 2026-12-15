use super::Img;

/// Index mirrored at the edges without repeating them (OpenCV's BORDER_REFLECT_101).
fn reflect_101(i: isize, n: usize) -> usize {
    let n = n as isize;
    if n == 1 {
        return 0;
    }
    let mut i = i;
    while i < 0 || i >= n {
        i = if i < 0 { -i } else { 2 * n - 2 - i };
    }
    i as usize
}

fn gaussian_kernel(sigma: f32) -> (Vec<f32>, isize) {
    let r = (sigma * 3.0).ceil() as isize;
    let mut k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let sum: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= sum);
    (k, r)
}

/// Separable Gaussian blur of a grey image.
pub fn gauss(im: &Img, sigma: f32) -> Img {
    assert_eq!(im.channels, 1);
    if sigma <= 0.0 {
        return im.clone();
    }
    let (kernel, r) = gaussian_kernel(sigma);
    let (w, h) = (im.w, im.h);
    let mut rows = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut v = 0.0;
            for (j, k) in kernel.iter().enumerate() {
                v += im.data[y * w + reflect_101(x as isize + j as isize - r, w)] * k;
            }
            rows[y * w + x] = v;
        }
    }
    let mut o = Img::new(w, h, 1, 0.0);
    for y in 0..h {
        for x in 0..w {
            let mut v = 0.0;
            for (j, k) in kernel.iter().enumerate() {
                v += rows[reflect_101(y as isize + j as isize - r, h) * w + x] * k;
            }
            o.data[y * w + x] = v;
        }
    }
    o
}
