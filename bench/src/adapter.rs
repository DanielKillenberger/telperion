//! Code-verified stills adapter (`--features stills`): converts `BenchTree` into
//! `telperion_core::mesh::TreeMesh` (`Curve` + `foliage::Instances` + preset `Element`)
//! and renders bare + leafed PNGs on PR #163's exact camera frames via `telperion_render`.

#[cfg(feature = "stills")]
pub mod render_stills {
    use std::path::Path;

    use telperion_core::foliage::{Instances, Reference};
    use telperion_core::math::Vec3;
    use telperion_core::mesh::{Foliage, TreeMesh};
    use telperion_core::presets::Preset;
    use telperion_core::surface::{
        Bounds, Curve, CurveCluster, CurvePoint, CurveRun, CLUSTER, LEVELS,
    };
    use telperion_render::{
        hero_pose, render, write_png, Gpu, Level, Renderer, View, GROUND_REACH, STILL_FORMAT,
    };

    use crate::arena::mark_main_stem;
    use crate::grow::BenchTree;
    use crate::rng::{any_perp, cross, key_mix, rodrigues, unit_f64, unit_or, V3};
    use crate::traits::Traits;

    /// Swap bench Z-up to `telperion_core` Y-up (`(x, y, z) -> (x, z, -y)` right-handed).
    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    /// Build `TreeMesh` from a sagged `BenchTree` using the preset's GPU leaf `Element`.
    pub fn build_tree_mesh(
        tree: &BenchTree,
        traits: &Traits,
        element: telperion_core::foliage::Element,
        include_leaves: bool,
    ) -> TreeMesh {
        let arena = &tree.arena;
        let segs = &arena.segs;
        let pose = &tree.sagged;
        let n = segs.len();
        let is_main = mark_main_stem(segs);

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
        let mut include_pt = |p: Vec3, r: f64| {
            min_b = Vec3::new(
                min_b.x.min(p.x - r),
                min_b.y.min(p.y - r),
                min_b.z.min(p.z - r),
            );
            max_b = Vec3::new(
                max_b.x.max(p.x + r),
                max_b.y.max(p.y + r),
                max_b.z.max(p.z + r),
            );
        };

        for (run_idx, (max_r, trunk_run, chain)) in raw_runs.into_iter().enumerate() {
            let first = points.len() as u32;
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
                    let bp = to_yup(pose.bases[seg_i]);
                    include_pt(bp, r);
                    points.push(CurvePoint {
                        centre: bp,
                        radius: r,
                        along: (s.path_len - s.length).max(0.0),
                        normal: n_y,
                        binormal: b_y,
                    });
                }
                let tp = to_yup(pose.tips[seg_i]);
                let tip_r = if k + 1 == chain.len() {
                    (r * 0.75).max(0.001)
                } else {
                    r
                };
                include_pt(tp, tip_r);
                points.push(CurvePoint {
                    centre: tp,
                    radius: tip_r,
                    along: s.path_len,
                    normal: n_y,
                    binormal: b_y,
                });
            }
            let count = (points.len() as u32) - first;
            runs.push(CurveRun {
                first,
                count,
                trunk: trunk_run,
                section: None,
                largest_radius: max_r.max(0.0015),
            });

