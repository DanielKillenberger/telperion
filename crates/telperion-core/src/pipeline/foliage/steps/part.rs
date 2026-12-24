//! One needle, scale or leaflet of an element, and the blades drawn for it.
use super::{distance_to_triangle, Element, Transcendental, Vec3};

/// One connected piece of the finest level.
pub(super) struct Part {
    /// Its triangles, over the element's own vertices.
    pub triangles: Vec<[u32; 3]>,
    /// The surface coordinates of its base, its two edges and its tip; the
    /// ends stand on the midline.
    along: [f32; 2],
    across: [f32; 2],
    base: Vec3,
    tip: Vec3,
    /// Unit direction across.
    pub side: Vec3,
    /// Half the part's own width.
    half: f64,
    /// How far its midline stands off the chord from base to tip at each of
    /// `ROWS`.
    bend: [Vec3; 3],
    /// Whether it is a shaft with no face of its own.
    round: bool,
    /// The sheet that hides, over all directions, as much as the part.
    pub sheet: f64,
    /// As much of that as is seen past the other parts.
    pub seen: f64,
}

/// What is drawn for a part: its base, an edge pair a row, and its tip, with
/// their surface coordinates.
pub(super) struct Blade {
    pub points: Vec<Vec3>,
    pub coords: Vec<[f32; 2]>,
}

/// The triangles over the corners of a blade of so many rows.
pub(super) fn strip(rows: u32) -> Vec<[u32; 3]> {
    let tip = 1 + 2 * rows;
    let mut out = vec![[0, 2, 1]];
    for l in (1..tip - 2).step_by(2) {
        out.extend([[l, l + 1, l + 3], [l, l + 3, l + 2]]);
    }
    out.push([tip - 2, tip - 1, tip]);
    out
}

/// How far up a plain blade its edges may stand.
const ROWS: [f64; 3] = [0.25, 0.5, 0.75];

/// How a plain blade is cut.
pub(super) struct Cut {
    /// Which of `ROWS` its edges stand at.
    rows: &'static [usize],
    /// The sheet of one a metre long and a metre from midline to edge.
    fill: f64,
    /// How often each is turned to what the others leave open; at none it
    /// lies as its part does.
    pub turns: usize,
}
/// Six corners, whose widest stretch is half the blade.
pub(super) const BLADE: Cut = Cut {
    rows: &[0, 2],
    fill: 1.5,
    turns: 0,
};
/// Four corners, widest in the middle. The coarsest steps are cut so, and of
/// few blades the last cannot make up for how the first were turned.
pub(super) const SPINDLE: Cut = Cut {
    rows: &[1],
    fill: 1.,
    turns: 4,
};
/// A blade's half width against its length, at most.
const STOUT: f64 = 0.6;
/// How many times its width a blade is long that shows its width as a line
/// does. A scale widened by half a pixel on either side looks as it did; a
/// pine needle is visibly broad (krummholz and Scots pine, by eye).
const LONG: f64 = 7.;
/// How far each shaft's blade is turned past the one before it: a circle's
/// share by the root of two. Needles stand round their twig by the golden
/// angle, and blades turned by that too all lay flat to the same side.
const TURN: f64 = (std::f64::consts::SQRT_2 - 1.) * std::f64::consts::TAU;
/// The rows of a blade that follows its part's own outline.
const TRACED: u32 = 5;

impl Part {
    /// The direction of a shaft, whose blade may lie any way round it.
    pub fn shaft(&self) -> Option<Vec3> {
        let along = || (self.tip - self.base).normalized();
        self.round.then(along)
    }

    /// The part as a blade of `sheet` square metres whose edges lie along
    /// `side`. One stouter than a leaf grows along its axis too.
    pub fn plain(&self, sheet: f64, side: Vec3, cut: &Cut) -> Blade {
        let along = self.tip - self.base;
        let length = along.length();
        let longer = (sheet / (cut.fill * STOUT * length * length))
            .sqrt()
            .max(1.);
        let across = side * (sheet / (cut.fill * length * longer));
        let base = self.base - along * (0.5 * (longer - 1.));
        let tip = base + along * longer;
        let row = |k: usize| {
            let middle = base.lerp(tip, ROWS[k]) + self.bend[k];
            (ROWS[k], [middle - across, middle + across])
        };
        let rows: Vec<_> = cut.rows.iter().map(|&k| row(k)).collect();
        self.blade(base, tip, &rows)
    }

