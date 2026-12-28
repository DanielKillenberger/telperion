use super::*;
use crate::{
    pipeline::{self, executor, FieldRequest, Request},
    presets::Preset,
};

fn sample() -> (ElementParams, CanopyParams) {
    let e = ElementParams {
        length: 0.034,
        width: 0.014,
        connector_length: 0.022,
        axial_segments: 10,
        ..ElementParams::default()
    };
    let p = CanopyParams {
        leaflet_count: 26.,
        rachis_length: 0.26,
        pinna_continuation: 1.,
        ..CanopyParams::default()
    };
    (e, p)
}

#[test]
fn pinna_walk_retains_the_midrib_and_continuously_opens_pairs() {
    let (leaf, mut p) = sample();
    let raw = executor::element(leaf).unwrap();
    let a = raw.anatomy.as_ref().unwrap();
    let first = a.vertices.end;
    let mut last = 0.;
    for step in 1..=512 {
        p.pinna_continuation = step as f64 / 512.;
        let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        assert_eq!(e.levels.len(), raw.levels.len());
        assert_eq!(e.indices.len(), raw.indices.len() + 8 * 24);
        assert_eq!(e.positions[0], raw.positions[0]);
        let offset = 2 * first;
        let reach = e.coords[offset + 10] as f64;
        assert!(reach > 0. && reach < p.pinna_continuation * leaf.width / 0.068);
        assert!(e.coords[offset + 3].abs() < p.pinna_continuation as f32);
        // caster_shape expands all tissue through the last nonzero pair.
        let proxy = e.coords.len() - raw.coords.len();
        let tip = proxy + offset;
        let last_uv = e.coords.chunks_exact(2).rposition(|uv| uv != [0.; 2]);
        assert_eq!(last_uv, Some(tip / 2 - 1));
        if step == 512 {
            assert!(e.coords[..offset].iter().all(|&x| x == 0.));
            assert!(e.coords[proxy..tip - 1].iter().all(|&x| x == 0.));
            assert_eq!(e.coords[tip - 1], f32::EPSILON);
        }
        let mut previous = f64::INFINITY;
        for pair in e.positions[first..first + 96].chunks_exact(12) {
            let t = (pair[0].y - raw.positions[0].y) / leaf.length;
            assert!((0.0..1.0).contains(&t));
            assert_eq!(pair[0], pair[6]);
            assert!(pair[5].x < 0. && pair[11].x > 0.);
            let length = (pair[5] - pair[0]).length();
            assert!(length < previous);
            previous = length;
        }
        let length = (e.positions[first + 5] - e.positions[first]).length();
        assert!(length > last && length - last <= leaf.width / 512.);
        last = length;
    }
    for fraction in [1e-14, 1e-9, 1e-5, 0.5, 1.] {
        p.pinna_continuation = fraction;
        for fan in [0., 1.] {
            p.leaflet_fan_spread = fan;
            let e = divide(raw.clone(), &leaf, &p, 26).unwrap();
            e.validate().unwrap();
            assert_eq!(e.levels.len(), raw.levels.len());
            let lo = &e.levels[0].indices;
            let max = e.indices.iter().copied().max().unwrap();
            assert!(e.level_indices[lo.start as usize..lo.end as usize]
                .iter()
                .all(|&v| v > max));
        }
    }
}

#[test]
fn pinna_birth_and_real_index_limit() {
    let (mut leaf, p) = sample();
    leaf.width = 0.015;
    for delta in [-1e-7, 0., 1e-7, 0.01] {
        leaf.length = 0.04 + delta;
        let raw = executor::element(leaf).unwrap();
        let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        let first = raw.anatomy.unwrap().vertices.end;
        if e.indices.len() > raw.indices.len() + 8 * 24 {
            let end = first + 96;
            assert!((e.positions[end + 5] - e.positions[end]).length() <= delta * 2.);
        } else {
            assert!(delta <= 1e-7);
        }
    }
    leaf.length = 1000.;
    leaf.width = 0.0001;
    let raw = executor::element(leaf).unwrap();
    assert!(raw.levels.len() >= 3);
    for count in [4, 26] {
        // Four fit separately, but their joined middle and fine lists do not.
        assert!(matches!(
            divide(raw.clone(), &leaf, &p, count),
            Err(Error::Memory { store: STORE, needed }) if needed > u32::MAX as u64 * 4
        ));
    }
}

