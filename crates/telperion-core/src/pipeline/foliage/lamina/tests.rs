//! A leaf is as much leaf whatever mesh draws it, and so is its tree.
use super::*;
use crate::{
    pipeline::{
        self,
        foliage::{build_element, compound, CanopyParams, Element},
        Request,
    },
    presets::{Preset, CATALOGUE},
    Family,
};

fn meshed(p: ElementParams, axial_segments: u32, cross_segments: u32) -> ElementParams {
    ElementParams {
        axial_segments,
        cross_segments,
        ..p
    }
}

mod tip;

/// What the mesh of a blade draws inside its cut margin, and its stalk's
/// outline: taken triangle by triangle, apart from `Lamina::area`.
fn drawn(e: &Element) -> (f64, f64) {
    let a = e.anatomy.as_ref().unwrap();
    let peg = &e.positions[a.vertices.end..];
    let blade = inside(e, &e.indices[a.indices.clone()]);
    (blade, 2. * peg[0].x * peg[4].y)
}

/// What the triangles `of` a blade draw inside its cut margin.
fn inside(e: &Element, of: &[u32]) -> f64 {
    const PLACES: u32 = 24;
    let a = e.anatomy.as_ref().unwrap();
    let leaf = margin::outline(e.section_roundness, a.outline);
    let whole = margin::cuts(&leaf)[3] == 0.;
    let on = e.coords.as_chunks::<2>().0;
    let at = |i: u32| (f64::from(i) + 1. / 3.) / f64::from(PLACES);
    let mut blade = 0.;
    for t in of.as_chunks::<3>().0 {
        let [p, q, r] = t.map(|i| e.positions[i as usize]);
        let on = t.map(|i| on[i as usize]);
        let places = (0..PLACES).flat_map(|i| (0..PLACES - i).map(move |j| (at(i), at(j))));
        let inside = places.clone().filter(|(u, v)| {
            let [s, side] = margin::between(&on, [1. - u - v, *u, *v]).map(|v| v as f32);
            whole || margin::margin(s, side, &margin::ray_frame(s, side, &leaf), &leaf)[1] >= 0.
        });
        let share = inside.count() as f64 / places.count() as f64;
        blade += 0.5 * (q - p).cross(r - p).length() * share;
    }
    blade
}

/// Every flat leaf the presets have covers the area it is counted for, on
/// their own few sections as on many.
#[test]
fn a_leaf_covers_the_area_it_is_counted_for() {
    for &(_, name, _, _) in CATALOGUE {
        let p = Preset::from_id(name).unwrap().parameters().element;
        if p.section_roundness > 0. {
            continue;
        }
        for p in [p, meshed(p, p.axial_segments, 16), meshed(p, 40, 16)] {
            let e = build_element(p).unwrap();
            let (blade, stalk) = drawn(&e);
            let off = (blade + stalk) / e.leaf_area() - 1.;
            // Two columns cut a cupped blade short, the cherry's by 2.05 %.
            let most = if p.cross_segments == 2 { 0.022 } else { 0.012 };
            assert!(off.abs() < most, "{name}: {off:+.4} off");
        }
    }
}

/// A needle counts as the outline it shows on a scanner: its width at every
/// station, taken here from the outline alone.
#[test]
fn a_needle_counts_as_its_outline() {
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        let p = preset.parameters().element;
        let e = build_element(p).unwrap();
        const STATIONS: u32 = 100_000;
        let at = |i: u32| (f64::from(i) + 0.5) / f64::from(STATIONS);
        let width = |i| 2. * outline::half_width(&p, at(i), 0.);
        let blade = (0..STATIONS).map(width).sum::<f64>() / f64::from(STATIONS) * p.length;
        let off = (blade + drawn(&e).1) / e.leaf_area() - 1.;
        assert!(off.abs() < 0.003, "{preset:?}: {off:+.4} off");
    }
}

