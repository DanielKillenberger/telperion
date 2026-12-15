//! RTX 3080 WebGPU Studio visual proof stills for `opposite-attachment`.
//! Renders 1024x1024 matched-camera baseline (`0.0`) vs opposite-decussate (`1.0`)
//! stills for:
//! 1. Synthetic European Ash (age 35, seed 42): `whole`, `bare`, `closeup_bare`, `closeup_whole`
//! 2. Synthetic Sugar Maple (age 18, seed 7): `whole`, `bare`, `closeup_bare`, `closeup_whole`
//! 3. Orthogonal isolated-shoot decussate macros (`0°` and `90°`, plus `0.0` baseline):
//!    - Woody bare shoot (`decussate_bare_{baseline_0deg,0deg,90deg}.png`)
//!    - Leafy shoot (`decussate_leafy_{baseline_0deg,0deg,90deg}.png`)
//! Zero edits to shipped `.values` presets.

use std::path::PathBuf;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};

/// Natural ascending deciduous European Ash (*Fraxinus excelsior*, in-memory only).
fn synthetic_ash_olive(seed: u32, age: f64, opposite: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.form.height_scale = 26.0;
    f.traits.form.shoot_max_m = 0.88;
    f.traits.form.apical_control = 0.36;
    f.traits.form.apical_relax = 0.85;
    f.traits.form.apical_relax_height_m = 4.5;
    f.traits.form.limb_lift = 0.18;
    f.traits.form.branch_readiness = 2.05;
    f.traits.form.insertion_rad = 0.62;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.sympodial_abort = 0.18;
    f.traits.form.wander_rad_per_m = 0.28;
    f.traits.form.twig_reach_m = 0.72;
    f.traits.form.twig_fork_prob = 0.85;
    f.traits.form.crown_clear_frac = 0.26;
    f.traits.form.crown_clear_strength = 4.0;
    f.traits.form.opposite_branching = opposite;
    f.element.length = 0.095;
    f.element.width = 0.045;
    f.canopy.opposite_leaves = opposite;
    f
}

/// Natural ascending deciduous Sugar Maple (*Acer saccharum*, in-memory only).
fn synthetic_maple_dogwood(seed: u32, age: f64, opposite: f64) -> Family {
    let mut f = Preset::JapaneseMaple.parameters();
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.form.shoot_max_m = 0.82;
    f.traits.form.apical_control = 0.38;
    f.traits.form.apical_relax = 0.85;
    f.traits.form.limb_lift = 0.175;
    f.traits.form.branch_readiness = 2.15;
    f.traits.form.insertion_rad = 0.62;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.wander_rad_per_m = 0.42;
    f.traits.form.sympodial_abort = 0.22;
    f.traits.form.twig_reach_m = 0.62;
    f.traits.form.twig_fork_prob = 0.88;
    f.traits.form.opposite_branching = opposite;
    f.element.length = 0.14;
    f.element.width = 0.12;
    f.canopy.opposite_leaves = opposite;
    f
}

/// Isolated young woody sapling (age 9) showing 4+ consecutive opposite-decussate
/// structural branch nodes clearly without outer crown clutter or terminal hook.
fn isolated_woody_decussate_shoot(seed: u32, opposite: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = seed;
    f.age = 9.0;
    f.traits.form.height_scale = 24.0;
    f.traits.form.shoot_max_m = 0.65;
    f.traits.form.apical_control = 0.72;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.limb_lift = 0.18;
    f.traits.form.branch_readiness = 2.4;
    f.traits.form.insertion_rad = 0.62;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.sympodial_abort = 0.0;
    f.traits.form.wander_rad_per_m = 0.06;
    f.traits.form.twig_reach_m = 0.14;
    f.traits.form.twig_fork_prob = 0.35;
    f.traits.form.crown_clear_frac = 0.0;
    f.traits.form.crown_clear_strength = 0.0;
    f.traits.form.opposite_branching = opposite;
    f.canopy.opposite_leaves = opposite;
    f
}

