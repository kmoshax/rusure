//! What the robot's calibration page measures, turned into raw servo angles.

use crate::machine::Machine;
use crate::{Pt, Stroke, PAGE_H, PAGE_W};
use alloc::vec::Vec;

/// Real degrees per commanded degree. The pulse formula assumes 11.1 us per degree (500..2500 us = 180 deg)
/// but SG90s turn ~1 deg per 10 us, so they overshoot ~10%.
pub const DEFAULT_SCALE: f32 = 1.1;

const REACH_GRID: usize = 20;

/// Per physical servo (0 = arm A, 1 = arm B).
#[derive(Clone, Copy, Debug)]
pub struct Cal {
    /// raw angle where the arm points straight out, minus 90
    pub trim: [f32; 2],
    /// 1: "+" moves the arm towards the paper, 0: away, -1: unknown
    pub fwd: [i32; 2],
    /// 0: left, 1: right (standing behind the robot, facing the paper), -1: unknown
    pub side: [i32; 2],
    /// lift servo raw angle with the pen on the paper (NaN = unknown)
    pub ldown: f32,
    pub lup: f32,
    pub scale: [f32; 2],
}

impl Cal {
    pub fn missing(&self) -> Vec<&'static str> {
        const DIRECTION: [&str; 2] = ["arm A direction", "arm B direction"];
        const SIDE: [&str; 2] = ["arm A side (left/right)", "arm B side (left/right)"];
        let mut missing = Vec::new();
        for i in 0..2 {
            if self.fwd[i] < 0 {
                missing.push(DIRECTION[i]);
            }
            if self.side[i] < 0 {
                missing.push(SIDE[i]);
            }
        }
        if self.side[0] >= 0 && self.side[0] == self.side[1] {
            missing.push("both arms are saved on the same side");
        }
        if self.ldown.is_nan() {
            missing.push("pen down angle");
        }
        if self.lup.is_nan() {
            missing.push("pen up angle");
        }
        missing
    }

    /// Machine angles (left: 0 forward .. 180 backward, right: 180 forward .. 0 backward)
    /// -> raw angles of the physical servos [A, B].
    pub fn raw(&self, left: f32, right: f32) -> [f32; 2] {
        core::array::from_fn(|i| {
            // the machine's "left" servo sits at robot +x, which is the user's right: without this drawings come out mirrored
            let is_left = self.side[i] == 1;
            let angle = if is_left { left } else { right };
            let plus_is_forward = self.fwd[i] == 1;
            let sign = if is_left == plus_is_forward { -1.0 } else { 1.0 };
            (90.0 + self.trim[i] + sign * (angle - 90.0) / self.scale[i]).clamp(0.0, 180.0)
        })
    }
}

/// The robot's shape and where the 74 x 90 page lands on the paper: shrunk by `k`, `y0` mm in front of the servo axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub y0: f32,
    pub k: f32,
    /// distance between the two servo axes
    pub l1: f32,
    /// servo-to-elbow arm
    pub l2: f32,
    /// elbow-to-pen link. The design says 70 mm; the printed robot measured ~75 mm.
    pub l3: f32,
}

impl Default for Area {
    fn default() -> Self {
        // close to the box the pen lifts off, so the page starts 5 cm in front of it (front wall at y = 12.8)
        Self { y0: 63.0, k: 0.64, l1: 25.8, l2: 60.0, l3: 75.0 }
    }
}

/// Allowed ranges, so a typo cannot make an impossible robot.
pub const L1_RANGE: core::ops::RangeInclusive<f32> = 0.0..=80.0;
pub const LINK_RANGE: core::ops::RangeInclusive<f32> = 20.0..=150.0;

impl Area {
    pub fn machine(&self) -> Machine {
        // park at the near edge of the page: closer to the box the raised pen still drags on the paper
        Machine { l1: self.l1, l2: self.l2, l3: self.l3, page_w: PAGE_W * self.k, page_h: PAGE_H * self.k, page_y0: self.y0, park: Pt::new(0.0, self.y0), ..Machine::default() }
    }

    /// Every point of the page reachable with both servo angles inside [margin, 180 - margin]?
    pub fn reachable(&self, margin: f32) -> bool {
        if !(0.3..=1.0).contains(&self.k)
            || !(20.0..=150.0).contains(&self.y0)
            || !L1_RANGE.contains(&self.l1)
            || !LINK_RANGE.contains(&self.l2)
            || !LINK_RANGE.contains(&self.l3)
        {
            return false;
        }
        let m = self.machine();
        let allowed = margin..=180.0 - margin;
        let steps = REACH_GRID as f32;
        (0..=REACH_GRID).all(|i| {
            (0..=REACH_GRID).all(|j| {
                let p = m.page_to_robot(Pt::new(m.page_w * i as f32 / steps, m.page_h * j as f32 / steps));
                m.ik(p).is_some_and(|(l, r)| allowed.contains(&l) && allowed.contains(&r))
            })
        })
    }

