//! Photos: the line-art model draws the picture, then its ink is cleaned up into pen strokes.
//! Portrait (a face was found) works on a face crop with a person mask; picture uses the whole frame.

use super::person_mask::person_mask;
use super::Traced;
use crate::img::{components, contours, erode, fill_small_holes, gauss, prune_spurs, skeletonize, trace, Img};
use crate::models::Models;
use crate::page::{crop_face, fit_page, FaceBox};
use crate::strokes::{drop_border, merge_aligned, to_mm};
use plot::geom::length;
use plot::{Pt, Stroke};
use tract_onnx::prelude::TractResult;

#[derive(Clone, Copy, Debug)]
pub struct PhotoCfg {
    pub model_px_mm: f32,
    pub work_px_mm: f32,
    pub merge_mm: f32,
    pub merge_deg: f32,
    pub strong_face: f32,
    pub strong_hair: f32,
    pub strong_clothes: f32,
    pub weak: f32,
    pub weak_clothes: f32,
    pub min_face_mm: f32,
    pub min_picture_mm: f32,
    pub min_hair_mm: f32,
    pub min_clothes_mm: f32,
    pub hole_mm: f32,
    pub spur_mm: f32,
    pub smooth: usize,
    pub silhouette_smooth: usize,
    pub tolerance_mm: f32,
}

impl Default for PhotoCfg {
    fn default() -> Self {
        Self {
            model_px_mm: 3.0, work_px_mm: 8.0, merge_mm: 1.2, merge_deg: 40.0,
            strong_face: 0.45, strong_hair: 0.62, strong_clothes: 0.75, weak: 0.15, weak_clothes: 0.35,
            min_face_mm: 1.5, min_picture_mm: 2.0, min_hair_mm: 4.5, min_clothes_mm: 6.0, hole_mm: 1.0, spur_mm: 0.8,
            smooth: 11, silhouette_smooth: 13, tolerance_mm: 0.12,
        }
    }
}

const INK_BLUR_PX: f32 = 0.8;
const SILHOUETTE_INSET_PX: usize = 11;
const CLOTHES_MAX_FACE_WEIGHT: f32 = 0.3;
const MIN_CHAIN_POINTS: usize = 3;
const BORDER_MARGIN_MM: f32 = 2.5;
const BORDER_SHARE: f32 = 0.6;

/// Where on the picture a line lies; each region has its own ink thresholds and minimum length.
struct Regions {
    /// 1 inside the (soft) face ellipse, 0 outside
    face: Img,
    clothes: Vec<bool>,
}

impl Regions {
    fn everywhere_face(w: usize, h: usize) -> Self {
        Self { face: Img::new(w, h, 1, 1.0), clothes: vec![false; w * h] }
    }

    fn around(face_box: FaceBox, w: usize, h: usize) -> Self {
        let face = face_weight(w, h, face_box);
        let [_, fy, _, fh] = face_box;
        let mut clothes = vec![false; w * h];
        for y in ((fy + fh * 1.05).max(0.0) as usize)..h {
            for x in 0..w {
                clothes[y * w + x] = face.data[y * w + x] < CLOTHES_MAX_FACE_WEIGHT;
            }
        }
        Self { face, clothes }
    }
}

fn face_weight(w: usize, h: usize, face_box: FaceBox) -> Img {
    let [fx, fy, fw, fh] = face_box;
    let (cx, cy, ax, ay) = (fx + fw / 2.0, fy + fh * 0.55, fw * 0.55, fh * 0.7);
    let mut m = Img::new(w, h, 1, 0.0);
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = ((x as f32 - cx) / ax, (y as f32 - cy) / ay);
            if dx * dx + dy * dy <= 1.0 {
                m.data[y * w + x] = 1.0;
            }
        }
    }
    gauss(&m, fw * 0.08)
}

/// Hysteresis threshold: dark-enough blobs are kept when some pixel in them is strongly dark.
fn line_pixels(ink: &Img, regions: &Regions, cfg: &PhotoCfg) -> Vec<bool> {
    let (w, h) = (ink.w, ink.h);
    let (face, clothes) = (&regions.face.data, &regions.clothes);
    let dark: Vec<f32> = gauss(ink, INK_BLUR_PX).data.iter().map(|v| 1.0 - v).collect();
    let strong = |i: usize| if clothes[i] { cfg.strong_clothes } else { cfg.strong_face * face[i] + cfg.strong_hair * (1.0 - face[i]) };
    let weak_on: Vec<bool> = (0..w * h).map(|i| dark[i] > if clothes[i] { cfg.weak_clothes } else { cfg.weak }).collect();
    let (labels, sizes) = components(&weak_on, w, h, true);
    let mut keep = vec![false; sizes.len()];
    for i in 0..w * h {
        if weak_on[i] && dark[i] > strong(i) {
            keep[labels[i] as usize] = true;
        }
    }
    (0..w * h).map(|i| labels[i] > 0 && keep[labels[i] as usize]).collect()
}

