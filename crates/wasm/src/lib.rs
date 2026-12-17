//! Browser API (wasm-bindgen): flat typed arrays in and out.
//! Strokes travel as `pts` (x0, y0, x1, y1, ... in page mm) + `lens` (points per stroke).

use plot::{planner, servo, Machine, Pt, Stroke};
use vision::{Img, Mode, Models};
use wasm_bindgen::prelude::*;

fn flatten(strokes: &[Stroke]) -> (Vec<f32>, Vec<u32>) {
    let pts = strokes.iter().flat_map(|s| s.iter().flat_map(|p| [p.x, p.y])).collect();
    let lens = strokes.iter().map(|s| s.len() as u32).collect();
    (pts, lens)
}

fn unflatten(pts: &[f32], lens: &[u32]) -> Vec<Stroke> {
    let mut points = pts.chunks_exact(2).map(|p| Pt::new(p[0], p[1]));
    lens.iter().map(|&n| points.by_ref().take(n as usize).collect()).collect()
}

#[wasm_bindgen]
pub struct Drawing {
    mode: String,
    rotated: bool,
    pts: Vec<f32>,
    lens: Vec<u32>,
    preview: Vec<u8>,
    preview_w: u32,
    preview_h: u32,
}

#[wasm_bindgen]
impl Drawing {
    #[wasm_bindgen(getter)]
    pub fn mode(&self) -> String {
        self.mode.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn rotated(&self) -> bool {
        self.rotated
    }
    #[wasm_bindgen(getter)]
    pub fn pts(&self) -> Vec<f32> {
        self.pts.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn lens(&self) -> Vec<u32> {
        self.lens.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn preview(&self) -> Vec<u8> {
        self.preview.clone()
    }
    #[wasm_bindgen(getter)]
    pub fn preview_w(&self) -> u32 {
        self.preview_w
    }
    #[wasm_bindgen(getter)]
    pub fn preview_h(&self) -> u32 {
        self.preview_h
    }
}

fn to_js(d: vision::Drawing) -> Drawing {
    let (pts, lens) = flatten(&d.strokes);
    Drawing {
        mode: d.mode.name().to_string(),
        rotated: d.rotated,
        pts,
        lens,
        preview: d.preview.to_gray8(),
        preview_w: d.preview.w as u32,
        preview_h: d.preview.h as u32,
    }
}

/// Styles that need no models. style: "hatch" | "graphic".
#[wasm_bindgen]
pub fn draw_squint(rgba: &[u8], w: u32, h: u32, style: &str) -> Result<Drawing, JsError> {
    let im = Img::from_rgba8(w as usize, h as usize, rgba);
    vision::draw_squint(&im, Mode::from_name(style)).map(to_js).ok_or_else(|| JsError::new(&("unknown style: ".to_string() + style)))
}

#[wasm_bindgen]
pub struct Engine {
    models: Models,
}

#[wasm_bindgen]
impl Engine {
    #[wasm_bindgen(constructor)]
    pub fn new(yunet: &[u8], line_art: &[u8]) -> Result<Engine, JsError> {
        Ok(Engine { models: Models::load(yunet, line_art).map_err(|e| JsError::new(&e.to_string()))? })
    }

    /// rgba: canvas ImageData bytes. mode: "hatch" | "graphic" | "auto" | "portrait" | "picture".
    pub fn draw(&self, rgba: &[u8], w: u32, h: u32, mode: &str) -> Result<Drawing, JsError> {
        let im = Img::from_rgba8(w as usize, h as usize, rgba);
        vision::draw(&self.models, &im, Mode::from_name(mode)).map(to_js).map_err(|e| JsError::new(&e))
    }
}

/// Planned motion: [t, x, y, down, ...] in the robot frame. fast = our planner, else the naive one.
#[wasm_bindgen]
pub fn plan(pts: &[f32], lens: &[u32], fast: bool) -> Vec<f32> {
    let lim = if fast { planner::Limits::default() } else { planner::Limits::naive() };
    planner::plan(&Machine::default(), &unflatten(pts, lens), &lim)
        .into_iter()
        .flat_map(|s| [s.t, s.p.x, s.p.y, s.down as u8 as f32])
        .collect()
}

/// Per set-point of `plan`: the real pen position (robot frame) after the servo model and the real
/// servo angles: [x, y, left_deg, right_deg, ...], NaN where unreachable. servo: "mg90s" | "sg90" | "ideal".
#[wasm_bindgen]
pub fn simulate(plan_flat: &[f32], servo_kind: &str, compensate: bool, seed: u32) -> Vec<f32> {
    let m = Machine::default();
    let spec = match servo_kind {
        "sg90" => servo::ServoSpec::SG90,
        "ideal" => servo::ServoSpec::IDEAL,
        _ => servo::ServoSpec::MG90S,
    };
    let mut arms = servo::SimArms::new(spec, compensate.then_some(spec.band), seed as u64);
    plan_flat
        .chunks_exact(4)
        .flat_map(|c| match arms.move_to(&m, Pt::new(c[1], c[2])) {
            Some(pose) => [pose.pen.x, pose.pen.y, pose.left_deg, pose.right_deg],
            None => [f32::NAN; 4],
        })
        .collect()
}

/// Elbow positions for servo angles: [ax, ay, bx, by] (robot frame).
#[wasm_bindgen]
pub fn elbows(left: f32, right: f32) -> Vec<f32> {
    let (a, b) = Machine::default().elbows(left, right);
    vec![a.x, a.y, b.x, b.y]
}

#[wasm_bindgen]
pub fn page_to_robot(u: f32, v: f32) -> Vec<f32> {
    let p = Machine::default().page_to_robot(Pt::new(u, v));
    vec![p.x, p.y]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_round_trips() {
        let strokes = vec![vec![Pt::new(1.0, 2.0), Pt::new(3.0, 4.0)], vec![], vec![Pt::new(5.0, 6.0)]];
        let (pts, lens) = flatten(&strokes);
        assert_eq!(lens, [2, 0, 1]);
        assert_eq!(unflatten(&pts, &lens), strokes);
    }
}