#[test]
fn pinna_margin_cutout_fades_with_the_parent_lamina() {
    let (mut leaf, mut p) = sample();
    leaf.length = 0.36;
    leaf.width = 0.056;
    leaf.base_fullness = 3.;
    leaf.serration_count = 96.;
    leaf.serration_depth = 1.;
    leaf.lobe_depth = 0.5;
    leaf.palmate = 0.25;
    let raw = executor::element(leaf).unwrap();
    for d in [0.25, 0.5, 1.] {
        p.pinna_continuation = d;
        let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        let keep = (1. - d) as f32;
        assert_eq!(
            e.anatomy.unwrap().outline[4..7],
            [0.5 * keep, 0.25 * keep, keep]
        );
    }
}

#[test]
fn pinna_carried_and_rosette_use_the_same_sites_and_planned_geometry() {
    let _turn = crate::one_tree::turn();
    for preset in [Preset::YoshinoCherry, Preset::DatePalm] {
        let mut f = preset.parameters();
        let rose = preset == Preset::DatePalm;
        f.age = if rose { 13. } else { 8. };
        f.skeleton.seed = 1;
        f.canopy.acanthophylls = 0.;
        f.canopy.leaflet_count = if rose { 92. } else { 26. };
        f.canopy.rachis_length = if rose { 2.7 } else { 0.26 };
        if rose {
            f.canopy.rosette_fronds = 24.;
            f.canopy.skirt_fronds = 4.;
        } else {
            f.element = sample().0;
        }
        let request = Request {
            curve: true,
            leaves: true,
            motion: true,
            field: Some(FieldRequest {
                n: 12,
                limb_order: None,
            }),
            ..Request::default()
        };
        let zero = pipeline::build(&f, request).unwrap().outputs;
        if !rose {
            f.canopy.pinna_continuation = 1e-8;
            let tiny = pipeline::build(&f, request).unwrap().outputs;
            let base = zero.plan.as_ref().unwrap().blade;
            assert!((tiny.plan.unwrap().blade - base).abs() < 1e-8);
            assert_eq!(
                tiny.leaves.unwrap().instances.leaves,
                zero.leaves.as_ref().unwrap().instances.leaves
            );
        }
        f.canopy.pinna_continuation = 1.;
        let active = pipeline::build(&f, request).unwrap().outputs;
        let blade = active.element.as_ref().unwrap();
        blade.validate().unwrap();
        assert!(
            blade.indices.len() > zero.element.as_ref().unwrap().indices.len(),
            "{preset:?}"
        );
        assert!(blade.levels.len() > 1);
        let sites = active.leaves.unwrap().instances;
        assert!(!sites.leaves.is_empty());
        let old = zero.leaves.unwrap().instances;
        assert_eq!(old.leaves.len(), sites.leaves.len());
        if !rose {
            assert_eq!(old.leaves, sites.leaves);
        }
        assert_eq!(
            active.motion.unwrap().foliage_limbs,
            zero.motion.unwrap().foliage_limbs
        );
        let direct = executor::grow(&f).unwrap().expansion().unwrap();
        assert_eq!(direct.element(), blade);
        let only = pipeline::build(
            &f,
            Request {
                field: request.field,
                ..Request::default()
            },
        )
        .unwrap()
        .outputs;
        assert_eq!(only.plan.unwrap().total, active.plan.unwrap().total);
        if rose {
            for (cauline, spines, years) in [(1., 0., 0.), (0., 2., 0.), (0., 0., 30.)] {
                f.canopy.cauline = cauline;
                f.canopy.acanthophylls = spines;
                f.canopy.frond_establishment = years;
                let x = executor::grow(&f).unwrap().expansion().unwrap();
                assert!(x.element().indices.len() < blade.indices.len());
            }
        }
    }
}

