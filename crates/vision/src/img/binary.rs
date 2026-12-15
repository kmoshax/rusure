//! Masks are row-major `bool` slices of a w x h image.

pub const NB8: [(isize, isize); 8] = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];
const NB4: [(isize, isize); 4] = [(-1, 0), (0, -1), (0, 1), (1, 0)];

/// Indices of the in-image neighbours of pixel `i`, in the order of `offsets` (dy, dx).
pub fn neighbours(i: usize, w: usize, h: usize, offsets: &[(isize, isize)]) -> impl Iterator<Item = usize> + '_ {
    let (y, x) = ((i / w) as isize, (i % w) as isize);
    offsets.iter().filter_map(move |&(dy, dx)| {
        let (yy, xx) = (y + dy, x + dx);
        (yy >= 0 && yy < h as isize && xx >= 0 && xx < w as isize).then(|| yy as usize * w + xx as usize)
    })
}

/// Labels (0 = off) and the pixel count per label (index 0 unused).
pub fn components(m: &[bool], w: usize, h: usize, eight: bool) -> (Vec<u32>, Vec<usize>) {
    let offsets: &[(isize, isize)] = if eight { &NB8 } else { &NB4 };
    let mut labels = vec![0u32; w * h];
    let mut sizes = vec![0usize];
    let mut stack = Vec::new();
    for seed in 0..w * h {
        if !m[seed] || labels[seed] != 0 {
            continue;
        }
        let id = sizes.len() as u32;
        let mut size = 0;
        labels[seed] = id;
        stack.push(seed);
        while let Some(p) = stack.pop() {
            size += 1;
            for q in neighbours(p, w, h, offsets) {
                if m[q] && labels[q] == 0 {
                    labels[q] = id;
                    stack.push(q);
                }
            }
        }
        sizes.push(size);
    }
    (labels, sizes)
}

/// Box erosion (k x k, k odd); outside the image counts as on, like OpenCV's default erode border.
pub fn erode(m: &[bool], w: usize, h: usize, k: usize) -> Vec<bool> {
    let r = (k / 2) as isize;
    let mut rows = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            rows[y * w + x] = (-r..=r).all(|d| {
                let xx = x as isize + d;
                xx < 0 || xx >= w as isize || m[y * w + xx as usize]
            });
        }
    }
    let mut o = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            o[y * w + x] = (-r..=r).all(|d| {
                let yy = y as isize + d;
                yy < 0 || yy >= h as isize || rows[yy as usize * w + x]
            });
        }
    }
    o
}

fn invert(m: &[bool]) -> Vec<bool> {
    m.iter().map(|v| !v).collect()
}

pub fn dilate(m: &[bool], w: usize, h: usize, k: usize) -> Vec<bool> {
    invert(&erode(&invert(m), w, h, k))
}

/// Fills enclosed holes up to `max_area` px (eyes, nostrils), which thinning would turn into loops.
pub fn fill_small_holes(m: &[bool], w: usize, h: usize, max_area: usize) -> Vec<bool> {
    let (labels, sizes) = components(&invert(m), w, h, false);
    m.iter().zip(&labels).map(|(&on, &l)| on || (l > 0 && sizes[l as usize] <= max_area)).collect()
}