fn leaves(f: &Family) -> usize {
    let request = Request {
        leaves: true,
        ..Request::default()
    };
    let built = pipeline::build(f, request).unwrap();
    built.outputs.leaves.map_or(0, |l| l.retained)
}

/// How finely a leaf is drawn does not change how many a tree carries: over
/// the range of both mesh rows a tree of each kind of leaf keeps its count.
#[test]
fn a_tree_carries_as_many_leaves_whatever_their_mesh() {
    for preset in [
        Preset::NorwaySpruce,
        Preset::ScotsPine,
        Preset::JapaneseMaple,
        Preset::YoshinoCherry,
        Preset::EuropeanBeech,
        Preset::DatePalm,
    ] {
        let mut f = preset.parameters();
        f.age = f.age.min(15.);
        let own = f.element;
        let count = leaves(&f);
        assert!(count > 0, "{preset:?}");
        for (axial, cross) in [(2, 2), (3, 4), (9, 6), (20, 2), (20, 16), (64, 2)] {
            f.element = meshed(own, axial, cross);
            assert_eq!(leaves(&f), count, "{preset:?} at {axial} by {cross}");
        }
    }
    // Needles between one a bundle and two are longer on the same stalk.
    let mut f = Preset::ScotsPine.parameters();
    (f.age, f.canopy.leaflet_count) = (15., 1.3);
    f.element.connector_length *= 20.;
    let own = f.element;
    let count = leaves(&f);
    for (axial, cross) in [(2, 2), (9, 6), (20, 16)] {
        f.element = meshed(own, axial, cross);
        assert_eq!(leaves(&f), count, "needles at {axial} by {cross}");
    }
}

/// A compound leaf is as much leaf whatever mesh draws its blades, apart or
/// joined, and a join that has only begun takes nothing away.
#[test]
fn a_compound_leaf_is_as_much_leaf_whatever_its_mesh() {
    let own = Preset::YoshinoCherry.parameters().element;
    let area = |p: ElementParams, join: f64| {
        let canopy = CanopyParams {
            leaflet_count: 7.,
            leaflet_fan_arc: 250.,
            size_variation: 0.,
            leaflet_fan_spread: 1.,
            rachis_length: 0.1,
            leaflet_join: join,
            ..CanopyParams::default()
        };
        let e = compound(build_element(p).unwrap(), &p, &canopy, 7).unwrap();
        e.leaf_area()
    };
    for join in [0., 0.05, 0.5] {
        let count = area(own, join);
        for (axial, cross) in [(2, 2), (9, 6), (64, 16)] {
            let off = area(meshed(own, axial, cross), join) / count - 1.;
            assert!(off.abs() < 1e-9, "{join} at {axial} by {cross}: {off:+e}");
        }
    }
    let begun = area(own, 1e-6) / area(own, 0.) - 1.;
    assert!(begun.abs() < 0.01, "{begun:+.4}");
}

/// A leaflet's stalk that stands out of a narrow base is leaf too: the area
/// is that of the blade and the stalk laid over each other, taken here strip
/// by strip from what is drawn of the stalk.
#[test]
fn a_compound_leaf_counts_the_stalks_that_stand_out() {
    let f = Preset::ScotsPine.parameters();
    let (canopy, own) = (f.canopy, f.element);
    for (widest_at, base_fullness, tip_sharpness) in [(0.95, 8., own.tip_sharpness), (0.5, 8., 8.)]
    {
        let p = ElementParams {
            widest_at,
            base_fullness,
            tip_sharpness,
            curl: 0.,
            cup: 0.,
            ..own
        };
        let raw = build_element(p).unwrap();
        let e = compound(raw.clone(), &p, &canopy, 2).unwrap();
        let peg = &raw.positions[raw.anatomy.as_ref().unwrap().vertices.end..];
        let rod = &e.positions[e.positions.len() - peg.len()..];
        let (thick, long) = (2. * peg[0].x, (rod[9] - rod[8]).length());
        const STRIPS: u32 = 20_000;
        let each = (0..STRIPS).map(|i| {
            let t = (f64::from(i) + 0.5) / f64::from(STRIPS);
            let blade = 2. * outline::half_width(&p, t, 0.);
            blade.max(if t * p.length < long { thick } else { 0. })
        });
        let blade = each.sum::<f64>() / f64::from(STRIPS) * p.length;
        let all = 2. * blade + thick * (peg[9].y + canopy.rachis_length);
        let off = e.leaf_area() / all - 1.;
        assert!(off.abs() < 0.006, "widest at {widest_at}: {off:+.4}");
    }
}