#[test]
fn pinna_fern_pairs_reflect_across_the_axis_with_consistent_winding() {
    let mut f = Preset::DatePalm.parameters();
    let e = &mut f.element;
    e.length = 0.36;
    e.width = 0.056;
    e.serration_depth = 0.;
    (e.tip_sharpness, e.base_fullness) = (1.6, 0.85);
    let p = &mut f.canopy;
    p.acanthophylls = 0.;
    p.pinna_continuation = 1.;
    let raw = executor::element(*e).unwrap();
    let leaf = divide(raw, e, p, 1).unwrap();
    let first = leaf.anatomy.as_ref().unwrap().vertices.end - 20 * 12;
    leaf.validate().unwrap();
    let mirror = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
    for (i, pair) in leaf.positions[first..first + 20 * 12]
        .chunks_exact(12)
        .enumerate()
    {
        for (left, right) in [0, 2, 1, 4, 3, 5].into_iter().enumerate() {
            assert!(mirror(pair[left]).distance(pair[6 + right]) < 1e-10);
        }
        let base = first + i * 12;
        let mut normals = [Vec3::ZERO; 12];
        let start = leaf.anatomy.as_ref().unwrap().indices.end - (20 - i) * 24;
        for tri in leaf.indices[start..start + 24].chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| leaf.positions[i as usize]);
            let face = (b - a).cross(c - a);
            assert!(face.z > 0.);
            for &v in tri {
                normals[v as usize - base] += face;
            }
        }
        for (left, right) in [0, 2, 1, 4, 3, 5].into_iter().enumerate() {
            assert!(mirror(normals[left]).distance(normals[6 + right]) < 1e-12);
            let uv = |j| &leaf.coords[2 * (base + j)..2 * (base + j + 1)];
            assert_eq!(uv(left), uv(6 + right));
        }
    }
}

/// A male fern's leaflet, its small blades blunt, toothed and joined.
fn fern(join: f64) -> (ElementParams, CanopyParams) {
    let e = ElementParams {
        length: 0.135,
        width: 0.033,
        connector_length: 0.001,
        widest_at: 0.5,
        base_fullness: 0.2,
        tip_sharpness: 0.1,
        cup: 0.03,
        serration_count: 40.,
        serration_depth: 1.,
        axial_segments: 13,
        ..ElementParams::default()
    };
    let p = CanopyParams {
        rosette_fronds: 12.,
        cauline: 0.,
        leaflet_count: 70.,
        rachis_length: 0.8,
        pinna_continuation: 1.,
        leaflet_taper: 0.42,
        leaflet_establishment: 0.16,
        leaflet_decline: 0.95,
        leaflet_join: join,
        ..CanopyParams::default()
    };
    (e, p)
}

/// The pair number follows from the leaflet's length over its width: the 8
/// of a broad leaflet and a male fern's own 13 to 14, by one law.
#[test]
fn small_leaflets_number_follows_from_their_own_spacing() {
    for (width, pairs) in [(0.054, 8), (0.033, 13), (0.031, 14)] {
        let (mut leaf, mut p) = fern(0.);
        leaf.width = width;
        (leaf.serration_depth, leaf.tip_sharpness, leaf.base_fullness) = (0., 1.6, 0.85);
        p.leaflet_decline = 0.;
        let raw = executor::element(leaf).unwrap();
        let blade = raw.anatomy.as_ref().unwrap().vertices.end;
        let e = divide(raw, &leaf, &p, 1).unwrap();
        // The two ends are widened by two vertices each (`ends`).
        let own = e.anatomy.unwrap().vertices.end - blade - 4;
        assert_eq!(own, 12 * pairs, "{width}");
    }
}

