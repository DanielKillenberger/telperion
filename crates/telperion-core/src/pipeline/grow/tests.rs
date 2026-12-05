//! Unit tests for the core closed-loop grower (`fn-384`).
use super::engine::grow_closed_loop;
use super::light::LightField;
use super::traits::{GrowthTraits, ModelConstants};

#[test]
fn default_growth_traits_validate_and_conserve_carbon_at_age_40() {
    let g = GrowthTraits::default();
    assert_eq!(g.validate(), Ok(()));
    let traits = g.to_traits();
    let mc = ModelConstants::default();
    let grown = grow_closed_loop(&traits, &mc, 1001, 40);
    assert!(grown.alive, "default woody centroid died by age 40");
    assert!(
        grown.max_eps_flow < 1e-11 && grown.max_eps_stock < 1e-11,
        "carbon conservation drift: flow={:e}, stock={:e}",
        grown.max_eps_flow,
        grown.max_eps_stock
    );
    let max_h = grown
        .arena
        .segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive())
        .map(|(i, _)| grown.sagged.tips[i][2])
        .fold(0.0f64, f64::max);
    assert!(
        (8.0..=30.0).contains(&max_h),
        "default woody centroid age-40 height out of range: {max_h:.2} m"
    );
}

#[test]
fn fast_cell_centered_light_sweep_matches_naive_reference() {
    let deposits = [
        ([0.1, -0.2, 3.0], 2.5),
        ([1.2, 0.7, 5.5], 4.0),
        ([-0.8, 1.4, 2.2], 1.8),
        ([0.0, 0.0, 7.0], 3.2),
    ];
    let fast = LightField::build(&deposits, 0.5);
    let naive = LightField::build_naive_reference(&deposits, 0.5);
    for p in [
        [0.0, 0.0, 1.0],
        [0.5, 0.5, 4.0],
        [-0.4, 0.9, 2.5],
        [1.0, 0.2, 6.0],
    ] {
        let df = (fast.sample(p) - naive.sample(p)).abs();
        assert!(df < 1e-4, "light sweep mismatch at {p:?}: {df}");
    }
}

#[cfg(feature = "geometry")]
#[test]
fn all_eight_presets_and_blends_build_via_single_closed_loop_pipeline() {
    use crate::blend::families;
    use crate::mesh;
    use crate::presets::Preset;

    let all = [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::DatePalm,
        Preset::Telperion,
        Preset::Laurelin,
    ];
    for preset in all {
        let mut f = preset.parameters();
        f.skeleton.seed = 1001;
        let t0 = std::time::Instant::now();
        let drawn = mesh::drawn(&f).unwrap_or_else(|e| panic!("{preset:?} mesh::drawn failed: {e}"));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        assert!(!drawn.curve.points.is_empty(), "{preset:?} has no wood curve points");
        assert!(drawn.foliage.instances.len() > 0, "{preset:?} has no foliage instances");
        assert!(drawn.bounds.max.y > 4.0, "{preset:?} height too low: {:.2}m", drawn.bounds.max.y);
        if matches!(preset, Preset::Telperion | Preset::Laurelin) {
            let organ = drawn.organ.as_ref().expect("Two Trees carry blooms");
            assert!(!organ.instances.is_empty(), "{preset:?} organ has zero florets");
            assert!(drawn.bounds.max.y > 25.0, "{preset:?} legendary stature too small: {:.1}m", drawn.bounds.max.y);
        }
        eprintln!(
            "{preset:?}: age={} {:.1}ms | H={:.1}m | pts={} | inst={} | organ={}",
            f.age,
            ms,
            drawn.bounds.max.y,
            drawn.curve.points.len(),
            drawn.foliage.instances.len(),
            drawn.organ.as_ref().map_or(0, |o| o.instances.len())
        );
    }

    // Continuous hybrid walks across woody and monocot endpoints.
    for (a, b) in [
        (Preset::OregonWhiteOak, Preset::DatePalm),
        (Preset::EuropeanBeech, Preset::NorwaySpruce),
        (Preset::OregonWhiteOak, Preset::SilverBirch),
        (Preset::OregonWhiteOak, Preset::Telperion),
    ] {
        let (mut fa, mut fb) = (a.parameters(), b.parameters());
        fa.skeleton.seed = 1001;
        fb.skeleton.seed = 1001;
        let mid = families(&fa, &fb, 0.5).expect("blend midpoint");
        let drawn = mesh::drawn(&mid).unwrap_or_else(|e| panic!("blend {a:?}->{b:?} failed: {e}"));
        assert!(!drawn.curve.points.is_empty());
        assert!(!drawn.foliage.instances.is_empty());
    }

    // Supernatural writhe bias changes positions cleanly without panicking.
    let mut writhe = Preset::OregonWhiteOak.parameters();
    writhe.skeleton.seed = 1001;
    let base = mesh::drawn(&writhe).unwrap();
    writhe.skeleton.bias.supernatural.enabled = true;
    writhe.skeleton.bias.supernatural.writhe_amplitude = 0.08;
    writhe.skeleton.bias.supernatural.spiral_rate = 1.5;
    let bent = mesh::drawn(&writhe).unwrap();
    assert_ne!(base.curve.points[10].centre, bent.curve.points[10].centre);
}