/// A leaf of many lobes covers what it is counted for, whether its few
/// sections leave the lobes to the mask or its many follow them.
#[test]
fn a_leaf_of_many_lobes_is_as_much_leaf_on_few_sections() {
    let own = Preset::OregonWhiteOak.parameters().element;
    for (lobe_count, lobe_depth) in [(5, 0.05), (19, 0.05), (19, 0.8), (64, 0.8)] {
        let leaf = |sections| {
            let lobed = ElementParams {
                lobe_count,
                lobe_depth,
                ..own
            };
            build_element(meshed(lobed, sections, 16)).unwrap()
        };
        let area = leaf(3).leaf_area();
        for sections in [12, 40, 64] {
            let off = leaf(sections).leaf_area() / area - 1.;
            assert!(off.abs() < 1e-9, "{lobe_count} on {sections}: {off:+e}");
        }
        let (blade, stalk) = drawn(&leaf(64));
        let off = (blade + stalk) / area - 1.;
        assert!(off.abs() < 0.012, "{lobe_count} by {lobe_depth}: {off:+.4}");
    }
}

/// Fronds on a tree whose twigs bear nothing are drawn with their own blades,
/// joined or apart, however few of its apices stand one.
#[test]
fn a_frond_on_bare_twigs_keeps_its_own_element() {
    let drawn = |fronds: f64, join: f64| {
        let mut family = Preset::SilverBirch.parameters();
        family.age = 4.;
        let c = &mut family.canopy;
        (c.cauline, c.rosette_fronds) = (0., fronds);
        (c.leaflet_count, c.rachis_length, c.leaflet_join) = (5., 0.2, join);
        let request = Request {
            leaves: true,
            ..Request::default()
        };
        let (mut most, mut area) = (0., 0.);
        for seed in 0..6 {
            family.skeleton.seed = seed;
            let built = pipeline::build(&family, request).unwrap().outputs;
            let (e, placed) = (built.element.unwrap(), built.leaves.unwrap().instances);
            let sizes = placed.leaves.iter().map(|l| placed.reference.scale(*l));
            most = sizes.fold(most, f64::max);
            area = e.leaf_area();
        }
        (most, area)
    };
    for join in [0., 0.5] {
        let (few, whole) = (drawn(0.5, join), drawn(1., join));
        assert_eq!(few.1, whole.1, "{join}: another element");
        assert!(
            (few.0 / whole.0 - 1.).abs() < 0.3,
            "{join}: {few:?} for {whole:?}"
        );
    }
}

