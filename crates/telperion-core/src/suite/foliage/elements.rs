use super::*;

#[test]
fn one_routine_builds_a_lobed_margin_and_a_four_sided_shaft() {
    for (name, params) in [("blade", lobed_blade()), ("needle", four_sided_needle())] {
        let e = build_element(params).unwrap();
        assert_eq!(e, build_element(params).unwrap(), "{name}: repeatable");
        let a = e
            .anatomy
            .as_ref()
            .expect("every element publishes its sections");
        assert!(
            a.vertices.end < e.positions.len(),
            "{name}: connector excluded"
        );
        let first = &e.positions[a.sections[0].clone()];
        assert!(first
            .iter()
            .all(|v| (v.y - params.connector_length).abs() < 1e-8));
        let tip = e.positions[a.sections.last().unwrap().start];
        assert!((tip.y - params.connector_length - params.length).abs() < 1e-8);
        for tri in e.indices.as_chunks::<3>().0.iter() {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|v| e.positions[v as usize]);
            assert!((b - a).cross(c - a).length() > 0., "{name}: real triangle");
        }

        let extent = |r: &Range<usize>, f: fn(Vec3) -> f64| {
            let row = &e.positions[r.clone()];
            row.iter().map(|v| f(*v)).fold(f64::NEG_INFINITY, f64::max)
                - row.iter().map(|v| f(*v)).fold(f64::INFINITY, f64::min)
        };
        let widths: Vec<_> = a.sections.iter().map(|r| extent(r, |v| v.x)).collect();
        if params.section_roundness < 0.5 {
            assert_eq!(a.unit, FoliageUnit::Leaf);
            // The carrier must span every crest and sinus. The GPU
            // resolves the actual five lobes from the retained descriptor.
            assert_eq!(a.outline[3], params.lobe_count as f32);
            assert_eq!(a.outline[4], params.lobe_depth as f32);
            assert!((widths[10] - params.width).abs() < 1e-7);
            assert!(widths[12] > 0.95 * widths[10], "carrier pinched at a sinus");
            assert!(widths.iter().all(|w| w.is_finite() && *w >= 0.));
        } else {
            assert_eq!(a.unit, FoliageUnit::Needle);
            let shaft = &e.positions[a.sections[1].clone()];
            // The strip is rolled shut: its two edges are one point, and the
            // section between them spans four sides at the same reach.
            assert!(
                (shaft[0] - shaft[shaft.len() - 1]).length() < 1e-9,
                "{name}: the section closes on itself"
            );
            let sides = &shaft[..shaft.len() - 1];
            let centre = sides.iter().fold(Vec3::ZERO, |a, b| a + *b) / sides.len() as f64;
            let reach: Vec<f64> = sides
                .iter()
                .map(|v| (v.x - centre.x).abs() + (v.z - centre.z).abs())
                .collect();
            assert_eq!(reach.len(), 4, "{name}: four sides");
            // Wider than its row by what the chords cut off its two ends.
            let half = widths[1] / 2.;
            assert!((1. ..1.3).contains(&(widths[1] / params.width)));
            for r in &reach {
                assert!(
                    (r - half).abs() < half * 0.02,
                    "{name}: reach {r} of {half}"
                );
            }
            assert!(extent(&a.sections[1], |v| v.x) > 0. && extent(&a.sections[1], |v| v.z) > 0.);
            // The shaft holds its width to the distal point rather than
            // tapering away like a blade.
            assert!(
                widths[widths.len() - 2] > 0.75 * widths[1],
                "{name}: shaft width"
            );
        }
    }
}

