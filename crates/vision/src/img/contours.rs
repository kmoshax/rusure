use plot::Pt;
use std::collections::{HashMap, HashSet};

/// Edge midpoints in doubled pixel coordinates, so they stay integers.
type Edge = (i32, i32);

/// Closed sub-pixel outlines of a mask (marching squares at level 0.5, pixel centres on integers),
/// first point repeated at the end. The outside counts as off, so every outline closes.
pub fn contours(m: &[bool], w: usize, h: usize) -> Vec<Vec<Pt>> {
    let on = |x: isize, y: isize| x >= 0 && y >= 0 && x < w as isize && y < h as isize && m[y as usize * w + x as usize];
    let mut next: HashMap<Edge, Edge> = HashMap::new();
    for y in -1..h as isize {
        for x in -1..w as isize {
            let corners = (on(x, y) as u8) << 3 | (on(x + 1, y) as u8) << 2 | (on(x + 1, y + 1) as u8) << 1 | on(x, y + 1) as u8;
            let (x2, y2) = (2 * x as i32, 2 * y as i32);
            let top = (x2 + 1, y2);
            let right = (x2 + 2, y2 + 1);
            let bottom = (x2 + 1, y2 + 2);
            let left = (x2, y2 + 1);
            let mut link = |from: Edge, to: Edge| {
                next.insert(from, to);
            };
            // corners bits: top-left, top-right, bottom-right, bottom-left; segments keep "on" to their left
            match corners {
                0b0000 | 0b1111 => {}
                0b1000 => link(top, left),
                0b0100 => link(right, top),
                0b0010 => link(bottom, right),
                0b0001 => link(left, bottom),
                0b1100 => link(right, left),
                0b0110 => link(bottom, top),
                0b0011 => link(left, right),
                0b1001 => link(top, bottom),
                0b1110 => link(bottom, left),
                0b1101 => link(right, bottom),
                0b1011 => link(top, right),
                0b0111 => link(left, top),
                0b1010 => {
                    link(top, left);
                    link(bottom, right);
                }
                0b0101 => {
                    link(right, top);
                    link(left, bottom);
                }
                _ => unreachable!(),
            }
        }
    }
    let mut starts: Vec<Edge> = next.keys().copied().collect();
    starts.sort();
    let mut used = HashSet::new();
    let mut out = Vec::new();
    for start in starts {
        if used.contains(&start) {
            continue;
        }
        let mut outline = Vec::new();
        let mut cur = start;
        while used.insert(cur) {
            outline.push(Pt::new(cur.0 as f32 / 2.0, cur.1 as f32 / 2.0));
            match next.get(&cur) {
                Some(&n) => cur = n,
                None => break,
            }
        }
        if outline.len() > 2 {
            outline.push(outline[0]);
            out.push(outline);
        }
    }
    out
}