/// Where half the stems end in a frond and the twigs bear shoots, the one
/// element is a shoot, and a frond of it holds as much leaf as one of blades.
#[test]
fn a_frond_among_shoots_holds_its_own_leaf() {
    let birch = |seed: u32, fronds: f64| {
        let mut family = Preset::SilverBirch.parameters();
        (family.age, family.skeleton.seed) = (4., seed);
        let c = &mut family.canopy;
        (c.rosette_fronds, c.leaflet_count, c.rachis_length) = (fronds, 40., 0.2);
        family
    };
    let drawn = |family: &Family| {
        let request = Request {
            leaves: true,
            ..Request::default()
        };
        let built = pipeline::build(family, request).unwrap().outputs;
        let (e, placed) = (built.element.unwrap(), built.leaves.unwrap().instances);
        let sizes = placed.leaves.iter().map(|l| placed.reference.scale(*l));
        sizes.map(|size| size * size).sum::<f64>() * e.leaf_area()
    };
    let mut stood = 0;
    for seed in 0..12 {
        let mixed = birch(seed, 0.5);
        let tree = pipeline::executor::grow(&mixed).unwrap();
        let shoots = tree.expansion().unwrap().leaf_area().unwrap().unwrap();
        let held = drawn(&mixed) - shoots.drawn;
        // Half the trees draw no frond.
        if held < 0.01 * shoots.drawn {
            continue;
        }
        let mut alone = birch(seed, 1.);
        alone.canopy.cauline = 0.;
        let off = held / drawn(&alone) - 1.;
        assert!(off.abs() < 0.05, "{seed}: {off:+.3}");
        stood += 1;
    }
    assert!((3..12).contains(&stood), "{stood} trees stand a frond");
}

/// A lime's leaf and a redbud's, flat and curled, grown `cordation` back.
fn hearts(cordation: f64) -> [ElementParams; 3] {
    let lime = ElementParams {
        length: 0.07,
        width: 0.065,
        connector_length: 0.03,
        widest_at: 0.35,
        base_fullness: 0.5,
        tip_sharpness: 1.2,
        axial_segments: 8,
        cordation,
        ..ElementParams::default()
    };
    let curled = ElementParams {
        curl: 0.3,
        cup: 0.2,
        ..lime
    };
    let redbud = ElementParams {
        palmate: 1.,
        lobe_bluntness: 1.,
        width: 0.08,
        ..lime
    };
    [lime, curled, redbud]
}

#[test]
fn the_stalk_ends_at_the_top_of_the_notch_and_no_triangle_is_added() {
    for (heart, whole) in hearts(0.15).into_iter().zip(hearts(0.)) {
        let (e, was) = (build_element(heart).unwrap(), build_element(whole).unwrap());
        assert_eq!(e.indices, was.indices);
        let blade = e.anatomy.as_ref().unwrap().vertices.clone();
        let end = *e.positions.last().unwrap();
        assert!((end.y - heart.connector_length).abs() < 1e-7);
        // Where the blade's middle has the coordinate the notch ends at.
        let middle: Vec<_> = blade
            .filter(|&i| e.coords[2 * i + 1] == 0.)
            .map(|i| (f64::from(e.coords[2 * i]), e.positions[i]))
            .collect();
        let above = middle.iter().position(|(s, _)| *s > 0.15).unwrap();
        let ((s0, a), (s1, b)) = (middle[above - 1], middle[above]);
        let top = a + (b - a) * ((0.15 - s0) / (s1 - s0));
        let gap = (top - end).length() / heart.length;
        assert!(gap < 0.01, "{gap} of the leaf between stalk and blade");
    }
}

/// The mesh runs straight between its sections, and the stalk ends on it
/// however few they are and however far the blade bends.
#[test]
fn the_stalk_ends_on_the_mesh_of_a_curled_blade() {
    for axial_segments in [2, 3, 5, 12] {
        for cordation in [0.04, 0.15, 0.3] {
            for curl in [2., -2.] {
                let e = build_element(ElementParams {
                    axial_segments,
                    cordation,
                    curl,
                    ..hearts(0.)[0]
                })
                .unwrap();
                let a = e.anatomy.as_ref().unwrap();
                let middle = |r: &std::ops::Range<usize>| {
                    let i = (r.start + r.end) / 2;
                    (f64::from(e.coords[2 * i]), e.positions[i])
                };
                let sections: Vec<_> = a.sections.iter().map(middle).collect();
                let above = sections.iter().position(|(s, _)| *s > cordation).unwrap();
                let [(s, p), (t, q)] = [above - 1, above].map(|i| sections[i]);
                let top = p + (q - p) * ((cordation - s) / (t - s));
                let gap = (top - *e.positions.last().unwrap()).length() / hearts(0.)[0].length;
                assert!(gap < 1e-5, "{axial_segments} {cordation} {curl}: {gap}");
            }
        }
    }
}

