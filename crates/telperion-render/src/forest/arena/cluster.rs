//! 4-level Morton-ordered spatial foliage cluster hierarchy (`L0` leaves ->
//! `L1` 4-leaf -> `L2` 16-leaf -> `L3` 64-leaf clusters).
//!
//! Built bottom-up over each tree's packed 12-byte [`Leaf`] placements with
//! zero species branches and zero impostor billboards: every cluster renders
//! using the bucket's own `Element` geometry, stores area-conserving scale,
//! hemisphere-aligned mean orientation, local centroid, anchor limb, parent
//! pointer + anchor flag, and true spatial bounding radius so
//! `forest_foliage_select.wgsl` can split `L3 -> L2 -> L1 -> L0` continuously
//! without double-drawing or popping.

use bytemuck::{Pod, Zeroable};
use telperion_core::foliage::{Leaf, Reference, WITHERED};

use super::f16_abs;

/// Fanout per hierarchy level (`L1 = 4`, `L2 = 16`, `L3 = 64` leaves/cluster).
pub(crate) const CLUSTER_FANOUT: usize = 4;

/// Sentinel in low 31 bits of [`ClusterNodeGpu::parent_anchor`] indicating no parent.
pub(crate) const NO_PARENT_CLUSTER: u32 = 0x7FFF_FFFF;

/// Bit 31 of [`ClusterNodeGpu::parent_anchor`]: marks the anchor child of its parent.
pub(crate) const CLUSTER_ANCHOR_BIT: u32 = 0x8000_0000;

/// Bit 16 of [`ClusterNodeGpu::sky_vis`]: anchor leaf's spray chirality flip bit,
/// propagated bottom-up (`L0 -> L1 -> L2 -> L3`) so anchor transitions never mirror-pop.
pub(crate) const CLUSTER_CHIRALITY_BIT: u32 = 1 << 16;

/// Projected cluster radius thresholds (pixels) over which a cluster splits
/// continuously into its children (`split_t = smoothstep(LO, HI, err)`).
pub(crate) const CLUSTER_SPLIT_LO_PX: f32 = 2.8;
pub(crate) const CLUSTER_SPLIT_HI_PX: f32 = 5.6;

/// Size in bytes of one [`ClusterNodeGpu`] record (`28` bytes).
pub(crate) const CLUSTER_NODE_BYTES: u64 = size_of::<ClusterNodeGpu>() as u64;

const QUAT_RANGE: f32 = std::f32::consts::FRAC_1_SQRT_2;
const QUAT_CODES: f32 = 1023.0;

/// One compact GPU foliage cluster node (`28` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct ClusterNodeGpu {
    /// Packed `Leaf` words (`[rot_word, xy_unorm, z_unorm | f16_scale | withered]`):
    /// decoded by the exact same `leaf.wgsl` helpers as `L0` leaves.
    pub leaf_words: [u32; 3],
    /// Local-space bounding radius (m), non-decreasing from `L1` to `L2` to `L3`.
    pub radius: f32,
    /// Low 31 bits: parent cluster index in this page (`NO_PARENT_CLUSTER` if root).
    /// Bit 31 (`CLUSTER_ANCHOR_BIT`): set on the anchor child of its parent cluster.
    pub parent_anchor: u32,
    /// Low 16 bits: anchor child's `local_limb` index for detail/Hero wind.
    /// High 16 bits: mean constituent `L0` leaf scale encoded as IEEE binary16.
    pub limb_geom: u32,
    /// Low 8 bits: area-weighted mean constituent volumetric `sky_visibility` (`0..=255`).
    /// Bits 8..9 hold the Morton level for diagnostic draws.
    pub sky_vis: u32,
}

/// Upper radius edges (m) for the CPU-only 16-bin geometric cluster radius
/// histogram used to compute a tight mathematical upper bound on frame-0
/// surviving instances (`~1.33x` spacing across `0.06 m .. 4.0 m`).
pub(crate) const CLUSTER_RADIUS_BIN_EDGES: [f32; 15] = [
    0.06, 0.08, 0.11, 0.15, 0.20, 0.27, 0.36, 0.48, 0.64, 0.85, 1.15, 1.55, 2.1, 2.9, 4.0,
];

/// Location and radius bounds of one tree's `L1`/`L2`/`L3` clusters inside a page.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ClusterSpan {
    pub l1_base: u32,
    pub l1_count: u32,
    pub l2_base: u32,
    pub l2_count: u32,
    pub l3_base: u32,
    pub l3_count: u32,
    pub max_l1_radius: f32,
    pub max_l2_radius: f32,
    pub max_l3_radius: f32,
    pub l1_bins: [u32; 16],
    pub l2_bins: [u32; 16],
    pub l3_bins: [u32; 16],
}

#[inline]
pub(crate) fn radius_bin(radius: f32) -> usize {
    for (i, &edge) in CLUSTER_RADIUS_BIN_EDGES.iter().enumerate() {
        if radius <= edge {
            return i;
        }
    }
    15
}

/// Counts clusters in `bins` whose radius may strictly exceed `r_cut`.
/// Because bin `b` holds radii `<= edge[b]` (and bin 15 holds `> edge[14]`),
/// every bin with `edge[b] > r_cut` (plus bin 15) is included conservatively.
#[inline]
pub(crate) fn count_bins_above(bins: &[u32; 16], r_cut: f32) -> u32 {
    let mut sum = bins[15];
    for (i, &edge) in CLUSTER_RADIUS_BIN_EDGES.iter().enumerate() {
        if edge > r_cut {
            sum = sum.saturating_add(bins[i]);
        }
    }
    sum
}

impl ClusterSpan {
    /// Shifts all non-empty cluster bases by `offset` (used when appending into a page).
    pub(crate) fn offset_by(mut self, offset: u32) -> Self {
        if self.l1_count > 0 {
            self.l1_base = self.l1_base.saturating_add(offset);
        }
        if self.l2_count > 0 {
            self.l2_base = self.l2_base.saturating_add(offset);
        }
        if self.l3_count > 0 {
            self.l3_base = self.l3_base.saturating_add(offset);
        }
        self
    }
}

/// Conservative number of cluster nodes (`L1 + L2 + L3`) built for `leaf_count` leaves.
pub(crate) fn estimated_cluster_count(leaf_count: usize) -> u64 {
    if leaf_count <= 1 {
        return 0;
    }
    let n1 = leaf_count.div_ceil(CLUSTER_FANOUT) as u64;
    let n2 = if n1 > 1 {
        n1.div_ceil(CLUSTER_FANOUT as u64)
    } else {
        0
    };
    let n3 = if n2 > 1 {
        n2.div_ceil(CLUSTER_FANOUT as u64)
    } else {
        0
    };
    n1 + n2 + n3
}

