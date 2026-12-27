//! Portable, engine-neutral physical motion/rig contract (`fn-388`).
//!
//! The generator never runs a real-time animation loop. Instead it computes
//! static mechanical motion metadata from the tree's real physics (`MOE`,
//! height, base girth, crown span, leaf section roundness, and curve run
//! hierarchy):
//! - `MotionRig` (32 bytes, always present on `TreeMesh`): closed-form
//!   physical sway frequencies, compliances, and gust scales for zero-VRAM
//!   GPU vertex-shader wind with locked wood-to-foliage attachment.
//! - `MotionHierarchy` (opt-in via `pipeline::Request::motion`): explicit
//!   per-limb pivots, tips, parent links, compliances, frequencies, and phases
//!   for external engines (e.g. Unreal Pivot Painter 2.0, Godot, Unity).
//!
//! Zero species branches: every parameter is a smooth function of wood
//! mechanics and realized tree geometry.

use crate::math::sort_by;
use crate::surface::Bounds;

/// A branch's sway in rad/s on wood of one gigapascal: `branch_freq` is this
/// times the square root of the wood's stiffness in gigapascals.
const BRANCH_FREQ: f64 = 1.10;

/// Compact physical motion parameters for one tree (32 bytes, zero heap cost).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionRig {
    /// Tree height in metres (normalises the `(y / height)^2` trunk cantilever mode).
    pub height: f32,
    /// Trunk tip sway amplitude in metres at unit wind strength (`strength = 1.0`).
    pub trunk_compliance: f32,
    /// Fundamental trunk sway frequency in rad/s.
    pub trunk_freq: f32,
    /// Outer limb gust sway amplitude in metres at unit wind strength.
    pub branch_compliance: f32,
    /// Secondary bough oscillation frequency in rad/s.
    pub branch_freq: f32,
    /// Local leaf/needle tip flutter amplitude in metres at unit wind strength.
    pub flutter_amp: f32,
    /// Characteristic branch radius (metres) separating stiff primary wood from
    /// flexible outer limbs and twigs.
    pub flex_radius: f32,
    /// Coherent spatial gust wavelength across the crown in metres.
    pub gust_wavelength: f32,
}

impl Default for MotionRig {
    fn default() -> Self {
        Self {
            height: 10.0,
            trunk_compliance: 0.0,
            trunk_freq: 1.0,
            branch_compliance: 0.0,
            branch_freq: 2.5,
            flutter_amp: 0.0,
            flex_radius: 0.04,
            gust_wavelength: 6.0,
        }
    }
}

#[inline]
fn bound(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

impl MotionRig {
    /// Derive physical wind response directly from wood stiffness (`moe_gpa`),
    /// foliage `section_roundness` (`0` broadleaf -> `1` conifer needle), and
    /// realized tree dimensions.
    pub fn compute(moe_gpa: f64, section_roundness: f64, bounds: Bounds, base_radius: f64) -> Self {
        let height = if bounds.max.y > 0.5 {
            bounds.max.y
        } else {
            0.5
        };
        let span_x = bounds.max.x - bounds.min.x;
        let span_z = bounds.max.z - bounds.min.z;
        let crown_span = if span_x > span_z { span_x } else { span_z };
        let r0 = if base_radius > 0.005 {
            base_radius
        } else {
            0.005
        };
        let e = if moe_gpa > 1.0 { moe_gpa } else { 1.0 };
        let round = bound(section_roundness, 0.0, 1.0);

        let slender = height / (20.0 * r0);
        let raw_trunk = 0.022 * height * slender / e.sqrt();
        let trunk_cap = 0.055 * height;
        let trunk_compliance = raw_trunk / (1.0 + raw_trunk / trunk_cap);

        let trunk_freq = bound(
            1.45 * e.sqrt() * (r0 / 0.15).sqrt() / (height / 10.0),
            0.55,
            2.8,
        );
        let branch_compliance = bound((0.32 / e.sqrt()) * (height / 12.0).sqrt(), 0.04, 0.32);
        let branch_freq = bound(BRANCH_FREQ * e.sqrt(), 1.8, 4.4);
        let flutter_amp = 0.036 * (1.0 - 0.55 * round);
        let flex_radius = bound(0.28 * r0, 0.015, 0.14);
        let gust_wavelength = bound(0.55 * crown_span, 2.5, 14.0);

        Self {
            height: height as f32,
            trunk_compliance: trunk_compliance as f32,
            trunk_freq: trunk_freq as f32,
            branch_compliance: branch_compliance as f32,
            branch_freq: branch_freq as f32,
            flutter_amp: flutter_amp as f32,
            flex_radius: flex_radius as f32,
            gust_wavelength: gust_wavelength as f32,
        }
    }

    /// Young's modulus of the wood in pascals, as `branch_freq` states it.
    pub fn youngs(&self) -> f32 {
        1e9 * (self.branch_freq / BRANCH_FREQ as f32).powi(2)
    }
}

/// One structural or branch limb in the opt-in `MotionHierarchy` export,
/// giving external engines (Unreal Pivot Painter 2, Godot, Unity) explicit
/// pivot, tip, parent link, and mechanical sway properties per curve run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionLimb {
    /// Index of the corresponding `CurveRun`.
    pub run: u32,
    /// Index of the parent `MotionLimb`, or `u32::MAX` for a trunk root run.
    pub parent: u32,
    /// Base pivot position in tree-local Y-up metres.
    pub pivot: [f32; 3],
    /// Far tip position in tree-local Y-up metres.
    pub tip: [f32; 3],
    /// Largest radius of this run in metres.
    pub radius: f32,
    /// Limb sway compliance in metres at unit wind strength.
    pub compliance: f32,
    /// Natural oscillation frequency in rad/s.
    pub frequency: f32,
    /// Deterministic spatial phase offset in radians `[0, 2π)`.
    pub phase: f32,
}

