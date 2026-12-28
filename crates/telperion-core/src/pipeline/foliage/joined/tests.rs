use super::*;
use crate::pipeline::foliage::{build_element, compound};
use std::collections::HashMap;

/// A fan palm's segment, folded and lightly curled.
fn blade() -> ElementParams {
    ElementParams {
        length: 0.8,
        width: 0.05,
        connector_length: 0.02,
        cup: 0.36,
        curl: 0.1,
        widest_at: 0.45,
        axial_segments: 13,
        ..ElementParams::default()
    }
}

fn fan(join: f64, spread: f64, arc: f64) -> CanopyParams {
    CanopyParams {
        size: 1.3,
        rosette_fronds: 20.,
        cauline: 0.,
        leaflet_count: 40.,
        rachis_length: 1.,
        rachis_arch: -0.2,
        leaflet_pitch: 50.,
        leaflet_fan_spread: spread,
        leaflet_fan_arc: arc,
        leaflet_taper: 0.2,
        leaflet_join: join,
        scatter: 30.,
        size_variation: 0.1,
        ..CanopyParams::default()
    }
}

fn leaf(p: &CanopyParams) -> Element {
    frond(build_element(blade()).unwrap(), &blade(), p).unwrap()
}

fn area(e: &Element, indices: &[u32]) -> f64 {
    let triangles = indices.as_chunks::<3>().0.iter();
    let area = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| e.positions[i as usize]);
        0.5 * (b - a).cross(c - a).length()
    };
    triangles.map(area).sum()
}

fn level(e: &Element, k: usize) -> &[u32] {
    let r = &e.levels[k].indices;
    &e.level_indices[r.start as usize..r.end as usize]
}

/// The edges one triangle alone draws, both ends within the joined part.
fn open(e: &Element, indices: &[u32], join: f64) -> Vec<[u32; 2]> {
    let mut edges = HashMap::new();
    for t in indices.as_chunks::<3>().0 {
        for [a, b] in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
            *edges.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
        }
    }
    assert!(edges.values().all(|n| *n <= 2), "a sheet laid on a sheet");
    let within = |v: &u32| f64::from(e.coords[2 * *v as usize]) <= join + 1e-6;
    edges
        .into_iter()
        .filter(|(ends, n)| *n == 1 && ends.iter().all(within))
        .map(|(ends, _)| ends)
        .collect()
}

/// R2, R3: up to the join the leaf is one sheet at every level, open only
/// along its two outermost margins, whatever its arc; one with a costa is
/// also open along that, whose wood its bases stand on.
#[test]
fn the_joined_part_is_one_closed_sheet_at_every_level() {
    for join in [0.05, 0.25, 0.5, 0.95] {
        for (spread, arc) in [(1., 90.), (1., 219.), (1., 360.), (0.7, 200.), (0., 180.)] {
            let e = leaf(&fan(join, spread, arc));
            for k in 0..e.levels.len() {
                let what = format!("join {join}, spread {spread}, arc {arc}, level {k}");
                let base = |v: &u32| e.coords[2 * *v as usize] == 0.;
                let (costa, margins): (Vec<_>, Vec<_>) = open(&e, level(&e, k), join)
                    .into_iter()
                    .partition(|ends| ends.iter().all(base));
                assert_eq!(costa.is_empty(), spread == 1., "{what}");
                // Each margin is one run of edges from the base to the fork,
                // and the two meet where the leaf has one base.
                let mut ends = HashMap::new();
                for v in margins.iter().flatten() {
                    *ends.entry(*v).or_insert(0) += 1;
                }
                let forks = ends.iter().filter(|(v, n)| **n == 1 && !base(v)).count();
                assert_eq!(forks, 2, "{what}");
            }
        }
    }
}

/// R2: the joined part folds: its seams stand above its ribs as far as the
/// segment's own margins do, however little room the fan leaves it.
#[test]
fn it_folds_at_every_rib_and_seam() {
    let raw = build_element(blade()).unwrap();
    let sections = &raw.anatomy.as_ref().unwrap().sections;
    // A leaf's section opens with the segment that ends its petiole.
    let across = |e: &Element, r: usize| {
        let (start, n) = (
            e.anatomy.as_ref().unwrap().sections[r].start,
            sections[r].len(),
        );
        [start, start + n / 2, start + n - 1].map(|i| e.positions[i])
    };
    let base = |e: &Element| e.positions[e.anatomy.as_ref().unwrap().sections[0].start];
    let up = |e: &Element, r: usize| across(e, r)[1].distance(base(e));
    let lift = |[l, m, r]: [Vec3; 3]| ((l + r) * 0.5 - m).length();
    for arc in [90., 219., 330.] {
        let e = leaf(&fan(0.5, 1., arc));
        for r in 1..6 {
            // A blade's length scales its fold, and the ribs lie on it.
            let share = up(&e, r) / up(&raw, r);
            let ratio = lift(across(&e, r)) / (lift(across(&raw, r)) * share);
            assert!((ratio - 1.).abs() < 0.05, "arc {arc}, row {r}: {ratio}");
        }
    }
}

