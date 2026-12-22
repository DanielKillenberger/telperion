//! The light checked without the renderer: a ray tracer over the same leaves
//! and wood. Shadows are as sharp as the geometry and a twig is as thin as it
//! was grown, where the renderer has one shadow map for the whole stand and a
//! least width for a twig.
use super::{
    bvh::{Box3, Bvh},
    march::{Paint, Sun, NEIGHBOURS},
    scene::{self, Spec},
    stand,
    summary::outline_share,
    truth::{self, Picture},
    views::Shot,
};
use std::{path::Path, time::Instant};
use telperion_core::{math::Vec3, mesh::TreeMesh};

/// Metres between rays at the stand, whatever a pixel covers there.
const RAY_M: f64 = 0.0432;
const FAR_M: f64 = 1e5;
/// How far off a surface its shadow ray starts.
pub const OFF_M: f64 = 1e-4;

type Corner = [f32; 3];

fn vec(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0].into(), v[1].into(), v[2].into())
}

struct Stem {
    from: Corner,
    to: Corner,
    radius: f32,
}

/// One tree in its own frame.
struct Tree {
    species: usize,
    pos: Vec3,
    sin: f64,
    cos: f64,
    corners: Vec<[Corner; 3]>,
    element: Bvh,
    /// The share of a blade's mesh that its outline keeps.
    kept: f64,
    closed: bool,
    /// Each leaf's three axes, scaled, and its place.
    leaves: Vec<[Corner; 4]>,
    crown: Bvh,
    stems: Vec<Stem>,
    wood: Bvh,
}

#[derive(Clone, Copy)]
pub struct Hit {
    pub at: f64,
    pub normal: Vec3,
    pub species: usize,
    pub leaf: bool,
    pub closed: bool,
}

/// A number in `0..1` that a ray and a leaf always share.
fn chance(d: Vec3, item: usize) -> f64 {
    let bits = d.x.to_bits() ^ d.y.to_bits().rotate_left(21) ^ d.z.to_bits().rotate_left(42);
    (scene::splitmix64(bits ^ (item as u64) << 20) >> 11) as f64 / (1u64 << 53) as f64
}

impl Tree {
    fn of(mesh: &TreeMesh, spec: &Spec) -> Self {
        let e = &mesh.foliage.element;
        let corner = |i: u32| {
            let p = e.positions[i as usize];
            [p.x, p.y, p.z].map(|v| v as f32)
        };
        let corners: Vec<[Corner; 3]> = (e.indices.chunks_exact(3))
            .map(|t| [corner(t[0]), corner(t[1]), corner(t[2])])
            .collect();
        let round = |t: &[Corner; 3]| {
            t.iter()
                .fold(Box3::EMPTY, |b, &p| b.join(Box3::ball(vec(p), 0.0)))
        };
        let element = Bvh::of(&corners.iter().map(round).collect::<Vec<_>>());
        let b = element.bounds();
        let middle = (vec(b.low) + vec(b.high)) * 0.5;
        let reach = (vec(b.high) - vec(b.low)).length() * 0.5;
        let leaves: Vec<[Corner; 4]> = (mesh.foliage.instances.matrices())
            .map(|m| [0, 4, 8, 12].map(|c| [m[c], m[c + 1], m[c + 2]]))
            .collect();
        let hung = |l: &[Corner; 4]| {
            let [x, y, z, at] = l.map(vec);
            Box3::ball(
                at + x * middle.x + y * middle.y + z * middle.z,
                reach * x.length(),
            )
        };
        let crown = Bvh::of(&leaves.iter().map(hung).collect::<Vec<_>>());
        let mut stems = Vec::new();
        for run in &mesh.curve.runs {
            let points = &mesh.curve.points[run.first as usize..(run.first + run.count) as usize];
            stems.extend(points.windows(2).map(|p| Stem {
                from: [p[0].centre.x, p[0].centre.y, p[0].centre.z].map(|v| v as f32),
                to: [p[1].centre.x, p[1].centre.y, p[1].centre.z].map(|v| v as f32),
                radius: (0.5 * (p[0].radius + p[1].radius)) as f32,
            }));
        }
        let along = |s: &Stem| {
            let r = f64::from(s.radius);
            Box3::ball(vec(s.from), r).join(Box3::ball(vec(s.to), r))
        };
        let wood = Bvh::of(&stems.iter().map(along).collect::<Vec<_>>());
        let (sin, cos) = spec.yaw.sin_cos();
        Self {
            species: spec.species,
            pos: spec.pos,
            sin,
            cos,
            corners,
            element,
            kept: outline_share(e),
            closed: e.section_roundness > 0.5,
            leaves,
            crown,
            stems,
            wood,
        }
    }

