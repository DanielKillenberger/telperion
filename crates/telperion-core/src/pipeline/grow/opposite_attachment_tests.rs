//! Geometric, optical-area-conservation, dormancy, blending, and continuity
//! proofs for `/traits/form/oppositeBranching` (wire 471) and
//! `/canopy/oppositeLeaves` (wire 472).

use super::rng::{any_perp, cross, dot, scale, sub, unit_or, V3};
use super::spray::{build_composite_spray, element_optical_area, SHOOTLET_TARGET_AREA};
use super::{GrowthSession, ModelConstants};
use crate::blend;
use crate::capability::{self, Support, EXPRESSED, UNEXPRESSED};
use crate::envelope::Envelope;
use crate::math::Vec3;
use crate::mesh;
use crate::pipeline::foliage::{
    self, build_element, plan, CanopyParams, ElementParams, Reference, TwigPlacement,
};
use crate::pipeline::surface::SurfaceParams;
use crate::presets::{Family, Preset};
use crate::tree::{Node, NodeKind, Tree};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI};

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

/// Synthetic European Ash / Olive specimen (in-memory only; never edits `.values`).
fn synthetic_ash_olive(seed: u32, age: f64, opposite: f64) -> Family {
    let mut f = Preset::Ordinary.parameters();
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.form.height_scale = 28.0;
    f.traits.form.shoot_max_m = 0.95;
    f.traits.form.apical_control = 0.50;
    f.traits.form.branch_readiness = 3.2;
    f.traits.form.insertion_rad = 0.85;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.sympodial_abort = 0.08;
    f.traits.form.wander_rad_per_m = 0.14;
    f.traits.form.twig_reach_m = 0.65;
    f.traits.form.twig_fork_prob = 0.85;
    f.traits.form.opposite_branching = opposite;
    f.canopy.opposite_leaves = opposite;
    f
}

/// Synthetic Sugar Maple / Dogwood specimen with large single-instance blades
/// (`k == 1` in composite spray -> direct per-leaf opposite-decussate pairing).
fn synthetic_maple_dogwood(seed: u32, age: f64, opposite: f64) -> Family {
    let mut f = Preset::JapaneseMaple.parameters();
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.form.branch_readiness = 3.0;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.wander_rad_per_m = 0.12;
    f.traits.form.twig_reach_m = 0.55;
    f.traits.form.twig_fork_prob = 0.88;
    f.traits.form.opposite_branching = opposite;
    f.element.length = 0.13;
    f.element.width = 0.11;
    f.canopy.opposite_leaves = opposite;
    f
}

fn azimuth_in_frame(v: V3, axis: V3, ref_x: V3, ref_y: V3) -> f64 {
    let perp = sub(v, scale(axis, dot(v, axis)));
    let u = unit_or(perp, ref_x);
    dot(u, ref_y).atan2(dot(u, ref_x))
}

fn angle_diff_rad(a: f64, b: f64) -> f64 {
    let mut d = (a - b).rem_euclid(std::f64::consts::TAU);
    if d > PI {
        d = std::f64::consts::TAU - d;
    }
    d
}

fn optical_area_of_mesh(m: &mesh::TreeMesh) -> f64 {
    let elem_area = element_optical_area(&m.foliage.element);
    let mut total = 0.0_f64;
    for i in 0..m.foliage.instances.len() {
        let mat = m.foliage.instances.matrix(i);
        let sx =
            (f64::from(mat[0]).powi(2) + f64::from(mat[1]).powi(2) + f64::from(mat[2]).powi(2))
                .sqrt();
        total += elem_area * sx * sx;
    }
    total
}

#[test]
fn capability_vocabulary_expresses_opposite_attachment() {
    assert_eq!(
        capability::support("opposite-attachment"),
        Support::Expressed
    );
    assert!(EXPRESSED.iter().any(|c| c.name == "opposite-attachment"));
    assert!(!UNEXPRESSED.iter().any(|c| c.name == "opposite-attachment"));
}

fn expected_pairing(preset: Preset) -> f64 {
    if preset == Preset::JapaneseMaple {
        0.19
    } else {
        0.
    }
}

#[test]
fn shipped_pairing_and_dormant_overrides() {
    for preset in ALL_PRESETS {
        let f = preset.parameters();
        assert_eq!(
            f.traits.form.opposite_branching,
            expected_pairing(preset),
            "{preset:?} oppositeBranching"
        );
        assert_eq!(
            f.canopy.opposite_leaves, 0.0,
            "{preset:?} oppositeLeaves must stay dormant at 0.0"
        );
    }
    // Verify identical mesh bytes when built with explicit pairing overrides vs default preset.
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::NorwaySpruce,
    ] {
        let mut a = preset.parameters();
        a.age = 12.0;
        let mut b = a.clone();
        b.traits.form.opposite_branching = expected_pairing(preset);
        b.canopy.opposite_leaves = 0.0;
        let ma = mesh::drawn(&a).unwrap();
        let mb = mesh::drawn(&b).unwrap();
        assert_eq!(ma.foliage.element, mb.foliage.element, "{preset:?} element");
        assert_eq!(
            ma.foliage.instances.leaves, mb.foliage.instances.leaves,
            "{preset:?} leaves"
        );
        assert_eq!(ma.curve.runs.len(), mb.curve.runs.len(), "{preset:?} runs");
    }
}