    /// The part between its own edges, drawn in from or out past them to
    /// `gain` times its width; none where its surface has no two edges.
    pub fn traced(&self, e: &Element, gain: f64) -> Option<Blade> {
        if self.round || self.across[0] * self.across[1] >= 0. {
            return None;
        }
        let rim = self.rim();
        // Where an edge stands at `up`: between the corners next to it.
        let on = |edge: f32, up: f32| {
            let (mut low, mut high) = ((self.along[0], self.base), (self.along[1], self.tip));
            let mut found = [false; 2];
            for &i in &rim {
                let (along, across) = (e.coords[2 * i as usize], e.coords[2 * i as usize + 1]);
                let here = (along, e.positions[i as usize]);
                if across * edge <= 0. {
                    continue;
                }
                if along < up && (!found[0] || along >= low.0) {
                    (low, found[0]) = (here, true);
                } else if along >= up && (!found[1] || along < high.0) {
                    (high, found[1]) = (here, true);
                }
            }
            let share = f64::from(up - low.0) / f64::from(high.0 - low.0).max(1e-9);
            low.1.lerp(high.1, share.clamp(0., 1.))
        };
        let mut rows = [(0., [Vec3::ZERO; 2]); TRACED as usize];
        for (k, row) in rows.iter_mut().enumerate() {
            let t = (k as f64 + 0.5) / f64::from(TRACED);
            let [l, r] = self.across.map(|edge| on(edge, self.up(t)));
            let (middle, half) = ((l + r) * 0.5, (r - l) * (0.5 * gain));
            *row = (t, [middle - half, middle + half]);
        }
        Some(self.blade(self.base, self.tip, &rows))
    }

    /// The corners of the edges only one triangle has, in order. Round a
    /// corner inside the part every edge that leaves is one that arrives, so
    /// the far ends of both add up to the same.
    fn rim(&self) -> Vec<u32> {
        let corners = || self.triangles.as_flattened().iter().copied();
        let first = corners().min().unwrap_or(0);
        let last = corners().max().unwrap_or(0);
        let mut open = vec![0_i64; (last - first + 1) as usize];
        for &[a, b, c] in &self.triangles {
            for (corner, to, from) in [(a, b, c), (b, c, a), (c, a, b)] {
                open[(corner - first) as usize] += i64::from(to) - i64::from(from);
            }
        }
        let mut rim: Vec<u32> = (first..=last).collect();
        rim.retain(|i| open[(i - first) as usize] != 0);
        rim
    }

    fn blade(&self, base: Vec3, tip: Vec3, rows: &[(f64, [Vec3; 2])]) -> Blade {
        let mut points = vec![base];
        let mut coords = vec![[self.along[0], 0.]];
        for &(t, pair) in rows {
            points.extend(pair);
            coords.extend(self.across.map(|edge| [self.up(t), edge]));
        }
        points.push(tip);
        coords.push([self.along[1], 0.]);
        Blade { points, coords }
    }

    /// The surface coordinate `t` of the way from base to tip.
    fn up(&self, t: f64) -> f32 {
        self.along[0] + (self.along[1] - self.along[0]) * t as f32
    }

    /// How far the blade's outline leaves the part's: any corner of the part
    /// from the blade, the blade's ends from the part's, and the width it
    /// gained on either side, which counts double on a long needle.
    pub fn off(&self, e: &Element, blade: &Blade) -> f64 {
        let points = &blade.points;
        let width = (points[2] - points[1]).length();
        let long = (self.tip - self.base).length() / (LONG * 2. * self.half);
        let widened = (0.5 * width - self.half) * (1. + (long * long).min(1.));
        let ends = (points[0] - self.base).length();
        let ends = ends.max((points[points.len() - 1] - self.tip).length());
        let faces = strip(points.len() as u32 / 2 - 1);
        let from = |&i: &u32| {
            let faces = faces.iter().map(|t| {
                let [a, b, c] = t.map(|k| points[k as usize]);
                distance_to_triangle(e.positions[i as usize], a, b, c)
            });
            faces.fold(f64::INFINITY, f64::min)
        };
        let corners = self.triangles.as_flattened().iter();
        corners.map(from).fold(widened.max(ends), f64::max)
    }
}

/// Where the middle of a part stands at the surface coordinate `up`: between
/// the middles of the rows of corners before and after it.
fn midline(e: &Element, triangles: &[[u32; 3]], up: f32) -> Option<Vec3> {
    let along = |i: &u32| e.coords.get(2 * *i as usize).copied().unwrap_or(0.);
    let corners = || triangles.as_flattened().iter();
    let low = corners().map(along).filter(|t| *t <= up);
    let low = low.max_by(f32::total_cmp)?;
    let high = corners().map(along).filter(|t| *t >= up);
    let high = high.min_by(f32::total_cmp)?;
    let [from, to] = [low, high].map(|t| {
        let on = corners().filter(|i| along(i) == t);
        let (sum, n) = on.fold((Vec3::ZERO, 0.), |(s, n), &i| {
            (s + e.positions[i as usize], n + 1.)
        });
        sum / n
    });
    Some(from.lerp(to, f64::from((up - low) / (high - low).max(1e-9))))
}

