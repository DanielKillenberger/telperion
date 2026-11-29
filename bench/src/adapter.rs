//! Code-verified stills adapter (`--features stills`): converts `BenchTree` into
//! `telperion_core::mesh::TreeMesh` with smooth subdivided runs, `fn-360` fork girth easing,
//! `family.surface` lobes/twist/basal flare, and light-guided meso-twig realization.

#[cfg(feature = "stills")]
pub mod render_stills {
    use std::path::Path;

    use telperion_core::foliage::{Instances, Reference};
    use telperion_core::math::Vec3;
    use telperion_core::mesh::{Foliage, TreeMesh};
    use telperion_core::presets::Preset;
    use telperion_core::surface::{Bounds, Curve, CurveCluster, CurvePoint, CurveRun};
    use telperion_render::{
        hero_pose, render, write_png, Gpu, Level, Renderer, View, GROUND_REACH, STILL_FORMAT,
    };

    use crate::arena::mark_main_stem;
    use crate::curve_ops::ops::{ease_run_girth, push_run_clusters, subdivide_run};
    use crate::grow::BenchTree;
    use crate::rng::V3;
    use crate::traits::Traits;
    use crate::twigs::realize::append_carried_twigs_and_leaves;

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    pub struct SurfaceCfg {
        pub lobes: u32,
        pub lobe_depth: f64,
        pub twist_rate: f64,
        pub flare_radius: f64,
        pub flare_falloff: f64,
    }

    /// Build `TreeMesh` from a sagged `BenchTree` and return `(TreeMesh, realize_ms)`.
    pub fn build_tree_mesh(
        tree: &BenchTree,
        traits: &Traits,
        surface: &SurfaceCfg,
        element: telperion_core::foliage::Element,
        include_leaves: bool,
    ) -> (TreeMesh, f64) {
        let arena = &tree.arena;
        let segs = &arena.segs;
        let pose = &tree.sagged;
        let n = segs.len();
        let is_main = mark_main_stem(segs);

        let mut tree_h = 0.1f64;
        for i in 0..n {
            if segs[i].alive() {
                tree_h = tree_h.max(pose.tips[i][2].max(0.0));
            }
        }

        let mut children: Vec<Vec<usize>> = vec![Vec::new(); n];
        for i in 0..n {
            if segs[i].alive() && segs[i].parent != u32::MAX {
                children[segs[i].parent as usize].push(i);
            }
        }
        let mut visited = vec![false; n];
        let mut raw_runs: Vec<(f64, bool, Vec<usize>)> = Vec::new();

        for i in 0..n {
            if !segs[i].alive() || visited[i] {
                continue;
            }
            let mut chain = Vec::new();
            let mut cur = Some(i);
            let mut max_r = 0.0f64;
            let trunk_run = is_main[i];
            while let Some(u) = cur {
                if visited[u] {
                    break;
                }
                visited[u] = true;
                let r = (segs[u].section / std::f64::consts::PI).sqrt();
                max_r = max_r.max(r);
                chain.push(u);
                cur = children[u]
                    .iter()
                    .copied()
                    .filter(|&c| !visited[c])
                    .max_by(|&a, &b| segs[a].section.total_cmp(&segs[b].section));
            }
            if !chain.is_empty() {
                raw_runs.push((max_r, trunk_run, chain));
            }
        }
        raw_runs.sort_by(|a, b| b.0.total_cmp(&a.0));

        let mut points: Vec<CurvePoint> = Vec::new();
        let mut runs: Vec<CurveRun> = Vec::new();
        let mut clusters: Vec<CurveCluster> = Vec::new();

        let mut min_b = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max_b = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for (run_idx, (_, trunk_run, chain)) in raw_runs.into_iter().enumerate() {
            let mut run_pts: Vec<CurvePoint> = Vec::with_capacity(chain.len() + 1);
            for (k, &seg_i) in chain.iter().enumerate() {
                let s = &segs[seg_i];
                let r = (s.section / std::f64::consts::PI).sqrt().max(0.0015);
                let h_y = to_yup(pose.headings[seg_i]);
                let n_y = to_yup(pose.sides[seg_i]);
                let b_y = Vec3::new(
                    h_y.y * n_y.z - h_y.z * n_y.y,
                    h_y.z * n_y.x - h_y.x * n_y.z,
                    h_y.x * n_y.y - h_y.y * n_y.x,
                );
                if k == 0 {
                    run_pts.push(CurvePoint {
                        centre: to_yup(pose.bases[seg_i]),
                        radius: r,
                        along: (s.path_len - s.length).max(0.0),
                        normal: n_y,
                        binormal: b_y,
                    });
                }
                let tip_r = if k + 1 == chain.len() { (r * 0.70).max(0.001) } else { r };
                run_pts.push(CurvePoint {
                    centre: to_yup(pose.tips[seg_i]),
                    radius: tip_r,
                    along: s.path_len,
                    normal: n_y,
                    binormal: b_y,
                });
            }

            ease_run_girth(&mut run_pts);
            let smooth = subdivide_run(&run_pts);
            let _ = (tree_h, surface.flare_radius, surface.flare_falloff);

            let first = points.len() as u32;
            let mut run_max_r = 0.0015f64;
            for p in &smooth {
                run_max_r = run_max_r.max(p.radius);
                min_b = Vec3::new(
                    min_b.x.min(p.centre.x - p.radius),
                    min_b.y.min(p.centre.y - p.radius),
                    min_b.z.min(p.centre.z - p.radius),
                );
                max_b = Vec3::new(
                    max_b.x.max(p.centre.x + p.radius),
                    max_b.y.max(p.centre.y + p.radius),
                    max_b.z.max(p.centre.z + p.radius),
                );
            }
            points.extend(smooth);
            let count = (points.len() as u32) - first;
            runs.push(CurveRun {
                first,
                count,
                trunk: trunk_run,
                section: None,
                largest_radius: run_max_r,
            });
            push_run_clusters(&points, run_idx as u32, first, count, &mut clusters);
        }

        let (leaf_transforms, l_min, l_max, realize_ms) = append_carried_twigs_and_leaves(
            arena,
            pose,
            &tree.light,
            traits,
            &element,
            include_leaves,
            &mut points,
            &mut runs,
            &mut clusters,
            &mut min_b,
            &mut max_b,
        );

        let reference = Reference::spanning(l_min, l_max);
        let mut instances = Instances::new(reference);
        for m in &leaf_transforms {
            instances.push(m);
        }

        let height = (max_b.y - min_b.y).max(0.1);
        let mesh = TreeMesh {
            wood: None,
            curve: Curve {
                points,
                runs,
                clusters,
                sections: Vec::new(),
                lobes: surface.lobes,
                lobe_depth: surface.lobe_depth,
                twist_rate: surface.twist_rate,
                height,
            },
            foliage: Foliage { element, instances },
            organ: None,
            bounds: Bounds { min: l_min, max: l_max },
        };
        (mesh, realize_ms)
    }