#[test]
fn structural_opposite_branching_pairs_180_and_twists_90_decussate() {
    // Part A: Direct multi-node flush check (exact machine-precision birth geometry:
    // 3 consecutive opposite pairs on one annual flush -> Δs = 0, 180° opposite, 90° decussate).
    {
        use super::propose::{build_proposal, plan_proposals, Proposal};
        use super::sinks::{SinkCandidate, SinkKind};
        let mut f = synthetic_ash_olive(42, 10.0, 1.0);
        f.traits.form.branch_readiness = 4.5;
        f.traits.form.sympodial_abort = 0.0;
        let traits = f.traits.to_traits();
        let mc = ModelConstants::default();
        let g_seed = GrowthSession::begin(traits, mc, 42);
        let arena = g_seed.arena();
        let cand = SinkCandidate {
            kind: SinkKind::Apex,
            seg_idx: 0,
            weight: 1.0,
            c_est: 1.0,
            ref_share: 1.0,
            l_cap: traits.shoot_max_m,
            g_val: 1.0,
            room: 0,
            relay: 0.0,
            u_draw: 0.0,
            grad_light: [0.0, 0.0, 1.0],
            pa_new: 0.0,
            share: 1.0,
            term_check: 1.0,
        };
        let mut plan = Vec::new();
        plan_proposals(&mut plan, &arena.segs, &[cand.clone()], 3, &traits, &mc);
        let mut prop = Proposal::default();
        build_proposal(
            &mut prop,
            &plan,
            1.0,
            &arena.segs,
            &[cand],
            traits.leaf_per_sapwood_lo,
            3,
            &traits,
            &mc,
            true,
        );
        // meta_segs[0] is the continuation flush; meta_segs[1..] are its lateral pairs.
        let cont = &prop.meta_segs[0];
        let lats = &prop.meta_segs[1..];
        assert!(
            lats.len() >= 6 && lats.len() % 2 == 0,
            "expected >= 3 opposite lateral pairs on vigorous flush, got {}",
            lats.len()
        );
        let p_axis = cont.heading;
        let ref_x = cont.side;
        let ref_y = unit_or(cross(p_axis, ref_x), any_perp(p_axis));
        let mut pair_phis = Vec::new();
        for pair in lats.chunks_exact(2) {
            let s0 = dot(sub(pair[0].base, cont.base), p_axis);
            let s1 = dot(sub(pair[1].base, cont.base), p_axis);
            assert!((s1 - s0).abs() < 1e-9, "intra-flush pair axial mismatch");
            let phi0 = azimuth_in_frame(pair[0].heading, p_axis, ref_x, ref_y);
            let phi1 = azimuth_in_frame(pair[1].heading, p_axis, ref_x, ref_y);
            let opp_err = (angle_diff_rad(phi0, phi1) - PI).abs().to_degrees();
            assert!(opp_err < 1e-4, "intra-flush opposite error {opp_err}°");
            pair_phis.push(phi0);
        }
        for w in pair_phis.windows(2) {
            let dec_err = (angle_diff_rad(w[0], w[1]) - FRAC_PI_2).abs().to_degrees();
            assert!(
                dec_err < 1e-4,
                "intra-flush decussate twist error {dec_err}°"
            );
        }
    }

    // Part B: Full multi-year GrowthSession check across all orders + inter-year trunk decussation.
    let f = synthetic_ash_olive(42, 16.0, 1.0);
    let traits = f.traits.to_traits();
    let mut g = GrowthSession::begin(traits, ModelConstants::default(), 42);
    g.grow_to(16);
    let arena = g.arena();

    // Group lateral bursts (child.order == par.order + 1) by parent segment across all orders
    // (`lateral_planarity == 0.0` so every order stays strictly 3D decussate).
    let mut by_parent: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (idx, seg) in arena.segs.iter().enumerate() {
        if !seg.alive() || seg.parent == u32::MAX {
            continue;
        }
        let par = &arena.segs[seg.parent as usize];
        if seg.order == par.order.saturating_add(1) {
            by_parent.entry(seg.parent).or_default().push(idx);
        }
    }

    let mut pairs_checked = 0usize;
    let mut asymmetric_pairs = 0usize;
    let mut inter_year_trunk_nodes: Vec<(u16, f64)> = Vec::new();
    let mut max_axial_err = 0.0_f64;

    for (&par_idx, children) in &by_parent {
        let par = &arena.segs[par_idx as usize];
        let p_base = [
            f64::from(par.base[0]),
            f64::from(par.base[1]),
            f64::from(par.base[2]),
        ];
        let p_axis = par.heading_v3();
        let ref_x = par.side_v3();
        let ref_y = unit_or(cross(p_axis, ref_x), any_perp(p_axis));

        // Project each child's base onto parent axis and sort by axial distance.
        let mut nodes: Vec<(f64, usize)> = children
            .iter()
            .map(|&ci| {
                let c = &arena.segs[ci];
                let c_base = [
                    f64::from(c.base[0]),
                    f64::from(c.base[1]),
                    f64::from(c.base[2]),
                ];
                let s = dot(sub(c_base, p_base), p_axis);
                (s, ci)
            })
            .collect();
        nodes.sort_by(|a, b| a.0.total_cmp(&b.0));

        // Filter out sympodial relay sisters (which attach at the parent tip `s == par.length`
        // in `par.birth_year + 1`) and pair lateral bursts born along the flush in `par.birth_year`.
        let laterals: Vec<(f64, usize)> = nodes
            .into_iter()
            .filter(|&(s, ci)| {
                s > 0.05 * par.length
                    && s < 0.995 * par.length
                    && arena.segs[ci].birth_year == par.birth_year
            })
            .collect();
        if laterals.len() < 2 {
            continue;
        }
        assert_eq!(
            laterals.len() % 2,
            0,
            "every lateral node on parent {par_idx} must have an opposite twin (got {})",
            laterals.len()
        );

        let mut node_phis: Vec<(f64, u16)> = Vec::new();
        for pair in laterals.chunks_exact(2) {
            let (s0, i0) = pair[0];
            let (s1, i1) = pair[1];
            let ds = (s1 - s0).abs();
            max_axial_err = max_axial_err.max(ds);
            assert!(
                ds < 1e-4,
                "opposite pair axial mismatch ds={ds} on parent {par_idx}"
            );

            let phi0 = azimuth_in_frame(arena.segs[i0].heading_v3(), p_axis, ref_x, ref_y);
            let phi1 = azimuth_in_frame(arena.segs[i1].heading_v3(), p_axis, ref_x, ref_y);
            let opp_err = (angle_diff_rad(phi0, phi1) - PI).abs().to_degrees();
            // Freshly emitted flushes (no multi-year gravity creep yet) are exact (< 0.5°);
            // older multi-year branches experience elastic/plastic gravity creep (< 15°).
            let tol = if arena.segs[i0].birth_year == 16 {
                0.5
            } else {
                15.0
            };
            assert!(
                opp_err < tol,
                "opposite pair azimuth error {opp_err:.3}° (tol={tol}°) on parent {par_idx} (birth={})",
                arena.segs[i0].birth_year
            );
            pairs_checked += 1;
            let r0 = f64::from(arena.segs[i0].recruitment);
            let r1 = f64::from(arena.segs[i1].recruitment);
            let asym = (r0 - r1).abs() / r0.max(r1).max(1e-6);
            if asym > 0.10 {
                asymmetric_pairs += 1;
            }
            node_phis.push((phi0, arena.segs[i0].birth_year));
        }

        if par.order == 0 && node_phis.len() == 1 {
            inter_year_trunk_nodes.push((par.birth_year, node_phis[0].0));
        }

        // Consecutive lateral nodes along the same flush must twist by 90 degrees.
        for w in node_phis.windows(2) {
            let d = angle_diff_rad(w[0].0, w[1].0);
            let dec_err = (d - FRAC_PI_2).abs().to_degrees();
            let tol = if w[0].1 == 16 && w[1].1 == 16 {
                0.5
            } else {
                15.0
            };
            assert!(
                dec_err < tol,
                "consecutive-node decussate twist error {dec_err:.3}° (tol={tol}°) on parent {par_idx}"
            );
        }
    }

    // Verify inter-year decussate 90° twist along consecutive trunk annual flushes!
    inter_year_trunk_nodes.sort_by_key(|&(yr, _)| yr);
    let mut inter_year_checked = 0usize;
    for w in inter_year_trunk_nodes.windows(2) {
        if w[1].0 == w[0].0 + 1 {
            let d = angle_diff_rad(w[0].1, w[1].1);
            let dec_err = (d - FRAC_PI_2).abs().to_degrees();
            assert!(
                dec_err < 10.0,
                "inter-year trunk decussate twist error {dec_err:.3}° between years {} and {}",
                w[0].0,
                w[1].0
            );
            inter_year_checked += 1;
        }
    }

    assert!(
        pairs_checked >= 20,
        "expected >= 20 opposite structural lateral pairs, found {pairs_checked}"
    );
    assert!(
        asymmetric_pairs * 2 >= pairs_checked,
        "expected >= 50% of opposite pairs to carry organic vigor asymmetry (got {asymmetric_pairs}/{pairs_checked})"
    );
    assert!(
        inter_year_checked >= 3,
        "expected >= 3 consecutive inter-year trunk decussate steps, found {inter_year_checked}"
    );
    assert!(max_axial_err < 1e-4);
}

#[test]
fn composite_spray_opposite_leaves_pairs_180_and_twists_90_conserving_area() {
    let f_alt = synthetic_ash_olive(42, 10.0, 0.0);
    let traits = f_alt.traits.to_traits();
    // Choose a flat element area that yields >= 4 blades in a composite shootlet
    // (curl = 0 isolates pure blade-axis geometry from 3D tip curl).
    let mut ep = f_alt.element;
    ep.length = 0.065;
    ep.width = 0.042;
    ep.curl = 0.0;
    ep.cup = 0.0;
    let base = build_element(ep).unwrap();
    let n_base_v = base.positions.len();

    let (spray_alt, axis_alt) = build_composite_spray(
        base.clone(),
        SHOOTLET_TARGET_AREA,
        &traits,
        &ep,
        0.0,
        None,
        0.0,
        0.,
    )
    .unwrap();
    let (spray_opp, axis_opp) = build_composite_spray(
        base.clone(),
        SHOOTLET_TARGET_AREA,
        &traits,
        &ep,
        0.0,
        None,
        1.0,
        0.,
    )
    .unwrap();
    assert!(axis_alt > 0.0 && (axis_alt - axis_opp).abs() < 1e-12);

    let k = (SHOOTLET_TARGET_AREA / element_optical_area(&base))
        .round()
        .clamp(1.0, 5.0) as usize;
    assert!(
        k >= 4,
        "expected >= 4-blade composite shootlet for decussate pair check, got {k}"
    );
    assert_eq!(
        spray_alt.positions.len(),
        spray_opp.positions.len(),
        "oppositeLeaves must not double composite spray blade count"
    );
    assert_eq!(spray_opp.positions.len() % k, 0);
    let n_per_blade = spray_opp.positions.len() / k;
    let _ = n_base_v;

    // Measure each blade's attachment origin (petiole base vertex) and tip direction.
    let mut origins = Vec::with_capacity(k);
    let mut dirs = Vec::with_capacity(k);
    for i in 0..k {
        let slice = &spray_opp.positions[i * n_per_blade..(i + 1) * n_per_blade];
        // Petiole base sits at local (0, 0, 0) in `base`, which transforms to `origin`.
        let mut min_r2 = f64::INFINITY;
        let mut base_idx = 0usize;
        for (vi, p) in base.positions.iter().enumerate() {
            let r2 = p.x * p.x + p.y * p.y + p.z * p.z;
            if r2 < min_r2 {
                min_r2 = r2;
                base_idx = vi;
            }
        }
        let mut max_y = f64::NEG_INFINITY;
        let mut tip_idx = 0usize;
        for (vi, p) in base.positions.iter().enumerate() {
            if p.y > max_y {
                max_y = p.y;
                tip_idx = vi;
            }
        }
        let orig = slice[base_idx];
        let tip = slice[tip_idx];
        origins.push(orig);
        dirs.push((tip - orig).normalized());
    }

    // Pair 0 = (0, 1) and Pair 1 = (2, 3): same axial y, 180° opposite XZ, 90° decussate twist.
    for (a, b) in [(0, 1), (2, 3)] {
        assert!(
            (origins[a].y - origins[b].y).abs() < 1e-6,
            "pair ({a},{b}) must share axial station"
        );
        let ra = Vec3::new(dirs[a].x, 0.0, dirs[a].z).normalized();
        let rb = Vec3::new(dirs[b].x, 0.0, dirs[b].z).normalized();
        assert!(
            ra.dot(rb) < -0.999,
            "pair ({a},{b}) must point 180° opposite (dot={})",
            ra.dot(rb)
        );
    }
    let r0 = Vec3::new(dirs[0].x, 0.0, dirs[0].z).normalized();
    let r2 = Vec3::new(dirs[2].x, 0.0, dirs[2].z).normalized();
    assert!(
        r0.dot(r2).abs() < 1e-6,
        "consecutive pairs must twist 90° decussate (dot={})",
        r0.dot(r2)
    );

    // Optical leaf area stays conserved across EVERY composite blade count k = 2, 3, 4, 5
    // and intermediate oppositeLeaves values (exact quadrature conservation).
    let area_alt = element_optical_area(&spray_alt);
    let area_opp = element_optical_area(&spray_opp);
    let rel = (area_opp - area_alt).abs() / area_alt;
    assert!(
        rel < 1e-6,
        "composite optical area drifted by {:.6}% ({area_alt:.6} -> {area_opp:.6})",
        rel * 100.0
    );
    for (target_k, len, wid) in [
        (2usize, 0.095, 0.068),
        (3usize, 0.078, 0.056),
        (4usize, 0.068, 0.048),
        (5usize, 0.060, 0.042),
    ] {
        let mut ep_k = ep;
        ep_k.length = len;
        ep_k.width = wid;
        let base_k = build_element(ep_k).unwrap();
        let actual_k = (SHOOTLET_TARGET_AREA / element_optical_area(&base_k))
            .round()
            .clamp(1.0, 5.0) as usize;
        assert_eq!(
            actual_k, target_k,
            "expected k={target_k} for ({len},{wid})"
        );
        let (alt_k, _) = build_composite_spray(
            base_k.clone(),
            SHOOTLET_TARGET_AREA,
            &traits,
            &ep_k,
            0.0,
            None,
            0.0,
            0.,
        )
        .unwrap();
        let area_alt_k = element_optical_area(&alt_k);
        for opp in [0.25, 0.5, 0.75, 1.0] {
            let (opp_k, _) = build_composite_spray(
                base_k.clone(),
                SHOOTLET_TARGET_AREA,
                &traits,
                &ep_k,
                0.0,
                None,
                opp,
                0.,
            )
            .unwrap();
            let area_opp_k = element_optical_area(&opp_k);
            let rel_k = (area_opp_k - area_alt_k).abs() / area_alt_k;
            assert!(
                rel_k < 1e-6,
                "k={target_k} opp={opp}: optical area drifted by {:.6}% ({area_alt_k:.6} -> {area_opp_k:.6})",
                rel_k * 100.0
            );
        }
    }
}