    /// Page mm -> shrunk page mm.
    pub fn fit(&self, strokes: Vec<Stroke>) -> Vec<Stroke> {
        strokes.into_iter().map(|s| s.into_iter().map(|p| Pt::new(p.x * self.k, p.y * self.k)).collect()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::{parse_strokes, Job};
    use crate::planner::Limits;

    const MARGIN: f32 = 5.0;

    /// How each servo of a physical robot is really mounted. `side` is the hand the arm is on, standing
    /// behind the robot facing the paper (0 left, 1 right); the user's right arm plays the machine's "left".
    struct Mounting {
        side: [i32; 2],
        plus_forward: [bool; 2],
        trim: [f32; 2],
        gain: [f32; 2],
    }

    impl Mounting {
        fn is_machine_left(&self, i: usize) -> bool {
            self.side[i] == 1
        }

        /// The machine angle the arm really takes for a raw command.
        fn real_angle(&self, i: usize, raw: f32) -> f32 {
            let degrees_past_out = (raw - 90.0 - self.trim[i]) * self.gain[i];
            let sign = if self.is_machine_left(i) == self.plus_forward[i] { -1.0 } else { 1.0 };
            90.0 + sign * degrees_past_out
        }
    }

    fn worst_error_mm(mounting: &Mounting) -> f32 {
        let area = Area::default();
        assert!(area.reachable(MARGIN), "default drawing area must be reachable");
        let m = area.machine();
        let limits = Limits::default();
        let cal = Cal {
            trim: mounting.trim,
            fwd: mounting.plus_forward.map(i32::from),
            side: mounting.side,
            ldown: 20.0,
            lup: 60.0,
            scale: mounting.gain,
        };
        assert!(cal.missing().is_empty());
        let strokes = area.fit(parse_strokes("0,0 74,0 74,90 0,90 0,0\n10,10 40,10 40,50 10,50 10,10\n60,70 65,60\n"));
        assert_eq!(strokes.len(), 3);
        let mut job = Job::new(&m, strokes);
        let mut worst: f32 = 0.0;
        let mut steps = 0;
        while let Some((p, _down)) = job.step(&m, &limits, 0.01) {
            let (l, r) = m.ik(p).expect("reachable");
            let raw = cal.raw(l, r);
            let (mut left, mut right) = (0.0, 0.0);
            for i in 0..2 {
                let angle = mounting.real_angle(i, raw[i]);
                if mounting.is_machine_left(i) { left = angle } else { right = angle }
            }
            worst = worst.max(m.fk(left, right).dist(p));
            steps += 1;
            assert!(steps < 100_000, "job never ends");
        }
        assert!(job.done && steps > 100);
        worst
    }

    #[test]
    fn every_mounting_draws_where_it_should() {
        for side in [[0, 1], [1, 0]] {
            for plus_forward in [[true, true], [true, false], [false, true], [false, false]] {
                let error = worst_error_mm(&Mounting { side, plus_forward, trim: [4.0, -7.5], gain: [1.12, 1.05] });
                assert!(error < 1e-3, "side {side:?} forward {plus_forward:?}: error {error} mm");
            }
        }
    }

    #[test]
    fn machine_left_servo_is_on_the_users_right() {
        let m = Machine::default();
        let (l, r) = m.elbows(90.0, 90.0);
        assert!(l.x > 0.0 && r.x < 0.0, "the machine's 'left' arm points to +x");
        assert!(m.page_to_robot(Pt::new(30.0, 80.0)).x > 0.0, "canvas right edge = robot +x");
    }

    #[test]
    fn area_limits() {
        assert!(Area::default().reachable(MARGIN));
        assert!(!Area { y0: 50.0, k: 1.0, ..Area::default() }.reachable(MARGIN), "full page this far out is not reachable");
        assert!(!Area { y0: 10.0, k: 0.5, ..Area::default() }.reachable(MARGIN));
        let near = Area::default().machine().page_to_robot(Pt::new(0.0, 0.0));
        assert!(near.y >= 62.9, "nothing is drawn closer than y0");
    }

    #[test]
    fn longer_arms_reach_a_bigger_page() {
        let small = Area::default();
        let big = Area { k: 0.9, l2: 80.0, l3: 95.0, ..small };
        assert!(!Area { k: 0.9, ..small }.reachable(MARGIN), "stock arms cannot draw this big");
        assert!(big.reachable(MARGIN), "longer arms can");
        assert_eq!(big.machine().l2, 80.0);
    }

    #[test]
    fn park_pose_is_in_servo_range() {
        let m = Machine::default();
        let (l, r) = m.ik(m.park).unwrap();
        let cal = Cal { trim: [0.0; 2], fwd: [1, 1], side: [0, 1], ldown: 0.0, lup: 0.0, scale: [DEFAULT_SCALE; 2] };
        assert!(cal.raw(l, r).iter().all(|a| (0.0..=180.0).contains(a)));
    }

    #[test]
    fn whole_page_is_reachable_at_every_mm() {
        let m = Machine::default();
        for u in 0..=74 {
            for v in 0..=90 {
                assert!(m.ik(m.page_to_robot(Pt::new(u as f32, v as f32))).is_some(), "page point {u},{v}");
            }
        }
    }
}
