//! Pixel chains -> clean strokes in mm.

use crate::page::{PAGE_H, PAGE_W};
use plot::geom::{length, simplify};
use plot::{Pt, Stroke};

/// Moving average over `n` points, ends held.
pub fn smooth(l: &[Pt], n: usize) -> Vec<Pt> {
    if l.len() < n + 2 || n < 2 {
        return l.to_vec();
    }
    let h = n / 2;
    let padded: Vec<Pt> = std::iter::repeat_n(l[0], h)
        .chain(l.iter().copied())
        .chain(std::iter::repeat_n(*l.last().unwrap(), h))
        .collect();
    padded.windows(n).map(|win| win.iter().fold(Pt::default(), |a, &b| a + b) * (1.0 / n as f32)).collect()
}

/// Pixel chain -> smoothed, simplified stroke in mm.
pub fn to_mm(l: &[Pt], px_mm: f32, smooth_n: usize, tolerance_mm: f32) -> Stroke {
    let s = smooth(l, smooth_n);
    simplify(&s, tolerance_mm * px_mm).into_iter().map(|p| p * (1.0 / px_mm)).collect()
}

/// Drops strokes that mostly run along the page frame (card edges, caption boxes, photo borders).
pub fn drop_border(strokes: Vec<Stroke>, margin: f32, share: f32) -> Vec<Stroke> {
    let near_frame = |p: &&Pt| p.x < margin || p.x > PAGE_W - margin || p.y < margin || p.y > PAGE_H - margin;
    strokes.into_iter().filter(|s| (s.iter().filter(near_frame).count() as f32) < share * s.len() as f32).collect()
}

/// Point `k` counted inward from one end of the stroke.
fn from_end(s: &[Pt], at_last: bool, k: usize) -> Pt {
    if at_last { s[s.len() - 1 - k] } else { s[k] }
}

/// Unit direction in which the stroke leaves through that end, measured over `look` mm.
fn leaving_direction(s: &[Pt], at_last: bool, look: f32) -> Pt {
    let end = from_end(s, at_last, 0);
    let back = (0..s.len()).map(|k| from_end(s, at_last, k)).find(|q| q.dist(end) >= look).unwrap_or(from_end(s, at_last, s.len() - 1));
    (end - back).norm()
}

/// Direction in which the stroke starts when entered through that end (over its first 3 points).
fn entering_direction(s: &[Pt], at_last: bool) -> Pt {
    (from_end(s, at_last, 3.min(s.len() - 1)) - from_end(s, at_last, 0)).norm()
}

fn oriented(s: &[Pt], reversed: bool) -> Vec<Pt> {
    if reversed { s.iter().rev().copied().collect() } else { s.to_vec() }
}

const LEAVE_LOOK_MM: f32 = 1.5;
const MIN_DIRECTION_LEN: f32 = 0.5;

/// Greedily joins the stroke pairs whose ends are closer than `dist` mm and continue smoothly
/// (turn < `max_deg`).
pub fn merge_aligned(strokes: Vec<Stroke>, dist: f32, max_deg: f32) -> Vec<Stroke> {
    let mut s: Vec<Stroke> = strokes.into_iter().filter(|s| s.len() > 1).collect();
    let cos_min = max_deg.to_radians().cos();
    loop {
        let mut best: Option<(f32, usize, usize, bool, bool)> = None;
        for i in 0..s.len() {
            for j in i + 1..s.len() {
                for i_at_last in [true, false] {
                    for j_at_last in [true, false] {
                        let d = from_end(&s[i], i_at_last, 0).dist(from_end(&s[j], j_at_last, 0));
                        if d >= dist {
                            continue;
                        }
                        let out = leaving_direction(&s[i], i_at_last, LEAVE_LOOK_MM);
                        let inn = entering_direction(&s[j], j_at_last);
                        if inn.len() < MIN_DIRECTION_LEN {
                            continue;
                        }
                        let c = out.dot(inn);
                        if c >= cos_min && best.is_none_or(|b| d - c < b.0) {
                            best = Some((d - c, i, j, i_at_last, j_at_last));
                        }
                    }
                }
            }
        }
        let Some((_, i, j, i_at_last, j_at_last)) = best else { break };
        let mut merged = oriented(&s[i], !i_at_last);
        merged.extend(oriented(&s[j], j_at_last));
        s[i] = merged;
        s.remove(j);
    }
    s
}

pub fn total_len(strokes: &[Stroke]) -> f32 {
    strokes.iter().map(|s| length(s)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(points: &[(f32, f32)]) -> Stroke {
        points.iter().map(|&(x, y)| Pt::new(x, y)).collect()
    }

    #[test]
    fn merge_aligned_joins_collinear_pieces_in_drawing_order() {
        let a = line(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
        let b = line(&[(6.0, 0.0), (5.0, 0.0), (4.0, 0.0), (3.5, 0.0)]);
        let merged = merge_aligned(vec![a, b], 1.2, 40.0);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].first(), Some(&Pt::new(0.0, 0.0)));
        assert_eq!(merged[0].last(), Some(&Pt::new(6.0, 0.0)));
    }

    #[test]
    fn merge_aligned_keeps_sharp_turns_apart() {
        let a = line(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
        let b = line(&[(3.5, 0.0), (3.5, 1.0), (3.5, 2.0), (3.5, 3.0)]);
        assert_eq!(merge_aligned(vec![a, b], 1.2, 40.0).len(), 2);
    }

    #[test]
    fn smooth_keeps_length_and_ends() {
        let l: Vec<Pt> = (0..20).map(|i| Pt::new(i as f32, 0.0)).collect();
        let s = smooth(&l, 5);
        assert_eq!(s.len(), l.len());
        assert_eq!(s[0], Pt::new(0.6, 0.0));
    }
}
