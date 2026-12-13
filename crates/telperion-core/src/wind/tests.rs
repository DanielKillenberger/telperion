use super::*;
use crate::{mesh, presets::Preset};

fn eval_limb_cpu(pos: V3, pose: &LimbPose) -> (V3, Quat) {
    let (p, q) = pose.deform([pos.0, pos.1, pos.2]);
    (V3(p[0], p[1], p[2]), Quat(q[0], q[1], q[2], q[3]))
}

#[test]
fn real_tree_sways_downwind_with_heavy_trunk_and_seamless_collars() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let built = mesh::drawn(&oak).expect("oak drawn");

    let mut solver = WindSolver::default();
    solver.set_tree(
        &built.curve,
        built.motion,
        built.bounds,
        Some(&built.foliage.instances),
        built.organ.as_ref().map(|o| &o.instances),
    );
    assert!(
        solver.pending_foliage.is_some(),
        "mapping stays lazy while calm"
    );

    // Advance 3 seconds of steady+gusty +X wind at 60 Hz.
    let dt = 1.0 / 60.0;
    for step in 1..=180 {
        solver.advance(step as f32 * dt, 0.75, 0.0, 0.5);
    }

    let poses = solver.poses();
    assert!(!poses.is_empty() && poses.len() <= MAX_LIMBS);
    assert_eq!(solver.run_to_limb().len(), built.curve.runs.len());

    // Trunk root stays bolted to the ground and bends downwind (+X), never upwind.
    let trunk_run = &built.curve.runs[0];
    let trunk_limb = solver.run_to_limb()[0] as usize;
    let trunk_pts = built.curve.run_points(trunk_run);
    let root_p = trunk_pts.first().unwrap().centre;
    let tip_p = trunk_pts.last().unwrap().centre;
    let root_v = V3(root_p.x as f32, root_p.y as f32, root_p.z as f32);
    let tip_v = V3(tip_p.x as f32, tip_p.y as f32, tip_p.z as f32);
    let (root_w, _) = eval_limb_cpu(root_v, &poses[trunk_limb]);
    let (tip_w, _) = eval_limb_cpu(tip_v, &poses[trunk_limb]);
    assert!(
        root_w.sub(root_v).len() < 1e-4,
        "trunk base must stay anchored to the ground"
    );
    assert!(
        tip_w.0 - tip_v.0 > 0.01,
        "trunk tip should lean downwind (+X), got dx={}",
        tip_w.0 - tip_v.0
    );

    // Rigid length preservation: bent trunk chord matches rest chord length.
    let rest_len = tip_v.sub(root_v).len();
    let bent_len = tip_w.sub(root_w).len();
    assert!(
        (bent_len - rest_len).abs() < 0.02,
        "rigid cantilever rotation must preserve wood length (rest={rest_len}, bent={bent_len})"
    );

    // Heavy trunk has slower natural frequency than slender outer twigs.
    let trunk_w0 = solver.limbs[0].omega0;
    let max_twig_w0 = solver.limbs.iter().map(|l| l.omega0).fold(0.0f32, f32::max);
    assert!(
        trunk_w0 < 1.7 && max_twig_w0 > trunk_w0 * 2.0,
        "trunk must be much heavier/slower than outer twigs (trunk={trunk_w0}, twig={max_twig_w0})"
    );

    // Exact collar continuity across every single parent-child fork on the tree.
    for (i, limb) in solver.limbs.iter().enumerate() {
        if limb.parent != u32::MAX {
            let (parent_at_collar, _) = eval_limb_cpu(limb.pivot, &poses[limb.parent as usize]);
            let child_at_collar = V3(
                poses[i].base_world[0],
                poses[i].base_world[1],
                poses[i].base_world[2],
            );
            let gap = parent_at_collar.sub(child_at_collar).len();
            assert!(gap < 1e-4, "limb {i} collar gap too large: {gap} m");
        }
    }

    let pose_count = poses.len();
    // Lazy foliage mapping resolves every leaf to a valid run index.
    let (f_map, _) = solver.take_lazy_maps();
    let f_map = f_map.expect("foliage map produced once lazily");
    assert_eq!(f_map.len(), built.foliage.instances.len());
    assert!(f_map.iter().all(|&r| (r as usize) < pose_count));
    assert!(
        solver.take_lazy_maps().0.is_none(),
        "lazy map only computed once"
    );

    // Resetting wind restores exact zero bend.
    assert!(solver.reset());
    assert!(solver
        .poses()
        .iter()
        .all(|p| p.bend == [0.0; 4] && p.base_quat == [0.0, 0.0, 0.0, 1.0]));
}