/// Opt-in portable hierarchical motion rig (`Request::motion = true`).
#[derive(Debug, Clone, PartialEq)]
pub struct MotionHierarchy {
    pub rig: MotionRig,
    /// Per-`CurveRun` mechanical limbs with exact topological parent indices.
    pub limbs: Vec<MotionLimb>,
    /// Supporting `MotionLimb` index for each foliage instance when both
    /// `Request::motion` and `Request::leaves` are set; empty otherwise.
    pub foliage_limbs: Vec<u32>,
}

/// An absorbed joint and the cumulative unit-wind tip arc in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionMergeStep {
    pub child: u32,
    pub parent: u32,
    pub error_m: f32,
}

impl MotionHierarchy {
    /// Leaves first, independent of run numbering. Stable sorting keeps
    /// zero-length joints ahead of their ancestors on equal thresholds.
    pub fn merge_schedule(&self) -> Vec<MotionMergeStep> {
        let mut children = vec![0usize; self.limbs.len()];
        let mut reach = vec![0f32; self.limbs.len()];
        let mut error = vec![0f32; self.limbs.len()];
        for limb in &self.limbs {
            if limb.parent != u32::MAX {
                children[limb.parent as usize] += 1;
            }
        }
        let mut pending: Vec<_> = (0..children.len()).filter(|&i| children[i] == 0).collect();
        let mut steps = Vec::with_capacity(children.len());
        while let Some(i) = pending.pop() {
            let limb = &self.limbs[i];
            if limb.parent == u32::MAX {
                continue;
            }
            let p = limb.parent as usize;
            // Compliance measures tip travel. The rotation also sweeps
            // all the descendants now riding on this limb.
            let length = distance(limb.tip, limb.pivot);
            let angle = if length > 0. {
                limb.compliance / length
            } else {
                0.
            };
            let span = length.max(reach[i]);
            let arc = error[i] + angle * span;
            reach[p] = reach[p].max(distance(limb.pivot, self.limbs[p].pivot) + span);
            steps.push(MotionMergeStep {
                child: i as u32,
                parent: limb.parent,
                error_m: arc,
            });
            error[p] = error[p].max(arc);
            children[p] -= 1;
            if children[p] == 0 {
                pending.push(p);
            }
        }
        sort_by(&mut steps, |a, b| a.error_m.total_cmp(&b.error_m));
        steps
    }

    /// Supply the screen budget divided by projected pixels per metre.
    pub fn mapping_for_error(&self, error_m: f32) -> Vec<u32> {
        let steps = self.merge_schedule();
        let n = steps.partition_point(|step| step.error_m <= error_m);
        self.mapping(&steps[..n])
    }

    /// Roots remain independent even when the requested count is smaller.
    pub fn mapping_for_count(&self, count: usize) -> Vec<u32> {
        let steps = self.merge_schedule();
        self.mapping(&steps[..self.limbs.len().saturating_sub(count).min(steps.len())])
    }