#[test]
fn sympodial_relay_keeps_crown_upright_and_isotropic() {
    use crate::presets::Preset;
    let mc = ModelConstants::default();
    let tr = Preset::EuropeanBeech.parameters().traits.to_traits();
    let seeds = [1u64, 2, 3, 4, 5, 6, 7, 42];
    let (mut mx, mut my) = (0.0, 0.0);
    for seed in seeds {
        let g = grow_closed_loop(&tr, &mc, seed, 40);
        let (mut sx, mut sy, mut sz, mut w) = (0.0, 0.0, 0.0, 0.0);
        for (i, s) in g.arena.segs.iter().enumerate() {
            if !s.alive() {
                continue;
            }
            let a = g.arena.seg_leaf_area(i);
            if a <= 0.0 {
                continue;
            }
            sx += g.sagged.tips[i][0] * a;
            sy += g.sagged.tips[i][1] * a;
            sz += g.sagged.tips[i][2] * a;
            w += a;
        }
        let (cx, cy, cz) = (sx / w, sy / w, sz / w);
        let lean_deg = cx.hypot(cy).atan2(cz).to_degrees();
        assert!(
            lean_deg < 6.0,
            "Beech@40 seed={seed} leaned {lean_deg:.1} deg (centroid ({cx:+.2},{cy:+.2},z={cz:.1}))"
        );
        mx += cx;
        my += cy;
    }
    let n = seeds.len() as f64;
    assert!(
        (mx / n).hypot(my / n) < 0.35,
        "Beech@40 mean centroid biased: ({:+.2}, {:+.2})",
        mx / n,
        my / n
    );
}

