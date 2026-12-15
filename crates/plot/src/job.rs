//! The robot's drawing job: planned one stroke at a time, so it fits in the ESP32's memory.

use crate::machine::Machine;
use crate::path;
use crate::planner::{plan_move, plan_one, Limits, Setpoint};
use crate::{Pt, Stroke, PAGE_H, PAGE_W};
use alloc::vec::Vec;

const MIN_POINT_GAP: f32 = 0.2;
const JOIN_GAP: f32 = 0.3;

/// "u,v u,v ...\n": one stroke per line, page mm. Points outside the page are clamped, junk is skipped.
pub fn parse_strokes(text: &str) -> Vec<Stroke> {
    text.lines()
        .map(|line| {
            let mut stroke: Stroke = Vec::new();
            for p in line.split_whitespace().filter_map(parse_point) {
                if stroke.last().is_none_or(|q: &Pt| q.dist(p) >= MIN_POINT_GAP) {
                    stroke.push(p);
                }
            }
            stroke
        })
        .filter(|stroke| !stroke.is_empty())
        .collect()
}

fn parse_point(pair: &str) -> Option<Pt> {
    let (a, b) = pair.split_once(',')?;
    let (u, v) = (a.parse::<f32>().ok()?, b.parse::<f32>().ok()?);
    (u.is_finite() && v.is_finite()).then(|| Pt::new(u.clamp(0.0, PAGE_W), v.clamp(0.0, PAGE_H)))
}

/// Plans one stroke at a time, then the move back to park.
pub struct Job {
    strokes: Vec<Stroke>,
    next: usize,
    setpoints: Vec<Setpoint>,
    k: usize,
    t: f32,
    pos: Pt,
    parking: bool,
    pub done: bool,
}

impl Job {
    pub fn new(m: &Machine, strokes: Vec<Stroke>) -> Self {
        let start = m.robot_to_page(m.park);
        let strokes = path::join(path::order_greedy(strokes, start), JOIN_GAP);
        Self { strokes, next: 0, setpoints: Vec::new(), k: 0, t: 0.0, pos: m.park, parking: false, done: false }
    }

    pub fn total(&self) -> usize {
        self.strokes.len()
    }

    pub fn drawn(&self) -> usize {
        self.next.saturating_sub(1).min(self.strokes.len()) + usize::from(self.parking)
    }

    /// Advances by `dt` seconds; the set-point to command now (robot frame, pen down?). None = finished.
    pub fn step(&mut self, m: &Machine, lim: &Limits, dt: f32) -> Option<(Pt, bool)> {
        if self.done {
            return None;
        }
        self.t += dt;
        loop {
            if let Some(last) = self.setpoints.last() {
                if self.t <= last.t {
                    while self.k + 1 < self.setpoints.len() && self.setpoints[self.k + 1].t <= self.t {
                        self.k += 1;
                    }
                    let s = self.setpoints[self.k];
                    return Some((s.p, s.down));
                }
                self.t -= last.t;
            }
            self.k = 0;
            if self.next < self.strokes.len() {
                self.pos = plan_one(m, self.pos, &self.strokes[self.next], lim, &mut self.setpoints);
                self.next += 1;
            } else if !self.parking {
                plan_move(self.pos, m.park, lim, &mut self.setpoints);
                self.pos = m.park;
                self.parking = true;
            } else {
                self.done = true;
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_is_forgiving() {
        let strokes = parse_strokes("1,2 3,4 junk 5,x\n\n-5,200\n");
        assert_eq!(strokes.len(), 2);
        assert_eq!(strokes[1][0], Pt::new(0.0, 90.0));
    }
}
