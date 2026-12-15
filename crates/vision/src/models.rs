//! Neural nets run with tract (pure Rust, so the same code runs on the PC and in the browser).

use crate::img::{scaled, Img};
use crate::page::FaceBox;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tract_onnx::prelude::*;

type Plan = Arc<TypedSimplePlan>;

/// YuNet takes a fixed 640 x 640 BGR 0..255 input.
const YUNET_SIZE: usize = 640;
const YUNET_STRIDES: [usize; 3] = [8, 16, 32];
/// The line-art generator works on sizes that are multiples of 4.
const LINE_ART_MULTIPLE: usize = 4;

pub struct Models {
    yunet: Plan,
    line_art_source: InferenceModel,
    line_art_by_size: Mutex<HashMap<(usize, usize), Plan>>,
}

impl Models {
    /// `yunet_onnx`: YuNet face detector. `line_onnx`: Informative Drawings line-art generator.
    pub fn load(yunet_onnx: &[u8], line_onnx: &[u8]) -> TractResult<Self> {
        let yunet = tract_onnx::onnx().model_for_read(&mut &yunet_onnx[..])?.into_optimized()?.into_runnable()?;
        let line_art_source = tract_onnx::onnx().model_for_read(&mut &line_onnx[..])?;
        Ok(Self { yunet, line_art_source, line_art_by_size: Mutex::new(HashMap::new()) })
    }

    /// Biggest face scoring at least `min_score`, shrunk to the framing the crop was tuned on.
    pub fn face(&self, im: &Img, min_score: f32) -> TractResult<Option<FaceBox>> {
        let k = YUNET_SIZE as f32 / im.w.max(im.h) as f32;
        let (w, h) = (scaled(im.w, k), scaled(im.h, k));
        let small = im.resize(w, h);
        let mut input = tract_ndarray::Array4::<f32>::zeros((1, 3, YUNET_SIZE, YUNET_SIZE));
        for y in 0..h {
            for x in 0..w {
                for c in 0..3 {
                    input[[0, c, y, x]] = small.at(x, y, 2 - c);
                }
            }
        }
        let out = self.yunet.run(tvec!(Tensor::from(input).into()))?;
        // outputs: cls_8,16,32, obj_8,16,32, bbox_8,16,32, kps_8,16,32
        let mut biggest: Option<FaceBox> = None;
        for (si, stride) in YUNET_STRIDES.into_iter().enumerate() {
            let cls = out[si].to_plain_array_view::<f32>()?;
            let obj = out[3 + si].to_plain_array_view::<f32>()?;
            let bbox = out[6 + si].to_plain_array_view::<f32>()?;
            let cols = YUNET_SIZE / stride;
            for i in 0..cls.shape()[1] {
                let score = (cls[[0, i, 0]].clamp(0.0, 1.0) * obj[[0, i, 0]].clamp(0.0, 1.0)).sqrt();
                if score < min_score {
                    continue;
                }
                let (row, col, s) = ((i / cols) as f32, (i % cols) as f32, stride as f32);
                let cx = (col + bbox[[0, i, 0]]) * s;
                let cy = (row + bbox[[0, i, 1]]) * s;
                let bw = bbox[[0, i, 2]].exp() * s;
                let bh = bbox[[0, i, 3]].exp() * s;
                let b = [(cx - bw / 2.0) / k, (cy - bh / 2.0) / k, bw / k, bh / k];
                if biggest.is_none_or(|p| b[2] * b[3] > p[2] * p[3]) {
                    biggest = Some(b);
                }
            }
        }
        Ok(biggest.map(|[x, y, w, h]| [x + 0.04 * w, y + 0.02 * h, w * 0.92, h * 0.88]))
    }

    /// RGB image -> ink 0..1 (1 = paper, 0 = line) at the same size.
    pub fn line_art(&self, im: &Img) -> TractResult<Img> {
        let (w, h) = (im.w, im.h);
        let (pw, ph) = (w.div_ceil(LINE_ART_MULTIPLE) * LINE_ART_MULTIPLE, h.div_ceil(LINE_ART_MULTIPLE) * LINE_ART_MULTIPLE);
        let mut cache = self.line_art_by_size.lock().unwrap();
        if !cache.contains_key(&(pw, ph)) {
            let plan = self.line_art_source.clone().with_input_fact(0, f32::fact([1, 3, ph, pw]).into())?.into_optimized()?.into_runnable()?;
            cache.insert((pw, ph), plan);
        }
        let plan = &cache[&(pw, ph)];
        let mut input = tract_ndarray::Array4::<f32>::zeros((1, 3, ph, pw));
        for y in 0..ph {
            for x in 0..pw {
                for c in 0..3 {
                    input[[0, c, y, x]] = im.at(x.min(w - 1), y.min(h - 1), c) / 255.0;
                }
            }
        }
        let out = plan.run(tvec!(Tensor::from(input).into()))?;
        let o = out[0].to_plain_array_view::<f32>()?;
        let (oh, ow) = (o.shape()[2], o.shape()[3]);
        let mut ink = Img::new(w, h, 1, 1.0);
        for y in 0..h.min(oh) {
            for x in 0..w.min(ow) {
                ink.data[y * w + x] = o[[0, 0, y, x]].clamp(0.0, 1.0);
            }
        }
        Ok(ink)
    }
}