/// Every step of a joined, toothed leaflet keeps its area, and each finer
/// one strays less and draws more.
#[test]
fn a_joined_leaflets_steps_still_look_like_it() {
    for join in [0.001, 0.25, 0.95] {
        let (leaf, p) = fern(join);
        let raw = executor::element(leaf).unwrap();
        let slots = raw.levels.len();
        let e = divide(raw, &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        assert_eq!(e.levels.len(), slots + 1, "one step more than the leaf");
        let area = |r: &std::ops::Range<u32>| -> f64 {
            let list = &e.level_indices[r.start as usize..r.end as usize];
            let each = list.chunks_exact(3).map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
                (b - a).cross(c - a).z.abs()
            });
            each.sum()
        };
        let whole = area(&e.levels.last().unwrap().indices);
        for l in &e.levels {
            let share = area(&l.indices) / whole;
            println!(
                "join {join} dev {:.5} tris {} share {share:.3}",
                l.deviation,
                l.indices.len() / 3
            );
            assert!((0.7..1.15).contains(&share), "{share}");
        }
    }
}

/// The third division comes by degree: the leaflet's area never jumps on the
/// way, a blade fills the room beside it where a weak undivided one leaves it
/// open, and every step still keeps the leaflet's area.
#[test]
fn a_third_division_comes_by_degree_and_fills_its_leaflet() {
    let at = |division: f64| {
        let (mut leaf, mut p) = fern(0.05);
        leaf.serration_depth = 0.;
        p.leaflet_establishment = 0.5;
        p.pinna_continuation = division;
        let e = divide(executor::element(leaf).unwrap(), &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        e
    };
    let area = |e: &Element| projected(e, e.anatomy.as_ref().unwrap().indices.end);
    let first = area(&at(1.));
    let mut last = first;
    for step in 1..=50 {
        let next = area(&at(1. + step as f64 / 50.));
        assert!((next / last - 1.).abs() < 0.06, "{step}: {last} to {next}");
        last = next;
    }
    println!("area {first} to {last}");
    let e = at(2.);
    assert!(e.indices.len() > 2 * at(1.).indices.len());
    for l in &e.levels {
        let list = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
        let each = list.chunks_exact(3).map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
            (b - a).cross(c - a).z.abs()
        });
        let share = each.sum::<f64>() / last;
        println!(
            "dev {:.5} tris {} share {share:.3}",
            l.deviation,
            list.len() / 3
        );
        assert!((0.7..1.15).contains(&share), "{share}");
    }
}

/// A small leaflet that divides again fills the room beside it, but for one
/// laid before its axis had its strength: that is as slim as it is short.
#[test]
fn a_small_leaflet_laid_early_is_as_slim_as_it_is_short() {
    // Each blade's length and mean breadth.
    let blades = |taper: f64| {
        let (mut leaf, mut p) = fern(0.);
        leaf.serration_depth = 0.;
        (p.leaflet_establishment, p.leaflet_taper) = (0.5, taper);
        p.pinna_continuation = 2.;
        let raw = executor::element(leaf).unwrap();
        let first = raw.anatomy.as_ref().unwrap().vertices.end as u32;
        let e = divide(raw, &leaf, &p, 1).unwrap();
        // Its first and last vertex are its foot and its tip.
        let mut all: Vec<(u32, u32, f64)> = Vec::new();
        for t in e.indices.chunks_exact(3).filter(|t| t[0] >= first) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
            let area = 0.5 * (b - a).cross(c - a).length();
            let (low, high) = (*t.iter().min().unwrap(), *t.iter().max().unwrap());
            match all.last_mut().filter(|blade| low <= blade.1) {
                Some(blade) => *blade = (blade.0.min(low), blade.1.max(high), blade.2 + area),
                None => all.push((low, high, area)),
            }
        }
        let shape = |(foot, tip, area): (u32, u32, f64)| {
            let length = e.positions[foot as usize].distance(e.positions[tip as usize]);
            (length, area / length)
        };
        all.into_iter().map(shape).collect::<Vec<_>>()
    };
    let (even, tapered) = (blades(0.), blades(0.7));
    assert_eq!(even.len(), tapered.len());
    let share = |k: usize| (tapered[k].0 / even[k].0, tapered[k].1 / even[k].1);
    assert!(share(0).0 < 0.45, "{:?}", share(0));
    for k in 0..even.len() {
        let (length, breadth) = share(k);
        assert!((length - breadth).abs() < 0.01, "{k}: {length} {breadth}");
    }
}

