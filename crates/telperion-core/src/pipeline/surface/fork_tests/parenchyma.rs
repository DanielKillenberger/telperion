use super::super::CambialSite;
use super::*;
use crate::tree::Callus;

fn check_frames(samples: &[Sample]) {
    let mut frames = vec![];
    super::super::frames::frames(samples, &mut vec![], &mut frames, None, |_| false);
    for (i, p) in samples.windows(2).enumerate() {
        let (a, b) = frames[i];
        let (c, d) = frames[i + 1];
        let angle = a.cross(b).dot(c.cross(d)).clamp(-1., 1.).acos();
        let ds = p[1].p.distance(p[0].p);
        assert!(p[0].r.is_finite() && p[0].r > 0.);
        assert!(
            p[0].r.max(p[1].r) * angle < ds,
            "ring {i}: angle={angle} ds={ds} radius={}",
            p[0].r
        );
    }
}

#[test]
fn shoulder_lifts_the_exit_and_child_flare_eases_without_a_lip() {
    let (mut tree, fork) = clump(true);
    tree.root_wood_radius = 0.12;
    let before = sweep(&tree, &plain());
    tree.tissue = vec![0.84; tree.nodes.len()];
    let after = sweep(&tree, &plain());
    let i = fork + after[0].2.len() - after[0].1.len();
    let parent = after[0].2[i];
    let old = before[0].2[i];
    let paths = paths(&tree).unwrap();
    let sites = CambialSite::on(&paths.relief, 0);
    let wall = CambialSite::eval(sites, parent.d, Vec3::X, Vec3::Z).x;
    assert!(parent.r + wall > old.r);
    assert!(CambialSite::eval(sites, parent.d, -Vec3::X, Vec3::Z).x < 0.01 * wall);
    let b = &after[1].2;
    assert!(b[0].r > b[1].r && b[1].r >= b[2].r && b[1].r > before[1].2[1].r);
    assert!(b[0].r - b[1].r > b[1].r - b[2].r);
    for (_, _, samples) in &after {
        check_frames(samples)
    }
}

#[test]
fn scar_boss_and_transverse_folds_follow_local_storage() {
    let (mut tree, fork) = clump(true);
    tree.nodes.truncate(fork + 1);
    tree.crossover = tree.nodes.len();
    tree.callus.push(Callus {
        node: 10,
        direction: Vec3::X,
        radius: 0.035,
        healing: 0.75,
    });
    let mut last = 0.;
    for deposit in [0., 2., 5., 10., 12.] {
        tree.tissue = vec![deposit / (1. + deposit); tree.nodes.len()];
        let runs = sweep(&tree, &plain());
        let s = &runs[0].2;
        let i = s.len() - tree.nodes.len() + 10;
        let paths = paths(&tree).unwrap();
        let eval = |d, radial| CambialSite::eval(&paths.relief, d, radial, Vec3::Z);
        let height = eval(s[i].d, Vec3::X).x;
        if deposit == 0. {
            assert_eq!(height, 0.)
        } else {
            assert!(height > last);
            assert!(eval(s[i].d, -Vec3::X).x < 1e-6 * height);
            let crease = eval(s[i].d - 0.80 * f64::from(paths.relief[0].span), Vec3::X).x;
            assert!(crease < 0.);
            let d = s[i].d - 0.12;
            let sample = |d: f64, t: f64| {
                CambialSite::eval(
                    &paths.relief,
                    d,
                    Vec3::new(t.cos(), 0., t.sin()),
                    Vec3::new(-t.sin(), 0., t.cos()),
                )
            };
            let h = 1e-6;
            let v = sample(d, 0.17);
            assert!(
                (v.y - (sample(d, 0.17 + h).x - sample(d, 0.17 - h).x) / (2. * h)).abs() < 1e-7
            );
            assert!(
                (v.z - (sample(d + h, 0.17).x - sample(d - h, 0.17).x) / (2. * h)).abs() < 1e-7
            );
        }
        last = height;
        check_frames(s);
    }
}

#[test]
fn trace_storage_does_not_snap_the_buried_foot_or_grounded_column() {
    let (mut tree, fork) = clump(true);
    tree.basal_reiters.push((fork + 25) as u32);
    for node in tree.nodes.iter_mut().skip(1) {
        node.position.x += node.position.y * 0.22;
    }
    let plain = sweep(&tree, &plain());
    tree.tissue = vec![1e-9; tree.nodes.len()];
    let trace = sweep(&tree, &super::plain());
    for (a, b) in plain.iter().zip(&trace) {
        assert_eq!(a.2.len(), b.2.len());
        for (x, y) in a.2.iter().zip(&b.2) {
            assert!((x.r - y.r).abs() < 1e-8);
            assert!(x.p.distance(y.p) < 1e-8);
        }
    }
}