/// Isolated young single-stem leafy sapling (age 2, unbranched widely splayed twigs)
/// built strictly through `mesh::drawn` so one isolated protruding shoot carries
/// 4-5 cleanly spaced opposite-decussate leaf pairs on the exact same woody twig at
/// 0.0 vs 1.0 with zero competing lower shoots in frame.
fn isolated_leafy_decussate_shoot(seed: u32, opposite: f64) -> Family {
    let mut f = Preset::JapaneseMaple.parameters();
    f.skeleton.seed = seed;
    f.age = 2.0;
    f.traits.form.height_scale = 20.0;
    f.traits.form.shoot_max_m = 0.90;
    f.traits.form.apical_control = 0.95;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.branch_readiness = 0.0;
    f.traits.form.insertion_rad = 0.95;
    f.traits.form.lateral_planarity = 0.0;
    f.traits.form.twig_plagiotropy = 0.0;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.sympodial_abort = 0.0;
    f.traits.form.wander_rad_per_m = 0.02;
    f.traits.form.twig_reach_m = 0.92;
    f.traits.form.twig_fork_prob = 0.0;
    f.traits.form.crown_clear_frac = 0.0;
    f.traits.form.crown_clear_strength = 0.0;
    f.traits.form.opposite_branching = 0.0;
    f.element.length = 0.115;
    f.element.width = 0.095;
    f.canopy.opposite_leaves = opposite;
    f
}

