//! Unit tests for the core closed-loop grower (`fn-384`).
use super::engine::grow_closed_loop;
use super::light::LightField;
use super::traits::{GrowthTraits, ModelConstants};
use crate::over_seeds::{over_seeds, worst_of};
use crate::tree::{Node, NodeKind};
use std::collections::{BTreeMap, BTreeSet};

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
        let drawn =
            mesh::drawn(&f).unwrap_or_else(|e| panic!("{preset:?} mesh::drawn failed: {e}"));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        assert!(
            !drawn.curve.points.is_empty(),
            "{preset:?} has no wood curve points"
        );
        assert!(
            drawn.foliage.instances.len() > 0,
            "{preset:?} has no foliage instances"
        );
        assert!(
            drawn.bounds.max.y > 4.0,
            "{preset:?} height too low: {:.2}m",
            drawn.bounds.max.y
        );
        if matches!(preset, Preset::Telperion | Preset::Laurelin) {
            let organ = drawn.organ.as_ref().expect("Two Trees carry blooms");
            assert!(
                !organ.instances.is_empty(),
                "{preset:?} organ has zero florets"
            );
            assert!(
                drawn.bounds.max.y > 25.0,
                "{preset:?} legendary stature too small: {:.1}m",
                drawn.bounds.max.y
            );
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
        // Microsite directional sky asymmetry + primary scaffold races produce realistic
        // 5-13% crown CoM offsets (~7-8 deg at z≈7m on a 10m-wide beech); a broken
        // sympodial relay leans far beyond 8.5 deg and breaks the mean-centroid check below.
        assert!(
            lean_deg < 8.5,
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

    for id in [
        "european-beech",
        "norway-spruce",
        "oregon-white-oak",
        "telperion",
    ] {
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
        assert!(
            elem.anatomy.is_some(),
            "{id}: composite spray keeps anatomy"
        );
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
/// The limbs' nodes at `at`, and every twig by the key it begins with, with the
/// node of the limb it stands on.
fn twigs_on_limbs(
    session: &crate::mesh::GrowthSession,
    at: f64,
) -> (BTreeSet<u64>, BTreeMap<u64, u64>) {
    let pose = session.season_pose(at).unwrap();
    let (_, tree) = session
        .tree_at_season(pose, Default::default(), None)
        .unwrap();
    let up = |node: &Node| &tree.nodes[node.parent.unwrap() as usize];
    let (mut limbs, mut twigs) = (BTreeSet::new(), BTreeMap::new());
    for node in &tree.nodes {
        if node.kind != NodeKind::Twig {
            limbs.insert(node.identity.birth_order());
        } else if up(node).branch != node.branch {
            let mut foot = up(node);
            while foot.kind == NodeKind::Twig {
                foot = up(foot);
            }
            twigs.insert(node.identity.birth_order(), foot.identity.birth_order());
        }
    }
    (limbs, twigs)
}

#[cfg(feature = "geometry")]
#[test]
fn incremental_growth_session_and_within_year_unfolding() {
    use crate::mesh::{self, GrowthSession};
    use crate::presets::Preset;

    // 1. Exact integer-year equivalence against mesh::drawn() across broadleaf,
    //    conifer, and palm (proving shared pipeline::from_tree + clothe parity).
    for (id, age) in [
        ("oregon-white-oak", 15u32),
        ("norway-spruce", 12u32),
        ("date-palm", 12u32),
    ] {
        let mut f = Preset::from_id(id).unwrap().parameters();
        f.skeleton.seed = 42;
        f.age = f64::from(age);
        let mut sess = GrowthSession::begin(f.clone()).unwrap();
        for y in 1..=age {
            assert_eq!(sess.grow_to(f64::from(y)).unwrap(), y);
        }
        let full = mesh::drawn(&f).unwrap();
        let sess_full = sess.drawn(f64::from(age)).unwrap();
        assert_eq!(
            sess_full.curve, full.curve,
            "{id}: exact integer-year curve"
        );
        assert_eq!(
            sess_full.foliage.instances, full.foliage.instances,
            "{id}: exact integer-year foliage instances"
        );
        assert_eq!(
            sess_full.bounds, full.bounds,
            "{id}: exact integer-year bounds"
        );
    }

    // 2. Oak within-year unfolding: autumn colouring -> bare winter -> spring -> summer.
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.skeleton.seed = 42;
    oak.age = 15.0;
    let mut s_oak = GrowthSession::begin(oak.clone()).unwrap();
    let full = mesh::drawn(&oak).unwrap();
    // The year is grown when its buds open: until then the last one stands.
    assert_eq!(s_oak.grow_to(14.55).unwrap(), 14);
    assert!(
        s_oak.colouring(14.28).unwrap() > 0.7,
        "oak colours in autumn"
    );
    let winter = s_oak.drawn(14.55).unwrap();
    assert_eq!(
        winter.foliage.instances.len(),
        0,
        "oak drops leaves in winter"
    );
    assert!(
        winter.curve.points.len() < full.curve.points.len(),
        "winter wood omits newest year flush before spring budburst"
    );
    assert_eq!(s_oak.grow_to(14.82).unwrap(), 15);
    let spring = s_oak.drawn(14.82).unwrap();
    assert!(
        spring.foliage.instances.len() > 0
            && spring.foliage.instances.len() <= full.foliage.instances.len(),
        "spring budburst unfurls leaves"
    );
    assert_eq!(s_oak.colouring(15.0).unwrap(), 0.0, "summer oak is green");

    // 3. Direct per-segment spring parent-child attachment proof on Norway spruce
    //    (dense same-year whorl laterals on elongating parents).
    let mut spruce = crate::controls::family(Preset::NorwaySpruce);
    spruce.skeleton.seed = 42;
    spruce.age = 12.0;
    {
        use super::convert::tree_from_parts;
        use super::engine::GrowthSession as CoreSession;
        use super::traits::ModelConstants;
        use super::SeasonPose;
        use crate::pipeline::GrowInput;
        use std::collections::HashMap;

        let traits = spruce.traits.to_traits();
        let mut core = CoreSession::begin(traits, ModelConstants::default(), 42);
        core.try_grow_to(12).unwrap();
        let sagged = core.try_sag().unwrap();
        let grow_in = GrowInput::of(&spruce).unwrap();
        let pose_early = SeasonPose::annual(11.80, &Default::default(), traits.leaf_years, false);
        let pose_late = SeasonPose::annual(11.88, &Default::default(), traits.leaf_years, false);
        let t_early = tree_from_parts(
            core.arena(),
            core.last_light(),
            &sagged,
            12,
            &traits,
            &grow_in,
            pose_early,
        )
        .unwrap();
        let t_late = tree_from_parts(
            core.arena(),
            core.last_light(),
            &sagged,
            12,
            &traits,
            &grow_in,
            pose_late,
        )
        .unwrap();
        let t_summer = tree_from_parts(
            core.arena(),
            core.last_light(),
            &sagged,
            12,
            &traits,
            &grow_in,
            SeasonPose::summer(),
        )
        .unwrap();
        assert!(
            t_early.crossover < t_late.crossover && t_late.crossover <= t_summer.crossover,
            "spring unfolds progressively as parent shoots reach lateral buds"
        );
        let to_yup = |p: [f64; 3]| crate::math::Vec3::new(p[0], p[2], -p[1]);
        // At 11.80 (early spring), every same-year lateral with t_on_par >= shoot_elong is omitted.
        let early_ids: std::collections::HashSet<_> = t_early.nodes[1..t_early.crossover]
            .iter()
            .map(|n| n.identity)
            .collect();
        let mut skipped_unreached = 0usize;
        for (i, s) in core.arena().segs.iter().enumerate() {
            if !s.alive() || s.parent == u32::MAX || s.birth_year != 12 {
                continue;
            }
            let pu = s.parent as usize;
            let par = &core.arena().segs[pu];
            if par.birth_year != 12 {
                continue;
            }
            let pp0 = to_yup(sagged.bases[pu]);
            let pp1 = to_yup(sagged.tips[pu]);
            let pv = pp1 - pp0;
            let plen2 = pv.dot(pv);
            if plen2 <= 1e-9 {
                continue;
            }
            let t_on_par = ((to_yup(sagged.bases[i]) - pp0).dot(pv) / plen2).clamp(0.0, 1.0);
            if t_on_par >= pose_early.shoot_elong {
                assert!(
                    !early_ids.contains(&crate::tree::NodeIdentity::lineage(s.key.wrapping_add(1))),
                    "unreached lateral bud (t={t_on_par:.3} >= elong={:.3}) must be skipped",
                    pose_early.shoot_elong
                );
                skipped_unreached += 1;
            }
        }
        assert!(
            skipped_unreached > 0,
            "spruce early spring must skip unreached whorl buds"
        );

        // At 11.88 (late spring), verify the ACTUAL emitted parent link and node
        // position of every emitted same-year child sit strictly on the shortened
        // parent span (testing the real Tree topology that surface::curve renders).
        let mut late_idx_by_id = HashMap::new();
        for (ni, node) in t_late
            .nodes
            .iter()
            .enumerate()
            .take(t_late.crossover)
            .skip(1)
        {
            late_idx_by_id.insert(node.identity, ni);
        }
        // A segment's contiguous identity offsets include both regular
        // stations and inserted buds. Their emitted order follows the wood.
        let stations = |key: u64| {
            let mut ids: Vec<_> = (1..)
                .map_while(|offset| {
                    late_idx_by_id
                        .get(&crate::tree::NodeIdentity::lineage(
                            key.wrapping_add(offset),
                        ))
                        .copied()
                })
                .collect();
            ids.sort_unstable();
            ids
        };
        let mut checked_same_year_pairs = 0usize;
        let mut interior_anchored: Vec<(crate::math::Vec3, crate::math::Vec3)> = Vec::new();
        for (i, s) in core.arena().segs.iter().enumerate() {
            if !s.alive() || s.parent == u32::MAX || s.birth_year != 12 {
                continue;
            }
            let pu = s.parent as usize;
            let par = &core.arena().segs[pu];
            if par.birth_year != 12 {
                continue;
            }
            let child = stations(s.key);
            let Some(&ci) = child.first() else {
                continue;
            };
            let parent = stations(par.key);
            let p_tip = t_late.nodes[*parent.last().unwrap()].position;
            let p_p0 = t_late.nodes[t_late.nodes[parent[0]].parent.unwrap() as usize].position;
            let pv_actual = p_tip - p_p0;
            let actual_len2 = pv_actual.dot(pv_actual);
            if actual_len2 <= 1e-9 {
                continue;
            }
            // Check the ACTUAL rendered parent node linked by `c_node.parent`.
            let c_node = &t_late.nodes[ci];
            let c_tip_pos = t_late.nodes[*child.last().unwrap()].position;
            let par_node_pos = t_late.nodes[c_node.parent.unwrap() as usize].position;
            let t_par_link = (par_node_pos - p_p0).dot(pv_actual) / actual_len2;
            let proj_par = p_p0 + pv_actual * t_par_link;
            let perp_par = (par_node_pos - proj_par).length();
            assert!(
                (-1e-4..=1.0 + 1e-4).contains(&t_par_link) && perp_par < 1e-4,
                "actual child parent node must lie on shortened parent span (t={t_par_link:.4}, perp={perp_par:.6})"
            );
            let pv_full = to_yup(sagged.tips[pu]) - to_yup(sagged.bases[pu]);
            let fraction = ((to_yup(sagged.bases[i]) - to_yup(sagged.bases[pu])).dot(pv_full)
                / pv_full.length_squared())
            .clamp(0., 1.);
            let intended = p_p0 + pv_full * fraction;
            let distance = |idx: usize| t_late.nodes[idx].position.distance(intended);
            let nearest = parent
                .iter()
                .copied()
                .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
                .unwrap();
            assert_eq!(
                c_node.parent,
                Some(nearest as u32),
                "bud must use its nearest emitted parent station"
            );
            if distance(nearest) + 1e-5 < p_tip.distance(intended) {
                assert_eq!(c_node.shoot.bud_fate, crate::tree::BudFate::Lateral);
                interior_anchored.push((par_node_pos, c_tip_pos));
            }
            let step_dist = (c_node.position - par_node_pos).length();
            let max_reach = s.length + 1e-3;
            assert!(
                step_dist <= max_reach,
                "rendered child segment ({step_dist:.4} m) exceeds shortened reach ({max_reach:.4} m)"
            );
            checked_same_year_pairs += 1;
        }
        assert!(
            checked_same_year_pairs > 0 && !interior_anchored.is_empty(),
            "spruce late spring must exercise both same-year pairs ({checked_same_year_pairs}) and interior-anchored buds ({})",
            interior_anchored.len()
        );

        // Verify 1-to-1 rendered CurveRun identity: every qualifying interior-anchored
        // lateral maps to its OWN distinct non-trunk CurveRun through `mid_pos`
        // and reaching that lateral's `c_tip_pos` (no run reuse across laterals).
        let mut s_curve = GrowthSession::begin(spruce.clone()).unwrap();
        s_curve.grow_to(12.0).unwrap();
        let late_mesh = s_curve.drawn(11.88).unwrap();
        let mut used_runs = std::collections::HashSet::new();
        for &(mid_pos, tip_pos) in &interior_anchored {
            let found = late_mesh.curve.runs.iter().enumerate().find(|(ri, run)| {
                if run.trunk || used_runs.contains(ri) {
                    return false;
                }
                let start = run.first as usize;
                let end = start + run.count as usize;
                // Its own line starts at the bud; where it is the stouter way
                // on, its bearer's line runs through the bud and out along it.
                let start_ok = (late_mesh.curve.points[start].centre - mid_pos).length() < 0.03
                    || late_mesh.curve.points[start..end]
                        .iter()
                        .any(|pt| (pt.centre - mid_pos).length() < 1e-3);
                let tip_ok = late_mesh.curve.points[start..end]
                    .iter()
                    .any(|pt| (pt.centre - tip_pos).length() < 0.015);
                start_ok && tip_ok
            });
            let (ri, _) = found.unwrap_or_else(|| {
                panic!(
                    "expected a distinct rendered CurveRun through {mid_pos:?} and reaching {tip_pos:?}"
                )
            });
            used_runs.insert(ri);
        }
        assert_eq!(used_runs.len(), interior_anchored.len());
    }

    // 4. First-year seedling (age = 1) unfolds strictly during year-1 spring while
    //    keeping the root stem intact in winter.
    let mut y1 = oak.clone();
    y1.age = 1.0;
    let mut s_y1 = GrowthSession::begin(y1.clone()).unwrap();
    assert_eq!(s_y1.grow_to(0.55).unwrap(), 0);
    let y1_winter = s_y1.drawn(0.55).unwrap();
    assert_eq!(s_y1.grow_to(1.0).unwrap(), 1);
    let y1_spring = s_y1.drawn(0.84).unwrap();
    let y1_summer = s_y1.drawn(1.0).unwrap();
    assert!(
        y1_winter.curve.points.len() >= 2
            && y1_winter.curve.points.len() < y1_summer.curve.points.len(),
        "year-1 winter keeps root stem and strictly omits unemerged year-1 flushes"
    );
    assert!(
        y1_winter.bounds.max.y < y1_spring.bounds.max.y
            && y1_spring.bounds.max.y < y1_summer.bounds.max.y,
        "year-1 height grows strictly from winter ({}) -> spring ({}) -> summer ({})",
        y1_winter.bounds.max.y,
        y1_spring.bounds.max.y,
        y1_summer.bounds.max.y
    );

    // 5. Evergreen Norway spruce retains needles through winter with zero autumn colouring,
    //    and rendered late-spring Curve runs stay strictly inside the summer envelope.
    let mut s_spruce = GrowthSession::begin(spruce.clone()).unwrap();
    s_spruce.grow_to(11.28).unwrap();
    assert_eq!(s_spruce.colouring(11.28).unwrap(), 0.0);
    let spruce_winter = s_spruce.drawn(11.55).unwrap();
    let (limbs, winter) = twigs_on_limbs(&s_spruce, 11.55);
    s_spruce.grow_to(12.0).unwrap();
    let spruce_late = s_spruce.drawn(11.88).unwrap();
    // The runs are compared at 11.91, for until the new shoots have their length
    // the tree still has last summer's twigs, so that it keeps its height.
    let spruce_grown = s_spruce.drawn(11.91).unwrap();
    let spruce_summer = s_spruce.drawn(12.0).unwrap();
    assert!(
        spruce_winter.foliage.instances.len() > 0,
        "evergreen spruce retains needles through winter"
    );
    assert!(
        spruce_grown.curve.runs.len() <= spruce_summer.curve.runs.len()
            && spruce_late.bounds.max.y <= spruce_summer.bounds.max.y + 1e-4,
        "rendered late-spring curve stays bounded by full summer"
    );
    // Until then last year's wood bears the twigs of last summer and no other.
    let (_, late) = twigs_on_limbs(&s_spruce, 11.88);
    let old: Vec<_> = late.iter().filter(|(_, on)| limbs.contains(on)).collect();
    println!("{} of {} twigs in late spring", old.len(), winter.len());
    assert!(old.iter().all(|(twig, _)| winter.contains_key(twig)));
    assert!(old.len() * 100 >= winter.len() * 97);

    // 6. Continuity across section_roundness (no step at 0.5) and leaf_years
    //    (zero activation jump at 1.0 -> 1.0 + 1e-9 and smooth ramp across 1.0..4.0).
    let round_counts: Vec<usize> = [0.0, 0.25, 0.47, 0.49, 0.50, 0.51, 0.53, 0.75, 1.0]
        .into_iter()
        .map(|r| {
            let mut m = oak.clone();
            m.age = 10.0;
            m.element.section_roundness = r;
            let dm = mesh::drawn(&m).unwrap();
            assert!(
                dm.foliage.instances.len() > 0
                    && dm.foliage.instances.len() <= m.canopy.max_instances
            );
            dm.foliage.instances.len()
        })
        .collect();
    // The count falls all the way from broadleaf to needled, so a step at
    // one half is what the 0.02 across it moves over the 0.02 either side,
    // each with its sign: a rise against the fall is a step too.
    let fall = |a: usize, b: usize| round_counts[a] as f64 - round_counts[b] as f64;
    let step_at_half = fall(3, 5) - 0.5 * (fall(2, 3) + fall(5, 6));
    let base_half = round_counts[4].max(1);
    assert!(
        step_at_half.abs() / (base_half as f64) < 0.05,
        "section_roundness 0.49->0.51 must be smooth, got {round_counts:?}"
    );

    let ev_counts: Vec<crate::pipeline::executor::LeafArea> =
        [1.0, 1.0 + 1e-9, 1.05, 1.5, 2.5, 4.0]
            .into_iter()
            .map(|ly| {
                let mut m = spruce.clone();
                m.age = 8.0;
                m.traits.wood.leaf_years = ly;
                let grown = crate::pipeline::executor::grow(&m).unwrap();
                grown.expansion().unwrap().leaf_area().unwrap().unwrap()
            })
            .collect();
    // What a shoot covers follows the leaves it still holds, by degree.
    let (none, hair) = (ev_counts[0], ev_counts[1]);
    assert!((hair.cover - none.cover).abs() < 1e-9);
    assert_eq!(
        crate::pipeline::executor::LeafArea {
            cover: none.cover,
            ..hair
        },
        none,
        "evergreen activation near zero (1.0 -> 1.0+1e-9) must have zero discrete jump, got {ev_counts:?}"
    );
    // A year's leaf feeds another tree, and this small one carries two thirds
    // more of it at 1.05: how that leaf is set out is what must not step.
    // It is each tree's chance: 14 of 24 kept to 5 % before shoots differed in
    // strength, the worst off by 25 %, and 16 since, the worst by 18 %.
    let set_out = |seed: u32| {
        let [now, more] = [1.0, 1.05].map(|leaf_years| {
            let mut m = spruce.clone();
            (m.age, m.skeleton.seed) = (8.0, seed);
            m.traits.wood.leaf_years = leaf_years;
            let grown = crate::pipeline::executor::grow(&m).unwrap();
            let leaf = grown.expansion().unwrap().leaf_area().unwrap().unwrap();
            leaf.placed as f64 / leaf.carried
        });
        (more / now - 1.).abs()
    };
    over_seeds("a spruce's leaf at 1.05 leaf years", 24, 0.05, set_out).holds(8, 0.51);

    // 7. Scale-invariant conifer foliage fitting: doubling supernatural scale
    //    preserves exact conifer instance count (zero scale-mismatch rejection/overhang).
    let mut sp_1x = spruce.clone();
    sp_1x.age = 8.0;
    let mut sp_2x = sp_1x.clone();
    sp_2x.supernatural.enabled = true;
    sp_2x.supernatural.scale = 2.0;
    let m_1x = mesh::drawn(&sp_1x).unwrap();
    let m_2x = mesh::drawn(&sp_2x).unwrap();
    assert_eq!(
        m_1x.foliage.instances.len(),
        m_2x.foliage.instances.len(),
        "conifer span fitting must be invariant to crown.scale"
    );

    // 8. Public GrowthSession same-age retry at the horizon recovers pending creep:
    //    drawing refuses while creep is pending, then retrying grow_to(horizon)
    //    completes creep and restores drawing cleanly.
    let mut s_retry = GrowthSession::begin(sp_1x.clone()).unwrap();
    assert_eq!(s_retry.grow_to(8.0).unwrap(), 8);
    s_retry.mark_pending_creep_for_test();
    assert!(
        matches!(
            s_retry.drawn(8.0),
            Err(crate::Error::Memory {
                store: "sag pose",
                ..
            })
        ),
        "drawn() must refuse an incompletely committed year while creep is pending"
    );
    assert_eq!(
        s_retry.grow_to(8.0).unwrap(),
        8,
        "retrying grow_to at the horizon must execute pending creep"
    );
    assert!(
        s_retry.drawn(8.0).unwrap().foliage.instances.len() > 0,
        "drawn() succeeds after same-age horizon retry completes pending creep"
    );

    // 9. Living wood biomechanics: existing lateral branches visibly bend and roll
    //    over successive years, and bare winter lifts deciduous limbs slightly above
    //    their summer leaf-loaded pose (exact carbon conservation maintained).
    {
        use super::engine::GrowthSession as CoreSession;
        use super::traits::ModelConstants;

        let traits = oak.traits.to_traits();
        // Use seed 1 (Studio's canonical seed) whose year-8 primary limbs survive
        // through year 16 instead of self-pruning off the lower bole.
        let mut core = CoreSession::begin(traits, ModelConstants::default(), 1);
        core.try_grow_to(8).unwrap();
        let snap8: Vec<(u64, [f32; 3], [f32; 3])> = core
            .arena()
            .segs
            .iter()
            .filter(|s| s.alive() && s.order > 0)
            .map(|s| (s.key, s.heading, s.side))
            .collect();
        core.try_grow_to(16).unwrap();
        let mut max_head_delta = 0.0_f64;
        let mut max_side_delta = 0.0_f64;
        for &(key, h8, sd8) in &snap8 {
            if let Some(s16) = core.arena().segs.iter().find(|s| s.alive() && s.key == key) {
                let dh = ((f64::from(s16.heading[0] - h8[0])).powi(2)
                    + (f64::from(s16.heading[1] - h8[1])).powi(2)
                    + (f64::from(s16.heading[2] - h8[2])).powi(2))
                .sqrt();
                let ds = ((f64::from(s16.side[0] - sd8[0])).powi(2)
                    + (f64::from(s16.side[1] - sd8[1])).powi(2)
                    + (f64::from(s16.side[2] - sd8[2])).powi(2))
                .sqrt();
                if dh > max_head_delta {
                    max_head_delta = dh;
                }
                if ds > max_side_delta {
                    max_side_delta = ds;
                }
            }
        }
        assert!(
            max_head_delta > 0.02 && max_side_delta > 0.01,
            "existing oak limbs must visibly bend ({max_head_delta:.4} rad) and roll ({max_side_delta:.4} rad) from yr 8->16"
        );
        // Bare winter (leaf_load = 0.0) lifts elastic tips above summer (leaf_load = 1.0).
        let pose_winter = core.try_sag_at(0.0).unwrap();
        let pose_summer = core.try_sag_at(1.0).unwrap();
        let mut max_lift_m = 0.0_f64;
        for (i, s) in core.arena().segs.iter().enumerate() {
            if s.alive() && s.order > 0 {
                let lift = pose_winter.tips[i][2] - pose_summer.tips[i][2];
                if lift > max_lift_m {
                    max_lift_m = lift;
                }
            }
        }
        assert!(
            max_lift_m > 0.005,
            "bare winter must visibly relax limbs upward relative to summer leaf load (max lift {max_lift_m:.4} m)"
        );
    }
}

/// A preset grows in without a blink and is drawn in every month of its last
/// year: one test each, so that they grow side by side.
#[cfg(feature = "geometry")]
mod grow_in_and_full_year_playback {
    use crate::mesh::GrowthSession;
    use crate::presets::Preset;

    #[test]
    fn ordinary() {
        plays(Preset::Ordinary);
    }

    #[test]
    fn oregon_white_oak() {
        plays(Preset::OregonWhiteOak);
    }

    #[test]
    fn norway_spruce() {
        plays(Preset::NorwaySpruce);
    }

    #[test]
    fn european_beech() {
        plays(Preset::EuropeanBeech);
    }

    #[test]
    fn silver_birch() {
        plays(Preset::SilverBirch);
    }

    #[test]
    fn date_palm() {
        plays(Preset::DatePalm);
    }

    #[test]
    fn telperion() {
        plays(Preset::Telperion);
    }

    #[test]
    fn laurelin() {
        plays(Preset::Laurelin);
    }

    fn plays(preset: Preset) {
        let (name, fam) = (format!("{preset:?}"), preset.parameters());
        let horizon = fam.age as u32;
        let mut sess = GrowthSession::begin(fam.clone())
            .unwrap_or_else(|e| panic!("{name}: begin failed: {e}"));
        let mut prev_leaves = 0usize;
        // Exercise early years, the exact age-36 ordinary spring repro, and final years.
        let mut sample_years: Vec<u32> = (1..=horizon.min(4)).collect();
        if horizon >= 36 {
            sample_years.push(36);
        }
        if horizon > 4 {
            sample_years.push(horizon - 1);
            sample_years.push(horizon);
        }
        sample_years.sort_unstable();
        sample_years.dedup();
        for y in sample_years {
            for frac in [0.35, 0.70, 1.0] {
                let at = if frac == 1.0 {
                    f64::from(y)
                } else {
                    f64::from(y - 1) + frac
                };
                sess.unfold_to(at)
                    .unwrap_or_else(|e| panic!("{name} unfold_to({at}) failed: {e}"));
                let mesh = sess
                    .drawn_growth(at)
                    .unwrap_or_else(|e| panic!("{name} drawn_growth({at}) failed: {e}"));
                // Continuous `grow in` unfolding must never blink deciduous crowns bare.
                if y > 4 && frac < 1.0 && prev_leaves > 0 {
                    assert!(
                        mesh.foliage.instances.len() * 2 >= prev_leaves,
                        "{name} at {at} dropped foliage sharply ({} vs prev {prev_leaves})",
                        mesh.foliage.instances.len()
                    );
                }
                if frac == 1.0 {
                    prev_leaves = mesh.foliage.instances.len();
                }
            }
            // Also verify spring seasonal draw at every sampled year (catches tip_r > r).
            sess.drawn(f64::from(y - 1) + 0.78)
                .unwrap_or_else(|e| panic!("{name} spring drawn({y}-0.22) failed: {e}"));
        }
        sess = GrowthSession::begin(fam).unwrap();
        for k in 1..=12 {
            let at = f64::from(horizon - 1) + f64::from(k) / 12.0;
            sess.grow_to(at)
                .unwrap_or_else(|e| panic!("{name} year grow_to({at}) failed: {e}"));
            sess.drawn(at)
                .unwrap_or_else(|e| panic!("{name} year drawn({at}) failed: {e}"));
        }
    }
}

fn competition_tree(seed: u64) -> super::GrowthSession {
    super::GrowthSession::begin(
        GrowthTraits::default().to_traits(),
        ModelConstants::default(),
        seed,
    )
}

fn neighbor(x: f64, crown: crate::CrownSummary) -> crate::ExternalCanopy {
    crate::ExternalCanopy::from_world([0.; 3], 0., [x, 0., 0.], 0., crown)
}

#[test]
fn competition_saplings_shift_away_and_carry_fewer_shoots_on_the_shaded_flank() {
    let mut adult = competition_tree(42);
    adult.grow_to(40);
    let crown = adult.crown_summary();
    let counts = |t: &super::GrowthSession| {
        let mut n = [0u64; 2];
        for (i, s) in t.arena().segs.iter().enumerate() {
            if s.alive() {
                n[(s.midpoint_v3()[0] > 0.) as usize] += t.arena().seg_shoots(i) as u64;
            }
        }
        n
    };
    for seed in [1001, 42, 123] {
        let mut solo = competition_tree(seed);
        let mut shaded = competition_tree(seed);
        shaded.set_external_canopies(vec![neighbor(4., crown)]);
        solo.grow_to(15);
        shaded.grow_to(15);
        let dx = shaded.crown_summary().center[0] - solo.crown_summary().center[0];
        let [left, right] = counts(&solo);
        let [gap, shade] = counts(&shaded);
        eprintln!("{seed}: dx={dx:.4} m, shoots [-X,+X] [{left},{right}] -> [{gap},{shade}]");
        assert!(dx < -0.01);
        // Fewer live shoots both in absolute count and as a share of
        // the crown, so a uniformly smaller tree cannot pass.
        assert!(shade * 4 < right * 3 && shade * left < right * gap);
    }
}

/// Two trees 2 m apart lean away from each other, each by 0.05 m at least. A
/// pair counts by the one that leans away less; a lean away is below zero.
#[test]
fn competition_peers_branch_apart_in_five_year_waves() {
    let lean = |seed: u32| {
        let pair = [2 * u64::from(seed) - 1, 2 * u64::from(seed)];
        let [mut a, mut b] = pair.map(competition_tree);
        for year in [5, 10, 15, 20, 25] {
            a.set_external_canopies(vec![neighbor(2., b.crown_summary())]);
            b.set_external_canopies(vec![neighbor(-2., a.crown_summary())]);
            a.grow_to(year);
            b.grow_to(year);
        }
        let [dx_a, dx_b] = [(&a, pair[0]), (&b, pair[1])].map(|(tree, seed)| {
            let mut solo = competition_tree(seed);
            solo.grow_to(25);
            tree.crown_summary().center[0] - solo.crown_summary().center[0]
        });
        worst_of([dx_a, -dx_b])
    };
    over_seeds("the lean of two neighbours", 24, -0.05, lean).holds(15, 0.);
}

#[test]
#[ignore = "timing probe for five synchronized waves"]
fn competition_speed() {
    let mut peer = competition_tree(42);
    let waves = [5, 10, 15, 20, 25].map(|year| {
        let canopy = peer.crown_summary();
        peer.grow_to(year);
        (year, canopy)
    });
    let mut times = [Vec::new(), Vec::new()];
    for round in 0..12 {
        for mode in [round % 2, 1 - round % 2] {
            let mut tree = competition_tree(1001);
            let start = std::time::Instant::now();
            for (year, crown) in waves {
                if mode == 1 {
                    tree.set_external_canopies(
                        (0..8)
                            .map(|i| {
                                let a = i as f64 * std::f64::consts::FRAC_PI_4;
                                crate::ExternalCanopy::from_world(
                                    [0.; 3],
                                    0.,
                                    [3. * a.cos(), 0., 3. * a.sin()],
                                    a,
                                    crown,
                                )
                            })
                            .collect(),
                    );
                }
                tree.grow_to(year);
                std::hint::black_box(tree.crown_summary());
            }
            times[mode].push(start.elapsed().as_micros());
        }
    }
    for samples in &mut times {
        samples.sort();
        eprintln!("growth us {samples:?}");
    }
}

#[test]
fn competition_all_nine_sky_rays_reach_beyond_the_sapling_grid() {
    use super::light::{sky_directions, LightScratch};
    let p = [-0.25, -0.25, 1.0];
    let mut scratch = LightScratch::default();
    for (ray, share) in sky_directions() {
        // At ten metres this sphere intersects only this ray. A full
        // diameter at k=0.5 and unit leaf area density gives depth 1.
        let crown = crate::CrownSummary {
            center: std::array::from_fn(|a| p[a] + 10. * ray[a]),
            radius: 1.,
            half_height: 1.,
            leaf_area: 4. * std::f64::consts::PI / 3.,
            extinction_k: 0.5,
        };
        let canopy = neighbor(0., crown);
        for count in [1, 2] {
            let field = LightField::try_build_with_neighbors(
                &[(p, 1e-10)],
                0.5,
                &mut scratch,
                &[canopy, canopy][..count],
                &Default::default(),
            )
            .unwrap();
            let expected = 1. - share * (1. - (-(count as f64)).exp());
            assert_eq!(field.node_count, 2 * 2 * 4); // two cells down to the ground
            assert!((field.sample(p) - expected).abs() < 1e-6, "{ray:?}");
            let beyond = std::array::from_fn(|a| p[a] + 2. * ray[a]);
            assert!((field.sample(beyond) - expected).abs() < 1e-6);
        }
    }
}

#[cfg(feature = "geometry")]
#[test]
fn competition_empty_neighbors_keep_wood_and_foliage_bytes() {
    use crate::{mesh::GrowthSession, presets::Preset};
    let mut f = Preset::Ordinary.parameters();
    f.age = 15.;
    let mut solo = GrowthSession::begin(f.clone()).unwrap();
    let mut cleared = GrowthSession::begin(f).unwrap();
    cleared.set_external_canopies(vec![neighbor(0., solo.crown_summary())]);
    cleared.set_external_canopies(vec![]);
    solo.grow_to(15.).unwrap();
    cleared.grow_to(15.).unwrap();
    assert_eq!(solo.crown_summary(), cleared.crown_summary());
    let a = solo.drawn(15.).unwrap();
    let b = cleared.drawn(15.).unwrap();
    assert!(!a.curve.points.is_empty() && !a.foliage.instances.leaves.is_empty());
    assert_eq!(a.curve.packed(), b.curve.packed());
    assert_eq!(a.curve.packed_clusters(), b.curve.packed_clusters());
    assert_eq!(a.curve, b.curve);
    assert_eq!(a.foliage.instances, b.foliage.instances);
}

#[test]
fn branching_is_dormant_on_an_unbranched_axis() {
    let mc = ModelConstants::default();
    let palm = crate::presets::Preset::DatePalm
        .parameters()
        .traits
        .to_traits();
    assert_eq!(palm.branch_readiness, 0.0);
    let mut competing = palm;
    competing.sympodial_abort = 1.0;
    competing.whorl_strength = 1.0;
    for seed in 1..=10 {
        let a = grow_closed_loop(&palm, &mc, seed, 40);
        let b = grow_closed_loop(&competing, &mc, seed, 40);
        assert!(a.alive && b.alive);
        assert!(a
            .arena
            .segs
            .iter()
            .chain(&b.arena.segs)
            .all(|s| s.order == 0));
        assert_eq!(a.sagged.tips, b.sagged.tips);
    }
}

#[test]
fn relay_walk_keeps_the_leader_and_recruits_a_weak_sister_first() {
    // Fully fund a flush above the inhibition zone, then check that the
    // sister stays weak a year on even at minimum apical control.
    // The sister shares the leader's parent, unlike ordinary laterals.
    let mut traits = GrowthTraits::default().to_traits();
    traits.shoot_max_m = 4.5;
    traits.apical_control = 0.05;
    let mc = ModelConstants {
        seed_init_nsc: 10.0,
        ..Default::default()
    };
    let mut previous = 0.0;
    let mut leader = None;
    let mut intermediate = false;
    for tick in 0..=100 {
        traits.sympodial_abort = f64::from(tick) * 0.01;
        let g = grow_closed_loop(&traits, &mc, 7, 3);
        let segs = &g.arena.segs;
        let first = |s: &super::arena::Segment| s.parent == 0 && s.order == 0;
        let trunk = segs.iter().position(first).unwrap();
        let mut fork = segs
            .iter()
            .filter(|s| s.parent as usize == trunk && s.birth_year == 2);
        let primary = fork.next().unwrap();
        assert_eq!(*leader.get_or_insert(primary.key), primary.key);
        let mut fraction = 0.0;
        if let Some(sister) = fork.next() {
            fraction = sister.length / primary.length;
            if fraction < 0.5 {
                let step = mc.relay_pa_frac * traits.pa_step_eff(&mc);
                assert!((sister.pa - segs[trunk].pa - step).abs() < 1e-12);
                assert!((f64::from(sister.recruitment) - fraction).abs() < 1e-6);
                assert!(sister.extension(&traits, &mc) <= 1.4 * fraction + 1e-6);
                let idx = g
                    .arena
                    .segs
                    .iter()
                    .position(|s| s.key == sister.key)
                    .unwrap();
                for child in g.arena.segs.iter().filter(|s| s.parent as usize == idx) {
                    assert!(child.length <= traits.shoot_max_m * fraction * 1.4);
                }
                intermediate = true;
            }
        }
        assert!(
            (0.0..0.25).contains(&(fraction - previous)),
            "{tick}: {previous} -> {fraction}"
        );
        previous = fraction;
    }
    assert!(intermediate && previous > 0.99);
}

#[test]
fn readiness_walk_adds_small_buds_without_reseating_their_neighbours() {
    use super::rng::{norm, sub, V3};
    use std::collections::HashMap;

    let mc = ModelConstants {
        seed_init_nsc: 10.0,
        ..Default::default()
    };
    let mut traits = GrowthTraits::default().to_traits();
    let mut previous = HashMap::<u64, (V3, V3)>::new();
    for tick in 0..=500 {
        traits.branch_readiness = f64::from(tick) * 0.01;
        let g = grow_closed_loop(&traits, &mc, 7, 1);
        let mut current = HashMap::new();
        for s in g.arena.segs.iter().filter(|s| s.order > 0) {
            if let Some((base, tip)) = previous.remove(&s.key) {
                assert!(norm(sub(base, s.base_v3())) < 0.01);
                assert!(norm(sub(tip, s.tip_v3())) < 0.03);
            } else {
                assert!(s.length < 0.025, "tick {tick}: {}", s.length);
            }
            current.insert(s.key, (s.base_v3(), s.tip_v3()));
        }
        assert!(previous.is_empty());
        previous = current;
    }
    assert!(previous.len() >= 2);
}

#[test]
fn first_lateral_and_relay_begin_at_vanishing_length() {
    // Bisect first emergence independently of where a lineage's draw places it.
    // The supporting flush is fully funded and can carry even a tiny new bud.
    let mc = ModelConstants {
        seed_init_nsc: 10.0,
        ..Default::default()
    };
    for relay in [false, true] {
        let mut traits = GrowthTraits::default().to_traits();
        traits.whorl_strength = 0.0;
        traits.sympodial_abort = 0.0;
        if relay {
            traits.shoot_max_m = 4.5;
            traits.apical_control = 0.05;
            traits.branch_readiness = 5.0;
        }
        let mut lo = 0.0;
        let mut hi = if relay { 1.0 } else { 5.0 };
        let mut first = None;
        for _ in 0..52 {
            let mid = (lo + hi) * 0.5;
            if relay {
                traits.sympodial_abort = mid;
            } else {
                traits.branch_readiness = mid;
            }
            // The first shoot is too low to fork, the next one is not.
            let year = if relay { 2 } else { 1 };
            let g = grow_closed_loop(&traits, &mc, 7, year);
            let segs = &g.arena.segs;
            let bud = segs.iter().find(|s| {
                let bearer = segs.get(s.parent as usize);
                u32::from(s.birth_year) == year
                    && bearer.is_some_and(|b| {
                        s.order > b.order && (b.birth_year < s.birth_year) == relay
                    })
            });
            if let Some(s) = bud {
                hi = mid;
                first = Some((s.length, s.recruitment));
                assert!(s.tip_v3().iter().all(|v| v.is_finite()));
                assert!(s.section.is_finite());
            } else {
                lo = mid;
            }
        }
        let (length, share) = first.expect("the bud never emerged");
        assert!(
            length > 0.0 && length < 1e-12,
            "relay={relay} length={length:e}"
        );
        assert!(
            share > 0.0 && share < 1e-12,
            "relay={relay} share={share:e}"
        );
    }
}

#[path = "old_tree_tests.rs"]
mod old_tree;

#[test]
#[cfg(feature = "geometry")]
fn cherry_blossoms_do_not_overwinter() {
    use crate::{mesh::GrowthSession, presets::Preset};
    let f = Preset::from_id("yoshino-cherry").unwrap().parameters();
    let mut session = GrowthSession::begin(f).unwrap();
    let mut flowers = |at| {
        session.grow_to(at).unwrap();
        session
            .drawn(at)
            .unwrap()
            .organ
            .map_or(0, |o| o.instances.len())
    };
    assert_eq!(flowers(17.74), 0, "winter blossom count");
    assert!(flowers(18.0) > 0);
}

#[test]
#[cfg(feature = "geometry")]
fn autumn_retains_exactly_the_still_living_packed_blades() {
    use crate::{mesh::GrowthSession, presets::Preset};
    let mut f = Preset::OregonWhiteOak.parameters();
    f.age = 16.;
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(15.).unwrap();
    let summer = session.drawn(15.).unwrap().foliage.instances;
    let mut previous = summer.len();
    for age in [15.27, 15.29, 15.31] {
        let clock = f.leaf_phase(age)[0];
        let mut expected = summer
            .leaves
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, leaf)| {
                let axis = crate::pipeline::foliage::packed::leaf_turn(leaf[0]);
                let p =
                    crate::foliage::leaf_senescence(clock, summer.sky_visibility_at(i), axis, 0.);
                (p < 1.).then_some(leaf)
            })
            .collect::<Vec<_>>();
        let mut late = session.drawn(age).unwrap().foliage.instances;
        assert_eq!(late.len(), expected.len());
        assert!(late.len() < previous);
        // LOD prefix ordering is recomputed after compaction.
        late.leaves.sort_unstable();
        expected.sort_unstable();
        assert!(late.leaves == expected);
        previous = late.len();
    }
}

#[test]
fn nonflowering_trees_refuse_invalid_annual_rows_before_growth() {
    let mut family = crate::presets::Preset::OregonWhiteOak.parameters();
    for (key, value) in [
        ("budburst", 0.5),
        ("senescenceDuration", 0.),
        ("anthocyanin", 5.),
    ] {
        #[cfg(feature = "json")]
        {
            let mut wire = crate::params::metadata(&family);
            wire["bloom"][key] = value.into();
            assert!(
                matches!(crate::params::parse(&wire), Err(crate::Error::InvalidInput(name)) if name == key)
            );
        }
        let old = family.bloom;
        match key {
            "budburst" => family.bloom.budburst = value,
            "senescenceDuration" => family.bloom.senescence_duration = value,
            _ => family.bloom.anthocyanin = value,
        }
        assert!(
            matches!(crate::pipeline::GrowInput::of(&family), Err(crate::Error::InvalidInput(name)) if name == key)
        );
        family.bloom = old;
    }
}

#[test]
#[cfg(feature = "geometry")]
fn persistent_cohort_stays_green_through_midwinter() {
    use crate::{mesh::GrowthSession, presets::Preset};
    let mut f = Preset::OregonWhiteOak.parameters();
    f.age = 16.;
    f.traits.wood.leaf_years = 1.5;
    let mut session = GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(15.).unwrap();
    let summer = session.drawn(15.).unwrap().foliage.instances.len();
    for at in [15.4999, 15.5, 15.61] {
        let leaves = session.drawn(at).unwrap().foliage.instances;
        let [clock, _, _, retained] = f.leaf_phase(at);
        assert!(
            leaves.len() > summer / 4 && leaves.len() < summer * 3 / 4,
            "winter {} of {summer}",
            leaves.len()
        );
        for leaf in &leaves.leaves {
            let axis = crate::pipeline::foliage::packed::leaf_turn(leaf[0]);
            assert!(crate::pipeline::foliage::persistent(axis, retained));
            assert_eq!(
                crate::foliage::leaf_senescence(clock, 1., axis, retained),
                0.
            );
        }
    }
}

#[cfg(feature = "geometry")]
#[test]
fn retained_leaves_keep_their_size_and_prefix_during_budburst() {
    use crate::{mesh::GrowthSession, pipeline::Detail, presets::Preset};
    let mut f = Preset::OregonWhiteOak.parameters();
    f.age = 15.;
    f.traits.wood.leaf_years = 1.5;
    let mut session = GrowthSession::begin(f).unwrap();
    session.grow_to(14.5).unwrap();
    let winter = session.drawn(14.5).unwrap().foliage.instances;
    let thinned = session
        .drawn_with_detail(
            14.5,
            Detail {
                min_wood_radius: 0.,
                foliage_prefix: 0.1,
            },
        )
        .unwrap()
        .foliage
        .instances;
    let implied = thinned.len() as f64 / f64::from(thinned.source_prefix);
    assert!(
        (implied - winter.len() as f64).abs() < 1.,
        "{implied} vs {}",
        winter.len()
    );
    session.grow_to(15.).unwrap();
    let persistent_mean = |at| {
        let full = session.drawn(at).unwrap().foliage.instances;
        let mut count = 0;
        let mut total = 0.;
        for &leaf in &full.leaves {
            let x = crate::pipeline::foliage::packed::leaf_turn(leaf[0]);
            if x < 0. {
                count += 1;
                total += full.reference.scale(leaf);
            }
        }
        total / f64::from(count)
    };
    // The last new leaf has emerged, but has not reached its mature size.
    let ratio = persistent_mean(14.86001) / persistent_mean(14.85999);
    assert!(
        (ratio - 1.).abs() < 0.01,
        "retained blade size ratio {ratio}"
    );
}
