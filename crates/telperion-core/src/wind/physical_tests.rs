use super::{BodyMotion, FractureKind, GroundPlane, LimbPose, WindSolver};
use crate::{mesh, presets::Preset};

fn oak_mesh(age: f64) -> mesh::TreeMesh {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = age;
    mesh::drawn(&oak).expect("oak drawn")
}

fn solver_for(built: &mesh::TreeMesh) -> WindSolver {
    let mut s = WindSolver::default();
    s.set_tree(&built.curve, built.motion, built.bounds, None, None);
    s
}

fn pose_bits(s: &WindSolver) -> Vec<u32> {
    s.poses()
        .iter()
        .flat_map(|p| [p.base_rest, p.base_world, p.base_quat, p.dir, p.bend])
        .flatten()
        .map(f32::to_bits)
        .collect()
}

fn bend_angle_deg(p: &LimbPose) -> f32 {
    let [bx, by, bz, _] = p.bend;
    (bx * bx + by * by + bz * bz).sqrt().to_degrees()
}

#[test]
fn r1_default_stationary_body_motion_is_bit_identical() {
    let built = oak_mesh(20.0);
    let mut plain = solver_for(&built);
    let mut with_default = solver_for(&built);
    with_default
        .set_body_motion([0.0, 0.0, 0.0, 1.0], [0.0; 3], [0.0; 3], [0.0; 3])
        .unwrap();

    for step in 1..=180 {
        let t = step as f32 / 60.0;
        plain.advance(t, 0.7, 0.4, 0.5);
        with_default.advance(t, 0.7, 0.4, 0.5);
    }
    assert_eq!(pose_bits(&plain), pose_bits(&with_default));
}

#[test]
fn r1_impact_deceleration_whips_upper_branches_and_rebounds_elastically() {
    let built = oak_mesh(20.0);
    let mut solver = solver_for(&built);
    assert!(solver.limb_count() > 4);

    // Tree tilted 90 deg around Z (so tree-local +Y lies along world +X, world +Y is local +X).
    let half = std::f32::consts::FRAC_PI_4;
    let q_w2l = [0.0, 0.0, half.sin(), half.cos()];

    // Slam into terrain: strong upward deceleration in world +Y -> local +X, plus angular stop.
    solver
        .set_body_motion(q_w2l, [45.0, 0.0, 0.0], [0.0, 0.0, -1.5], [0.0, 0.0, 22.0])
        .unwrap();

    let mut peak_upper_deg = 0.0f32;
    for step in 1..=30 {
        solver.advance(step as f32 / 60.0, 0.0, 0.0, 0.0);
        for i in 1..solver.limb_count() {
            peak_upper_deg = peak_upper_deg.max(bend_angle_deg(&solver.poses()[i]));
        }
    }
    assert!(
        peak_upper_deg > 5.0,
        "impact deceleration must visibly whip upper branches (> 5 deg), got {peak_upper_deg:.2} deg"
    );

    // After impact pulse stops, hold static upright and verify elastic rebound & damping.
    solver
        .set_body_motion([0.0, 0.0, 0.0, 1.0], [0.0; 3], [0.0; 3], [0.0; 3])
        .unwrap();
    let sample_limb = (1..solver.limb_count())
        .max_by(|&a, &b| {
            bend_angle_deg(&solver.poses()[a]).total_cmp(&bend_angle_deg(&solver.poses()[b]))
        })
        .unwrap();
    let initial_bend = solver.poses()[sample_limb].bend;
    let mut saw_reversal = false;
    for step in 31..=300 {
        solver.advance(step as f32 / 60.0, 0.0, 0.0, 0.0);
        let cur = solver.poses()[sample_limb].bend;
        let dot = cur[0] * initial_bend[0] + cur[1] * initial_bend[1] + cur[2] * initial_bend[2];
        if dot < 0.0 {
            saw_reversal = true;
        }
    }
    let settled_deg = bend_angle_deg(&solver.poses()[sample_limb]);
    assert!(
        saw_reversal || settled_deg < peak_upper_deg * 0.25,
        "whipped limb must rebound and damp toward rest (peak={peak_upper_deg:.2}, end={settled_deg:.2})"
    );
}