/// Capture orthogonal 0° and 90° macro views (plus matched 0.0 baseline at 0°)
/// tightly centered on one cleanly isolated protruding leafy twig of `mesh0`/`mesh1`
/// (identical woody skeleton since `oppositeBranching = 0.0`), aligned to the
/// shoot's decussate leaf-pair planes so >= 3 consecutive shared nodes and both
/// opposite petioles are unobstructed and traceable across both 0° and 90° views.
fn capture_orthogonal_leafy_twig(
    renderer: &mut Renderer,
    out_dir: &PathBuf,
    slug: &str,
    fam0: &Family,
    fam1: &Family,
) {
    let mesh0 = mesh::drawn(fam0).expect("build baseline leafy shoot");
    let mesh1 = mesh::drawn(fam1).expect("build opposite leafy shoot");

    // Collect all non-trunk twig endpoints so we can score isolation from other twigs.
    let twigs: Vec<(Vec3, Vec3)> = mesh1
        .curve
        .runs
        .iter()
        .filter(|r| !r.trunk && r.count >= 2)
        .map(|r| {
            (
                mesh1.curve.points[r.first as usize].centre,
                mesh1.curve.points[(r.first + r.count - 1) as usize].centre,
            )
        })
        .collect();

    let n_leaves = mesh1.foliage.instances.len();
    let mut best_p0 = Vec3::new(0.0, 1.0, 0.0);
    let mut best_p1 = Vec3::new(0.0, 1.8, 0.0);
    let mut best_score = f64::NEG_INFINITY;
    let mut best_near = 0usize;

    for (ti, &(a, b)) in twigs.iter().enumerate() {
        let len = a.distance(b);
        if len < 0.30 {
            continue;
        }
        let mid = a.lerp(b, 0.55);
        if mid.y < mesh1.bounds.max.y * 0.55 {
            continue;
        }
        let dir = (b - a).normalized();
        let mut near_leaves = 0usize;
        for i in 0..n_leaves {
            let lp = mesh1.foliage.instances.position(i);
            let rel = lp - a;
            let t = rel.dot(dir);
            if t >= -0.02 && t <= len + 0.02 {
                let perp = (rel - dir * t).length();
                if perp < 0.05 {
                    near_leaves += 1;
                }
            }
        }
        // Measure clearance from all other twig midpoints/tips so zero competing
        // shoots clutter the bottom node or background.
        let mut min_other = f64::INFINITY;
        for (oi, &(oa, ob)) in twigs.iter().enumerate() {
            if oi == ti {
                continue;
            }
            for frac in [0.35, 0.70, 1.0] {
                let op = oa.lerp(ob, frac);
                min_other = min_other.min(mid.distance(op));
            }
        }
        let clearance = if min_other.is_finite() {
            min_other.min(1.0)
        } else {
            1.0
        };
        let radial = (mid.x * mid.x + mid.z * mid.z).sqrt();
        let score = (near_leaves as f64) * 3.0 + clearance * 8.0 + len * 3.0 + radial * 1.5 + mid.y;
        if score > best_score {
            best_score = score;
            best_p0 = a;
            best_p1 = b;
            best_near = near_leaves;
        }
    }

    let len = best_p0.distance(best_p1).max(0.35);
    let axis = (best_p1 - best_p0).normalized();

    // Collect leaves seated on this exact twig, find their axial extent [t_min, t_max],
    // and extract the exact radial plane of the first opposite pair so 0° and 90°
    // cameras align flat-on to alternating decussate pair planes!
    let mut on_twig: Vec<(f64, Vec3, Vec3)> = Vec::new();
    for i in 0..n_leaves {
        let lp = mesh1.foliage.instances.position(i);
        let rel = lp - best_p0;
        let t = rel.dot(axis);
        if t >= -0.02 && t <= len + 0.02 {
            let perp = (rel - axis * t).length();
            if perp < 0.05 {
                let mat = mesh1.foliage.instances.matrix(i);
                let y_dir =
                    Vec3::new(f64::from(mat[4]), f64::from(mat[5]), f64::from(mat[6])).normalized();
                on_twig.push((t, lp, y_dir));
            }
        }
    }
    on_twig.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Find all opposite leaf pairs on this twig (sorted proximal -> distal) and lock
    // our 0°/90° camera basis onto the exact alternating decussate pair planes, framing
    // the clean distal 3-4 consecutive shared nodes unobstructed against pure sky.
    let mut pair_ts: Vec<f64> = Vec::new();
    let mut pair_rad: Option<Vec3> = None;
    let mut used = vec![false; on_twig.len()];
    for i in 0..on_twig.len() {
        if used[i] {
            continue;
        }
        for j in (i + 1)..on_twig.len() {
            if used[j] {
                continue;
            }
            if on_twig[i].1.distance(on_twig[j].1) < 0.01 {
                used[i] = true;
                used[j] = true;
                pair_ts.push(0.5 * (on_twig[i].0 + on_twig[j].0));
                if pair_rad.is_none() {
                    let r = on_twig[i].2 - axis * on_twig[i].2.dot(axis);
                    if r.length() > 1e-4 {
                        pair_rad = Some(r.normalized());
                    }
                }
                break;
            }
        }
    }
    let pair_count = pair_ts.len();
    // If the twig carries more than 4 pairs, frame the clean distal 4 pairs away from
    // the basal stem junction so zero lower shoots enter the frame.
    let (frame_lo, frame_hi) = if pair_ts.len() >= 4 {
        let first_idx = pair_ts.len() - 4;
        (pair_ts[first_idx] - 0.04, *pair_ts.last().unwrap() + 0.05)
    } else if on_twig.len() >= 2 {
        (
            on_twig.first().unwrap().0 - 0.03,
            on_twig.last().unwrap().0 + 0.05,
        )
    } else {
        (0.25 * len, 0.98 * len)
    };
    let span = (frame_hi - frame_lo).max(0.28);
    let target = best_p0 + axis * (0.5 * (frame_lo + frame_hi));

    let world_up = Vec3::new(0.0, 1.0, 0.0);
    let e_pair = pair_rad.unwrap_or_else(|| {
        let c = axis.cross(world_up);
        if c.length() > 1e-4 {
            c.normalized()
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        }
    });
    let e_perp = axis.cross(e_pair).normalized();

    // Ensure both orthogonal cameras look gently upward into blue sky and sit on the
    // stem-side looking outward into empty sky (never looking back through the trunk
    // or neighboring shoots).
    let outward = Vec3::new(target.x, 0.0, target.z);
    let choose_sign = |d: Vec3, dist: f64| -> Vec3 {
        let cand_pos = d;
        let cand_neg = d * -1.0;
        let score_dir = |v: Vec3| -> f64 {
            let cam_y = target.y + v.y * dist;
            let ground_pen = if cam_y < 0.20 { -100.0 } else { 0.0 };
            let sky_bonus = -v.y * 5.0;
            // Camera at `target + v * dist` looks along `-v`; we want `-v` pointing
            // outward away from the trunk (`-v · outward > 0`, i.e., `v · outward < 0`).
            let away_from_trunk = if outward.length() > 1e-4 {
                -v.dot(outward.normalized()) * 2.5
            } else {
                0.0
            };
            ground_pen + sky_bonus + away_from_trunk
        };
        if score_dir(cand_pos) >= score_dir(cand_neg) {
            cand_pos
        } else {
            cand_neg
        }
    };

    let dist = (span * 1.65).max(0.58);
    let dir_0 = choose_sign(e_perp, dist);
    let dir_90 = choose_sign(e_pair, dist);

    eprintln!(
        "[{slug}] baseline: runs={}, leaves={} | opposite: runs={}, leaves={} | twig_len={:.2}m, near_leaves={}, pairs={}, span={:.2}m, dist={:.2}m, cam0_y={:.2}m, cam90_y={:.2}m",
        mesh0.curve.runs.len(),
        mesh0.foliage.instances.len(),
        mesh1.curve.runs.len(),
        mesh1.foliage.instances.len(),
        len,
        best_near,
        pair_count,
        span,
        dist,
        target.y + dir_0.y * dist,
        target.y + dir_90.y * dist,
    );

    let cam_0 = Camera {
        position: target + dir_0 * dist,
        target,
        field_of_view: 34.0,
        near: 0.01,
        far: 60.0,
    };
    let cam_90 = Camera {
        position: target + dir_90 * dist,
        target,
        field_of_view: 34.0,
        near: 0.01,
        far: 60.0,
    };

    renderer.set_figure(false);
    renderer.submit_at(&mesh0, Level::Chosen).unwrap();
    renderer.set_family(fam0);
    renderer.set_view(View::Whole);
    let img = render(renderer, &cam_0, 1024, 1024).unwrap();
    write_png(&out_dir.join(format!("{slug}_baseline_0deg.png")), &img).unwrap();

    renderer.submit_at(&mesh1, Level::Chosen).unwrap();
    renderer.set_family(fam1);
    renderer.set_view(View::Whole);
    let img0 = render(renderer, &cam_0, 1024, 1024).unwrap();
    write_png(&out_dir.join(format!("{slug}_0deg.png")), &img0).unwrap();
    let img90 = render(renderer, &cam_90, 1024, 1024).unwrap();
    write_png(&out_dir.join(format!("{slug}_90deg.png")), &img90).unwrap();
}

