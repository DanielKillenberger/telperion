//! One corridor per contributing scaffold. Negative concentration distinguishes
//! these dimensionless profile terms from the local relief measured in metres.
use super::{
    frames, paths::Paths, sample_path, seed, shoulders::dies_off, CambialSite, SurfaceExtra,
    SurfaceParams, TrunkCollar,
};
use crate::{
    math::{smoothstep, sort_by, Transcendental, Vec3},
    tree::Tree,
};

impl CambialSite {
    pub fn strand(self) -> bool {
        self.sharpness < 0.
    }

    /// Both worker formats carry these same eight floats.
    pub fn valid_record(v: [f32; 8]) -> bool {
        v.iter().all(|x| x.is_finite())
            && v[4] > 0.
            && v[5] >= 0.
            && (v[6] > 0.
                || ((-40. ..=-20.).contains(&v[6])
                    && v[7] >= 0.05
                    && v[5] <= 4.
                    && v[0].abs() <= 5.
                    && v[1].abs() <= 2.
                    && v[2].abs() <= 0.5
                    && v[4] >= 0.12
                    && v[3] >= v[7]))
    }

    /// Include the buried foot, whose along coordinate can be negative.
    pub fn lower(self) -> f32 {
        if self.strand() {
            f32::MIN
        } else {
            self.along - self.span
        }
    }
}

// Project the collar fan onto the transported cross-section. Soft assignment
// avoids a sector jump when a branch rotates across a root bisector.
fn attraction(collars: &[TrunkCollar], frame: (Vec3, Vec3), exit: f64) -> f64 {
    let (s, c) = exit.sin_cos_fixed();
    let radial = frame.0 * c + frame.1 * s;
    let around = frame.1 * c - frame.0 * s;
    let (mut x, mut y) = (0.002, 0.);
    for collar in collars {
        let dir = Vec3::new(collar.dir_x.into(), 0., collar.dir_z.into());
        let a = dir.dot(radial);
        let w = (5. * (a - 1.)).exp_fixed()
            * smoothstep(0., 0.3, a)
            * smoothstep(0., 0.015, collar.amplitude.into());
        x += w * a;
        y += w * dir.dot(around);
    }
    y.atan2_fixed(x)
}

pub(super) fn prepare(
    tree: &Tree,
    paths: &mut Paths,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    height: f64,
    distance: &[f64],
    collars: &[TrunkCollar],
) {
    if params.cambial_fluting == 0. {
        return;
    }
    let mut children = Vec::new();
    for child in &paths.runs {
        if child.trunk {
            continue;
        }
        let parent = &paths.runs[child.parent];
        let base =
            distance[paths.nodes[parent.start]] * tree.socket_share(paths.nodes[parent.start + 1]);
        let node = paths.nodes[child.start];
        let b = tree.nodes[paths.nodes[child.start + 1]].start_radius;
        if b > 0.025
            && !dies_off(tree, paths, child)
            && distance[node] - base > 0.05
            && !tree.grounded_cane(paths.nodes[child.start + 1])
        {
            children.push(child);
        }
    }
    sort_by(&mut children, |a, b| a.parent.cmp(&b.parent));
    let (mut samples, mut segments, mut frame) = (vec![], vec![], vec![]);
    let mut strands = vec![];
    for group in children.chunk_by(|a, b| a.parent == b.parent) {
        let id = group[0].parent;
        let parent = &paths.runs[id];
        if super::section::of(tree, paths, parent).is_some() {
            continue;
        }
        sample_path(
            tree,
            height,
            params,
            extra,
            paths,
            parent,
            distance,
            &mut samples,
        );
        if !samples.iter().any(|s| s.r > 0.06) {
            continue;
        }
        frames(
            &samples,
            &mut segments,
            &mut frame,
            seed(tree, paths, parent),
            paths.straight_edges(id, samples.len()),
        );
        let offset = samples.len() - (parent.end - parent.start);
        let base = samples[offset].d;
        let r0 = samples[offset].r.max(0.06);
        let start = strands.len();
        for child in group {
            let node = paths.nodes[child.start];
            let tip = &tree.nodes[paths.nodes[child.start + 1]];
            let dir = (tip.position - tree.nodes[node].position).normalized();
            let (n, b) = frame[child.socket - parent.start + offset];
            let (x, y) = (dir.dot(n), dir.dot(b));
            let exit = y.atan2_fixed(x);
            let pull = if parent.trunk {
                attraction(collars, frame[offset], exit)
            } else {
                0.
            };
            let length = distance[node] - base;
            let radius = tip.start_radius;
            let share = (radius / r0).min(1.);
            let flux = (18. * share * share).min(4.)
                * tree.socket_share(paths.nodes[child.start + 1])
                * smoothstep(0.09, 0.25, share)
                * smoothstep(0.025, 0.065, radius)
                * smoothstep(0.05, 0.65, length)
                * smoothstep(0., 0.25, (x * x + y * y).sqrt());
            if flux <= 0. {
                continue;
            }
            // A lateral's turn in its first internodes deflects the incoming
            // corridor. The bow vanishes at both anatomical anchors.
            let next = paths.nodes[(child.start + 3).min(child.end - 1)];
            let turn = (tree.nodes[next].position - tree.nodes[node].position).normalized();
            // Root bearing and path length select complementary bends.
            // A straight lateral still has a route around its neighbours.
            let bearing = exit + pull;
            let bend = (2. * bearing + 1.35 * length).cos_fixed();
            let bow = 0.36 * bend + (x * turn.dot(b) - y * turn.dot(n)) - 0.55 * pull;
            // Slim bearers spread a lateral's load over a wider bed.
            // Weight its demand at the socket, before the common profile
            // normalizes overlapping outlets. The trunk keeps its full flux.
            let muscle = if parent.trunk {
                1.
            } else {
                smoothstep(0.11, 0.37, samples[child.socket - parent.start + offset].r)
            };
            strands.push(CambialSite {
                first: id as u32,
                direction: [bearing as f32, -pull as f32, bow.clamp(-0.5, 0.5) as f32],
                along: distance[node] as f32,
                span: (2.8 * radius + 1.4 * tree.nodes[node].radius).max(0.12) as f32,
                amplitude: (flux * (0.04 + 0.96 * muscle)) as f32,
                sharpness: -(20. + muscle * (20. - 18. * share)) as f32,
                fold: length as f32,
            });
        }
        // Divide a common supply among outlets. Even a dense whorl
        // contributes less than 24 units in total, without dropping a route.
        let outlets = &mut strands[start..];
        let demand: f64 = outlets.iter().map(|s| f64::from(s.amplitude)).sum();
        for s in outlets {
            s.amplitude *= (24. / (24. + demand)) as f32;
        }
    }
    paths.relief.extend(strands);
    sort_by(&mut paths.relief, |a, b| a.first.cmp(&b.first));
}

