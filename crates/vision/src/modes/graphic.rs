//! Logos, text, icons, pixel art -> exact vector strokes, no neural net. The picture is cut into a few
//! flat grey levels; every shape is traced along its centre line when thin, or along its outline when
//! thick; borders between two ink levels are added as lines.

use super::Traced;
use crate::img::{border, components, contours, distance, median, prune_spurs, scaled, skeletonize, trace, Img};
use crate::page::fit_page;
use crate::strokes::to_mm;
use plot::geom::length;
use plot::{Pt, Stroke};

#[derive(Clone, Copy, Debug)]
pub struct GraphicCfg {
    pub px_mm: f32,
    pub thin_mm: f32,
    pub tolerance_mm: f32,
    pub min_mm: f32,
    pub max_specks: usize,
}

impl Default for GraphicCfg {
    fn default() -> Self {
        Self { px_mm: 10.0, thin_mm: 1.1, tolerance_mm: 0.07, min_mm: 0.35, max_specks: 500 }
    }
}

const MAX_LEVELS: usize = 4;
const KMEANS_ROUNDS: usize = 30;
const MERGE_LEVELS_CLOSER_THAN: f32 = 45.0;
const DETECT_LONG_SIDE_PX: f32 = 400.0;
const LEVEL_FIT_TOLERANCE: f32 = 14.0;
const FLAT_SHARE: f32 = 0.88;
const DOT_TICK_PX: f32 = 1.5;
const MIN_OUTLINE_POINTS: usize = 6;
const MIN_OUTLINE_MM: f32 = 0.5;
const MIN_LEVEL_BORDER_MM: f32 = 1.5;

fn nearest(v: f32, centres: &[f32]) -> usize {
    (0..centres.len()).min_by(|&a, &b| (v - centres[a]).abs().total_cmp(&(v - centres[b]).abs())).unwrap()
}

/// Deterministic k-means++ seeding on the 8-bit histogram: the mean first, then farthest-weighted picks.
fn seed_centres(hist: &[usize; 256], pixels: usize) -> Vec<f32> {
    let mean = (0..256).map(|i| i as f32 * hist[i] as f32).sum::<f32>() / pixels.max(1) as f32;
    let mut c = vec![mean];
    while c.len() < MAX_LEVELS {
        let (mut best, mut best_score) = (0, -1.0);
        for (i, &n) in hist.iter().enumerate() {
            let d = c.iter().map(|&m| (i as f32 - m).abs()).fold(f32::MAX, f32::min);
            let score = d * d * n as f32;
            if score > best_score {
                best_score = score;
                best = i;
            }
        }
        c.push(best as f32);
    }
    c
}

/// k-means on grey values (exact and fast on the histogram), clusters closer than 45 merged.
/// Returns (level per pixel, level centres dark -> light).
pub fn levels(g: &[f32]) -> (Vec<u8>, Vec<f32>) {
    let mut hist = [0usize; 256];
    for &v in g {
        hist[v.clamp(0.0, 255.0) as usize] += 1;
    }
    let mut c = seed_centres(&hist, g.len());
    for _ in 0..KMEANS_ROUNDS {
        let mut sum = [0.0f64; MAX_LEVELS];
        let mut count = [0usize; MAX_LEVELS];
        for (i, &n) in hist.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let j = nearest(i as f32, &c);
            sum[j] += i as f64 * n as f64;
            count[j] += n;
        }
        for j in 0..MAX_LEVELS {
            if count[j] > 0 {
                c[j] = (sum[j] / count[j] as f64) as f32;
            }
        }
    }
    c.sort_by(f32::total_cmp);
    let mut groups: Vec<Vec<f32>> = Vec::new();
    for &v in &c {
        match groups.last_mut() {
            Some(group) if v - *group.last().unwrap() < MERGE_LEVELS_CLOSER_THAN => group.push(v),
            _ => groups.push(vec![v]),
        }
    }
    let lut: Vec<u8> = (0..256)
        .map(|i| nearest(i as f32, &c))
        .map(|j| groups.iter().position(|group| group.contains(&c[j])).unwrap() as u8)
        .collect();
    let centres = groups.iter().map(|group| group.iter().sum::<f32>() / group.len() as f32).collect();
    (g.iter().map(|&v| lut[v.clamp(0.0, 255.0) as usize]).collect(), centres)
}

/// Flat picture: nearly every pixel close to one of a few grey levels.
pub fn is_graphic(im: &Img) -> bool {
    let g = im.gray();
    let k = DETECT_LONG_SIDE_PX / g.w.max(g.h) as f32;
    let g = if k < 1.0 { g.resize(scaled(g.w, k), scaled(g.h, k)) } else { g };
    let (labels, centres) = levels(&g.data);
    let fitting = g.data.iter().zip(&labels).filter(|&(v, &l)| (v - centres[l as usize]).abs() < LEVEL_FIT_TOLERANCE).count();
    fitting as f32 / g.data.len() as f32 > FLAT_SHARE
}

/// 5 x 5 median of a label image (removes anti-aliasing rings between levels).
fn median5(labels: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = vec![0u8; w * h];
    let mut window = Vec::with_capacity(25);
    for y in 0..h {
        for x in 0..w {
            window.clear();
            for dy in -2isize..=2 {
                for dx in -2isize..=2 {
                    let (yy, xx) = ((y as isize + dy).clamp(0, h as isize - 1), (x as isize + dx).clamp(0, w as isize - 1));
                    window.push(labels[yy as usize * w + xx as usize]);
                }
            }
            window.sort_unstable();
            o[y * w + x] = window[12];
        }
    }
    o
}