fn union_hero_camera(a: &TreeMesh, b: &TreeMesh) -> Camera {
    let min = Vec3::new(
        a.bounds.min.x.min(b.bounds.min.x),
        a.bounds.min.y.min(b.bounds.min.y),
        a.bounds.min.z.min(b.bounds.min.z),
    );
    let max = Vec3::new(
        a.bounds.max.x.max(b.bounds.max.x),
        a.bounds.max.y.max(b.bounds.max.y),
        a.bounds.max.z.max(b.bounds.max.z),
    );
    let h = (max.y - min.y).max(2.0);
    let r = (0.5 * (max.x - min.x)).max(0.5 * (max.z - min.z)).max(1.2);
    let cx = 0.5 * (min.x + max.x);
    let cz = 0.5 * (min.z + max.z);
    let dist = (h * 1.34).max(r * 2.95);
    Camera {
        position: Vec3::new(cx + dist * 0.72, min.y + h * 0.48, cz + dist * 0.72),
        target: Vec3::new(cx, min.y + h * 0.48, cz),
        field_of_view: 44.0,
        near: 0.05,
        far: 200.0,
    }
}

/// Shared matched close-up bare camera framing the primary scaffold fork zone
/// at identical position, target, and FOV for both 0.0 baseline and 1.0 opposite.
fn shared_bare_closeup_camera(a: &TreeMesh, b: &TreeMesh, y_frac: f64, dist: f64) -> Camera {
    let min_y = a.bounds.min.y.min(b.bounds.min.y);
    let max_y = a.bounds.max.y.max(b.bounds.max.y);
    let h = (max_y - min_y).max(2.0);
    let target = Vec3::new(0.0, min_y + y_frac * h, 0.0);
    // 32° azimuth off-axis avoids dead-on foreshortening of any 0°/90° decussate plane.
    let az = 32.0_f64.to_radians();
    let dir = Vec3::new(az.cos(), 0.10, az.sin()).normalized();
    Camera {
        position: target + dir * dist,
        target,
        field_of_view: 38.0,
        near: 0.02,
        far: 80.0,
    }
}

