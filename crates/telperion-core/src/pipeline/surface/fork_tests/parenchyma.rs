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
    assert!(parent.p.x > old.p.x && parent.r > old.r);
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
        let height = s[i].p.x + s[i].r - 0.3;
        if deposit == 0. {
            assert_eq!(height, 0.)
        } else {
            assert!(height > last);
            assert!(s[i + 9].r < 0.3);
        }
        last = height;
        check_frames(s);
    }
}
