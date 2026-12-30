//! Unit tests for `/traits/form/basitony` (wire 475, `basitony-multistem`):
//! - 100% dormancy at `0.0` across all 12 shipped presets and unbranched palms,
//! - continuous `0.00 -> 1.00` parameter walk on fixed seed without collapse,
//! - across-seed structural diversity on River Birch, Common Hazel, and Mediterranean Olive,
//! - exact carbon/stock conservation (`< 1e-9`), structural sag stability, and grounded collar geometry.

use super::arena::Segment;
use super::engine::{grow_closed_loop, GrownTree};
use super::traits::ModelConstants;
use crate::presets::{Family, Preset};

const ALL_PRESETS: [Preset; 12] = [
    Preset::Ordinary,
    Preset::OregonWhiteOak,
    Preset::NorwaySpruce,
    Preset::ScotsPine,
    Preset::JapaneseMaple,
    Preset::EuropeanBeech,
    Preset::SilverBirch,
    Preset::WeepingWillow,
    Preset::DatePalm,
    Preset::YoshinoCherry,
    Preset::Telperion,
    Preset::Laurelin,
];

fn river_birch_family(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = seed;
    f.age = 40.0;
    // A river birch retains leader vigour while the basal stems establish.
    f.traits.form.apical_relax = 0.;
    f.traits.form.pa_aging_rate = 0.006;
    f.traits.form.apical_control = 0.69;
    f.traits.form.branch_readiness = 4.8;
    // Light reaches the foot of a clump that stands in the open.
    f.traits.form.neighbour_closeness = 0.0;
    f.traits.form.basitony = basitony;
    f
}

fn common_hazel_family(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = seed;
    f.age = 25.0;
    f.traits.form.height_scale = 9.0;
    f.traits.form.shoot_max_m = 0.55;
    f.traits.form.apical_control = 0.34;
    f.traits.form.branch_readiness = 3.2;
    f.traits.form.sympodial_abort = 0.25;
    f.traits.form.neighbour_closeness = 0.0;
    f.traits.form.lateral_planarity = 0.15;
    f.traits.form.basitony = basitony;
    f
}

fn mediterranean_olive_family(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = seed;
    f.age = 45.0;
    f.traits.form.height_scale = 10.0;
    f.traits.form.shoot_max_m = 0.45;
    f.traits.form.apical_control = 0.32;
    f.traits.form.sympodial_abort = 0.42;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.neighbour_closeness = 0.0;
    f.traits.form.wander_rad_per_m = 0.42;
    f.traits.form.wander_hi = 1.05;
    f.traits.wood.storage_parenchyma = 1.2;
    f.traits.wood.storage_focus = 0.35;
    f.traits.form.basitony = basitony;
    f
}

#[derive(Debug, Clone)]
struct StemMetrics {
    height_m: f64,
    collar_r_m: f64,
    basal_stems: usize,
    basal_heights: Vec<f64>,
    basal_azimuths: Vec<f64>,
    basal_radii: Vec<f64>,
    basal_tip_heights: Vec<f64>,
    max_reiter: f64,
}

fn measure_stems(g: &GrownTree) -> StemMetrics {
    let segs = &g.arena.segs;
    let mut height_m = 0.0_f64;
    for (i, s) in segs.iter().enumerate() {
        if s.alive() {
            height_m = height_m.max(g.sagged.tips[i][2]);
        }
    }
    let collar_r_m = (segs[0].section / std::f64::consts::PI).sqrt();

    // Find every living basal reiteration birth segment (reiter > 0 whose parent has reiter == 0).
    let mut birth_indices = Vec::new();
    let mut max_reiter = 0.0_f64;
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        let r = g.arena.seg_reiter(i);
        max_reiter = max_reiter.max(r);
        if r > 0.0 && s.parent != u32::MAX && g.arena.seg_reiter(s.parent as usize) == 0.0 {
            birth_indices.push(i);
        }
    }

    // For each basal birth segment, compute the max sagged tip height of its reiterated stem lineage.
    let mut owner = vec![usize::MAX; segs.len()];
    for (k, &bi) in birth_indices.iter().enumerate() {
        owner[bi] = k;
    }
    let mut basal_tip_heights = vec![0.0_f64; birth_indices.len()];
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        if owner[i] == usize::MAX && s.parent != u32::MAX {
            let po = owner[s.parent as usize];
            if po != usize::MAX {
                owner[i] = po;
            }
        }
        if owner[i] != usize::MAX {
            let k = owner[i];
            basal_tip_heights[k] = basal_tip_heights[k].max(g.sagged.tips[i][2]);
        }
    }

    let mut basal_heights = Vec::new();
    let mut basal_azimuths = Vec::new();
    let mut basal_radii = Vec::new();
    for &bi in &birth_indices {
        let b = g.sagged.bases[bi];
        let h = g.sagged.headings[bi];
        basal_heights.push(b[2]);
        basal_azimuths.push(h[1].atan2(h[0]));
        basal_radii.push((segs[bi].section / std::f64::consts::PI).sqrt());
    }

    StemMetrics {
        height_m,
        collar_r_m,
        basal_stems: birth_indices.len(),
        basal_heights,
        basal_azimuths,
        basal_radii,
        basal_tip_heights,
        max_reiter,
    }
}

#[test]
fn segment_remains_136_bytes_and_all_presets_are_dormant() {
    use super::propose::{CommittedNewSeg, Proposal};
    use super::sinks::SinkCandidate;
    assert_eq!(std::mem::size_of::<Segment>(), 136);
    // Verify neither transient candidate nor proposal-commit records widened on the dormant path.
    #[cfg(target_pointer_width = "64")]
    {
        assert_eq!(std::mem::size_of::<SinkCandidate>(), 112);
        assert_eq!(std::mem::size_of::<CommittedNewSeg>(), 152);
    }
    assert!(Proposal::default().meta_reiter.is_empty());
    let mc = ModelConstants::default();
    for preset in ALL_PRESETS {
        let mut fam = preset.parameters();
        let expected = if preset == Preset::JapaneseMaple {
            0.42
        } else {
            0.
        };
        assert_eq!(fam.traits.form.basitony, expected, "{preset:?}");
        fam.traits.form.basitony = 0.;

        fam.validate().expect("shipped preset validates");
        let g = grow_closed_loop(&fam.traits.to_traits(), &mc, 7, 15);
        assert!(
            g.arena.reiter.is_empty(),
            "{preset:?} must leave Arena::reiter empty when basitony == 0.0"
        );
        assert!(g.max_eps_flow < 1e-9);
        assert!(g.max_eps_stock < 1e-9);
    }
}

#[test]
fn unbranched_palm_remains_dormant_under_basitony() {
    let mc = ModelConstants::default();
    let base = Preset::DatePalm.parameters().traits.to_traits();
    let mut high = base;
    high.basitony = 1.0;
    let a = grow_closed_loop(&base, &mc, 7, 30);
    let b = grow_closed_loop(&high, &mc, 7, 30);
    assert!(a.alive && b.alive);
    assert!(b.arena.reiter.is_empty());
    assert_eq!(a.arena.segs.len(), b.arena.segs.len());
    assert_eq!(a.sagged.tips, b.sagged.tips);
}

