use crate::over_seeds::over_seeds;
use crate::surface::CambialSite;

#[test]
fn high_focus_swollen_scaffold_tapers_without_folding_including_relief() {
    // 23 of 60 fold since trees bend by their load, from 12, by up to 15 mm,
    // from 17: more than 14 of 24 would do so by chance once in 70 times.
    let fold = |seed| furthest_fold(seed, 11.5, 0.90, 0.65);
    over_seeds("a high-focus scaffold", 24, 1.0, fold).holds(10, 14.0);
}

#[test]
fn amphora_scaffolds_taper_without_folding_including_relief() {
    // None of 60 folds, from 3.
    let fold = |seed| furthest_fold(seed, 12., 0.5, 0.);
    over_seeds("an amphora", 12, 1.0, fold).holds(10, 5.0);
}

/// How far a ring turns into its neighbour at most, 1 where they touch: past
/// that they fold, on most such trees by a millimetre or two.
fn furthest_fold(seed: u32, strength: f64, focus: f64, basitony: f64) -> f64 {
    let mut fold = 0.0_f64;
    let mut f = super::super::umbellate_tests::baobab_family(seed, 0.92);
    f.age = 29.;
    f.traits.wood.storage_parenchyma = strength;
    f.traits.wood.storage_focus = focus;
    let form = &mut f.traits.form;
    form.branch_readiness = 0.95;
    form.height_scale = 18.;
    form.basitony = basitony;
    form.apical_relax_height_m = 4.5;
    // A clear trunk, as this scaffold has always stood on: in the open 35 of
    // 48 fold instead of 14, for each low limb that lives puts rings close.
    form.neighbour_closeness = 0.7;
    form.lateral_angle_target = 0.85;
    form.apical_control = 0.49;
    form.shoot_max_m = 0.85;
    let c = crate::mesh::drawn(&f).unwrap().curve;
    let mut shoulders = 0;
    let mut lobes = 0;
    let mut bough_lobes = 0;
    assert!(c.fillets.iter().any(|f| f.header[4] > 0.));
    assert!(c.fillets.iter().all(|f| f.valid()));
    for run in &c.runs {
        if run.root || run.count < 3 {
            continue;
        }
        let pts = &c.points[run.first as usize..][..run.count as usize];
        let sites = CambialSite::on(&c.sites, run.first);
        let clustered = sites
            .iter()
            .filter(|s| !s.strand() && (0.005..=0.025).contains(&s.fold))
            .count();
        lobes += clustered;
        if !run.trunk {
            bough_lobes += clustered;
        }
        if !run.trunk && pts[1].radius > 0.08 {
            // A shoulder narrows from its foot on; as wide again is no lip.
            let [foot, neck, next] = [0, 1, 2].map(|i| pts[i].radius);
            fold = fold.max(neck / foot).max(next / neck - 1e-9);
            shoulders += 1;
        }
        for pair in pts.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            if a.radius.max(b.radius) <= 0.08 {
                continue;
            }
            let angle = a
                .normal
                .cross(a.binormal)
                .dot(b.normal.cross(b.binormal))
                .clamp(-1., 1.)
                .acos();
            let r = reach(sites, a).max(reach(sites, b));
            let ds = a.centre.distance(b.centre);
            fold = fold.max(angle * r / ds);
        }
    }
    assert!(
        lobes >= 24 && bough_lobes > 0,
        "seed {seed}: {lobes} lobes, {bough_lobes} on boughs"
    );
    assert!(shoulders > 0 && !c.sites.is_empty());
    if seed == 3 {
        closed_scaffold(&c);
    }
    fold
}

fn closed_scaffold(curve: &crate::surface::Curve) {
    let mesh = curve.coarse_prefix(0.08, 0.01).unwrap().mesh;
    assert!(mesh
        .positions
        .iter()
        .chain(&mesh.normals)
        .all(|v| v.is_finite()));
    let mut edges = std::collections::HashMap::new();
    for t in mesh.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            assert_ne!(a, b);
            *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
        }
    }
    assert!(!edges.is_empty() && edges.values().all(|&n| n == 2));
}

// For each angular sector bound each lobe by its greatest possible
// facing dot product there. The sum of unrelated peaks assumes arms
// on opposite sides can swell the same point.
pub(super) fn reach(sites: &[CambialSite], pt: crate::surface::CurvePoint) -> f64 {
    use crate::math::Vec3;
    let mut max = 0f64;
    let half = std::f64::consts::PI / 64.;
    for i in 0..64 {
        let t = i as f64 * 2. * half;
        let radial = pt.normal * t.cos() + pt.binormal * t.sin();
        let mut sum = 0.;
        for s in sites {
            let (a, _) = s.axial(pt.along);
            if a <= 0. {
                continue;
            }
            let [x, y, z] = s.direction.map(f64::from);
            let d = Vec3::new(x, y, z);
            let angle = (radial.dot(d.normalized()).clamp(-1., 1.).acos() - half).max(0.);
            let dot = d.length() * angle.cos();
            sum += a * f64::from(s.amplitude) * (f64::from(s.sharpness) * (dot - 1.)).exp();
        }
        max = max.max(sum);
    }
    pt.radius + max
}
