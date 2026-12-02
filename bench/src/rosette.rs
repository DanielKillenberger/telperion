//! Continuous apical rosette + persistent diamond leaf-base clothing (`--features stills`, `fn-382`).
//! Delegates rosette fronds, rachises, acanthophylls, withered skirt, and diamond leaf-base boots
//! to `telperion_core::pipeline::executor::expand` with `cauline = 0.0`, dormant when
//! `family.canopy.rosette_fronds <= 0.0 && family.canopy.leaf_bases <= 0.0`. Zero species branches.

#[cfg(feature = "stills")]
pub mod crown {
    use telperion_core::foliage::{withered, Instances, Reference, WITHERED};
    use telperion_core::math::Vec3;
    use telperion_core::mesh::{Foliage, TreeMesh};
    use telperion_core::pipeline::executor;
    use telperion_core::surface::{Bounds, CurveCluster, CurveRun};
    use telperion_core::tree::{Node, NodeKind, Tree, Year};
    use telperion_core::Family;

    use crate::arena::mark_main_stem;
    use crate::grow::BenchTree;
    use crate::rng::V3;
    use crate::traits::Traits;

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    /// Convert the living main stem (`mark_main_stem`) of `BenchTree` into a `telperion_core::tree::Tree`.
    pub fn stem_to_core_tree(tree: &BenchTree, traits: &Traits) -> Tree {
        let segs = &tree.arena.segs;
        let pose = &tree.sagged;
        let is_main = mark_main_stem(segs);
        let mut nodes: Vec<Node> = Vec::new();
        let mut keys: Vec<u32> = Vec::new();
        let mut seg_to_node = vec![u32::MAX; segs.len()];

        // Root node at stem base (`stem = false` per `telperion_core::tree::Node` contract).
        if let Some(root_seg) = segs.first() {
            if root_seg.alive() {
                let r0 = (root_seg.section / std::f64::consts::PI)
                    .sqrt()
                    .max(traits.primary_radius_m.min(0.005));
                let mut root = Node::root();
                root.position = to_yup(pose.bases[0]);
                root.radius = r0;
                root.start_radius = r0;
                root.base_radius = r0;
                root.branch = 0;
                root.kind = NodeKind::Structural;
                root.stem = false;
                nodes.push(root);
                keys.push((root_seg.key as u32) ^ 0x524F_4F54);
            }
        }

        for (i, s) in segs.iter().enumerate() {
            if !s.alive() || !is_main[i] {
                continue;
            }
            let mut par_node = if s.parent == u32::MAX {
                Some(0u32)
            } else {
                let pn = seg_to_node[s.parent as usize];
                if pn == u32::MAX {
                    continue;
                }
                Some(pn)
            };
            let r = (s.section / std::f64::consts::PI).sqrt().max(0.0015);
            let base_r = nodes.first().map(|n| n.base_radius).unwrap_or(r);
            let p0 = to_yup(pose.bases[i]);
            let p1 = to_yup(pose.tips[i]);
            let steps = ((s.length / 0.10).ceil() as usize).clamp(1, 8);
            let mut last_idx = 0u32;
            for st in 1..=steps {
                let f = (st as f64) / (steps as f64);
                let idx = nodes.len() as u32;
                let mut node = Node::root();
                node.position = Vec3::new(
                    p0.x + f * (p1.x - p0.x),
                    p0.y + f * (p1.y - p0.y),
                    p0.z + f * (p1.z - p0.z),
                );
                node.parent = par_node;
                node.radius = r;
                node.start_radius = r;
                node.base_radius = base_r;
                node.branch = idx;
                node.kind = NodeKind::Structural;
                node.stem = true;
                nodes.push(node);
                keys.push((s.key as u32).wrapping_add(st as u32));
                par_node = Some(idx);
                last_idx = idx;
            }
            seg_to_node[i] = last_idx;
        }

        let mut core_tree = Tree::default();
        core_tree.crossover = nodes.len();
        core_tree.nodes = nodes;
        core_tree.keys = keys;
        core_tree.year = Some(Year {
            age: f64::from(tree.age),
            budburst: 0.0,
            elongation: 226.0,
            expansion: 139.0,
        });
        core_tree
    }