/// R3: every level covers the leaf's own area as its face is seen, the ladder steps down by at
/// most four, and its foot is a handful of triangles.
#[test]
fn every_level_keeps_the_leafs_area() {
    let area = |e: &Element, indices: &[u32]| {
        let triangles = indices.as_chunks::<3>().0.iter();
        let area = |t: &[u32; 3]| {
            let [a, b, c] = t.map(|i| e.positions[i as usize]);
            0.5 * (b - a).cross(c - a).z.abs()
        };
        triangles.map(area).sum::<f64>()
    };
    for (join, spread, arc) in [(0.25, 1., 207.), (0.5, 1., 219.), (0.67, 0.8, 300.)] {
        let e = leaf(&fan(join, spread, arc));
        let whole = area(&e, &e.indices);
        let each = || 0..e.levels.len();
        let sizes: Vec<_> = each().map(|k| level(&e, k).len() / 3).collect();
        let areas: Vec<_> = each().map(|k| area(&e, level(&e, k)) / whole).collect();
        let far: Vec<_> = e.levels.iter().map(|l| l.deviation).collect();
        println!("join {join}: {sizes:?} triangles, areas {areas:.3?}, deviations {far:.4?}");
        assert!(sizes[0] <= 24, "{sizes:?}");
        assert!(sizes.windows(2).all(|w| w[1] <= 4 * w[0]), "{sizes:?}");
        assert!(areas.iter().all(|a| (a - 1.).abs() < 0.12), "{areas:?}");
    }
}

/// R1: the least join draws the segments there were, to a hundredth of
/// their area.
#[test]
fn the_least_join_is_the_separate_segments() {
    let p = CanopyParams {
        size_variation: 0.,
        ..fan(0.01, 1., 219.)
    };
    let raw = build_element(blade()).unwrap();
    let face = raw.anatomy.as_ref().unwrap().indices.end;
    let rows = leaflets(Vec3::ZERO, Vec3::X, (p, None), 40, None);
    let share: f64 = rows.map(|l| l.share.unwrap_or(1.).powi(2)).sum();
    let apart = area(&raw, &raw.indices[..face]) * share;
    let e = leaf(&p);
    let ratio = area(&e, &e.indices) / apart;
    assert!((ratio - 1.).abs() < 0.01, "{ratio}");
}

/// R2: ribs that lie on one another leave a shut fan, not a line: at every
/// arc down to none the joined part has a surface at each level.
#[test]
fn a_shut_fan_still_has_a_surface() {
    let flat = ElementParams {
        cup: 0.,
        curl: 0.,
        cross_segments: 2,
        axial_segments: 2,
        ..blade()
    };
    for (taper, scatter) in [(0., 0.), (0.2, 30.)] {
        for arc in [0., 0.01, 1., 20.] {
            let p = CanopyParams {
                leaflet_taper: taper,
                scatter,
                size_variation: 0.,
                ..fan(0.5, 1., arc)
            };
            let e = frond(build_element(flat).unwrap(), &flat, &p).unwrap();
            let drawn = |k: usize| {
                let joined = |t: &&[u32; 3]| t.iter().all(|v| e.coords[2 * *v as usize] <= 0.5);
                let part = level(&e, k).as_chunks::<3>().0.iter().filter(joined);
                area(&e, &part.flatten().copied().collect::<Vec<_>>())
            };
            let whole = drawn(e.levels.len() - 1);
            assert!(whole > 0.05, "arc {arc}, taper {taper}: {whole} m2");
            for k in 0..e.levels.len() {
                let share = drawn(k) / whole;
                assert!(share > 0.2, "arc {arc}, taper {taper}, level {k}: {share}");
            }
        }
    }
}

/// A count between two whole numbers draws the area that many segments have.
#[test]
fn a_fractional_count_keeps_its_area() {
    for taper in [0., 0.2, 0.9] {
        let of = |count: f64| {
            let e = leaf(&CanopyParams {
                leaflet_count: count,
                leaflet_taper: taper,
                size_variation: 0.,
                ..fan(0.01, 1., 120.)
            });
            area(&e, &e.indices)
        };
        for (least, more) in [(2., 0.01), (2., 0.49), (2., 0.99), (28., 0.5)] {
            let meant = of(least) * (1. - more) + of(least + 1.) * more;
            let ratio = of(least + more) / meant;
            assert!(
                (ratio - 1.).abs() < 0.01,
                "{least} + {more}, taper {taper}: {ratio}"
            );
        }
    }
}