/// Dilates a 16-bit coordinate into bits `0, 3, 6, ..., 45` of a `u64`.
#[inline]
pub(crate) fn part1by2(n: u16) -> u64 {
    let mut x = u64::from(n);
    x = (x | (x << 16)) & 0x0000_0000_ff00_00ff;
    x = (x | (x << 8)) & 0x0000_00f0_0f00_f00f;
    x = (x | (x << 4)) & 0x0000_0c30_c30c_30c3;
    x = (x | (x << 2)) & 0x0000_2492_4924_9249;
    x
}

/// Exact 48-bit 3D Morton code from three 16-bit quantized coordinates.
#[inline]
pub(crate) fn morton3d(qx: u16, qy: u16, qz: u16) -> u64 {
    part1by2(qx) | (part1by2(qy) << 1) | (part1by2(qz) << 2)
}

/// 48-bit 3D Morton code directly from a packed [`Leaf`]'s quantized position.
#[inline]
pub(crate) fn morton3d_leaf(leaf: Leaf) -> u64 {
    let qx = (leaf[1] & 0xffff) as u16;
    let qy = (leaf[1] >> 16) as u16;
    let qz = (leaf[2] & 0xffff) as u16;
    morton3d(qx, qy, qz)
}

/// Sorts `leaves` (and optional lockstep `limbs` and `sky_vis`) in 3D Morton
/// order and appends bottom-up `L1` (4-leaf), `L2` (16-leaf), and `L3` (64-leaf)
/// cluster nodes into `out_clusters`, linking `parent_anchor` pointers cleanly.
pub(crate) fn build_morton_clusters(
    leaves: &mut [Leaf],
    mut limbs: Option<&mut [u32]>,
    mut sky_vis: Option<&mut [u8]>,
    reference: Reference,
    elem_sphere: [f32; 4],
    elem_normal: [f32; 3],
    out_clusters: &mut Vec<ClusterNodeGpu>,
) -> ClusterSpan {
    let n0 = leaves.len();
    if n0 == 0 {
        return ClusterSpan::default();
    }

    // 1. Morton-sort leaves (and optional limbs / sky_vis in lockstep).
    if n0 > 1 {
        let mut order: Vec<(u64, u32)> = leaves
            .iter()
            .enumerate()
            .map(|(i, &leaf)| (morton3d_leaf(leaf), i as u32))
            .collect();
        order.sort_unstable_by_key(|&(code, _)| code);

        let sorted_leaves: Vec<Leaf> = order.iter().map(|&(_, i)| leaves[i as usize]).collect();
        leaves.copy_from_slice(&sorted_leaves);
        if let Some(limbs_slice) = limbs.as_deref_mut() {
            if limbs_slice.len() == n0 {
                let sorted_limbs: Vec<u32> = order
                    .iter()
                    .map(|&(_, i)| limbs_slice[i as usize])
                    .collect();
                limbs_slice.copy_from_slice(&sorted_limbs);
            }
        }
        if let Some(sky_slice) = sky_vis.as_deref_mut() {
            if sky_slice.len() == n0 {
                let sorted_sky: Vec<u8> =
                    order.iter().map(|&(_, i)| sky_slice[i as usize]).collect();
                sky_slice.copy_from_slice(&sorted_sky);
            }
        }
    }

    if n0 == 1 {
        return ClusterSpan::default();
    }

    let box_min = [
        reference.min.x as f32,
        reference.min.y as f32,
        reference.min.z as f32,
    ];
    let box_ext = [
        reference.extent.x as f32,
        reference.extent.y as f32,
        reference.extent.z as f32,
    ];
    let elem_center = [elem_sphere[0], elem_sphere[1], elem_sphere[2]];
    let elem_r = elem_sphere[3].max(1e-4);

    out_clusters.reserve(estimated_cluster_count(n0) as usize);

    // 2. Build L1 fine clusters (fanout 4 over Morton-sorted L0 leaves).
    let l1_base = out_clusters.len() as u32;
    let n1 = n0.div_ceil(CLUSTER_FANOUT);
    let mut max_l1_radius = 0.0_f32;
    let mut l1_bins = [0u32; 16];

    for g in 0..n1 {
        let start = g * CLUSTER_FANOUT;
        let end = (start + CLUSTER_FANOUT).min(n0);
        let count = end - start;

        let mut pos_buf = [[0.0_f32; 3]; CLUSTER_FANOUT];
        let mut scale_buf = [0.0_f32; CLUSTER_FANOUT];
        let mut quat_buf = [[1.0_f32, 0.0, 0.0, 0.0]; CLUSTER_FANOUT];

        let mut sum_w = 0.0_f32;
        let mut sum_s = 0.0_f32;
        let mut sum_sky_w = 0.0_f32;
        let mut sum_sky_u = 0.0_f32;
        let mut withered_w = 0.0_f32;
        let mut center = [0.0_f32; 3];

        for k in 0..count {
            let leaf = leaves[start + k];
            let p = decode_pos(leaf, box_min, box_ext);
            let s = f16_abs((leaf[2] >> 16) as u16);
            let s = if s.is_finite() && s > 0.0 { s } else { 0.0 };
            let w = s * s;
            let sv = sky_vis
                .as_deref()
                .filter(|slice| slice.len() == n0)
                .map_or(255.0_f32, |slice| f32::from(slice[start + k]));
            pos_buf[k] = p;
            scale_buf[k] = s;
            quat_buf[k] = decode_quat(leaf[0]);
            sum_w += w;
            sum_s += s;
            sum_sky_w += sv * w;
            sum_sky_u += sv;
            if (leaf[2] & WITHERED) != 0 {
                withered_w += w;
            }
            center[0] += p[0] * w;
            center[1] += p[1] * w;
            center[2] += p[2] * w;
        }
        if sum_w > 1e-12 {
            center[0] /= sum_w;
            center[1] /= sum_w;
            center[2] /= sum_w;
        } else {
            let inv = 1.0 / count as f32;
            for p in &pos_buf[..count] {
                center[0] += p[0] * inv;
                center[1] += p[1] * inv;
                center[2] += p[2] * inv;
            }
        }

        // Swap the child closest to the area-weighted centroid into slot 0 (anchor).
        let mut anchor_k = 0usize;
        let mut best_d2 = f32::INFINITY;
        for (k, p) in pos_buf[..count].iter().enumerate() {
            let d2 = dist2(*p, center);
            if d2 < best_d2 {
                best_d2 = d2;
                anchor_k = k;
            }
        }
        if anchor_k != 0 {
            leaves.swap(start, start + anchor_k);
            if let Some(limbs_slice) = limbs.as_deref_mut() {
                if limbs_slice.len() == n0 {
                    limbs_slice.swap(start, start + anchor_k);
                }
            }
            if let Some(sky_slice) = sky_vis.as_deref_mut() {
                if sky_slice.len() == n0 {
                    sky_slice.swap(start, start + anchor_k);
                }
            }
            pos_buf.swap(0, anchor_k);
            scale_buf.swap(0, anchor_k);
            quat_buf.swap(0, anchor_k);
        }

        let q_ref = quat_buf[0];
        let mut q_acc = [0.0_f32; 4];
        let mut sphere_centers = [[0.0_f32; 3]; CLUSTER_FANOUT];
        let mut sphere_radii = [0.0_f32; CLUSTER_FANOUT];
        let mut radius = 1e-4_f32;
        for k in 0..count {
            let w = if sum_w > 1e-12 {
                scale_buf[k] * scale_buf[k]
            } else {
                1.0
            };
            let q = quat_buf[k];
            let sign = if dot4(q, q_ref) < 0.0 { -1.0 } else { 1.0 };
            for i in 0..4 {
                q_acc[i] += q[i] * (w * sign);
            }
            let c_k = transformed_sphere_center(pos_buf[k], quat_buf[k], elem_center, scale_buf[k]);
            let sr_k = scale_buf[k] * elem_r;
            sphere_centers[k] = c_k;
            sphere_radii[k] = sr_k;
            let r_k = dist2(c_k, center).sqrt() + sr_k;
            if r_k > radius {
                radius = r_k;
            }
        }
        let q_mean = normalize4(q_acc, q_ref);
        // Combined physical projected-area scale:
        // 1) Cauchy projection (`|n_k · n_mean|`) onto the cluster's mean face
        //    normal (exact 1.0 when siblings are co-oriented/face-on);
        // 2) Spatial bounding-sphere overlap occlusion (exact 1.0 when sibling
        //    spheres do not overlap, approaching `count^(-1/6)` as they pack).
        let proj = projected_scale_factor(
            &sphere_centers,
            &sphere_radii,
            &quat_buf,
            &scale_buf,
            q_mean,
            elem_normal,
            count,
        );
        let exact_scale = sum_w.sqrt() * proj;
        let geom_scale = (sum_s / count as f32).max(1e-4);
        let withered = withered_w * 2.0 >= sum_w && sum_w > 0.0;
        let local_limb = limbs
            .as_deref()
            .and_then(|l| l.get(start).copied())
            .unwrap_or(0);
        let leaf_words =
            pack_cluster_words(q_mean, center, exact_scale, withered, box_min, box_ext);
        let limb_geom = (local_limb & 0xFFFF) | (u32::from(f32_to_f16_positive(geom_scale)) << 16);
        let mean_sky = if sum_w > 1e-12 {
            (sum_sky_w / sum_w).clamp(0.0, 255.0).round() as u32
        } else {
            (sum_sky_u / count as f32).clamp(0.0, 255.0).round() as u32
        };
        max_l1_radius = max_l1_radius.max(radius);
        l1_bins[radius_bin(radius)] += 1;
        let anchor_chir = if telperion_materials::inputs::leaf_chirality_flip(
            leaves[start][0] ^ leaves[start][1] ^ leaves[start][2],
        ) {
            CLUSTER_CHIRALITY_BIT
        } else {
            0
        };
        out_clusters.push(ClusterNodeGpu {
            leaf_words,
            radius,
            parent_anchor: NO_PARENT_CLUSTER,
            limb_geom,
            sky_vis: mean_sky.min(255) | (1 << 8) | anchor_chir,
        });
    }

    if n1 <= 1 {
        return ClusterSpan {
            l1_base,
            l1_count: n1 as u32,
            max_l1_radius,
            l1_bins,
            ..Default::default()
        };
    }

    // 3. Build L2 (fanout 4 over L1) and optional L3 (fanout 4 over L2).
    let leaf_extents: Vec<([f32; 3], f32)> = leaves
        .iter()
        .map(|&leaf| {
            let p = decode_pos(leaf, box_min, box_ext);
            let q = decode_quat(leaf[0]);
            let s = f16_abs((leaf[2] >> 16) as u16);
            let s = if s.is_finite() && s > 0.0 { s } else { 0.0 };
            (transformed_sphere_center(p, q, elem_center, s), s * elem_r)
        })
        .collect();
    let (l2_base, l2_count, max_l2_radius, l2_bins) = build_parent_level(
        out_clusters,
        l1_base,
        n1 as u32,
        &leaf_extents,
        CLUSTER_FANOUT * CLUSTER_FANOUT,
        elem_normal,
        box_min,
        box_ext,
    );
    let (l3_base, l3_count, max_l3_radius, l3_bins) = if l2_count > 1 {
        build_parent_level(
            out_clusters,
            l2_base,
            l2_count,
            &leaf_extents,
            CLUSTER_FANOUT * CLUSTER_FANOUT * CLUSTER_FANOUT,
            elem_normal,
            box_min,
            box_ext,
        )
    } else {
        (0, 0, 0.0, [0u32; 16])
    };

    ClusterSpan {
        l1_base,
        l1_count: n1 as u32,
        l2_base,
        l2_count,
        l3_base,
        l3_count,
        max_l1_radius,
        max_l2_radius,
        max_l3_radius,
        l1_bins,
        l2_bins,
        l3_bins,
    }
}