#[cfg(feature = "geometry")]
#[test]
fn direct_carried_field_skips_element_and_populates_grid() {
    use crate::pipeline::{self, FieldRequest, Request};
    use crate::presets::Preset;
    use std::collections::HashSet;

    for id in ["european-beech", "norway-spruce", "oregon-white-oak", "telperion"] {
        let mut f = Preset::from_id(id).unwrap().parameters();
        f.age = if id == "telperion" { 40.0 } else { 20.0 };
        let req = Request {
            field: Some(FieldRequest {
                n: 24,
                limb_order: None,
            }),
            ..Request::default()
        };
        let built = pipeline::build(&f, req).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert!(
            built.outputs.element.is_none(),
            "{id}: woody field-only must skip build_element"
        );
        let plan = built.outputs.plan.as_ref().expect("direct carried plan");
        assert!(plan.total > 0, "{id}: plan total");
        let grid = built.outputs.field.as_ref().expect("field grid");
        assert!(grid.cells.iter().any(|c| c.wood), "{id}: wood");
        assert!(
            grid.cells.iter().any(|c| c.foliage && c.limb.is_some()),
            "{id}: foliage + limb"
        );
        let sum_leaves: f64 = grid.cells.iter().map(|c| c.leaves).sum();
        assert!(
            (sum_leaves - f64::from(plan.total)).abs() <= f64::from(plan.total) * 0.01,
            "{id}: grid leaves {sum_leaves} vs plan {}",
            plan.total
        );
        if id == "telperion" {
            assert!(
                grid.cells.iter().any(|c| c.flowers > 0.0),
                "telperion field must include flowers"
            );
        }
    }

    // Limb order 0 partitions oak into strictly fewer limb systems than default.
    let oak = Preset::OregonWhiteOak.parameters();
    let limbs = |order: Option<u32>| {
        let g = pipeline::build(
            &oak,
            Request {
                field: Some(FieldRequest {
                    n: 12,
                    limb_order: order,
                }),
                ..Request::default()
            },
        )
        .unwrap()
        .outputs
        .field
        .unwrap();
        g.cells
            .iter()
            .filter_map(|c| c.limb)
            .collect::<HashSet<_>>()
            .len()
    };
    assert!(limbs(Some(0)) < limbs(None), "limbOrder=0 must be coarser");
}

