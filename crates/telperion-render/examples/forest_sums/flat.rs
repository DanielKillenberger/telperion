//! The coarsest shape of a leaf, for when it is a pixel or two long: each
//! blade as two triangles between its own base, tip and widest places. The
//! wide places face as their half of the blade does, the others as all of it.
use std::collections::{BTreeMap, HashMap};
use telperion_core::{foliage::Element, math::Vec3};

/// More blades than this in one element are a spray, which has coarse levels
/// of its own.
const MOST_BLADES: usize = 12;

/// Stalks and other pieces of less than this share of the area are left out;
/// the leaf is enlarged for what it lacks.
const LEAST_SHARE: f64 = 0.04;

pub struct Flat {
    /// Four corners a blade: place and normal.
    pub corners: Vec<(Vec3, Vec3)>,
    pub indices: Vec<u32>,
    pub area: f64,
    /// How far the blade's own corners stand off it at the most.
    pub deviation: f64,
}

fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

/// The element's triangles, blade by blade: those that share corners.
fn blades(e: &Element, indices: &[u32]) -> Vec<Vec<[usize; 3]>> {
    // Corners at one place are one corner, whatever else they carry.
    let mut at: HashMap<[i64; 3], usize> = HashMap::new();
    let mut of: Vec<usize> = (e.positions.iter().enumerate())
        .map(|(i, p)| {
            let place = [p.x, p.y, p.z].map(|v| (v * 1e5).round() as i64);
            *at.entry(place).or_insert(i)
        })
        .collect();
    for t in indices.chunks_exact(3) {
        let a = root(&mut of, t[0] as usize);
        for &i in &t[1..] {
            let b = root(&mut of, i as usize);
            of[b] = a;
        }
    }
    let mut out: BTreeMap<usize, Vec<[usize; 3]>> = BTreeMap::new();
    for t in indices.chunks_exact(3) {
        let own = [t[0], t[1], t[2]].map(|i| i as usize);
        out.entry(root(&mut of, own[0])).or_default().push(own);
    }
    out.into_values().collect()
}

fn furthest(points: &[Vec3], from: Vec3) -> Vec3 {
    let away = |p: &Vec3| (*p - from).length();
    *points
        .iter()
        .max_by(|a, b| away(a).total_cmp(&away(b)))
        .expect("a blade has corners")
}

fn cross(e: &Element, t: &[usize; 3]) -> Vec3 {
    let [p, q, r] = t.map(|i| e.positions[i]);
    (q - p).cross(r - p)
}

impl Flat {
    fn put(&mut self, e: &Element, blade: &[[usize; 3]]) {
        let points: Vec<Vec3> = blade.iter().flatten().map(|&i| e.positions[i]).collect();
        let middle = points.iter().fold(Vec3::ZERO, |a, &p| a + p) / points.len() as f64;
        let tip = furthest(&points, middle);
        let base = furthest(&points, tip);
        let normal = blade.iter().fold(Vec3::ZERO, |a, t| a + cross(e, t));
        let across = normal.cross(tip - base).normalized();
        let aside = |p: Vec3| (p - base).dot(across);
        let first = self.corners.len() as u32;
        self.corners.push((base, normal.normalized()));
        self.corners.push((tip, normal.normalized()));
        for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
            let wide = *points
                .iter()
                .max_by(|a, b| (aside(**a) * sign).total_cmp(&(aside(**b) * sign)))
                .expect("a blade has corners");
            let half = (blade.iter())
                .filter(|t| t.iter().map(|&i| aside(e.positions[i])).sum::<f64>() * sign > 0.0)
                .fold(Vec3::ZERO, |a, t| a + cross(e, t));
            let facing = if half.length() > 0.0 { half } else { normal };
            self.corners.push((wide, facing.normalized()));
            // Wound as the blade is, so that its front stays its front.
            let third = first + 2 + side as u32;
            let turned = (tip - base).cross(wide - base);
            self.indices.extend(if turned.dot(normal) > 0.0 {
                [first, first + 1, third]
            } else {
                [first, third, first + 1]
            });
            self.area += turned.length() * 0.5;
            let plane = turned.normalized();
            for &p in points.iter().filter(|p| aside(**p) * sign >= 0.0) {
                self.deviation = self.deviation.max((p - base).dot(plane).abs());
            }
        }
    }
}

/// `None` where the element is a spray of many pieces.
pub fn of(e: &Element, indices: &[u32]) -> Option<Flat> {
    let blades = blades(e, indices);
    if blades.len() > MOST_BLADES {
        return None;
    }
    let area = |b: &Vec<[usize; 3]>| b.iter().map(|t| cross(e, t).length()).sum::<f64>();
    let whole: f64 = blades.iter().map(area).sum();
    let mut out = Flat {
        corners: Vec::new(),
        indices: Vec::new(),
        area: 0.0,
        deviation: 0.0,
    };
    for blade in blades.iter().filter(|b| area(b) > LEAST_SHARE * whole) {
        out.put(e, blade);
    }
    Some(out)
}
