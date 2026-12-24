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

/// How long `work` takes, in seconds.
fn seconds<T>(work: impl FnOnce() -> T) -> f64 {
    let start = std::time::Instant::now();
    std::hint::black_box(work());
    start.elapsed().as_secs_f64()
}

/// The largest crown's lazy map and wind step stay cheap. Each is judged
/// against work of a known size on the same tree that takes about as long on
/// the present code, so a slow machine slows both sides alike. The quickest
/// of five rounds counts, so a neighbour's burst does not.
#[test]
fn laurelin_wind_step_and_lazy_map_budget() {
    let family = Preset::Laurelin.parameters();
    let built = mesh::drawn(&family).expect("laurelin drawn");
    let leaves = &built.foliage.instances;
    let organs = &built.organ.as_ref().expect("laurelin's flowers").instances;
    let mut solver = WindSolver::default();
    solver.set_tree(
        &built.curve,
        built.motion,
        built.bounds,
        Some(leaves),
        Some(organs),
    );
    let samples = solver.samples.clone();
    let [mut map, mut reads, mut steps, mut sines] = [f64::INFINITY; 4];
    let mut clock = 0.0;
    for _ in 0..5 {
        map = map.min(seconds(|| {
            let (of_leaves, of_organs) = solver.take_lazy_maps();
            assert_eq!(of_leaves.unwrap().len(), leaves.len());
            assert_eq!(of_organs.unwrap().len(), organs.len());
        }));
        // The first round maps what `set_tree` kept; the next ones map it again.
        solver.pending_foliage = Some(leaves.clone());
        solver.pending_organ = Some(organs.clone());
        // The search the map saves, for 192 of the 134,000 seats: every sample read.
        reads = reads.min(seconds(|| {
            (0..192)
                .map(|k| {
                    let p = leaves.position(k * leaves.len() / 192);
                    let p = [p.x as f32, p.y as f32, p.z as f32];
                    samples.iter().fold((f32::INFINITY, 0), |best, s| {
                        let d2 = (s.pos[0] - p[0]).powi(2)
                            + (s.pos[1] - p[1]).powi(2)
                            + (s.pos[2] - p[2]).powi(2);
                        if d2 < best.0 {
                            (d2, s.limb)
                        } else {
                            best
                        }
                    })
                })
                .fold(0, |sum, best| sum + best.1)
        }));
        steps = steps.min(seconds(|| {
            for _ in 0..60 {
                clock += 1.0 / 60.0;
                solver.advance(clock, 0.7, 0.5, 0.4);
            }
        }));
        // 40 sines and cosines for each limb and step.
        sines = sines.min(seconds(|| {
            (0..60 * 40 * solver.poses().len())
                .map(|k| (k as f32 * 1e-5).sin_cos())
                .fold(0.0, |sum, (sin, cos)| sum + sin * cos)
        }));
    }
    assert!(
        solver.poses().len() <= MAX_LIMBS,
        "simulated limbs must stay bounded by MAX_LIMBS"
    );
    let (map, step) = (map / reads, steps / sines);
    assert!(
        map < 2.0 && step < 2.0,
        "Laurelin wind budget regressed: the map costs {map:.2} of its yardstick and the step {step:.2}, each about 1 before"
    );
}