/// The level found most often on the image border.
fn background_level(labels: &[u8], w: usize, h: usize) -> u8 {
    let mut count = [0usize; 256];
    border(w, h).for_each(|(x, y)| count[labels[y * w + x] as usize] += 1);
    (0..256).max_by_key(|&i| count[i]).unwrap() as u8
}

/// Inclusive (x0, y0, x1, y1) of every component label.
fn bounding_boxes(labels: &[u32], count: usize, w: usize, h: usize) -> Vec<(usize, usize, usize, usize)> {
    let mut boxes = vec![(usize::MAX, usize::MAX, 0usize, 0usize); count];
    for y in 0..h {
        for x in 0..w {
            let l = labels[y * w + x] as usize;
            if l > 0 {
                let b = &mut boxes[l];
                *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
            }
        }
    }
    boxes
}

/// One shape (mask of `w` x `h` placed at `offset` px) -> centre lines if thin, else outlines.
fn shape_strokes(m: &[bool], w: usize, h: usize, offset: Pt, cfg: &GraphicCfg) -> Vec<Stroke> {
    let px = cfg.px_mm;
    let skeleton = skeletonize(m, w, h);
    let to_edge = distance(m, w, h);
    let mut widths: Vec<f32> = (0..w * h).filter(|&i| skeleton[i]).map(|i| 2.0 * to_edge[i]).collect();
    let width = median(&mut widths);
    let placed = |chain: Vec<Pt>| -> Vec<Pt> { chain.into_iter().map(|p| p + offset).collect() };
    if width <= cfg.thin_mm * px {
        let skeleton = prune_spurs(&skeleton, w, h, ((width * 0.8) as usize).max(2));
        return trace(&skeleton, w, h)
            .into_iter()
            .map(|chain| {
                let chain = placed(chain);
                if chain.len() > 1 {
                    to_mm(&chain, px, 0, cfg.tolerance_mm)
                } else {
                    let tick = Pt::new(DOT_TICK_PX, 0.0);
                    vec![(chain[0] - tick) * (1.0 / px), (chain[0] + tick) * (1.0 / px)]
                }
            })
            .collect();
    }
    contours(m, w, h)
        .into_iter()
        .filter(|outline| outline.len() >= MIN_OUTLINE_POINTS)
        .map(|outline| to_mm(&placed(outline), px, 0, cfg.tolerance_mm))
        .filter(|s| s.len() > 1 && length(s) > MIN_OUTLINE_MM)
        .collect()
}

/// Lines where two different ink levels touch (e.g. a grey arrow on a white block).
fn level_borders(labels: &[u8], background: u8, w: usize, h: usize, cfg: &GraphicCfg) -> Vec<Stroke> {
    let is_other_ink = |a: u8, b: u8| b != a && b != background;
    let mut edge = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let a = labels[y * w + x];
            if a == background {
                continue;
            }
            edge[y * w + x] = (x + 1 < w && is_other_ink(a, labels[y * w + x + 1]))
                || (y + 1 < h && is_other_ink(a, labels[(y + 1) * w + x]));
        }
    }
    trace(&skeletonize(&edge, w, h), w, h)
        .into_iter()
        .filter(|chain| chain.len() > 1)
        .map(|chain| to_mm(&chain, cfg.px_mm, 0, cfg.tolerance_mm))
        .filter(|s| length(s) > MIN_LEVEL_BORDER_MM)
        .collect()
}

/// Also returns the number of shapes ("specks"): many means the picture was not really flat.
pub fn graphic(im: &Img, cfg: &GraphicCfg) -> (Traced, usize) {
    let px = cfg.px_mm;
    let (page, rotated) = fit_page(im, px);
    let gray = page.gray();
    let (w, h) = (gray.w, gray.h);
    let (raw_labels, centres) = levels(&gray.data);
    let labels = median5(&raw_labels, w, h);
    let background = background_level(&labels, w, h);
    let ink: Vec<bool> = labels.iter().map(|&l| l != background).collect();
    let (shapes, sizes) = components(&ink, w, h, true);
    let min_px = ((cfg.min_mm * px).powi(2)) as usize;
    let boxes = bounding_boxes(&shapes, sizes.len(), w, h);
    let mut strokes: Vec<Stroke> = Vec::new();
    for l in 1..sizes.len() {
        if sizes[l] < min_px {
            continue;
        }
        let (x0, y0, x1, y1) = boxes[l];
        let (x0, y0) = (x0.saturating_sub(2), y0.saturating_sub(2));
        let (x1, y1) = ((x1 + 3).min(w), (y1 + 3).min(h));
        let (bw, bh) = (x1 - x0, y1 - y0);
        let m: Vec<bool> = (0..bw * bh).map(|i| shapes[(y0 + i / bw) * w + x0 + i % bw] as usize == l).collect();
        strokes.extend(shape_strokes(&m, bw, bh, Pt::new(x0 as f32, y0 as f32), cfg));
    }
    if centres.len() > 2 {
        strokes.extend(level_borders(&labels, background, w, h, cfg));
    }
    (Traced { strokes, preview: gray, rotated }, sizes.len() - 1)
}