/// Sum an asymmetric, periodic von Mises ridge and its two partials.
pub(super) fn profile(sites: &[CambialSite], along: f64, angle: f64, rate: f64) -> Vec3 {
    let (mut crest, mut bed) = (Vec3::ZERO, Vec3::ZERO);
    for site in sites.iter().filter(|s| s.strand()) {
        let [start, travel, bow, fork, span, flux, neg_k, len] = site.packed().map(f64::from);
        let h = along - fork;
        if h >= span {
            continue;
        }
        let v = (h / span).max(0.);
        let fade = 1. - v * v * (3. - 2. * v);
        let df = -6. * v * (1. - v) / span;
        let t = (1. + h / len).clamp(0., 1.);
        let z = t * (1. - t);
        // z² pins both displacement and angular velocity at each end.
        let weave = 0.88 * (2. * start + 1.35 * len).sin_fixed();
        let arc = bow - 0.2 * len * rate + weave * (1. - 2. * t);
        let phase = start + travel * t * t * (3. - 2. * t) + 16. * arc * z * z;
        let speed = z * (6. * travel + 32. * (arc * (1. - 2. * t) - weave * z)) / len;
        let (s, c) = (angle - phase).sin_cos_fixed();
        // A narrow cord draws from its wider bed of cambium. Reuse a
        // single exponential for both angular kernels and their partials.
        let b = (0.25 * neg_k * (1. - c)).exp_fixed();
        let lobe = |a: f64, k: f64| {
            let da = a * k * s * fade;
            Vec3::new(a * fade, da, a * df - da * speed)
        };
        bed += lobe(flux * b, 0.25 * neg_k);
        crest += lobe(flux * b * b * b * b, neg_k);
    }
    // 0 <= crest <= bed, so the signed radius change stays inside
    // [-0.626, 0.735] even where many routes share one sector.
    let inv = 1. / (0.32 + bed.x);
    let n = (crest - bed * 0.46) * 1.36;
    let g = n.x * inv;
    Vec3::new(g, (n.y - g * bed.y) * inv, (n.z - g * bed.z) * inv)
}

// The inherited signal and its share, with angular and axial partials.
pub(super) fn handoff(
    ds: f64,
    r: f64,
    w: f64,
    dw: f64,
    d_contact: f64,
    a: f64,
    da: f64,
) -> (Vec3, Vec3) {
    let t = ((ds - 0.45 * r) / (1.8 * r)).clamp(0., 1.);
    let h = 1. - t * t * (3. - 2. * t);
    let k = -6. * w * t * (1. - t) / (1.8 * r);
    (
        Vec3::new(a, da, 0.),
        Vec3::new(w * h, dw * h - k * d_contact, k),
    )
}

pub(super) fn transfer(g: Vec3, signal: Option<(Vec3, Vec3)>) -> Vec3 {
    let Some((a, k)) = signal else { return g };
    g + (a - g) * k.x + Vec3::new(0., k.y, k.z) * (a.x - g.x)
}
