use super::binary::{neighbours, NB8};
use plot::Pt;

/// Zhang-Suen thinning (what skimage.morphology.skeletonize does in 2-D).
pub fn skeletonize(m: &[bool], w: usize, h: usize) -> Vec<bool> {
    let mut s: Vec<u8> = m.iter().map(|&v| v as u8).collect();
    let get = |s: &[u8], x: isize, y: isize| -> u8 {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize { 0 } else { s[y as usize * w + x as usize] }
    };
    let mut deletions = Vec::new();
    loop {
        let mut changed = false;
        for sub_iteration in 0..2 {
            deletions.clear();
            for y in 0..h as isize {
                for x in 0..w as isize {
                    if s[y as usize * w + x as usize] == 0 {
                        continue;
                    }
                    // p2..p9 clockwise from north
                    let p = [get(&s, x, y - 1), get(&s, x + 1, y - 1), get(&s, x + 1, y), get(&s, x + 1, y + 1),
                             get(&s, x, y + 1), get(&s, x - 1, y + 1), get(&s, x - 1, y), get(&s, x - 1, y - 1)];
                    let on: u8 = p.iter().sum();
                    if !(2..=6).contains(&on) {
                        continue;
                    }
                    let transitions = (0..8).filter(|&i| p[i] == 0 && p[(i + 1) % 8] == 1).count();
                    if transitions != 1 {
                        continue;
                    }
                    let deletable = if sub_iteration == 0 {
                        p[0] * p[2] * p[4] == 0 && p[2] * p[4] * p[6] == 0
                    } else {
                        p[0] * p[2] * p[6] == 0 && p[0] * p[4] * p[6] == 0
                    };
                    if deletable {
                        deletions.push(y as usize * w + x as usize);
                    }
                }
            }
            for &i in &deletions {
                s[i] = 0;
            }
            changed |= !deletions.is_empty();
        }
        if !changed {
            break;
        }
    }
    s.into_iter().map(|v| v == 1).collect()
}

fn degree(m: &[bool], w: usize, h: usize, i: usize) -> usize {
    neighbours(i, w, h, &NB8).filter(|&q| m[q]).count()
}

fn line_ends(m: &[bool], w: usize, h: usize) -> Vec<usize> {
    (0..w * h).filter(|&i| m[i] && degree(m, w, h, i) <= 1).collect()
}

/// Removes side branches shorter than k px: peel the ends k times, then let the surviving ends grow back
/// k steps along the original skeleton so real lines keep their length.
pub fn prune_spurs(sk: &[bool], w: usize, h: usize, k: usize) -> Vec<bool> {
    let mut cur = sk.to_vec();
    for _ in 0..k {
        let ends = line_ends(&cur, w, h);
        if ends.is_empty() {
            break;
        }
        for i in ends {
            cur[i] = false;
        }
    }
    for _ in 0..k {
        let regrown: Vec<usize> = line_ends(&cur, w, h)
            .into_iter()
            .flat_map(|i| neighbours(i, w, h, &NB8))
            .filter(|&q| sk[q] && !cur[q])
            .collect();
        if regrown.is_empty() {
            break;
        }
        for q in regrown {
            cur[q] = true;
        }
    }
    cur
}

/// 1-px skeleton -> pixel chains, started from line ends first, then in row-major order.
pub fn trace(sk: &[bool], w: usize, h: usize) -> Vec<Vec<Pt>> {
    let mut seen = vec![false; w * h];
    let mut starts: Vec<usize> = (0..w * h).filter(|&i| sk[i]).collect();
    starts.sort_by_key(|&i| degree(sk, w, h, i) != 1);
    let mut lines = Vec::new();
    for start in starts {
        if seen[start] {
            continue;
        }
        let mut chain = vec![start];
        seen[start] = true;
        let mut cur = start;
        while let Some(q) = neighbours(cur, w, h, &NB8).find(|&q| sk[q] && !seen[q]) {
            seen[q] = true;
            chain.push(q);
            cur = q;
        }
        lines.push(chain.into_iter().map(|i| Pt::new((i % w) as f32, (i / w) as f32)).collect());
    }
    lines
}