/// However little leaf a pointed blade has, a step of the row changes no more
/// than a fiftieth of it, once the first hundredth has opened the notch.
#[test]
fn a_pointed_leaf_grows_broad_at_the_rate_of_its_own_area() {
    for (widest_at, base_fullness, tip_sharpness) in [
        (0.95, 8., 8.),
        (0.95, 2.5, 8.),
        (0.7, 8., 8.),
        (0.7, 4., 2.),
        (0.4, 8., 0.8),
        (0.4, 8., 8.),
    ] {
        let area = |step: u32| {
            let leaf = ElementParams {
                widest_at,
                base_fullness,
                tip_sharpness,
                cordation: 0.002 * f64::from(step),
                ..hearts(0.)[0]
            };
            build_element(leaf).unwrap().leaf_area()
        };
        let areas: Vec<_> = (5..=150).map(area).collect();
        let steps = areas.windows(2).map(|a| (a[1] / a[0] - 1.).abs());
        let most = steps.fold(0., f64::max);
        assert!(
            most < 0.02,
            "{widest_at} {base_fullness} {tip_sharpness}: {most}"
        );
    }
}

/// A leaflet's notch, not the bottom of its lobes, stands where its stalk is:
/// as far as it grows back, its tip draws in.
#[test]
fn a_notched_leaflet_stands_on_its_station() {
    let tips = |back: f64| -> Vec<Vec3> {
        let p = hearts(back)[0];
        let canopy = CanopyParams {
            leaflet_count: 3.,
            leaflet_fan_arc: 200.,
            size_variation: 0.,
            rachis_length: 0.08,
            ..CanopyParams::default()
        };
        let e = compound(build_element(p).unwrap(), &p, &canopy, 3).unwrap();
        let on = e.coords.as_chunks::<2>().0.iter().zip(&e.positions);
        on.filter(|(on, _)| **on == [1., 0.])
            .map(|(_, p)| *p)
            .collect()
    };
    let was = tips(0.);
    assert_eq!(was.len(), 3);
    for back in [0.12, 0.3] {
        for (was, now) in was.iter().zip(tips(back)) {
            let drawn_in = (*was - now).length() / hearts(0.)[0].length;
            assert!((drawn_in - back).abs() < 0.01, "{back}: {drawn_in}");
        }
    }
}

/// The rachis starts where the leaf's stalk ends, and each leaflet's own stalk
/// runs straight on from its station, though the curled blade's notch lies out
/// of the stalk's plane; so it is where the leaflets are one sheet.
#[test]
fn a_curled_compound_leafs_stalks_meet_end_to_end() {
    for (leaflet_join, curl) in [0., 0.002].into_iter().flat_map(|j| [(j, 0.4), (j, -2.)]) {
        let leaf = ElementParams {
            length: 0.07,
            width: 0.035,
            // Pointed, so that its stalk shows some way into it.
            base_fullness: 1.3,
            axial_segments: 2,
            cordation: 0.15,
            curl,
            cup: 0.,
            ..hearts(0.)[0]
        };
        let canopy = CanopyParams {
            leaflet_count: 3.,
            leaflet_join,
            leaflet_fan_arc: 200.,
            size_variation: 0.,
            rachis_length: 0.08,
            ..CanopyParams::default()
        };
        let base = build_element(leaf).unwrap();
        let end = *base.positions.last().unwrap();
        assert!(end.z.abs() > base.positions[base.anatomy.as_ref().unwrap().vertices.end].x);
        let e = compound(base, &leaf, &canopy, 3).unwrap();
        // The rachis and the leaflets' stalks come last, ten vertices each,
        // the two cap centres at the end; before them, unjoined, the leaflets.
        let rods: Vec<_> = e.positions[e.positions.len() - 40..].chunks(10).collect();
        let centre = |ring: &[Vec3]| ring.iter().fold(Vec3::ZERO, |sum, v| sum + *v) * 0.25;
        for rod in &rods {
            for (ring, cap) in [(&rod[..4], rod[8]), (&rod[4..8], rod[9])] {
                assert!(
                    (centre(ring) - cap).length() < 1e-7,
                    "{leaflet_join} {curl}: a cap off its ring"
                );
            }
        }
        assert!((rods[0][8] - end).length() < 1e-9, "{leaflet_join} {curl}");
        assert!((rods[0][9] - end - Vec3::Y * canopy.rachis_length).length() < 1e-9);
        for stalk in &rods[1..] {
            // Every leaflet lies in the leaf's own plane, at the rachis's height.
            for cap in [stalk[8], stalk[9]] {
                assert!(
                    (cap.z - end.z).abs() < 1e-9,
                    "{leaflet_join} {curl}: {cap:?}"
                );
            }
        }
    }
}

