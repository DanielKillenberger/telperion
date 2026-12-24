//! Leaf prefix state and resolution (fn-389): slices the crown's
//! golden-ratio-ordered placements to a whole-crown prefix while preserving
//! projected area.
use telperion_core::{foliage::Instances, math::Vec3};

use super::frame;
use crate::Camera;

/// Minimum realized prefix share, matching the `1e-4` floor in `select.wgsl`,
/// `foliage.wgsl` and `shadow.rs` so shaders never double-thin below the
/// dispatched prefix.
pub(crate) const MIN_PREFIX_SHARE: f32 = 1e-4;

/// Per-crown prefix state owned by `Select`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Prefix {
    // Development follows bud order, never the leaf prefix ordering.
    developing: bool,
    /// Largest placement scale across the submitted crown (0 when empty).
    pub(crate) max_leaf_scale: f32,
    /// The submitted crown's `Instances::overlap`.
    pub(crate) overlap: f32,
    /// Bounding sphere of the crown reference box: centre, then radius.
    pub(crate) crown_sphere: [f32; 4],
    /// Optional caller prefix share clamped to `[MIN_PREFIX_SHARE, 1.0]`;
    /// `None` uses automatic lossless distance prefix.
    pub(crate) explicit: Option<f32>,
    /// Placements evaluated by the last selection dispatch (`<= instances`).
    pub(crate) active_instances: u32,
    /// Realized share `active_instances / instances` from the last dispatch.
    pub(crate) realized_share: f32,
}

impl Default for Prefix {
    fn default() -> Self {
        Self {
            developing: false,
            max_leaf_scale: 0.0,
            overlap: 0.0,
            crown_sphere: [0.0; 4],
            explicit: None,
            active_instances: 0,
            realized_share: 1.0,
        }
    }
}

impl Prefix {
    /// Overrides the leaf prefix share (`Some(s)` clamped to
    /// `[MIN_PREFIX_SHARE, 1.0]`), or returns to automatic lossless distance
    /// prefix when `None`, non-finite, or `<= 0.0`.
    pub(crate) fn set(&mut self, share: Option<f32>) {
        self.explicit = share
            .filter(|s| s.is_finite() && *s > 0.0)
            .map(|s| s.clamp(MIN_PREFIX_SHARE, 1.0));
    }

    /// Updates crown bounds and peak leaf scale from a newly submitted crown.
    pub(crate) fn submit(&mut self, instances: &Instances) {
        self.developing = !instances.development.is_empty();
        self.overlap = instances.overlap;
        let reference = instances.reference;
        self.max_leaf_scale = instances
            .leaves
            .iter()
            .fold(0.0_f64, |hi, &leaf| hi.max(reference.scale(leaf)))
            as f32;
        let centre = (reference.min + reference.max()) * 0.5;
        let radius = 0.5 * reference.extent.length();
        self.crown_sphere = frame::point(centre, radius);
    }

    /// Resets per-dispatch counters after a submission.
    pub(crate) fn reset_counts(&mut self, instances: u32) {
        self.active_instances = instances;
        self.realized_share = 1.0;
    }

    /// Drops crown bounds and counters while keeping any caller override.
    pub(crate) fn release(&mut self) {
        self.max_leaf_scale = 0.0;
        self.crown_sphere = [0.0; 4];
        self.active_instances = 0;
        self.realized_share = 1.0;
    }

    /// Computes `(active_instances, realized_prefix_share)` for this frame.
    /// Inflorescences (`stalk_length > 0.0`) are never sliced mid-unit.
    pub(crate) fn resolve(
        &self,
        instances: u32,
        stalk_length: f32,
        element_radius: f32,
        camera: &Camera,
        viewport: (u32, u32),
    ) -> (u32, f32) {
        if instances == 0 || stalk_length > 0.0 || self.developing {
            return (instances, 1.0);
        }
        let min_share = MIN_PREFIX_SHARE.max(1.0 / (instances as f32));
        let requested_share = match self.explicit {
            Some(s) => s.clamp(min_share, 1.0),
            None => {
                let pixels_per_metre =
                    frame::pixels_per_metre(f64::from(viewport.1.max(1)), camera.field_of_view);
                let forward = (camera.target - camera.position).normalized();
                let crown_centre = Vec3::new(
                    f64::from(self.crown_sphere[0]),
                    f64::from(self.crown_sphere[1]),
                    f64::from(self.crown_sphere[2]),
                );
                let min_depth = ((crown_centre - camera.position).dot(forward)
                    - f64::from(self.crown_sphere[3]))
                .max(camera.near.max(1e-4));
                let max_leaf_px = 2.0
                    * (f64::from(element_radius) * f64::from(self.max_leaf_scale))
                    * pixels_per_metre
                    / min_depth;
                let auto_share = ((max_leaf_px / 2.0).clamp(0.0, 1.0)).powi(2) as f32;
                auto_share.clamp(min_share, 1.0)
            }
        };
        let active =
            ((f64::from(instances) * f64::from(requested_share)).ceil() as u32).clamp(1, instances);
        let realized = (active as f32) / (instances as f32);
        (active, realized)
    }

    /// Active placement count and realized share for shadow casting. Explicit
    /// prefix slices casters to `0..active`; automatic camera-distance prefix
    /// leaves the sun map camera-independent so camera motion stays cached.
    pub(crate) fn shadow(&self, instances: u32, stalk_length: f32) -> (u32, f32) {
        if instances == 0 || stalk_length > 0.0 || self.developing {
            return (instances, 1.0);
        }
        match self.explicit {
            Some(s) => {
                let min_share = MIN_PREFIX_SHARE.max(1.0 / (instances as f32));
                let requested = s.clamp(min_share, 1.0);
                let active = ((f64::from(instances) * f64::from(requested)).ceil() as u32)
                    .clamp(1, instances);
                let realized = (active as f32) / (instances as f32);
                (active, realized)
            }
            None => (instances, 1.0),
        }
    }
}