/// A section of the leaf is every joined segment's, so the leaf measures as
/// wide as its fan and along the segment that ends its petiole.
#[test]
fn a_section_crosses_the_whole_leaf() {
    let e = leaf(&fan(0.5, 1., 180.));
    let sections = &e.anatomy.as_ref().unwrap().sections;
    let row = |r: usize| &e.positions[sections[r].clone()];
    let wide = |r: usize| {
        let x = row(r).iter().map(|v| v.x);
        x.clone().fold(f64::MIN, f64::max) - x.fold(f64::MAX, f64::min)
    };
    let widest = (0..sections.len()).map(wide).fold(0., f64::max);
    assert!((1.2..1.7).contains(&widest), "{widest}");
    let axis = (row(sections.len() - 1)[0] - row(0)[0]).normalized();
    assert!(axis.y > 0.8, "{axis:?}");
}

/// R3, R4: a compound leaf's leaflets join by the same law, on its own
/// petiole and rachis, their stalks drawn until the sheet covers them.
#[test]
fn a_compound_leaf_joins_on_its_own_petiole() {
    let rows = ElementParams {
        length: 0.12,
        width: 0.05,
        ..blade()
    };
    let hand = |join: f64| {
        let p = CanopyParams {
            rosette_fronds: 0.,
            leaflet_count: 7.,
            rachis_length: 0.1,
            size_variation: 0.,
            ..fan(join, 1., 250.)
        };
        let e = compound(build_element(rows).unwrap(), &rows, &p, 7).unwrap();
        e.validate().unwrap();
        e
    };
    let (apart, slight, half) = (hand(0.), hand(0.01), hand(0.5));
    let rods = |e: &Element| e.positions.len() - e.anatomy.as_ref().unwrap().vertices.end;
    assert_eq!((rods(&slight), rods(&half)), (90, 20));
    let ratio = area(&slight, &slight.indices) / area(&apart, &apart.indices);
    assert!((ratio - 1.).abs() < 0.02, "{ratio}");
}

/// The join is dormant where its row says.
#[test]
fn the_join_is_dormant_where_the_row_says() {
    let p = fan(0.5, 1., 219.);
    assert_eq!(share(&p, &blade()), 0.5);
    let card = ElementParams {
        card: true,
        ..blade()
    };
    assert_eq!(share(&p, &card), 0.);
    for dormant in [
        CanopyParams { cauline: 1., ..p },
        CanopyParams {
            leaflet_count: 1.9,
            ..p
        },
        CanopyParams {
            rachis_length: 0.,
            ..p
        },
    ] {
        assert_eq!(share(&dormant, &blade()), 0.);
    }
    // Leaflets that divide again stay free: it joins their small blades.
    let divided = CanopyParams {
        pinna_continuation: 0.3,
        ..p
    };
    assert_eq!((share(&divided, &blade()), sheeted(&divided)), (0.5, 0.));
}

/// A joined frond is as much leaf whatever mesh draws it, and one barely
/// joined as much as its segments. It has no stalks of theirs to count.
#[test]
fn a_joined_frond_counts_the_same_whatever_its_mesh() {
    for section_roundness in [0., 0.6] {
        let own = ElementParams {
            section_roundness,
            ..blade()
        };
        let p = |join| CanopyParams {
            size_variation: 0.,
            ..fan(join, 1., 219.)
        };
        let of = |leaf: ElementParams, join: f64| {
            let e = frond(build_element(leaf).unwrap(), &leaf, &p(join)).unwrap();
            e.leaf_area()
        };
        for join in [0.01, 0.5] {
            let fine = of(own, join);
            for (axial_segments, cross_segments) in [(4, 2), (13, 4), (40, 16)] {
                let leaf = ElementParams {
                    axial_segments,
                    cross_segments,
                    ..own
                };
                let off = of(leaf, join) / fine - 1.;
                assert!(off.abs() < 1e-9, "{join}, {axial_segments}: {off:+e}");
            }
        }
        let rows = leaflets(Vec3::ZERO, Vec3::X, (p(0.01), None), 40, None);
        let shares: f64 = rows.map(|l| l.share.unwrap_or(1.).powi(2)).sum();
        let [blade, ..] = build_element(own).unwrap().parts().unwrap();
        let off = of(own, 0.01) / (shares * blade) - 1.;
        assert!(off.abs() < 0.01, "{off:+.4}");
    }
}
