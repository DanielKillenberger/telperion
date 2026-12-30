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
        // The spruce's twigs are short, so the chord each one keeps is a
        // larger share of its points.
        let share = if id == "norway-spruce" { 3 } else { 4 };
        assert!(wood * share < wood_full, "{id}: wood {wood} of {wood_full}");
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

#[test]
fn branch_heads_have_independent_arms_and_keep_their_support_over_winter() {
    let mut f = family("oregon-white-oak");
    f.age = 19.;
    f.traits.form.opposite_branching = 0.;
    f.traits.form.sympodial_abort = 0.65;
    f.traits.form.primary_radius_m = 0.06;
    f.traits.form.rosette_leaf_cap = 100.;
    f.traits.form.branch_readiness = 1.1;
    f.canopy.cauline = 0.;
    f.canopy.rosette_fronds = 5.;
    f.canopy.branch_rosette = 1.;
    let (mut carried, mut supported) = (0, 0);
    for (seed, cauline) in [(1, 0.13), (2, 0.13), (3, 0.35)] {
        f.traits.form.cauline_frac = cauline;
        f.skeleton.seed = seed;
        let mut session = GrowthSession::begin(f.clone()).unwrap();
        for year in [6u16, 10, 14, 19] {
            let summer = f64::from(year);
            let stations = |key: u64| [key.wrapping_add(1), key.wrapping_add(2)];
            let mut wintering = std::collections::HashSet::new();
            for age in [summer - 0.5, summer] {
                session.grow_to(age).unwrap();
                let segs = &session.inner.arena().segs;
                // An ordinary segment emits one or two stations.
                let live: std::collections::HashSet<_> = segs
                    .iter()
                    .filter(|s| s.alive() && s.terminal_alive())
                    .flat_map(|s| stations(s.key))
                    .collect();
                // The tips of the winter that grow on this summer.
                let extending = segs.iter().filter(|s| {
                    let bearer = segs.get(s.parent as usize);
                    s.alive()
                        && s.birth_year == year
                        && bearer.is_some_and(|b| {
                            s.key == crate::pipeline::grow::convert::continuation_key(b.key, year)
                        })
                });
                carried += extending
                    .flat_map(|s| stations(segs[s.parent as usize].key))
                    .filter(|key| wintering.contains(key))
                    .count();
                let (_, tree) = session
                    .tree_at_season(session.season_at(age).unwrap(), Detail::FULL, None)
                    .unwrap();
                let mut arms = std::collections::HashSet::new();
                for &(tip, first, _) in &tree.branch_crowns {
                    assert!(arms.insert(first), "two heads share a bearing arm");
                    let key = tree.nodes[tip as usize].identity.birth_order();
                    assert!(live.contains(&key), "crown on an internal or dead tip");
                    wintering.insert(key);
                }
            }
        }
        // Isolate the recruited tips from supports already retained for
        // cauline sprays. Compare the very same wood at a high detail floor.
        let (_, mut tree) = session
            .tree_at_season(session.season_at(19.).unwrap(), Detail::FULL, None)
            .unwrap();
        tree.carried = None;
        let count = |tree: &mut crate::tree::Tree| {
            let request = crate::pipeline::Request {
                detail: Detail {
                    min_wood_radius: 1.,
                    foliage_prefix: 1.,
                },
                ..crate::pipeline::Request::drawn()
            };
            crate::pipeline::from_tree(&f, tree, request, 0.)
                .unwrap()
                .curve
                .unwrap()
                .runs
                .len()
        };
        let active = count(&mut tree);
        tree.branch_crowns.clear();
        supported += active - count(&mut tree);
    }
    assert!(
        carried > 0,
        "extending branch tips lost their crowns before budburst"
    );
    assert!(
        supported > 0,
        "the detail floor removed the arms below the crowns"
    );
}

/// A shoot's own strength says whether a floor leaves it one line, and the
/// line keeps the shoot's width at its foot and at its end.
#[test]
fn a_shoot_drawn_as_one_line_keeps_its_strength() {
    use crate::tree::NodeKind::Twig;
    let mut f = family("silver-birch");
    f.age = 12.;
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(f.age).unwrap();
    // The shoots off limbs, in one order at any floor: each its foot's
    // width, whether it is one stretch of wood, its end's width and its limb.
    let shoots = |floor: f64| {
        let detail = Detail {
            min_wood_radius: floor,
            foliage_prefix: 1.,
        };
        let season = session.season_at(f.age).unwrap();
        let (_, tree) = session.tree_at_season(season, detail, None).unwrap();
        let nodes = &tree.nodes;
        let of = |i: usize| &nodes[nodes[i].parent.unwrap() as usize];
        let first = |i: &usize| nodes[*i].kind == Twig && of(*i).kind != Twig;
        let mut runs = std::collections::HashMap::new();
        for node in nodes {
            runs.entry(node.branch).or_insert((0, 0.)).0 += 1;
            runs.get_mut(&node.branch).unwrap().1 = node.radius;
        }
        let shoots = (1..nodes.len()).filter(first).map(|i| {
            let (joints, end) = runs[&nodes[i].branch];
            (nodes[i].start_radius, joints == 1, end, of(i).branch)
        });
        shoots.collect::<Vec<_>>()
    };
    let (full, lines) = (shoots(0.), shoots(1.));
    assert!(lines.len() == full.len() && lines.iter().all(|line| line.1));
    let mut feet: Vec<f64> = lines.iter().map(|line| line.0).collect();
    feet.sort_by(f64::total_cmp);
    let floor = feet[feet.len() / 2];
    println!("{} shoots, half under {:.2} mm", feet.len(), 1e3 * floor);
    for ((full, line), at) in full.iter().zip(&lines).zip(shoots(floor)) {
        assert!(line.0 <= full.0 + 1e-12 && line.2 <= full.2 + 1e-12);
        assert_eq!(at.1, line.0 < floor || full.1, "{full:?} {line:?} {at:?}");
    }
    // Lines off one limb differ in width as its shoots do.
    let mut limbs = std::collections::BTreeMap::<u32, Vec<f64>>::new();
    for line in &lines {
        limbs.entry(line.3).or_default().push(line.0);
    }
    for feet in limbs.values().filter(|feet| feet.len() > 3) {
        assert!(feet
            .iter()
            .any(|foot| *foot > 1.1 * feet[0] || *foot < feet[0] / 1.1));
    }
}