/// Two columns give a section three points. On a round needle they are its two
/// sides and its keel, never a loop flattened onto itself (issue #320).
#[test]
fn a_round_needle_of_two_columns_stays_open() {
    for step in 0..=20 {
        let roundness = 0.5 + 0.025 * f64::from(step);
        let e = build_element(ElementParams {
            section_roundness: roundness,
            cross_segments: 2,
            cup: 0.,
            curl: 0.,
            ..four_sided_needle()
        })
        .unwrap();
        let a = e.anatomy.as_ref().unwrap();
        let widest = &e.positions[a.sections[1].clone()];
        let [left, keel, right] = widest else {
            panic!("three points across")
        };
        let half = 0.0015 / 2.;
        assert!(
            right.x - left.x > 0.9 * half,
            "roundness {roundness}: the edges stand {} m apart",
            right.x - left.x
        );
        assert!(left.z - keel.z > 0.9 * half, "roundness {roundness}: flat");
        if roundness == 1. {
            let deep = left.z - keel.z;
            assert!((right.x - left.x - 2. * deep).abs() < 0.02 * half);
        }
        // One sheet, its front the blade's own upper face.
        for t in e.indices[a.indices.clone()].as_chunks::<3>().0 {
            let [p, q, r] = t.map(|i| e.positions[i as usize]);
            assert!((q - p).cross(r - p).z > 0., "roundness {roundness}: folded");
        }
    }
}

/// The normals a renderer sums at a needle's vertices belong to the faces it
/// draws there, in every level of the pine's shoot.
#[cfg(feature = "geometry")]
#[test]
fn no_level_of_the_pines_shoot_is_lit_from_behind() {
    let mut f = Preset::ScotsPine.parameters();
    f.age = 20.;
    let e = telperion_core::mesh::drawn(&f).unwrap().foliage.element;
    let mut normals = vec![Vec3::ZERO; e.positions.len()];
    let face = |t: &[u32; 3]| {
        let [p, q, r] = t.map(|i| e.positions[i as usize]);
        (q - p).cross(r - p)
    };
    for t in e.indices.as_chunks::<3>().0 {
        for i in t {
            normals[*i as usize] = normals[*i as usize] + face(t);
        }
    }
    for (k, level) in e.levels.iter().enumerate() {
        let against = triangles(&e, level)
            .iter()
            .filter(|t| {
                let n = face(t).normalized();
                t.iter().any(|i| {
                    let v = normals[*i as usize];
                    v.length() > 0. && v.normalized().dot(n) < -0.99
                })
            })
            .count();
        assert_eq!(against, 0, "level {k}");
    }
}

#[test]
fn needles_retain_shaft_width_before_the_distal_point() {
    let e = build_element(four_sided_needle()).unwrap();
    let sections = &e.anatomy.as_ref().unwrap().sections;
    let width = |i: usize| {
        let row = &e.positions[sections[i].clone()];
        row.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max)
            - row.iter().map(|p| p.x).fold(f64::INFINITY, f64::min)
    };
    // The rejected wedge lost most of its width by the final shaft section.
    assert!(width(sections.len() - 2) > 0.8 * width(1));
}

#[test]
fn every_element_trait_moves_every_shipped_preset() {
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::Telperion,
        Preset::Laurelin,
    ] {
        let p = preset.parameters().element;
        let base = build_element(p).unwrap();
        for (name, stepped) in [
            (
                "lobe count",
                ElementParams {
                    // One lobe more, or one fewer on a table already at the
                    // rail's top.
                    lobe_count: if p.lobe_count >= 64 {
                        p.lobe_count - 1
                    } else {
                        p.lobe_count + 1
                    },
                    // A margin with one more lobe needs the sections to carry
                    // it; the depth is what puts them there.
                    lobe_depth: (p.lobe_depth + 0.1).min(1.0),
                    axial_segments: p.axial_segments.max(2 * p.lobe_count + 3),
                    ..p
                },
            ),
            (
                "lobe depth",
                ElementParams {
                    lobe_depth: (p.lobe_depth - 0.1).abs(),
                    lobe_count: p.lobe_count.max(1),
                    axial_segments: p.axial_segments.max(2 * p.lobe_count.max(1) + 2),
                    ..p
                },
            ),
            (
                "section roundness",
                ElementParams {
                    section_roundness: (p.section_roundness - 0.1).abs(),
                    ..p
                },
            ),
        ] {
            assert_ne!(
                build_element(stepped).unwrap(),
                base,
                "{preset:?}: {name} moves neither the carrier nor its outline"
            );
        }
    }
}

