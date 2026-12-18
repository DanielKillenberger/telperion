use super::{curve, fluting::eval_profile, CambialSite, SurfaceParams};
use crate::{
    math::Vec3,
    tree::{Node, RootCollar, RootRun, RootSample, Tree},
};
use std::f64::consts::{PI, TAU};

fn scaffold() -> Tree {
    let mut tree = Tree::default();
    for i in 0..=12usize {
        tree.nodes.push(Node {
            position: Vec3::Y * i as f64 * 0.5,
            parent: i.checked_sub(1).map(|j| j as u32),
            radius: 0.35,
            start_radius: 0.35,
            base_radius: 0.35,
            ..Node::root()
        });
    }
    for i in 0..5 {
        tree.nodes.push(Node {
            position: Vec3::Y * 3. + Vec3::X * (i + 1) as f64 * 0.4,
            parent: Some(if i == 0 { 6 } else { 12 + i }),
            branch: 1,
            radius: 0.14,
            start_radius: 0.14,
            base_radius: 0.14,
            ..Node::root()
        });
    }
    tree.roots.push(RootRun {
        bearer: None,
        parent: None,
        collar: Some(RootCollar {
            azimuth: 0.45,
            presence: 1.,
            width_a: 0.12,
            height_b: 0.16,
            reach: 1.,
        }),
        samples: [0., 1.]
            .map(|along| RootSample {
                position: Vec3::new(along * 0.45_f64.cos(), -0.1, along * 0.45_f64.sin()),
                along,
                radius: 0.1,
            })
            .to_vec(),
    });
    tree.crossover = tree.nodes.len();
    tree
}

fn profile(sites: &[CambialSite], s: f64, theta: f64, grain: f64) -> (f64, f64, f64) {
    eval_profile(1., grain, 0., sites, 6., 0.35, s, 0., theta, false)
}

#[test]
fn vascular_strand_connects_a_real_collar_to_its_socket_and_dies_above_it() {
    let mut tree = scaffold();
    let params = SurfaceParams {
        cambial_fluting: 1.,
        flare_depth: 0.,
        ..Default::default()
    };
    let c = curve(&tree, 6., &params).unwrap();
    assert_eq!(c.sites.len(), 1);
    let pts = c.run_points(c.runs.iter().find(|r| r.trunk).unwrap());
    let peak = |s: f64, grain: f64| {
        let angle = |i: i32| TAU * f64::from(i) / 128.;
        let at = |i| profile(&c.sites, s, angle(i), grain).0;
        let i = (0..128).max_by(|&a, &b| at(a).total_cmp(&at(b))).unwrap();
        let (sin, cos) = angle(i).sin_cos();
        assert!(at(i) > 1.10);
        pts[0].normal * cos + pts[0].binormal * sin
    };
    for g in [-0.6, 0., 0.6] {
        let base = peak(0., g);
        assert!(base.dot(Vec3::new(0.45_f64.cos(), 0., 0.45_f64.sin())) > (TAU / 128.).cos());
        assert!(peak(3., g).dot(Vec3::X) > (TAU / 128.).cos());
        for i in 0..128 {
            assert_eq!(
                profile(&c.sites, 4., TAU * f64::from(i) / 128., g),
                (1., 0., 0.)
            );
        }
    }
    assert!(peak(1.5, 0.6).dot(peak(1.5, -0.6)) < 0.8);
    tree.roots.clear();
    let unrooted = curve(&tree, 6., &params).unwrap();
    assert_eq!(unrooted.sites[0].direction[1], 0.);
    tree.nodes.truncate(13);
    tree.crossover = 13;
    assert!(curve(&tree, 6., &params).unwrap().sites.is_empty());
}

