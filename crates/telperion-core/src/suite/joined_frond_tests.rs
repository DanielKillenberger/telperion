//! a-fan-palm-s-leaf-is-one-blade-that-splits-part-of-the-way: a fan palm
//! whose segments stay joined (`leafletJoin`) draws one sheet a frond, on
//! the petiole and by the light it had when each segment was its own blade.
use telperion_core::{
    foliage::{self, transform_point},
    math::Vec3,
    pipeline::{self, executor, Built, FieldRequest, Request},
    presets::{Family, Preset},
};

/// The date palm's stem and crown under a fan of 28 segments.
fn palm(join: f64, spread: f64, age: f64) -> Family {
    let mut f = Preset::DatePalm.parameters();
    (f.skeleton.seed, f.age) = (1, age);
    let c = &mut f.canopy;
    (c.leaflet_count, c.rachis_length, c.rachis_arch) = (28.0, 1.8, -0.25);
    (c.acanthophylls, c.rachis_width) = (0.0, 0.08);
    (c.leaflet_fan_spread, c.leaflet_fan_arc) = (spread, 220.0);
    (c.scatter, c.size_variation, c.leaflet_join) = (30.0, 0.1, join);
    f
}

fn built(f: &Family) -> Built {
    let request = Request {
        leaves: true,
        field: Some(FieldRequest {
            n: 36,
            limb_order: None,
        }),
        ..Request::default()
    };
    pipeline::build(f, request).unwrap()
}

/// The drawn leaves' area, square metres.
fn area(built: &Built) -> f64 {
    let o = &built.outputs;
    let e = o.element.as_ref().unwrap();
    let blade = &e.indices[e.anatomy.as_ref().unwrap().indices.clone()];
    let triangles = blade.as_chunks::<3>().0.iter();
    let one: f64 = triangles
        .map(|t| {
            let [a, b, c] = t.map(|i| e.positions[i as usize]);
            0.5 * (b - a).cross(c - a).length()
        })
        .sum();
    let leaves = &o.leaves.as_ref().unwrap().instances;
    one * leaves.matrices().map(|m| size(m).powi(2)).sum::<f64>()
}

fn size(m: [f32; 16]) -> f64 {
    Vec3::new(m[4].into(), m[5].into(), m[6].into()).length()
}

fn hastulas(built: &Built, f: &Family) -> Vec<Vec3> {
    let blade = foliage::blade(&executor::element(f.element).unwrap());
    let axes = foliage::rachises(&built.skeleton.tree, &f.canopy, blade);
    axes.iter().map(|a| *a.points.last().unwrap()).collect()
}

/// One placement a frond, on its petiole's end, and no two hung alike.
#[test]
fn each_frond_is_one_leaf_on_its_petioles_end() {
    let _turn = crate::one_tree::turn();
    let f = palm(0.5, 1.0, 40.0);
    let built = built(&f);
    let ends = hastulas(&built, &f);
    let leaves = &built.outputs.leaves.as_ref().unwrap().instances;
    assert_eq!(leaves.len(), ends.len());
    let hung: Vec<_> = leaves.matrices().collect();
    for m in &hung {
        let at = Vec3::new(m[12].into(), m[13].into(), m[14].into());
        let off = ends.iter().map(|e| e.distance(at));
        assert!(off.fold(f64::INFINITY, f64::min) < 1e-3);
    }
    let mut sizes: Vec<_> = hung.iter().map(|m| size(*m)).collect();
    sizes.sort_by(f64::total_cmp);
    sizes.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    assert!(sizes.len() * 2 > hung.len(), "{} sizes", sizes.len());
}

/// The light and the leaf area do not notice the join: the plan and the
/// field are the separate segments' to the bit at any join, and the least
/// join draws their area to a hundredth.
#[test]
fn the_light_reads_the_segments_whatever_the_join() {
    let _turn = crate::one_tree::turn();
    let mut apart = palm(0.0, 1.0, 40.0);
    apart.canopy.size_variation = 0.0;
    let was = built(&apart);
    for join in [0.01, 0.5] {
        let mut f = apart.clone();
        f.canopy.leaflet_join = join;
        let now = built(&f);
        let read = |b: &Built| format!("{:?} {:?}", b.outputs.plan, b.outputs.field);
        assert!(read(&was) == read(&now), "join {join} moved the light");
        let ratio = area(&now) / area(&was);
        println!("join {join}: drawn area {ratio:.4} of the separate segments'");
        if join == 0.01 {
            assert!((ratio - 1.0).abs() < 0.01, "{ratio}");
        }
    }
}

