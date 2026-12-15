use vision::{Img, Models};

pub fn load_models() -> Models {
    Models::load(&std::fs::read("models/yunet.onnx").unwrap(), &std::fs::read("models/line_art.onnx").unwrap()).unwrap()
}

/// Small pictures are scaled up to 1000 px high first, as the camera would deliver them.
pub fn picture_from_rgb(mut rgb: image::RgbImage) -> Img {
    const MIN_HEIGHT: u32 = 1000;
    if rgb.height() < MIN_HEIGHT {
        let k = MIN_HEIGHT as f32 / rgb.height() as f32;
        rgb = image::imageops::resize(&rgb, (rgb.width() as f32 * k) as u32, MIN_HEIGHT, image::imageops::FilterType::CatmullRom);
    }
    Img::from_rgb8(rgb.width() as usize, rgb.height() as usize, rgb.as_raw())
}