/// However short the join, the webs close: over the joined share two
/// neighbours have one margin, drawn once, at every step near the eye. Such a
/// rank is one sheet whose tips read one reach, which the renderer keeps in
/// shape instead of turning each blade its own way.
#[test]
fn joined_small_leaflets_are_one_closed_sheet() {
    for join in [0.001, 0.05, 0.25, 0.95] {
        let (leaf, p) = fern(join);
        let raw = executor::element(leaf).unwrap();
        let blade = raw.anatomy.as_ref().unwrap().vertices.end as u32 + 4;
        let e = divide(raw, &leaf, &p, 1).unwrap();
        let own = blade..e.anatomy.as_ref().unwrap().vertices.end as u32;
        let level = &e.levels.last().unwrap().indices;
        let list = &e.level_indices[level.start as usize..level.end as usize];
        // Union the small blades by the vertices their triangles share.
        let mut of: Vec<u32> = (0..e.positions.len() as u32).collect();
        let root = |of: &[u32], mut i: u32| {
            while of[i as usize] != i {
                i = of[i as usize];
            }
            i
        };
        for t in list.chunks_exact(3).filter(|t| own.contains(&t[0])) {
            for &v in &t[1..] {
                let (a, b) = (root(&of, t[0]), root(&of, v));
                of[b as usize] = a;
            }
        }
        let tips: Vec<u32> = (own.clone().filter(|&v| list.contains(&v)))
            .filter(|&v| e.coords[2 * v as usize] > 0. && e.coords[2 * v as usize + 1] == 0.)
            .collect();
        let sheets: std::collections::HashSet<_> = tips.iter().map(|&v| root(&of, v)).collect();
        assert_eq!((tips.len(), sheets.len()), (26, 2), "{join}");
        let reach = |v: &u32| e.coords[2 * *v as usize];
        assert!(tips.iter().all(|v| reach(v) == reach(&tips[0])), "{join}");
    }
}

/// A blade whose outline is widest past its outer third has its two plain
/// rows inside the rows it has.
#[test]
fn a_wedge_shaped_leaflet_divides() {
    for fullness in [4., 8.] {
        for join in [0., 0.05, 0.25] {
            let (mut leaf, mut p) = fern(join);
            (leaf.widest_at, leaf.base_fullness) = (2. / 3., fullness);
            (leaf.tip_sharpness, leaf.serration_depth) = (1.6, 0.);
            p.leaflet_decline = 0.;
            let raw = executor::element(leaf).unwrap();
            let e = divide(raw, &leaf, &p, 1).unwrap();
            e.validate().unwrap();
        }
    }
}

/// The join draws the small blades' web by degree: the leaflet's area moves
/// with it and never jumps, from no join and as a pair comes out.
#[test]
fn the_join_and_a_new_pair_move_the_leaflet_by_degree() {
    let drawn = |width: f64, join: f64| {
        let (mut leaf, p) = fern(join);
        leaf.width = width;
        // Two crossings of a tooth's row would move the outline's samples.
        leaf.serration_depth = 0.;
        let e = divide(executor::element(leaf).unwrap(), &leaf, &p, 1).unwrap();
        projected(&e, e.anatomy.as_ref().unwrap().indices.end)
    };
    let mut last = drawn(0.033, 0.);
    for step in 1..=95 {
        let next = drawn(0.033, step as f64 / 100.);
        assert!(
            (next / last - 1.).abs() < 0.06,
            "join {step}: {last} to {next}"
        );
        last = next;
    }
    // `q` crosses 13 where three lengths over the width are 12.
    let width = 3. * 0.135 / 12.;
    let (few, many) = (drawn(width * 1.00001, 0.25), drawn(width * 0.99999, 0.25));
    assert!((few / many - 1.).abs() < 1e-3, "{few} to {many}");
}