/// A leaf with a costa keeps its bases on the wood however it bends and
/// however much its size varies, and no two of a crown are hung alike.
#[test]
fn a_costapalmate_leaf_stays_on_its_costa() {
    let _turn = crate::one_tree::turn();
    // Arched, straight with a longer costa, and one whose fronds would
    // count three segments or four.
    for (spread, arch, count) in [(0.7, -0.75, 28.0), (0.3, 0.0, 28.0), (0.1, 0.0, 3.5)] {
        let mut f = palm(0.5, spread, 40.0);
        f.canopy.leaflet_count = count;
        (f.canopy.rachis_arch, f.canopy.size_variation) = (arch, 0.8);
        stays_on_its_costa(f);
    }
}

fn stays_on_its_costa(f: Family) {
    let built = built(&f);
    let blade = foliage::blade(&executor::element(f.element).unwrap());
    let axes = foliage::rachises(&built.skeleton.tree, &f.canopy, blade);
    let o = &built.outputs;
    let e = o.element.as_ref().unwrap();
    let bases: Vec<_> = (0..e.positions.len())
        .filter(|i| e.coords[2 * i] == 0.0)
        .collect();
    assert!(bases.len() as f64 > f.canopy.leaflet_count);
    let mut worst = 0f64;
    for m in o.leaves.as_ref().unwrap().instances.matrices() {
        for &i in &bases {
            let p = transform_point(&m, e.positions[i]);
            let off = axes.iter().flat_map(|a| {
                let spans = a.points.windows(2).zip(a.radii.windows(2));
                spans.map(|(w, r)| {
                    let run = w[1] - w[0];
                    let t = ((p - w[0]).dot(run) / run.length_squared()).clamp(0.0, 1.0);
                    p.distance(w[0] + run * t) - (r[0] + (r[1] - r[0]) * t)
                })
            });
            worst = worst.max(off.fold(f64::INFINITY, f64::min));
        }
    }
    println!("worst base {worst:.4} m out of its costa's wood");
    // Stored placements turn a base this far by their rounding.
    assert!(worst < 0.005, "a base {worst} m out of its costa's wood");
    // A stored placement holds a size to about a thousandth.
    let mut sizes: Vec<_> = o
        .leaves
        .as_ref()
        .unwrap()
        .instances
        .matrices()
        .map(size)
        .collect();
    let hung = sizes.len();
    sizes.sort_by(f64::total_cmp);
    sizes.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    assert!(sizes.len() * 2 > hung, "{} sizes of {hung}", sizes.len());
}

/// From its first year on, a joined leaf hangs where its frond's last segment
/// stood, however few of them a young frond has.
#[test]
fn a_young_joined_leaf_hangs_where_its_last_segment_stood() {
    let _turn = crate::one_tree::turn();
    for age in [1.0, 2.0, 3.0, 5.0, 9.0] {
        let stood = |join: f64| -> Vec<Vec3> {
            let built = built(&palm(join, 1.0, age));
            let leaves = &built.outputs.leaves.as_ref().unwrap().instances;
            // Resting on the ground lifts a leaf by its own reach.
            let at = leaves
                .matrices()
                .map(|m| Vec3::new(m[12].into(), 0.0, m[14].into()));
            at.collect()
        };
        let apart = stood(0.0);
        for at in stood(0.5) {
            let off = apart
                .iter()
                .map(|a| a.distance(at))
                .fold(f64::INFINITY, f64::min);
            assert!(off < 2e-3, "age {age}: {off} m from any segment");
        }
    }
}

/// From its first year on, no part of a joined leaf is drawn underground.
#[test]
fn a_young_joined_leaf_lies_on_the_ground() {
    let _turn = crate::one_tree::turn();
    for age in [2.0, 5.0, 9.0] {
        let built = built(&palm(0.5, 1.0, age));
        let o = &built.outputs;
        let e = o.element.as_ref().unwrap();
        let leaves = &o.leaves.as_ref().unwrap().instances;
        assert!(!leaves.is_empty(), "age {age}");
        let low = leaves
            .matrices()
            .flat_map(|m| e.positions.iter().map(move |v| transform_point(&m, *v).y))
            .fold(f64::INFINITY, f64::min);
        assert!(low > -1e-3, "age {age}: {low} m");
    }
}