/// The connected pieces of the finest level that have a length, in the
/// order they were built, which runs along the shoot, and the one each
/// triangle belongs to, past the last where none.
pub(super) fn parts(e: &Element) -> (Vec<Part>, Vec<usize>) {
    let mut parent: Vec<u32> = (0..e.positions.len() as u32).collect();
    fn root(parent: &mut [u32], mut i: u32) -> u32 {
        while parent[i as usize] != i {
            parent[i as usize] = parent[parent[i as usize] as usize];
            i = parent[i as usize];
        }
        i
    }
    let triangles = e.indices.as_chunks::<3>().0;
    for t in triangles {
        let a = root(&mut parent, t[0]);
        for &i in &t[1..] {
            let b = root(&mut parent, i);
            parent[b as usize] = a;
        }
    }
    let mut slot = vec![usize::MAX; e.positions.len()];
    let mut pieces: Vec<Vec<[u32; 3]>> = Vec::new();
    for t in triangles {
        let r = root(&mut parent, t[0]) as usize;
        if slot[r] == usize::MAX {
            slot[r] = pieces.len();
            pieces.push(Vec::new());
        }
        pieces[slot[r]].push(*t);
    }
    let mut parts = Vec::with_capacity(pieces.len());
    let mut place = vec![usize::MAX; pieces.len()];
    for (k, t) in pieces.into_iter().enumerate() {
        if let Some(part) = part(e, k, t) {
            place[k] = parts.len();
            parts.push(part);
        }
    }
    let owned = |t: &[u32; 3]| place[slot[root(&mut parent, t[0]) as usize]];
    let owner = triangles.iter().map(owned).collect();
    (parts, owner)
}

fn part(e: &Element, k: usize, triangles: Vec<[u32; 3]>) -> Option<Part> {
    let at = |i: u32| e.positions[i as usize];
    let corners = || triangles.as_flattened().iter().copied();
    let farthest = |from: Vec3| {
        corners().max_by(|a, b| {
            let reach = |i: u32| at(i).distance_squared(from);
            reach(*a).total_cmp(&reach(*b))
        })
    };
    let one = farthest(at(triangles[0][0]))?;
    let other = farthest(at(one))?;
    // The base is the end the surface coordinates start from.
    let along = |i: u32| e.coords.get(2 * i as usize).copied().unwrap_or(0.);
    let (base, tip) = match along(one) < along(other) {
        true => (one, other),
        false => (other, one),
    };
    let reach = at(tip) - at(base);
    let length = reach.length();
    if length < 1e-9 {
        return None;
    }
    let axis = reach / length;
    let off = |i: u32| {
        let v = at(i) - at(base);
        v - axis * v.dot(axis)
    };
    // The edges are where the surface coordinate across says, or, on a
    // section that closes there, where the part stands farthest off its axis.
    let across = |i: &u32| e.coords.get(2 * *i as usize + 1).copied().unwrap_or(0.);
    let left = corners().min_by(|a, b| across(a).total_cmp(&across(b)))?;
    let right = corners().max_by(|a, b| across(a).total_cmp(&across(b)))?;
    let mut wide = Vec3::ZERO;
    let (mut surface, mut facing) = (0., Vec3::ZERO);
    for t in &triangles {
        let face = (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])) * 0.5;
        surface += face.length();
        facing += face;
        for i in t.map(off) {
            if i.length_squared() > wide.length_squared() {
                wide = i;
            }
        }
    }
    let edges = off(right) - off(left);
    let wide = match (edges.length(), wide.length()) {
        (e, w) if e > w && e > 1e-9 => edges / e,
        (_, w) if w > 1e-9 => wide / w,
        _ => axis.perpendicular(),
    };
    let spread = |across: Vec3| {
        let (low, high) = corners().fold((0.0_f64, 0.0_f64), |(l, h), i| {
            let x = off(i).dot(across);
            (l.min(x), h.max(x))
        });
        high - low
    };
    let (half, thick) = (0.5 * spread(wide), spread(axis.cross(wide)));
    // A shaft as thick as it is wide has no face of its own: each turns its
    // blade another way, so together they are seen from every side.
    let round = thick > half;
    let side = match round {
        true => {
            let (s, c) = (k as f64 * TURN).sin_cos_fixed();
            wide * c + axis.cross(wide) * s
        }
        false => wide,
    };
    // The blade faces as the part does.
    let (side, left, right) = match axis.cross(side).dot(facing) > 0. {
        true => (-side, right, left),
        false => (side, left, right),
    };
    let ends = [base, tip].map(along);
    let face = axis.cross(side);
    let bend = ROWS.map(|t| {
        let off = midline(e, &triangles, ends[0] + (ends[1] - ends[0]) * t as f32);
        let off = off.map_or(Vec3::ZERO, |m| m - at(base).lerp(at(tip), t));
        // An open sheet's rows need not be as wide on both sides of it.
        match round {
            true => off - axis * off.dot(axis),
            false => face * off.dot(face),
        }
    });
    Some(Part {
        along: ends,
        bend,
        across: [left, right].map(|i| across(&i)),
        base: at(base),
        tip: at(tip),
        side,
        half,
        round,
        // A convex body shows a quarter of its closed surface on average
        // and a sheet half of its one; `facing` closes an open section.
        sheet: 0.5 * (surface + facing.length()),
        seen: 0.,
        triangles,
    })
}
