//! Code-verified stills adapter (`--features stills`): converts `BenchTree` into
//! `telperion_core::mesh::TreeMesh` with smooth subdivided runs, exact `fn-360` fork girth easing,
//! `family.surface` lobes/twist/basal flare, and light-guided meso-twig realization.

#[cfg(feature = "stills")]
pub mod render_stills {
    use std::path::Path;
    use std::time::Instant;

    use telperion_core::foliage::{Instances, Reference};
    use telperion_core::math::Vec3;
    use telperion_core::mesh::{Foliage, TreeMesh};
    use telperion_core::presets::Preset;
    use telperion_core::surface::{Bounds, Curve, CurveCluster, CurvePoint, CurveRun};
    use telperion_render::{
        hero_pose, render, write_png, Gpu, Level, Renderer, View, GROUND_REACH, STILL_FORMAT,
    };

    use crate::arena::mark_main_stem;
    use crate::curve_ops::ops::{
        apply_basal_flare, ease_run_girth, push_run_clusters, subdivide_run_into, SegSpan,
    };
    use crate::grow::{grow, BenchTree};
    use crate::metrics::median;
    use crate::rng::V3;
    use crate::traits::{ModelConstants, Traits};
    use crate::foliage_pack::pack::{build_composite_spray, MAX_INSTANCES};
    use crate::rosette::crown::apply_rosette_and_bases;
    use crate::twigs::realize::{append_carried_twigs_and_leaves, CurveOut, RealizeInput};

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    #[inline]
    fn to_zup(v: Vec3) -> V3 {
        [v.x, -v.z, v.y]
    }

    pub struct SurfaceCfg {
        pub lobes: u32,
        pub lobe_depth: f64,
        pub twist_rate: f64,
        pub flare_radius: f64,
        pub flare_falloff: f64,
    }