/// Builds one parent cluster level over `child_base..child_base + child_count`,
/// writing each child's `parent_anchor` pointer (and anchor bit on the closest child)
/// and computing the exact bounding radius over the parent's leaf span.
#[allow(clippy::too_many_arguments)]
fn build_parent_level(
    clusters: &mut Vec<ClusterNodeGpu>,
    child_base: u32,
    child_count: u32,
    leaf_extents: &[([f32; 3], f32)],
    leaves_per_parent: usize,
    elem_normal: [f32; 3],
    box_min: [f32; 3],
    box_ext: [f32; 3],
) -> (u32, u32, f32, [u32; 16]) {
    let level = if leaves_per_parent == CLUSTER_FANOUT * CLUSTER_FANOUT {
        2
    } else {
        3
    };
    let parent_base = clusters.len() as u32;
    let n_child = child_count as usize;
    let n_parent = n_child.div_ceil(CLUSTER_FANOUT);
    let mut max_radius = 0.0_f32;
    let mut bins = [0u32; 16];

    for g in 0..n_parent {
        let start = g * CLUSTER_FANOUT;
        let end = (start + CLUSTER_FANOUT).min(n_child);
        let count = end - start;
        let parent_idx = parent_base + g as u32;

        let mut pos_buf = [[0.0_f32; 3]; CLUSTER_FANOUT];
        let mut scale_buf = [0.0_f32; CLUSTER_FANOUT];
        let mut geom_buf = [0.0_f32; CLUSTER_FANOUT];
        let mut rad_buf = [0.0_f32; CLUSTER_FANOUT];
        let mut quat_buf = [[1.0_f32, 0.0, 0.0, 0.0]; CLUSTER_FANOUT];

        let mut sum_w = 0.0_f32;
        let mut sum_geom_w = 0.0_f32;
        let mut sum_sky_w = 0.0_f32;
        let mut sum_sky_u = 0.0_f32;
        let mut withered_w = 0.0_f32;
        let mut center = [0.0_f32; 3];

        for k in 0..count {
            let child = clusters[child_base as usize + start + k];
            let p = decode_pos(child.leaf_words, box_min, box_ext);
            let s = f16_abs((child.leaf_words[2] >> 16) as u16);
            let s = if s.is_finite() && s > 0.0 { s } else { 0.0 };
            let geom = f16_abs((child.limb_geom >> 16) as u16).max(1e-4);
            let w = s * s;
            let sv = (child.sky_vis & 0xFF) as f32;
            pos_buf[k] = p;
            scale_buf[k] = s;
            geom_buf[k] = geom;
            rad_buf[k] = child.radius;
            quat_buf[k] = decode_quat(child.leaf_words[0]);
            sum_w += w;
            sum_geom_w += geom * w;
            sum_sky_w += sv * w;
            sum_sky_u += sv;
            if (child.leaf_words[2] & WITHERED) != 0 {
                withered_w += w;
            }
            center[0] += p[0] * w;
            center[1] += p[1] * w;
            center[2] += p[2] * w;
        }
        if sum_w > 1e-12 {
            center[0] /= sum_w;
            center[1] /= sum_w;
            center[2] /= sum_w;
        } else {
            let inv = 1.0 / count as f32;
            for p in &pos_buf[..count] {
                center[0] += p[0] * inv;
                center[1] += p[1] * inv;
                center[2] += p[2] * inv;
            }
        }

        // Pick closest child as anchor and link every child's `parent_anchor`.
        let mut anchor_k = 0usize;
        let mut best_d2 = f32::INFINITY;
        for (k, p) in pos_buf[..count].iter().enumerate() {
            let d2 = dist2(*p, center);
            if d2 < best_d2 {
                best_d2 = d2;
                anchor_k = k;
            }
        }
        for k in 0..count {
            let bit = if k == anchor_k { CLUSTER_ANCHOR_BIT } else { 0 };
            clusters[child_base as usize + start + k].parent_anchor = parent_idx | bit;
        }
        let local_limb = clusters[child_base as usize + start + anchor_k].limb_geom & 0xFFFF;

        let q_ref = quat_buf[anchor_k];
        let mut q_acc = [0.0_f32; 4];
        for k in 0..count {
            let w = if sum_w > 1e-12 {
                scale_buf[k] * scale_buf[k]
            } else {
                1.0
            };
            let q = quat_buf[k];
            let sign = if dot4(q, q_ref) < 0.0 { -1.0 } else { 1.0 };
            for i in 0..4 {
                q_acc[i] += q[i] * (w * sign);
            }
        }
        let leaf_lo = (g * leaves_per_parent).min(leaf_extents.len());
        let leaf_hi = ((g + 1) * leaves_per_parent).min(leaf_extents.len());
        let mut radius = 1e-4_f32;
        for &r_c in &rad_buf[..count] {
            radius = radius.max(r_c);
        }
        for &(lp, lr) in &leaf_extents[leaf_lo..leaf_hi] {
            let r_k = dist2(lp, center).sqrt() + lr;
            if r_k > radius {
                radius = r_k;
            }
        }
        let q_mean = normalize4(q_acc, q_ref);
        let leaves_per_child = (leaves_per_parent / CLUSTER_FANOUT).max(1);
        let proj = projected_parent_scale_factor(
            &leaf_extents[leaf_lo..leaf_hi],
            leaves_per_child,
            &quat_buf,
            &scale_buf,
            q_mean,
            elem_normal,
            count,
        );
        let exact_scale = sum_w.sqrt() * proj;
        let geom_scale = if sum_w > 1e-12 {
            (sum_geom_w / sum_w).max(1e-4)
        } else {
            geom_buf[anchor_k].max(1e-4)
        };
        let withered = withered_w * 2.0 >= sum_w && sum_w > 0.0;
        let leaf_words =
            pack_cluster_words(q_mean, center, exact_scale, withered, box_min, box_ext);
        let limb_geom = local_limb | (u32::from(f32_to_f16_positive(geom_scale)) << 16);
        let mean_sky = if sum_w > 1e-12 {
            (sum_sky_w / sum_w).clamp(0.0, 255.0).round() as u32
        } else {
            (sum_sky_u / count as f32).clamp(0.0, 255.0).round() as u32
        };
        max_radius = max_radius.max(radius);
        bins[radius_bin(radius)] += 1;
        let anchor_chir =
            clusters[child_base as usize + start + anchor_k].sky_vis & CLUSTER_CHIRALITY_BIT;
        clusters.push(ClusterNodeGpu {
            leaf_words,
            radius,
            parent_anchor: NO_PARENT_CLUSTER,
            limb_geom,
            sky_vis: mean_sky.min(255) | (level << 8) | anchor_chir,
        });
    }

    (parent_base, n_parent as u32, max_radius, bins)
}