#[test]
fn carried_single_leaf_opposite_pairs_conserve_area_and_twist_decussate() {
    // Same skeleton (`oppositeBranching = 0.0`) so we isolate `/canopy/oppositeLeaves` cleanly.
    let mut f0 = synthetic_maple_dogwood(7, 10.0, 0.0);
    f0.traits.form.opposite_branching = 0.0;
    let mut f1 = f0.clone();
    f1.canopy.opposite_leaves = 1.0;

    let m0 = mesh::drawn(&f0).unwrap();
    let m1 = mesh::drawn(&f1).unwrap();

    // Exact same instance count (no double-leaf explosion) and conserved optical leaf area!
    assert_eq!(
        m0.foliage.instances.len(),
        m1.foliage.instances.len(),
        "oppositeLeaves must conserve carried instance count"
    );
    let area0 = optical_area_of_mesh(&m0);
    let area1 = optical_area_of_mesh(&m1);
    let rel_area = (area1 - area0).abs() / area0.max(1e-9);
    assert!(
        rel_area < 0.03,
        "carried optical leaf area must be conserved: area0={area0:.3}, area1={area1:.3} ({:.2}%)",
        rel_area * 100.0
    );

    // Verify paired leaves share exact world positions (Δp < 3 mm quantization) and opposite Y-axes!
    let n = m1.foliage.instances.len();
    assert!(n >= 40, "expected >= 40 leaves, got {n}");
    let mut positions: Vec<Vec3> = (0..n).map(|i| m1.foliage.instances.position(i)).collect();
    let mut y_dirs: Vec<Vec3> = (0..n)
        .map(|i| {
            let mat = m1.foliage.instances.matrix(i);
            Vec3::new(f64::from(mat[4]), f64::from(mat[5]), f64::from(mat[6])).normalized()
        })
        .collect();

    // Instances are prefix-reordered (`order_prefix`), so match pairs by quantized position proximity!
    let mut used = vec![false; n];
    let mut paired = 0usize;
    let mut opp_pairs_aligned = 0usize;
    for i in 0..n {
        if used[i] {
            continue;
        }
        let mut best_j = None;
        let mut best_d = 0.005_f64;
        for j in (i + 1)..n {
            if used[j] {
                continue;
            }
            let d = positions[i].distance(positions[j]);
            if d < best_d {
                best_d = d;
                best_j = Some(j);
            }
        }
        if let Some(j) = best_j {
            used[i] = true;
            used[j] = true;
            paired += 1;
            // With `dir_opp = normalize(0.52 * d_tw + 0.85 * rad_dec)`, the dot product of
            // an exact 180° opposite pair is (0.52^2 - 0.85^2) / (0.52^2 + 0.85^2) = -0.4552.
            let dp = y_dirs[i].dot(y_dirs[j]);
            if (dp - (-0.4552)).abs() < 0.08 {
                opp_pairs_aligned += 1;
            }
        }
    }
    let paired_share = (2 * paired) as f64 / n as f64;
    assert!(
        paired_share > 0.80,
        "expected > 80% of carried leaves to sit in exact opposite pairs, got {:.1}% ({paired} pairs of {n})",
        paired_share * 100.0
    );
    assert!(
        opp_pairs_aligned as f64 / paired.max(1) as f64 > 0.90,
        "expected > 90% of paired leaves at exact opposite insertion geometry ({opp_pairs_aligned}/{paired})"
    );
    // Keep vectors used so clippy stays clean.
    positions.clear();
    y_dirs.clear();
}

