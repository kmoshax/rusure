/// Exact Euclidean distance (px) from every on pixel to the nearest off pixel (Felzenszwalb-Huttenlocher).
pub fn distance(m: &[bool], w: usize, h: usize) -> Vec<f32> {
    let unreachable = ((w + h) * (w + h)) as f64;
    let mut sq = vec![unreachable; w * h];
    for x in 0..w {
        let mut d = f64::INFINITY;
        for y in 0..h {
            d = if m[y * w + x] { d + 1.0 } else { 0.0 };
            sq[y * w + x] = d;
        }
        let mut d = f64::INFINITY;
        for y in (0..h).rev() {
            d = if m[y * w + x] { d + 1.0 } else { 0.0 };
            let v = sq[y * w + x].min(d);
            sq[y * w + x] = if v.is_finite() { v * v } else { unreachable };
        }
    }
    let mut row = vec![0f64; w];
    for y in 0..h {
        row.copy_from_slice(&sq[y * w..(y + 1) * w]);
        lower_envelope(&row, &mut sq[y * w..(y + 1) * w]);
    }
    sq.into_iter().map(|v| v.sqrt() as f32).collect()
}

/// 1-D squared distance transform: lower envelope of the parabolas rooted at `f`.
fn lower_envelope(f: &[f64], out: &mut [f64]) {
    let n = f.len();
    let (mut v, mut z) = (vec![0usize; n], vec![0f64; n + 1]);
    let intersection = |q: usize, p: usize| ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * (q as f64 - p as f64));
    let mut k = 0usize;
    z[0] = f64::NEG_INFINITY;
    z[1] = f64::INFINITY;
    for q in 1..n {
        let mut s = intersection(q, v[k]);
        while s <= z[k] {
            k -= 1;
            s = intersection(q, v[k]);
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = f64::INFINITY;
    }
    k = 0;
    for (q, o) in out.iter_mut().enumerate() {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let p = v[k];
        *o = (q as f64 - p as f64).powi(2) + f[p];
    }
}