fn line_strokes(lines: &[bool], w: usize, h: usize, regions: &Regions, min_face_mm: f32, cfg: &PhotoCfg) -> Vec<Stroke> {
    let px = cfg.work_px_mm;
    let lines = fill_small_holes(lines, w, h, ((cfg.hole_mm * px).powi(2)) as usize);
    let skeleton = prune_spurs(&skeletonize(&lines, w, h), w, h, (cfg.spur_mm * px) as usize);
    let min_len = |p: Pt| {
        let i = (p.y as usize).min(h - 1) * w + (p.x as usize).min(w - 1);
        if regions.face.data[i] > 0.5 {
            min_face_mm
        } else if regions.clothes[i] {
            cfg.min_clothes_mm
        } else {
            cfg.min_hair_mm
        }
    };
    trace(&skeleton, w, h)
        .into_iter()
        .filter(|chain| chain.len() >= MIN_CHAIN_POINTS)
        .filter_map(|chain| {
            let s = to_mm(&chain, px, cfg.smooth, cfg.tolerance_mm);
            (length(&s) >= min_len(chain[chain.len() / 2])).then_some(s)
        })
        .collect()
}

/// The person's outline: the mask's biggest contour, without the parts along the image border.
fn silhouette(mask: &[bool], w: usize, h: usize, cfg: &PhotoCfg) -> Vec<Stroke> {
    let Some(outline) = contours(mask, w, h).into_iter().max_by_key(|c| c.len()) else { return Vec::new() };
    let inside = |p: &Pt| p.x > 2.0 && p.x < w as f32 - 3.0 && p.y > 2.0 && p.y < h as f32 - 3.0;
    outline
        .split(|p| !inside(p))
        .filter(|part| !part.is_empty())
        .map(|part| to_mm(part, cfg.work_px_mm, cfg.silhouette_smooth, cfg.tolerance_mm))
        .filter(|s| s.len() > 1)
        .collect()
}

/// Model ink for `model_in`, brought to the working size.
fn ink_at(models: &Models, model_in: &Img, w: usize, h: usize) -> TractResult<Img> {
    Ok(models.line_art(model_in)?.resize(w, h).map(|v| v.clamp(0.0, 1.0)))
}

pub fn portrait(models: &Models, im: &Img, face: FaceBox, cfg: &PhotoCfg) -> TractResult<Traced> {
    let (model_in, _) = crop_face(im, face, cfg.model_px_mm);
    let (crop, face) = crop_face(im, face, cfg.work_px_mm);
    let (w, h) = (crop.w, crop.h);
    let ink = ink_at(models, &model_in, w, h)?;
    let mask = person_mask(&crop, face);
    let regions = Regions::around(face, w, h);
    let inside = erode(&mask, w, h, SILHOUETTE_INSET_PX);
    let lines: Vec<bool> = line_pixels(&ink, &regions, cfg).iter().zip(&inside).map(|(&l, &i)| l && i).collect();
    let mut strokes = line_strokes(&lines, w, h, &regions, cfg.min_face_mm, cfg);
    strokes.extend(silhouette(&mask, w, h, cfg));
    let strokes = merge_aligned(drop_border(strokes, BORDER_MARGIN_MM, BORDER_SHARE), cfg.merge_mm, cfg.merge_deg);
    Ok(Traced { strokes, preview: crop.gray(), rotated: false })
}

pub fn picture(models: &Models, im: &Img, cfg: &PhotoCfg) -> TractResult<Traced> {
    let (model_in, rotated) = fit_page(im, cfg.model_px_mm);
    let (page, _) = fit_page(im, cfg.work_px_mm);
    let (w, h) = (page.w, page.h);
    let ink = ink_at(models, &model_in, w, h)?;
    let regions = Regions::everywhere_face(w, h);
    let lines = line_pixels(&ink, &regions, cfg);
    let strokes = merge_aligned(line_strokes(&lines, w, h, &regions, cfg.min_picture_mm, cfg), cfg.merge_mm, cfg.merge_deg);
    Ok(Traced { strokes, preview: page.gray(), rotated })
}