    /// Build `TreeMesh` from a sagged `BenchTree` and return `(TreeMesh, full_realize_ms)`.
    /// `full_realize_ms` times the entire single-threaded CPU mesh build end to end.
    pub fn build_tree_mesh(
        tree: &BenchTree,
        traits: &Traits,
        surface: &SurfaceCfg,
        element: telperion_core::foliage::Element,
        include_leaves: bool,
    ) -> (TreeMesh, f64) {
        let t0 = Instant::now();
        let arena = &tree.arena;
        let segs = &arena.segs;
        let pose = &tree.sagged;
        let n = segs.len();
        let is_main = mark_main_stem(segs);

        let mut tree_h = 0.1f64;
        let mut first_child = vec![u32::MAX; n];
        let mut next_sibling = vec![u32::MAX; n];
        for i in 0..n {
            if !segs[i].alive() {
                continue;
            }
            tree_h = tree_h.max(pose.tips[i][2].max(0.0));
            let par = segs[i].parent;
            if par != u32::MAX {
                let p = par as usize;
                next_sibling[i] = first_child[p];
                first_child[p] = i as u32;
            }
        }

        let mut visited = vec![false; n];
        let mut raw_runs: Vec<(f64, bool, Vec<usize>)> = Vec::with_capacity(n / 4 + 1);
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
                let mut best_c = None;
                let mut best_sec = -1.0f64;
                let mut c = first_child[u];
                while c != u32::MAX {
                    let ci = c as usize;
                    if !visited[ci] && segs[ci].section > best_sec {
                        best_sec = segs[ci].section;
                        best_c = Some(ci);
                    }
                    c = next_sibling[ci];
                }
                cur = best_c;
            }
            if !chain.is_empty() {
                raw_runs.push((max_r, trunk_run, chain));
            }
        }
        raw_runs.sort_by(|a, b| b.0.total_cmp(&a.0));

        let mut points: Vec<CurvePoint> = Vec::with_capacity(n * 12);
        let mut runs: Vec<CurveRun> = Vec::with_capacity(n * 3);
        let mut clusters: Vec<CurveCluster> = Vec::with_capacity(n * 3);
        let mut seg_spans: Vec<Option<SegSpan>> = vec![None; n];
        let mut run_pts: Vec<CurvePoint> = Vec::with_capacity(64);
        let mut smooth: Vec<CurvePoint> = Vec::with_capacity(128);
        let mut orig_r_scratch: Vec<f64> = Vec::with_capacity(64);

        let mut min_b = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut max_b = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);

        for (run_idx, (_, trunk_run, chain)) in raw_runs.into_iter().enumerate() {
            run_pts.clear();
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

            ease_run_girth(&mut run_pts, &mut orig_r_scratch);
            subdivide_run_into(&run_pts, &mut smooth);
            if trunk_run {
                apply_basal_flare(&mut smooth, tree_h, surface.flare_radius, surface.flare_falloff);
                if !smooth.is_empty() {
                    let mut root = smooth[0];
                    let bury = (0.004 * tree_h).max(0.04);
                    root.centre.y -= bury;
                    root.along = (root.along - bury).max(0.0);
                    smooth.insert(0, root);
                }
            }

            let offset = usize::from(trunk_run && smooth.len() > 2);
            let subdivided = smooth.len() - offset == 2 * run_pts.len() - 1;
            for (k, &seg_i) in chain.iter().enumerate() {
                if subdivided {
                    seg_spans[seg_i] = Some(SegSpan {
                        p0: to_zup(smooth[offset + 2 * k].centre),
                        pm: to_zup(smooth[offset + 2 * k + 1].centre),
                        p1: to_zup(smooth[offset + 2 * k + 2].centre),
                    });
                } else {
                    let p0 = to_zup(smooth[offset + k].centre);
                    let p1 = to_zup(smooth[offset + k + 1].centre);
                    seg_spans[seg_i] = Some(SegSpan {
                        p0,
                        pm: [0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1]), 0.5 * (p0[2] + p1[2])],
                        p1,
                    });
                }
            }

            let first = points.len() as u32;
            let mut run_max_r = 0.0015f64;
            for p in &smooth {
                run_max_r = run_max_r.max(p.radius);
                min_b = Vec3::new(min_b.x.min(p.centre.x - p.radius), min_b.y.min(p.centre.y - p.radius), min_b.z.min(p.centre.z - p.radius));
                max_b = Vec3::new(max_b.x.max(p.centre.x + p.radius), max_b.y.max(p.centre.y + p.radius), max_b.z.max(p.centre.z + p.radius));
            }
            points.extend_from_slice(&smooth);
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

        let input = RealizeInput {
            arena,
            pose,
            spans: &seg_spans,
            light: &tree.light,
            traits,
            element: &element,
            include_leaves,
        };
        let mut out = CurveOut {
            points: &mut points,
            runs: &mut runs,
            clusters: &mut clusters,
            min_b: &mut min_b,
            max_b: &mut max_b,
        };
        let (leaf_transforms, l_min, l_max) = append_carried_twigs_and_leaves(&input, &mut out);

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
        let realize_ms = t0.elapsed().as_secs_f64() * 1e3;
        (mesh, realize_ms)
    }

    pub fn load_preset_surface_and_element(
        preset_id: &str,
        traits: &Traits,
    ) -> Result<(telperion_core::Family, SurfaceCfg, telperion_core::foliage::Element), String>
    {
        let preset = Preset::from_id(preset_id)
            .ok_or_else(|| format!("missing preset `{preset_id}`"))?;
        let family = preset.parameters();
        let surface = SurfaceCfg {
            lobes: family.surface.lobes,
            lobe_depth: family.surface.lobe_depth,
            twist_rate: family.surface.twist_rate,
            flare_radius: family.surface.flare_radius,
            flare_falloff: family.surface.flare_falloff,
        };
        let raw_elem = telperion_core::pipeline::executor::element(family.element)
            .map_err(|e| e.to_string())?;
        let element = build_composite_spray(raw_elem, 240.0 / (MAX_INSTANCES as f64), traits);
        Ok((family, surface, element))
    }

    /// Full mesh build including optional continuous apical rosette fronds + persistent leaf bases.
    pub fn build_full_tree_mesh(
        tree: &BenchTree,
        traits: &Traits,
        family: &telperion_core::Family,
        surface: &SurfaceCfg,
        element: telperion_core::foliage::Element,
        include_leaves: bool,
    ) -> Result<(TreeMesh, f64), String> {
        let t0 = Instant::now();
        let (mut mesh, _) = build_tree_mesh(tree, traits, surface, element, include_leaves);
        apply_rosette_and_bases(tree, traits, family, include_leaves, &mut mesh)?;
        Ok((mesh, t0.elapsed().as_secs_f64() * 1e3))
    }

    /// Time full single-threaded CPU mesh realization over 12 seeds (`1001..=1012`) for all 5 species @40.
    pub fn run_realize_bench(mc: &ModelConstants) -> Result<(), String> {
        let seeds: [u64; 12] = [1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 1011, 1012];
        let specs = [
            ("oregon-white-oak", Traits::oak()),
            ("norway-spruce", Traits::spruce()),
            ("silver-birch", Traits::birch()),
            ("european-beech", Traits::beech()),
            ("date-palm", Traits::palm()),
        ];
        println!("=== 12-Seed Full CPU Realization Benchmark (Age 40, single-threaded) ===");
        println!("| Species | Grow med ms | Bare real ms | Leafed real ms | Total med ms | Med pts | Max inst |");
        println!("|---|--:|--:|--:|--:|--:|--:|");
        for (id, tr) in specs {
            let (family, surface, element) = load_preset_surface_and_element(id, &tr)?;
            let mut grow_v = Vec::with_capacity(12);
            let mut bare_v = Vec::with_capacity(12);
            let mut leaf_v = Vec::with_capacity(12);
            let mut tot_v = Vec::with_capacity(12);
            let mut pts_v = Vec::with_capacity(12);
            let mut max_inst = 0usize;
            for &seed in &seeds {
                let t_g = Instant::now();
                let tree = grow(&tr, mc, seed, 40);
                let g_ms = t_g.elapsed().as_secs_f64() * 1e3;
                let (_, b_ms) = build_full_tree_mesh(&tree, &tr, &family, &surface, element.clone(), false)?;
                let (m_l, l_ms) = build_full_tree_mesh(&tree, &tr, &family, &surface, element.clone(), true)?;
                grow_v.push(g_ms); bare_v.push(b_ms); leaf_v.push(l_ms);
                tot_v.push(g_ms + l_ms); pts_v.push(m_l.curve.points.len() as f64);
                max_inst = max_inst.max(m_l.foliage.instances.len());
            }
            println!(
                "| {id:<16} | {:11.1} | {:12.1} | {:14.1} | {:12.1} | {:7.0} | {:8} |",
                median(&mut grow_v), median(&mut bare_v), median(&mut leaf_v),
                median(&mut tot_v), median(&mut pts_v), max_inst
            );
        }
        Ok(())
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
        let (mut family, surface, element) = load_preset_surface_and_element(preset_id, traits)?;

        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        let mut renderer = Renderer::new(gpu, STILL_FORMAT);
        family.skeleton.seed = 1001;
        renderer.set_family(&family);
        renderer.set_view(View::Whole);

        let aspect = f64::from(width) / f64::from(height);
        for (age, seed, tree) in trees {
            family.skeleton.seed = *seed as u32;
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
                    build_full_tree_mesh(tree, traits, &family, &surface, element.clone(), leaves)?;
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