#[test]
fn pinna_filter_conserves_projected_area_across_spray_grouping() {
    use pipeline::grow::{build_composite_spray, spray::element_optical_area};

    let traits = Preset::YoshinoCherry.parameters().traits.to_traits();
    let (mut leaf, mut p) = sample();
    p.leaflet_count = 2.;
    let count = super::super::hand(&p, &leaf).unwrap().0.leaflet_count as usize;
    for width in [0.008, 0.023] {
        leaf.width = width;
        let raw = executor::element(leaf).unwrap();
        let a = raw.anatomy.as_ref().unwrap();
        let whole = super::super::compound(raw.clone(), &leaf, &p, count).unwrap();
        let area = element_optical_area(&whole);
        for d in [0.0001, 0.5, 1.] {
            p.pinna_continuation = d;
            let single = divide(raw.clone(), &leaf, &p, 1).unwrap();
            let detailed = projected(&single, single.anatomy.as_ref().unwrap().indices.end);
            let start = single.positions.len() - raw.positions.len();
            let mut proxy = raw.clone();
            proxy.positions.copy_from_slice(&single.positions[start..]);
            let filtered = projected(&proxy, a.indices.end);
            assert!((filtered / detailed - 1.).abs() < 1e-8);
            for ratio in [7.49, 7.51] {
                let spray = |b| {
                    build_composite_spray(
                        b,
                        ratio * area,
                        &traits,
                        &leaf,
                        &CanopyParams::default(),
                        Some(area),
                    )
                    .unwrap()
                };
                let (control, run) = spray(whole.clone());
                let divided = divide(raw.clone(), &leaf, &p, count).unwrap();
                let stride = divided.positions.len();
                let pins = a.vertices.end..divided.anatomy.as_ref().unwrap().vertices.end;
                let (active, drawn) = spray(divided);
                active.validate().unwrap();
                assert_eq!(run, drawn);
                assert_eq!(control.levels.len(), active.levels.len());
                assert!(active.indices.len() > control.indices.len());
                if ratio > 7.5 && run.seats().count() == 0 {
                    let copies = *active.indices.iter().max().unwrap() as usize / stride + 1;
                    assert!(copies > 1);
                    let mut seen = vec![false; copies];
                    for &idx in &active.indices {
                        let i = idx as usize;
                        seen[i / stride] |= pins.contains(&(i % stride));
                    }
                    assert!(seen.into_iter().all(|hit| hit));
                }
            }
        }
    }
}

#[test]
fn fern_axis_has_width_from_petiole_through_terminal_pair() {
    let f = Preset::DatePalm.parameters();
    for (width, teeth, fullness) in [(0.032, 40., 0.85), (0.056, 96., 0.85), (0.056, 96., 3.)] {
        let leaf = ElementParams {
            width,
            length: 0.36,
            base_fullness: fullness,
            serration_count: teeth,
            serration_depth: 1.,
            ..f.element
        };
        let raw = executor::element(leaf).unwrap();
        let blade = raw.anatomy.as_ref().unwrap().vertices.end;
        let radius = raw.positions[blade].x;
        let base = raw.positions[0].y;
        let tip = raw.positions[blade - 1].y;
        for d in [f64::MIN_POSITIVE, 0.001, 0.5, 1.] {
            let p = CanopyParams {
                pinna_continuation: d,
                acanthophylls: 0.,
                ..f.canopy
            };
            let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
            e.validate().unwrap();
            // Intersect the actual faces of the axis, excluding pinnules.
            // Include the two point fans where the old axis disappeared.
            for step in 0..=512 {
                let t = step as f64 / 512.;
                let y = base * (1. - t) + tip * t;
                let (mut lo, mut hi) = (0_f64, 0_f64);
                for tri in e.indices.chunks_exact(3) {
                    if !tri.iter().any(|&i| (i as usize) < blade) {
                        continue;
                    }
                    for k in 0..3 {
                        let a = e.positions[tri[k] as usize];
                        let b = e.positions[tri[(k + 1) % 3] as usize];
                        if a.y == b.y || !(a.y.min(b.y)..=a.y.max(b.y)).contains(&y) {
                            continue;
                        }
                        let x = a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y));
                        lo = lo.min(x);
                        hi = hi.max(x);
                    }
                }
                let half = hi.min(-lo);
                assert!(
                    half + 1e-10 >= 0.5 * d * radius,
                    "fern width={width}, d={d}, t={t}, half-width={half}"
                );
            }
        }
    }
}

