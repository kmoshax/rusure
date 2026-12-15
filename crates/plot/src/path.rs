//! Stroke order with fewer pen lifts and less pen-up travel.

use crate::geom::{length, Pt, Stroke};
use alloc::vec::Vec;

const TWO_OPT_PASSES: usize = 50;
const MIN_GAIN_MM: f32 = 1e-3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub strokes: usize,
    pub draw_mm: f32,
    pub travel_mm: f32,
}

fn first(s: &Stroke) -> Pt {
    s[0]
}

fn last(s: &Stroke) -> Pt {
    *s.last().unwrap()
}

pub fn stats(strokes: &[Stroke], start: Pt) -> Stats {
    let mut pos = start;
    let mut stats = Stats { strokes: strokes.len(), ..Default::default() };
    for s in strokes {
        stats.travel_mm += pos.dist(first(s));
        stats.draw_mm += length(s);
        pos = last(s);
    }
    stats
}

/// Nearest stroke end next; a stroke may be drawn backwards.
pub fn order_greedy(strokes: Vec<Stroke>, start: Pt) -> Vec<Stroke> {
    let mut left: Vec<Stroke> = strokes.into_iter().filter(|s| !s.is_empty()).collect();
    let mut out = Vec::with_capacity(left.len());
    let mut pos = start;
    while !left.is_empty() {
        let (mut best, mut best_dist, mut reversed) = (0, f32::MAX, false);
        for (i, s) in left.iter().enumerate() {
            let (to_first, to_last) = (pos.dist(first(s)), pos.dist(last(s)));
            if to_first < best_dist {
                (best, best_dist, reversed) = (i, to_first, false);
            }
            if to_last < best_dist {
                (best, best_dist, reversed) = (i, to_last, true);
            }
        }
        let mut s = left.swap_remove(best);
        if reversed {
            s.reverse();
        }
        pos = last(&s);
        out.push(s);
    }
    out
}

/// 2-opt on an open tour from `start`: reverse a run of strokes (each stroke too) while that shortens
/// the pen-up travel.
pub fn two_opt(mut strokes: Vec<Stroke>, start: Pt, max_passes: usize) -> Vec<Stroke> {
    let n = strokes.len();
    if n < 3 {
        return strokes;
    }
    for _ in 0..max_passes {
        let mut improved = false;
        for i in 0..n - 1 {
            let prev_end = if i == 0 { start } else { last(&strokes[i - 1]) };
            for j in i + 1..n {
                let has_next = j + 1 < n;
                let before = prev_end.dist(first(&strokes[i]))
                    + if has_next { last(&strokes[j]).dist(first(&strokes[j + 1])) } else { 0.0 };
                let after = prev_end.dist(last(&strokes[j]))
                    + if has_next { first(&strokes[i]).dist(first(&strokes[j + 1])) } else { 0.0 };
                if after < before - MIN_GAIN_MM {
                    strokes[i..=j].reverse();
                    strokes[i..=j].iter_mut().for_each(|s| s.reverse());
                    improved = true;
                }
            }
        }
        if !improved {
            break;
        }
    }
    strokes
}

/// The pen stays down across gaps up to `gap` mm.
pub fn join(strokes: Vec<Stroke>, gap: f32) -> Vec<Stroke> {
    let mut out: Vec<Stroke> = Vec::with_capacity(strokes.len());
    for s in strokes {
        match out.last_mut() {
            Some(prev) if last(prev).dist(first(&s)) <= gap => prev.extend_from_slice(&s),
            _ => out.push(s),
        }
    }
    out
}

pub fn optimise(strokes: Vec<Stroke>, start: Pt, join_gap: f32) -> Vec<Stroke> {
    join(two_opt(order_greedy(strokes, start), start, TWO_OPT_PASSES), join_gap)
}
