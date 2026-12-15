//! Person mask from a face box, "GrabCut-lite": OpenCV GrabCut's trimap and colour models
//! (5-component Gaussian mixtures for person and background, re-fitted 6 times), with the graph cut
//! replaced by smoothing the log-likelihood ratio before deciding each pixel. Runs at 1/4 resolution.

use crate::img::{components, dilate, erode, gauss, Img};
use crate::page::FaceBox;

const COMPONENTS: usize = 5;
const SCALE_DOWN: usize = 4;
const REFITS: usize = 6;
const KMEANS_STEPS: usize = 3;
const MIN_VARIANCE: f32 = 25.0;
const SEED_VARIANCE: f32 = 400.0;
const MAX_LOG_RATIO: f32 = 20.0;
/// Neighbours vote: stands in for the graph cut's smoothness term.
const RATIO_BLUR_PX: f32 = 1.5;
const OPEN_PX: usize = 5;
const EDGE_BLUR_PX: f32 = 3.0;

type Rgb = [f32; 3];

#[derive(Clone, Copy, PartialEq)]
enum Trimap {
    SureBackground,
    ProbableBackground,
    ProbablePerson,
    SurePerson,
}

#[derive(Clone, Copy)]
struct Gaussian {
    weight: f32,
    mean: Rgb,
    var: Rgb,
}

type Mixture = Vec<Gaussian>;

fn dist2(a: &Rgb, b: &Rgb) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}

/// Initial means spread along the brightness range.
fn seed(px: &[Rgb]) -> Mixture {
    let mut by_brightness: Vec<&Rgb> = px.iter().collect();
    by_brightness.sort_by(|a, b| (a[0] + a[1] + a[2]).total_cmp(&(b[0] + b[1] + b[2])));
    (0..COMPONENTS)
        .map(|j| {
            let mean = if by_brightness.is_empty() {
                [128.0; 3]
            } else {
                *by_brightness[(j * 2 + 1) * by_brightness.len() / (2 * COMPONENTS)]
            };
            Gaussian { weight: 1.0 / COMPONENTS as f32, mean, var: [SEED_VARIANCE; 3] }
        })
        .collect()
}

/// A few k-means steps from the previous mixture, then mean and diagonal variance per cluster.
fn fit(px: &[Rgb], previous: &[Gaussian]) -> Mixture {
    let mut g = previous.to_vec();
    for _ in 0..KMEANS_STEPS {
        let mut sum = [[0.0f64; 3]; COMPONENTS];
        let mut sq = [[0.0f64; 3]; COMPONENTS];
        let mut n = [0usize; COMPONENTS];
        for p in px {
            let j = (0..COMPONENTS).min_by(|&a, &b| dist2(p, &g[a].mean).total_cmp(&dist2(p, &g[b].mean))).unwrap();
            n[j] += 1;
            for ch in 0..3 {
                sum[j][ch] += p[ch] as f64;
                sq[j][ch] += (p[ch] * p[ch]) as f64;
            }
        }
        for j in 0..COMPONENTS {
            if n[j] == 0 {
                g[j].weight = 0.0;
                continue;
            }
            let m = n[j] as f64;
            for ch in 0..3 {
                let mean = sum[j][ch] / m;
                g[j].mean[ch] = mean as f32;
                g[j].var[ch] = ((sq[j][ch] / m - mean * mean) as f32).max(MIN_VARIANCE);
            }
            g[j].weight = n[j] as f32 / px.len().max(1) as f32;
        }
    }
    g
}

fn log_likelihood(p: &Rgb, mixture: &[Gaussian]) -> f32 {
    let mut s = 0.0f32;
    for g in mixture.iter().filter(|g| g.weight > 0.0) {
        let mut e = 0.0;
        let mut det = 1.0;
        for ch in 0..3 {
            e += (p[ch] - g.mean[ch]).powi(2) / g.var[ch];
            det *= g.var[ch];
        }
        s += g.weight * (-0.5 * e).exp() / det.sqrt();
    }
    (s + 1e-30).ln()
}

