pub mod graphic;
mod person_mask;
pub mod photo;
pub mod squint;

use crate::img::Img;
use plot::Stroke;

pub struct Traced {
    pub strokes: Vec<Stroke>,
    pub preview: Img,
    pub rotated: bool,
}
