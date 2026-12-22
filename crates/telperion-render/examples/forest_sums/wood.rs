//! A tree's wood written out for another renderer: points along its
//! branches, in groups that are drawn or dropped together.
use super::export::{three, woven, Group};
use telperion_core::{
    math::Vec3,
    mesh::TreeMesh,
    surface::{CurvePoint, CurveRun as Run},
};

/// Points in one group. Twigs have four on the mean, so neighbours of like
/// thickness share a group.
const GROUP: usize = 64;

/// The points in twelve bytes each: place over the tree's own box, radius as
/// a half float whose sign ends a run, the way the bark's seam faces, and
/// metres along the wood.
pub struct Wood {
    pub points: Vec<[u32; 3]>,
    pub groups: Vec<Group>,
    pub low: Vec3,
    pub size: Vec3,
    pub along: f64,
}

fn half(v: f32) -> u32 {
    let bits = v.to_bits();
    let power = ((bits >> 23) & 255) as i32 - 112;
    let part = (bits >> 13) & 1023;
    let round = (bits >> 12) & 1;
    if power <= 0 {
        return ((v * 16_777_216.0) + 0.5) as u32;
    }
    ((power as u32) << 10 | part) + round
}

fn share(v: f64, of: f64) -> u32 {
    (v / of.max(1e-9) * 65535.0).round().clamp(0.0, 65535.0) as u32
}

/// A direction folded onto a square, a byte an axis.
fn folded(n: Vec3) -> u32 {
    let whole = n.x.abs() + n.y.abs() + n.z.abs();
    let (mut a, mut b) = (n.x / whole, n.y / whole);
    if n.z < 0.0 {
        let sign = |v: f64| if v >= 0.0 { 1.0 } else { -1.0 };
        (a, b) = ((1.0 - b.abs()) * sign(a), (1.0 - a.abs()) * sign(b));
    }
    let byte = |v: f64| ((v * 0.5 + 0.5) * 255.0).round() as u32;
    byte(a) | byte(b) << 8
}

impl Wood {
    fn empty(points: &[CurvePoint]) -> Self {
        let each = |f: fn(f64, f64) -> f64, from: f64| {
            points.iter().fold(Vec3::new(from, from, from), |a, p| {
                Vec3::new(f(a.x, p.centre.x), f(a.y, p.centre.y), f(a.z, p.centre.z))
            })
        };
        let low = each(f64::min, f64::MAX);
        Self {
            points: Vec::with_capacity(points.len()),
            groups: Vec::new(),
            low,
            size: each(f64::max, f64::MIN) - low,
            along: points.iter().map(|p| p.along).fold(1e-6, f64::max),
        }
    }

    fn put(&mut self, run: &[CurvePoint]) {
        for (i, p) in run.iter().enumerate() {
            let at = p.centre - self.low;
            let last = u32::from(i + 1 == run.len()) << 15;
            self.points.push([
                share(at.x, self.size.x) | share(at.y, self.size.y) << 16,
                share(at.z, self.size.z) | (half(p.radius as f32) | last) << 16,
                folded(p.normal) | share(p.along, self.along) << 16,
            ]);
        }
    }

    /// Whole runs as one group: a stretch between two of them has no length.
    fn group(&mut self, runs: &[&[CurvePoint]], tree: u32) {
        let all = || runs.iter().flat_map(|r| r.iter());
        let count = all().count();
        let centre = all().fold(Vec3::ZERO, |a, p| a + p.centre) / count as f64;
        let reach = all()
            .map(|p| (p.centre - centre).length() + p.radius)
            .fold(0.0, f64::max);
        self.groups.push(Group {
            centre: three(centre),
            reach: reach as f32,
            first: self.points.len() as u32,
            count: count as u32 - 1,
            tree,
            largest: all().map(|p| p.radius).fold(0.0, f64::max) as f32,
        });
        runs.iter().for_each(|r| self.put(r));
    }
}

pub fn of(mesh: &TreeMesh, tree: u32) -> Wood {
    let c = &mesh.curve;
    let points = |r: &Run| &c.points[r.first as usize..(r.first + r.count) as usize];
    let mut out = Wood::empty(&c.points);
    let (short, long): (Vec<&Run>, Vec<&Run>) =
        (c.runs.iter()).partition(|r| r.count as usize <= GROUP);
    for run in long {
        let moved = out.points.len() as u32;
        out.put(points(run));
        let own = |first: u32| (run.first..run.first + run.count - 1).contains(&first);
        out.groups
            .extend(c.clusters.iter().filter(|k| own(k.first)).map(|k| Group {
                centre: three(k.centre),
                reach: k.reach as f32,
                first: k.first - run.first + moved,
                count: k.count - 1,
                tree,
                largest: k.largest_radius as f32,
            }));
    }
    // Thick with thick and thin with thin, each in the order of its place.
    let mut order: Vec<(i32, u32, &[CurvePoint])> = (short.into_iter())
        .map(|r| {
            let own = points(r);
            let radius = own.iter().map(|p| p.radius).fold(1e-6, f64::max);
            let at = own[own.len() / 2].centre - out.low;
            let part = |v: f64, of: f64| (v / of.max(1e-9)).clamp(0.0, 1.0) as f32;
            let place = [
                part(at.x, out.size.x),
                part(at.y, out.size.y),
                part(at.z, out.size.z),
            ];
            (-radius.log2().floor() as i32, woven(place), own)
        })
        .collect();
    order.sort_by_key(|&(thin, place, _)| (thin, place));
    let mut open: Vec<&[CurvePoint]> = Vec::new();
    let mut thin = i32::MIN;
    for (own_thin, _, run) in order {
        let held: usize = open.iter().map(|r| r.len()).sum();
        if !open.is_empty() && (own_thin != thin || held + run.len() > GROUP) {
            out.group(&open, tree);
            open.clear();
        }
        thin = own_thin;
        open.push(run);
    }
    if !open.is_empty() {
        out.group(&open, tree);
    }
    out
}