/// A closed leaflet whose blades divide again by `lobed`.
fn lobed(lobed: f64) -> (Element, CanopyParams) {
    let (leaf, mut p) = sample();
    p.rosette_fronds = 1.;
    p.leaflet_join = 0.1;
    p.pinna_continuation = 1. + lobed;
    let raw = executor::element(leaf).unwrap();
    (divide(raw, &leaf, &p, 1).unwrap(), p)
}

#[test]
fn a_leaflet_that_divides_twice_has_a_step_that_keeps_its_lobes() {
    let (whole, _) = lobed(0.);
    let (e, _) = lobed(1.);
    e.validate().unwrap();
    assert_eq!(e.levels.len(), whole.levels.len() + 1);
    let steps: Vec<_> = (e.levels.iter())
        .map(|l| (l.indices.len(), l.deviation))
        .collect();
    let falls = |w: &[(usize, f64)]| w[0].0 < w[1].0 && w[0].1 > w[1].1;
    assert!(steps.windows(2).all(falls), "{steps:?}");
    // The lobes halve the finest and stray far less than the blades without.
    let [.., plain, lobes, finest] = steps[..] else {
        panic!("{steps:?}")
    };
    assert!(2 * lobes.0 < finest.0 + finest.0 / 10, "{steps:?}");
    assert!(3. * lobes.1 < plain.1, "{steps:?}");
}

#[test]
fn every_blade_of_a_step_ends_at_its_own_tip() {
    // By that corner the renderer knows which leaf a step's blades are of.
    let (e, _) = lobed(1.);
    let count = e.levels.len();
    let shared: std::collections::BTreeSet<_> = e.indices.iter().collect();
    for level in &e.levels[count - 4..count - 1] {
        let range = level.indices.start as usize..level.indices.end as usize;
        let mut groups: Vec<std::collections::BTreeSet<u32>> = Vec::new();
        for t in e.level_indices[range].chunks_exact(3) {
            let mut joined: std::collections::BTreeSet<u32> = t.iter().copied().collect();
            groups.retain(|g| {
                let apart = g.is_disjoint(&joined);
                if !apart {
                    joined.extend(g);
                }
                apart
            });
            groups.push(joined);
        }
        assert!(groups.iter().all(|g| g.iter().any(|i| shared.contains(i))));
    }
}

#[test]
fn a_leaflet_bears_more_blades_by_degree() {
    let (leaf, mut p) = sample();
    let raw = executor::element(leaf).unwrap();
    assert_eq!(raw.anatomy.as_ref().unwrap().blades, 1.);
    let mut last = 1.;
    for step in 1..=64 {
        p.pinna_continuation = step as f64 / 64.;
        let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
        let blades = e.anatomy.unwrap().blades;
        assert!(blades > last && blades < last + 0.5, "{step}: {blades}");
        last = blades;
    }
}

