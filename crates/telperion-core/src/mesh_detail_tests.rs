//! Generation-time detail (R1, R2): full detail is `drawn` byte for byte, and a
//! coarse tree keeps the full tree's extent with a share of its wood and leaves.
use super::{drawn, drawn_with_detail, Detail, GrowthSession, TreeMesh};
use crate::presets::{Family, Preset};
use crate::Error;

const VALLEY: [&str; 4] = [
    "oregon-white-oak",
    "silver-birch",
    "european-beech",
    "norway-spruce",
];
const COARSE: Detail = Detail {
    min_wood_radius: 0.014,
    foliage_prefix: 0.25,
};

fn family(id: &str) -> Family {
    let mut f = Preset::from_id(id).unwrap().parameters();
    f.skeleton.seed = 101;
    f.age = 50.0;
    f
}

fn assert_same(a: &TreeMesh, b: &TreeMesh, id: &str) {
    assert_eq!(a.curve, b.curve, "{id}: curve");
    assert_eq!(a.foliage.instances, b.foliage.instances, "{id}: foliage");
    assert_eq!(a.bounds, b.bounds, "{id}: bounds");
    assert_eq!(a.foliage.instances.source_prefix, 1.0, "{id}: full prefix");
}

#[test]
fn full_detail_is_drawn_byte_for_byte() {
    let f = family("oregon-white-oak");
    let full = drawn(&f).unwrap();
    assert_same(&drawn_with_detail(&f, Detail::FULL).unwrap(), &full, "oak");
}

#[test]
fn coarse_detail_keeps_the_crown_with_a_share_of_its_parts() {
    for id in VALLEY {
        let f = family(id);
        let full = drawn(&f).unwrap();
        let coarse = drawn_with_detail(&f, COARSE).unwrap_or_else(|e| panic!("{id}: {e}"));
        let share = coarse.foliage.instances.source_prefix;
        assert!(
            (0.15..=0.35).contains(&share),
            "{id}: source prefix {share}"
        );
        let (n, n_full) = (coarse.foliage_instances(), full.foliage_instances());
        assert!(n * 100 <= n_full * 35, "{id}: leaves {n} of {n_full}");
        // Wood by the points of its curve. A run is no measure of it: a
        // shoot that curves through its joints is one run however long.
        let (wood, wood_full) = (coarse.curve.points.len(), full.curve.points.len());
        assert!(wood * 4 < wood_full, "{id}: wood {wood} of {wood_full}");
        let (b, bf) = (coarse.bounds, full.bounds);
        for v in [b.min, b.max] {
            assert!(
                v.x.is_finite() && v.y.is_finite() && v.z.is_finite(),
                "{id}"
            );
        }
        let (h, hf) = (b.max.y - b.min.y, bf.max.y - bf.min.y);
        assert!((h - hf).abs() <= 0.10 * hf, "{id}: height {h} vs {hf}");
        let (w, wf) = (b.max.x - b.min.x, bf.max.x - bf.min.x);
        assert!((w - wf).abs() <= 0.15 * wf, "{id}: width {w} vs {wf}");
    }
}

#[test]
fn a_session_refines_its_coarse_tree_without_growing_again() {
    let f = family("oregon-white-oak");
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(50.0).unwrap();
    let coarse = session.drawn_with_detail(50.0, COARSE).unwrap();
    assert!(coarse.foliage.instances.source_prefix < 1.0);
    let committed = session.committed();
    let refined = session.drawn_with_detail(50.0, Detail::FULL).unwrap();
    assert_eq!(session.committed(), committed, "refining grows nothing");
    assert_same(&refined, &drawn(&f).unwrap(), "oak");
    let (trunk, trunk_full) = (&coarse.curve.runs[0], &refined.curve.runs[0]);
    assert_eq!(
        trunk.largest_radius, trunk_full.largest_radius,
        "same trunk"
    );
    let (p0, p0_full) = (coarse.curve.points[0], refined.curve.points[0]);
    assert!(
        (p0.centre - p0_full.centre).length() < 0.005,
        "root flare within 5 mm: {p0:?} vs {p0_full:?}"
    );
    assert_eq!(p0.radius, p0_full.radius, "same root radius");
    assert_eq!(p0.normal, p0_full.normal, "same root normal");
    assert_eq!(p0.binormal, p0_full.binormal, "same root binormal");
}

#[test]
fn detail_out_of_range_is_refused_by_name() {
    let f = family("oregon-white-oak");
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(1.0).unwrap();
    for (r, p) in [
        (f64::NAN, 1.0),
        (-0.01, 1.0),
        (f64::INFINITY, 1.0),
        (0.0, 0.0),
        (0.0, -0.5),
        (0.0, 1.5),
        (0.0, f64::NAN),
    ] {
        let detail = Detail {
            min_wood_radius: r,
            foliage_prefix: p,
        };
        let refused = |e: Option<Error>| match e {
            Some(Error::InvalidValue { field, .. }) => field.starts_with("detail."),
            _ => false,
        };
        assert!(refused(detail.validate().err()), "{r} {p}");
        assert!(refused(drawn_with_detail(&f, detail).err()), "{r} {p}");
        assert!(
            refused(session.drawn_with_detail(1.0, detail).err()),
            "{r} {p}"
        );
    }
}

#[test]
fn source_prefix_matches_eligible_full_count_for_rounded_foliage() {
    let f = family("norway-spruce");
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(f.age).unwrap();
    let full = session.drawn_with_detail(f.age, Detail::default()).unwrap();
    let thinned = session
        .drawn_with_detail(
            f.age,
            Detail {
                min_wood_radius: 0.0,
                foliage_prefix: 0.30,
            },
        )
        .unwrap();
    let expected = full.foliage.instances.len() as f64;
    let implied =
        thinned.foliage.instances.len() as f64 / f64::from(thinned.foliage.instances.source_prefix);
    let rel_err = (implied - expected).abs() / expected.max(1.0);
    assert!(
        rel_err < 1e-3,
        "source_prefix {} implies {implied:.0} leaves vs exact full {expected:.0} (rel_err={rel_err:.6})",
        thinned.foliage.instances.source_prefix
    );
}