            let mut c_start = 0u32;
            while c_start + 1 < count {
                let c_count = (count - c_start).min(CLUSTER as u32);
                let g_first = first + c_start;
                let mut c_min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut c_max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                let mut lr = 0.0f64;
                let mut sr = f64::INFINITY;
                for p in &points[g_first as usize..(g_first + c_count) as usize] {
                    let r = p.radius;
                    lr = lr.max(r);
                    sr = sr.min(r);
                    c_min = Vec3::new(
                        c_min.x.min(p.centre.x - r),
                        c_min.y.min(p.centre.y - r),
                        c_min.z.min(p.centre.z - r),
                    );
                    c_max = Vec3::new(
                        c_max.x.max(p.centre.x + r),
                        c_max.y.max(p.centre.y + r),
                        c_max.z.max(p.centre.z + r),
                    );
                }
                let centre = Vec3::new(
                    0.5 * (c_min.x + c_max.x),
                    0.5 * (c_min.y + c_max.y),
                    0.5 * (c_min.z + c_max.z),
                );
                let dx = c_max.x - centre.x;
                let dy = c_max.y - centre.y;
                let dz = c_max.z - centre.z;
                clusters.push(CurveCluster {
                    run: run_idx as u32,
                    first: g_first,
                    count: c_count,
                    centre,
                    reach: (dx * dx + dy * dy + dz * dz).sqrt(),
                    bounds: Bounds {
                        min: c_min,
                        max: c_max,
                    },
                    largest_radius: lr,
                    smallest_radius: sr,
                    errors: [0.0; LEVELS],
                });
                if c_start + c_count >= count {
                    break;
                }
                c_start += c_count - 1;
            }
        }

        let mut leaf_transforms: Vec<[f32; 16]> = Vec::new();
        let mut l_min = min_b;
        let mut l_max = max_b;
        if include_leaves {
            let mut tri_area = 0.0_f64;
            for tri in element.indices.chunks_exact(3) {
                let (p0, p1, p2) = (
                    element.positions[tri[0] as usize],
                    element.positions[tri[1] as usize],
                    element.positions[tri[2] as usize],
                );
                let (ax, ay, az) = (p1.x - p0.x, p1.y - p0.y, p1.z - p0.z);
                let (bx, by, bz) = (p2.x - p0.x, p2.y - p0.y, p2.z - p0.z);
                let (cx, cy, cz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
                tri_area += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
            }
            let round_div = 1.0 + (std::f64::consts::PI - 1.0) * element.section_roundness;
            let elem_area = (tri_area / round_div).max(1e-6);
            let total_leaf: f64 = (0..n)
                .filter(|&i| segs[i].alive())
                .map(|i| arena.seg_leaf_area(i))
                .sum();
            const MAX_INSTANCES: f64 = 320_000.0;
            let effective_area = (total_leaf / MAX_INSTANCES).max(elem_area);
            let cluster_scale =
                (1.30 * (effective_area / elem_area).sqrt()).clamp(1.25, 4.0) as f32;
            for i in 0..n {
                let s = &segs[i];
                let cohorts = arena.seg_cohorts(i);
                if !s.alive() || cohorts.is_empty() {
                    continue;
                }
                let b = pose.bases[i];
                let t = pose.tips[i];
                let h = pose.headings[i];
                let sd = pose.sides[i];
                let bn = unit_or(cross(h, sd), any_perp(h));
                for c in cohorts {
                    if c.leaf_area <= 0.0 {
                        continue;
                    }
                    let n_inst = ((c.leaf_area / effective_area + 0.5).floor() as u32).max(1);
                    for slot in 0..n_inst {
                        let k =
                            key_mix(s.key, u64::from(c.birth_year), 0x4C45_4146, u64::from(slot));
                        let frac = unit_f64(k);
                        let phi = unit_f64(key_mix(k, 1, 2, 3)) * 2.0 * std::f64::consts::PI;
                        let tilt = 0.45 + 1.05 * unit_f64(key_mix(k, 4, 5, 6));
                        let rad_reach =
                            traits.fine_shoot_len_m * (0.60 + 3.2 * unit_f64(key_mix(k, 7, 8, 9)));
                        let radial = [
                            sd[0] * phi.cos() + bn[0] * phi.sin(),
                            sd[1] * phi.cos() + bn[1] * phi.sin(),
                            sd[2] * phi.cos() + bn[2] * phi.sin(),
                        ];
                        let dir = unit_or(
                            rodrigues(h, unit_or(cross(h, radial), bn), tilt),
                            radial,
                        );
                        let p_zup = [
                            b[0] + frac * (t[0] - b[0]) + dir[0] * rad_reach,
                            b[1] + frac * (t[1] - b[1]) + dir[1] * rad_reach,
                            b[2] + frac * (t[2] - b[2]) + dir[2] * rad_reach,
                        ];
                        let p = to_yup(p_zup);
                        l_min = Vec3::new(
                            l_min.x.min(p.x - 0.2),
                            l_min.y.min(p.y - 0.2),
                            l_min.z.min(p.z - 0.2),
                        );
                        l_max = Vec3::new(
                            l_max.x.max(p.x + 0.2),
                            l_max.y.max(p.y + 0.2),
                            l_max.z.max(p.z + 0.2),
                        );

                        let y_ax = to_yup(dir);
                        let x_ax = to_yup(unit_or(cross(dir, [0.0, 0.0, 1.0]), sd));
                        let z_ax = Vec3::new(
                            x_ax.y * y_ax.z - x_ax.z * y_ax.y,
                            x_ax.z * y_ax.x - x_ax.x * y_ax.z,
                            x_ax.x * y_ax.y - x_ax.y * y_ax.x,
                        );
                        let sc = cluster_scale;
                        leaf_transforms.push([
                            x_ax.x as f32 * sc,
                            x_ax.y as f32 * sc,
                            x_ax.z as f32 * sc,
                            0.0,
                            y_ax.x as f32 * sc,
                            y_ax.y as f32 * sc,
                            y_ax.z as f32 * sc,
                            0.0,
                            z_ax.x as f32 * sc,
                            z_ax.y as f32 * sc,
                            z_ax.z as f32 * sc,
                            0.0,
                            p.x as f32,
                            p.y as f32,
                            p.z as f32,
                            1.0,
                        ]);
                    }
                }
            }
        }

        let reference = Reference::spanning(l_min, l_max);
        let mut instances = Instances::new(reference);
        for m in &leaf_transforms {
            instances.push(m);
        }

        let height = (max_b.y - min_b.y).max(0.1);
        TreeMesh {
            wood: None,
            curve: Curve {
                points,
                runs,
                clusters,
                sections: Vec::new(),
                lobes: 0,
                lobe_depth: 0.0,
                twist_rate: 0.0,
                height,
            },
            foliage: Foliage { element, instances },
            organ: None,
            bounds: Bounds {
                min: l_min,
                max: l_max,
            },
        }
    }

    /// Render bare + leafed PNG stills for any preset on PR #163's exact camera framing.
    pub fn render_species_stills(
        preset_id: &str,
        file_prefix: &str,
        trees: &[(u32, u64, BenchTree)],
        traits: &Traits,
        out_dir: &Path,
        width: u32,
        height: u32,
    ) -> Result<(), String> {
        std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
        let preset = Preset::from_id(preset_id)
            .ok_or_else(|| format!("missing preset `{preset_id}`"))?;
        let mut family = preset.parameters();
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
            // PR #163 exact framing (`fn-351/LOAD-WOOD-RESULT.md:114`).
            let (half_w, frame_h) = match *age {
                0..=60 => (8.0, 14.0),
                61..=160 => (20.0, 30.0),
                _ => (32.0, 40.0),
            };
            let frame_bounds = Bounds {
                min: Vec3::new(-half_w, 0.0, -half_w),
                max: Vec3::new(half_w, frame_h, half_w),
            };
            let camera = hero_pose(frame_bounds, aspect, GROUND_REACH);

            for (label, leaves) in [("bare", false), ("leafed", true)] {
                let mesh = build_tree_mesh(tree, traits, element.clone(), leaves);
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
                    "wrote {} ({} curve pts, {} leaf inst)",
                    path.display(),
                    mesh.curve.points.len(),
                    mesh.foliage.instances.len()
                );
            }
        }
        Ok(())
    }
}