#[test]
fn a_needle_has_no_notch_and_a_scale_loses_it() {
    let grown = |p: ElementParams| {
        build_element(ElementParams {
            cordation: 0.2,
            ..p
        })
        .unwrap()
    };
    for id in ["norway-spruce", "scots-pine"] {
        let p = Preset::from_id(id).unwrap().parameters().element;
        assert_eq!(grown(p), build_element(p).unwrap(), "{id}");
    }
    let [leaf, ..] = hearts(0.);
    let card = ElementParams { card: true, ..leaf };
    assert_eq!(grown(card), build_element(card).unwrap());
    let notch = [0., 0.5, 1.].map(|scale_appress| {
        let e = grown(ElementParams {
            scale_appress,
            ..leaf
        });
        e.anatomy.unwrap().outline[10]
    });
    assert_eq!(notch, [0.2, 0.1, 0.]);
}

/// From afar a leaf keeps four triangles, and its first strip begins in a
/// point: that cuts hardly more from the lobes behind a stalk than from a leaf
/// without them.
#[test]
fn far_meshes_keep_the_lobes_behind_a_stalk() {
    let lost = |p: ElementParams| {
        let e = build_element(p).unwrap();
        let far = e.levels[0].indices.clone();
        assert_eq!(far.len(), 12);
        let far = inside(&e, &e.level_indices[far.start as usize..far.end as usize]);
        1. - far / inside(&e, &e.indices[e.anatomy.as_ref().unwrap().indices.clone()])
    };
    let leaves = |back| {
        let [entire, _, redbud] = hearts(back);
        let lime = ElementParams {
            serration_count: 30.,
            serration_depth: 0.3,
            ..entire
        };
        let plane = ElementParams {
            main_veins: 5.,
            lobe_depth: 0.33,
            lobe_bluntness: 0.,
            ..redbud
        };
        [entire, lime, redbud, plane]
    };
    // A pointed leaf grows broad with its notch, and then loses what a broad
    // leaf does.
    let along = |base_fullness: f64, cordation: f64| {
        lost(ElementParams {
            base_fullness,
            widest_at: 0.4,
            cordation,
            ..hearts(0.)[0]
        })
    };
    let broad = along(0.5, 0.);
    for back in [0.05, 0.1, 0.15, 0.2, 0.3] {
        for pointed in [1.3, 2.5] {
            let now = along(pointed, back);
            assert!(now < broad + 0.02, "{pointed} {back}: {now}, broad {broad}");
        }
    }
    let was = leaves(0.).map(lost);
    for back in [0.01, 0.03, 0.06, 0.1, 0.15, 0.2, 0.3] {
        for (now, was) in leaves(back).map(lost).into_iter().zip(was) {
            assert!(now < was + 0.02, "{back}: {now} of the leaf, {was} at 0");
        }
    }
}
