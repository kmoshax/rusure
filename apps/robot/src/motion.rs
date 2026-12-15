use std::time::Duration;

use plot::servo::{Backlash, ServoSpec};

use crate::state::{Phase, State, ARMS, LIFT, SERVO_COUNT};

pub const TICK: Duration = Duration::from_millis(10);
const TICK_SECONDS: f32 = TICK.as_secs_f32();
const SLEW: f32 = 120.0; // deg/s for calibration moves and getting ready
const LIFT_FAST: f32 = 400.0; // deg/s lifting / lowering far from the paper
const LIFT_SOFT: f32 = 100.0; // deg/s near the paper, so the pen does not bounce
const SOFT_ZONE: f32 = 15.0;
const ARRIVED: f32 = 0.5;

pub struct Motion {
    backlash: [Backlash; 2],
    tick: u32,
}

impl Motion {
    pub fn new() -> Self {
        Self { backlash: [Backlash::new(ServoSpec::SG90.band), Backlash::new(ServoSpec::SG90.band)], tick: 0 }
    }

    /// Advances one tick and returns the raw angles to send to the servos now.
    pub fn tick(&mut self, st: &mut State) -> [f32; SERVO_COUNT] {
        self.advance_phase(st);
        slew(st);
        self.tick = self.tick.wrapping_add(1);
        let mut out = st.cmd;
        if st.phase == Phase::Run {
            let shake = if self.tick.is_multiple_of(2) { st.dither } else { -st.dither };
            for i in ARMS {
                out[i] += shake;
            }
        }
        out
    }

    fn advance_phase(&mut self, st: &mut State) {
        match st.phase {
            Phase::Idle => {}
            Phase::Lift => {
                st.target[LIFT] = st.cal.lup;
                if (st.cmd[LIFT] - st.cal.lup).abs() < ARRIVED {
                    let (left, right) = st.machine.ik(st.machine.park).unwrap();
                    let raw = st.cal.raw(left, right);
                    st.set_arms(raw);
                    st.phase = Phase::Prep;
                }
            }
            Phase::Prep => {
                if ARMS.iter().all(|&i| (st.cmd[i] - st.target[i]).abs() < ARRIVED) {
                    st.phase = Phase::Run;
                }
            }
            Phase::Run => self.run_job(st),
        }
    }

    fn run_job(&mut self, st: &mut State) {
        let (machine, limits) = (st.machine, st.limits);
        let Some((point, down)) = st.job.as_mut().and_then(|job| job.step(&machine, &limits, TICK_SECONDS)) else {
            st.job = None;
            st.phase = Phase::Idle;
            st.msg = "drawing done".into();
            return;
        };
        if let Some((left, right)) = machine.ik(point) {
            let raw = st.cal.raw(left, right);
            for i in ARMS {
                self.backlash[i].band = st.band;
                let angle = self.backlash[i].apply(raw[i]).clamp(0.0, 180.0);
                st.target[i] = angle;
                st.cmd[i] = angle; // the planner already limits speed
            }
        }
        st.target[LIFT] = if down { st.cal.ldown } else { st.cal.lup };
    }
}

fn slew(st: &mut State) {
    if st.phase != Phase::Run {
        for i in ARMS {
            st.cmd[i] = approach(st.cmd[i], st.target[i], SLEW * TICK_SECONDS);
        }
    }
    let (target, current, down) = (st.target[LIFT], st.cmd[LIFT], st.cal.ldown);
    let towards_paper = !down.is_nan() && (target - down).abs() < 0.01;
    let rate = if towards_paper && (current - down).abs() < SOFT_ZONE {
        LIFT_SOFT
    } else if st.phase == Phase::Idle {
        SLEW
    } else {
        LIFT_FAST
    };
    st.cmd[LIFT] = approach(current, target, rate * TICK_SECONDS);
}

fn approach(current: f32, target: f32, step: f32) -> f32 {
    current + (target - current).clamp(-step, step)
}