#[test]
fn station_placement_opposite_leaves_pairs_180_twists_90_and_matches_plan() {
    // Hand-built straight vertical twig of 6 internodes (0.6 m long, 0.1 m internodes).
    let mk = |parent: Option<u32>, y: f64, kind: NodeKind| Node {
        parent,
        position: Vec3::new(0.0, y, 0.0),
        radius: 0.004,
        start_radius: 0.004,
        kind,
        ..Node::root()
    };
    let nodes = vec![
        mk(None, 0.0, NodeKind::Structural),
        mk(Some(0), 0.3, NodeKind::Twig),
        mk(Some(1), 0.6, NodeKind::Twig),
    ];
    let tree = Tree {
        crossover: 1,
        nodes,
        ..Tree::default()
    };
    let twig = Some(TwigPlacement {
        internode_length: 0.1,
        stations_per_internode: 1,
    });
    let env = Envelope {
        height: 1.0,
        ..Envelope::default()
    };
    let elem = build_element(ElementParams::default()).unwrap();
    let reference = Reference::spanning(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 2.0, 1.0));
    let mut p0 = CanopyParams {
        cauline: 1.0,
        size: 0.05,
        size_variation: 0.0,
        scatter: 0.0,
        outward: 0.0,
        upward: 0.0,
        forward_lean: 0.0,
        lean_rise: 0.0,
        surface_contact: 0.0,
        opposite_leaves: 0.0,
        ..CanopyParams::default()
    };
    let mut p1 = p0;
    p1.opposite_leaves = 1.0;

    let (inst0, _) =
        foliage::place_on_tracked(&tree, env, 1, p0, twig, None, reference, &elem, false).unwrap();
    let (inst1, _) =
        foliage::place_on_tracked(&tree, env, 1, p1, twig, None, reference, &elem, false).unwrap();
    let plan1 = plan::plan(
        &tree,
        env,
        p1,
        twig,
        &SurfaceParams::default(),
        &elem,
        None,
        1,
    )
    .unwrap()
    .unwrap();

    // Conserved station count & exact plan agreement.
    assert_eq!(inst0.len(), 6);
    assert_eq!(inst1.len(), 6);
    assert_eq!(plan1.total as usize, inst1.len());

    // Pair (0,1), (2,3), (4,5): same Y, 180° opposite XZ, 90° decussate twist between pairs,
    // and the distal pair reaches the same terminal station (0.5 m) as oppositeLeaves=0.0!
    assert!(
        (inst1.position(5).y - inst0.position(5).y).abs() < 1e-3,
        "distal opposite pair must reach terminal station ({} vs {})",
        inst1.position(5).y,
        inst0.position(5).y
    );
    let mut pair_dirs = Vec::new();
    for pair in 0..3 {
        let a = 2 * pair;
        let b = a + 1;
        let pa = inst1.position(a);
        let pb = inst1.position(b);
        assert!(
            (pa.y - pb.y).abs() < 1e-3,
            "station pair {pair} axial mismatch: ya={}, yb={}",
            pa.y,
            pb.y
        );
        let ma = inst1.matrix(a);
        let mb = inst1.matrix(b);
        let da = Vec3::new(f64::from(ma[4]), 0.0, f64::from(ma[6])).normalized();
        let db = Vec3::new(f64::from(mb[4]), 0.0, f64::from(mb[6])).normalized();
        assert!(
            da.dot(db) < -0.999,
            "station pair {pair} must be 180° opposite (dot={})",
            da.dot(db)
        );
        pair_dirs.push(da);
    }
    for w in pair_dirs.windows(2) {
        assert!(
            w[0].dot(w[1]).abs() < 0.01,
            "consecutive station pairs must twist 90° decussate (dot={})",
            w[0].dot(w[1])
        );
    }

    // Smooth walk 0.0 -> 1.0 on station placement: axial positions move linearly with zero pop.
    let mut prev_y1 = inst0.position(1).y;
    for step in 1..=10 {
        p0.opposite_leaves = f64::from(step) / 10.0;
        let (inst, _) =
            foliage::place_on_tracked(&tree, env, 1, p0, twig, None, reference, &elem, false)
                .unwrap();
        assert_eq!(inst.len(), 6);
        let y1 = inst.position(1).y;
        assert!(
            y1 <= prev_y1 + 1e-3 && (prev_y1 - y1) <= 0.025,
            "station 1 should glide smoothly from 0.1 to 0.0: prev={prev_y1}, cur={y1}"
        );
        prev_y1 = y1;
    }
    assert!(prev_y1.abs() < 1e-3);

    // Multi-station odd multiplicity (`stations_per_internode = 3`) pairs consecutive slots
    // consistently across placement and planning (4 opposite pairs + 1 valid trailing slot).
    let twig3 = Some(TwigPlacement {
        internode_length: 0.2,
        stations_per_internode: 3,
    });
    let (inst3, _) =
        foliage::place_on_tracked(&tree, env, 1, p1, twig3, None, reference, &elem, false).unwrap();
    let plan3 = plan::plan(
        &tree,
        env,
        p1,
        twig3,
        &SurfaceParams::default(),
        &elem,
        None,
        1,
    )
    .unwrap()
    .unwrap();
    assert_eq!(inst3.len(), 9);
    assert_eq!(plan3.total as usize, 9);
    let mut dirs3 = Vec::new();
    for pair in 0..4 {
        let a = 2 * pair;
        let b = a + 1;
        assert!(
            (inst3.position(a).y - inst3.position(b).y).abs() < 1e-3,
            "stationsPerInternode=3 pair {pair} axial mismatch"
        );
        let ma = inst3.matrix(a);
        let mb = inst3.matrix(b);
        let da = Vec3::new(f64::from(ma[4]), 0.0, f64::from(ma[6])).normalized();
        let db = Vec3::new(f64::from(mb[4]), 0.0, f64::from(mb[6])).normalized();
        assert!(
            da.dot(db) < -0.999,
            "stationsPerInternode=3 pair {pair} must be 180° opposite (dot={})",
            da.dot(db)
        );
        dirs3.push(da);
    }
    for w in dirs3.windows(2) {
        assert!(
            w[0].dot(w[1]).abs() < 0.01,
            "stationsPerInternode=3 consecutive pairs must twist 90° decussate (dot={})",
            w[0].dot(w[1])
        );
    }
    let last_pos = inst3.position(8);
    assert!(last_pos.x.is_finite() && last_pos.y.is_finite() && last_pos.z.is_finite());

    // Six stations per internode on a single 0.6 m internode: 3 opposite pairs must occupy
    // strictly distinct axial stations (no pair landing on top of another) and match planning.
    let twig6 = Some(TwigPlacement {
        internode_length: 0.6,
        stations_per_internode: 6,
    });
    let (inst6, _) =
        foliage::place_on_tracked(&tree, env, 1, p1, twig6, None, reference, &elem, false).unwrap();
    let plan6 = plan::plan(
        &tree,
        env,
        p1,
        twig6,
        &SurfaceParams::default(),
        &elem,
        None,
        1,
    )
    .unwrap()
    .unwrap();
    assert_eq!(inst6.len(), 6);
    assert_eq!(plan6.total as usize, 6);
    let mut pair_ys6 = Vec::new();
    let mut pair_dirs6 = Vec::new();
    for pair in 0..3 {
        let a = 2 * pair;
        let b = a + 1;
        let ya = inst6.position(a).y;
        let yb = inst6.position(b).y;
        assert!(
            (ya - yb).abs() < 1e-3,
            "stationsPerInternode=6 pair {pair} axial mismatch: ya={ya}, yb={yb}"
        );
        let ma = inst6.matrix(a);
        let mb = inst6.matrix(b);
        let da = Vec3::new(f64::from(ma[4]), 0.0, f64::from(ma[6])).normalized();
        let db = Vec3::new(f64::from(mb[4]), 0.0, f64::from(mb[6])).normalized();
        assert!(
            da.dot(db) < -0.999,
            "stationsPerInternode=6 pair {pair} must be 180° opposite (dot={})",
            da.dot(db)
        );
        pair_ys6.push(ya);
        pair_dirs6.push(da);
    }
    for i in 0..pair_ys6.len() {
        for j in (i + 1)..pair_ys6.len() {
            assert!(
                (pair_ys6[i] - pair_ys6[j]).abs() > 0.15,
                "stationsPerInternode=6 pairs {i} and {j} overlap axially: y={:?}",
                pair_ys6
            );
        }
    }
    for w in pair_dirs6.windows(2) {
        assert!(
            w[0].dot(w[1]).abs() < 0.01,
            "stationsPerInternode=6 consecutive pairs must twist 90° decussate (dot={})",
            w[0].dot(w[1])
        );
    }

    // No-twig mode with terminal clump pairs both stem and clump stations consistently.
    let mut p_clump = p1;
    p_clump.shoot_radius = 1.0;
    p_clump.spacing = 0.2;
    p_clump.clump = 4;
    p_clump.clump_span = 0.25;
    let (inst_clump, _) =
        foliage::place_on_tracked(&tree, env, 1, p_clump, None, None, reference, &elem, false)
            .unwrap();
    assert!(inst_clump.len() >= 6);
    for pair in 0..(inst_clump.len() / 2) {
        let a = 2 * pair;
        let b = a + 1;
        assert!(
            (inst_clump.position(a).y - inst_clump.position(b).y).abs() < 1e-3,
            "no-twig clump pair {pair} axial mismatch: ya={}, yb={}",
            inst_clump.position(a).y,
            inst_clump.position(b).y
        );
        let ma = inst_clump.matrix(a);
        let mb = inst_clump.matrix(b);
        let da = Vec3::new(f64::from(ma[4]), 0.0, f64::from(ma[6])).normalized();
        let db = Vec3::new(f64::from(mb[4]), 0.0, f64::from(mb[6])).normalized();
        assert!(
            da.dot(db) < -0.999,
            "no-twig clump pair {pair} must be 180° opposite (dot={})",
            da.dot(db)
        );
    }
}