#[test]
fn vascular_overlap_is_bounded_periodic_and_differentiable_through_fork_fade() {
    let params = SurfaceParams {
        cambial_fluting: 1.,
        ..Default::default()
    };
    let c = curve(&scaffold(), 6., &params).unwrap();
    let site = CambialSite {
        amplitude: 1.,
        sharpness: -40.,
        ..c.sites[0]
    };
    let sites = [site; 24];
    let eps = 1e-7;
    for s in [0., 1., 2.9, 3., 3.2, 3.4, 3. + f64::from(site.span), 4.] {
        let at = |t, a| profile(&sites, t, a, -0.6);
        let (p, a, b) = at(s, PI);
        let (u, v, w) = at(s, -PI);
        assert!((p - u).abs() + (a - v).abs() + (b - w).abs() < 1e-10);
        for i in 0..128 {
            let theta = TAU * f64::from(i) / 128.;
            let (r, da, ds) = at(s, theta);
            assert!((0.77..=1.27).contains(&r));
            let dtheta = (at(s, theta + eps).0 - at(s, theta - eps).0) / (2. * eps);
            let along = (at(s + eps, theta).0 - at(s - eps, theta).0) / (2. * eps);
            assert!((da - dtheta).abs() < 1e-5);
            // A polar outline has second derivative (r'' − r, 2r')
            // in its own frame. Check the planner at maximum concentration.
            let second = (at(s, theta + eps).1 - at(s, theta - eps).1) / (2. * eps);
            let (depth, bend) = super::fluting::ring_depth_and_bend(1., 0., 0.35, false);
            assert!((second - r).hypot(2. * dtheta) <= (1. + depth) * bend);
            assert!((ds - along).abs() < 1e-5, "{s} {ds} {along}");
        }
    }
}

#[test]
fn vascular_sweep_and_curve_keep_ordered_rings_and_outward_normals() {
    let tree = scaffold();
    let params = SurfaceParams {
        cambial_fluting: 1.,
        spiral_grain: -0.6,
        flare_depth: 0.,
        ..Default::default()
    };
    let c = curve(&tree, 6., &params).unwrap();
    let flat = super::build(&tree, 6., &params).unwrap().flattened();
    let (pos, _) = c.rings(36).unwrap();
    let trunk = c.runs.iter().find(|r| r.trunk).unwrap();
    let sides = trunk.sides(36);
    let end = 3 * sides * trunk.count as usize;
    assert_eq!(&flat.positions[..end], &pos[..end]);
    for ring in pos[..end].chunks_exact(3 * sides) {
        for k in 0..sides {
            let a = 3 * k;
            let b = 3 * ((k + 1) % sides);
            assert!(ring[a + 2] * ring[b] - ring[a] * ring[b + 2] > 0.);
        }
    }
    let view = super::Viewer {
        eye: Vec3::new(0., 3., 6.),
        forward: -Vec3::Z,
        pixels_per_metre: 120.,
        near: 0.05,
        orthographic: true,
        planes: None,
    };
    let tess = c.tessellate(&view, 0.5, None).unwrap();
    let mut checked = 0;
    for (p, n) in tess
        .positions
        .chunks_exact(3)
        .zip(tess.normals.chunks_exact(3))
    {
        if p[1] > 0.01 && p[1] < 5.99 && p[0].hypot(p[2]) > 0.2 && p[2].abs() > 0.18 {
            assert!(p[0] * n[0] + p[2] * n[2] > 0.05);
            checked += 1;
        }
    }
    assert!(checked > 100);
}

#[test]
fn vascular_bough_starts_at_its_socket_and_feeds_its_own_lateral() {
    let mut tree = scaffold();
    tree.nodes.push(Node {
        position: tree.nodes[15].position + Vec3::Z * 0.7,
        parent: Some(15),
        radius: 0.09,
        start_radius: 0.09,
        base_radius: 0.09,
        branch: 2,
        ..Node::root()
    });
    tree.crossover = tree.nodes.len();
    let params = SurfaceParams {
        cambial_fluting: 1.,
        ..Default::default()
    };
    let c = curve(&tree, 6., &params).unwrap();
    let branch = c
        .runs
        .iter()
        .find(|r| !r.trunk && !r.root && r.parent == 0)
        .unwrap();
    let sites = CambialSite::on(&c.sites, branch.first);
    assert_eq!(sites.len(), 1);
    let site = sites[0];
    assert!((f64::from(site.along - site.fold) - c.run_points(branch)[0].along).abs() < 1e-5);
    assert_eq!(site.direction[1], 0.);
    // A lone offshoot on a 14 cm bough feeds a broad, low swell.
    assert!(site.sharpness >= -22. && site.amplitude < 0.5, "{site:?}");
    assert!(profile(sites, 3., site.direction[0].into(), 0.).0 > 1.1);
}