/// Sure person in a face ellipse, probable person in a column under and beside the face,
/// sure background on the top row, probable background elsewhere.
fn trimap(w: usize, h: usize, face: FaceBox) -> Vec<Trimap> {
    let [fx, fy, fw, fh] = face;
    let mut tri = vec![Trimap::ProbableBackground; w * h];
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f32, y as f32);
            let t = &mut tri[y * w + x];
            if xf >= fx - fw * 0.5 && xf <= fx + fw * 1.5 && yf >= fy - fh * 0.5 {
                *t = Trimap::ProbablePerson;
            }
            let (ex, ey) = ((xf - (fx + fw / 2.0)) / (fw * 0.35), (yf - (fy + fh / 2.0)) / (fh * 0.45));
            if ex * ex + ey * ey <= 1.0 {
                *t = Trimap::SurePerson;
            }
            if y < 1 {
                *t = Trimap::SureBackground;
            }
        }
    }
    tri
}

fn split(px: &[Rgb], person: &[bool], want: bool) -> Vec<Rgb> {
    px.iter().zip(person).filter(|&(_, &p)| p == want).map(|(p, _)| *p).collect()
}

fn coarse_mask(small: &Img, face: FaceBox) -> Vec<bool> {
    let (w, h) = (small.w, small.h);
    let tri = trimap(w, h, face);
    let px: Vec<Rgb> = small.data.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let mut person: Vec<bool> = tri.iter().map(|&t| matches!(t, Trimap::ProbablePerson | Trimap::SurePerson)).collect();
    let (mut person_colours, mut background_colours) = (seed(&px), seed(&px));
    for _ in 0..REFITS {
        let (on, off) = (split(&px, &person, true), split(&px, &person, false));
        if on.is_empty() || off.is_empty() {
            break;
        }
        person_colours = fit(&on, &person_colours);
        background_colours = fit(&off, &background_colours);
        let mut ratio = Img::new(w, h, 1, 0.0);
        for (r, p) in ratio.data.iter_mut().zip(&px) {
            *r = (log_likelihood(p, &person_colours) - log_likelihood(p, &background_colours)).clamp(-MAX_LOG_RATIO, MAX_LOG_RATIO);
        }
        let ratio = gauss(&ratio, RATIO_BLUR_PX);
        for i in 0..w * h {
            person[i] = match tri[i] {
                Trimap::SureBackground => false,
                Trimap::SurePerson => true,
                _ => ratio.data[i] > 0.0,
            };
        }
    }
    person
}

fn binary_to_img(m: &[bool], w: usize, h: usize) -> Img {
    Img { w, h, channels: 1, data: m.iter().map(|&on| if on { 255.0 } else { 0.0 }).collect() }
}

fn threshold(im: &Img) -> Vec<bool> {
    im.data.iter().map(|&v| v > 127.0).collect()
}

/// `rgb`: page crop, `face` in its pixels. Returns the person mask at the same size.
pub fn person_mask(rgb: &Img, face: FaceBox) -> Vec<bool> {
    let (w, h) = (rgb.w / SCALE_DOWN, rgb.h / SCALE_DOWN);
    let coarse = coarse_mask(&rgb.resize(w, h), face.map(|v| v / SCALE_DOWN as f32));
    let (w, h) = (rgb.w, rgb.h);
    let m = threshold(&binary_to_img(&coarse, rgb.w / SCALE_DOWN, rgb.h / SCALE_DOWN).resize(w, h));
    let m = dilate(&erode(&m, w, h, OPEN_PX), w, h, OPEN_PX);
    let (labels, sizes) = components(&m, w, h, true);
    let biggest = (1..sizes.len()).max_by_key(|&i| sizes[i]).unwrap_or(0) as u32;
    let blob: Vec<bool> = labels.iter().map(|&l| biggest > 0 && l == biggest).collect();
    threshold(&gauss(&binary_to_img(&blob, w, h), EDGE_BLUR_PX))
}