/// A leaf of many lobes on few sections walks to any other leaf, and every
/// step between is a leaf: smooth, shallow-lobed, or rolled into a needle.
#[test]
fn a_leaf_of_many_lobes_on_few_sections_blends_into_every_other() {
    let with = |element| crate::Family {
        element,
        ..Preset::OregonWhiteOak.parameters()
    };
    let whole = ElementParams {
        lobe_count: 0,
        lobe_depth: 0.,
        axial_segments: 3,
        ..ElementParams::default()
    };
    for lobe_count in [5, 19, 64] {
        let cut = ElementParams {
            lobe_count,
            lobe_depth: 0.8,
            ..whole
        };
        let others = [
            whole,
            // The count stays while the depth goes.
            ElementParams {
                lobe_depth: 0.,
                ..cut
            },
            ElementParams {
                lobe_depth: 0.03,
                ..cut
            },
            ElementParams {
                section_roundness: 1.,
                ..cut
            },
        ];
        let shipped = crate::presets::CATALOGUE
            .iter()
            .map(|row| Preset::from_id(row.1).unwrap().parameters().element);
        for other in others.into_iter().chain(shipped.filter(|e| !e.card)) {
            for step in 0..=100 {
                let t = f64::from(step) / 100.;
                let mid = crate::blend::families(&with(cut), &with(other), t).unwrap();
                let leaf = build_element(mid.element);
                let built = leaf.and_then(|leaf| leaf.validate());
                assert_eq!(built, Ok(()), "{:?}", mid.element);
            }
        }
    }
}

/// With too few sections to follow them, the strip under shallow lobes is the
/// whole blade's, so the lobes arrive by degree and never as a bent strip.
#[test]
fn a_strip_too_coarse_for_its_lobes_keeps_the_whole_outline() {
    let whole = ElementParams {
        lobe_count: 5,
        lobe_depth: 0.,
        axial_segments: 10,
        ..ElementParams::default()
    };
    let moved = |axial_segments, lobe_depth| {
        let at = |lobe_depth| {
            let p = ElementParams {
                axial_segments,
                lobe_depth,
                ..whole
            };
            build_element(p).unwrap().positions
        };
        let pairs = at(0.).into_iter().zip(at(lobe_depth));
        pairs.map(|(a, b)| a.distance(b)).fold(0., f64::max) / whole.width
    };
    assert!(moved(10, 1e-6) < 1e-5);
    // One section more and the strip draws the sinuses itself, while it is
    // open: a blade half rolled shut has no margin left to cut.
    assert!(moved(11, 0.02) > 0.);
    let rolled = |lobe_depth| {
        let p = ElementParams {
            axial_segments: 11,
            section_roundness: 0.5,
            lobe_depth,
            ..whole
        };
        build_element(p).unwrap().positions
    };
    assert_eq!(rolled(0.5), rolled(0.));
}

/// One section more lets the strip follow its lobes. Even cupped deep and half
/// rolled its edge then moves by a hundredth or two of the width, up or across.
#[test]
fn a_strip_that_begins_to_follow_its_lobes_hardly_moves() {
    let rings = |p: ElementParams| {
        let leaf = build_element(p).unwrap();
        let sections = leaf.anatomy.unwrap().sections;
        let ring = |s: std::ops::Range<usize>| leaf.positions[s].to_vec();
        sections.into_iter().map(ring).collect::<Vec<_>>()
    };
    for (lobe_depth, section_roundness) in [(0.05, 0.), (0.1, 0.1), (1., 0.), (1., 0.25)] {
        let few = ElementParams {
            lobe_count: 8,
            lobe_depth,
            section_roundness,
            cup: 2.,
            curl: 0.,
            widest_at: 0.5,
            axial_segments: 16,
            ..ElementParams::default()
        };
        let (coarse, fine) = (
            rings(few),
            rings(ElementParams {
                axial_segments: 17,
                ..few
            }),
        );
        for ring in &fine[1..17] {
            let next = coarse.iter().position(|r| r[0].y >= ring[0].y).unwrap();
            let (a, b) = (&coarse[next - 1], &coarse[next]);
            let t = (ring[0].y - a[0].y) / (b[0].y - a[0].y);
            for (i, at) in ring.iter().enumerate() {
                let was = a[i.min(a.len() - 1)].lerp(b[i.min(b.len() - 1)], t);
                let moved = at.distance(was) / few.width;
                assert!(moved < 0.03, "{moved} at {lobe_depth}, {section_roundness}");
            }
        }
    }
}