#[test]
fn r1_invalid_body_motion_is_refused_without_mutating_state() {
    let built = oak_mesh(15.0);
    let mut solver = solver_for(&built);
    let valid = BodyMotion::new([0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0; 3], [0.0; 3]).unwrap();
    solver
        .set_body_motion(
            valid.world_to_local_quat,
            valid.linear_accel_local,
            valid.angular_vel_local,
            valid.angular_accel_local,
        )
        .unwrap();

    assert!(solver
        .set_body_motion([0.0, 0.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [0.0; 3])
        .is_err());
    assert!(solver
        .set_body_motion(
            [0.0, 0.0, 0.0, 1.0],
            [f32::NAN, 0.0, 0.0],
            [0.0; 3],
            [0.0; 3]
        )
        .is_err());
    assert_eq!(solver.body_motion(), valid);
}

#[test]
fn r2_ground_planes_bend_underside_branches_away_from_sloped_terrain() {
    let built = oak_mesh(20.0);
    let mut with_ground = solver_for(&built);
    let mut free_air = solver_for(&built);

    // Pick an above-ground primary bough (excluding rigid surface roots at y <= 0.2 m)
    // and place a sloped terrain plane slicing through its underside in local tree coordinates.
    let target_limb = (1..with_ground.limb_count())
        .filter(|&i| {
            let info = with_ground.limb_info(i as u32).unwrap();
            info.order == 1 && info.pivot[1] > 0.2
        })
        .max_by(|&a, &b| {
            let la = with_ground.limb_info(a as u32).unwrap();
            let lb = with_ground.limb_info(b as u32).unwrap();
            la.length.total_cmp(&lb.length)
        })
        .expect("oak has primary boughs");
    let info = with_ground.limb_info(target_limb as u32).unwrap();
    let tip_rest = [
        info.pivot[0] + info.dir[0] * info.length,
        info.pivot[1] + info.dir[1] * info.length,
        info.pivot[2] + info.dir[2] * info.length,
    ];
    // Construct a sloped terrain plane slicing through the bough midpoint (`s = 0.55`) with normal
    // pointing orthogonal to `info.dir` and slightly back toward the pivot so the trunk/pivot stay
    // in free space while the outer half penetrates the hillside regardless of branch pitch.
    let up = if info.dir[1].abs() < 0.9 {
        [0.0f32, 1.0, 0.0]
    } else {
        [1.0f32, 0.0, 0.0]
    };
    let dot_ud = up[0] * info.dir[0] + up[1] * info.dir[1] + up[2] * info.dir[2];
    let raw_perp = [
        up[0] - dot_ud * info.dir[0],
        up[1] - dot_ud * info.dir[1],
        up[2] - dot_ud * info.dir[2],
    ];
    let perp_len =
        (raw_perp[0] * raw_perp[0] + raw_perp[1] * raw_perp[1] + raw_perp[2] * raw_perp[2]).sqrt();
    let perp = [
        raw_perp[0] / perp_len - 0.65 * info.dir[0],
        raw_perp[1] / perp_len - 0.65 * info.dir[1],
        raw_perp[2] / perp_len - 0.65 * info.dir[2],
    ];
    let plane_pt = [
        info.pivot[0] + info.dir[0] * (info.length * 0.55),
        info.pivot[1] + info.dir[1] * (info.length * 0.55),
        info.pivot[2] + info.dir[2] * (info.length * 0.55),
    ];
    let plane = GroundPlane::new(plane_pt, perp, 1.5, 0.4).expect("valid ground plane");
    with_ground.apply_ground_planes(&[plane]);

    for step in 1..=90 {
        let t = step as f32 / 60.0;
        with_ground.advance(t, 0.0, 0.0, 0.0);
        free_air.advance(t, 0.0, 0.0, 0.0);
    }

    let deg = bend_angle_deg(&with_ground.poses()[target_limb]);
    assert!(
        deg > 5.0,
        "penetrating branch must visibly bend against sloped ground (> 5 deg), got {deg:.2} deg"
    );
    assert_eq!(bend_angle_deg(&free_air.poses()[target_limb]), 0.0);

    // Deformed tip moves strictly along the plane's outward normal and clears the plane
    // with zero sustained clipping after 600 frames at 60 Hz.
    for step in 91..=600 {
        with_ground.advance(step as f32 / 60.0, 0.0, 0.0, 0.0);
    }
    let (deformed_tip, _) = with_ground.poses()[target_limb].deform(tip_rest);
    let n = plane.normal();
    let pt = plane.point();
    let dist_before =
        (tip_rest[0] - pt[0]) * n[0] + (tip_rest[1] - pt[1]) * n[1] + (tip_rest[2] - pt[2]) * n[2];
    let dist_after = (deformed_tip[0] - pt[0]) * n[0]
        + (deformed_tip[1] - pt[1]) * n[1]
        + (deformed_tip[2] - pt[2]) * n[2];
    let r_tip = info.radius * 0.5;
    assert!(
        dist_after > dist_before + 0.05 && dist_after >= r_tip - 0.002,
        "ground contact must lift tip clear of terrain (before={dist_before:.3}, after={dist_after:.4}, r_tip={r_tip:.4})"
    );

    // Invalid ground planes refused.
    assert!(GroundPlane::new([0.0; 3], [0.0; 3], 1.0, 0.3).is_err());
    assert!(GroundPlane::new([0.0; 3], [0.0, 1.0, 0.0], 0.0, 0.3).is_err());
    assert!(GroundPlane::new([0.0; 3], [0.0, 1.0, 0.0], 1.0, -0.1).is_err());
}

#[test]
fn r3_progressive_chopping_shudders_weakens_fractures_and_feeds_growth_session_cut() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let mut session = mesh::GrowthSession::begin(oak).expect("session begin");
    session.grow_to(14.0).expect("grow to 14");
    let (built, _rig) = session
        .mesh_with_detail(14.0, crate::Detail::FULL, None)
        .expect("mesh at 14");

    let mut solver = solver_for(&built);
    let mut undamaged = solver_for(&built);

    // Pick a primary bough with at least one simulated child attached distal to the 0.25 cut.
    let (bough_id, child_id) = (1..solver.limb_count() as u32)
        .filter_map(|id| {
            let info = solver.limb_info(id).unwrap();
            if info.order != 1 {
                return None;
            }
            let child = (0..solver.limb_count() as u32).find(|&c| {
                let ci = solver.limb_info(c).unwrap();
                if ci.parent != id {
                    return false;
                }
                let proj = (ci.pivot[0] - info.pivot[0]) * info.dir[0]
                    + (ci.pivot[1] - info.pivot[1]) * info.dir[1]
                    + (ci.pivot[2] - info.pivot[2]) * info.dir[2];
                proj > 0.25 * info.length
            })?;
            Some((id, child))
        })
        .next()
        .expect("oak has a bough with a child distal to the 0.25 cut");
    let info = solver.limb_info(bough_id).unwrap();
    let sec = solver.limb_section(bough_id, 0.25).unwrap();
    let r_seg = sec.radius;
    let bite_per_hit = (2.0 * r_seg) * 0.4; // 3 strikes to sever (>= 1.0)

    // Strike direction roughly perpendicular to the bough.
    let strike_dir = if info.dir[1].abs() < 0.8 {
        [0.0, -1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };

    // Hit 1: shudders branch & child in calm, does not fracture yet.
    let hit1 = solver
        .apply_strike(bough_id, 0.25, strike_dir, 40.0, bite_per_hit)
        .expect("hit 1");
    assert!(!hit1.fractured);
    assert!(hit1.cut_depth > 0.35 && hit1.cut_depth < 0.45);
    assert!(hit1.stiffness_factor < 0.5);
    assert!(solver.take_fractures().is_empty());

    let mut max_shudder_bough = 0.0f32;
    let mut max_shudder_child = 0.0f32;
    for step in 1..=20 {
        solver.advance(step as f32 / 60.0, 0.0, 0.0, 0.0);
        max_shudder_bough =
            max_shudder_bough.max(bend_angle_deg(&solver.poses()[bough_id as usize]));
        max_shudder_child =
            max_shudder_child.max(bend_angle_deg(&solver.poses()[child_id as usize]));
    }
    assert!(
        max_shudder_bough > 0.5 && max_shudder_child > 0.5,
        "hit 1 must visibly shudder struck bough ({max_shudder_bough:.2} deg) and child ({max_shudder_child:.2} deg)"
    );

    // Hit 2: deepens cut, further weakens EI -> larger deflection under same steady wind than undamaged twin.
    let hit2 = solver
        .apply_strike(bough_id, 0.25, strike_dir, 25.0, bite_per_hit)
        .expect("hit 2");
    assert!(!hit2.fractured);
    assert!(hit2.cut_depth > hit1.cut_depth);
    assert!(hit2.stiffness_factor < hit1.stiffness_factor);

    for step in 21..=140 {
        let t = step as f32 / 60.0;
        solver.advance(t, 0.4, 0.0, 0.0);
        undamaged.advance(t, 0.4, 0.0, 0.0);
    }
    let notched_deg = bend_angle_deg(&solver.poses()[bough_id as usize]);
    let intact_deg = bend_angle_deg(&undamaged.poses()[bough_id as usize]);
    assert!(
        notched_deg > intact_deg * 1.3,
        "notched limb must deflect noticeably more than intact twin (notched={notched_deg:.2}, intact={intact_deg:.2})"
    );

    // Hit 3: reaches >= 1.0 -> emits structured BranchSever FractureEvent.
    let hit3 = solver
        .apply_strike(bough_id, 0.25, strike_dir, 40.0, bite_per_hit)
        .expect("hit 3");
    assert!(hit3.fractured);
    assert_eq!(hit3.cut_depth, 1.0);
    assert!(solver.damage_state().is_severed(bough_id));
    assert!(solver.damage_state().is_severed(child_id));

    let events = solver.take_fractures();
    assert_eq!(events.len(), 1);
    let ev = &events[0];
    assert_eq!(ev.kind, FractureKind::BranchSever);
    assert_eq!(ev.limb_id, bough_id);
    assert!(ev.severed_limbs.contains(&bough_id));
    assert!(ev.severed_limbs.contains(&child_id));

    // Apply the emitted cut_region directly to the standing GrowthSession and verify regrowth.
    let outcome = session.cut(&ev.cut_region).expect("session cut succeeds");
    assert!(
        outcome.severed >= 1,
        "emitted branch cut_region must sever real wood in GrowthSession, got {outcome:?}"
    );
    let post_cut_leaf_area = session.crown_summary().leaf_area;
    session.grow_to(17.0).expect("grow 3 years after prune");
    let regrown_leaf_area = session.crown_summary().leaf_area;
    assert!(
        regrown_leaf_area > post_cut_leaf_area,
        "tree must regrow foliage after pruning cut ({post_cut_leaf_area:.2} -> {regrown_leaf_area:.2})"
    );
}

#[test]
fn r3_trunk_felling_emits_trunk_fell_above_buttress_stump() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 15.0;
    let mut session = mesh::GrowthSession::begin(oak).expect("session begin");
    session.grow_to(12.0).expect("grow to 12");
    let (built, _) = session
        .mesh_with_detail(12.0, crate::Detail::FULL, None)
        .expect("mesh at 12");
    let mut solver = solver_for(&built);

    let trunk_info = solver.limb_info(0).expect("trunk limb 0");
    assert!(trunk_info.is_trunk);
    let full_cut = trunk_info.radius * 2.5;
    let res = solver
        .apply_strike(0, 0.02, [1.0, 0.0, 0.0], 80.0, full_cut)
        .expect("fell trunk");
    assert!(res.fractured);

    let events = solver.take_fractures();
    assert_eq!(events.len(), 1);
    let ev = &events[0];
    assert_eq!(ev.kind, FractureKind::TrunkFell);
    assert!(
        ev.cut_point[1] >= 0.15,
        "trunk fell plane must sit cleanly above the rooted buttress stump, got y={}",
        ev.cut_point[1]
    );
    // All goes but a limb that leaves the trunk below the cut, on the stump.
    for limb in 0..solver.limb_count() as u32 {
        let mut foot = solver.limb_info(limb).unwrap();
        while foot.parent != 0 && !foot.is_trunk {
            foot = solver.limb_info(foot.parent).unwrap();
        }
        let above = foot.is_trunk || foot.pivot[1] >= ev.cut_point[1];
        assert_eq!(ev.severed_limbs.contains(&limb), above, "limb {limb}");
    }

    let outcome = session.cut(&ev.cut_region).expect("trunk cut on session");
    assert!(outcome.severed >= 1 && outcome.removed_segments >= 1);

    // Invalid strikes refused cleanly.
    assert!(solver
        .apply_strike(9999, 0.5, [1.0, 0.0, 0.0], 10.0, 0.01)
        .is_err());
    assert!(solver
        .apply_strike(0, 1.5, [1.0, 0.0, 0.0], 10.0, 0.01)
        .is_err());
    assert!(solver
        .apply_strike(0, 0.5, [0.0, 0.0, 0.0], 10.0, 0.01)
        .is_err());
    assert!(solver
        .apply_strike(0, 0.5, [1.0, 0.0, 0.0], -5.0, 0.01)
        .is_err());
}