/// Find one shared matched camera framing an exposed outer-upper sunlit leafy spray
/// against blue sky where BOTH `mesh0` (baseline) and `mesh1` (opposite) carry
/// dense foliage so `*_closeup_whole_0.png` and `*_closeup_whole_1.png` use the
/// exact same camera position, target, and FOV.
fn find_shared_sky_spray_camera(mesh0: &TreeMesh, mesh1: &TreeMesh, dist: f64) -> Camera {
    let min = Vec3::new(
        mesh0.bounds.min.x.min(mesh1.bounds.min.x),
        mesh0.bounds.min.y.min(mesh1.bounds.min.y),
        mesh0.bounds.min.z.min(mesh1.bounds.min.z),
    );
    let max = Vec3::new(
        mesh0.bounds.max.x.max(mesh1.bounds.max.x),
        mesh0.bounds.max.y.max(mesh1.bounds.max.y),
        mesh0.bounds.max.z.max(mesh1.bounds.max.z),
    );
    let h = (max.y - min.y).max(1.0);
    let centre = Vec3::new(
        0.5 * (min.x + max.x),
        min.y + 0.64 * h,
        0.5 * (min.z + max.z),
    );
    let n0 = mesh0.foliage.instances.len();
    let n1 = mesh1.foliage.instances.len();
    let step0 = (n0 / 1200).max(1);
    let step1 = (n1 / 1200).max(1);
    let pts0: Vec<Vec3> = (0..n0)
        .step_by(step0)
        .map(|i| mesh0.foliage.instances.position(i))
        .collect();
    let pts1: Vec<Vec3> = (0..n1)
        .step_by(step1)
        .map(|i| mesh1.foliage.instances.position(i))
        .collect();

    let mut best = Vec3::new(centre.x + 1.0, centre.y, centre.z + 1.0);
    let mut best_score = f64::NEG_INFINITY;
    for &p in &pts1 {
        if p.y < min.y + 0.50 * h || p.y > max.y - 0.12 * h {
            continue;
        }
        let c0 = pts0.iter().filter(|q| q.distance(p) < 0.42).count();
        let c1 = pts1.iter().filter(|q| q.distance(p) < 0.42).count();
        let overlap = c0.min(c1);
        if overlap < 2 {
            continue;
        }
        let rx = p.x - centre.x;
        let rz = p.z - centre.z;
        let r = (rx * rx + rz * rz).sqrt();
        let sunward = rx * 0.72 + rz * 0.70;
        let score = r * 2.2 + sunward * 0.85 + (p.y - centre.y) * 0.35;
        if score > best_score {
            best_score = score;
            best = p;
        }
    }
    let mut sum = Vec3::ZERO;
    let mut cnt = 0usize;
    for &p in &pts1 {
        if p.distance(best) < 0.28 {
            sum = sum + p;
            cnt += 1;
        }
    }
    for &p in &pts0 {
        if p.distance(best) < 0.28 {
            sum = sum + p;
            cnt += 1;
        }
    }
    let target = if cnt > 0 {
        sum * (1.0 / cnt as f64)
    } else {
        best
    };
    let radial = Vec3::new(target.x - centre.x, 0.0, target.z - centre.z).normalized();
    let tangent = Vec3::new(-radial.z, 0.0, radial.x).normalized();
    // Stay strictly outside the crown perimeter looking slightly upward into blue sky.
    let cam_dir = (radial * 0.82 + tangent * 0.56 + Vec3::new(0.0, -0.14, 0.0)).normalized();
    Camera {
        position: target + cam_dir * dist,
        target,
        field_of_view: 38.0,
        near: 0.01,
        far: 60.0,
    }
}

