//! Joined leaflets whose blades grow back past their stalks.
use super::fan::MARGIN;
use super::*;
use crate::pipeline::foliage::{
    build_element, compound, levels::distance_to_triangle, steps::complete,
};
use std::ops::Range;

const LENGTH: f64 = 0.07;

/// A lime's leaf for a leaflet, flat or curled, grown `cordation` back.
fn heart(cordation: f64, curl: f64) -> ElementParams {
    ElementParams {
        length: LENGTH,
        width: 0.05,
        connector_length: 0.03,
        widest_at: 0.35,
        base_fullness: 0.5,
        tip_sharpness: 1.2,
        axial_segments: 8,
        cup: 0.5 * curl,
        curl,
        cordation,
        ..ElementParams::default()
    }
}

/// Five of them on a short midrib or a long one, that hang alike.
fn hand(join: f64, rachis_length: f64) -> CanopyParams {
    CanopyParams {
        leaflet_count: 5.,
        leaflet_fan_arc: 200.,
        leaflet_fan_spread: 1.,
        size_variation: 0.,
        scatter: 0.,
        rachis_length,
        leaflet_join: join,
        ..CanopyParams::default()
    }
}

fn leaf(leaf: ElementParams, p: &CanopyParams) -> Element {
    compound(build_element(leaf).unwrap(), &leaf, p, 5).unwrap()
}

/// The farthest a corner of either leaf's blades stands from the other's.
fn apart(a: &Element, b: &Element) -> f64 {
    let blades = |e: &Element| -> Vec<[Vec3; 3]> {
        let named = |i: &u32| e.coords[2 * *i as usize + 1] != 0. || e.coords[2 * *i as usize] > 0.;
        let each = e.indices.as_chunks::<3>().0.iter();
        let blade = each.filter(|t| t.iter().any(named));
        blade.map(|t| t.map(|i| e.positions[i as usize])).collect()
    };
    let (a, b) = (blades(a), blades(b));
    let far = |a: &[[Vec3; 3]], b: &[[Vec3; 3]]| {
        let off = |v: Vec3| {
            let each = b
                .iter()
                .map(|[p, q, r]| distance_to_triangle(v, *p, *q, *r));
            each.fold(f64::INFINITY, f64::min)
        };
        a.iter().flatten().map(|v| off(*v)).fold(0., f64::max)
    };
    far(&a, &b).max(far(&b, &a))
}

/// R1: the notch of a joined leaflet stands on its station.
#[test]
fn a_joined_leaflet_stands_on_its_notch() {
    for curl in [0., 0.3] {
        for back in [0., 0.04, 0.15, 0.3] {
            for join in [0.002, 0.1, 0.5] {
                let blade = build_element(heart(back, curl)).unwrap();
                let e = leaf(heart(back, curl), &hand(join, 0.1));
                // Each leaflet's middle at the notch, between the sections about it.
                let sections = &e.anatomy.as_ref().unwrap().sections;
                let up = |r: usize| f64::from(e.coords[2 * sections[r].start]);
                let at = f64::from(blade.basal());
                let r = (0..sections.len()).find(|&r| up(r) >= at).unwrap();
                assert!((up(r) - at).abs() < 1e-6, "no section at the notch");
                let middle = sections[r].clone().filter(|&i| e.coords[2 * i + 1] == 0.);
                let middle: Vec<_> = middle.map(|i| e.positions[i]).collect();
                let p = hand(join, 0.1);
                // A curled leaf's stalk ends as far out of its plane as its notch.
                let foot = *blade.positions.last().unwrap();
                for k in 0..5 {
                    let station = foot + Vec3::Y * (0.1 * station(k, 5, &p, None).0);
                    let near = middle.iter().map(|v| v.distance(station));
                    let near = near.fold(f64::INFINITY, f64::min) / LENGTH;
                    assert!(near < 1e-3, "{back} {join} {curl}, leaflet {k}: {near}");
                }
            }
        }
    }
}

/// R2: the least join is the separate leaflets, and with a notch the leaf is
/// theirs until the join passes it. From there on neither row leaps.
#[test]
fn a_join_and_a_notch_begin_by_degree() {
    for curl in [0., 0.3] {
        let at = |back: f64, join: f64| leaf(heart(back, curl), &hand(join, 0.02));
        for back in [0., 0.01, 0.15, 0.3] {
            let (none, least) = (at(back, 0.), at(back, 0.002));
            let off = apart(&none, &least) / LENGTH;
            assert!(off < 1e-3, "{back} back, curled {curl}: {off}");
            let area = least.leaf_area() / none.leaf_area() - 1.;
            assert!(area.abs() < 1e-3, "{back} back, curled {curl}: {area:+}");
        }
        // A hundredth of either row: a separate leaflet's notch moves it by 0.045.
        let pairs = [
            ([0.15, 0.145], [0.15, 0.155]),
            ([0.15, 0.2], [0.15, 0.21]),
            ([0.3, 0.38], [0.3, 0.39]),
            ([0., 0.2], [0.01, 0.2]),
            ([0.14, 0.15], [0.15, 0.15]),
        ];
        for (a, b) in pairs {
            let off = apart(&at(a[0], a[1]), &at(b[0], b[1])) / LENGTH;
            assert!(off < 0.05, "{a:?} to {b:?}, curled {curl}: {off}");
        }
    }
}