    fn bounds(&self) -> Box3 {
        let own = self.crown.bounds().join(self.wood.bounds());
        let (low, high) = (vec(own.low), vec(own.high));
        (0..8).fold(Box3::EMPTY, |b, i| {
            let pick = |bit: usize, a: f64, b: f64| if i >> bit & 1 == 0 { a } else { b };
            let p = Vec3::new(
                pick(0, low.x, high.x),
                pick(1, low.y, high.y),
                pick(2, low.z, high.z),
            );
            b.join(Box3::ball(self.out(p) + self.pos, 0.0))
        })
    }

    fn out(&self, v: Vec3) -> Vec3 {
        let (s, c) = (self.sin, self.cos);
        Vec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c)
    }

    fn into(&self, v: Vec3) -> Vec3 {
        let (s, c) = (self.sin, self.cos);
        Vec3::new(v.x * c - v.z * s, v.y, v.x * s + v.z * c)
    }

    /// The nearest thing before `far`, or anything at all when `any`.
    fn meet(&self, o: Vec3, d: Vec3, far: f64, any: bool) -> Option<Hit> {
        let (o, way) = (self.into(o - self.pos), self.into(d));
        let mut best = None;
        let mut near = far;
        self.wood.walk(o, way, near, |i| {
            if let Some((at, normal)) = pipe(&self.stems[i], o, way).filter(|h| h.0 < near) {
                near = if any { -1.0 } else { at };
                best = Some((at, normal, false));
            }
            near
        });
        if any && best.is_some() {
            return best.map(|b| self.hit(b));
        }
        self.crown.walk(o, way, near, |i| {
            if self.kept < 1.0 && chance(d, i) > self.kept {
                return near;
            }
            let [x, y, z, at] = self.leaves[i].map(vec);
            let grown = 1.0 / x.dot(x);
            let local = |v: Vec3| Vec3::new(v.dot(x), v.dot(y), v.dot(z)) * grown;
            let (from, dir) = (local(o - at), local(way));
            self.element.walk(from, dir, near, |t| {
                if let Some(at) = triangle(&self.corners[t], from, dir).filter(|&at| at < near) {
                    let [p, q, r] = self.corners[t].map(vec);
                    let n = (q - p).cross(r - p);
                    near = if any { -1.0 } else { at };
                    best = Some((at, (x * n.x + y * n.y + z * n.z).normalized(), true));
                }
                near
            });
            near
        });
        best.map(|b| self.hit(b))
    }

    fn hit(&self, (at, normal, leaf): (f64, Vec3, bool)) -> Hit {
        Hit {
            at,
            normal: self.out(normal),
            species: self.species,
            leaf,
            closed: self.closed,
        }
    }
}

/// A stretch of wood as an open pipe of its mean radius.
fn pipe(s: &Stem, o: Vec3, d: Vec3) -> Option<(f64, Vec3)> {
    let (from, r) = (vec(s.from), f64::from(s.radius));
    let along = vec(s.to) - from;
    let length = along.length();
    if length <= 0.0 {
        return None;
    }
    let axis = along / length;
    let start = o - from;
    let across = d - axis * d.dot(axis);
    let off = start - axis * start.dot(axis);
    let a = across.dot(across);
    let b = off.dot(across);
    let inside = b * b - a * (off.dot(off) - r * r);
    if inside < 0.0 || a < 1e-12 {
        return None;
    }
    let t = (-b - inside.sqrt()) / a;
    let run = (start + d * t).dot(axis);
    (t > 0.0 && run >= 0.0 && run <= length).then(|| (t, (off + across * t) / r))
}