fn capture_pair(
    renderer: &mut Renderer,
    out_dir: &PathBuf,
    slug: &str,
    fam0: &Family,
    fam1: &Family,
    bare_y_frac: f64,
    closeup_bare_dist: f64,
    closeup_whole_dist: f64,
) {
    let mesh0 = mesh::drawn(fam0).expect("build baseline mesh");
    let mesh1 = mesh::drawn(fam1).expect("build opposite mesh");
    eprintln!(
        "[{slug}] baseline: runs={}, leaves={}, h={:.2}m | opposite: runs={}, leaves={}, h={:.2}m",
        mesh0.curve.runs.len(),
        mesh0.foliage.instances.len(),
        mesh0.bounds.max.y,
        mesh1.curve.runs.len(),
        mesh1.foliage.instances.len(),
        mesh1.bounds.max.y,
    );

    let whole_cam = union_hero_camera(&mesh0, &mesh1);
    let bare_close_cam = shared_bare_closeup_camera(&mesh0, &mesh1, bare_y_frac, closeup_bare_dist);
    let whole_close_cam = find_shared_sky_spray_camera(&mesh0, &mesh1, closeup_whole_dist);

    for (tag, fam, m) in [("0", fam0, &mesh0), ("1", fam1, &mesh1)] {
        renderer.submit_at(m, Level::Chosen).unwrap();
        renderer.set_family(fam);

        // 1. Whole view (matched A/B camera, with scale figure)
        renderer.set_figure(true);
        renderer.set_view(View::Whole);
        let img = render(renderer, &whole_cam, 1024, 1024).unwrap();
        write_png(&out_dir.join(format!("{slug}_whole_{tag}.png")), &img).unwrap();

        // 2. Bare skeleton view (matched A/B camera, with scale figure)
        renderer.set_view(View::Bare);
        let img = render(renderer, &whole_cam, 1024, 1024).unwrap();
        write_png(&out_dir.join(format!("{slug}_bare_{tag}.png")), &img).unwrap();

        // 3. Close-up bare branching view (matched A/B camera, no figure)
        renderer.set_figure(false);
        renderer.set_view(View::Bare);
        let img = render(renderer, &bare_close_cam, 1024, 1024).unwrap();
        write_png(
            &out_dir.join(format!("{slug}_closeup_bare_{tag}.png")),
            &img,
        )
        .unwrap();

        // 4. Close-up whole leaf spray view (matched shared A/B camera against sky)
        renderer.set_view(View::Whole);
        let img = render(renderer, &whole_close_cam, 1024, 1024).unwrap();
        write_png(
            &out_dir.join(format!("{slug}_closeup_whole_{tag}.png")),
            &img,
        )
        .unwrap();
    }
}