#[cfg(feature = "geometry")]
#[test]
fn age_zero_budget_refusals_and_spray_anatomy() {
    use crate::pipeline::{self, Request};
    use crate::presets::Preset;
    use crate::Error;

    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 0.0;
    assert_eq!(
        pipeline::build(&oak, Request::default()).err(),
        Some(Error::InvalidInput("a tree grows at least one cycle"))
    );

    for id in ["oregon-white-oak", "norway-spruce", "silver-birch"] {
        let mut f = Preset::from_id(id).unwrap().parameters();
        f.age = 8.0;
        let out = pipeline::build(
            &f,
            Request {
                leaves: true,
                ..Request::default()
            },
        )
        .unwrap()
        .outputs;
        let elem = out.element.as_ref().unwrap();
        assert!(elem.anatomy.is_some(), "{id}: composite spray keeps anatomy");
        elem.validate().unwrap_or_else(|e| panic!("{id}: {e}"));

        let mut zero = f.clone();
        zero.canopy.size = 0.0;
        let zout = pipeline::build(
            &zero,
            Request {
                leaves: true,
                ..Request::default()
            },
        )
        .unwrap()
        .outputs;
        assert_eq!(zout.leaves.unwrap().retained, 0, "{id}: size=0 leaves");

        let mut lim = f.clone();
        lim.canopy.max_instances = 1;
        assert_eq!(
            pipeline::build(
                &lim,
                Request {
                    leaves: true,
                    ..Request::default()
                }
            )
            .err(),
            Some(Error::ResourceLimit("foliage instance budget")),
            "{id}: max_instances=1 refuses"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn incremental_growth_session_and_within_year_unfolding() {
    use crate::mesh::{self, GrowthSession};
    use crate::presets::Preset;

    // 1. Incremental oak session matches full-age drawn() at integer age and
    //    unfolds autumn colouring -> bare winter -> spring budburst -> summer.
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.skeleton.seed = 42;
    oak.age = 15.0;
    let mut s_oak = GrowthSession::begin(oak.clone()).unwrap();
    for y in 1..=15 {
        assert_eq!(s_oak.grow_to(f64::from(y)).unwrap(), y);
    }
    let full = mesh::drawn(&oak).unwrap();
    let sess_full = s_oak.drawn(15.0).unwrap();
    assert_eq!(
        sess_full.curve, full.curve,
        "incremental integer-year curve is exact against mesh::drawn"
    );
    assert_eq!(
        sess_full.foliage.instances, full.foliage.instances,
        "incremental integer-year foliage instances are exact against mesh::drawn"
    );
    assert_eq!(
        sess_full.bounds, full.bounds,
        "incremental integer-year bounds are exact against mesh::drawn"
    );
    assert!(s_oak.colouring(14.28).unwrap() > 0.7, "oak colours in autumn");
    let winter = s_oak.drawn(14.55).unwrap();
    assert_eq!(winter.foliage.instances.len(), 0, "oak drops leaves in winter");
    assert!(
        winter.curve.points.len() < full.curve.points.len(),
        "winter wood omits newest year flush before spring budburst"
    );
    let spring = s_oak.drawn(14.82).unwrap();
    assert!(
        spring.foliage.instances.len() > 0 && spring.foliage.instances.len() <= full.foliage.instances.len(),
        "spring budburst unfurls leaves"
    );
    // Verify no spring curve run leaps past a shortened parent shoot.
    let max_run_step = |c: &crate::surface::Curve| -> f64 {
        let mut best = 0.0_f64;
        for run in &c.runs {
            let a = run.first as usize;
            let b = a + run.count as usize;
            for w in c.points[a..b].windows(2) {
                let d = (w[1].centre - w[0].centre).length();
                if d > best {
                    best = d;
                }
            }
        }
        best
    };
    let full_step = max_run_step(&full.curve);
    let spring_step = max_run_step(&spring.curve);
    assert!(
        spring_step <= full_step + 0.02,
        "spring run step ({spring_step:.4} m) must stay within curve socket tolerance of summer ({full_step:.4} m)"
    );
    assert_eq!(s_oak.colouring(15.0).unwrap(), 0.0, "summer oak is green");

    // 2. First-year seedling (age = 1) unfolds smoothly during year-1 spring while
    //    keeping the root stem intact in winter.
    let mut y1 = oak.clone();
    y1.age = 1.0;
    let mut s_y1 = GrowthSession::begin(y1.clone()).unwrap();
    assert_eq!(s_y1.grow_to(1.0).unwrap(), 1);
    let y1_winter = s_y1.drawn(0.55).unwrap();
    let y1_spring = s_y1.drawn(0.84).unwrap();
    let y1_summer = s_y1.drawn(1.0).unwrap();
    assert!(
        y1_winter.curve.points.len() >= 2 && y1_winter.curve.points.len() <= y1_summer.curve.points.len(),
        "year-1 winter keeps root stem and omits unemerged year-1 flushes"
    );
    assert!(
        y1_spring.curve.points.len() >= y1_winter.curve.points.len()
            && y1_spring.curve.points.len() <= y1_summer.curve.points.len(),
        "year-1 spring elongates shoots smoothly"
    );

    // 3. Evergreen Norway spruce retains needles through winter with zero autumn colouring,
    //    and mid-spring shoots stay attached cleanly along elongating parents.
    let mut spruce = Preset::NorwaySpruce.parameters();
    spruce.skeleton.seed = 42;
    spruce.age = 12.0;
    let mut s_spruce = GrowthSession::begin(spruce.clone()).unwrap();
    s_spruce.grow_to(12.0).unwrap();
    assert_eq!(s_spruce.colouring(11.28).unwrap(), 0.0);
    let spruce_winter = s_spruce.drawn(11.55).unwrap();
    let spruce_spring = s_spruce.drawn(11.82).unwrap();
    let spruce_summer = s_spruce.drawn(12.0).unwrap();
    assert!(
        spruce_winter.foliage.instances.len() > 0,
        "evergreen spruce retains needles through winter"
    );
    assert!(
        max_run_step(&spruce_spring.curve) <= max_run_step(&spruce_summer.curve) + 0.02,
        "spruce spring shoots never jump past shortened parents"
    );

    // 4. Intermediate element section_roundness (0.5) blends smoothly without discontinuity.
    let mut mid = oak.clone();
    mid.age = 10.0;
    mid.element.section_roundness = 0.5;
    let mid_mesh = mesh::drawn(&mid).unwrap();
    assert!(
        mid_mesh.foliage.instances.len() > 0
            && mid_mesh.foliage.instances.len() <= mid.canopy.max_instances,
        "section_roundness=0.5 builds valid blended foliage within budget"
    );
}