#[test]
fn the_lazy_map_names_the_limb_of_the_sample_nearest_each_seat() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let built = mesh::drawn(&oak).expect("oak drawn");
    let leaves = &built.foliage.instances;
    let mut solver = WindSolver::default();
    solver.set_tree(&built.curve, built.motion, built.bounds, Some(leaves), None);
    let samples = solver.samples.clone();
    // How near the nearest sample of all stands, and the nearest of `limb`.
    let nearest = |p: [f32; 3], limb: u32| {
        let (mut any, mut own) = (f32::INFINITY, f32::INFINITY);
        for s in &samples {
            let d2 =
                (s.pos[0] - p[0]).powi(2) + (s.pos[1] - p[1]).powi(2) + (s.pos[2] - p[2]).powi(2);
            any = any.min(d2);
            if s.limb == limb {
                own = own.min(d2);
            }
        }
        (any, own)
    };

    // Every leaf, a few centimetres off its twig.
    let map = solver.take_lazy_maps().0.expect("the leaves' limbs");
    assert!(map.len() > 1000, "{} leaves", map.len());
    for (i, &limb) in map.iter().enumerate() {
        let p = leaves.position(i);
        let (any, own) = nearest([p.x as f32, p.y as f32, p.z as f32], limb);
        assert_eq!(own, any, "leaf {i}");
    }

    // Seats metres off any wood, inside the tree's box and 2 m outside it:
    // the search runs out through shells of empty cells first.
    let grid = super::grid::SpatialGrid::build(&samples, built.bounds);
    let (lo, hi) = (built.bounds.min, built.bounds.max);
    let at = |lo: f64, hi: f64, k: usize| (lo - 2.0 + (hi - lo + 4.0) * k as f64 / 10.0) as f32;
    for k in 0..11 * 11 * 11 {
        let p = [
            at(lo.x, hi.x, k % 11),
            at(lo.y, hi.y, k / 11 % 11),
            at(lo.z, hi.z, k / 121),
        ];
        let (any, own) = nearest(p, grid.nearest(p));
        assert_eq!(own, any, "seat {p:?}");
    }
}

