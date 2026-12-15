//! cargo run -p vision --release --example batch -- <dir> <out_dir>
//! Every picture in <dir>: mode, strokes, planned time, simulated drawing (MG90S + compensation).
//! Writes NN.png (picture | drawing) and all.png.

mod common;

use image::imageops::{self, FilterType};
use image::{GrayImage, Luma};
use plot::{planner, servo, Machine, Stroke, PAGE_H, PAGE_W};
use std::path::Path;
use vision::{draw, Mode};

const PX_PER_MM: f32 = 8.0;
const PANEL_W: u32 = 592;
const PANEL_H: u32 = 720;
const PICTURE_EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "bmp"];
const SHEETS_PER_ROW: u32 = 3;

fn render(strokes: &[Stroke], pen_mm: f32) -> GrayImage {
    let (w, h) = ((PAGE_W * PX_PER_MM) as u32, (PAGE_H * PX_PER_MM) as u32);
    let mut im = GrayImage::from_pixel(w, h, Luma([255]));
    let r = (pen_mm * PX_PER_MM / 2.0).max(0.6);
    for s in strokes {
        for seg in s.windows(2) {
            let (a, b) = (seg[0] * PX_PER_MM, seg[1] * PX_PER_MM);
            let n = (a.dist(b) / 0.5).ceil().max(1.0) as usize;
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                for y in (p.y - r).floor() as i32..=(p.y + r).ceil() as i32 {
                    for x in (p.x - r).floor() as i32..=(p.x + r).ceil() as i32 {
                        if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                            continue;
                        }
                        let d = ((x as f32 - p.x).powi(2) + (y as f32 - p.y).powi(2)).sqrt();
                        let v = ((d - r + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
                        let px = im.get_pixel_mut(x as u32, y as u32);
                        px.0[0] = px.0[0].min(v.max(20));
                    }
                }
            }
        }
    }
    im
}

fn is_picture(f: &Path) -> bool {
    let ext = f.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    PICTURE_EXTENSIONS.contains(&ext.as_str())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (src, out) = (Path::new(&args[1]), Path::new(&args[2]));
    std::fs::create_dir_all(out).unwrap();
    let models = common::load_models();
    let m = Machine::default();
    let mut files: Vec<_> = std::fs::read_dir(src).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|f| is_picture(f)).collect();
    files.sort();
    let mut sheets = Vec::new();
    for f in files {
        let Ok(picture) = image::open(&f) else { continue };
        let im = common::picture_from_rgb(picture.to_rgb8());
        let t = std::time::Instant::now();
        let d = match draw(&models, &im, Mode::Auto) {
            Ok(d) => d,
            Err(e) => {
                println!("{}: {e}", f.display());
                continue;
            }
        };
        let took = t.elapsed();
        let sp = planner::plan(&m, &d.strokes, &planner::Limits::default());
        let slow = planner::plan(&m, &d.strokes, &planner::Limits::naive());
        let sim = servo::simulate(&m, &sp, servo::ServoSpec::MG90S, true, 1);
        let mut drawn = render(&sim, 0.3);
        let pv = GrayImage::from_raw(d.preview.w as u32, d.preview.h as u32, d.preview.to_gray8()).unwrap();
        let mut pv = imageops::resize(&pv, drawn.width(), drawn.height(), FilterType::Triangle);
        if d.rotated {
            pv = imageops::resize(&imageops::rotate270(&pv), PANEL_W, PANEL_H, FilterType::Triangle);
            drawn = imageops::resize(&imageops::rotate270(&drawn), PANEL_W, PANEL_H, FilterType::Triangle);
        }
        let n = sheets.len() + 1;
        let mut sheet = GrayImage::from_pixel(PANEL_W * 2 + 30, PANEL_H + 20, Luma([255]));
        imageops::overlay(&mut sheet, &pv, 10, 10);
        imageops::overlay(&mut sheet, &drawn, PANEL_W as i64 + 20, 10);
        sheet.save(out.join(format!("{n:02}.png"))).unwrap();
        println!(
            "#{n} {:?} {} strokes, {:.0} cm, {:.1} min (naive {:.1} min), vision {:.2}s  {}",
            d.mode,
            d.strokes.len(),
            vision::total_len(&d.strokes) / 10.0,
            planner::duration(&sp) / 60.0,
            planner::duration(&slow) / 60.0,
            took.as_secs_f32(),
            f.file_name().unwrap().to_string_lossy()
        );
        sheets.push(sheet);
    }
    if sheets.is_empty() {
        return;
    }
    let (sw, sh) = (sheets[0].width(), sheets[0].height());
    let rows = (sheets.len() as u32).div_ceil(SHEETS_PER_ROW);
    let mut all = GrayImage::from_pixel(sw * SHEETS_PER_ROW, sh * rows, Luma([255]));
    for (i, s) in sheets.iter().enumerate() {
        let i = i as u32;
        imageops::overlay(&mut all, s, (i % SHEETS_PER_ROW * sw) as i64, (i / SHEETS_PER_ROW * sh) as i64);
    }
    let all = imageops::resize(&all, all.width() / 2, all.height() / 2, FilterType::Triangle);
    all.save(out.join("all.png")).unwrap();
}
