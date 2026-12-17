//! Squint styles: drawings made of many loose lines that read as a picture when you squint.
//! They hide servo play: a line drawn 1-2 mm off still lands in the right tone, so the picture survives.
//! * hatch: light cross-hatching, more layers where the picture is darker.
//! No neural net: they run in a few milliseconds, also on a phone.

use super::Traced;
use crate::img::{border, gauss, median, Img};
use crate::page::fit_page;
use crate::strokes::to_mm;
use plot::geom::length;
use plot::Stroke;

/// Pixels per mm for the working image.
const PX_MM: f32 = 4.0;
/// Strokes shorter than this are dropped (dots read as noise and cost a pen lift each).
const MIN_STROKE_MM: f32 = 0.8;
const TOLERANCE_MM: f32 = 0.12;

/// Darkness 0..1 per pixel, stretched so the picture uses the full range.
fn darkness(page: &Img) -> Img {
    let gray = gauss(&page.gray(), 1.2);
    let mut sorted = gray.data.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let pick = |q: f32| sorted[((sorted.len() - 1) as f32 * q) as usize];
    let (lo, hi) = (pick(0.01), pick(0.99));
    let span = (hi - lo).max(1.0);
    gray.map(|v| {
        let t = 1.0 - ((v - lo) / span).clamp(0.0, 1.0);
        ((t - 0.05) / 0.9).clamp(0.0, 1.0).powf(1.3)
    })
}

fn tone(t: &Img, x: f32, y: f32) -> f32 {
    let xi = (x as isize).clamp(0, t.w as isize - 1) as usize;
    let yi = (y as isize).clamp(0, t.h as isize - 1) as usize;
    t.at(xi, yi, 0)
}

/// Keeps the points marked true, split into runs.
fn runs(points: impl Iterator<Item = (plot::Pt, bool)>) -> Vec<Vec<plot::Pt>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    for (p, keep) in points {
        if keep {
            cur.push(p);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Hatch layers over a darkness map at `px_mm`: each (angle, threshold) layer covers what is darker.
fn hatch_layers(dark: &Img, px_mm: f32, gap_mm: f32, layers: &[(f32, f32)]) -> Vec<Stroke> {
    let (w, h) = (dark.w as f32, dark.h as f32);
    let reach = w.max(h);
    let (gap, step) = (gap_mm * px_mm, 0.3 * px_mm);
    let mut chains = Vec::new();
    for &(deg, threshold) in layers {
        let (sa, ca) = deg.to_radians().sin_cos();
        let mut off = -reach;
        while off < reach {
            let line = (0..(2.0 * reach / step) as usize).map(|i| {
                let t = -reach + i as f32 * step;
                let (x, y) = (w / 2.0 + t * ca - off * sa, h / 2.0 + t * sa + off * ca);
                let inside = x >= 0.0 && x < w && y >= 0.0 && y < h;
                (plot::Pt::new(x, y), inside && tone(dark, x, y) > threshold)
            });
            chains.extend(runs(line));
            off += gap;
        }
    }
    chains
        .into_iter()
        .filter(|c| c.len() > 2)
        .map(|c| to_mm(&c, px_mm, 0, TOLERANCE_MM))
        .filter(|s| length(s) > MIN_STROKE_MM)
        .collect()
}

/// Tone map for shading: the picture's background (its border tone) turns white, so only the subject gets
/// lines; then blurred so hatch patches have calm edges.
fn shade_map(page: &Img, px_mm: f32) -> Img {
    let dark = darkness(page);
    let mut edge: Vec<f32> = border(dark.w, dark.h).map(|(x, y)| dark.at(x, y, 0)).collect();
    let background = median(&mut edge).min(0.6);
    let lifted = dark.map(|t| ((t - background - 0.06) / (1.0 - background)).clamp(0.0, 1.0).powf(0.8));
    gauss(&lifted.map(|t| ((t - 0.14) / 0.8).clamp(0.0, 1.0)), 0.55 * px_mm)
}

/// Light cross-hatching, `gap_mm` apart: the first layer covers mid tones, the next ones the darker parts.
pub fn hatch(im: &Img, gap_mm: f32) -> Traced {
    let (page, rotated) = fit_page(im, PX_MM);
    let strokes = hatch_layers(&shade_map(&page, PX_MM), PX_MM, gap_mm, &[(-45.0, 0.12), (45.0, 0.4), (0.0, 0.68)]);
    Traced { strokes, preview: page.gray(), rotated }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dark disc on white: hatching stays inside it.
    fn disc() -> Img {
        let (w, h) = (200, 240);
        let mut im = Img::new(w, h, 3, 255.0);
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 - 100.0, y as f32 - 120.0);
                if dx * dx + dy * dy < 70.0 * 70.0 {
                    for c in 0..3 {
                        im.set(x, y, c, 20.0);
                    }
                }
            }
        }
        im
    }

    #[test]
    fn hatch_draws_the_dark_part() {
        for traced in [hatch(&disc(), 2.0)] {
            assert!(!traced.strokes.is_empty());
            for p in traced.strokes.iter().flatten() {
                assert!((p.x - 37.0).hypot(p.y - 45.0) < 37.0, "stroke outside the disc: {p:?}");
            }
        }
    }
}