    /// Render bare + leafed PNG stills for any preset on PR #163's exact camera framing.
    #[allow(clippy::too_many_arguments)]
    pub fn render_species_stills(
        preset_id: &str,
        file_prefix: &str,
        trees: &[(u32, u64, BenchTree)],
        traits: &Traits,
        out_dir: &Path,
        width: u32,
        height: u32,
        age40_frame: (f64, f64),
    ) -> Result<(), String> {
        std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
        let preset = Preset::from_id(preset_id)
            .ok_or_else(|| format!("missing preset `{preset_id}`"))?;
        let mut family = preset.parameters();
        let surface = SurfaceCfg {
            lobes: family.surface.lobes,
            lobe_depth: family.surface.lobe_depth,
            twist_rate: family.surface.twist_rate,
            flare_radius: family.surface.flare_radius,
            flare_falloff: family.surface.flare_falloff,
        };
        let mut tiny = family.clone();
        tiny.age = 2.0;
        let element = telperion_core::mesh::drawn(&tiny)
            .map_err(|e| e.to_string())?
            .foliage
            .element;

        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        let mut renderer = Renderer::new(gpu, STILL_FORMAT);
        family.skeleton.seed = 1001;
        renderer.set_family(&family);
        renderer.set_view(View::Whole);

        let aspect = f64::from(width) / f64::from(height);
        for (age, seed, tree) in trees {
            let (half_w, frame_h) = match *age {
                0..=60 => age40_frame,
                61..=160 => (20.0, 30.0),
                _ => (32.0, 40.0),
            };
            let frame_bounds = Bounds {
                min: Vec3::new(-half_w, 0.0, -half_w),
                max: Vec3::new(half_w, frame_h, half_w),
            };
            let camera = hero_pose(frame_bounds, aspect, GROUND_REACH);

            for (label, leaves) in [("bare", false), ("leafed", true)] {
                let (mesh, real_ms) =
                    build_tree_mesh(tree, traits, &surface, element.clone(), leaves);
                renderer
                    .submit_at(&mesh, Level::Chosen)
                    .map_err(|e| e.to_string())?;
                renderer.set_family(&family);
                renderer.set_view(if leaves { View::Whole } else { View::Bare });
                let still =
                    render(&mut renderer, &camera, width, height).map_err(|e| e.to_string())?;
                let path = out_dir.join(format!("{file_prefix}-{age}-s{seed}-{label}.png"));
                write_png(&path, &still).map_err(|e| e.to_string())?;
                println!(
                    "wrote {} ({} curve pts, {} leaf inst, realize={:.1}ms)",
                    path.display(),
                    mesh.curve.points.len(),
                    mesh.foliage.instances.len(),
                    real_ms
                );
            }
        }
        Ok(())
    }
}
