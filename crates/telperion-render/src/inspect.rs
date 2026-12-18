//! A draw owns the live pose. Selection can keep the last rendered pose,
//! including the viewport whose pixel scale and aspect it was fitted to.
use crate::Camera;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DiagnosticMode {
    #[default]
    Off = 0,
    LodTier = 1,
    FoliageLevel = 2,
    WindActivity = 3,
}

#[cfg(target_arch = "wasm32")]
impl DiagnosticMode {
    pub(crate) fn parse(mode: &str) -> Result<Self, wasm_bindgen::JsError> {
        match mode {
            "off" => Ok(Self::Off),
            "lod-tier" => Ok(Self::LodTier),
            "foliage-level" => Ok(Self::FoliageLevel),
            "wind-activity" => Ok(Self::WindActivity),
            _ => Err(wasm_bindgen::JsError::new("Unknown diagnostic mode")),
        }
    }
}

type Pose = (Camera, (u32, u32));

#[derive(Default)]
pub(crate) struct LodCamera {
    pub frozen: bool,
    last: Option<Pose>,
}

impl LodCamera {
    #[cfg(target_arch = "wasm32")]
    pub fn reframe(&mut self) {
        self.last = None;
    }

    pub fn frame(&mut self, camera: &Camera, size: (u32, u32)) -> Pose {
        let pose = self.selection(camera, size);
        self.last = Some(pose);
        pose
    }

    pub fn selection(&self, camera: &Camera, size: (u32, u32)) -> Pose {
        if self.frozen {
            if let Some(pose) = self.last {
                return pose;
            }
        }
        (*camera, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ForestTier, TierPolicy};
    use telperion_core::{math::Vec3, surface::Bounds};

    #[test]
    fn snapshot_holds_classification_and_scale_until_release() {
        let bounds = Bounds {
            min: Vec3::ZERO,
            max: Vec3::new(2., 10., 2.),
        };
        let near = Camera {
            position: Vec3::new(0., 5., 15.),
            target: Vec3::new(0., 5., 0.),
            field_of_view: 38.,
            near: 0.1,
            far: 500.,
        };
        let far = Camera {
            position: Vec3::new(0., 5., 200.),
            ..near
        };
        let classify = |(eye, size)| TierPolicy::default().classify(bounds, &eye, size);
        let mut lod = LodCamera::default();
        lod.frozen = true;
        let first = lod.frame(&near, (800, 600));
        assert_eq!(classify(first), ForestTier::Hero);
        assert_eq!(lod.frame(&far, (390, 844)), first);
        lod.frozen = false;
        assert_eq!(classify(lod.frame(&far, (390, 844))), ForestTier::Far);
        lod.frozen = true;
        assert_eq!(lod.frame(&near, (800, 600)), (far, (390, 844)));
    }
}