#[test]
fn wind_shows_measurable_heavy_sway_across_species_and_gust_envelope() {
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::SilverBirch,
        Preset::DatePalm,
    ] {
        let mut family = preset.parameters();
        family.age = 20.0;
        let built = mesh::drawn(&family).expect("preset drawn");
        let mut solver = WindSolver::default();
        solver.set_tree(
            &built.curve,
            built.motion,
            built.bounds,
            Some(&built.foliage.instances),
            built.organ.as_ref().map(|o| &o.instances),
        );
        let dt = 1.0 / 60.0;
        let mut min_trunk_dx = f32::INFINITY;
        let mut max_trunk_dx = f32::NEG_INFINITY;
        let mut max_limb_rad = 0.0f32;
        // Pick the highest trunk point (works whether the trunk is one run or stacked segments).
        let (top_run, tip_v) = built
            .curve
            .runs
            .iter()
            .enumerate()
            .filter(|(_, r)| r.trunk)
            .map(|(ri, r)| {
                let p = built.curve.run_points(r).last().unwrap().centre;
                (ri, V3(p.x as f32, p.y as f32, p.z as f32))
            })
            .max_by(|a, b| a.1 .1.total_cmp(&b.1 .1))
            .unwrap();
        // Also measure the furthest outer crown tip (boughs + twigs).
        let (outer_run, outer_v) = built
            .curve
            .runs
            .iter()
            .enumerate()
            .map(|(ri, r)| {
                let p = built.curve.run_points(r).last().unwrap().centre;
                (ri, V3(p.x as f32, p.y as f32, p.z as f32))
            })
            .max_by(|a, b| {
                let ra = a.1 .0 * a.1 .0 + a.1 .2 * a.1 .2;
                let rb = b.1 .0 * b.1 .0 + b.1 .2 * b.1 .2;
                ra.total_cmp(&rb)
            })
            .unwrap();
        let top_limb = solver.run_to_limb()[top_run] as usize;
        let outer_limb = solver.run_to_limb()[outer_run] as usize;
        let mut max_outer_dx = 0.0f32;
        for step in 1..=600 {
            solver.advance(step as f32 * dt, 0.7, 0.0, 0.5);
            if step >= 120 {
                let poses = solver.poses();
                let (w, _) = eval_limb_cpu(tip_v, &poses[top_limb]);
                let dx = w.0 - tip_v.0;
                min_trunk_dx = min_trunk_dx.min(dx);
                max_trunk_dx = max_trunk_dx.max(dx);
                let (ow, _) = eval_limb_cpu(outer_v, &poses[outer_limb]);
                max_outer_dx = max_outer_dx.max((ow.0 - outer_v.0).abs());
                for p in poses {
                    let b = V3(p.bend[0], p.bend[1], p.bend[2]).len();
                    max_limb_rad = max_limb_rad.max(b);
                }
            }
        }
        assert!(max_outer_dx > 0.0);
        assert!(
            min_trunk_dx >= -0.02,
            "{preset:?}: trunk must hold downwind lean rather than swinging upwind (min_dx={min_trunk_dx:.3})"
        );
        assert!(
            max_trunk_dx > min_trunk_dx + 0.01,
            "{preset:?}: trunk must visibly breathe between lulls and gusts (min={min_trunk_dx:.3}, max={max_trunk_dx:.3})"
        );
        assert!(
            max_limb_rad > 0.08 && max_limb_rad < 0.85,
            "{preset:?}: limbs should flex visibly without folding (max_rad={max_limb_rad:.3})"
        );
    }
}

#[test]
fn laurelin_wind_step_and_lazy_map_budget() {
    let family = Preset::Laurelin.parameters();
    let built = mesh::drawn(&family).expect("laurelin drawn");
    let mut solver = WindSolver::default();
    let t0 = std::time::Instant::now();
    solver.set_tree(
        &built.curve,
        built.motion,
        built.bounds,
        Some(&built.foliage.instances),
        built.organ.as_ref().map(|o| &o.instances),
    );
    let _set_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let t1 = std::time::Instant::now();
    let (fm, om) = solver.take_lazy_maps();
    let map_ms = t1.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(fm.unwrap().len(), built.foliage.instances.len());
    assert_eq!(
        om.unwrap().len(),
        built.organ.as_ref().unwrap().instances.len()
    );
    let t2 = std::time::Instant::now();
    for k in 1..=60 {
        solver.advance(k as f32 / 60.0, 0.7, 0.5, 0.4);
    }
    let step_ms = t2.elapsed().as_secs_f64() * 1000.0 / 60.0;
    assert!(
        solver.poses().len() <= MAX_LIMBS,
        "simulated limbs must stay bounded by MAX_LIMBS"
    );
    assert!(
        step_ms < 1.0 && map_ms < 80.0,
        "Laurelin wind budget regressed: step={step_ms:.3}ms map={map_ms:.2}ms"
    );
}

fn oak_solver() -> (mesh::TreeMesh, WindSolver) {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let built = mesh::drawn(&oak).expect("oak drawn");
    let mut solver = WindSolver::default();
    solver.set_tree(&built.curve, built.motion, built.bounds, None, None);
    (built, solver)
}

#[test]
fn a_rest_pose_leaves_every_point_where_it_stands() {
    let (built, solver) = oak_solver();
    for (run, &limb) in built.curve.runs.iter().zip(solver.run_to_limb()) {
        let p = built.curve.run_points(run).last().unwrap().centre;
        let rest = [p.x as f32, p.y as f32, p.z as f32];
        let (at, turn) = solver.poses()[limb as usize].deform(rest);
        let gap = (0..3).map(|k| (at[k] - rest[k]).abs()).fold(0.0, f32::max);
        assert!(gap < 1e-5, "limb {limb} moves a rest point by {gap} m");
        assert_eq!(turn, [0.0, 0.0, 0.0, 1.0], "limb {limb} turns at rest");
    }
}

#[test]
fn links_name_each_limb_parent_before_it_and_its_order() {
    let (_, solver) = oak_solver();
    let links: Vec<[u32; 2]> = solver.links().collect();
    assert_eq!(links.len(), solver.poses().len());
    assert_eq!(links[0], [u32::MAX, 0], "the trunk is a root of order 0");
    let mut orders = [0usize; 5];
    for (i, &[parent, order]) in links.iter().enumerate() {
        orders[order as usize] += 1;
        if parent == u32::MAX {
            assert_eq!(order, 0, "limb {i}: a root is a trunk");
            continue;
        }
        assert!(
            (parent as usize) < i,
            "limb {i} follows its parent {parent}"
        );
        let above = links[parent as usize][1];
        assert!(
            order == 0 || order == above + 1,
            "limb {i} of order {order} sits on a limb of order {above}"
        );
    }
    assert!(orders[1] > 0 && orders[2] > 0, "boughs and their branches");
}
