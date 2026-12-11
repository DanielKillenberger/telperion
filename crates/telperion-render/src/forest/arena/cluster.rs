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

/// Projected cluster radius thresholds (pixels) over which a cluster splits
/// continuously into its children (`split_t = smoothstep(LO, HI, err)`).
pub(crate) const CLUSTER_SPLIT_LO_PX: f32 = 2.8;
pub(crate) const CLUSTER_SPLIT_HI_PX: f32 = 5.6;

/// Size in bytes of one [`ClusterNodeGpu`] record (`24` bytes).
pub(crate) const CLUSTER_NODE_BYTES: u64 = size_of::<ClusterNodeGpu>() as u64;

const QUAT_RANGE: f32 = std::f32::consts::FRAC_1_SQRT_2;
const QUAT_CODES: f32 = 1023.0;

/// One compact GPU foliage cluster node (`24` bytes).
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
}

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
    pub mean_l1_radius: f32,
    pub mean_l2_radius: f32,
    pub mean_l3_radius: f32,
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

/// Sorts `leaves` (and optional lockstep `limbs`) in 3D Morton order and appends
/// bottom-up `L1` (4-leaf), `L2` (16-leaf), and `L3` (64-leaf) cluster nodes
/// into `out_clusters`, linking `parent_anchor` pointers cleanly.
pub(crate) fn build_morton_clusters(
    leaves: &mut [Leaf],
    mut limbs: Option<&mut [u32]>,
    reference: Reference,
    elem_sphere: [f32; 4],
    out_clusters: &mut Vec<ClusterNodeGpu>,
) -> ClusterSpan {
    let n0 = leaves.len();
    if n0 == 0 {
        return ClusterSpan::default();
    }

    // 1. Morton-sort leaves (and optional limbs in lockstep).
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
    let mut sum_l1_radius = 0.0_f64;

    for g in 0..n1 {
        let start = g * CLUSTER_FANOUT;
        let end = (start + CLUSTER_FANOUT).min(n0);
        let count = end - start;

        let mut pos_buf = [[0.0_f32; 3]; CLUSTER_FANOUT];
        let mut scale_buf = [0.0_f32; CLUSTER_FANOUT];
        let mut quat_buf = [[1.0_f32, 0.0, 0.0, 0.0]; CLUSTER_FANOUT];

        let mut sum_w = 0.0_f32;
        let mut sum_s = 0.0_f32;
        let mut withered_w = 0.0_f32;
        let mut center = [0.0_f32; 3];

        for k in 0..count {
            let leaf = leaves[start + k];
            let p = decode_pos(leaf, box_min, box_ext);
            let s = f16_abs((leaf[2] >> 16) as u16);
            let s = if s.is_finite() && s > 0.0 { s } else { 0.0 };
            let w = s * s;
            pos_buf[k] = p;
            scale_buf[k] = s;
            quat_buf[k] = decode_quat(leaf[0]);
            sum_w += w;
            sum_s += s;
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
            pos_buf.swap(0, anchor_k);
            scale_buf.swap(0, anchor_k);
            quat_buf.swap(0, anchor_k);
        }

        let q_ref = quat_buf[0];
        let mut q_acc = [0.0_f32; 4];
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
            let r_k = dist2(c_k, center).sqrt() + scale_buf[k] * elem_r;
            if r_k > radius {
                radius = r_k;
            }
        }
        let q_mean = normalize4(q_acc, q_ref);
        // Volumetric 3D self-occlusion projection law: N leaves filling a 3D crown
        // sub-volume of radius R ~ N^(1/3) project cross-sectional area ~ N^(2/3)
        // (linear scale ~ N^(1/3) = N^(1/2) * N^(-1/6)), avoiding over-dense
        // silhouette blobs while preserving exact identity for count == 1.
        let exact_scale = sum_w.sqrt() * (count as f32).powf(-1.0 / 6.0);
        let geom_scale = (sum_s / count as f32).max(1e-4);
        let withered = withered_w * 2.0 >= sum_w && sum_w > 0.0;
        let local_limb = limbs
            .as_deref()
            .and_then(|l| l.get(start).copied())
            .unwrap_or(0);
        let leaf_words =
            pack_cluster_words(q_mean, center, exact_scale, withered, box_min, box_ext);
        let limb_geom = (local_limb & 0xFFFF) | (u32::from(f32_to_f16_positive(geom_scale)) << 16);
        max_l1_radius = max_l1_radius.max(radius);
        sum_l1_radius += f64::from(radius);
        out_clusters.push(ClusterNodeGpu {
            leaf_words,
            radius,
            parent_anchor: NO_PARENT_CLUSTER,
            limb_geom,
        });
    }
    let mean_l1_radius = (sum_l1_radius / n1.max(1) as f64) as f32;

    if n1 <= 1 {
        return ClusterSpan {
            l1_base,
            l1_count: n1 as u32,
            max_l1_radius,
            mean_l1_radius,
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
    let (l2_base, l2_count, max_l2_radius, mean_l2_radius) = build_parent_level(
        out_clusters,
        l1_base,
        n1 as u32,
        &leaf_extents,
        CLUSTER_FANOUT * CLUSTER_FANOUT,
        box_min,
        box_ext,
    );
    let (l3_base, l3_count, max_l3_radius, mean_l3_radius) = if l2_count > 1 {
        build_parent_level(
            out_clusters,
            l2_base,
            l2_count,
            &leaf_extents,
            CLUSTER_FANOUT * CLUSTER_FANOUT * CLUSTER_FANOUT,
            box_min,
            box_ext,
        )
    } else {
        (0, 0, 0.0, 0.0)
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
        mean_l1_radius,
        mean_l2_radius,
        mean_l3_radius,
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
    box_min: [f32; 3],
    box_ext: [f32; 3],
) -> (u32, u32, f32, f32) {
    let parent_base = clusters.len() as u32;
    let n_child = child_count as usize;
    let n_parent = n_child.div_ceil(CLUSTER_FANOUT);
    let mut max_radius = 0.0_f32;
    let mut sum_radius = 0.0_f64;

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
        let mut withered_w = 0.0_f32;
        let mut center = [0.0_f32; 3];

        for k in 0..count {
            let child = clusters[child_base as usize + start + k];
            let p = decode_pos(child.leaf_words, box_min, box_ext);
            let s = f16_abs((child.leaf_words[2] >> 16) as u16);
            let s = if s.is_finite() && s > 0.0 { s } else { 0.0 };
            let geom = f16_abs((child.limb_geom >> 16) as u16).max(1e-4);
            let w = s * s;
            pos_buf[k] = p;
            scale_buf[k] = s;
            geom_buf[k] = geom;
            rad_buf[k] = child.radius;
            quat_buf[k] = decode_quat(child.leaf_words[0]);
            sum_w += w;
            sum_geom_w += geom * w;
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
        // Volumetric 3D self-occlusion projection law: N leaves filling a 3D crown
        // sub-volume of radius R ~ N^(1/3) project cross-sectional area ~ N^(2/3)
        // (linear scale ~ N^(1/3) = N^(1/2) * N^(-1/6)), avoiding over-dense
        // silhouette blobs while preserving exact identity for count == 1.
        let exact_scale = sum_w.sqrt() * (count as f32).powf(-1.0 / 6.0);
        let geom_scale = if sum_w > 1e-12 {
            (sum_geom_w / sum_w).max(1e-4)
        } else {
            geom_buf[anchor_k].max(1e-4)
        };
        let withered = withered_w * 2.0 >= sum_w && sum_w > 0.0;
        let leaf_words =
            pack_cluster_words(q_mean, center, exact_scale, withered, box_min, box_ext);
        let limb_geom = local_limb | (u32::from(f32_to_f16_positive(geom_scale)) << 16);
        max_radius = max_radius.max(radius);
        sum_radius += f64::from(radius);
        clusters.push(ClusterNodeGpu {
            leaf_words,
            radius,
            parent_anchor: NO_PARENT_CLUSTER,
            limb_geom,
        });
    }

    (
        parent_base,
        n_parent as u32,
        max_radius,
        (sum_radius / n_parent.max(1) as f64) as f32,
    )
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

#[inline]
fn transformed_sphere_center(pos: [f32; 3], q: [f32; 4], center: [f32; 3], scale: f32) -> [f32; 3] {
    let vx = center[0] * scale;
    let vy = center[1] * scale;
    let vz = center[2] * scale;
    let (qw, qx, qy, qz) = (q[0], q[1], q[2], q[3]);
    let tx = 2.0 * (qy * vz - qz * vy);
    let ty = 2.0 * (qz * vx - qx * vz);
    let tz = 2.0 * (qx * vy - qy * vx);
    [
        pos[0] + vx + qw * tx + (qy * tz - qz * ty),
        pos[1] + vy + qw * ty + (qz * tx - qx * tz),
        pos[2] + vz + qw * tz + (qx * ty - qy * tx),
    ]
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
        let orig_pairs: std::collections::HashMap<(Leaf, u32), usize> = {
            let mut m = std::collections::HashMap::new();
            for (&l, &lb) in leaves.iter().zip(&limbs) {
                *m.entry((l, lb)).or_insert(0) += 1;
            }
            m
        };

        let mut clusters = Vec::new();
        let span = build_morton_clusters(
            &mut leaves,
            Some(&mut limbs),
            reference,
            elem_sphere,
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

        // Lockstep permutation preserved exact (leaf, limb) multiset.
        let mut after_pairs = std::collections::HashMap::new();
        for (&l, &lb) in leaves.iter().zip(&limbs) {
            *after_pairs.entry((l, lb)).or_insert(0) += 1;
        }
        assert_eq!(orig_pairs, after_pairs);

        // Volumetric 3D self-occlusion projection law across L0 -> L1 -> L2 -> L3
        // (`s_parent = sqrt(sum s_k^2) * count^(-1/6)`, so projected area scales as
        // `count^(2/3)` per fanout-4 merge with exact identity when `count == 1`).
        let leaf_area = |w: Leaf| {
            let s = f64::from(f16_abs((w[2] >> 16) as u16));
            s * s
        };
        let expected_parent_area = |child_areas: &[f64]| -> f64 {
            child_areas
                .chunks(CLUSTER_FANOUT)
                .map(|g| {
                    let sum: f64 = g.iter().sum();
                    sum * (g.len() as f64).powf(-1.0 / 3.0)
                })
                .sum()
        };
        let areas_l0: Vec<f64> = leaves.iter().copied().map(leaf_area).collect();
        let l1 = &clusters[span.l1_base as usize..(span.l1_base + span.l1_count) as usize];
        let l2 = &clusters[span.l2_base as usize..(span.l2_base + span.l2_count) as usize];
        let l3 = &clusters[span.l3_base as usize..(span.l3_base + span.l3_count) as usize];
        let areas_l1: Vec<f64> = l1.iter().map(|c| leaf_area(c.leaf_words)).collect();
        let areas_l2: Vec<f64> = l2.iter().map(|c| leaf_area(c.leaf_words)).collect();
        let areas_l3: Vec<f64> = l3.iter().map(|c| leaf_area(c.leaf_words)).collect();
        for (name, actual, expected) in [
            (
                "L1",
                areas_l1.iter().sum::<f64>(),
                expected_parent_area(&areas_l0),
            ),
            (
                "L2",
                areas_l2.iter().sum::<f64>(),
                expected_parent_area(&areas_l1),
            ),
            (
                "L3",
                areas_l3.iter().sum::<f64>(),
                expected_parent_area(&areas_l2),
            ),
        ] {
            assert!(
                ((actual - expected) / expected).abs() < 2e-3,
                "{name} projected area drifted: expected={expected} actual={actual}"
            );
        }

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
                reference,
                [0.0, 0.0, 0.0, 0.05],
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
            reference,
            [0.0, 0.0, 0.0, leaf_r],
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
}