#[inline]
fn decode_pos(leaf: Leaf, box_min: [f32; 3], box_ext: [f32; 3]) -> [f32; 3] {
    let ux = (leaf[1] & 0xffff) as f32 * (1.0 / 65535.0);
    let uy = (leaf[1] >> 16) as f32 * (1.0 / 65535.0);
    let uz = (leaf[2] & 0xffff) as f32 * (1.0 / 65535.0);
    [
        box_min[0] + box_ext[0] * ux,
        box_min[1] + box_ext[1] * uy,
        box_min[2] + box_ext[2] * uz,
    ]
}

#[inline]
fn decode_quat(word: u32) -> [f32; 4] {
    let c0 = (word & 1023) as f32 / QUAT_CODES * (2.0 * QUAT_RANGE) - QUAT_RANGE;
    let c1 = ((word >> 10) & 1023) as f32 / QUAT_CODES * (2.0 * QUAT_RANGE) - QUAT_RANGE;
    let c2 = ((word >> 20) & 1023) as f32 / QUAT_CODES * (2.0 * QUAT_RANGE) - QUAT_RANGE;
    let dropped = (1.0 - c0 * c0 - c1 * c1 - c2 * c2).max(0.0).sqrt();
    match word >> 30 {
        0 => [dropped, c0, c1, c2],
        1 => [c0, dropped, c1, c2],
        2 => [c0, c1, dropped, c2],
        _ => [c0, c1, c2, dropped],
    }
}

