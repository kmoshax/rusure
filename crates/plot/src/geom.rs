use alloc::vec::Vec;
use core::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

pub type Stroke = Vec<Pt>;

const DEGENERATE_LENGTH: f32 = 1e-9;

impl Pt {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn dot(self, o: Pt) -> f32 {
        self.x * o.x + self.y * o.y
    }
    pub fn len(self) -> f32 {
        libm::sqrtf(self.dot(self))
    }
    pub fn dist(self, o: Pt) -> f32 {
        (self - o).len()
    }
    pub fn norm(self) -> Pt {
        let l = self.len();
        if l > DEGENERATE_LENGTH { self * (1.0 / l) } else { Pt::default() }
    }
    pub fn lerp(self, o: Pt, t: f32) -> Pt {
        self + (o - self) * t
    }
}

impl Add for Pt {
    type Output = Pt;
    fn add(self, o: Pt) -> Pt {
        Pt::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Pt {
    type Output = Pt;
    fn sub(self, o: Pt) -> Pt {
        Pt::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Pt {
    type Output = Pt;
    fn mul(self, k: f32) -> Pt {
        Pt::new(self.x * k, self.y * k)
    }
}

pub fn length(s: &[Pt]) -> f32 {
    s.windows(2).map(|w| w[0].dist(w[1])).sum()
}

/// Ramer-Douglas-Peucker on an open polyline.
pub fn simplify(s: &[Pt], tolerance: f32) -> Stroke {
    if s.len() < 3 {
        return s.to_vec();
    }
    let mut keep = alloc::vec![false; s.len()];
    keep[0] = true;
    keep[s.len() - 1] = true;
    let mut spans = alloc::vec![(0usize, s.len() - 1)];
    while let Some((a, b)) = spans.pop() {
        let (start, chord) = (s[a], s[b] - s[a]);
        let chord_len = chord.len();
        let (mut worst, mut worst_i) = (0.0f32, 0usize);
        for (i, &p) in s.iter().enumerate().take(b).skip(a + 1) {
            let deviation = if chord_len < DEGENERATE_LENGTH {
                p.dist(start)
            } else {
                libm::fabsf(chord.x * (p.y - start.y) - chord.y * (p.x - start.x)) / chord_len
            };
            if deviation > worst {
                worst = deviation;
                worst_i = i;
            }
        }
        if worst > tolerance {
            keep[worst_i] = true;
            spans.push((a, worst_i));
            spans.push((worst_i, b));
        }
    }
    s.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| *p).collect()
}