#[test]
fn continuous_walk_opposite_branching_and_leaves_has_no_sudden_pops() {
    // 1. Check tiny emergence at oppositeBranching = 0.001 vs 0.0 (no discrete jump at 0+).
    let f0 = synthetic_ash_olive(11, 10.0, 0.0);
    let mut f_eps = f0.clone();
    f_eps.traits.form.opposite_branching = 0.001;
    let g0 = {
        let mut g = GrowthSession::begin(f0.traits.to_traits(), ModelConstants::default(), 11);
        g.grow_to(10);
        g
    };
    let g_eps = {
        let mut g = GrowthSession::begin(f_eps.traits.to_traits(), ModelConstants::default(), 11);
        g.grow_to(10);
        g
    };
    let wood_len = |g: &GrowthSession| -> f64 {
        g.arena()
            .segs
            .iter()
            .filter(|s| s.alive())
            .map(|s| s.length)
            .sum()
    };
    let h_of = |g: &GrowthSession| -> f64 {
        g.arena()
            .segs
            .iter()
            .filter(|s| s.alive())
            .fold(0.0_f64, |m, s| m.max(f64::from(s.tip[2])))
    };
    let l0 = wood_len(&g0);
    let l_eps = wood_len(&g_eps);
    assert!(
        (l_eps - l0).abs() / l0.max(1e-6) < 0.02,
        "oppositeBranching=0.001 jumped wood length from {l0:.3} to {l_eps:.3}"
    );
    assert!(
        (h_of(&g_eps) - h_of(&g0)).abs() / h_of(&g0).max(1e-6) < 0.02,
        "oppositeBranching=0.001 jumped height from {:.3} to {:.3}",
        h_of(&g0),
        h_of(&g_eps)
    );

    // 1b. Converted Tree geometry near zero (0.0 vs 1e-5): every existing structural node
    // keeps its parent index (no midpoint jump) and moves continuously.
    let mut f_tiny = f0.clone();
    f_tiny.traits.form.opposite_branching = 1e-5;
    let built0 = crate::pipeline::build(&f0, crate::pipeline::Request::default()).unwrap();
    let built_tiny = crate::pipeline::build(&f_tiny, crate::pipeline::Request::default()).unwrap();
    let t0 = &built0.skeleton.tree;
    let t_tiny = &built_tiny.skeleton.tree;
    let mut pos_by_id: BTreeMap<crate::tree::NodeIdentity, (Option<u32>, Vec3)> = BTreeMap::new();
    for n in t_tiny.nodes.iter().take(t_tiny.crossover) {
        pos_by_id.insert(n.identity, (n.parent, n.position));
    }
    let mut matched = 0usize;
    let mut max_shift = 0.0_f64;
    for n0 in t0.nodes.iter().take(t0.crossover) {
        if let Some(&(par_t, pos_t)) = pos_by_id.get(&n0.identity) {
            matched += 1;
            let shift = n0.position.distance(pos_t);
            max_shift = max_shift.max(shift);
            if let (Some(p0), Some(pt)) = (n0.parent, par_t) {
                let p_shift = t0.nodes[p0 as usize]
                    .position
                    .distance(t_tiny.nodes[pt as usize].position);
                assert!(
                    p_shift < 0.01,
                    "converted parent attachment jumped by {p_shift:.4} m at oppositeBranching=1e-5"
                );
            }
        }
    }
    assert!(
        matched >= 20,
        "expected >= 20 matched structural nodes, got {matched}"
    );
    assert!(
        max_shift < 0.01,
        "converted node jumped by {max_shift:.4} m at oppositeBranching=1e-5"
    );
    // Newly introduced emerging twin identities at oppositeBranching=1e-5 must also have
    // vanishing converted edge length from their parent node (never a ~20 cm chord to parent tip).
    let ids0: std::collections::BTreeSet<crate::tree::NodeIdentity> = t0
        .nodes
        .iter()
        .take(t0.crossover)
        .map(|n| n.identity)
        .collect();
    let mut new_twins_checked = 0usize;
    for n in t_tiny.nodes.iter().take(t_tiny.crossover) {
        if !ids0.contains(&n.identity) {
            if let Some(p) = n.parent {
                let edge = n.position.distance(t_tiny.nodes[p as usize].position);
                new_twins_checked += 1;
                assert!(
                    edge < 0.005,
                    "emerging twin node has finite converted edge {edge:.4} m at oppositeBranching=1e-5"
                );
            }
        }
    }
    assert!(
        new_twins_checked >= 5,
        "expected >= 5 newly emerging twin structural nodes at oppositeBranching=1e-5, got {new_twins_checked}"
    );

    // 2. Walk oppositeBranching across 11 steps 0.0 -> 1.0 on a fixed seed.
    let mut prev_h = h_of(&g0);
    let mut prev_l = l0;
    for step in 1..=10 {
        let opp = f64::from(step) / 10.0;
        let mut f = f0.clone();
        f.traits.form.opposite_branching = opp;
        let mut g = GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), 11);
        g.grow_to(10);
        let h = h_of(&g);
        let l = wood_len(&g);
        assert!(h.is_finite() && h > 0.5 && l.is_finite() && l > 0.5);
        assert!(
            (h - prev_h).abs() / prev_h.max(1e-6) < 0.18,
            "height discontinuity at opp={opp}: {prev_h:.3} -> {h:.3}"
        );
        assert!(
            (l - prev_l).abs() / prev_l.max(1e-6) < 0.30,
            "wood length discontinuity at opp={opp}: {prev_l:.3} -> {l:.3}"
        );
        prev_h = h;
        prev_l = l;
    }

    // 3. Walk oppositeLeaves across 11 steps 0.0 -> 1.0 on fixed skeleton: area & count conserved.
    let mut base = synthetic_maple_dogwood(7, 8.0, 0.0);
    base.traits.form.opposite_branching = 0.0;
    let m_base = mesh::drawn(&base).unwrap();
    let count0 = m_base.foliage.instances.len();
    let area0 = optical_area_of_mesh(&m_base);
    for step in 1..=10 {
        let mut f = base.clone();
        f.canopy.opposite_leaves = f64::from(step) / 10.0;
        let m = mesh::drawn(&f).unwrap();
        assert_eq!(
            m.foliage.instances.len(),
            count0,
            "instance count drifted at oppositeLeaves={}",
            f.canopy.opposite_leaves
        );
        let area = optical_area_of_mesh(&m);
        assert!(
            (area - area0).abs() / area0.max(1e-9) < 0.03,
            "optical area drifted at oppositeLeaves={}: {area0:.4} vs {area:.4}",
            f.canopy.opposite_leaves
        );
    }
}

#[test]
fn blend_and_centroid_are_linear_and_permutation_invariant() {
    let mut a = Preset::Ordinary.parameters();
    let mut b = Preset::OregonWhiteOak.parameters();
    let mut c = Preset::JapaneseMaple.parameters();
    a.traits.form.opposite_branching = 0.0;
    a.canopy.opposite_leaves = 0.0;
    b.traits.form.opposite_branching = 0.3;
    b.canopy.opposite_leaves = 0.6;
    c.traits.form.opposite_branching = 0.9;
    c.canopy.opposite_leaves = 0.9;

    // Pairwise linear blend.
    let mid = blend::families(&a, &c, 0.5).unwrap();
    assert!(mid.validate().is_ok());
    assert!((mid.traits.form.opposite_branching - 0.45).abs() < 1e-12);
    assert!((mid.canopy.opposite_leaves - 0.45).abs() < 1e-12);

    // All 6 permutations of weighted centroid match (mean oppositeBranching = 0.4, oppositeLeaves = 0.5).
    let perms = [
        [(&a, 1.0), (&b, 1.0), (&c, 1.0)],
        [(&a, 1.0), (&c, 1.0), (&b, 1.0)],
        [(&b, 1.0), (&a, 1.0), (&c, 1.0)],
        [(&b, 1.0), (&c, 1.0), (&a, 1.0)],
        [(&c, 1.0), (&a, 1.0), (&b, 1.0)],
        [(&c, 1.0), (&b, 1.0), (&a, 1.0)],
    ];
    for perm in perms {
        let out = blend::centroid(&perm).unwrap();
        assert!(out.validate().is_ok());
        assert!(
            (out.traits.form.opposite_branching - 0.4).abs() < 1e-12,
            "got {}",
            out.traits.form.opposite_branching
        );
        assert!(
            (out.canopy.opposite_leaves - 0.5).abs() < 1e-12,
            "got {}",
            out.canopy.opposite_leaves
        );
    }
}

#[test]
fn carried_twig_forks_pair_opposite_at_one() {
    let f = synthetic_maple_dogwood(7, 10.0, 1.0);
    let built = crate::pipeline::build(&f, crate::pipeline::Request::default()).unwrap();
    let tree = &built.skeleton.tree;

    // Count twig fork seats (Twig parent nodes with >= 2 lateral Twig children sharing that seat).
    let mut lateral_kids: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (idx, n) in tree.nodes.iter().enumerate() {
        if n.kind == NodeKind::Twig && n.shoot.bud_fate == crate::tree::BudFate::Lateral {
            if let Some(p) = n.parent {
                if tree.nodes[p as usize].kind == NodeKind::Twig {
                    lateral_kids.entry(p).or_default().push(idx);
                }
            }
        }
    }
    let mut paired_seats = 0usize;
    let mut single_seats = 0usize;
    for (&seat, kids) in &lateral_kids {
        if kids.len() == 2 {
            let p_seat = tree.nodes[seat as usize].position;
            let parent_of_seat = tree.nodes[seat as usize].parent.unwrap() as usize;
            let axis = (p_seat - tree.nodes[parent_of_seat].position).normalized();
            let d0 = (tree.nodes[kids[0]].position - p_seat).normalized();
            let d1 = (tree.nodes[kids[1]].position - p_seat).normalized();
            let r0 = (d0 - axis * d0.dot(axis)).normalized();
            let r1 = (d1 - axis * d1.dot(axis)).normalized();
            // Opposite forks leave on opposite sides of the parent twig axis (`r0 · r1 < -0.5`).
            if r0.dot(r1) < -0.5 {
                paired_seats += 1;
            }
        } else if kids.len() == 1 {
            single_seats += 1;
        }
    }
    assert!(
        paired_seats >= 20,
        "expected >= 20 opposite twig fork pairs at oppositeBranching=1.0, got {paired_seats} (singles={single_seats})"
    );
    assert!(
        paired_seats > single_seats * 3,
        "expected majority of twig forks to be opposite pairs (paired={paired_seats}, single={single_seats})"
    );
}

