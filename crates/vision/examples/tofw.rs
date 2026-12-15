//! cargo run -p vision --release --example tofw -- <picture> <out.txt> [auto|graphic|portrait|picture]
//! Writes the strokes in the firmware's /api/draw text format ("u,v u,v ..." per line).

mod common;

use vision::{draw, Mode};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = Mode::from_name(args.get(3).map_or("", String::as_str));
    let models = common::load_models();
    let im = common::picture_from_rgb(image::open(&args[1]).unwrap().to_rgb8());
    let d = draw(&models, &im, mode).unwrap();
    let txt: String = d
        .strokes
        .iter()
        .map(|s| s.iter().map(|p| format!("{:.1},{:.1}", p.x, p.y)).collect::<Vec<_>>().join(" ") + "\n")
        .collect();
    std::fs::write(&args[2], txt).unwrap();
    eprintln!("mode {:?} strokes {} points {}", d.mode, d.strokes.len(), d.strokes.iter().map(|s| s.len()).sum::<usize>());
}
