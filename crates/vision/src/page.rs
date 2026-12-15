//! Framing a picture onto the 74 x 90 mm page.

use crate::img::{border, median, scaled, Img};
pub use plot::{PAGE_H, PAGE_W};

/// Face box (x, y, w, h) in pixels.
pub type FaceBox = [f32; 4];

fn page_px(px_mm: f32) -> (usize, usize) {
    ((PAGE_W * px_mm) as usize, (PAGE_H * px_mm) as usize)
}

/// Median colour of the image border, per channel.
fn border_colour(im: &Img) -> Vec<f32> {
    (0..im.channels)
        .map(|ch| {
            let mut edge: Vec<f32> = border(im.w, im.h).map(|(x, y)| im.at(x, y, ch)).collect();
            median(&mut edge)
        })
        .collect()
}

/// Whole picture scaled to fit the page; a landscape picture is turned 90 deg clockwise (rotated = true:
/// turn the paper). Margins take the picture's own border colour, so no frame line gets drawn.
pub fn fit_page(im: &Img, px_mm: f32) -> (Img, bool) {
    let rotated = im.w > im.h;
    let rotated_im;
    let im = if rotated {
        rotated_im = im.rotate_clockwise();
        &rotated_im
    } else {
        im
    };
    let (pw, ph) = page_px(px_mm);
    let k = (pw as f32 / im.w as f32).min(ph as f32 / im.h as f32);
    let (w, h) = (scaled(im.w, k), scaled(im.h, k));
    let small = im.resize(w, h);
    let fill = border_colour(&small);
    let mut page = Img { w: pw, h: ph, channels: im.channels, data: fill.repeat(pw * ph) };
    let (x0, y0) = ((pw - w) / 2, (ph - h) / 2);
    let row_len = w * im.channels;
    for y in 0..h {
        let dst = ((y0 + y) * pw + x0) * im.channels;
        page.data[dst..dst + row_len].copy_from_slice(&small.data[y * row_len..(y + 1) * row_len]);
    }
    (page, rotated)
}

/// Face box -> page-shaped crop at `px_mm` with room for hair and shoulders, and the face box in crop pixels.
pub fn crop_face(im: &Img, face: FaceBox, px_mm: f32) -> (Img, FaceBox) {
    let [x, y, w, h] = face;
    let (cx, cy) = (x + w / 2.0, y + h * 0.42);
    let crop_h = h * 1.9;
    let crop_w = crop_h * PAGE_W / PAGE_H;
    let x0 = (cx - crop_w / 2.0).max(0.0) as usize;
    let y0 = (cy - crop_h / 2.0).max(0.0) as usize;
    let x1 = ((x0 as f32 + crop_w) as usize).min(im.w);
    let y1 = ((y0 as f32 + crop_h) as usize).min(im.h);
    let (pw, ph) = page_px(px_mm);
    let out = im.crop(x0, y0, x1, y1).resize(pw, ph);
    let s = pw as f32 / (x1 - x0) as f32;
    (out, [(x - x0 as f32) * s, (y - y0 as f32) * s, w * s, h * s])
}