#[test]
fn basitony_walk_on_river_birch_is_continuous_and_tall() {
    let mc = ModelConstants::default();
    let steps = [0.00, 0.25, 0.50, 0.75, 1.00];
    let mut metrics = Vec::new();
    for &b in &steps {
        let fam = river_birch_family(1, b);
        fam.validate().unwrap();
        let g = grow_closed_loop(&fam.traits.to_traits(), &mc, 1, 40);
        assert!(g.alive, "birch at basitony={b} must stay alive");
        assert!(
            g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9,
            "birch at basitony={b}: flow={:.3e} stock={:.3e}",
            g.max_eps_flow,
            g.max_eps_stock
        );
        let m = measure_stems(&g);
        eprintln!(
            "[birch walk b={b:.2}] H={:.2}m collar_r={:.3}m stems=1+{} max_reiter={:.2} heights={:?} tip_H={:?}",
            m.height_m, m.collar_r_m, m.basal_stems, m.max_reiter, m.basal_heights, m.basal_tip_heights
        );
        metrics.push(m);
    }
    // At 0.00: strictly single stem.
    assert_eq!(metrics[0].basal_stems, 0);
    // At 0.75 and 1.00: tall birch stature preserved (NOT collapsed into a 4 m bush!) and multi-stem.
    for &idx in &[3, 4] {
        assert!(
            metrics[idx].height_m >= 12.0,
            "River Birch at b={} must stay tall (>= 12 m), got {:.2} m",
            steps[idx],
            metrics[idx].height_m
        );
        assert!(
            metrics[idx].basal_stems >= 1,
            "River Birch at b={} should emerge basal stems",
            steps[idx]
        );
        let tallest_basal = metrics[idx]
            .basal_tip_heights
            .iter()
            .copied()
            .fold(0.0_f64, f64::max);
        assert!(
            tallest_basal >= 0.45 * metrics[idx].height_m,
            "River Birch reiterated basal stem should grow tall, got {tallest_basal:.2} m vs {:.2} m",
            metrics[idx].height_m
        );
    }
    // Reiteration strength increases monotonically across the walk.
    assert!(metrics[4].max_reiter >= metrics[2].max_reiter);
    assert!(metrics[2].max_reiter >= metrics[0].max_reiter);
}

#[test]
fn across_seed_diversity_for_birch_hazel_and_olive() {
    let mc = ModelConstants::default();
    let seeds: Vec<u32> = (1..=16).collect();

    for (label, builder) in [
        (
            "river_birch",
            (|s| river_birch_family(s, 0.80)) as fn(u32) -> Family,
        ),
        (
            "common_hazel",
            (|s| common_hazel_family(s, 0.95)) as fn(u32) -> Family,
        ),
        (
            "med_olive",
            (|s| mediterranean_olive_family(s, 0.70)) as fn(u32) -> Family,
        ),
    ] {
        let mut counts = Vec::new();
        let mut mean_heights = Vec::new();
        let mut all_heights = Vec::new();
        let mut first_az = Vec::new();
        for &seed in &seeds {
            let fam = builder(seed);
            fam.validate().unwrap();
            let g = grow_closed_loop(
                &fam.traits.to_traits(),
                &mc,
                u64::from(seed),
                fam.age as u32,
            );
            assert!(g.alive, "{label} seed {seed} must stay alive");
            assert!(
                g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9,
                "{label} seed {seed}: flow={:.3e} stock={:.3e}",
                g.max_eps_flow,
                g.max_eps_stock
            );
            let m = measure_stems(&g);
            eprintln!(
                "[{label} seed={seed:2}] H={:.2}m collar_r={:.3}m stems=1+{} heights={:?} radii={:?} tip_H={:?}",
                m.height_m, m.collar_r_m, m.basal_stems, m.basal_heights, m.basal_radii, m.basal_tip_heights
            );
            assert!(
                m.basal_stems >= 1,
                "{label} seed {seed} must grow at least 1 basal stem"
            );
            counts.push(m.basal_stems);
            let mean_h = m.basal_heights.iter().sum::<f64>() / (m.basal_heights.len() as f64);
            mean_heights.push(mean_h);
            all_heights.extend_from_slice(&m.basal_heights);
            first_az.push(m.basal_azimuths[0]);
        }
        // Across the seeds, emergence heights and azimuths must diverge organically (never clones).
        let h_span = mean_heights
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            - mean_heights.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            h_span > 0.008,
            "{label}: mean emergence heights across seeds must diverge (got {mean_heights:?})"
        );
        let all_h_span = all_heights
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
            - all_heights.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            all_h_span > 0.06,
            "{label}: emergence heights across stems/seeds must span collar zone (got {all_heights:?})"
        );
        let az_span = first_az.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            - first_az.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(
            az_span > 0.4,
            "{label}: emergence azimuths across seeds must diverge (got {first_az:?})"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn grounded_collar_geometry_has_no_floating_stems_or_downward_kinks() {
    use super::convert::tree_with_owners;
    use crate::mesh;
    use crate::pipeline::GrowInput;
    let mc = ModelConstants::default();
    for (label, fam) in [
        ("birch", river_birch_family(1, 0.80)),
        ("hazel", common_hazel_family(7, 0.95)),
        ("olive", mediterranean_olive_family(13, 0.70)),
    ] {
        let built = mesh::drawn(&fam).expect("multi-stem family builds complete mesh");
        assert!(!built.curve.runs.is_empty(), "{label} curve runs");
        assert!(
            !built.foliage.instances.is_empty(),
            "{label} foliage instances"
        );
        let mut req = crate::pipeline::Request::default();
        req.wood = true;
        let out = crate::pipeline::build(&fam, req).expect("pipeline build");
        let surface = out.outputs.wood.expect("wood surface built");
        assert!(!surface.chunks.is_empty(), "{label} surface chunks");
        for chunk in &surface.chunks {
            assert!(
                chunk.positions.iter().all(|v| v.is_finite()),
                "{label} finite wood positions"
            );
        }

        // Verify exact basal collar exits through `tree_with_owners`: every reiterated
        // basal birth node exits cleanly upward/outward from its collar parent node with
        // no floating stems and no downward kink.
        let mut session = super::engine::GrowthSession::begin(
            fam.traits.to_traits(),
            mc,
            u64::from(fam.skeleton.seed),
        );
        session.try_grow_to(fam.age as u32).expect("grow");
        let sagged = session.try_sag().expect("try_sag");
        let input = GrowInput::of(&fam).expect("grow input");
        let (tree, owners) = tree_with_owners(
            session.arena(),
            session.last_light(),
            &sagged,
            session.committed(),
            session.traits(),
            &input,
        )
        .expect("tree_with_owners");

        let arena = session.arena();
        let mut checked_exits = 0usize;
        for (idx, node) in tree.nodes.iter().enumerate().skip(1) {
            let p = node.parent.unwrap() as usize;
            let parent = &tree.nodes[p];
            assert!(
                node.position.x.is_finite()
                    && node.position.y.is_finite()
                    && node.position.z.is_finite()
                    && node.radius > 0.0
                    && node.radius.is_finite(),
                "{label} node {idx} must be finite with positive radius"
            );
            let seg_idx = owners.get(idx).map_or(u32::MAX, |o| o.0);
            if seg_idx != u32::MAX && node.shoot.bud_fate == crate::tree::BudFate::Lateral {
                let si = seg_idx as usize;
                let s = &arena.segs[si];
                if arena.seg_reiter(si) > 0.0
                    && s.parent != u32::MAX
                    && arena.seg_reiter(s.parent as usize) == 0.0
                {
                    checked_exits += 1;
                    assert_ne!(
                        p, 0,
                        "{label} basal exit should attach on collar segment, not duplicate root 0"
                    );
                    assert!(
                        node.position.y >= parent.position.y - 1e-4,
                        "{label} basal exit node {idx} hooked downward: parent_y={:.4} node_y={:.4}",
                        parent.position.y,
                        node.position.y
                    );
                    let dist = parent.position.distance(node.position);
                    assert!(
                        dist <= s.length + 0.15,
                        "{label} basal exit node {idx} detached from collar: dist={dist:.3} len={:.3}",
                        s.length
                    );
                }
            }
        }
        assert!(
            checked_exits >= 1,
            "{label} must inspect at least one basal collar exit"
        );
    }
}

#[test]
fn basitony_bounds_and_blend_validate_cleanly() {
    let base = Preset::SilverBirch.parameters();
    for good in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let mut f = base.clone();
        f.traits.form.basitony = good;
        f.validate().expect("valid basitony in [0, 1]");
    }
    for bad in [-0.001, 1.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut f = base.clone();
        f.traits.form.basitony = bad;
        assert!(f.validate().is_err(), "bad basitony {bad} must be refused");
    }
    let multi = river_birch_family(7, 0.80);
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let mid = crate::blend::families(&base, &multi, t).expect("blend succeeds");
        mid.validate().expect("blended family validates");
        assert!(
            (mid.traits.form.basitony - 0.80 * t).abs() < 1e-12,
            "linear basitony blend at t={t}"
        );
    }
}