#[test]
fn r3_real_curve_radius_attachment_filtering_and_no_duplicate_sever_emission() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.skeleton.seed = 42;
    oak.age = 22.0;
    let mut session = mesh::GrowthSession::begin(oak).expect("session begin");
    session.grow_to(14.0).expect("grow to 14");
    let (built, _) = session
        .mesh_with_detail(14.0, crate::Detail::FULL, None)
        .expect("mesh at 14");
    let mut solver = solver_for(&built);

    // Real curve radius tapers strongly from base to tip on the trunk.
    let base_sec = solver.limb_section(0, 0.05).unwrap();
    let tip_sec = solver.limb_section(0, 0.95).unwrap();
    assert!(
        tip_sec.radius < base_sec.radius * 0.6,
        "real curve radius must reflect true taper (base={}, tip={})",
        base_sec.radius,
        tip_sec.radius
    );

    // Sever primary bough 1 first, then fell the trunk above it: previously severed limbs
    // must NOT be emitted a second time in the TrunkFell event!
    let b1_sec = solver.limb_section(1, 0.25).unwrap();
    let r1 = solver
        .apply_strike(1, 0.25, [0.0, -1.0, 0.0], 30.0, b1_sec.radius * 2.5)
        .unwrap();
    assert!(r1.fractured);
    let ev1 = solver.take_fractures();
    assert_eq!(ev1.len(), 1);
    let first_set: std::collections::HashSet<u32> = ev1[0].severed_limbs.iter().copied().collect();

    // Now chop trunk halfway up (chord_s = 0.6): low branches attached below the cut stay standing,
    // and previously severed limbs from bough 1 are excluded!
    let t_sec = solver.limb_section(0, 0.6).unwrap();
    let r2 = solver
        .apply_strike(0, 0.6, [1.0, 0.0, 0.0], 60.0, t_sec.radius * 2.5)
        .unwrap();
    assert!(r2.fractured);
    let ev2 = solver.take_fractures();
    assert_eq!(ev2.len(), 1);
    assert_eq!(ev2[0].kind, FractureKind::TrunkFell);
    for &lid in &ev2[0].severed_limbs {
        assert!(
            !first_set.contains(&lid),
            "previously severed limb {lid} must not be re-emitted on subsequent trunk fell"
        );
    }

    // Interior collar stub (limb 11, coincident with trunk axis) must never accidentally
    // sever the trunk or fail `GrowthSession::cut`.
    if 11 < solver.limb_count() {
        let mut s_copy = Preset::OregonWhiteOak.parameters();
        s_copy.skeleton.seed = 42;
        s_copy.age = 22.0;
        let mut sess = mesh::GrowthSession::begin(s_copy).unwrap();
        sess.grow_to(14.0).unwrap();
        let pre_leaf = sess.crown_summary().leaf_area;
        let (m, _) = sess
            .mesh_with_detail(14.0, crate::Detail::FULL, None)
            .unwrap();
        let mut w = solver_for(&m);
        let sec = w.limb_section(11, 0.5).unwrap();
        w.apply_strike(11, 0.5, [0.0, -1.0, 0.0], 20.0, sec.radius * 3.0)
            .unwrap();
        let evs = w.take_fractures();
        assert_eq!(evs.len(), 1);
        let _out = sess
            .cut(&evs[0].cut_region)
            .expect("interior stub cut must not reject or wipe tree");
        let post_leaf = sess.crown_summary().leaf_area;
        assert!(
            post_leaf > pre_leaf * 0.9,
            "interior stub cut must not wipe trunk/crown (leaf {pre_leaf:.2}->{post_leaf:.2})"
        );
    }

    // Real outward structural primary boughs cleanly sever local wood
    // without clipping the trunk or destroying the rest of the crown.
    let structural_boughs: Vec<u32> = {
        let mut s_probe = Preset::OregonWhiteOak.parameters();
        s_probe.skeleton.seed = 42;
        s_probe.age = 22.0;
        let mut sess = mesh::GrowthSession::begin(s_probe).unwrap();
        sess.grow_to(14.0).unwrap();
        let (m, _) = sess
            .mesh_with_detail(14.0, crate::Detail::FULL, None)
            .unwrap();
        let w = solver_for(&m);
        let n = w.poses().len() as u32;
        (1..n)
            .filter(|&id| {
                w.limb_info(id).is_some_and(|info| {
                    info.order == 1
                        && info.pivot[1] > 0.2
                        && info.length >= 0.7
                        && info.dir[0].hypot(info.dir[2]) * info.length >= 0.35
                        && (1..n).any(|cid| w.limb_info(cid).is_some_and(|c| c.parent == id))
                })
            })
            .take(6)
            .collect()
    };
    assert!(
        structural_boughs.len() >= 3,
        "expected >=3 outward structural primary boughs, got {structural_boughs:?}"
    );
    for limb_id in structural_boughs {
        let mut s_copy = Preset::OregonWhiteOak.parameters();
        s_copy.skeleton.seed = 42;
        s_copy.age = 22.0;
        let mut sess = mesh::GrowthSession::begin(s_copy).unwrap();
        sess.grow_to(14.0).unwrap();
        let pre_leaf = sess.crown_summary().leaf_area;
        let (m, _) = sess
            .mesh_with_detail(14.0, crate::Detail::FULL, None)
            .unwrap();
        let mut w = solver_for(&m);
        let sec = w.limb_section(limb_id, 0.4).unwrap();
        w.apply_strike(limb_id, 0.4, [0.0, -1.0, 0.0], 25.0, sec.radius * 3.0)
            .unwrap();
        let evs = w.take_fractures();
        assert_eq!(evs.len(), 1);
        let out = sess
            .cut(&evs[0].cut_region)
            .expect("structural bough cut must succeed");
        let post_leaf = sess.crown_summary().leaf_area;
        assert!(
            out.severed >= 1 && post_leaf > pre_leaf * 0.25 && post_leaf < pre_leaf,
            "limb {limb_id} cut must sever local bough without wiping crown (out={out:?}, leaf {pre_leaf:.2}->{post_leaf:.2})"
        );
    }
}