#[test]
fn multi_pair_inter_year_decussate_phase_carries_across_annual_boundary() {
    use super::arena::Segment;
    use super::propose::{build_proposal, plan_proposals, Proposal};
    use super::sinks::{SinkCandidate, SinkKind};

    let mut f = synthetic_ash_olive(42, 10.0, 1.0);
    // Choose branch_readiness that produces exactly 2 lateral pairs on year 3 so
    // an uncarried `year + j` formula would repeat the same plane on year 4.
    f.traits.form.branch_readiness = 2.6;
    f.traits.form.sympodial_abort = 0.0;
    let traits = f.traits.to_traits();
    let mc = ModelConstants::default();
    let g_seed = GrowthSession::begin(traits, mc, 42);
    let segs_y3 = g_seed.arena().segs.clone();

    let mk_cand = |seg_idx: usize| SinkCandidate {
        kind: SinkKind::Apex,
        seg_idx,
        weight: 1.0,
        c_est: 1.0,
        ref_share: 1.0,
        l_cap: traits.shoot_max_m,
        g_val: 1.0,
        room: 0,
        relay: 0.0,
        u_draw: 0.0,
        grad_light: [0.0, 0.0, 1.0],
        pa_new: 0.0,
        share: 1.0,
        term_check: 1.0,
    };

    let mut plan3 = Vec::new();
    let cand3 = mk_cand(0);
    plan_proposals(&mut plan3, &segs_y3, &[cand3.clone()], 3, &traits, &mc);
    let mut prop3 = Proposal::default();
    build_proposal(
        &mut prop3,
        &plan3,
        1.0,
        &segs_y3,
        &[cand3],
        traits.leaf_per_sapwood_lo,
        3,
        &traits,
        &mc,
        true,
    );
    let cont3 = &prop3.meta_segs[0];
    let lats3 = &prop3.meta_segs[1..];
    assert_eq!(
        lats3.len(),
        4,
        "expected exactly 2 opposite lateral pairs (4 segs) in year 3, got {}",
        lats3.len()
    );

    // Commit cont3 into segs_y4 carrying its updated decussate phase bits in `flags`.
    let mut segs_y4 = segs_y3;
    let cont_idx = segs_y4.len();
    segs_y4.push(Segment {
        parent: cont3.parent as u32,
        key: cont3.key,
        drive: 0.0,
        recruitment: 1.0,
        base: [
            cont3.base[0] as f32,
            cont3.base[1] as f32,
            cont3.base[2] as f32,
        ],
        tip: [
            cont3.tip[0] as f32,
            cont3.tip[1] as f32,
            cont3.tip[2] as f32,
        ],
        heading: [
            cont3.heading[0] as f32,
            cont3.heading[1] as f32,
            cont3.heading[2] as f32,
        ],
        side: [
            cont3.side[0] as f32,
            cont3.side[1] as f32,
            cont3.side[2] as f32,
        ],
        length: cont3.length,
        path_len: cont3.path_len,
        section: 1e-3,
        sapwood: 1e-3,
        pa: cont3.pa,
        peak_distal_leaf: 0.0,
        dormant_buds: 0.0,
        cohort_start: 0,
        cohort_len: 0,
        birth_year: 3,
        bare_years: 0,
        order: cont3.order,
        flags: cont3.flags,
        wound: 0,
    });

    let mut plan4 = Vec::new();
    let cand4 = mk_cand(cont_idx);
    plan_proposals(&mut plan4, &segs_y4, &[cand4.clone()], 4, &traits, &mc);
    let mut prop4 = Proposal::default();
    build_proposal(
        &mut prop4,
        &plan4,
        1.0,
        &segs_y4,
        &[cand4],
        traits.leaf_per_sapwood_lo,
        4,
        &traits,
        &mc,
        true,
    );
    let cont4 = &prop4.meta_segs[0];
    let lats4 = &prop4.meta_segs[1..];
    assert!(lats4.len() >= 2, "expected >= 1 pair in year 4");

    let ref_y3 = unit_or(cross(cont3.heading, cont3.side), any_perp(cont3.heading));
    let phi_y3_last = azimuth_in_frame(lats3[2].heading, cont3.heading, cont3.side, ref_y3);
    let ref_y4 = unit_or(cross(cont4.heading, cont4.side), any_perp(cont4.heading));
    let phi_y4_first = azimuth_in_frame(lats4[0].heading, cont4.heading, cont4.side, ref_y4);
    let dec_err = (angle_diff_rad(phi_y3_last, phi_y4_first) - FRAC_PI_2)
        .abs()
        .to_degrees();
    assert!(
        dec_err < 1.0,
        "inter-year twist after 2-pair flush must be 90°, error={dec_err:.3}°"
    );
}

#[test]
fn opposite_branching_preserves_decussate_twist_under_nonzero_planarity() {
    use super::arena::Segment;
    use super::propose::{build_proposal, plan_proposals, Proposal};
    use super::sinks::{SinkCandidate, SinkKind};

    let mut f = synthetic_ash_olive(42, 10.0, 1.0);
    f.traits.form.lateral_planarity = 1.0;
    f.traits.form.twig_plagiotropy = 1.0;
    f.traits.form.branch_readiness = 4.0;
    f.traits.form.sympodial_abort = 0.0;
    let traits = f.traits.to_traits();
    let mc = ModelConstants::default();

    // Order-1 horizontal bough where `planarity_at(axis)` is high.
    let g_seed = GrowthSession::begin(traits, mc, 42);
    let mut segs = g_seed.arena().segs.clone();
    segs.push(Segment {
        parent: 0,
        key: 0xBEEF_1234,
        drive: 0.0,
        recruitment: 1.0,
        base: [0.0, 0.0, 1.0],
        tip: [0.6, 0.0, 1.0],
        heading: [1.0, 0.0, 0.0],
        side: [0.0, 1.0, 0.0],
        length: 0.6,
        path_len: 1.6,
        section: 1e-3,
        sapwood: 1e-3,
        pa: 0.3,
        peak_distal_leaf: 0.0,
        dormant_buds: 0.0,
        cohort_start: 0,
        cohort_len: 0,
        birth_year: 2,
        bare_years: 0,
        order: 1,
        flags: super::arena::FLAG_ALIVE | super::arena::FLAG_TERMINAL_ALIVE,
        wound: 0,
    });
    let cand = SinkCandidate {
        kind: SinkKind::Apex,
        seg_idx: 1,
        weight: 1.0,
        c_est: 1.0,
        ref_share: 1.0,
        l_cap: traits.shoot_max_m,
        g_val: 1.0,
        room: 0,
        relay: 0.0,
        u_draw: 0.0,
        grad_light: [0.0, 0.0, 1.0],
        pa_new: 0.35,
        share: 1.0,
        term_check: 1.0,
    };
    let mut plan = Vec::new();
    plan_proposals(&mut plan, &segs, &[cand.clone()], 3, &traits, &mc);
    let mut prop = Proposal::default();
    build_proposal(
        &mut prop,
        &plan,
        1.0,
        &segs,
        &[cand],
        traits.leaf_per_sapwood_lo,
        3,
        &traits,
        &mc,
        true,
    );
    let cont = &prop.meta_segs[0];
    let lats = &prop.meta_segs[1..];
    assert!(lats.len() >= 4, "expected >= 2 pairs on planar bough");
    let ref_y = unit_or(cross(cont.heading, cont.side), any_perp(cont.heading));
    let phi0 = azimuth_in_frame(lats[0].heading, cont.heading, cont.side, ref_y);
    let phi1 = azimuth_in_frame(lats[2].heading, cont.heading, cont.side, ref_y);
    let dec_err = (angle_diff_rad(phi0, phi1) - FRAC_PI_2).abs().to_degrees();
    assert!(
        dec_err < 1e-3,
        "planar bough at oppositeBranching=1 must still twist 90° decussate, err={dec_err:.4}°"
    );

    // Also verify meso-twigs under `lateral_planarity = 1.0, twig_plagiotropy = 1.0`
    // retain 3D decussate fork planes rather than collapsing onto one horizontal plane.
    let built = crate::pipeline::build(&f, crate::pipeline::Request::default()).unwrap();
    let tree = &built.skeleton.tree;
    let mut vertical_forks = 0usize;
    let mut total_forks = 0usize;
    for n in &tree.nodes {
        if n.kind == NodeKind::Twig && n.shoot.bud_fate == crate::tree::BudFate::Lateral {
            if let Some(p) = n.parent {
                if tree.nodes[p as usize].kind == NodeKind::Twig {
                    let parent_pos = tree.nodes[p as usize].position;
                    let gp = tree.nodes[p as usize].parent.unwrap() as usize;
                    let axis = (parent_pos - tree.nodes[gp].position).normalized();
                    let d = (n.position - parent_pos).normalized();
                    let radial = (d - axis * d.dot(axis)).normalized();
                    total_forks += 1;
                    // Out-of-plane vertical component confirms 3D decussate cross (not flat plane).
                    if radial.y.abs() > 0.35 {
                        vertical_forks += 1;
                    }
                }
            }
        }
    }
    assert!(
        total_forks >= 20,
        "expected >= 20 twig forks, got {total_forks}"
    );
    assert!(
        vertical_forks * 5 >= total_forks,
        "expected >= 20% out-of-plane decussate twig forks under full planarity, got {vertical_forks}/{total_forks}"
    );
}

#[test]
fn secondary_twig_fork_pairing_threshold_is_continuous_for_sympodial_leader() {
    // High sympodial_abort exercises the `u_pair <= b.pair` leader-ending path in `twigs.rs`.
    let mut f = synthetic_maple_dogwood(7, 8.0, 0.0);
    f.traits.form.sympodial_abort = 0.85;
    f.traits.form.twig_fork_prob = 0.95;
    let twig_wood_len = |opp: f64| -> f64 {
        let mut fc = f.clone();
        fc.traits.form.opposite_branching = opp;
        let built = crate::pipeline::build(&fc, crate::pipeline::Request::default()).unwrap();
        let tree = &built.skeleton.tree;
        let mut sum = 0.0_f64;
        for n in &tree.nodes {
            if n.kind == NodeKind::Twig {
                if let Some(p) = n.parent {
                    sum += n.position.distance(tree.nodes[p as usize].position);
                }
            }
        }
        sum
    };
    let mut prev = twig_wood_len(0.0);
    assert!(prev > 1.0, "expected substantial twig wood at 0.0");
    for step in 1..=20 {
        let opp = f64::from(step) / 20.0;
        let cur = twig_wood_len(opp);
        let rel = (cur - prev).abs() / prev.max(1e-6);
        assert!(
            rel < 0.20,
            "sympodial twig wood jumped by {:.1}% at oppositeBranching={opp:.2} ({prev:.2} -> {cur:.2})",
            rel * 100.0
        );
        prev = cur;
    }
}