#[test]
fn a_blades_own_corners_lie_with_it() {
    // `telperion/three` numbers the blades by the corners the finest step
    // draws: a new one begins where a triangle lies past all before it.
    let ((leaf, _), (_, mut p)) = (sample(), lobed(1.));
    p.leaflet_join = 0.;
    let e = divide(executor::element(leaf).unwrap(), &leaf, &p, 1).unwrap();
    let (mut starts, mut last) = (vec![0], None);
    for t in e.indices.chunks_exact(3) {
        let low = *t.iter().min().unwrap();
        if let Some(last) = last.filter(|&last| low > last) {
            starts.push(last + 1);
        }
        last = last.max(t.iter().copied().max());
    }
    assert!(starts.len() > 20, "{}", starts.len());
    let blade = |v: &u32| starts.partition_point(|s| s <= v);
    let mixed = |indices: &[u32]| {
        let parted = |t: &&[u32]| t.iter().any(|v| blade(v) != blade(&t[0]));
        indices.chunks_exact(3).filter(parted).count()
    };
    let finest = mixed(&e.indices);
    for level in &e.levels[..e.levels.len() - 1] {
        let range = level.indices.start as usize..level.indices.end as usize;
        assert!(mixed(&e.level_indices[range]) <= finest);
    }
}

/// A compound leaf whose leaflets divide again is as much leaf as they are,
/// the web a join draws between their small blades with them.
#[test]
fn a_divided_compound_leaf_counts_what_its_leaflets_became() {
    let (leaf, mut p) = sample();
    let raw = executor::element(leaf).unwrap();
    let peg = &raw.positions[raw.anatomy.as_ref().unwrap().vertices.end..];
    let thick = 2. * peg[0].x;
    let mut areas = [0., 0.5].map(|join| {
        p.leaflet_join = join;
        let one = divide(raw.clone(), &leaf, &p, 1).unwrap().leaf_area();
        let two = divide(raw.clone(), &leaf, &p, 2).unwrap().leaf_area();
        let stalks = thick * (p.rachis_length - peg[9].y);
        let off = two / (2. * one + stalks) - 1.;
        assert!(off.abs() < 0.01, "joined {join}: {off:+.4}");
        one
    });
    areas[1] /= areas[0];
    assert!(areas[1] > 1.02, "the web is leaf: {}", areas[1]);
}

/// A leaflet that divides again is as much leaf whatever mesh draws it, flat,
/// deeply folded or round, alone or two to a leaf.
#[test]
fn a_divided_leaflet_keeps_its_area_whatever_its_leafs_mesh() {
    let (own, mut p) = sample();
    for (cup, section_roundness) in [(own.cup, 0.), (2., 0.), (0., 1.)] {
        for (d, count) in [(0.5, 1), (1., 1), (1., 2)] {
            p.pinna_continuation = d;
            let area = |(axial_segments, cross_segments)| {
                let leaf = ElementParams {
                    cup,
                    section_roundness,
                    axial_segments,
                    cross_segments,
                    ..own
                };
                let raw = executor::element(leaf).unwrap();
                divide(raw, &leaf, &p, count).unwrap().leaf_area()
            };
            let fine = area((64, 16));
            for mesh in [(2, 2), (10, 2), (10, 4), (64, 2)] {
                let off = area(mesh) / fine - 1.;
                assert!(off.abs() < 1e-9, "{cup}, {d}, {mesh:?}: {off:+e}");
            }
        }
    }
}

/// A divided leaflet's stalk counts by its outline: a longer one adds that
/// and nothing else.
#[test]
fn a_divided_leaflet_counts_its_stalk_by_its_outline() {
    let (own, mut p) = sample();
    for d in [0.01, 0.5, 1., 2.] {
        p.pinna_continuation = d;
        let of = |connector_length| {
            let leaf = ElementParams {
                connector_length,
                ..own
            };
            let raw = executor::element(leaf).unwrap();
            let radius = raw.positions[raw.anatomy.as_ref().unwrap().vertices.end].x;
            (divide(raw, &leaf, &p, 1).unwrap().leaf_area(), radius)
        };
        let ((short, radius), (long, _)) = (of(0.01), of(0.02));
        let off = (long - short) / (2. * radius * 0.01) - 1.;
        assert!(off.abs() < 1e-3, "{d}: {off:+e}");
    }
}
