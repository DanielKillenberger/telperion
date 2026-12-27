use crate::over_seeds::{over_seeds, worst_of, UNDER_ONE};
use crate::surface::CambialSite;

#[test]
fn high_focus_swollen_scaffold_tapers_without_folding_including_relief() {
    let folds = over_seeds("a swollen scaffold", 24, UNDER_ONE, |seed| {
        fold(seed, 11.5, 0.90, 0.65)
    });
    folds.holds(8, 16.);
}

#[test]
fn amphora_scaffolds_taper_without_folding_including_relief() {
    let folds = over_seeds("an amphora", 24, UNDER_ONE, |seed| fold(seed, 12., 0.5, 0.));
    folds.holds(20, 5.3);
}

/// How far the worst ring folds past its neighbour, over their distance, or how
/// much wider than its foot a shoulder is. Not every tree keeps under 1: of
/// seeds 1 to 60, 30 of the high-focus ones and 4 amphoras do not. The first
/// were 12 while a rule held the trunk bare; every limb that lives on it puts
/// rings a few millimetres apart, and there one folds 3 to 10 mm over the next.
fn fold(seed: u32, strength: f64, focus: f64, basitony: f64) -> f64 {
    let mut worst = 0f64;
    let mut f = super::super::umbellate_tests::baobab_family(seed, 0.92);
    f.age = 29.;
    f.traits.wood.storage_parenchyma = strength;
    f.traits.wood.storage_focus = focus;
    let form = &mut f.traits.form;
    form.branch_readiness = 0.95;
    form.height_scale = 18.;
    form.basitony = basitony;
    form.apical_relax_height_m = 4.5;
    form.neighbour_closeness = 0.05;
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
            let lip = pts[2].radius / pts[1].radius;
            worst = worst_of([worst, pts[1].radius / pts[0].radius, lip - 1e-9]);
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
            worst = worst_of([worst, angle * r / ds]);
        }
    }
    assert!(
        lobes >= 24 && bough_lobes > 0,
        "seed {seed}: {lobes} lobes, {bough_lobes} on boughs"
    );
    assert!(shoulders > 0 && !c.sites.is_empty());
    if seed == 1 {
        closed_scaffold(&c);
    }
    worst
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
