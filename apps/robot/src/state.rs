use plot::calibration::{Area, Cal, DEFAULT_SCALE};
use plot::job::Job;
use plot::planner::Limits;
use plot::servo::ServoSpec;
use plot::Machine;

use crate::settings::Settings;

pub const SERVO_COUNT: usize = 3;
pub const ARMS: [usize; 2] = [0, 1];
pub const LIFT: usize = 2;
pub const CENTER: f32 = 90.0;
pub const REACH_MARGIN: f32 = 5.0;
const DEFAULT_DRAW_SPEED: f32 = 15.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Idle,
    Lift,
    Prep,
    Run,
}

pub struct State {
    pub enabled: bool,
    /// raw servo angles the servos head for
    pub target: [f32; SERVO_COUNT],
    /// raw servo angles commanded now
    pub cmd: [f32; SERVO_COUNT],
    pub cal: Cal,
    pub phase: Phase,
    pub job: Option<Job>,
    pub area: Area,
    pub machine: Machine,
    pub limits: Limits,
    pub msg: String,
    pub hz: f32,
    pub restart: bool,
    /// servo backlash compensation, degrees
    pub band: f32,
    /// +-degrees added to the arms on alternate ticks while drawing: shakes the analog servos out of their
    /// dead band so slow moves glide instead of stepping
    pub dither: f32,
    pub settings: Settings,
}

impl State {
    pub fn new(settings: Settings, hz: f32) -> Self {
        let mut state = Self {
            enabled: false,
            target: [CENTER; SERVO_COUNT],
            cmd: [CENTER; SERVO_COUNT],
            cal: Cal { trim: [0.0; 2], fwd: [-1; 2], side: [-1; 2], ldown: f32::NAN, lup: f32::NAN, scale: [DEFAULT_SCALE; 2] },
            phase: Phase::Idle,
            job: None,
            area: Area::default(),
            machine: Area::default().machine(),
            // slow and gentle: the robot is light, fast corners shake it and the pen skips
            limits: Limits { v_draw: DEFAULT_DRAW_SPEED, v_travel: 50.0, accel: 400.0, t_drop: 0.35, t_lift: 0.2, ..Limits::default() },
            msg: String::new(),
            hz,
            restart: false,
            band: ServoSpec::SG90.band,
            dither: 0.0,
            settings,
        };
        state.load();
        state
    }

    pub fn load(&mut self) {
        let saved = &self.settings;
        for i in ARMS {
            self.cal.trim[i] = saved.tenths(&format!("trim{i}")).unwrap_or(0.0);
            self.cal.fwd[i] = saved.int(&format!("fwd{i}")).unwrap_or(-1);
            self.cal.side[i] = saved.int(&format!("hand{i}")).unwrap_or(-1);
            self.cal.scale[i] = saved.thousandths(&format!("scl{i}")).unwrap_or(DEFAULT_SCALE);
            self.target[i] = CENTER + self.cal.trim[i];
        }
        self.band = saved.tenths("band").unwrap_or(ServoSpec::SG90.band);
        self.dither = saved.tenths("dith").unwrap_or(0.0);
        self.cal.ldown = saved.tenths("ldown").unwrap_or(f32::NAN);
        self.cal.lup = saved.tenths("lup").unwrap_or(f32::NAN);
        self.target[LIFT] = if self.cal.lup.is_nan() { CENTER } else { self.cal.lup };
        self.cmd = self.target;
        let default = Area::default();
        let area = Area {
            y0: saved.tenths("ay0").unwrap_or(default.y0),
            k: saved.tenths("ak").map(|k| k / 100.0).unwrap_or(default.k),
            l1: saved.tenths("l1").unwrap_or(default.l1),
            l2: saved.tenths("l2").unwrap_or(default.l2),
            l3: saved.tenths("l3").unwrap_or(default.l3),
        };
        self.area = if area.reachable(REACH_MARGIN) { area } else { default };
        self.machine = self.area.machine();
        self.limits.v_draw = saved.tenths("vdraw").unwrap_or(DEFAULT_DRAW_SPEED);
    }

    pub fn ensure_idle(&self) -> Result<(), String> {
        if self.phase == Phase::Idle { Ok(()) } else { Err("the robot is drawing, press Stop first".into()) }
    }

    pub fn set_arms(&mut self, raw: [f32; 2]) {
        self.target[..2].copy_from_slice(&raw);
    }

    pub fn json(&self) -> String {
        let c = &self.cal;
        let missing: Vec<String> = c.missing().iter().map(|m| format!("\"{m}\"")).collect();
        let (drawn, total) = self.job.as_ref().map_or((0, 0), |j| (j.drawn(), j.total()));
        format!(
            r#"{{"en":{},"target":[{},{},{}],"trim":[{},{}],"fwd":[{},{}],"side":[{},{}],"ldn":{},"lup":{},"scale":[{:.3},{:.3}],"area":[{},{:.2}],"l1":{},"l2":{},"l3":{},"speed":{},"hz":{},"band":{},"dither":{},"phase":"{:?}","drawn":{},"total":{},"missing":[{}],"msg":"{}"}}"#,
            self.enabled,
            num(self.target[0]), num(self.target[1]), num(self.target[2]),
            num(c.trim[0]), num(c.trim[1]), c.fwd[0], c.fwd[1], c.side[0], c.side[1],
            num(c.ldown), num(c.lup), c.scale[0], c.scale[1], num(self.area.y0), self.area.k, num(self.area.l1), num(self.area.l2), num(self.area.l3), num(self.limits.v_draw), self.hz, num(self.band), num(self.dither), self.phase, drawn, total, missing.join(","), self.msg
        )
    }
}

fn num(v: f32) -> String {
    if v.is_nan() { "null".into() } else { format!("{v:.1}") }
}