#[test]
fn vascular_musclewood_has_signed_relief_between_unequal_crests() {
    let sites = super::fluting_tests::specimen(13);
    for s in [0., 0.75, 1.5, 2.25] {
        let samples: Vec<_> = (0..512)
            .map(|i| profile(&sites, s, TAU * f64::from(i) / 512., 0.).0)
            .collect();
        let lo = samples.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = samples.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        eprintln!(
            "musclewood at {s} m: {lo:.4} to {hi:.4}, span {:.4}",
            hi - lo
        );
        assert!(lo < 0.96 && hi > 1.10);
        assert!((0.24..0.39).contains(&(hi - lo)));
    }
}

#[test]
fn vascular_zero_grain_scaffolds_meander_between_collar_and_fork() {
    // Same grown beech as the 300° and full-strength collar views.
    let sites = super::fluting_tests::specimen(13);
    let mut checked = 0;
    for site in sites.iter().filter(|s| s.strand() && s.amplitude > 0.9) {
        let exit = f64::from(site.direction[0] + site.direction[1]);
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for j in 0..=16 {
            let s = f64::from(site.along) - f64::from(site.fold) * (1. - j as f64 / 16.);
            let peak = (-256..256)
                .map(|i| {
                    let delta = TAU * f64::from(i) / 512.;
                    (
                        profile(std::slice::from_ref(site), s, exit + delta, 0.).0,
                        delta,
                    )
                })
                .max_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap()
                .1;
            low = low.min(peak);
            high = high.max(peak);
        }
        eprintln!("fork {:.2} m, excursion {:.3} rad", site.along, high - low);
        assert!(
            high - low > 0.28,
            "straight corridor at {:.2} m",
            site.along
        );
        checked += 1;
    }
    assert!(checked >= 3);
}

#[test]
fn vascular_transfer_uses_the_bearer_field_then_recovers_the_bough() {
    use super::vascular::{handoff, transfer};
    let tree = scaffold();
    let c = curve(
        &tree,
        6.,
        &SurfaceParams {
            cambial_fluting: 1.,
            ..Default::default()
        },
    )
    .unwrap();
    let f = &c.fillets[0];
    let values = f.meridians.map(|m| m[11]);
    assert!(values.iter().copied().fold(f32::NEG_INFINITY, f32::max) > 0.1);
    assert!(values.iter().copied().fold(f32::INFINITY, f32::min) < -0.01);
    let test = |s: f64, t: f64| {
        let g = Vec3::new(t.sin() + 0.2 * s, t.cos(), 0.2);
        let signal = handoff(s - 0.1 * t, 0.3, 0.7 + t * 0.2, 0.2, 0.1, t.cos(), -t.sin());
        transfer(g, Some(signal))
    };
    let eps = 1e-6;
    for s in [0.05, 0.15, 0.25, 0.6, 0.7, 1.] {
        let v = test(s, 0.2);
        let ds = (test(s + eps, 0.2).x - test(s - eps, 0.2).x) / (2. * eps);
        let dt = (test(s, 0.2 + eps).x - test(s, 0.2 - eps).x) / (2. * eps);
        assert!((ds - v.z).abs() < 1e-6 && (dt - v.y).abs() < 1e-6);
    }
    let g = Vec3::new(0.2, 0.3, 0.4);
    for m in f.meridians {
        let a = m[11] as f64;
        let at = |s| transfer(g, Some(handoff(s, 1., 1., 0., 0., a, 0.)));
        assert!((at(0.).x - a).abs() < 1e-7);
        assert_eq!(at(2.25), g);
    }
}