/// The lobes behind the stalks stay free and keep their notch, and the leaf is
/// closed between the rest of its ribs and the fork.
#[test]
fn it_joins_from_the_notch_on() {
    let e = leaf(heart(0.15, 0.), &hand(0.5, 0.02));
    assert!((e.basal() - 0.15).abs() < 1e-6);
    let sections = &e.anatomy.as_ref().unwrap().sections;
    let corners = |r: &Range<usize>| (e.coords[2 * r.start], r.len());
    let each: Vec<_> = sections.iter().map(corners).collect();
    // Four seams named once, where neighbours share them.
    let apart = each.iter().find(|(t, _)| *t > 0.).unwrap().1;
    for (t, n) in each {
        match t {
            t if t > 0. && t <= 0.15 => assert_eq!(n, apart, "at {t}"),
            t if (0.25..=0.5).contains(&t) => assert_eq!(n, apart - 4, "at {t}"),
            _ => {}
        }
    }
}

/// A joined leaf is as much leaf whatever mesh draws its notches.
#[test]
fn a_notched_joined_leaf_counts_the_same_whatever_its_mesh() {
    for join in [0.1, 0.3, 0.6] {
        let of = |axial_segments: u32, cross_segments: u32| {
            let blade = ElementParams {
                axial_segments,
                cross_segments,
                ..heart(0.2, 0.3)
            };
            leaf(blade, &hand(join, 0.02)).leaf_area()
        };
        let off = of(3, 2) / of(24, 8) - 1.;
        // Corners are stored in 32 bits, and the notch's place is read from them.
        assert!(off.abs() < 1e-7, "{join}: {off:+e}");
    }
}

/// The margin that cuts the notch cuts no hole in the closed part, and the leaf
/// is counted as what it leaves, its stalks with it. A drip tip that the join
/// fades is counted as far as it is drawn, once.
#[test]
fn the_notch_cuts_the_lobes_and_not_the_sheet() {
    let tips = [0., 0.3].map(|tip| [0.05, 0.15, 0.3].map(|back| (tip, back)));
    for (acumination, back) in tips.into_iter().flatten() {
        for join in [0.1, 0.2, 0.3, 0.5, 0.8] {
            let blade = ElementParams {
                axial_segments: 24,
                cross_segments: 8,
                acumination,
                ..heart(back, 0.)
            };
            let e = leaf(blade, &hand(join, 0.001));
            let cut = Cut::of(&e).unwrap();
            let sheet = e.anatomy.as_ref().unwrap().vertices.end as u32;
            let blades = e.indices.as_chunks::<3>().0.iter().copied();
            let blades: Vec<_> = blades.filter(|t| t.iter().all(|&i| i < sheet)).collect();
            let closed = back + f64::min(back, MARGIN)..join;
            for t in &blades {
                let on = t.map(|i| [0, 1].map(|k| f64::from(e.coords[2 * i as usize + k])));
                let middle = [0, 1].map(|k| (on[0][k] + on[1][k] + on[2][k]) / 3.);
                let hole = closed.contains(&middle[0]) && !cut.holds(middle);
                assert!(!hole, "{back} back, joined {join}: a hole at {middle:?}");
            }
            let blades = blades.as_flattened();
            let drawn = e.surface_of(blades) / (1. + cut.spill(&e, blades));
            let more = e.leaf_area() / drawn - 1.;
            // The tip is counted straight between whole and gone, and fades so
            // that it may show a little more leaf on the way.
            let least = if acumination > 0. { -0.02 } else { 0. };
            assert!(
                (least..0.02).contains(&more),
                "{acumination}, {back}, {join}: {more:+}"
            );
        }
    }
}

/// A leaflet beside a spine has no neighbour to join, so without a notch its
/// levels are those of the free leaf: none takes corners that stay in place.
#[test]
fn a_joined_leaflet_beside_a_spine_shares_its_corners() {
    let p = CanopyParams {
        leaflet_count: 2.,
        leaflet_fan_spread: 0.,
        acanthophylls: 1.,
        acanthophyll_length: 0.03,
        ..hand(0.5, 0.1)
    };
    let own = heart(0., 0.);
    let e = compound(build_element(own).unwrap(), &own, &p, 2).unwrap();
    let [sheet, free] = [true, false].map(|sheet| complete(e.clone(), 1, sheet));
    assert!(
        sheet.positions.len() > e.positions.len(),
        "no level is widened"
    );
    assert_eq!(sheet.positions, free.positions);
    assert_eq!(sheet.coords, free.coords);
    assert_eq!(sheet.level_indices, free.level_indices);
}