fn encode_quat(q: [f32; 4]) -> u32 {
    let mut largest = 0usize;
    for i in 1..4 {
        if q[i].abs() > q[largest].abs() {
            largest = i;
        }
    }
    let sign = if q[largest] < 0.0 { -1.0 } else { 1.0 };
    let mut word = (largest as u32) << 30;
    let mut slot = 0u32;
    for (i, &v) in q.iter().enumerate() {
        if i == largest {
            continue;
        }
        let code = (((v * sign + QUAT_RANGE) / (2.0 * QUAT_RANGE)).clamp(0.0, 1.0) * QUAT_CODES)
            .round() as u32;
        word |= (code.min(1023)) << (slot * 10);
        slot += 1;
    }
    word
}

fn pack_cluster_words(
    q: [f32; 4],
    pos: [f32; 3],
    scale: f32,
    withered: bool,
    box_min: [f32; 3],
    box_ext: [f32; 3],
) -> Leaf {
    let unorm = |v: f32, lo: f32, ext: f32| -> u32 {
        if ext <= 0.0 || !v.is_finite() {
            return 0;
        }
        (((v - lo) / ext).clamp(0.0, 1.0) * 65535.0).round() as u32
    };
    let qx = unorm(pos[0], box_min[0], box_ext[0]);
    let qy = unorm(pos[1], box_min[1], box_ext[1]);
    let qz = unorm(pos[2], box_min[2], box_ext[2]);
    let scale_bits = u32::from(f32_to_f16_positive(scale)) << 16;
    let w_bit = if withered { WITHERED } else { 0 };
    [encode_quat(q), qx | (qy << 16), qz | scale_bits | w_bit]
}

fn f32_to_f16_positive(v: f32) -> u16 {
    if !v.is_finite() {
        return 0x7bff;
    }
    let v = v.abs();
    let bits = v.to_bits();
    let exponent = ((bits >> 23) & 0xff) as i32 - 127;
    let mantissa = bits & 0x007f_ffff;
    if exponent > 15 {
        return 0x7bff;
    }
    if exponent < -24 {
        return 0;
    }
    let (shift, mantissa) = if exponent < -14 {
        ((-14 - exponent) as u32, mantissa | 0x0080_0000)
    } else {
        (0, mantissa)
    };
    let low = 13 + shift;
    let kept = mantissa >> low;
    let half = 1u32 << (low - 1);
    let remainder = mantissa & ((1u32 << low) - 1);
    let round = u32::from(remainder > half || (remainder == half && (kept & 1) == 1));
    let stored = kept + round;
    let exp_out = if exponent < -14 { 0 } else { exponent + 15 } as u32;
    ((exp_out << 10) + stored).min(0x7bff) as u16
}

