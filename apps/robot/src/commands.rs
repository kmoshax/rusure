use plot::calibration::Area;
use plot::job::{parse_strokes, Job};
use plot::{Pt, PAGE_H, PAGE_W};

use crate::query::Query;
use crate::servo::{MAX_HZ, MIN_HZ};
use crate::state::{Phase, State, CENTER, LIFT, REACH_MARGIN, SERVO_COUNT};

const MAX_ANGLE: f32 = 180.0;

impl State {
    pub fn apply(&mut self, q: &Query) -> Result<(), String> {
        let servo = || -> Result<usize, String> {
            let s = q.require("s")? as usize;
            if s < SERVO_COUNT { Ok(s) } else { Err("bad servo".into()) }
        };
        let arm = || -> Result<usize, String> {
            let s = servo()?;
            if s < LIFT { Ok(s) } else { Err("arms only".into()) }
        };
        let v = || q.require("v");
        match q.get("cmd").unwrap_or("state") {
            "state" => {}
            "enable" => {
                self.ensure_idle()?;
                self.enabled = v()? != 0.0;
                if self.enabled {
                    self.cmd = self.target;
                }
            }
            "set" => {
                self.ensure_idle()?;
                self.target[servo()?] = v()?.clamp(0.0, MAX_ANGLE);
            }
            "nudge" => {
                self.ensure_idle()?;
                let s = servo()?;
                self.target[s] = (self.target[s] + v()?).clamp(0.0, MAX_ANGLE);
            }
            "center" => {
                self.ensure_idle()?;
                let s = servo()?;
                self.target[s] = if s < LIFT { CENTER + self.cal.trim[s] } else { CENTER };
            }
            "save_trim" => {
                let s = arm()?;
                self.cal.trim[s] = self.target[s] - CENTER;
                self.settings.put_tenths(&format!("trim{s}"), self.cal.trim[s])?;
            }
            "save_fwd" => {
                let s = arm()?;
                self.cal.fwd[s] = i32::from(v()? != 0.0);
                self.settings.put_int(&format!("fwd{s}"), self.cal.fwd[s])?;
            }
            "save_side" => {
                let s = arm()?;
                let side = i32::from(v()? != 0.0);
                let other = 1 - s;
                self.cal.side[s] = side;
                self.settings.put_int(&format!("hand{s}"), side)?;
                self.cal.side[other] = 1 - side;
                self.settings.put_int(&format!("hand{other}"), 1 - side)?;
            }
            "save_lift" => {
                let angle = self.target[LIFT];
                if q.get("which") == Some("down") {
                    self.cal.ldown = angle;
                    self.settings.put_tenths("ldown", angle)?;
                } else {
                    self.cal.lup = angle;
                    self.settings.put_tenths("lup", angle)?;
                }
            }
            "save_scale" => {
                let s = arm()?;
                let scale = v()?;
                if !(0.7..=1.4).contains(&scale) {
                    return Err("scale must be between 0.7 and 1.4".into());
                }
                self.cal.scale[s] = scale;
                self.settings.put_thousandths(&format!("scl{s}"), scale)?;
            }
            "aim" => {
                self.ensure_idle()?;
                let raw = self.cal.raw(q.require("l")?, q.require("r")?);
                self.set_arms(raw);
            }
            "goto" => {
                self.ensure_idle()?;
                let page = Pt::new(q.require("u")?.clamp(0.0, PAGE_W), q.require("v")?.clamp(0.0, PAGE_H));
                let robot = self.machine.page_to_robot(Pt::new(page.x * self.area.k, page.y * self.area.k));
                let (left, right) = self.machine.ik(robot).ok_or("the arms cannot reach this point")?;
                let raw = self.cal.raw(left, right);
                self.set_arms(raw);
            }
            "area" => {
                self.ensure_idle()?;
                let now = self.area;
                let area = Area {
                    y0: q.num("y0").unwrap_or(now.y0),
                    k: q.num("k").unwrap_or(now.k),
                    l1: q.num("l1").unwrap_or(now.l1),
                    l2: q.num("l2").unwrap_or(now.l2),
                    l3: q.num("l3").unwrap_or(now.l3),
                };
                if !area.reachable(REACH_MARGIN) {
                    return Err("the arms cannot reach all of this area".into());
                }
                self.area = area;
                self.machine = area.machine();
                self.settings.put_tenths("ay0", area.y0)?;
                self.settings.put_tenths("ak", area.k * 100.0)?;
                self.settings.put_tenths("l1", area.l1)?;
                self.settings.put_tenths("l2", area.l2)?;
                self.settings.put_tenths("l3", area.l3)?;
            }
            "hz" => {
                // analog SG90s push the motor once per pulse: more pulses = stiffer, finer steps
                self.ensure_idle()?;
                self.settings.put_tenths("hz", v()?.round().clamp(MIN_HZ, MAX_HZ))?;
                self.restart = true;
            }
            "dither" => {
                self.dither = v()?.clamp(0.0, 3.0);
                self.settings.put_tenths("dith", self.dither)?;
            }
            "band" => {
                self.band = v()?.clamp(0.0, 5.0);
                self.settings.put_tenths("band", self.band)?;
            }
            "speed" => {
                self.limits.v_draw = v()?.clamp(3.0, 40.0);
                self.settings.put_tenths("vdraw", self.limits.v_draw)?;
            }
            "pen" => {
                self.ensure_idle()?;
                let (down, up) = (self.cal.ldown, self.cal.lup);
                if down.is_nan() || up.is_nan() {
                    return Err("save the pen down and pen up angles first".into());
                }
                self.target[LIFT] = if v()? != 0.0 { down } else { up };
            }
            "stop" => self.stop(),
            "reset" => {
                self.ensure_idle()?;
                self.settings.remove_all();
                self.load();
            }
            other => return Err(format!("unknown cmd {other}")),
        }
        Ok(())
    }

    pub fn start_drawing(&mut self, text: &str) -> Result<(), String> {
        let strokes = self.area.fit(parse_strokes(text));
        let missing = self.cal.missing();
        if !missing.is_empty() {
            return Err(format!("calibration is missing: {}", missing.join(", ")));
        }
        if self.phase != Phase::Idle {
            return Err("the robot is drawing now".into());
        }
        if strokes.is_empty() {
            return Err("no lines to draw".into());
        }
        let job = Job::new(&self.machine, strokes);
        self.msg = format!("drawing {} lines", job.total());
        self.job = Some(job);
        self.enabled = true;
        self.cmd = self.target;
        self.phase = Phase::Lift;
        Ok(())
    }

    fn stop(&mut self) {
        self.job = None;
        if self.phase != Phase::Idle {
            self.phase = Phase::Idle;
            self.target = self.cmd;
            if !self.cal.lup.is_nan() {
                self.target[LIFT] = self.cal.lup;
            }
        }
        self.msg = "stopped".into();
    }
}
