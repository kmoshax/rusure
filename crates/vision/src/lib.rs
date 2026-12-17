//! Picture -> pen strokes on the 74 x 90 mm page, ordered for the robot.
//! * graphic: flat pictures (logos, text, icons), traced exactly;
//! * portrait: a face was found, so a face crop goes through the line-art model, plus a person mask;
//! * picture: anything else, the whole picture through the line-art model;
//! * hatch: light cross-hatching that hides servo play, no neural net (see `draw_squint`).

mod img;
mod models;
mod modes;
mod page;
mod strokes;

pub use img::Img;
pub use models::Models;
pub use strokes::total_len;

use modes::{graphic, photo, squint, Traced};
use plot::{path, Machine, Pt, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Auto,
    Graphic,
    Portrait,
    Picture,
    Hatch,
}

impl Mode {
    /// Unknown names mean Auto.
    pub fn from_name(name: &str) -> Mode {
        match name {
            "graphic" => Mode::Graphic,
            "portrait" => Mode::Portrait,
            "picture" => Mode::Picture,
            "hatch" => Mode::Hatch,
            _ => Mode::Auto,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Auto => "auto",
            Mode::Graphic => "graphic",
            Mode::Portrait => "portrait",
            Mode::Picture => "picture",
            Mode::Hatch => "hatch",
        }
    }
}

pub struct Drawing {
    pub mode: Mode,
    pub strokes: Vec<Stroke>,
    /// What the strokes were made from: page-sized grey, for showing next to the drawing.
    pub preview: Img,
    /// A landscape picture is turned 90 deg to use the long side of the page.
    pub rotated: bool,
}

const MIN_FACE_SCORE: f32 = 0.85;
const GRAPHIC_JOIN_MM: f32 = 0.5;
const PHOTO_JOIN_MM: f32 = 0.8;
const SQUINT_JOIN_MM: f32 = 0.3;
const HATCH_GAP_MM: f32 = 1.25;

impl Drawing {
    fn ordered(mode: Mode, traced: Traced, join_mm: f32) -> Drawing {
        let start = pen_start();
        Drawing { mode, strokes: path::optimise(traced.strokes, start, join_mm), preview: traced.preview, rotated: traced.rotated }
    }
}

fn pen_start() -> Pt {
    let m = Machine::default();
    m.robot_to_page(m.park)
}

/// Styles that need no neural net: hatch and graphic. Other modes give None.
pub fn draw_squint(im: &Img, mode: Mode) -> Option<Drawing> {
    match mode {
        Mode::Hatch => Some(Drawing::ordered(mode, squint::hatch(im, HATCH_GAP_MM), SQUINT_JOIN_MM)),
        Mode::Graphic => Some(Drawing::ordered(mode, graphic::graphic(im, &graphic::GraphicCfg::default()).0, GRAPHIC_JOIN_MM)),
        _ => None,
    }
}

pub fn draw(models: &Models, im: &Img, mode: Mode) -> Result<Drawing, String> {
    if let Some(d) = draw_squint(im, mode).filter(|_| mode != Mode::Graphic) {
        return Ok(d);
    }
    let error = |e: tract_onnx::prelude::TractError| e.to_string();
    let forced_graphic = mode == Mode::Graphic;
    if forced_graphic || (mode == Mode::Auto && graphic::is_graphic(im)) {
        let cfg = graphic::GraphicCfg::default();
        let (traced, specks) = graphic::graphic(im, &cfg);
        if forced_graphic || (specks <= cfg.max_specks && !traced.strokes.is_empty()) {
            return Ok(Drawing::ordered(Mode::Graphic, traced, GRAPHIC_JOIN_MM));
        }
    }
    let cfg = photo::PhotoCfg::default();
    let face = if matches!(mode, Mode::Auto | Mode::Portrait) { models.face(im, MIN_FACE_SCORE).map_err(error)? } else { None };
    let drawing = match face {
        Some(face) => Drawing::ordered(Mode::Portrait, photo::portrait(models, im, face, &cfg).map_err(error)?, PHOTO_JOIN_MM),
        None => Drawing::ordered(Mode::Picture, photo::picture(models, im, &cfg).map_err(error)?, PHOTO_JOIN_MM),
    };
    Ok(drawing)
}
