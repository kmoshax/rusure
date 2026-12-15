//! cargo run -p vision --release --example simdraw -- <strokes.txt> <out.png> [band_deg ...]
//! What the robot draws with the board's settings: panel 1 = the exact path, then one panel per servo
//! play value (SG90 model, firmware compensation on).

use image::{GrayImage, Luma};
use plot::{planner, servo, Machine, Pt, Stroke, PAGE_H, PAGE_W};

const PX_PER_MM: f32 = 10.0;
const MARGIN_PX: i32 = 10;
const PAGE_SCALE: f32 = 0.8;
/// The firmware compensates a fixed 1.5 deg whatever the real play is.
const FIRMWARE_BAND_DEG: f32 = 1.5;
const SEED: u64 = 7;

fn render(strokes: &[Stroke]) -> GrayImage {
    let (w, h) = ((PAGE_W * PAGE_SCALE * PX_PER_MM) as u32 + 20, (PAGE_H * PAGE_SCALE * PX_PER_MM) as u32 + 20);
    let mut im = GrayImage::from_pixel(w, h, Luma([255]));
    for s in strokes {
        for seg in s.windows(2) {
            let (a, b) = (seg[0] * PX_PER_MM, seg[1] * PX_PER_MM);
            let n = (a.dist(b) / 0.4).ceil().max(1.0) as usize;
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (x, y) = (p.x as i32 + dx + MARGIN_PX, p.y as i32 + dy + MARGIN_PX);
                        if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
                            im.put_pixel(x as u32, y as u32, Luma([30]));
                        }
                    }
                }
            }
        }
    }
    im
}

fn parse_strokes(text: &str) -> Vec<Stroke> {
    let point = |(u, v): (&str, &str)| Pt::new(u.parse::<f32>().unwrap() * PAGE_SCALE, v.parse::<f32>().unwrap() * PAGE_SCALE);
    text.lines()
        .map(|l| l.split_whitespace().filter_map(|p| p.split_once(',')).map(point).collect::<Stroke>())
        .filter(|s| !s.is_empty())
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let strokes = parse_strokes(&std::fs::read_to_string(&args[1]).unwrap());
    let m = Machine { l3: 75.0, page_w: PAGE_W * PAGE_SCALE, page_h: PAGE_H * PAGE_SCALE, page_y0: 43.0, park: Pt::new(0.0, 43.0), ..Machine::default() };
    let lim = planner::Limits { v_draw: 15.0, v_travel: 50.0, accel: 400.0, t_drop: 0.35, t_lift: 0.2, ..planner::Limits::default() };
    let sp = planner::plan(&m, &strokes, &lim);
    let mut panels = vec![render(&strokes)];
    for band in args[3..].iter().map(|b| b.parse::<f32>().unwrap()) {
        let spec = servo::ServoSpec { band, ..servo::ServoSpec::SG90 };
        panels.push(render(&servo::SimArms::new(spec, Some(FIRMWARE_BAND_DEG), SEED).draw(&m, &sp)));
    }
    let (w, h) = (panels[0].width(), panels[0].height());
    let gap = 10;
    let mut out = GrayImage::from_pixel(w * panels.len() as u32 + gap * (panels.len() as u32 - 1), h, Luma([200]));
    for (i, p) in panels.iter().enumerate() {
        image::imageops::overlay(&mut out, p, (i as u32 * (w + gap)) as i64, 0);
    }
    out.save(&args[2]).unwrap();
}
