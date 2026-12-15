//! Hobby servo error model for the simulator, and the backlash correction the firmware applies.

use crate::geom::{Pt, Stroke};
use crate::machine::Machine;
use crate::planner::Setpoint;
use alloc::vec::Vec;
use core::f32::consts::PI;

/// Deterministic xorshift, so simulations repeat everywhere (also on the ESP32).
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1)
    }

    pub fn uniform(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.uniform()
    }

    pub fn normal(&mut self, sd: f32) -> f32 {
        let (u1, u2) = (self.uniform().max(1e-7), self.uniform());
        sd * libm::sqrtf(-2.0 * libm::logf(u1)) * libm::cosf(2.0 * PI * u2)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ServoSpec {
    /// dead band + gear backlash, degrees
    pub band: f32,
    /// potentiometer non-linearity amplitude, degrees
    pub pot: f32,
}

impl ServoSpec {
    pub const MG90S: ServoSpec = ServoSpec { band: 0.6, pot: 0.15 };
    pub const SG90: ServoSpec = ServoSpec { band: 1.5, pot: 0.3 };
    pub const IDEAL: ServoSpec = ServoSpec { band: 0.0, pot: 0.0 };
}

const DITHER_SD_DEG: f32 = 0.02;

/// The horn only follows once the command leaves the dead band, then trails it by half the band;
/// the pot adds a smooth angle-dependent error (three slow sine waves).
#[derive(Clone, Debug)]
struct SimServo {
    spec: ServoSpec,
    pos: Option<f32>,
    pot_waves: [(f32, f32, f32); 3],
}

impl SimServo {
    fn new(spec: ServoSpec, rng: &mut Rng) -> Self {
        let mut pot_waves = [(0.0, 0.0, 0.0); 3];
        for (amplitude, frequency, phase) in &mut pot_waves {
            *amplitude = rng.range(0.5, 1.0) * spec.pot;
            *frequency = rng.range(1.0, 4.0);
            *phase = rng.range(0.0, 2.0 * PI);
        }
        Self { spec, pos: None, pot_waves }
    }

    fn go(&mut self, cmd: f32, rng: &mut Rng) -> f32 {
        let half = self.spec.band / 2.0;
        let p = match self.pos {
            None => cmd,
            Some(p) if cmd > p + half => cmd - half,
            Some(p) if cmd < p - half => cmd + half,
            Some(p) => p,
        };
        self.pos = Some(p);
        let a = p.to_radians();
        let pot: f32 = self.pot_waves.iter().map(|(amplitude, frequency, phase)| amplitude * libm::sinf(frequency * a + phase)).sum();
        p + pot + rng.normal(DITHER_SD_DEG)
    }
}

/// Firmware-side correction for one servo: remembers the last direction of motion and adds half the
/// band that way, so the horn sits right even just after a reversal.
#[derive(Clone, Copy, Debug, Default)]
pub struct Backlash {
    pub band: f32,
    last: Option<f32>,
    dir: f32,
}

const MIN_MOVE_DEG: f32 = 1e-4;

impl Backlash {
    pub fn new(band: f32) -> Self {
        Self { band, last: None, dir: 0.0 }
    }

    pub fn apply(&mut self, cmd: f32) -> f32 {
        if let Some(last) = self.last {
            let d = cmd - last;
            if libm::fabsf(d) > MIN_MOVE_DEG {
                self.dir = if d > 0.0 { 1.0 } else { -1.0 };
            }
        }
        self.last = Some(cmd);
        cmd + self.dir * self.band / 2.0
    }
}

/// Both simulated servos, optionally driven through the firmware's backlash correction.
pub struct SimArms {
    rng: Rng,
    servos: [SimServo; 2],
    compensation: Option<[Backlash; 2]>,
}

pub struct ArmPose {
    /// robot frame
    pub pen: Pt,
    pub left_deg: f32,
    pub right_deg: f32,
}

impl SimArms {
    pub fn new(spec: ServoSpec, compensation_band: Option<f32>, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let servos = [SimServo::new(spec, &mut rng), SimServo::new(spec, &mut rng)];
        let compensation = compensation_band.map(|band| [Backlash::new(band), Backlash::new(band)]);
        Self { rng, servos, compensation }
    }

    /// None (and no servo motion) when the point is out of reach.
    pub fn move_to(&mut self, m: &Machine, p: Pt) -> Option<ArmPose> {
        let (mut left, mut right) = m.ik(p)?;
        if let Some([bl, br]) = &mut self.compensation {
            (left, right) = (bl.apply(left), br.apply(right));
        }
        let [sl, sr] = &mut self.servos;
        let left_deg = sl.go(left, &mut self.rng);
        let right_deg = sr.go(right, &mut self.rng);
        Some(ArmPose { pen: m.fk(left_deg, right_deg), left_deg, right_deg })
    }

    /// What the pen really draws for the set-points: one page-frame polyline per pen-down run.
    pub fn draw(mut self, m: &Machine, sp: &[Setpoint]) -> Vec<Stroke> {
        let mut out: Vec<Stroke> = Vec::new();
        let mut cur: Stroke = Vec::new();
        for s in sp {
            let Some(pose) = self.move_to(m, s.p) else { continue };
            if s.down {
                cur.push(m.robot_to_page(pose.pen));
            } else if !cur.is_empty() {
                out.push(core::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    }
}

pub fn simulate(m: &Machine, sp: &[Setpoint], spec: ServoSpec, compensate: bool, seed: u64) -> Vec<Stroke> {
    SimArms::new(spec, compensate.then_some(spec.band), seed).draw(m, sp)
}

/// Mean and max distance (mm) between the drawn lines and the intended ones.
pub fn error_mm(intended: &[Stroke], drawn: &[Stroke]) -> (f32, f32) {
    const SAMPLE_MM: f32 = 0.2;
    let pts: Vec<Pt> = intended
        .iter()
        .flat_map(|s| {
            s.windows(2).flat_map(|w| {
                let n = (w[0].dist(w[1]) / SAMPLE_MM) as usize + 1;
                (0..n).map(move |k| w[0].lerp(w[1], k as f32 / n as f32))
            })
        })
        .collect();
    let (mut sum, mut max, mut n) = (0.0f32, 0.0f32, 0usize);
    for s in drawn {
        for &p in s.iter().step_by(3) {
            let d = pts.iter().map(|q| q.dist(p)).fold(f32::MAX, f32::min);
            sum += d;
            max = max.max(d);
            n += 1;
        }
    }
    (if n > 0 { sum / n as f32 } else { 0.0 }, max)
}