#[test]
fn composite_spray_opposite_leaves_is_continuous_near_zero_without_span_jump() {
    use super::foliage_pack::{
        place_carried_sprays, CarriedBearer, CarriedCrown, CarriedSpan, SprayAxis,
    };

    // Part A: Direct 2-equal-span, 1-composite-spray bearer where `target_w_alt` sits
    // directly on the `cum_w[0]` span boundary: `oppositeLeaves = 1e-5` must keep the
    // exact same owner span and shift attachment position continuously (zero twig jump).
    let mk = |parent: Option<u32>, pos: Vec3, kind: NodeKind| Node {
        parent,
        position: pos,
        radius: 0.004,
        start_radius: 0.004,
        kind,
        ..Node::root()
    };
    let tree = Tree {
        crossover: 1,
        nodes: vec![
            mk(None, Vec3::new(0.0, 0.0, 0.0), NodeKind::Structural),
            mk(Some(0), Vec3::new(0.5, 0.5, 0.0), NodeKind::Twig),
            mk(Some(0), Vec3::new(-0.5, 0.5, 0.0), NodeKind::Twig),
        ],
        ..Tree::default()
    };
    let f = synthetic_ash_olive(42, 10.0, 0.0);
    let traits = f.traits.to_traits();
    let mut ep = f.element;
    ep.length = 0.065;
    ep.width = 0.042;
    let base = build_element(ep).unwrap();
    let (spray0, axis0) = build_composite_spray(
        base.clone(),
        SHOOTLET_TARGET_AREA,
        &traits,
        &ep,
        0.0,
        None,
        0.0,
        0.,
    )
    .unwrap();
    let (spray_eps, axis_eps) = build_composite_spray(
        base,
        SHOOTLET_TARGET_AREA,
        &traits,
        &ep,
        0.0,
        None,
        1e-5,
        0.,
    )
    .unwrap();
    assert!(axis0 > 0.0 && (axis0 - axis_eps).abs() < 1e-12);
    let elem_area = element_optical_area(&spray0);
    let crown = CarriedCrown {
        traits,
        bearers: vec![CarriedBearer {
            seg_key: 0x1234_5678,
            node_idx: 0,
            pa: 0.5,
            eff_leaf: elem_area,
            sd: [0.0, 1.0, 0.0],
            spans: vec![
                CarriedSpan {
                    pair_retention: 1.,
                    node: 1,
                    weight: 1.0,
                },
                CarriedSpan {
                    pair_retention: 1.,
                    node: 2,
                    weight: 1.0,
                },
            ],
        }],
        total_leaf: elem_area,
        scale: 1.0,
        senescence: 0.,
        season_leaf_keep: 1.0,
        season_leaf_scale: 1.0,
    };
    let reference = Reference::spanning(Vec3::new(-2.0, -1.0, -2.0), Vec3::new(2.0, 2.0, 2.0));
    let mut owners0 = Vec::new();
    let mut owners_eps = Vec::new();
    let inst0 = place_carried_sprays(
        &tree,
        &crown,
        &spray0,
        SprayAxis {
            length: axis0,
            ..Default::default()
        },
        0.0,
        0.0,
        reference,
        64,
        1.0,
        0.0,
        (0., 0.),
        (0., 0.15),
        Some(&mut owners0),
        None,
        None,
        None,
    )
    .unwrap();
    let inst_eps = place_carried_sprays(
        &tree,
        &crown,
        &spray_eps,
        SprayAxis {
            length: axis_eps,
            ..Default::default()
        },
        0.0,
        0.0,
        reference,
        64,
        1.0,
        1e-5,
        (0., 0.),
        (0., 0.15),
        Some(&mut owners_eps),
        None,
        None,
        None,
    )
    .unwrap();
    assert_eq!(inst0.len(), 1);
    assert_eq!(inst_eps.len(), 1);
    assert_eq!(
        owners0, owners_eps,
        "composite spray jumped twig span at oppositeLeaves=1e-5: {owners0:?} -> {owners_eps:?}"
    );
    let shift = inst0.position(0).distance(inst_eps.position(0));
    assert!(
        shift < 5e-4,
        "composite spray attachment jumped by {shift:.6} m at oppositeLeaves=1e-5"
    );

    // Part B: Fixed-skeleton composite-spray Ash crown comparing 0.0 vs 1e-5:
    // every carried spray stays on its twig with sub-millimetre continuity.
    let mut f0 = synthetic_ash_olive(42, 10.0, 0.0);
    f0.traits.form.opposite_branching = 0.0;
    let mut f_eps = f0.clone();
    f_eps.canopy.opposite_leaves = 1e-5;
    let m0 = mesh::drawn(&f0).unwrap();
    let m_eps = mesh::drawn(&f_eps).unwrap();
    assert_eq!(m0.foliage.instances.len(), m_eps.foliage.instances.len());
    assert!(m0.foliage.instances.len() >= 100);
    let mut max_shift = 0.0_f64;
    for i in 0..m0.foliage.instances.len() {
        let d = m0
            .foliage
            .instances
            .position(i)
            .distance(m_eps.foliage.instances.position(i));
        max_shift = max_shift.max(d);
    }
    assert!(
        max_shift < 2e-3,
        "Ash composite spray jumped by {max_shift:.5} m at oppositeLeaves=1e-5"
    );
}

#[test]
fn opposite_scale_and_palmate_coexist_cleanly_and_presets_stay_dormant() {
    // Verify all 12 shipped presets keep wires 466-472 at their dormant defaults
    // (0.0 for scaleAppress, sprayFlatten, leafletFanSpread, leafletTaper,
    // oppositeBranching, oppositeLeaves; 180.0 for leafletFanArc).
    for preset in [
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
    ] {
        let f = preset.parameters();
        assert_eq!(f.element.scale_appress, 0.0, "{preset:?} scale_appress");
        assert_eq!(f.canopy.spray_flatten, 0.0, "{preset:?} spray_flatten");
        assert_eq!(
            f.canopy.leaflet_fan_spread, 0.0,
            "{preset:?} leaflet_fan_spread"
        );
        assert_eq!(
            f.canopy.leaflet_fan_arc, 180.0,
            "{preset:?} leaflet_fan_arc"
        );
        assert_eq!(
            f.canopy.leaflet_taper,
            if preset == Preset::DatePalm { 0.18 } else { 0. },
            "{preset:?} leaflet_taper"
        );
        assert_eq!(
            f.traits.form.opposite_branching,
            expected_pairing(preset),
            "{preset:?} opposite_branching"
        );
        assert_eq!(f.canopy.opposite_leaves, 0.0, "{preset:?} opposite_leaves");
    }

    // Joint coexistence 1: opposite-decussate + palmate compound broadleaf
    // (horse chestnut / buckeye Aesculus morphology: opposite branching & leaves +
    // palmate compound leaflets with fan spread and taper).
    let mut buckeye = synthetic_ash_olive(11, 8.0, 1.0);
    buckeye.canopy.leaflet_count = 7.0;
    buckeye.canopy.rachis_length = 0.09;
    buckeye.canopy.leaflet_fan_spread = 0.95;
    buckeye.canopy.leaflet_fan_arc = 220.0;
    buckeye.canopy.leaflet_taper = 0.55;
    buckeye.validate().expect("buckeye family validates");
    let m_buckeye = mesh::drawn(&buckeye).expect("buckeye draws cleanly");
    assert!(m_buckeye.foliage.instances.len() >= 10);
    assert!(!m_buckeye.curve.runs.is_empty());
    for p in &m_buckeye.foliage.element.positions {
        assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
    }

    // Joint coexistence 2: opposite-decussate + scale-conifer spray flattening
    // (Cupressaceae / Thuja scale-leaf decussate spray morphology).
    let mut cypress = Preset::NorwaySpruce.parameters();
    cypress.age = 8.0;
    cypress.skeleton.seed = 19;
    cypress.element.scale_appress = 0.85;
    cypress.canopy.spray_flatten = 0.9;
    cypress.traits.form.opposite_branching = 0.8;
    cypress.canopy.opposite_leaves = 1.0;
    cypress.validate().expect("cypress family validates");
    let m_cypress = mesh::drawn(&cypress).expect("cypress draws cleanly");
    assert!(m_cypress.foliage.instances.len() >= 10);
    assert!(!m_cypress.curve.runs.is_empty());
    for p in &m_cypress.foliage.element.positions {
        assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
    }

    // Joint coexistence 3: all three families (#244 + #246 + #245) active together
    // validate and draw with finite geometry and no panic.
    let mut mixed = buckeye.clone();
    mixed.element.scale_appress = 0.4;
    mixed.canopy.spray_flatten = 0.5;
    mixed.validate().expect("mixed family validates");
    let m_mixed = mesh::drawn(&mixed).expect("mixed draws cleanly");
    assert!(m_mixed.foliage.instances.len() >= 10);
    for i in 0..m_mixed.foliage.instances.len() {
        let pos = m_mixed.foliage.instances.position(i);
        assert!(pos.x.is_finite() && pos.y.is_finite() && pos.z.is_finite());
    }
}

