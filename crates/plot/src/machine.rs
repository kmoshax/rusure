use crate::geom::Pt;
use crate::{PAGE_H, PAGE_W};
use libm::{acosf, atan2f, cosf, sinf, sqrtf};

/// Five-bar SCARA: servos at (-l1/2, 0) and (+l1/2, 0), upper arms `l2`, forearms `l3` meeting at the pen.
/// Angle convention kept from the original arms so the horns mount the same way: left servo 0 deg points
/// forward (+y) and grows outward; the right servo is mirrored (180 deg = forward).
#[derive(Clone, Copy, Debug)]
pub struct Machine {
    pub l1: f32,
    pub l2: f32,
    pub l3: f32,
    /// Page placement in the robot frame: x from -page_h/2, y from page_y0.
    pub page_w: f32,
    pub page_h: f32,
    pub page_y0: f32,
    /// Where the pen waits, out of the camera's view and away from the paper.
    pub park: Pt,
}

impl Default for Machine {
    fn default() -> Self {
        Self { l1: 25.8, l2: 60.0, l3: 70.0, page_w: PAGE_W, page_h: PAGE_H, page_y0: 25.0, park: Pt::new(45.0, 25.0) }
    }
}

const DEG_PER_RAD: f32 = 180.0 / core::f32::consts::PI;
const MIN_REACH: f32 = 1e-6;

impl Machine {
    /// The page lies turned 90 deg so its long side runs along the robot's wide direction.
    pub fn page_to_robot(&self, p: Pt) -> Pt {
        Pt::new(p.y - self.page_h / 2.0, self.page_y0 + p.x)
    }

    pub fn robot_to_page(&self, r: Pt) -> Pt {
        Pt::new(r.y - self.page_y0, r.x + self.page_h / 2.0)
    }

    /// Robot point -> (left, right) servo degrees, or None if unreachable.
    pub fn ik(&self, p: Pt) -> Option<(f32, f32)> {
        let (x, y) = (-p.x, p.y);
        let (x1, x2) = (x + self.l1 / 2.0, x - self.l1 / 2.0);
        let (d1, d2) = (sqrtf(x1 * x1 + y * y), sqrtf(x2 * x2 + y * y));
        if self.out_of_span(d1) || self.out_of_span(d2) {
            return None;
        }
        let left = (self.elbow_angle(d1) - atan2f(x1, y)) * DEG_PER_RAD;
        let right = 180.0 - (atan2f(x2, y) + self.elbow_angle(d2)) * DEG_PER_RAD;
        if !(0.0..=180.0).contains(&left) || !(0.0..=180.0).contains(&right) {
            return None;
        }
        Some((left, right))
    }

    fn out_of_span(&self, servo_to_pen: f32) -> bool {
        servo_to_pen > self.l2 + self.l3 || servo_to_pen < libm::fabsf(self.l2 - self.l3) || servo_to_pen < MIN_REACH
    }

    fn elbow_angle(&self, servo_to_pen: f32) -> f32 {
        let d = servo_to_pen;
        acosf((self.l2 * self.l2 + d * d - self.l3 * self.l3) / (2.0 * self.l2 * d))
    }

    /// Elbow positions (robot frame) for the given servo degrees.
    pub fn elbows(&self, left: f32, right: f32) -> (Pt, Pt) {
        let (l, r) = (left / DEG_PER_RAD, right / DEG_PER_RAD);
        let a = Pt::new(-self.l1 / 2.0 - self.l2 * sinf(l), self.l2 * cosf(l));
        let b = Pt::new(self.l1 / 2.0 + self.l2 * sinf(r), -self.l2 * cosf(r));
        (Pt::new(-a.x, a.y), Pt::new(-b.x, b.y))
    }

    /// Where the pen really is for the given servo degrees.
    pub fn fk(&self, left: f32, right: f32) -> Pt {
        let (a, b) = self.elbows(left, right);
        let d = b.dist(a);
        let mid = (a + b) * 0.5;
        let h = sqrtf((self.l3 * self.l3 - d * d / 4.0).max(0.0));
        let normal = Pt::new(-(b - a).y, (b - a).x) * (1.0 / d);
        let (p, q) = (mid + normal * h, mid - normal * h);
        if p.y > q.y { p } else { q }
    }

    pub fn page_reachable(&self, step: f32) -> bool {
        let mut u = 0.0;
        while u <= self.page_w {
            let mut v = 0.0;
            while v <= self.page_h {
                if self.ik(self.page_to_robot(Pt::new(u, v))).is_none() {
                    return false;
                }
                v += step;
            }
            u += step;
        }
        true
    }
}