#[test]
fn a_leaf_row_outside_its_range_is_refused_by_name() {
    for (bad, named) in [
        (
            ElementParams {
                lobe_count: 65,
                ..ElementParams::default()
            },
            "leaf lobe count",
        ),
        (
            ElementParams {
                lobe_depth: 1.1,
                ..ElementParams::default()
            },
            "leaf lobe depth",
        ),
        (
            ElementParams {
                section_roundness: -0.01,
                ..ElementParams::default()
            },
            "leaf section roundness",
        ),
        (
            ElementParams {
                section_roundness: f64::NAN,
                ..ElementParams::default()
            },
            "leaf section roundness",
        ),
    ] {
        assert_eq!(build_element(bad).err(), Some(Error::InvalidInput(named)));
    }
}

#[test]
fn a_blade_carries_signed_local_coordinates_at_every_vertex() {
    let element = build_element(ElementParams::default()).unwrap();
    assert_eq!(element.coords.len(), 2 * element.positions.len());
    for c in element.coords.as_chunks::<2>().0 {
        assert!(
            (0. ..=1.).contains(&c[0]) && (-1. ..=1.).contains(&c[1]),
            "{c:?} is outside the blade"
        );
    }
    let anatomy = element.anatomy.as_ref().unwrap();
    let coord = |v: usize| (element.coords[2 * v], element.coords[2 * v + 1]);
    assert_eq!(coord(0), (0., 0.), "the base is not the foot of the midrib");
    let tip = anatomy.sections.last().unwrap().start;
    assert_eq!(coord(tip), (1., 0.), "the tip is not the end of the midrib");

    // Every section stands at one distance along the blade, and they climb it.
    let mut previous = -1.;
    for section in &anatomy.sections {
        let along = coord(section.start).0;
        assert!(along > previous, "{along} does not climb past {previous}");
        for v in section.clone() {
            assert_eq!(coord(v).0, along, "vertex {v} left its own section");
        }
        previous = along;
    }
    // A row spans the blade: the midrib at nought, margins at minus and plus one.
    let row: Vec<f32> = anatomy.sections[1].clone().map(|v| coord(v).1).collect();
    assert_eq!(row.iter().cloned().fold(f32::INFINITY, f32::min), -1.);
    assert_eq!(row.iter().cloned().fold(f32::NEG_INFINITY, f32::max), 1.);
    // The peg below the blade carries the base's pair, whole vertices of it.
    for v in anatomy.vertices.end..element.positions.len() {
        assert_eq!(coord(v), (0., 0.), "the connector grew a blade coordinate");
    }

    // A card is the blade squashed to its extent: base and tip, margin across.
    let card = build_element(ElementParams {
        card: true,
        ..ElementParams::default()
    })
    .unwrap();
    assert_eq!(card.coords, vec![0., -1., 0., 1., 1., 1., 1., -1.]);
}

#[test]
fn serration_is_dormant_without_teeth_and_carriers_keep_the_triangle_budget() {
    let base = ElementParams::default();
    let plain = build_element(base).unwrap();
    for (depth, count) in [(0., 48.), (0.8, 0.)] {
        let e = build_element(ElementParams {
            serration_depth: depth,
            serration_count: count,
            ..base
        })
        .unwrap();
        assert_eq!(e.positions, plain.positions);
        assert_eq!(e.coords, plain.coords);
    }
    for radiation in [0., 0.25, 0.5, 0.75, 1.] {
        let p = ElementParams {
            palmate: radiation,
            serration_count: 24.5,
            serration_depth: 0.4,
            ..base
        };
        let e = build_element(p).unwrap();
        assert_eq!(e.indices, plain.indices);
        assert_eq!(
            e.anatomy.unwrap().outline[5..],
            [radiation as f32, 0.4, 24.5, 7., 0., 0., 0.]
        );
        let needle = four_sided_needle();
        let rolled = build_element(ElementParams {
            palmate: radiation,
            serration_count: 24.5,
            serration_depth: 0.4,
            ..needle
        })
        .unwrap();
        assert_eq!(rolled.positions, build_element(needle).unwrap().positions);
    }
}