#[test]
fn isolate_limbs_detaches_subtree_from_hidden_ancestors() {
    let built = oak_mesh(16.0);
    let mut isolated = solver_for(&built);
    let mut full = solver_for(&built);

    // Sever the longest bough to get its exact detached subtree.
    let boughs = (1..full.own).filter(|&i| full.limbs[i].parent == 0);
    let long = |i: &usize| 1.0 / full.limbs[*i].inv_len;
    let bough = boughs.max_by(|a, b| long(a).total_cmp(&long(b))).unwrap();
    let id = bough as u32;
    let sec = isolated.limb_section(id, 0.25).unwrap();
    isolated
        .apply_strike(id, 0.25, [0.0, -1.0, 0.0], 20.0, sec.radius * 3.0)
        .unwrap();
    let evs = isolated.take_fractures();
    assert_eq!(evs.len(), 1);
    let detached = &evs[0].severed_limbs;
    assert!(detached.contains(&id));

    // Create a clean solver isolated to the detached subtree and advance under strong wind.
    let mut piece = solver_for(&built);
    piece
        .isolate_limbs(detached, Some((id, 0.25)))
        .expect("isolate_limbs");
    assert_eq!(piece.limb_info(id).unwrap().parent, u32::MAX);

    for step in 1..=90 {
        let t = step as f32 / 60.0;
        piece.advance(t, 0.85, 0.0, 0.6);
        full.advance(t, 0.85, 0.0, 0.6);
    }

    // Hidden trunk (0) stays completely frozen at rest on the detached piece,
    // while the detached root stays anchored at its cut pivot (no ancestor drift)
    // and still sways physically on its own!
    assert_eq!(bend_angle_deg(&piece.poses()[0]), 0.0);
    assert!(bend_angle_deg(&full.poses()[0]) > 0.01);
    let root_pose = piece.poses()[bough];
    assert_eq!(root_pose.base_world[0], root_pose.base_rest[0]);
    assert_eq!(root_pose.base_world[1], root_pose.base_rest[1]);
    assert_eq!(root_pose.base_world[2], root_pose.base_rest[2]);
    assert_eq!(root_pose.base_quat, [0.0, 0.0, 0.0, 1.0]);
    assert!(
        bend_angle_deg(&root_pose) > 0.5,
        "detached root limb must still sway physically"
    );

    // Exact S4 repro: sever limb 1 at s = 0.75 on seed-42 age-14 oak and place a contact
    // sphere behind the cut plane (at original s = 0.25). Removed proximal wood must produce 0 bend!
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.skeleton.seed = 42;
    oak.age = 22.0;
    let mut sess = mesh::GrowthSession::begin(oak).unwrap();
    sess.grow_to(14.0).unwrap();
    let (m14, _) = sess
        .mesh_with_detail(14.0, crate::Detail::FULL, None)
        .unwrap();
    let mut s14 = solver_for(&m14);
    let behind_pt = s14.limb_section(1, 0.25).unwrap().position;
    let cut_sec = s14.limb_section(1, 0.75).unwrap();
    s14.apply_strike(1, 0.75, [0.0, -1.0, 0.0], 20.0, cut_sec.radius * 3.0)
        .unwrap();
    let evs75 = s14.take_fractures();
    assert_eq!(evs75.len(), 1);
    let mut detached75 = solver_for(&m14);
    detached75
        .isolate_limbs(&evs75[0].severed_limbs, Some((1, 0.75)))
        .unwrap();
    let ghost_contact = super::Contact::new(behind_pt, 0.12, [0.0, 5.0, 0.0]).unwrap();
    detached75.set_contacts(&[ghost_contact]);
    for step in 1..=60 {
        detached75.advance(step as f32 / 60.0, 0.0, 0.0, 0.0);
    }
    assert_eq!(
        bend_angle_deg(&detached75.poses()[1]),
        0.0,
        "contact behind the cut plane must not bend truncated detached limb"
    );

    // Exact S10 repro: full-profile pick_limb selects trunk 0 @ 0.95 and bough 2 @ 0.10.
    let mut picker = solver_for(&m14);
    picker.advance(0.0, 0.0, 0.0, 0.0);
    let p_t95 = picker.limb_section(0, 0.95).unwrap().position;
    let (id_t95, s_t95) = picker.pick_limb(p_t95, None).unwrap();
    assert_eq!(id_t95, 0, "trunk 0 @ 0.95 must pick trunk 0");
    assert!((s_t95 - 0.95).abs() < 0.02);
    let p_b2 = picker.limb_section(2, 0.10).unwrap().position;
    let (id_b2, s_b2) = picker.pick_limb(p_b2, None).unwrap();
    assert_eq!(id_b2, 2, "bough 2 @ 0.10 must pick bough 2");
    assert!((s_b2 - 0.10).abs() < 0.02);

    // Exact S17 repro: collar cuts on limb 2 at s = 0.00, 0.005, 0.01, 0.02 must sever real wood.
    for collar_s in [0.0f32, 0.005, 0.01, 0.02] {
        let mut o = Preset::OregonWhiteOak.parameters();
        o.skeleton.seed = 42;
        o.age = 22.0;
        let mut sc = mesh::GrowthSession::begin(o).unwrap();
        sc.grow_to(14.0).unwrap();
        let pre_leaf = sc.crown_summary().leaf_area;
        let (mc, _) = sc
            .mesh_with_detail(14.0, crate::Detail::FULL, None)
            .unwrap();
        let mut wc = solver_for(&mc);
        let r = wc.limb_section(2, collar_s).unwrap().radius;
        wc.apply_strike(2, collar_s, [0.0, -1.0, 0.0], 25.0, r * 3.0)
            .unwrap();
        let evs = wc.take_fractures();
        assert_eq!(evs.len(), 1);
        let out = sc.cut(&evs[0].cut_region).unwrap();
        let post_leaf = sc.crown_summary().leaf_area;
        assert!(
            out.severed >= 1 && out.removed_segments >= 1 && post_leaf > pre_leaf * 0.4,
            "limb 2 collar cut @ s={collar_s} must sever real wood without wiping trunk (out={out:?}, leaf {pre_leaf:.2}->{post_leaf:.2})"
        );
    }

    // Exact S4 repro (collar & stump cut alignment):
    // (a) Limb 2 struck at s=0 emits adjusted effective chord_s matching cut_point; a contact
    //     placed behind the emitted cut plane produces 0.0 deg bend on the isolated piece.
    let mut s_l2 = solver_for(&m14);
    let r_l2 = s_l2.limb_section(2, 0.0).unwrap().radius;
    s_l2.apply_strike(2, 0.0, [0.0, -1.0, 0.0], 20.0, r_l2 * 3.0)
        .unwrap();
    let ev_l2 = &s_l2.take_fractures()[0];
    assert!(ev_l2.chord_s > 0.0, "collar cut must emit adjusted chord_s");
    let mut det_l2 = solver_for(&m14);
    det_l2
        .isolate_limbs(&ev_l2.severed_limbs, Some((2, ev_l2.chord_s)))
        .unwrap();
    let piv2 = det_l2.limb_info(2).unwrap().pivot;
    let piv_err = ((piv2[0] - ev_l2.cut_point[0]).powi(2)
        + (piv2[1] - ev_l2.cut_point[1]).powi(2)
        + (piv2[2] - ev_l2.cut_point[2]).powi(2))
    .sqrt();
    assert!(
        piv_err < 1e-4,
        "isolated collar pivot must match emitted cut_point (err={piv_err})"
    );
    let orig_base2 = s_l2.limb_section(2, 0.01).unwrap().position;
    det_l2.set_contacts(&[super::Contact::new(orig_base2, 0.02, [0.0, 5.0, 0.0]).unwrap()]);
    for step in 1..=60 {
        det_l2.advance(step as f32 / 60.0, 0.0, 0.0, 0.0);
    }
    assert_eq!(bend_angle_deg(&det_l2.poses()[2]), 0.0);

    // (b) Trunk 0 struck at s=0 lifts effective chord_s to the 0.15 m stump plane.
    let mut s_t0 = solver_for(&m14);
    let r_t0 = s_t0.limb_section(0, 0.0).unwrap().radius;
    s_t0.apply_strike(0, 0.0, [1.0, 0.0, 0.0], 60.0, r_t0 * 3.0)
        .unwrap();
    let ev_t0 = &s_t0.take_fractures()[0];
    assert!(ev_t0.chord_s > 0.0 && ev_t0.cut_point[1] >= 0.15);
    let mut det_t0 = solver_for(&m14);
    det_t0
        .isolate_limbs(&ev_t0.severed_limbs, Some((0, ev_t0.chord_s)))
        .unwrap();
    assert!(
        (det_t0.limb_info(0).unwrap().pivot[1] - ev_t0.cut_point[1]).abs() < 1e-4,
        "felled trunk pivot must start right at the stump cut plane"
    );

    // Exact S18 repro: isolating trunk 0 at s=0.6 must clear negative ground-anchor pose marker
    // so parent.deform(child.pivot) matches child.base_world exactly after 90 wind frames.
    let mut s_t60 = solver_for(&m14);
    let r_t60 = s_t60.limb_section(0, 0.6).unwrap().radius;
    s_t60
        .apply_strike(0, 0.6, [1.0, 0.0, 0.0], 60.0, r_t60 * 3.0)
        .unwrap();
    let ev_t60 = &s_t60.take_fractures()[0];
    let mut det_t60 = solver_for(&m14);
    det_t60
        .isolate_limbs(&ev_t60.severed_limbs, Some((0, ev_t60.chord_s)))
        .unwrap();
    assert!(det_t60.poses()[0].dir[3] >= 0.0);
    for step in 1..=90 {
        det_t60.advance(step as f32 / 60.0, 0.75, 0.0, 0.5);
    }
    for &cid in &[3u32, 4u32, 6u32] {
        if !ev_t60.severed_limbs.contains(&cid) {
            continue;
        }
        let child_pivot = det_t60.limb_info(cid).unwrap().pivot;
        let (parent_eval, _) = det_t60.poses()[0].deform(child_pivot);
        let child_world = det_t60.poses()[cid as usize].base_world;
        let gap = ((parent_eval[0] - child_world[0]).powi(2)
            + (parent_eval[1] - child_world[1]).powi(2)
            + (parent_eval[2] - child_world[2]).powi(2))
        .sqrt();
        assert!(
            gap < 1e-4,
            "detached trunk pose must match child {cid} collar exactly (gap={gap:.5} m)"
        );
    }

    // Invalid isolate calls are refused.
    assert!(piece.isolate_limbs(&[], None).is_err());
    assert!(piece.isolate_limbs(&[99999], None).is_err());
}