#[test]
fn station_placement_spray_flatten_and_opposite_leaves_are_jointly_continuous() {
    // Exact S8 regression case: vertical twig (4 mm radius), 1 station/internode,
    // divergence = 60°, sprayFlatten = 1.0, sweeping oppositeLeaves across 0.25
    // (where unflattened turn = 90° previously flipped r_lat.signum() by 8 mm).
    let mk = |parent: Option<u32>, y: f64, kind: NodeKind| Node {
        parent,
        position: Vec3::new(0.0, y, 0.0),
        radius: 0.004,
        start_radius: 0.004,
        kind,
        ..Node::root()
    };
    let tree = Tree {
        crossover: 1,
        nodes: vec![
            mk(None, 0.0, NodeKind::Structural),
            mk(Some(0), 0.3, NodeKind::Twig),
            mk(Some(1), 0.6, NodeKind::Twig),
        ],
        ..Tree::default()
    };
    let env = Envelope {
        height: 1.0,
        ..Envelope::default()
    };
    let reference = Reference::spanning(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 2.0, 1.0));
    let elem = build_element(ElementParams::default()).unwrap();
    let twig = Some(TwigPlacement {
        internode_length: 0.1,
        stations_per_internode: 1,
    });
    let make_canopy = |opp: f64, sf: f64| CanopyParams {
        cauline: 1.0,
        divergence: 60.0,
        size: 0.05,
        size_variation: 0.0,
        scatter: 0.0,
        outward: 0.0,
        upward: 0.0,
        forward_lean: 0.0,
        lean_rise: 0.0,
        surface_contact: 0.0,
        spray_flatten: sf,
        opposite_leaves: opp,
        max_instances: 256,
        ..CanopyParams::default()
    };
    let place = |opp: f64, sf: f64| {
        foliage::place_on_tracked(
            &tree,
            env,
            1,
            make_canopy(opp, sf),
            twig,
            None,
            reference,
            &elem,
            false,
        )
        .unwrap()
        .0
    };

    let blade_axis = |inst: &crate::pipeline::foliage::Instances, i: usize| {
        let m = inst.matrix(i);
        Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64).normalized()
    };

    // 1. Tight bracket across oppositeLeaves = 0.25 at sprayFlatten = 1.0 (vertical twig).
    let a = place(0.24999, 1.0);
    let b = place(0.25001, 1.0);
    assert_eq!(a.len(), b.len());
    assert!(a.len() >= 4);
    for i in 0..a.len() {
        let shift = a.position(i).distance(b.position(i));
        assert!(
            shift < 1e-4,
            "station {i} jumped by {shift:.6} m across oppositeLeaves=0.25 at sprayFlatten=1.0"
        );
        let dot = blade_axis(&a, i).dot(blade_axis(&b, i));
        assert!(
            dot > 0.9999,
            "vertical station {i} blade axis jumped across oppositeLeaves=0.25 (dot={dot:.6})"
        );
    }

    // 2. Dense sweep of oppositeLeaves in [0, 1] at sprayFlatten = 1.0 (vertical twig):
    // every consecutive step moves smoothly in both attachment position and blade heading.
    let steps = 40usize;
    let mut prev = place(0.0, 1.0);
    for step in 1..=steps {
        let opp = (step as f64) / (steps as f64);
        let cur = place(opp, 1.0);
        assert_eq!(cur.len(), prev.len());
        for i in 0..cur.len() {
            let radial_prev = Vec3::new(prev.position(i).x, 0.0, prev.position(i).z);
            let radial_cur = Vec3::new(cur.position(i).x, 0.0, cur.position(i).z);
            let radial_jump = radial_prev.distance(radial_cur);
            assert!(
                radial_jump < 1e-3,
                "station {i} radial jumped {radial_jump:.6} m at step {step} (opp={opp:.3})"
            );
            let dot = blade_axis(&prev, i).dot(blade_axis(&cur, i));
            assert!(
                dot > 0.98,
                "vertical station {i} blade axis jumped at step {step} (opp={opp:.3}, dot={dot:.6})"
            );
        }
        prev = cur;
    }

    // 3. Dense sweep of sprayFlatten in [0, 1] at fixed oppositeLeaves = 0.5 (vertical twig).
    let mut prev_sf = place(0.5, 0.0);
    for step in 1..=steps {
        let sf = (step as f64) / (steps as f64);
        let cur_sf = place(0.5, sf);
        assert_eq!(cur_sf.len(), prev_sf.len());
        for i in 0..cur_sf.len() {
            let radial_prev = Vec3::new(prev_sf.position(i).x, 0.0, prev_sf.position(i).z);
            let radial_cur = Vec3::new(cur_sf.position(i).x, 0.0, cur_sf.position(i).z);
            let radial_jump = radial_prev.distance(radial_cur);
            assert!(
                radial_jump < 1e-3,
                "station {i} radial jumped {radial_jump:.6} m at sprayFlatten={sf:.3} (opp=0.5)"
            );
            let dot = blade_axis(&prev_sf, i).dot(blade_axis(&cur_sf, i));
            assert!(
                dot > 0.98,
                "vertical station {i} blade axis jumped at sprayFlatten={sf:.3} (dot={dot:.6})"
            );
        }
        prev_sf = cur_sf;
    }

    // 4. Horizontal +X twig (exact S8 Round 8 boundary): divergence = 60°,
    // sprayFlatten = 1.0, scatter = 0.0, sweeping oppositeLeaves across 0.5
    // (0.49999 -> 0.50001) and over [0, 1] verifying continuous attachment AND blade axis.
    let mk_h = |parent: Option<u32>, x: f64, kind: NodeKind| Node {
        parent,
        position: Vec3::new(x, 1.0, 0.0),
        radius: 0.004,
        start_radius: 0.004,
        kind,
        ..Node::root()
    };
    let h_tree = Tree {
        crossover: 1,
        nodes: vec![
            mk_h(None, 0.0, NodeKind::Structural),
            mk_h(Some(0), 0.3, NodeKind::Twig),
            mk_h(Some(1), 0.6, NodeKind::Twig),
        ],
        ..Tree::default()
    };
    let place_h = |opp: f64, sf: f64| {
        foliage::place_on_tracked(
            &h_tree,
            env,
            1,
            make_canopy(opp, sf),
            twig,
            None,
            reference,
            &elem,
            false,
        )
        .unwrap()
        .0
    };
    let ha = place_h(0.49999, 1.0);
    let hb = place_h(0.50001, 1.0);
    assert_eq!(ha.len(), hb.len());
    assert!(ha.len() >= 4);
    for i in 0..ha.len() {
        let shift = ha.position(i).distance(hb.position(i));
        assert!(
            shift < 1e-4,
            "horizontal station {i} position jumped {shift:.6} m across oppositeLeaves=0.5"
        );
        let dot = blade_axis(&ha, i).dot(blade_axis(&hb, i));
        assert!(
            dot > 0.9999,
            "horizontal station {i} blade axis flipped across oppositeLeaves=0.5 (dot={dot:.6})"
        );
    }
    let mut h_prev = place_h(0.0, 1.0);
    for step in 1..=steps {
        let opp = (step as f64) / (steps as f64);
        let h_cur = place_h(opp, 1.0);
        assert_eq!(h_cur.len(), h_prev.len());
        for i in 0..h_cur.len() {
            let radial_prev = Vec3::new(0.0, h_prev.position(i).y, h_prev.position(i).z);
            let radial_cur = Vec3::new(0.0, h_cur.position(i).y, h_cur.position(i).z);
            assert!(
                radial_prev.distance(radial_cur) < 1e-3,
                "horizontal station {i} radial jumped at opp={opp:.3}"
            );
            let dot = blade_axis(&h_prev, i).dot(blade_axis(&h_cur, i));
            assert!(
                dot > 0.98,
                "horizontal station {i} blade axis jumped at opp={opp:.3} (dot={dot:.6})"
            );
        }
        h_prev = h_cur;
    }
    let mut h_prev_sf = place_h(0.5, 0.0);
    for step in 1..=steps {
        let sf = (step as f64) / (steps as f64);
        let h_cur_sf = place_h(0.5, sf);
        assert_eq!(h_cur_sf.len(), h_prev_sf.len());
        for i in 0..h_cur_sf.len() {
            let dot = blade_axis(&h_prev_sf, i).dot(blade_axis(&h_cur_sf, i));
            assert!(
                dot > 0.98,
                "horizontal station {i} blade axis jumped at sprayFlatten={sf:.3} (dot={dot:.6})"
            );
        }
        h_prev_sf = h_cur_sf;
    }
}