#[test]
fn sympodial_floor_relaxes_continuously_with_basitony() {
    use super::sinks::{build_sink_candidates, SinkKind};
    let mc = ModelConstants::default();
    let mut base = Preset::JapaneseMaple.parameters().traits.to_traits();
    base.neighbour_closeness = 0.02;
    base.sympodial_abort = 0.85;
    base.shoot_max_m = 0.40;

    // Directly evaluate `build_sink_candidates` on a 1-year seedling whose terminal apex stands
    // at `tip.z < 0.70 m` across `basitony ∈ {0.0, 0.5, 1.0}` so the actual `z_fork_lo..z_fork_hi`
    // relay height ramp is tested directly (independent of ordinary lateral buds).
    let apex_relay = |basitony: f64| -> (f64, f64) {
        let mut t = base;
        t.basitony = basitony;
        let session = super::engine::GrowthSession::begin(t, mc, 1);
        let mut arena = session.arena().clone();
        let light = session.last_light();
        let tip_z = arena.segs[0].tip_v3()[2];
        let r_ls = t.r_ls(tip_z, &mc);
        let summer = super::pass2::run_pass2a_summer(&mut arena, light, r_ls, 1.0, &t, &mc);
        let n_cap = vec![100u32; arena.segs.len()];
        let shoots = (0..arena.segs.len())
            .map(|i| arena.seg_shoots(i))
            .collect::<Vec<_>>();
        let cands = build_sink_candidates(
            &arena, &summer, &n_cap, &shoots, light, r_ls, 1.0, 1, 1.0, 1.0, &t, &mc,
        );
        let relay = cands
            .iter()
            .find(|c| c.seg_idx == 0 && matches!(c.kind, SinkKind::Apex))
            .map(|c| c.relay)
            .expect("living root apex sink");
        (tip_z, relay)
    };

    let (z0, r0) = apex_relay(0.0);
    let (_, r5) = apex_relay(0.5);
    let (z1, r1) = apex_relay(1.0);
    assert!(
        z0 < 0.70 && z1 < 0.70,
        "seedling tip must sit below the 0.70 m floor: z0={z0:.3}, z1={z1:.3}"
    );
    assert_eq!(
        r0, 0.0,
        "at basitony=0.0 a seedling apex below 0.70 m must receive zero height-driven relay"
    );
    assert!(
        r1 > 0.0 && r1 >= r5 && r5 >= r0,
        "sympodial height floor must relax continuously to complete relaxation at basitony=1.0: r0={r0:.4} r5={r5:.4} r1={r1:.4}"
    );
}

#[cfg(feature = "geometry")]
#[test]
fn spring_unfolding_on_basitonic_clump_is_finite_and_grounded() {
    use super::convert::{tree_from_parts, SeasonPose};
    use crate::pipeline::GrowInput;
    let mc = ModelConstants::default();
    let fam = river_birch_family(7, 0.80);
    let mut session = super::engine::GrowthSession::begin(
        fam.traits.to_traits(),
        mc,
        u64::from(fam.skeleton.seed),
    );
    session.try_grow_to(12).expect("grow");
    let sagged = session.try_sag().expect("try_sag");
    let input = GrowInput::of(&fam).expect("grow input");
    for frac in [0.1, 0.5, 0.82, 0.95, 1.0] {
        let season = SeasonPose::annual(
            11.0 + frac,
            &Default::default(),
            fam.traits.wood.leaf_years,
            false,
        );
        let tree = tree_from_parts(
            session.arena(),
            session.last_light(),
            &sagged,
            12,
            session.traits(),
            &input,
            season,
        )
        .expect("spring tree converts");
        assert!(tree.nodes.len() > 2);
        for n in &tree.nodes {
            assert!(
                n.position.x.is_finite()
                    && n.position.y.is_finite()
                    && n.position.z.is_finite()
                    && n.radius.is_finite()
                    && n.radius > 0.0
            );
        }
    }
}

#[test]
fn original_trunk_stays_tall_even_when_basal_sister_overtakes_is_main() {
    let mc = ModelConstants::default();
    let fam = river_birch_family(1, 1.0);
    let g = grow_closed_loop(&fam.traits.to_traits(), &mc, 1, 40);
    assert!(g.alive);
    assert!(g.max_eps_flow < 1e-9 && g.max_eps_stock < 1e-9);
    let order0_max_z = g
        .arena
        .segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive() && s.order == 0)
        .map(|(i, _)| g.sagged.tips[i][2])
        .fold(0.0_f64, f64::max);
    assert!(
        order0_max_z >= 10.0,
        "original order-0 trunk must stay tall (>= 10 m) even when a basal sister overtakes is_main; got {order0_max_z:.2} m"
    );
}

#[test]
fn relay_prob_eff_is_continuous_at_sympodial_order_decay_one() {
    let mc = ModelConstants::default();
    let mut t = Preset::OregonWhiteOak.parameters().traits.to_traits();
    t.sympodial_abort = 0.5;
    t.sympodial_order_decay = 1.0;
    for order in [1u8, 2, 3] {
        let p0 = t.relay_prob_eff(1.0, 0.0, order, 0.0, &mc);
        let p_mid = t.relay_prob_eff(1.0, 0.0, order, 0.5, &mc);
        let p_near = t.relay_prob_eff(1.0, 0.0, order, 0.999_999, &mc);
        let p1 = t.relay_prob_eff(1.0, 0.0, order, 1.0, &mc);
        assert!(p0.abs() < 1e-12, "order={order} r=0 must be 0, got {p0}");
        assert!(
            (p_mid - 0.25).abs() < 1e-12,
            "order={order} r=0.5 must be 0.25, got {p_mid}"
        );
        assert!(
            (p1 - 0.5).abs() < 1e-12,
            "order={order} r=1.0 must be 0.5, got {p1}"
        );
        assert!(
            (p1 - p_near).abs() < 1e-5,
            "order={order} relay_prob_eff must be continuous as r->1: p_near={p_near} p1={p1}"
        );
    }
}