    /// Merge apical rosette fronds, rachises, withered skirt, and persistent diamond leaf bases
    /// into `mesh` using `telperion_core::pipeline::executor::expand` (`cauline = 0.0`).
    /// Dormant (`Ok(())`) when `family.canopy.rosette_fronds <= 0.0 && family.canopy.leaf_bases <= 0.0`.
    pub fn apply_rosette_and_bases(
        tree: &BenchTree,
        traits: &Traits,
        family: &Family,
        include_leaves: bool,
        mesh: &mut TreeMesh,
    ) -> Result<(), String> {
        let has_rosette = family.canopy.rosette_fronds > 0.0;
        let has_bases = family.canopy.leaf_bases > 0.0 && family.canopy.leaf_base_length > 0.0;
        if !has_rosette && !has_bases {
            return Ok(());
        }

        let stem_tree = stem_to_core_tree(tree, traits);
        if stem_tree.nodes.len() < 2 {
            return Ok(());
        }

        let mut ros_fam = family.clone();
        ros_fam.canopy.cauline = 0.0;
        ros_fam.shell_depth = 1.0;
        let exp = executor::expand(stem_tree, &ros_fam).map_err(|e| e.to_string())?;
        let mut ros_mesh = exp.mesh().map_err(|e| e.to_string())?;
        ros_mesh.wood = None;

        // Pure apical-rosette monocot (`cauline_frac <= 0`): use the clothed stem + rosette directly.
        if traits.cauline_frac <= 0.0 {
            if !include_leaves {
                ros_mesh.foliage.instances = Instances::new(Reference::default());
            }
            *mesh = ros_mesh;
            return Ok(());
        }

        // Hybrid woody + rosette tree (e.g. oak -> palm walk): append non-stem clothing runs
        // (diamond leaf bases + frond rachises) and merge rosette leaflets into one `Instances`.
        let sec_off = mesh.curve.sections.len() as u32;
        mesh.curve.sections.extend_from_slice(&ros_mesh.curve.sections);
        for (r_idx, run) in ros_mesh.curve.runs.iter().enumerate() {
            if run.trunk {
                continue;
            }
            let src_start = run.first as usize;
            let src_end = src_start + run.count as usize;
            let dst_first = mesh.curve.points.len() as u32;
            let dst_run = mesh.curve.runs.len() as u32;
            mesh.curve.points.extend_from_slice(&ros_mesh.curve.points[src_start..src_end]);
            mesh.curve.runs.push(CurveRun {
                first: dst_first,
                count: run.count,
                trunk: false,
                section: run.section.map(|s| s + sec_off),
                largest_radius: run.largest_radius,
            });
            for cl in &ros_mesh.curve.clusters {
                if cl.run == r_idx as u32 {
                    mesh.curve.clusters.push(CurveCluster {
                        run: dst_run,
                        first: (cl.first - run.first) + dst_first,
                        ..*cl
                    });
                }
            }
        }
        mesh.curve.height = mesh.curve.height.max(ros_mesh.curve.height);

        let u_min = Vec3::new(
            mesh.bounds.min.x.min(ros_mesh.bounds.min.x),
            mesh.bounds.min.y.min(ros_mesh.bounds.min.y),
            mesh.bounds.min.z.min(ros_mesh.bounds.min.z),
        );
        let u_max = Vec3::new(
            mesh.bounds.max.x.max(ros_mesh.bounds.max.x),
            mesh.bounds.max.y.max(ros_mesh.bounds.max.y),
            mesh.bounds.max.z.max(ros_mesh.bounds.max.z),
        );
        mesh.bounds = Bounds { min: u_min, max: u_max };

        if include_leaves && !ros_mesh.foliage.instances.is_empty() {
            let old_ref = mesh.foliage.instances.reference;
            let ros_ref = ros_mesh.foliage.instances.reference;
            let old_max = old_ref.max();
            let ros_max = ros_ref.max();
            let r_min = Vec3::new(
                old_ref.min.x.min(ros_ref.min.x).min(u_min.x),
                old_ref.min.y.min(ros_ref.min.y).min(u_min.y),
                old_ref.min.z.min(ros_ref.min.z).min(u_min.z),
            );
            let r_max = Vec3::new(
                old_max.x.max(ros_max.x).max(u_max.x),
                old_max.y.max(ros_max.y).max(u_max.y),
                old_max.z.max(ros_max.z).max(u_max.z),
            );
            let merged_ref = Reference::spanning(r_min, r_max);
            let mut merged = Instances::new(merged_ref);
            for &lf in &mesh.foliage.instances.leaves {
                let m = old_ref.unpack(lf);
                let mut packed = merged_ref.pack(&m);
                if withered(lf) {
                    packed[2] |= WITHERED;
                }
                merged.leaves.push(packed);
            }
            for &lf in &ros_mesh.foliage.instances.leaves {
                let m = ros_ref.unpack(lf);
                let mut packed = merged_ref.pack(&m);
                if withered(lf) {
                    packed[2] |= WITHERED;
                }
                merged.leaves.push(packed);
            }
            mesh.foliage = Foliage {
                element: ros_mesh.foliage.element,
                instances: merged,
            };
        }
        Ok(())
    }
}