/// Capture orthogonal 0° and 90° macro views (plus matched 0.0 baseline at 0°)
/// of an isolated shoot so >= 3 consecutive decussate pairs read unmistakably.
fn capture_orthogonal_meshes(
    renderer: &mut Renderer,
    out_dir: &PathBuf,
    slug: &str,
    fam0: &Family,
    mesh0: &TreeMesh,
    fam1: &Family,
    mesh1: &TreeMesh,
    view: View,
    y_lo_frac: f64,
    y_hi_frac: f64,
    dist_scale: f64,
    elev_y: f64,
) {
    let min_y = mesh0.bounds.min.y.min(mesh1.bounds.min.y);
    let max_y = mesh0.bounds.max.y.max(mesh1.bounds.max.y);
    let h = (max_y - min_y).max(0.5);
    let cx = 0.5 * (mesh1.bounds.min.x + mesh1.bounds.max.x);
    let cz = 0.5 * (mesh1.bounds.min.z + mesh1.bounds.max.z);
    let span_y = (y_hi_frac - y_lo_frac) * h;
    let span_xz = (mesh1.bounds.max.x - mesh1.bounds.min.x)
        .max(mesh1.bounds.max.z - mesh1.bounds.min.z)
        .max(span_y * 0.7);
    let target = Vec3::new(cx, min_y + 0.5 * (y_lo_frac + y_hi_frac) * h, cz);
    let dist = span_y.max(span_xz) * dist_scale;

    eprintln!(
        "[{slug}] baseline: runs={}, leaves={}, h={:.2}m | opposite: runs={}, leaves={}, h={:.2}m (dist={:.2}m)",
        mesh0.curve.runs.len(),
        mesh0.foliage.instances.len(),
        mesh0.bounds.max.y,
        mesh1.curve.runs.len(),
        mesh1.foliage.instances.len(),
        mesh1.bounds.max.y,
        dist,
    );

    let cam_at = |deg: f64| -> Camera {
        let rad = deg.to_radians();
        let dir = Vec3::new(rad.cos(), elev_y, rad.sin()).normalized();
        Camera {
            position: target + dir * dist,
            target,
            field_of_view: 42.0,
            near: 0.01,
            far: 60.0,
        }
    };
    let cam_0 = cam_at(0.0);
    let cam_90 = cam_at(90.0);

    renderer.set_figure(false);

    // 0.0 baseline at 0° (matched camera)
    renderer.submit_at(mesh0, Level::Chosen).unwrap();
    renderer.set_family(fam0);
    renderer.set_view(view);
    let img = render(renderer, &cam_0, 1024, 1024).unwrap();
    write_png(&out_dir.join(format!("{slug}_baseline_0deg.png")), &img).unwrap();

    // 1.0 opposite-decussate at 0° and 90° orthogonal viewpoints
    renderer.submit_at(mesh1, Level::Chosen).unwrap();
    renderer.set_family(fam1);
    renderer.set_view(view);
    let img0 = render(renderer, &cam_0, 1024, 1024).unwrap();
    write_png(&out_dir.join(format!("{slug}_0deg.png")), &img0).unwrap();
    let img90 = render(renderer, &cam_90, 1024, 1024).unwrap();
    write_png(&out_dir.join(format!("{slug}_90deg.png")), &img90).unwrap();
}

#[test]
#[ignore = "RTX 3080 GPU visual proof capture for opposite-attachment"]
fn capture_opposite_attachment_gallery() {
    let out_dir = PathBuf::from(
        std::env::var_os("OPPOSITE_GALLERY_DIR")
            .unwrap_or_else(|| "/tmp/telperion-gallery/opposite-attachment".into()),
    );
    std::fs::create_dir_all(&out_dir).unwrap();

    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_scene(SceneRow {
        sun_azimuth: 42.0,
        sun_elevation: 32.0,
        ..SceneRow::default()
    });

    // 1. Synthetic European Ash (age 35, seed 42) — ascending deciduous crown
    let ash0 = synthetic_ash_olive(42, 35.0, 0.0);
    let ash1 = synthetic_ash_olive(42, 35.0, 1.0);
    capture_pair(
        &mut renderer,
        &out_dir,
        "ash",
        &ash0,
        &ash1,
        0.54,
        3.2,
        1.10,
    );

    // 2. Synthetic Sugar Maple (age 18, seed 7) — ascending deciduous crown & palmate leaves
    let maple0 = synthetic_maple_dogwood(7, 18.0, 0.0);
    let maple1 = synthetic_maple_dogwood(7, 18.0, 1.0);
    capture_pair(
        &mut renderer,
        &out_dir,
        "maple",
        &maple0,
        &maple1,
        0.50,
        1.9,
        0.78,
    );

    // 3. Dedicated orthogonal isolated-shoot decussate macros (bare woody & leafy, 0° and 90°)
    let bare0 = isolated_woody_decussate_shoot(42, 0.0);
    let bare1 = isolated_woody_decussate_shoot(42, 1.0);
    let bare_mesh0 = mesh::drawn(&bare0).expect("build baseline woody shoot");
    let bare_mesh1 = mesh::drawn(&bare1).expect("build opposite woody shoot");
    capture_orthogonal_meshes(
        &mut renderer,
        &out_dir,
        "decussate_bare",
        &bare0,
        &bare_mesh0,
        &bare1,
        &bare_mesh1,
        View::Bare,
        0.22,
        0.96,
        1.25,
        0.04,
    );

    let leafy0 = isolated_leafy_decussate_shoot(7, 0.0);
    let leafy1 = isolated_leafy_decussate_shoot(7, 1.0);
    capture_orthogonal_leafy_twig(&mut renderer, &out_dir, "decussate_leafy", &leafy0, &leafy1);
}