/// Parent-level (`L2`/`L3`) projected-area scale factor driven by actual
/// cross-child constituent leaf bounding-sphere overlap (so separated
/// non-overlapping leaves whose enclosing `L1`/`L2` spheres touch still
/// preserve exact summed area) plus Cauchy face-normal projection.
fn projected_parent_scale_factor(
    leaf_extents: &[([f32; 3], f32)],
    leaves_per_child: usize,
    quats: &[[f32; 4]],
    scales: &[f32],
    q_mean: [f32; 4],
    elem_normal: [f32; 3],
    count: usize,
) -> f32 {
    if count <= 1 {
        return 1.0;
    }
    let n = leaf_extents.len();
    let mut sum_leaf_ov = 0.0_f32;
    if n > 1 {
        for i in 0..n {
            let ci = i / leaves_per_child;
            let (pi, ri) = leaf_extents[i];
            let mut clear = 1.0_f32;
            for (j, &(pj, rj)) in leaf_extents.iter().enumerate() {
                if j / leaves_per_child == ci {
                    continue;
                }
                let r_sum = ri + rj;
                if r_sum > 1e-6 {
                    let d = dist2(pi, pj).sqrt();
                    if d < r_sum {
                        let ov_ij = (1.0 - d / r_sum).sqrt();
                        clear *= 1.0 - ov_ij;
                    }
                }
            }
            sum_leaf_ov += 1.0 - clear;
        }
    }
    let ov = if n > 0 {
        (sum_leaf_ov / n as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let min_occ = (count as f32).powf(-1.0 / 6.0);
    let occ = 1.0 - ov * (1.0 - min_occ);
    let cauchy = cauchy_normal_factor(quats, scales, q_mean, elem_normal, count, min_occ);
    (occ * cauchy).clamp(min_occ, 1.0)
}

fn cauchy_normal_factor(
    quats: &[[f32; 4]],
    scales: &[f32],
    q_mean: [f32; 4],
    elem_normal: [f32; 3],
    count: usize,
    min_occ: f32,
) -> f32 {
    let n_len2 = elem_normal[0] * elem_normal[0]
        + elem_normal[1] * elem_normal[1]
        + elem_normal[2] * elem_normal[2];
    if n_len2 <= 0.25 {
        return 1.0;
    }
    let n_mean = rotate_vec3(q_mean, elem_normal);
    let mut proj_w = 0.0_f32;
    let mut tot_w = 0.0_f32;
    for k in 0..count {
        let w = scales[k] * scales[k];
        let n_k = rotate_vec3(quats[k], elem_normal);
        let cos_k = (n_k[0] * n_mean[0] + n_k[1] * n_mean[1] + n_k[2] * n_mean[2])
            .abs()
            .clamp(0.0, 1.0);
        proj_w += w * cos_k;
        tot_w += w;
    }
    if tot_w > 1e-12 {
        (proj_w / tot_w).sqrt().clamp(min_occ, 1.0)
    } else {
        1.0
    }
}

/// Combined geometric projected-area scale factor in `[count^(-1/6), 1.0]`:
/// - Returns exact `1.0` when `count <= 1` or when siblings are co-oriented
///   and have non-overlapping bounding spheres (`d >= r_i + r_j`).
/// - Accounts for both pairwise 3D sphere overlap (`sqrt(1 - d / (r_i + r_j))`
///   when `d < r_i + r_j`, strictly `0` when `d >= r_i + r_j`) and Cauchy
///   projected-area foreshortening (`|n_k · n_mean|`) across tilted 3D leaves.
fn projected_scale_factor(
    centers: &[[f32; 3]],
    radii: &[f32],
    quats: &[[f32; 4]],
    scales: &[f32],
    q_mean: [f32; 4],
    elem_normal: [f32; 3],
    count: usize,
) -> f32 {
    if count <= 1 {
        return 1.0;
    }
    let mut sum_leaf_ov = 0.0_f32;
    for i in 0..count {
        let mut clear = 1.0_f32;
        for j in 0..count {
            if i == j {
                continue;
            }
            let r_sum = radii[i] + radii[j];
            if r_sum > 1e-6 {
                let d = dist2(centers[i], centers[j]).sqrt();
                if d < r_sum {
                    let ov_ij = (1.0 - d / r_sum).sqrt();
                    clear *= 1.0 - ov_ij;
                }
            }
        }
        sum_leaf_ov += 1.0 - clear;
    }
    let ov = (sum_leaf_ov / count as f32).clamp(0.0, 1.0);
    let min_occ = (count as f32).powf(-1.0 / 6.0);
    let occ = 1.0 - ov * (1.0 - min_occ);
    let cauchy = cauchy_normal_factor(quats, scales, q_mean, elem_normal, count, min_occ);
    (occ * cauchy).clamp(min_occ, 1.0)
}

#[inline]
fn rotate_vec3(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let (qw, qx, qy, qz) = (q[0], q[1], q[2], q[3]);
    let tx = 2.0 * (qy * v[2] - qz * v[1]);
    let ty = 2.0 * (qz * v[0] - qx * v[2]);
    let tz = 2.0 * (qx * v[1] - qy * v[0]);
    [
        v[0] + qw * tx + (qy * tz - qz * ty),
        v[1] + qw * ty + (qz * tx - qx * tz),
        v[2] + qw * tz + (qx * ty - qy * tx),
    ]
}

#[inline]
fn transformed_sphere_center(pos: [f32; 3], q: [f32; 4], center: [f32; 3], scale: f32) -> [f32; 3] {
    let r = rotate_vec3(q, [center[0] * scale, center[1] * scale, center[2] * scale]);
    [pos[0] + r[0], pos[1] + r[1], pos[2] + r[2]]
}

#[inline]
fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[inline]
fn dot4(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

fn normalize4(q: [f32; 4], fallback: [f32; 4]) -> [f32; 4] {
    let len = dot4(q, q).sqrt();
    if len > 1e-8 && len.is_finite() {
        [q[0] / len, q[1] / len, q[2] / len, q[3] / len]
    } else {
        fallback
    }
}

/// TRIAL ONLY: leaves in Morton order and every level above them.
pub fn trial_levels(inst: &telperion_core::foliage::Instances, element: &telperion_core::foliage::Element, deepest: usize)
    -> Vec<(Vec<Leaf>, f32)> {
    let mut leaves = inst.leaves.clone();
    let sphere = crate::select::frame::cull_sphere(element);
    let normal = super::foliage::element_mean_normal(element);
    let mut nodes = Vec::new();
    let span = build_morton_clusters(&mut leaves, None, None, inst.reference, sphere, normal, &mut nodes);
    let mut out = vec![(leaves.clone(), 0.0)];
    let r = inst.reference;
    let lo = [r.min.x as f32, r.min.y as f32, r.min.z as f32];
    let ex = [r.extent.x as f32, r.extent.y as f32, r.extent.z as f32];
    let mean = |v: &[ClusterNodeGpu]| v.iter().map(|c| c.radius).sum::<f32>() / v.len().max(1) as f32;
    let mut spans = vec![(span.l1_base, span.l1_count), (span.l2_base, span.l2_count), (span.l3_base, span.l3_count)];
    let extents: Vec<([f32; 3], f32)> = leaves.iter().map(|&l| {
        let s = f16_abs((l[2] >> 16) as u16);
        (transformed_sphere_center(decode_pos(l, lo, ex), decode_quat(l[0]), [sphere[0], sphere[1], sphere[2]], s), s * sphere[3].max(1e-4))
    }).collect();
    let mut per = 64;
    while spans.len() < deepest && spans.last().unwrap().1 > 4 {
        per *= 4;
        let (b, n) = *spans.last().unwrap();
        let (base, count, ..) = build_parent_level(&mut nodes, b, n, &extents, per, normal, lo, ex);
        spans.push((base, count));
    }
    for (b, n) in spans {
        if n > 0 {
            let v = &nodes[b as usize..(b + n) as usize];
            out.push((v.iter().map(|c| c.leaf_words).collect(), mean(v)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{math::Vec3, mesh, presets::Preset};

    #[test]
    fn part1by2_and_morton3d_are_bit_exact() {
        for i in 0..16u32 {
            assert_eq!(part1by2(1u16 << i), 1u64 << (3 * i), "bit {i}");
        }
        assert_eq!(morton3d(0, 0, 0), 0);
        assert_eq!(morton3d(1, 0, 0), 1);
        assert_eq!(morton3d(0, 1, 0), 2);
        assert_eq!(morton3d(0, 0, 1), 4);
        assert_eq!(morton3d(0xffff, 0xffff, 0xffff), (1u64 << 48) - 1);
    }

    #[test]
    fn quaternion_roundtrip_stays_accurate() {
        let samples = [
            [1.0_f32, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.5, 0.5, -0.5, 0.5],
            [0.70710678, -0.4, 0.5, 0.3],
        ];
        for raw in samples {
            let q = normalize4(raw, [1.0, 0.0, 0.0, 0.0]);
            let decoded = decode_quat(encode_quat(q));
            let alignment = dot4(q, decoded).abs();
            assert!(
                alignment > 0.99999,
                "quat {q:?} decoded to {decoded:?} (alignment={alignment})"
            );
        }
    }

    #[test]
    fn cluster_hierarchy_conserves_area_monotonicity_and_lockstep_limbs() {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.skeleton.seed = 42;
        family.age = 16.0;
        let built = mesh::drawn(&family).expect("oak grew");
        let reference = built.foliage.instances.reference;
        let elem_sphere = crate::select::frame::sphere(&built.foliage.element);

        let mut leaves = built.foliage.instances.leaves.clone();
        let n0 = leaves.len();
        assert!(
            n0 > 64,
            "expected >64 leaves for 4-level hierarchy, got {n0}"
        );
        let mut limbs: Vec<u32> = (0..n0 as u32).map(|i| (i * 17) % 113).collect();
        let mut sky_vis: Vec<u8> = (0..n0).map(|i| ((i * 29 + 13) % 256) as u8).collect();
        let orig_pairs: std::collections::HashMap<(Leaf, u32, u8), usize> = {
            let mut m = std::collections::HashMap::new();
            for ((&l, &lb), &sv) in leaves.iter().zip(&limbs).zip(&sky_vis) {
                *m.entry((l, lb, sv)).or_insert(0) += 1;
            }
            m
        };

        let mut clusters = Vec::new();
        let span = build_morton_clusters(
            &mut leaves,
            Some(&mut limbs),
            Some(&mut sky_vis),
            reference,
            elem_sphere,
            [0.0, 0.0, 1.0],
            &mut clusters,
        );

        assert_eq!(span.l1_count as usize, n0.div_ceil(CLUSTER_FANOUT));
        assert_eq!(
            span.l2_count as usize,
            (span.l1_count as usize).div_ceil(CLUSTER_FANOUT)
        );
        assert_eq!(
            span.l3_count as usize,
            (span.l2_count as usize).div_ceil(CLUSTER_FANOUT)
        );
        assert_eq!(
            clusters.len(),
            (span.l1_count + span.l2_count + span.l3_count) as usize
        );

        // Lockstep permutation preserved exact (leaf, limb, sky_vis) multiset.
        let mut after_pairs = std::collections::HashMap::new();
        for ((&l, &lb), &sv) in leaves.iter().zip(&limbs).zip(&sky_vis) {
            *after_pairs.entry((l, lb, sv)).or_insert(0) += 1;
        }
        assert_eq!(orig_pairs, after_pairs);

        // Overlap-driven 3D self-occlusion bounds: each parent group's area lies
        // between its volumetric `count^(-1/3)` floor (coincident siblings) and
        // its exact summed child area `sum(s_k^2)` ceiling (non-overlapping siblings).
        let leaf_area = |w: Leaf| {
            let s = f64::from(f16_abs((w[2] >> 16) as u16));
            s * s
        };
        let l1 = &clusters[span.l1_base as usize..(span.l1_base + span.l1_count) as usize];
        let l2 = &clusters[span.l2_base as usize..(span.l2_base + span.l2_count) as usize];
        let l3 = &clusters[span.l3_base as usize..(span.l3_base + span.l3_count) as usize];
        let areas_l0: Vec<f64> = leaves.iter().copied().map(leaf_area).collect();
        let areas_l1: Vec<f64> = l1.iter().map(|c| leaf_area(c.leaf_words)).collect();
        let areas_l2: Vec<f64> = l2.iter().map(|c| leaf_area(c.leaf_words)).collect();
        let areas_l3: Vec<f64> = l3.iter().map(|c| leaf_area(c.leaf_words)).collect();
        for (name, parents, children) in [
            ("L1", &areas_l1, &areas_l0),
            ("L2", &areas_l2, &areas_l1),
            ("L3", &areas_l3, &areas_l2),
        ] {
            for (g, (&p_area, chunk)) in parents
                .iter()
                .zip(children.chunks(CLUSTER_FANOUT))
                .enumerate()
            {
                let sum: f64 = chunk.iter().sum();
                let lo = sum * (chunk.len() as f64).powf(-1.0 / 3.0) * (1.0 - 3e-3);
                let hi = sum * (1.0 + 3e-3);
                assert!(
                    p_area >= lo && p_area <= hi,
                    "{name}[{g}] area {p_area} outside overlap bounds [{lo}, {hi}]"
                );
            }
        }
        // Radius bin totals must exactly equal each level's cluster count.
        assert_eq!(span.l1_bins.iter().sum::<u32>(), span.l1_count);
        assert_eq!(span.l2_bins.iter().sum::<u32>(), span.l2_count);
        assert_eq!(span.l3_bins.iter().sum::<u32>(), span.l3_count);

        // Strict radius monotonicity, valid parent links, and exactly 1 anchor per group.
        for (level_name, parents, p_base, children) in [
            ("L2->L1", l2, span.l2_base, l1),
            ("L3->L2", l3, span.l3_base, l2),
        ] {
            for (g, pnode) in parents.iter().enumerate() {
                assert!(pnode.radius.is_finite() && pnode.radius > 0.0);
                let start = g * CLUSTER_FANOUT;
                let end = (start + CLUSTER_FANOUT).min(children.len());
                let mut anchors = 0usize;
                for c in &children[start..end] {
                    assert_eq!(
                        c.parent_anchor & NO_PARENT_CLUSTER,
                        p_base + g as u32,
                        "{level_name} parent pointer mismatch"
                    );
                    assert!(
                        pnode.radius + 1e-5 >= c.radius,
                        "{level_name}[{g}] spatial radius {} < child radius {}",
                        pnode.radius,
                        c.radius
                    );
                    if (c.parent_anchor & CLUSTER_ANCHOR_BIT) != 0 {
                        anchors += 1;
                    }
                }
                assert_eq!(anchors, 1, "{level_name}[{g}] must have exactly 1 anchor");
            }
        }
        assert!(l3.iter().all(|c| c.parent_anchor == NO_PARENT_CLUSTER));
    }

    #[test]
    fn cluster_hierarchy_handles_small_edge_counts() {
        let reference = Reference::spanning(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0));
        let id = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
        ];
        let leaf = reference.pack(&id);
        for &n in &[0usize, 1, 2, 4, 5, 16, 17, 64, 65] {
            let mut leaves = vec![leaf; n];
            let mut clusters = Vec::new();
            let span = build_morton_clusters(
                &mut leaves,
                None,
                None,
                reference,
                [0.0, 0.0, 0.0, 0.05],
                [0.0, 0.0, 1.0],
                &mut clusters,
            );
            assert_eq!(clusters.len() as u64, estimated_cluster_count(n));
            assert_eq!(
                clusters.len(),
                (span.l1_count + span.l2_count + span.l3_count) as usize
            );
        }
    }

    #[test]
    fn sparse_cluster_radius_includes_member_spread() {
        let reference = Reference::spanning(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 4.0, 2.0));
        let make = |x: f32, y: f32, z: f32| {
            let m = [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
            ];
            reference.pack(&m)
        };
        let leaf_r = 0.05;
        let mut leaves = vec![
            make(0.0, 1.0, 0.0),
            make(0.0, 1.0, 0.0),
            make(0.0, 1.0, 0.0),
            make(1.2, 1.0, 0.0),
        ];
        let mut clusters = Vec::new();
        let span = build_morton_clusters(
            &mut leaves,
            None,
            None,
            reference,
            [0.0, 0.0, 0.0, leaf_r],
            [0.0, 0.0, 1.0],
            &mut clusters,
        );
        assert_eq!(span.l1_count, 1);
        // Centroid is at x = 0.3, so furthest leaf at x = 1.2 is 0.9 m from centroid (+ 0.05 m leaf_r).
        assert!(
            clusters[0].radius >= 0.9 + leaf_r - 1e-3,
            "sparse cluster radius must bound outlier member spread, got {}",
            clusters[0].radius
        );
    }

    #[test]
    fn separated_nonoverlapping_leaves_preserve_exact_summed_area() {
        let reference = Reference::spanning(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 4.0, 2.0));
        let make = |x: f32, y: f32, z: f32| {
            let m = [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
            ];
            reference.pack(&m)
        };
        let leaf_r = 0.05;
        // 4 equal, separated, face-on leaves (pairwise distance >= 1.0 m >> 2 * 0.05 m):
        // zero bounding-sphere overlap, so parent area must equal 4A exactly.
        let mut separated = vec![
            make(-0.5, 1.0, 0.0),
            make(0.5, 1.0, 0.0),
            make(-0.5, 2.0, 0.0),
            make(0.5, 2.0, 0.0),
        ];
        let mut clusters = Vec::new();
        let span = build_morton_clusters(
            &mut separated,
            None,
            None,
            reference,
            [0.0, 0.0, 0.0, leaf_r],
            [0.0, 0.0, 1.0],
            &mut clusters,
        );
        assert_eq!(span.l1_count, 1);
        let p_scale = f16_abs((clusters[0].leaf_words[2] >> 16) as u16);
        let p_area = p_scale * p_scale;
        assert!(
            (p_area - 4.0).abs() < 5e-3,
            "4 non-overlapping leaves must preserve 4A summed area, got {p_area}"
        );

        // Tightly separated non-overlapping face-on leaves (d = 0.11 m > 2 * 0.05 m):
        // still zero overlap and co-oriented, so parent area must equal 4A exactly.
        let mut tight_sep = vec![
            make(-0.055, 1.0, 0.0),
            make(0.055, 1.0, 0.0),
            make(-0.055, 1.11, 0.0),
            make(0.055, 1.11, 0.0),
        ];
        let mut ts_clusters = Vec::new();
        let _ = build_morton_clusters(
            &mut tight_sep,
            None,
            None,
            reference,
            [0.0, 0.0, 0.0, leaf_r],
            [0.0, 0.0, 1.0],
            &mut ts_clusters,
        );
        let ts_scale = f16_abs((ts_clusters[0].leaf_words[2] >> 16) as u16);
        let ts_area = ts_scale * ts_scale;
        assert!(
            (ts_area - 4.0).abs() < 5e-3,
            "4 tightly separated non-overlapping face-on leaves must preserve 4A, got {ts_area}"
        );

        // 4 coincident overlapping leaves: full overlap discounts smoothly to 4^(2/3)A.
        let mut coincident = vec![make(0.0, 1.0, 0.0); 4];
        let mut c_clusters = Vec::new();
        let _ = build_morton_clusters(
            &mut coincident,
            None,
            None,
            reference,
            [0.0, 0.0, 0.0, leaf_r],
            [0.0, 0.0, 1.0],
            &mut c_clusters,
        );
        let c_scale = f16_abs((c_clusters[0].leaf_words[2] >> 16) as u16);
        let c_area = c_scale * c_scale;
        let expected_coincident = 4.0_f32.powf(2.0 / 3.0);
        assert!(
            (c_area - expected_coincident).abs() < 1e-2,
            "4 coincident leaves should project to 4^(2/3)A ({expected_coincident}), got {c_area}"
        );

        // 5 separated face-on leaves (S9 L2 case): enclosing L1 spheres overlap,
        // yet all constituent leaves are >= 0.51 m apart (>> 2 * 0.05 m), so L2
        // must preserve exact 5A summed area.
        let ref5 = Reference::spanning(Vec3::new(0.0, 0.0, -1.0), Vec3::new(4.0, 4.0, 1.0));
        let make5 = |x: f32, y: f32| {
            let m = [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 0.0, 1.0,
            ];
            ref5.pack(&m)
        };
        let mut five = vec![
            make5(0.0, 0.0),
            make5(1.0, 0.0),
            make5(0.0, 1.0),
            make5(1.0, 1.0),
            make5(1.12, 0.5),
        ];
        let mut five_clusters = Vec::new();
        let five_span = build_morton_clusters(
            &mut five,
            None,
            None,
            ref5,
            [0.0, 0.0, 0.0, leaf_r],
            [0.0, 0.0, 1.0],
            &mut five_clusters,
        );
        assert_eq!(five_span.l2_count, 1);
        let l2_s = f16_abs((five_clusters[five_span.l2_base as usize].leaf_words[2] >> 16) as u16);
        assert!(
            (l2_s * l2_s - 5.0).abs() < 1e-2,
            "5 separated non-overlapping leaves must preserve 5A at L2, got {}",
            l2_s * l2_s
        );

        // 17 separated face-on leaves on a 0.5 m grid through L3: must preserve exact 17A.
        let ref17 = Reference::spanning(Vec3::new(0.0, 0.0, -1.0), Vec3::new(4.0, 4.0, 1.0));
        let mut seventeen: Vec<Leaf> = (0..17)
            .map(|i| {
                let x = (i % 5) as f32 * 0.5;
                let y = (i / 5) as f32 * 0.5;
                let m = [
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 0.0, 1.0,
                ];
                ref17.pack(&m)
            })
            .collect();
        let mut sev_clusters = Vec::new();
        let sev_span = build_morton_clusters(
            &mut seventeen,
            None,
            None,
            ref17,
            [0.0, 0.0, 0.0, leaf_r],
            [0.0, 0.0, 1.0],
            &mut sev_clusters,
        );
        assert_eq!(sev_span.l3_count, 1);
        let l3_s = f16_abs((sev_clusters[sev_span.l3_base as usize].leaf_words[2] >> 16) as u16);
        assert!(
            (l3_s * l3_s - 17.0).abs() < 5e-2,
            "17 separated non-overlapping leaves must preserve 17A at L3, got {}",
            l3_s * l3_s
        );
    }

    #[test]
    fn anchor_chirality_bit_matches_descendant_anchor_leaf() {
        let r = Reference::spanning(Vec3::new(0.0, 0.0, -1.0), Vec3::new(4.0, 4.0, 1.0));
        let mut leaves: Vec<Leaf> = (0..25)
            .map(|i| {
                let x = (i % 5) as f32 * 0.4;
                let y = (i / 5) as f32 * 0.4;
                let m = [
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 0.0, 1.0,
                ];
                r.pack(&m)
            })
            .collect();
        let mut clusters = Vec::new();
        let span = build_morton_clusters(
            &mut leaves,
            None,
            None,
            r,
            [0.0, 0.0, 0.0, 0.05],
            [0.0, 0.0, 1.0],
            &mut clusters,
        );
        // Every L1 cluster matches its slot-0 anchor leaf's chirality bit.
        for g in 0..span.l1_count as usize {
            let c = clusters[span.l1_base as usize + g];
            let leaf = leaves[g * CLUSTER_FANOUT];
            let leaf_bit =
                telperion_materials::inputs::leaf_chirality_flip(leaf[0] ^ leaf[1] ^ leaf[2]);
            assert_eq!(
                (c.sky_vis & CLUSTER_CHIRALITY_BIT) != 0,
                leaf_bit,
                "L1 cluster {g} chirality must match its anchor leaf"
            );
        }
        // Every anchor child in L1/L2 matches its parent cluster's chirality bit.
        for (idx, c) in clusters.iter().enumerate() {
            if (c.parent_anchor & CLUSTER_ANCHOR_BIT) != 0 {
                let parent = clusters[(c.parent_anchor & !CLUSTER_ANCHOR_BIT) as usize];
                assert_eq!(
                    c.sky_vis & CLUSTER_CHIRALITY_BIT,
                    parent.sky_vis & CLUSTER_CHIRALITY_BIT,
                    "anchor cluster {idx} must match parent chirality bit"
                );
            }
        }
    }
}
