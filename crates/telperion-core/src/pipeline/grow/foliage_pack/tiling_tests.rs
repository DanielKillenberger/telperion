use super::*;
use crate::{
    presets::Preset,
    tree::{Node, Tree},
};

const AXIS: f64 = 0.02;

fn place(round: f64, lengths: &[f64], count: usize, prefix: f64) -> (Vec<u32>, Instances) {
    let spray = Element {
        section_roundness: round,
        positions: vec![Vec3::ZERO, Vec3::X * 0.005, Vec3::Y * AXIS],
        indices: vec![0, 1, 2],
        ..Default::default()
    };
    let area = element_optical_area(&spray) * count as f64;
    let mut tree = Tree {
        nodes: vec![Node::root()],
        ..Default::default()
    };
    let mut spans = vec![];
    for (i, len) in lengths.iter().enumerate() {
        tree.nodes.push(Node {
            parent: Some(i as u32),
            position: tree.nodes[i].position + Vec3::Y * (*len * AXIS),
            ..Node::root()
        });
        spans.push(CarriedSpan {
            node: i as u32 + 1,
            weight: 1.,
        });
    }
    let crown = CarriedCrown {
        traits: Preset::NorwaySpruce.parameters().traits.to_traits(),
        total_leaf: area,
        scale: 1.,
        season_leaf_keep: 1.,
        season_leaf_scale: 1.,
        bearers: vec![CarriedBearer {
            seg_key: 123,
            node_idx: 0,
            pa: 0.5,
            eff_leaf: area,
            sd: [1., 0., 0.],
            spans,
        }],
    };
    let mut owners = vec![];
    let sites = place_carried_sprays(
        &tree,
        &crown,
        &spray,
        SprayAxis::new(AXIS, 12., 0.),
        0.,
        0.,
        Reference::spanning(-Vec3::Y, Vec3::Y),
        64,
        prefix,
        0.,
        (0., 0.),
        Some(&mut owners),
        None,
        None,
    )
    .unwrap();
    (owners, sites)
}

#[test]
fn round_sprays_share_wood_by_length_and_reach_the_last_peg() {
    let lengths = [4.8, 1.2];
    // Inspect the seats before UNORM16 position and half-scale encoding.
    use crate::foliage::RECORD_UNQUANTISED;
    RECORD_UNQUANTISED.with(|r| r.set(true));
    let (owners, sites) = place(1., &lengths, 5, 1.);
    RECORD_UNQUANTISED.with(|r| r.set(false));
    assert_eq!(owners, [1, 1, 1, 1, 2]);
    let mut end = 0.;
    for i in 0..5 {
        let start = f64::from(sites.unquantised[i][13]);
        let length = AXIS * f64::from(sites.unquantised[i][5]);
        assert!(start >= end - 1e-7 && length > 0. && length < 1.2 * AXIS);
        end = start + length;
        if i == 3 || i == 4 {
            assert!((end - (i + 1) as f64 * 1.2 * AXIS).abs() < 1e-7);
        } else {
            assert!((start - i as f64 * (4.8 * AXIS - length) / 3.).abs() < 1e-7);
        }
    }
    let (_, thin) = place(1., &lengths, 5, 0.6);
    assert!(thin.len() > 0 && thin.len() < 5);
    for i in 0..thin.len() {
        assert!((0..5).any(|j| thin.matrix(i) == sites.matrix(j)));
    }
}

#[test]
fn fixed_slot_transforms_move_continuously_with_roundness() {
    // Fix the number of slots and their parent so discrete reallocations
    // cannot mask a jump in scale or seating.
    let (_, mut prior) = place(0., &[6.], 4, 1.);
    for step in 1..=100 {
        let (_, next) = place(step as f64 / 100., &[6.], 4, 1.);
        assert_eq!(next.len(), 4);
        for i in 0..4 {
            assert!((prior.position(i) - next.position(i)).length() < 0.04 * 6. * AXIS);
            let scale = |s: &Instances| {
                let m = s.matrix(i);
                Vec3::new(m[4].into(), m[5].into(), m[6].into()).length()
            };
            assert!((scale(&prior) - scale(&next)).abs() < 0.02);
        }
        prior = next;
    }
}