#[test]
fn undamaged_basal_release_avoids_epi_pa_floor_inflation() {
    let mc = ModelConstants::default();
    let fam = river_birch_family(1, 1.0);
    let g = grow_closed_loop(&fam.traits.to_traits(), &mc, 1, 10);
    assert!(g.alive);
    let mut checked = 0usize;
    for (i, s) in g.arena.segs.iter().enumerate() {
        if s.alive()
            && s.parent != u32::MAX
            && g.arena.seg_reiter(i) > 0.85
            && g.arena.seg_reiter(s.parent as usize) == 0.0
        {
            checked += 1;
            let par_pa = g.arena.segs[s.parent as usize].pa;
            // With reit near 1.0 on an undamaged collar segment, basal PA should
            // remain close to juvenile parent PA, not jumped toward epi_pa_floor (0.35).
            assert!(
                s.pa < par_pa + 0.15,
                "basal birth {i} (reit={:.2}) PA={:.3} jumped far above collar PA={:.3}",
                g.arena.seg_reiter(i),
                s.pa,
                par_pa
            );
        }
    }
    assert!(checked >= 1, "must inspect at least one basal birth");
}

#[cfg(feature = "geometry")]
#[test]
fn short_collar_sprout_and_leaning_parent_attach_at_exact_station() {
    use super::arena::{Arena, FLAG_ALIVE};
    use super::convert::{tree_from_parts, tree_with_owners, SeasonPose};
    use super::light::LightField;
    use super::sag::SaggedPose;
    use crate::math::Vec3;
    use crate::pipeline::GrowInput;

    let make_seg = |parent: u32,
                    key: u64,
                    base: [f32; 3],
                    tip: [f32; 3],
                    heading: [f32; 3],
                    length: f64,
                    section: f64,
                    birth_year: u16,
                    order: u8| {
        Segment {
            parent,
            key,
            drive: 0.0,
            recruitment: 1.0,
            base,
            tip,
            heading,
            side: [0.0, 1.0, 0.0],
            length,
            path_len: length,
            section,
            sapwood: section,
            pa: 0.05,
            peak_distal_leaf: 0.0,
            dormant_buds: 0.0,
            cohort_start: 0,
            cohort_len: 0,
            birth_year,
            debt_years: 0,
            order,
            flags: FLAG_ALIVE,
            wound: 0,
        }
    };

    let fam = river_birch_family(1, 0.85);
    let traits = fam.traits.to_traits();
    let input = GrowInput::of(&fam).expect("grow input");
    let light = LightField::build(&[], traits.extinction_k);

    // Case A: vertical 1.0 m collar segment with a short 0.02 m basal sprout at t = 0.08.
    let mut arena = Arena::default();
    arena.segs.push(make_seg(
        u32::MAX,
        1,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        1.0,
        0.01,
        0,
        0,
    ));
    arena.segs.push(make_seg(
        0,
        2,
        [0.0, 0.0, 0.08],
        [0.01, 0.0, 0.10],
        [0.4472, 0.0, 0.8944],
        0.0224,
        0.0004,
        1,
        1,
    ));
    arena.reiter = vec![0.0, 0.85];

    let pose = SaggedPose {
        bases: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 0.08]],
        tips: vec![[0.0, 0.0, 1.0], [0.01, 0.0, 0.10]],
        headings: vec![[0.0, 0.0, 1.0], [0.4472, 0.0, 0.8944]],
        sides: vec![[0.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
    };
    let (tree, owners) =
        tree_with_owners(&arena, &light, &pose, 5, &traits, &input).expect("convert vertical");
    let sprout_idx = owners
        .iter()
        .position(|&(o, _)| o == 1)
        .expect("sprout node emitted");
    let sprout_node = &tree.nodes[sprout_idx];
    let anchor = &tree.nodes[sprout_node.parent.unwrap() as usize];
    assert!(
        (anchor.position.y - 0.08).abs() < 1e-4,
        "short sprout anchor y={:.5} should match exact station 0.08",
        anchor.position.y
    );
    assert!(
        sprout_node.position.y > anchor.position.y,
        "short sprout must rise upward without hook: anchor_y={:.5} node_y={:.5}",
        anchor.position.y,
        sprout_node.position.y
    );

    // Case B: leaning/drooping parent (z decreases along parent) with basal sprout at t = 0.35.
    let mut arena_b = Arena::default();
    arena_b.segs.push(make_seg(
        u32::MAX,
        1,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, -0.3],
        [0.9578, 0.0, -0.2873],
        (1.0_f64 + 0.09).sqrt(),
        0.01,
        0,
        0,
    ));
    let b_pos = [0.35, 0.0, -0.105];
    arena_b.segs.push(make_seg(
        0,
        2,
        [0.35, 0.0, -0.105],
        [0.40, 0.0, 0.05],
        [0.3162, 0.0, 0.9487],
        0.16,
        0.0004,
        1,
        1,
    ));
    arena_b.reiter = vec![0.0, 0.85];
    let pose_b = SaggedPose {
        bases: vec![[0.0, 0.0, 0.0], b_pos],
        tips: vec![[1.0, 0.0, -0.3], [0.40, 0.0, 0.05]],
        headings: vec![[0.9578, 0.0, -0.2873], [0.3162, 0.0, 0.9487]],
        sides: vec![[0.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
    };
    let (tree_b, owners_b) =
        tree_with_owners(&arena_b, &light, &pose_b, 5, &traits, &input).expect("convert leaning");
    let b_idx = owners_b
        .iter()
        .position(|&(o, _)| o == 1)
        .expect("leaning sprout node emitted");
    let b_anchor = &tree_b.nodes[tree_b.nodes[b_idx].parent.unwrap() as usize];
    // to_yup([0.35, 0.0, -0.105]) = (0.35, -0.105, 0.0)
    let expected = Vec3::new(0.35, -0.105, 0.0);
    assert!(
        b_anchor.position.distance(expected) < 1e-4,
        "leaning parent anchor {:?} should match exact 3D station {:?}",
        b_anchor.position,
        expected
    );

    // Case C: spring elongation continuity as shoot_elong -> 1.0 on a basal birth year
    // when t_raw < 0.01 forces clamping to the 0.01 interior collar station.
    let mut arena_c = Arena::default();
    arena_c.segs.push(make_seg(
        u32::MAX,
        1,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        1.0,
        0.01,
        0,
        0,
    ));
    arena_c.segs.push(make_seg(
        0,
        2,
        [0.0, 0.0, 0.0],
        [0.15, 0.0, 0.45],
        [0.3162, 0.0, 0.9487],
        0.4743,
        0.0004,
        5, // born in current committed year 5
        1,
    ));
    arena_c.reiter = vec![0.0, 0.85];
    let pose_c = SaggedPose {
        bases: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
        tips: vec![[0.0, 0.0, 1.0], [0.15, 0.0, 0.45]],
        headings: vec![[0.0, 0.0, 1.0], [0.3162, 0.0, 0.9487]],
        sides: vec![[0.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
    };
    let s_near = SeasonPose {
        shoot_elong: 0.999,
        ..SeasonPose::summer()
    };
    let t_near =
        tree_from_parts(&arena_c, &light, &pose_c, 5, &traits, &input, s_near).expect("near full");
    let t_full = tree_from_parts(
        &arena_c,
        &light,
        &pose_c,
        5,
        &traits,
        &input,
        SeasonPose::summer(),
    )
    .expect("full");
    let tip_near = t_near.nodes.last().unwrap().position;
    let tip_full = t_full.nodes.last().unwrap().position;
    assert!(
        tip_near.distance(tip_full) < 1e-3,
        "spring elongation must approach raw_p1 without jump at elong=1.0: near={tip_near:?} full={tip_full:?}"
    );

    // Case D: Date Palm dormant path preserves exact IEEE-754 division in `Tree::grown`
    // (0.44 / 5.0 == 0.088_f64, not 0.44 * (1.0 / 5.0) == 0.08800000000000001).
    let palm_fam = Preset::DatePalm.parameters();
    let palm_traits = palm_fam.traits.to_traits();
    let palm_input = GrowInput::of(&palm_fam).expect("palm input");
    let mut palm_session = super::engine::GrowthSession::begin(
        palm_traits,
        ModelConstants::default(),
        u64::from(palm_fam.skeleton.seed),
    );
    palm_session.try_grow_to(5).expect("palm grow");
    let palm_sag = palm_session.try_sag().expect("palm sag");
    let (palm_tree, palm_owners) = tree_with_owners(
        palm_session.arena(),
        palm_session.last_light(),
        &palm_sag,
        palm_session.committed(),
        palm_session.traits(),
        &palm_input,
    )
    .expect("palm tree");
    let seg0_len = palm_session.arena().segs[0].length;
    let seg0_nodes: Vec<usize> = palm_owners
        .iter()
        .enumerate()
        .filter_map(|(idx, &(o, _))| (o == 0).then_some(idx))
        .collect();
    assert!(
        seg0_nodes.len() >= 2,
        "Date Palm collar has rosette substeps"
    );
    let expected_step_bits = (seg0_len / (seg0_nodes.len() as f64)).max(0.002).to_bits();
    for &idx in &seg0_nodes {
        assert_eq!(
            palm_tree.grown[idx].to_bits(),
            expected_step_bits,
            "Date Palm dormant Tree::grown[{idx}] must preserve exact IEEE-754 division"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn clump_stem_collars_stay_grounded_without_hanging_bulbs() {
    use crate::pipeline::GrowInput;
    let mc = ModelConstants::default();
    for (label, fam) in [
        ("river_birch_s7", river_birch_family(7, 0.80)),
        ("river_birch_s42", river_birch_family(42, 0.80)),
        ("common_hazel_s1", common_hazel_family(1, 0.95)),
        ("common_hazel_s13", common_hazel_family(13, 0.95)),
        ("med_olive_s7", {
            let mut f = mediterranean_olive_family(7, 0.70);
            f.element.lobe_count = 0;
            f.element.lobe_depth = 0.0;
            f.element.length = 0.065;
            f.element.width = 0.018;
            f
        }),
        ("med_olive_s42", {
            let mut f = mediterranean_olive_family(42, 0.70);
            f.element.lobe_count = 0;
            f.element.lobe_depth = 0.0;
            f.element.length = 0.065;
            f.element.width = 0.018;
            f
        }),
        ("med_olive_s1", {
            let mut f = mediterranean_olive_family(1, 0.70);
            f.element.lobe_count = 0;
            f.element.lobe_depth = 0.0;
            f.element.length = 0.065;
            f.element.width = 0.018;
            f
        }),
        ("med_olive_s13", {
            let mut f = mediterranean_olive_family(13, 0.70);
            f.element.lobe_count = 0;
            f.element.lobe_depth = 0.0;
            f.element.length = 0.065;
            f.element.width = 0.018;
            f
        }),
    ] {
        let g = grow_closed_loop(
            &fam.traits.to_traits(),
            &mc,
            u64::from(fam.skeleton.seed),
            fam.age.round() as u32,
        );
        let input = GrowInput::of(&fam).expect("grow input");
        let tree = super::convert::tree_from_parts(
            &g.arena,
            &g.light,
            &g.sagged,
            fam.age.round() as u32,
            &fam.traits.to_traits(),
            &input,
            super::convert::SeasonPose::summer(),
        )
        .expect("tree converts");
        assert!(
            !tree.basal_reiters.is_empty(),
            "{label}: expected recorded basal reiteration births"
        );
        let traced = crate::pipeline::surface::traced_with(
            &tree,
            crate::pipeline::grown_envelope(&tree).height,
            &fam.surface,
            true,
            0.0,
        )
        .expect("curve builds");
        let curve = &traced.curve;
        // Runs lie thickest first, and a basal stem may outgrow the trunk.
        let trunk = curve.runs.iter().position(|r| r.trunk && !r.root).unwrap();
        let run0 = &curve.runs[trunk];
        let pts0 = &curve.points[run0.first as usize..(run0.first + run0.count) as usize];
        let trunk_r0 = pts0[0].radius;
        let root_r_ref = if tree.root_wood_radius > 0.0 {
            tree.root_wood_radius
        } else {
            tree.nodes[0].radius
        };
        // Verify smoothed thick trunk centerline never folds its outer surface (`r * turn < 0.75 * ds`).
        for k in 2..pts0.len().saturating_sub(1).min(16) {
            let ds = pts0[k].centre.distance(pts0[k - 1].centre);
            if ds < 0.04 || pts0[k].radius < 0.08 {
                continue;
            }
            let tg_prev = pts0[k - 1].normal.cross(pts0[k - 1].binormal);
            let tg_curr = pts0[k].normal.cross(pts0[k].binormal);
            let turn = tg_prev.dot(tg_curr).clamp(-1.0, 1.0).acos();
            let outer_sweep = pts0[k].radius * turn;
            assert!(
                outer_sweep < 0.75 * ds,
                "{label}: trunk ring {k} pinches/folds (r={:.3}, turn={:.3}, ds={:.3}, r*turn={:.3})",
                pts0[k].radius,
                turn,
                ds,
                outer_sweep
            );
        }
        let mut checked = 0usize;
        let mut grounded = 0usize;
        for &node_idx in &tree.basal_reiters {
            let ri = traced.node_to_run[node_idx as usize] as usize;
            let run = &curve.runs[ri];
            if run.trunk || run.root || run.parent as usize != trunk || run.count < 2 {
                continue;
            }
            let pts = &curve.points[run.first as usize..(run.first + run.count) as usize];
            if pts[1].radius < 0.03 {
                continue;
            }
            checked += 1;
            assert!(
                pts[0].centre.y >= -1e-6,
                "{label}: basal stem socket sank below ground: p0={:?}",
                pts[0].centre
            );
            assert!(
                pts[1].radius <= pts[0].radius + 1e-6,
                "{label}: basal stem must not balloon at k=1 (r0={:.4}, r1={:.4})",
                pts[0].radius,
                pts[1].radius
            );
            // The socket is held to 0.98 of the trunk's foot before the trunk is
            // smoothed, and reads up to 1.1 % over the smoothed one on 4 of 24 olives.
            assert!(
                pts[0].radius < 1.02 * trunk_r0,
                "{label}: basal stem socket must remain contained inside trunk (r0={:.4}, trunk={:.4})",
                pts[0].radius,
                trunk_r0
            );
            if tree.nodes[node_idx as usize].start_radius / root_r_ref.max(1e-6) >= 0.28 {
                grounded += 1;
                let h0 = pts[0].centre.x.hypot(pts[0].centre.z);
                let h1 = pts[1].centre.x.hypot(pts[1].centre.z);
                assert!(
                    pts[0].centre.y.abs() <= 1e-6,
                    "{label}: thick codominant basal stem must coalesce to ground (p0.y={:.4})",
                    pts[0].centre.y
                );
                assert!(
                    h0 <= 0.88 * trunk_r0,
                    "{label}: grounded basal stem foot must stay fused inside root stool (h0={:.4}, trunk_r0={:.4})",
                    h0,
                    trunk_r0
                );
                assert!(
                    h0 <= h1 + 1e-3,
                    "{label}: grounded basal stem tangent must not tilt inward off ground (h0={:.4}, h1={:.4})",
                    h0,
                    h1
                );
            }
        }
        assert!(
            checked >= 1 && grounded >= 1,
            "{label}: expected at least 1 grounded thick basal stem run (checked={checked}, grounded={grounded})"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn zero_basitony_elevated_stem_fork_keeps_exact_surface_socket() {
    use crate::{
        math::Vec3,
        pipeline::surface::{self, SurfaceParams},
        tree::{Node, Tree},
    };
    // Hand-built elevated fork at basitony == 0.0: a narrower, taller `stem = true`
    // lateral diverges from a wider continuation at y = 2.0 m so `paths.rs` assigns
    // the taller `stem = true` fork its own non-trunk `branch_run`.
    let build_fork = |lateral_stem: bool| -> Tree {
        let mut nodes = vec![Node {
            radius: 0.28,
            start_radius: 0.28,
            ..Node::root()
        }];
        let mut add_chain = |from: usize, dir: Vec3, count: usize, r: f64, stem: bool| {
            let mut at = from;
            for _ in 0..count {
                let idx = nodes.len();
                nodes.push(Node {
                    position: nodes[at].position + dir * 0.20,
                    parent: Some(at as u32),
                    radius: r,
                    start_radius: r,
                    base_radius: r,
                    branch: idx as u32,
                    stem,
                    ..Node::root()
                });
                at = idx;
            }
            at
        };
        let fork = add_chain(0, Vec3::Y, 10, 0.26, true);
        // Wider continuation keeps `run.trunk == true`.
        add_chain(
            fork,
            Vec3::new(0.25, 0.968, 0.0).normalized(),
            12,
            0.20,
            false,
        );
        // Narrower, taller fork gets its own non-trunk `branch_run` with `stem = lateral_stem`.
        add_chain(
            fork,
            Vec3::new(-0.32, 0.947, 0.0).normalized(),
            18,
            0.14,
            lateral_stem,
        );
        Tree {
            crossover: nodes.len(),
            nodes,
            ..Tree::default()
        }
    };
    let params = SurfaceParams::default();
    let t_stem = build_fork(true);
    let t_limb = build_fork(false);
    assert!(t_stem.basal_reiters.is_empty());
    let mesh_stem = surface::build(&t_stem, 10.0, &params)
        .expect("elevated stem fork sweeps")
        .flattened();
    let mesh_limb = surface::build(&t_limb, 10.0, &params)
        .expect("elevated limb fork sweeps")
        .flattened();
    assert_eq!(
        mesh_stem.positions, mesh_limb.positions,
        "at basitony=0.0 an elevated non-basal `stem = true` branch run must match ordinary fork socket geometry bit-for-bit"
    );
    assert_eq!(mesh_stem.normals, mesh_limb.normals);
    assert_eq!(mesh_stem.indices, mesh_limb.indices);
}

#[cfg(feature = "geometry")]
#[test]
fn original_trunk_remains_in_stem_apices_when_basal_sister_overtakes() {
    use crate::pipeline::GrowInput;
    let mc = ModelConstants::default();
    let fam = river_birch_family(1, 1.0);
    let g = grow_closed_loop(&fam.traits.to_traits(), &mc, 1, 40);
    assert!(g.alive);
    let input = GrowInput::of(&fam).expect("grow input");
    let (tree, owners) = super::convert::tree_with_owners(
        &g.arena,
        &g.light,
        &g.sagged,
        40,
        &fam.traits.to_traits(),
        &input,
    )
    .expect("tree converts");
    let apices = tree.stem_apices();
    assert!(
        apices.len() >= 2,
        "multi-stem birch must expose multiple stem apices, got {}",
        apices.len()
    );
    let has_order0_apex = apices.iter().any(|&node_idx| {
        let seg_idx = owners[node_idx].0 as usize;
        g.arena.segs[seg_idx].order == 0 && tree.nodes[node_idx].position.y >= 10.0
    });
    assert!(
        has_order0_apex,
        "living original order-0 trunk apex (>= 10 m) must remain in Tree::stem_apices() even when a basal sister overtakes is_main"
    );
}

#[cfg(feature = "geometry")]
#[test]
fn parenchyma_swollen_olive_retains_root_reach_and_buttress_ribs() {
    for paren in [1.2_f64, 2.2_f64] {
        let mut fam = mediterranean_olive_family(1, 0.70);
        fam.traits.wood.storage_parenchyma = paren;
        let drawn = crate::mesh::drawn(&fam).expect("olive builds");
        let r0 = drawn.curve.points[drawn.curve.runs[0].first as usize].radius;
        let root_runs: Vec<_> = drawn.curve.runs.iter().filter(|r| r.root).collect();
        assert!(
            root_runs.len() >= 5,
            "paren={paren}: expected primary surface roots, got {}",
            root_runs.len()
        );
        let max_reach = root_runs
            .iter()
            .map(|rr| {
                let pe = drawn.curve.points[(rr.first + rr.count - 1) as usize].centre;
                pe.x.hypot(pe.z)
            })
            .fold(0.0_f64, f64::max);
        assert!(
            max_reach > 1.8 * r0,
            "paren={paren}: surface roots must reach past trunk flare (max_reach={max_reach:.3}, r0={r0:.3})"
        );
        let max_amp = drawn
            .curve
            .collars
            .iter()
            .map(|c| f64::from(c.amplitude))
            .fold(0.0_f64, f64::max);
        assert!(
            max_amp > 0.10 * r0,
            "paren={paren}: buttress ribs must stay active (max_amp={max_amp:.3}, r0={r0:.3})"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn stool_grounding_is_continuous_across_stool_height_boundary() {
    use crate::{
        math::Vec3,
        pipeline::surface::{self, SurfaceParams},
        tree::{Node, Tree},
    };
    let params = SurfaceParams {
        flare_radius: 1.0,
        fork_swell: 1.0,
        ..SurfaceParams::default()
    };
    let build = |r_root: f64, r_trunk: f64, r_stem: f64, x1: f64, y1: f64| -> (Vec3, f64) {
        let mut nodes = vec![Node {
            radius: r_root,
            start_radius: r_root,
            base_radius: r_root,
            stem: true,
            ..Node::root()
        }];
        for step in 1..=8 {
            let y = 0.30 * step as f64;
            let idx = nodes.len();
            nodes.push(Node {
                position: Vec3::new(0.0, y, 0.0),
                parent: Some((idx - 1) as u32),
                radius: r_trunk,
                start_radius: r_trunk,
                base_radius: r_trunk,
                stem: true,
                ..Node::root()
            });
        }
        // Basal reiteration attached at node 1 (`y = 0.30`), first station at `(x1, y1)`.
        let basal_first = nodes.len();
        for (k, (x, y)) in [(x1, y1), (x1 + 0.02, y1 + 0.20), (x1 + 0.04, y1 + 0.40)]
            .into_iter()
            .enumerate()
        {
            let parent = if k == 0 { 1 } else { nodes.len() - 1 };
            nodes.push(Node {
                position: Vec3::new(x, y, 0.0),
                parent: Some(parent as u32),
                radius: r_stem,
                start_radius: r_stem,
                base_radius: r_stem,
                branch: basal_first as u32,
                stem: true,
                ..Node::root()
            });
        }
        let tree = Tree {
            crossover: nodes.len(),
            basal_reiters: vec![basal_first as u32],
            nodes,
            ..Tree::default()
        };
        let traced = surface::traced_with(&tree, 10.0, &params, true, 0.0).expect("curve");
        let ri = traced.node_to_run[basal_first] as usize;
        let run = &traced.curve.runs[ri];
        let p1 = traced.curve.points[(run.first + 1) as usize];
        (p1.centre, p1.radius)
    };
    // C-S9 boundary (`r_root = 0.10`, `stool_h = 0.45`) and K-S11/I-S13 (`r_root = 0.20`, `stool_h = 0.64`).
    for (r_root, r_trunk, r_stem, x1, y_lo, y_hi) in [
        (0.10, 0.09, 0.04, 0.02, 0.449_999, 0.450_001),
        (0.20, 0.20, 0.09, 0.05, 0.639_99, 0.640_01),
    ] {
        let (p_lo, r_lo) = build(r_root, r_trunk, r_stem, x1, y_lo);
        let (p_hi, r_hi) = build(r_root, r_trunk, r_stem, x1, y_hi);
        let dp = p_lo.distance(p_hi);
        let dr = (r_lo - r_hi).abs();
        assert!(
            dp < 1e-3 && dr < 1e-3,
            "stool grounding jumped across boundary y={y_lo}..{y_hi}: dp={dp:.6}, dr={dr:.6}"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn spring_first_basal_sprout_does_not_jump_existing_low_fork() {
    use crate::{
        math::Vec3,
        pipeline::{
            surface::{self, SurfaceParams},
            GrowInput,
        },
        tree::{Node, Tree},
    };
    let params = SurfaceParams::default();
    let fork_samples =
        |root_r: f64, trunk_r: f64, fork_r: f64, sprout_r: Option<f64>| -> (Vec3, f64) {
            let mut nodes = vec![Node {
                radius: root_r,
                start_radius: root_r,
                base_radius: root_r,
                stem: true,
                ..Node::root()
            }];
            for step in 1..=16 {
                let idx = nodes.len();
                nodes.push(Node {
                    position: Vec3::new(0.0, 0.25 * step as f64, 0.0),
                    parent: Some((idx - 1) as u32),
                    radius: trunk_r,
                    start_radius: trunk_r,
                    base_radius: trunk_r,
                    stem: true,
                    ..Node::root()
                });
            }
            // Established low steep thick non-basal fork off node 2 (`y = 0.50 m`).
            let fork_first = nodes.len();
            for k in 0..8 {
                let parent = if k == 0 { 2 } else { nodes.len() - 1 };
                let t = (k + 1) as f64;
                nodes.push(Node {
                    position: Vec3::new(0.09 * t, 0.50 + 0.16 * t, 0.0),
                    parent: Some(parent as u32),
                    radius: fork_r,
                    start_radius: fork_r,
                    base_radius: fork_r,
                    branch: fork_first as u32,
                    ..Node::root()
                });
            }
            let mut basal_reiters = Vec::new();
            if let Some(sr) = sprout_r {
                let sprout_first = nodes.len();
                nodes.push(Node {
                    position: Vec3::new(-0.02, 0.06, 0.01),
                    parent: Some(0),
                    radius: sr,
                    start_radius: sr,
                    base_radius: sr,
                    branch: sprout_first as u32,
                    stem: true,
                    ..Node::root()
                });
                basal_reiters.push(sprout_first as u32);
            }
            let tree = Tree {
                crossover: nodes.len(),
                basal_reiters,
                nodes,
                ..Tree::default()
            };
            let traced = surface::traced_with(&tree, 5.0, &params, true, 0.0).expect("curve");
            let ri = traced.node_to_run[fork_first] as usize;
            let first = traced.curve.runs[ri].first as usize;
            (
                traced.curve.points[first].centre,
                traced.curve.points[first + 1].radius,
            )
        };
    // 1. C-S11 / K-S13 / I-S14: both socket position and first-ring radius remain continuous
    //    across the `0.04 * r_ref` maturity onset (`0.0056 m` on 0.14 m collar) with zero pinch.
    let (p_none, r1_none) = fork_samples(0.14, 0.12, 0.085, None);
    let (p_below, r1_below) = fork_samples(0.14, 0.12, 0.085, Some(0.005_599_9));
    let (p_above, r1_above) = fork_samples(0.14, 0.12, 0.085, Some(0.005_600_1));
    assert_eq!(p_none, p_below);
    assert_eq!(r1_none, r1_below);
    assert!(
        p_below.distance(p_above) < 1e-4 && (r1_below - r1_above).abs() < 1e-4,
        "maturity onset must not jump fork socket or first-ring radius: p=({p_below:?} -> {p_above:?}), r1=({r1_below:.6} -> {r1_above:.6})"
    );

    // 2. Monotone progression from maturity onset (`0.0056 m`) to full mature stool (`0.032 m`).
    let mut prev = p_above;
    for r in [0.008, 0.012, 0.018, 0.024, 0.032] {
        let (cur, _) = fork_samples(0.14, 0.12, 0.085, Some(r));
        assert!(
            cur.y <= prev.y + 1e-6,
            "fork socket must move monotonically downward as basal clump matures: r={r}, prev={prev:?}, cur={cur:?}"
        );
        prev = cur;
    }
    assert!(
        prev.y.abs() < 1e-6,
        "mature basal clump must ground the low codominant fork cleanly to y=0: {prev:?}"
    );

    // 3. C-S10: real bud burst, last winter's tree -> `shoot_elong = 0.011`, at the first basal
    //    birth year on both 1x and 20x supernatural scaling: `basal_maturity` stays strictly 0.0
    //    as the sprout first shows and pre-existing trunk runs do not jump.
    let mc = ModelConstants::default();
    for sup_scale in [1.0_f64, 20.0_f64] {
        let mut fam = common_hazel_family(13, 0.95);
        if sup_scale > 1.0 {
            fam.supernatural.enabled = true;
            fam.supernatural.scale = sup_scale;
        }
        let traits = fam.traits.to_traits();
        let input = GrowInput::of(&fam).expect("grow input");
        let mut found_emergence = false;
        for yr in 1..=6u32 {
            let g = grow_closed_loop(&traits, &mc, 13, yr);
            let w = grow_closed_loop(&traits, &mc, 13, yr - 1);
            let t_lo = super::convert::tree_from_parts(
                &w.arena,
                &w.light,
                &w.sagged,
                yr - 1,
                &traits,
                &input,
                super::convert::SeasonPose::summer(),
            )
            .expect("winter");
            let t_hi = super::convert::tree_from_parts(
                &g.arena,
                &g.light,
                &g.sagged,
                yr,
                &traits,
                &input,
                super::convert::SeasonPose {
                    shoot_elong: 0.011,
                    ..super::convert::SeasonPose::summer()
                },
            )
            .expect("spring 0.011");
            if t_lo.basal_reiters.is_empty() && !t_hi.basal_reiters.is_empty() {
                found_emergence = true;
                assert_eq!(
                    t_hi.basal_maturity,
                    Some(0.0),
                    "scale={sup_scale} yr={yr}: spring sprout at shoot_elong=0.011 must have zero basal_maturity"
                );
                let tr_lo = surface::traced_with(
                    &t_lo,
                    crate::pipeline::grown_envelope(&t_lo).height,
                    &fam.surface,
                    true,
                    0.0,
                )
                .expect("lo curve");
                let tr_hi = surface::traced_with(
                    &t_hi,
                    crate::pipeline::grown_envelope(&t_hi).height,
                    &fam.surface,
                    true,
                    0.0,
                )
                .expect("hi curve");
                // The trunk stays where it was. It is one shoot longer and cut anew into
                // samples, so each old one is held to the new axis.
                let trunk = |curve: &surface::Curve| {
                    let run = &curve.runs[0];
                    curve.points[run.first as usize..][..run.count as usize].to_vec()
                };
                let (trunk_lo, trunk_hi) = (trunk(&tr_lo.curve), trunk(&tr_hi.curve));
                assert!((trunk_lo[0].radius - trunk_hi[0].radius).abs() < 1e-3 * sup_scale);
                for pt in trunk_lo {
                    let off = trunk_hi.windows(2).map(|w| {
                        let (from, along) = (w[0].centre, w[1].centre - w[0].centre);
                        let t = (pt.centre - from).dot(along) / along.dot(along);
                        pt.centre.distance(from + along * t.clamp(0., 1.))
                    });
                    let off = off.fold(f64::INFINITY, f64::min);
                    assert!(
                        off < 1e-3 * sup_scale,
                        "scale={sup_scale} year {yr} bud burst moved the trunk {off} at {:?}",
                        pt.centre
                    );
                }
                for run_lo in tr_lo.curve.runs.iter().skip(1) {
                    if run_lo.root || run_lo.parent != 0 || run_lo.count < 2 {
                        continue;
                    }
                    let p0_lo = tr_lo.curve.points[run_lo.first as usize];
                    let p1_lo = tr_lo.curve.points[run_lo.first as usize + 1];
                    let matched = tr_hi.curve.runs.iter().skip(1).any(|run_hi| {
                        if run_hi.root || run_hi.parent != 0 || run_hi.count < 2 {
                            return false;
                        }
                        let p0_hi = tr_hi.curve.points[run_hi.first as usize];
                        let p1_hi = tr_hi.curve.points[run_hi.first as usize + 1];
                        p0_lo.centre.distance(p0_hi.centre) < 1e-3 * sup_scale
                            && (p1_lo.radius - p1_hi.radius).abs() < 1e-3 * sup_scale
                    });
                    assert!(
                        matched,
                        "scale={sup_scale} year {yr} spring emergence (winter->0.011) jumped existing trunk fork at {:?}",
                        p0_lo.centre
                    );
                }
                break;
            }
        }
        assert!(
            found_emergence,
            "scale={sup_scale}: expected first basal emergence year within years 1..=6"
        );
    }
}

#[cfg(feature = "geometry")]
#[test]
fn child_socket_matches_smoothed_grounded_stool_bearer() {
    use crate::{
        math::Vec3,
        pipeline::surface::{self, SurfaceParams},
        tree::{Node, Tree},
    };
    let params = SurfaceParams {
        flare_radius: 1.0,
        fork_swell: 1.0,
        ..SurfaceParams::default()
    };
    let mut nodes = vec![Node {
        radius: 0.20,
        start_radius: 0.20,
        base_radius: 0.20,
        stem: true,
        ..Node::root()
    }];
    for step in 1..=8 {
        let idx = nodes.len();
        nodes.push(Node {
            position: Vec3::new(0.0, 0.30 * step as f64, 0.0),
            parent: Some((idx - 1) as u32),
            radius: 0.20,
            start_radius: 0.20,
            base_radius: 0.20,
            stem: true,
            ..Node::root()
        });
    }
    // Bent grounded basal bearer (I-S12 / K-S12 scenario): first station near
    // `stool_h` smoothed by centerline filter, with a thin child attached at k=2.
    let bearer_first = nodes.len();
    let bearer_pts = [
        (Vec3::new(0.05, 0.645, 0.0), 0.09),
        (Vec3::new(0.05, 0.845, 0.0), 0.02),
        (Vec3::new(0.08, 1.045, 0.0), 0.02),
        (Vec3::new(0.11, 1.245, 0.0), 0.02),
    ];
    for (k, (pos, r)) in bearer_pts.into_iter().enumerate() {
        let parent = if k == 0 { 1 } else { nodes.len() - 1 };
        nodes.push(Node {
            position: pos,
            parent: Some(parent as u32),
            radius: r,
            start_radius: r,
            base_radius: r,
            branch: bearer_first as u32,
            stem: true,
            ..Node::root()
        });
    }
    let attach_node = bearer_first + 1; // k=2 (`y = 0.845`, `r = 0.02`)
    let child_first = nodes.len();
    for k in 0..4 {
        let parent = if k == 0 { attach_node } else { nodes.len() - 1 };
        let t = (k + 1) as f64;
        nodes.push(Node {
            position: Vec3::new(0.05 + 0.12 * t, 0.845 + 0.05 * t, 0.06 * t),
            parent: Some(parent as u32),
            radius: 0.012,
            start_radius: 0.012,
            base_radius: 0.012,
            branch: child_first as u32,
            ..Node::root()
        });
    }
    let tree = Tree {
        crossover: nodes.len(),
        basal_reiters: vec![bearer_first as u32],
        nodes,
        ..Tree::default()
    };
    let traced = surface::traced_with(&tree, 10.0, &params, true, 0.0).expect("curve");
    let b_ri = traced.node_to_run[bearer_first] as usize;
    let c_ri = traced.node_to_run[child_first] as usize;
    let b_run = &traced.curve.runs[b_ri];
    let c_run = &traced.curve.runs[c_ri];
    let bearer_station = traced.curve.points[(b_run.first + 2) as usize];
    let child_socket = traced.curve.points[c_run.first as usize];
    let gap = child_socket.centre.distance(bearer_station.centre);
    assert!(
        gap < bearer_station.radius,
        "child socket detached from smoothed grounded bearer: gap={gap:.5}, bearer_r={:.5}, bearer={:?}, child={:?}",
        bearer_station.radius,
        bearer_station.centre,
        child_socket.centre
    );
}