#[test]
fn root_vertices_below_ground_stay_stationary_and_ridge_tracks_trunk_at_wind_1() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 40.0;
    let built = mesh::drawn(&oak).expect("oak 40 builds");
    let mut solver = WindSolver::default();
    solver.set_tree(
        &built.curve,
        built.motion,
        built.bounds,
        Some(&built.foliage.instances),
        built.organ.as_ref().map(|o| &o.instances),
    );
    // Warm up strong wind (strength = 1.0, gust = 0.8).
    for step in 1..=120 {
        solver.advance(step as f32 / 30.0, 1.0, 0.35, 0.8);
    }
    let poses = solver.poses();
    let trunk_limb = solver.run_to_limb()[0] as usize;
    let trunk_pose = &poses[trunk_limb];
    assert!(
        V3(trunk_pose.bend[0], trunk_pose.bend[1], trunk_pose.bend[2]).len() > 0.01,
        "trunk should visibly bend under wind strength 1.0"
    );

    let mut checked_ground = 0usize;
    let mut checked_ridge = 0usize;
    for (ri, run) in built.curve.runs.iter().enumerate() {
        if !run.root {
            continue;
        }
        let lid = solver.run_to_limb()[ri] as usize;
        assert_eq!(lid, trunk_limb, "root run {ri} must attach to trunk limb");
        for pt in built.curve.run_points(run) {
            let p = V3(pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32);
            let drawn = |p: V3| {
                let at = solver.deform(lid as u32, [p.0, p.1, p.2]).expect("a limb");
                V3(at.0[0], at.0[1], at.0[2])
            };
            if p.1 <= 0.0 {
                let drift = drawn(p).sub(p).len();
                assert!(
                    drift < 1e-6,
                    "root vertex at y={:.3} drifted {:.6} m under wind=1.0",
                    p.1,
                    drift
                );
                checked_ground += 1;
            } else {
                // Ridge vertex at height y > 0 must track the trunk's displacement at height y within 1 mm.
                let moved_root = drawn(p);
                let trunk_at_y = V3(0.0, p.1, 0.0);
                let (moved_trunk, _) = eval_limb_cpu(trunk_at_y, trunk_pose);
                let root_disp = moved_root.sub(p);
                let trunk_disp = moved_trunk.sub(trunk_at_y);
                let diff = root_disp.sub(trunk_disp).len();
                assert!(
                    diff < 0.001,
                    "ridge vertex {p:?} diverged {:.4} m from trunk at y={:.3} (limit 1 mm)",
                    diff,
                    p.1
                );
                checked_ridge += 1;
            }
        }
    }
    assert!(checked_ground > 0 && checked_ridge > 0);

    // Dormant tree (`date-palm`, plate=0) keeps its original buried trunk pivot and
    // positive `dir[3]` weight so wind output stays bit-identical to pre-roots behaviour.
    let mut palm = Preset::DatePalm.parameters();
    palm.age = 20.0;
    let palm_built = mesh::drawn(&palm).expect("palm builds");
    assert!(palm_built.curve.runs.iter().all(|r| !r.root));
    let mut palm_solver = WindSolver::default();
    palm_solver.set_tree(
        &palm_built.curve,
        palm_built.motion,
        palm_built.bounds,
        Some(&palm_built.foliage.instances),
        palm_built.organ.as_ref().map(|o| &o.instances),
    );
    let palm_trunk_pt0 = palm_built.curve.run_points(&palm_built.curve.runs[0])[0].centre;
    let palm_pose = &palm_solver.poses()[0];
    assert!(
        palm_pose.dir[3] > 0.0,
        "dormant date-palm must not enable root ground-anchor flag"
    );
    assert_eq!(
        palm_pose.base_rest[1], palm_trunk_pt0.y as f32,
        "dormant date-palm must preserve its original buried trunk pivot unchanged"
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

#[test]
fn aerial_wood_rides_its_bearer_and_pins_its_foot() {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.age = 28.;
    f.traits.roots.adventitious_rooting = 1.;
    f.traits.roots.aerial_persistence = 1.;
    let built = mesh::drawn(&f).unwrap();
    let mut solver = WindSolver::default();
    solver.set_tree(&built.curve, built.motion, built.bounds, None, None);
    for step in 1..=120 {
        solver.advance(step as f32 / 30.0, 1., 0.35, 0.8);
    }
    let mut moving = false;
    for (i, run) in built
        .curve
        .runs
        .iter()
        .enumerate()
        .filter(|(_, r)| r.aerial)
    {
        let limb = solver.run_to_limb()[i];
        let parent = solver.run_to_limb()[run.parent as usize];
        let points = built.curve.run_points(run);
        if points.last().unwrap().centre.y > 0. {
            continue;
        }
        assert_ne!(limb, parent);
        assert_eq!(solver.poses()[parent as usize].bend[3], 0.);
        assert!(solver.poses()[limb as usize].bend[3] > 0.);
        for p in points {
            let v = [p.centre.x as f32, p.centre.y as f32, p.centre.z as f32];
            let at = solver.deform(limb, v).unwrap().0;
            if p.along == points[0].along {
                assert_eq!(at, solver.deform(parent, v).unwrap().0);
            }
            if v[1] <= 0. {
                assert_eq!(at, v);
            }
            if p.along == points[0].along && !built.curve.runs[run.parent as usize].trunk {
                moving |= (at[0] - v[0]).abs() + (at[2] - v[2]).abs() > 0.001;
            }
        }
    }
    let foot = solver
        .poses()
        .iter()
        .position(|pose| pose.bend[3] > 0.)
        .unwrap();
    solver.reset();
    solver.apply_strike(0, 0.1, [1., 0., 0.], 6., 0.).unwrap();
    assert!(solver.touched());
    for i in 1..=6000 {
        solver.advance(i as f32 / 60., 0., 0., 0.);
        if !solver.touched() {
            break;
        }
    }
    assert!(
        !solver.touched(),
        "passive supports hold no residual impulse"
    );
    solver.isolate_limbs(&[foot as u32], None).unwrap();
    assert_eq!(solver.poses()[foot].bend[3], 0.);
    assert!(moving);
}

/// The stalks of one inflorescence are joined, so its flowers move with one
/// limb, however near another twig one of them hangs.
#[test]
fn an_inflorescence_moves_with_the_limb_at_its_seat() {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 9.0;
    (family.bloom.stalk_branching, family.bloom.florets) = (0.8, 30.0);
    let built = mesh::drawn(&family).unwrap();
    let organs = &built.organ.as_ref().unwrap().instances;
    let mut solver = WindSolver::default();
    solver.set_tree(&built.curve, built.motion, built.bounds, None, Some(organs));
    let grid = SpatialGrid::build(&solver.samples, built.bounds);
    let limbs = solver.take_lazy_maps().1.unwrap();
    let (mut first, mut nearer, mut clusters) = (0, 0, 0);
    for i in 0..organs.len() {
        let p = organs.position(i);
        let nearest = grid.nearest([p.x as f32, p.y as f32, p.z as f32]);
        nearer += usize::from(nearest != limbs[i]);
        if withered(organs.leaves[i]) {
            assert_eq!(nearest, limbs[i]);
            assert!(limbs[first..=i].iter().all(|l| *l == nearest));
            first = i + 1;
            clusters += 1;
        }
    }
    assert_eq!(first, organs.len());
    assert!(clusters > 20 && nearer > 0, "{nearer} of {clusters}");
}
