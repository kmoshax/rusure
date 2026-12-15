//! Grbl-style motion planning for a pen: junction-deviation corner speeds, trapezoid speed profiles
//! planned backwards and forwards, sampled every `dt` into set-points (robot frame).

use crate::geom::{Pt, Stroke};
use crate::machine::Machine;
use alloc::vec::Vec;
use libm::sqrtf;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// mm/s pen down
    pub v_draw: f32,
    /// mm/s pen up
    pub v_travel: f32,
    /// mm/s^2
    pub accel: f32,
    /// mm of junction deviation: bigger = faster, rounder corners
    pub junction: f32,
    /// s to lift the pen
    pub t_lift: f32,
    /// s to lower the pen and let it settle
    pub t_drop: f32,
    /// s between set-points (finer than the 20 ms servo frame)
    pub dt: f32,
}

impl Default for Limits {
    fn default() -> Self {
        Self { v_draw: 30.0, v_travel: 80.0, accel: 1500.0, junction: 0.05, t_lift: 0.15, t_drop: 0.2, dt: 0.01 }
    }
}

impl Limits {
    /// Constant speed with a stop at every point, as a simple firmware would do. For comparison.
    pub fn naive() -> Self {
        Self { v_draw: 15.0, v_travel: 40.0, accel: 1e6, junction: 0.0, t_lift: 0.2, t_drop: 0.2, dt: 0.01 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Setpoint {
    pub t: f32,
    /// robot frame
    pub p: Pt,
    pub down: bool,
}

const MIN_SEGMENT_MM: f32 = 1e-6;
const STRAIGHT_SIN_HALF: f32 = 0.9999;
const DIVISION_GUARD: f32 = 1e-9;
const SAME_TIME: f32 = 1e-6;

struct Timeline<'a> {
    lim: &'a Limits,
    t: f32,
    out: &'a mut Vec<Setpoint>,
}

impl<'a> Timeline<'a> {
    fn start(from: Pt, lim: &'a Limits, out: &'a mut Vec<Setpoint>) -> Self {
        out.push(Setpoint { t: 0.0, p: from, down: false });
        Self { lim, t: 0.0, out }
    }

    fn next_sample_time(&self, default: f32) -> f32 {
        self.out.last().map(|s| s.t + self.lim.dt).unwrap_or(default)
    }

    fn travel(&mut self, from: Pt, to: Pt) {
        self.drive(&[from, to], self.lim.v_travel, false);
    }

    /// Pen-up travel to the stroke, lower, draw, lift. Returns the stroke's end.
    fn stroke(&mut self, from: Pt, robot_stroke: &[Pt]) -> Pt {
        let (start, end) = (robot_stroke[0], *robot_stroke.last().unwrap());
        self.travel(from, start);
        self.hold(start, true, self.lim.t_drop);
        self.drive(robot_stroke, self.lim.v_draw, true);
        self.hold(end, false, self.lim.t_lift);
        end
    }

    fn hold(&mut self, p: Pt, down: bool, duration: f32) {
        let end = self.t + duration;
        let mut next = self.next_sample_time(self.t);
        while next <= end {
            self.out.push(Setpoint { t: next, p, down });
            next += self.lim.dt;
        }
        self.t = end;
    }

    fn drive(&mut self, path: &[Pt], vmax: f32, down: bool) {
        let n = path.len();
        if n < 2 {
            return;
        }
        let lim = self.lim;
        let seg: Vec<f32> = path.windows(2).map(|w| w[0].dist(w[1])).collect();
        let vj = vertex_speeds(path, &seg, vmax, lim);
        let mut next = self.next_sample_time(0.0);
        for i in 0..n - 1 {
            let (p0, p1, l) = (path[i], path[i + 1], seg[i]);
            if l < MIN_SEGMENT_MM {
                continue;
            }
            let profile = Trapezoid::new(vj[i], vj[i + 1], vmax, l, lim.accel);
            let t0 = self.t;
            let total = profile.duration();
            while next <= t0 + total {
                let s = profile.distance_at(next - t0).clamp(0.0, l);
                self.out.push(Setpoint { t: next, p: p0.lerp(p1, s / l), down });
                next += lim.dt;
            }
            self.t = t0 + total;
            // corners are set-points too, so the sampling never cuts them
            if self.out.last().is_none_or(|s| s.t < self.t - SAME_TIME) {
                self.out.push(Setpoint { t: self.t, p: p1, down });
            }
        }
    }
}

/// Highest speed at each vertex: junction deviation at the corners, then limited by what the
/// acceleration allows from the neighbours (backward, then forward pass). Stops at both ends.
fn vertex_speeds(path: &[Pt], seg: &[f32], vmax: f32, lim: &Limits) -> Vec<f32> {
    let n = path.len();
    let mut vj = alloc::vec![vmax; n];
    vj[0] = 0.0;
    vj[n - 1] = 0.0;
    for i in 1..n - 1 {
        vj[i] = corner_speed(path[i] - path[i - 1], path[i + 1] - path[i], vmax, lim);
    }
    for i in (0..n - 1).rev() {
        vj[i] = vj[i].min(sqrtf(vj[i + 1] * vj[i + 1] + 2.0 * lim.accel * seg[i]));
    }
    for i in 1..n {
        vj[i] = vj[i].min(sqrtf(vj[i - 1] * vj[i - 1] + 2.0 * lim.accel * seg[i - 1]));
    }
    vj
}

fn corner_speed(incoming: Pt, outgoing: Pt, vmax: f32, lim: &Limits) -> f32 {
    if lim.junction <= 0.0 {
        return 0.0;
    }
    let cos_turn = -incoming.norm().dot(outgoing.norm());
    let sin_half = sqrtf(((1.0 - cos_turn) / 2.0).max(0.0));
    if sin_half >= STRAIGHT_SIN_HALF {
        return vmax;
    }
    sqrtf(lim.accel * lim.junction * sin_half / (1.0 - sin_half)).min(vmax)
}

/// Accelerate from `v0` to `vc`, cruise, brake to `v1` over one segment.
struct Trapezoid {
    v0: f32,
    v1: f32,
    vc: f32,
    accel_mm: f32,
    cruise_mm: f32,
    accel_s: f32,
    cruise_s: f32,
    brake_s: f32,
}

impl Trapezoid {
    fn new(v0: f32, v1: f32, vmax: f32, length: f32, accel: f32) -> Self {
        let vc = sqrtf((2.0 * accel * length + v0 * v0 + v1 * v1) / 2.0).min(vmax).max(v0.max(v1));
        let (accel_mm, brake_mm) = ((vc * vc - v0 * v0) / (2.0 * accel), (vc * vc - v1 * v1) / (2.0 * accel));
        let cruise_mm = (length - accel_mm - brake_mm).max(0.0);
        Self {
            v0,
            v1,
            vc,
            accel_mm,
            cruise_mm,
            accel_s: if vc + v0 > 0.0 { 2.0 * accel_mm / (vc + v0) } else { 0.0 },
            cruise_s: if vc > 0.0 { cruise_mm / vc } else { 0.0 },
            brake_s: if vc + v1 > 0.0 { 2.0 * brake_mm / (vc + v1) } else { 0.0 },
        }
    }

    fn duration(&self) -> f32 {
        self.accel_s + self.cruise_s + self.brake_s
    }

    fn distance_at(&self, t: f32) -> f32 {
        let (v0, v1, vc) = (self.v0, self.v1, self.vc);
        if t <= self.accel_s {
            v0 * t + 0.5 * (vc - v0) / self.accel_s.max(DIVISION_GUARD) * t * t
        } else if t <= self.accel_s + self.cruise_s {
            self.accel_mm + vc * (t - self.accel_s)
        } else {
            let u = (t - self.accel_s - self.cruise_s).min(self.brake_s);
            self.accel_mm + self.cruise_mm + vc * u - 0.5 * (vc - v1) / self.brake_s.max(DIVISION_GUARD) * u * u
        }
    }
}

fn to_robot(m: &Machine, page_stroke: &[Pt]) -> Vec<Pt> {
    page_stroke.iter().map(|&p| m.page_to_robot(p)).collect()
}

/// Ordered page strokes -> timed set-points, from park back to park with the pen up.
pub fn plan(m: &Machine, page_strokes: &[Stroke], lim: &Limits) -> Vec<Setpoint> {
    let mut out = Vec::new();
    let mut timeline = Timeline::start(m.park, lim, &mut out);
    let mut pos = m.park;
    for s in page_strokes {
        pos = timeline.stroke(pos, &to_robot(m, s));
    }
    timeline.travel(pos, m.park);
    out
}

pub fn duration(sp: &[Setpoint]) -> f32 {
    sp.last().map(|s| s.t).unwrap_or(0.0)
}

/// One stroke on its own, for firmware that plans as it goes: travel from `from` (robot frame), lower,
/// draw, lift. Times start at 0. Returns the end point.
pub fn plan_one(m: &Machine, from: Pt, page_stroke: &[Pt], lim: &Limits, out: &mut Vec<Setpoint>) -> Pt {
    out.clear();
    let mut timeline = Timeline::start(from, lim, out);
    let robot_stroke = to_robot(m, page_stroke);
    if robot_stroke.is_empty() {
        return from;
    }
    timeline.stroke(from, &robot_stroke)
}

/// Pen-up move between two robot points. Times start at 0.
pub fn plan_move(from: Pt, to: Pt, lim: &Limits, out: &mut Vec<Setpoint>) {
    out.clear();
    Timeline::start(from, lim, out).travel(from, to);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_one_matches_plan_for_a_single_stroke() {
        let m = Machine::default();
        let lim = Limits::default();
        let s = alloc::vec![Pt::new(10.0, 10.0), Pt::new(40.0, 10.0), Pt::new(40.0, 50.0)];
        let full = plan(&m, &[s.clone()], &lim);
        let mut one = Vec::new();
        let end = plan_one(&m, m.park, &s, &lim, &mut one);
        assert_eq!(end, m.page_to_robot(Pt::new(40.0, 50.0)));
        for (a, b) in one.iter().zip(full.iter()) {
            assert!((a.t - b.t).abs() < 1e-4 && a.p.dist(b.p) < 1e-3 && a.down == b.down);
        }
        assert!(one.iter().any(|s| s.down));
    }

    #[test]
    fn corner_speed_handles_straight_reversal_and_naive_limits() {
        let lim = Limits::default();
        let (east, west, north) = (Pt::new(1.0, 0.0), Pt::new(-1.0, 0.0), Pt::new(0.0, 1.0));
        assert_eq!(corner_speed(east, east, 30.0, &lim), 30.0);
        assert_eq!(corner_speed(east, west, 30.0, &lim), 0.0);
        let right_angle = corner_speed(east, north, 30.0, &lim);
        assert!(right_angle > 0.0 && right_angle < 30.0);
        assert_eq!(corner_speed(east, east, 30.0, &Limits::naive()), 0.0);
    }
}
