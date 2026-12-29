//! A piece a cut left of a shoot stands where the shoot was drawn.
use super::{build::Sample, samples::end_as_drawn, SurfaceParams};
use crate::math::Vec3;
use crate::tree::{CutFace, Node, Tree};

#[test]
fn a_piece_of_a_shoot_keeps_its_place_and_its_width() {
    let node = |y: f64, radius| Node {
        position: Vec3::Y * y,
        radius,
        ..Node::root()
    };
    let ring = |p, r, d| Sample {
        p,
        r,
        d,
        sky_vis: 1.,
    };
    let params = SurfaceParams {
        fork_swell: 1.,
        ..SurfaceParams::default()
    };
    // Its foot is drawn 4 mm to the side, on the bark of its bearer.
    let foot = Vec3::X * 0.004;
    let end = |faces| {
        let tree = Tree {
            nodes: vec![node(0., 0.01), node(0.05, 0.002)],
            past: vec![(1, [0.05, 0.001])],
            faces,
            ..Tree::default()
        };
        let mut samples = [ring(foot, 0.003, 0.), ring(Vec3::Y * 0.05, 0.002, 0.05)];
        end_as_drawn(&tree, &params, &[0, 1], &mut samples);
        samples[1]
    };
    let level = end(Vec::new());
    assert!(level.p.distance(Vec3::new(0.002, 0.05, 0.)) < 1e-12);
    assert!((level.r - 0.002).abs() < 1e-12);
    // A saw at a slant goes through the drawn shoot elsewhere than through the
    // one that grew.
    let normal = Vec3::new(3., 1., 0.).normalized();
    let slanted = end(vec![CutFace::plain(1, normal)]);
    assert!((slanted.p - Vec3::Y * 0.05).dot(normal).abs() < 1e-12);
    let share = slanted.p.y / 0.1;
    assert!((slanted.p.x - 0.004 * (1. - share)).abs() < 1e-12);
    assert!((slanted.r - (0.003 - 0.002 * share)).abs() < 1e-12);
    // Never before the ring that holds the shoot straight behind the face.
    let tree = Tree {
        nodes: vec![node(0., 0.01), node(0.046, 0.002), node(0.05, 0.002)],
        past: vec![(1, [0.054, 0.001]), (2, [0.05, 0.001])],
        faces: vec![CutFace::plain(2, normal)],
        ..Tree::default()
    };
    let [a, b] = [0.046, 0.05].map(|y| ring(Vec3::Y * y, 0.002, y));
    let mut samples = [ring(foot, 0.003, 0.), a, b];
    end_as_drawn(&tree, &params, &[0, 1, 2], &mut samples);
    assert!((samples[1].p.y - 0.046).abs() < 1e-12 && samples[2].p.y > samples[1].p.y);
}