    fn mapping(&self, steps: &[MotionMergeStep]) -> Vec<u32> {
        let mut owner: Vec<_> = (0..self.limbs.len() as u32).collect();
        for step in steps.iter().rev() {
            owner[step.child as usize] = owner[step.parent as usize];
        }
        owner
    }
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Build the opt-in per-limb `MotionHierarchy` (plus exact topological
/// per-leaf limb attachment indices from generating `Tree` node provenance)
/// fallibly from a solved `Curve`.
#[cfg(feature = "geometry")]
pub fn hierarchy_from_curve(
    curve: &crate::surface::Curve,
    leaf_owners: Option<&[u32]>,
    node_to_run: &[u32],
    rig: MotionRig,
    moe_gpa: f64,
) -> crate::Result<MotionHierarchy> {
    let n = curve.runs.len();
    let mut limbs = Vec::new();
    limbs
        .try_reserve_exact(n)
        .map_err(|_| crate::Error::Memory {
            store: "motion rig",
            needed: (n as u64).saturating_mul(std::mem::size_of::<MotionLimb>() as u64),
        })?;
    let e = if moe_gpa > 1.0 { moe_gpa } else { 1.0 };
    for (ri, run) in curve.runs.iter().enumerate() {
        let a = run.first as usize;
        let b = a + (run.count as usize).saturating_sub(1);
        let p0 = curve.points[a].centre;
        let p1 = curve.points[b].centre;
        let len = (p1 - p0).length();
        let r = if run.largest_radius > 0.0005 {
            run.largest_radius
        } else {
            0.0005
        };
        let parent = run.parent;
        let compliance = if run.root {
            0.0
        } else {
            let raw_c = 0.035 * len * (len / (20.0 * r)).sqrt() / e.sqrt();
            let cap_c = 0.25 * (len + 0.2);
            (raw_c / (1.0 + raw_c / cap_c)) as f32
        };
        let frequency = bound(1.2 * e.sqrt() * (r / 0.03).sqrt() / (len + 0.35), 0.6, 6.5) as f32;
        let phase =
            ((p0.x * 1.37 + p0.z * 2.11 + p0.y * 0.73).rem_euclid(std::f64::consts::TAU)) as f32;
        limbs.push(MotionLimb {
            run: ri as u32,
            parent,
            pivot: [p0.x as f32, p0.y as f32, p0.z as f32],
            tip: [p1.x as f32, p1.y as f32, p1.z as f32],
            radius: r as f32,
            compliance,
            frequency,
            phase,
        });
    }
    let foliage_limbs = match leaf_owners {
        Some(owners) if !owners.is_empty() && !curve.runs.is_empty() => {
            let mut mapped = Vec::new();
            mapped
                .try_reserve_exact(owners.len())
                .map_err(|_| crate::Error::Memory {
                    store: "motion foliage map",
                    needed: (owners.len() as u64).saturating_mul(std::mem::size_of::<u32>() as u64),
                })?;
            for &node_idx in owners {
                mapped.push(node_to_run.get(node_idx as usize).copied().unwrap_or(0));
            }
            mapped
        }
        _ => Vec::new(),
    };
    Ok(MotionHierarchy {
        rig,
        limbs,
        foliage_limbs,
    })
}

#[cfg(all(test, feature = "geometry"))]
mod tests {
    use super::*;
    use crate::pipeline::{self, Request};
    use crate::presets::Preset;

    #[test]
    fn merge_order_preserves_surviving_ancestors() {
        assert_eq!(size_of::<MotionRig>(), 32);
        for &(_, name, _, _) in crate::presets::CATALOGUE {
            let mut family = crate::presets::by_identity(name).unwrap();
            family.age = 8.;
            let h = pipeline::build(
                &family,
                Request {
                    motion: true,
                    ..Default::default()
                },
            )
            .unwrap()
            .outputs
            .motion
            .unwrap();
            let steps = h.merge_schedule();
            assert_eq!(steps, h.merge_schedule());
            assert!(steps.windows(2).all(|s| s[0].error_m <= s[1].error_m));
            let n = h.limbs.len();
            let mut live = vec![true; n];
            for step in &steps {
                assert_eq!(h.limbs[step.child as usize].parent, step.parent);
                assert!(live[step.parent as usize] && live[step.child as usize]);
                live[step.child as usize] = false;
            }
            let roots = h.limbs.iter().filter(|l| l.parent == u32::MAX).count();
            assert_eq!(steps.len() + roots, n);
            for k in [0, n / 2, n] {
                let owners = h.mapping_for_count(k);
                assert_eq!(
                    owners
                        .iter()
                        .enumerate()
                        .filter(|(i, o)| **o as usize == *i)
                        .count(),
                    roots.max(k)
                );
                for (i, &owner) in owners.iter().enumerate() {
                    if i != owner as usize {
                        assert_eq!(owner, owners[h.limbs[i].parent as usize]);
                    }
                }
            }
            assert_eq!(h.mapping_for_error(f32::INFINITY), h.mapping_for_count(0));
        }
    }

    #[test]
    fn motion_rig_is_physical_and_hierarchy_is_opt_in() {
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 15.0;
        let base = pipeline::build(&oak, Request::drawn()).unwrap().outputs;
        assert!(
            base.motion.is_none(),
            "motion hierarchy must be opt-in (zero cost when false)"
        );
        assert!(base.motion_rig.trunk_compliance > 0.0 && base.motion_rig.trunk_freq > 0.0);
        assert!(base.motion_rig.branch_compliance > 0.0 && base.motion_rig.flutter_amp > 0.0);

        let with_rig = pipeline::build(
            &oak,
            Request {
                motion: true,
                ..Request::drawn()
            },
        )
        .unwrap()
        .outputs;
        let hier = with_rig
            .motion
            .expect("Request::motion = true populates MotionHierarchy");
        let curve = with_rig.curve.expect("drawn request includes curve");
        let leaves = with_rig.leaves.expect("drawn request includes leaves");
        assert_eq!(hier.limbs.len(), curve.runs.len());
        assert_eq!(
            hier.foliage_limbs.len(),
            leaves.instances.leaves.len(),
            "every foliage instance maps to a MotionLimb"
        );
        assert!(
            hier.foliage_limbs
                .iter()
                .all(|&i| (i as usize) < hier.limbs.len()),
            "every foliage limb index is in range"
        );
        assert_eq!(
            hier.limbs[0].parent,
            u32::MAX,
            "trunk root has no parent limb"
        );
        assert!(hier
            .limbs
            .iter()
            .all(|l| l.compliance.is_finite() && l.frequency > 0.0));
        // Topological parent links must form a valid acyclic forest anchored to parent runs.
        for limb in &hier.limbs {
            let mut cur = limb.parent;
            let mut hops = 0usize;
            while cur != u32::MAX {
                assert!((cur as usize) < hier.limbs.len(), "parent index in bounds");
                cur = hier.limbs[cur as usize].parent;
                hops += 1;
                assert!(hops <= hier.limbs.len(), "motion hierarchy must be acyclic");
            }
            if limb.parent != u32::MAX {
                let prun = &curve.runs[limb.parent as usize];
                let pivot = crate::math::Vec3::new(
                    f64::from(limb.pivot[0]),
                    f64::from(limb.pivot[1]),
                    f64::from(limb.pivot[2]),
                );
                let min_d = curve
                    .run_points(prun)
                    .iter()
                    .map(|pt| pt.centre.distance(pivot))
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    min_d <= prun.largest_radius + 0.5,
                    "child pivot {pivot:?} should anchor near its topological parent run (min_d={min_d:.3})"
                );
            }
        }

        // Request::motion alone (without curve or wood) must still populate MotionHierarchy
        // while keeping outputs.curve as None.
        let motion_only = pipeline::build(
            &oak,
            Request {
                motion: true,
                ..Request::default()
            },
        )
        .unwrap()
        .outputs;
        assert!(motion_only.curve.is_none(), "unrequested curve stays None");
        let solo = motion_only
            .motion
            .expect("Request { motion: true, ..Default::default() } must populate MotionHierarchy");
        assert_eq!(solo.limbs.len(), hier.limbs.len());
        assert!(
            solo.foliage_limbs.is_empty(),
            "no leaves requested -> empty foliage_limbs"
        );

        // Stiffer wood (higher MOE) lowers compliance and raises natural frequency.
        let soft = MotionRig::compute(
            5.0,
            0.0,
            crate::surface::Bounds {
                min: crate::math::Vec3::new(-4.0, 0.0, -4.0),
                max: crate::math::Vec3::new(4.0, 14.0, 4.0),
            },
            0.20,
        );
        let stiff = MotionRig::compute(
            14.0,
            0.0,
            crate::surface::Bounds {
                min: crate::math::Vec3::new(-4.0, 0.0, -4.0),
                max: crate::math::Vec3::new(4.0, 14.0, 4.0),
            },
            0.20,
        );
        assert!(stiff.trunk_compliance < soft.trunk_compliance);
        assert!(stiff.trunk_freq > soft.trunk_freq);
        assert!(stiff.branch_compliance < soft.branch_compliance);
        assert!(stiff.branch_freq > soft.branch_freq);

        // Conifer needles flutter less than broadleaf blades.
        let needle = MotionRig::compute(
            10.0,
            1.0,
            crate::surface::Bounds {
                min: crate::math::Vec3::new(-4.0, 0.0, -4.0),
                max: crate::math::Vec3::new(4.0, 14.0, 4.0),
            },
            0.20,
        );
        let blade = MotionRig::compute(
            10.0,
            0.0,
            crate::surface::Bounds {
                min: crate::math::Vec3::new(-4.0, 0.0, -4.0),
                max: crate::math::Vec3::new(4.0, 14.0, 4.0),
            },
            0.20,
        );
        assert!(needle.flutter_amp < blade.flutter_amp);
    }
}
