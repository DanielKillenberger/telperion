use super::*;
use crate::{
    presets::Preset,
    tree::{Node, Tree},
};

const AXIS: f64 = 0.02;

fn place(round: f64, lengths: &[f64], count: usize, prefix: f64) -> (Vec<u32>, Instances) {
    specimen(round, lengths, count, prefix, (0., 0.), None, false)
}

/// The spruce with a needle shoot long enough, whatever the shipped one's,
/// that its seat moves by more than 10 cm over three years more of needles.
fn spruce() -> crate::presets::Family {
    let mut family = Preset::NorwaySpruce.parameters();
    family.traits.form.twig_reach_m = 0.62;
    family
}

fn specimen(
    round: f64,
    lengths: &[f64],
    count: usize,
    prefix: f64,
    (appress, flat): (f64, f64),
    years: Option<f64>,
    sun: bool,
) -> (Vec<u32>, Instances) {
    let mut traits = spruce().traits.to_traits();
    let axis = if let Some(years) = years {
        traits.leaf_years = years;
        super::super::spray::shootlet_spacing(&traits)
    } else {
        AXIS
    };
    let spray = Element {
        section_roundness: round,
        positions: vec![Vec3::ZERO, Vec3::X * 0.005, Vec3::Y * axis],
        indices: vec![0, 1, 2],
        ..Default::default()
    };
    let area =
        element_optical_area(&spray) * count as f64 * (1. - 0.6 * appress) * (1. - 0.26 * flat);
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
            pair_retention: 1.,
            node: i as u32 + 1,
            weight: 1.,
        });
    }
    if sun {
        tree.sky_visibility = vec![255; tree.nodes.len()];
    }
    let crown = CarriedCrown {
        traits,
        total_leaf: area,
        scale: 1.,
        senescence: 0.,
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
        SprayAxis {
            shoot: Shoot::mesh(axis),
            ..Default::default()
        },
        appress,
        (
            &CanopyParams {
                spray_flatten: flat,
                opposite_leaves: 0.,
                scatter: 0.,
                size_variation: 0.15,
                max_instances: 64,
                ..Default::default()
            },
            1.,
        ),
        Reference::spanning(-Vec3::Y, Vec3::Y),
        prefix,
        Some(&mut owners),
        None,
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

#[test]
fn shingled_sprays_keep_scale_and_distinct_seats() {
    let shaded_pair = fitted_scale(1., 2, 1., 1.14, 1., ALLOMETRY_MAX);
    assert!((shaded_pair - 1. / 1.15).abs() < 1e-12);
    assert_eq!(fitted_scale(1.35, 2, 1., 1.14, 1., 1.), 1.14);
    // Eight overlapping sprays need 1 + 7 * 0.15 axes at scale one.
    let crowded = fitted_scale(2.05, 8, 1., 1.14, 1., ALLOMETRY_MAX);
    assert!((crowded - 1.).abs() < 1e-12);
    for len in [4.8, 4.16] {
        let (_, sites) = specimen(1., &[len], 8, 1., (0.85, 0.95), None, false);
        assert_eq!(sites.len(), 8);
        let scale = sites.matrix(0)[5] as f64;
        assert!((scale - 1.04).abs() < 0.01, "scale {scale}");
        let step = (len - scale) * AXIS / 7.;
        assert!(step + 0.00004 >= 0.15 * scale * AXIS);
        for i in 0..8 {
            let start = sites.position(i).y;
            assert!((start - step * i as f64).abs() < 0.00004);
            assert!(start + sites.matrix(i)[5] as f64 * AXIS <= len * AXIS + 0.00004);
        }
    }
}

#[test]
fn spruce_leaf_retention_preserves_fixed_bearing_seats() {
    let mut f = spruce();
    f.age = 12.;
    f.skeleton.seed = 42;
    let mut traits = f.traits.to_traits();
    let mut previous: Option<Instances> = None;
    let mut first = 0.;
    for step in 0..=120 {
        let years = 1. + step as f64 / 40.;
        traits.leaf_years = years;
        let spacing = super::super::spray::shootlet_spacing(&traits);
        let (_, sites) = specimen(1., &[40.], 3, 1., (0., 0.), Some(years), false);
        assert_eq!(sites.len(), 3);
        let base = sites.position(2).y;
        assert!((base + spacing * sites.matrix(2)[5] as f64 - 40. * AXIS).abs() < 0.00015);
        if let Some(prior) = previous {
            for i in 0..3 {
                assert!((prior.position(i) - sites.position(i)).length() < 0.006);
            }
        } else {
            first = base;
        }
        if step == 120 {
            assert!((base - first).abs() > 0.1);
        }
        previous = Some(sites);
    }
    // Integer growth can change twig populations. Compare adjacent builds
    // against the size of the complete evergreen cohort, on the control's
    // growth: which of a young crown's few shoots live turns on its rows.
    f.traits = crate::controls::family(Preset::NorwaySpruce).traits;
    let mut count = |years| {
        f.traits.wood.leaf_years = years;
        crate::mesh::drawn(&f).unwrap().foliage.instances.len()
    };
    let evergreen = count(4.);
    assert!(evergreen > 0);
    for step in 0..=12 {
        let years = 1. + step as f64 / 4.;
        let next = if step == 12 {
            years - 1e-9
        } else {
            years + 1e-9
        };
        assert!(count(years).abs_diff(count(next)) * 20 < evergreen);
    }
}

#[test]
fn an_unoccupied_span_fades_out_of_sun_normalization() {
    // The short span caps its scale even in full sun. Its contribution
    // to the crown should not disappear at the first hint of roundness.
    let scale = |round| {
        let (owners, sites) = specimen(round, &[4., 0.5], 1, 1., (0., 0.), None, true);
        assert_eq!(owners, [1]);
        sites.matrix(0)[5]
    };
    let (flat, almost) = (scale(0.), scale(1e-9));
    assert!((flat - almost).abs() < 0.001, "{flat} vs {almost}");
}