fn triangle(corners: &[Corner; 3], o: Vec3, d: Vec3) -> Option<f64> {
    let [p, q, r] = corners.map(vec);
    let (e, f) = (q - p, r - p);
    let h = d.cross(f);
    let det = e.dot(h);
    if det == 0.0 {
        return None;
    }
    let s = o - p;
    let u = s.dot(h) / det;
    let k = s.cross(e);
    let v = d.dot(k) / det;
    let t = f.dot(k) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

pub struct Wood {
    trees: Vec<Tree>,
    top: Bvh,
    sun: Sun,
    pub paint: Paint,
}

impl Wood {
    /// Grows the trees and holds them.
    pub fn of(specs: &[Spec]) -> Result<Self, String> {
        let trees = (specs.iter())
            .map(|spec| Ok(Tree::of(&scene::grow(spec)?.1, spec)))
            .collect::<Result<Vec<_>, String>>()?;
        let top = Bvh::of(&trees.iter().map(Tree::bounds).collect::<Vec<_>>());
        Ok(Self {
            trees,
            top,
            sun: truth::sun(),
            paint: stand::paint(),
        })
    }

    pub fn meet(&self, o: Vec3, d: Vec3, any: bool) -> Option<Hit> {
        let (mut best, mut near) = (None, FAR_M);
        self.top.walk(o, d, near, |i| {
            if let Some(hit) = self.trees[i].meet(o, d, near, any) {
                near = if any { -1.0 } else { hit.at };
                best = Some(hit);
            }
            near
        });
        best
    }

    /// What one ray sees, by the same light the sums use.
    fn look(&self, eye: Vec3, d: Vec3) -> Option<[f64; 3]> {
        let hit = self.meet(eye, d, false)?;
        let faces = hit.normal.dot(d) < 0.0;
        let n = if faces { hit.normal } else { -hit.normal };
        let (paint, s) = (&self.paint, hit.species);
        let own = match (hit.leaf, faces || hit.closed) {
            (false, _) => paint.bark[s],
            (true, true) => paint.front[s],
            (true, false) => paint.back[s],
        };
        let at = eye + d * hit.at;
        let facing = n.dot(self.sun.to).max(0.0);
        let lit = facing > 0.0 && self.meet(at + n * OFF_M, self.sun.to, true).is_none();
        let direct = if lit { facing } else { 0.0 };
        let fill = if hit.leaf {
            NEIGHBOURS * self.sun.to.y
        } else {
            0.0
        };
        Some([0, 1, 2].map(|c| self.sun.colour[c] * own[c] * (direct + fill * paint.front[s][c])))
    }

    fn picture(&self, shot: &Shot) -> Picture {
        let size = shot.size();
        let rays = (shot.pixel_m() / RAY_M).ceil() as u32;
        let share = 1.0 / (rays * rays) as f32;
        let row = |y: u32| {
            let mut out = vec![(0.0f32, [0.0f32; 3]); size.0 as usize];
            for (x, pixel) in out.iter_mut().enumerate() {
                for i in 0..rays * rays {
                    let part = |v: u32| (f64::from(v) + 0.5) / f64::from(rays);
                    let d = shot.ray(x as f64 + part(i % rays), f64::from(y) + part(i / rays));
                    if let Some(light) = self.look(shot.eye, d) {
                        pixel.0 += share;
                        (0..3).for_each(|c| pixel.1[c] += light[c] as f32 * share);
                    }
                }
            }
            out
        };
        let odd = |first: u32| (first..size.1).step_by(2).map(row).collect::<Vec<_>>();
        let (even, odd) = std::thread::scope(|s| {
            let other = s.spawn(|| odd(1));
            (odd(0), other.join().expect("a tracing thread"))
        });
        let mut rows = [even.into_iter(), odd.into_iter()];
        let all = (0..size.1).flat_map(|y| rows[y as usize % 2].next().expect("a row"));
        let (cover, light) = all.unzip();
        Picture { size, cover, light }
    }
}

/// Traces the views of a stand `stand` has written, as `<view>.traced`.
pub fn run(cols: usize, rows: usize, dir: &Path) -> Result<(), String> {
    let start = Instant::now();
    let wood = Wood::of(&scene::specs(cols, rows))?;
    println!(
        "{} trees held in {:.1} s",
        wood.trees.len(),
        start.elapsed().as_secs_f64()
    );
    for shot in stand::shots(dir)? {
        if !super::wanted(&shot.name()) {
            continue;
        }
        let start = Instant::now();
        let picture = wood.picture(&shot);
        stand::save_picture(&dir.join(format!("{}.traced", shot.name())), &picture)?;
        println!("{} {:.1} s", shot.name(), start.elapsed().as_secs_f64());
    }
    Ok(())
}
