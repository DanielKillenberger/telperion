//! A piece a cut left of a shoot stands where the shoot was drawn.
use super::{build::Sample, samples::end_as_drawn, SurfaceParams};
use crate::math::Vec3;
use crate::tree::{Node, Tree};

#[test]
fn a_piece_of_a_shoot_keeps_its_place_and_its_width() {
    let node = |y: f64, radius| Node {
        position: Vec3::Y * y,
        radius,
        ..Node::root()
    };
    let tree = Tree {
        nodes: vec![node(0., 0.01), node(0.05, 0.002)],
        past: vec![(1, [0.05, 0.001])],
        ..Tree::default()
    };
    let ring = |p, r, d| Sample {
        p,
        r,
        d,
        sky_vis: 1.,
    };
    // Its foot is drawn 4 mm to the side, on the bark of its bearer.
    let foot = Vec3::X * 0.004;
    let mut samples = [ring(foot, 0.003, 0.), ring(Vec3::Y * 0.05, 0.002, 0.05)];
    let params = SurfaceParams {
        fork_swell: 1.,
        ..SurfaceParams::default()
    };
    end_as_drawn(&tree, &params, &[0, 1], &mut samples);
    let end = samples[1];
    assert!(end.p.distance(Vec3::new(0.002, 0.05, 0.)) < 1e-12);
    assert!((end.r - 0.002).abs() < 1e-12);
}
