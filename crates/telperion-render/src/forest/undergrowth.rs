//! The forest floor's undergrowth (fn-393): meadow tufts, fern rosettes,
//! reed beds and stones, each layer one shared procedural mesh drawn
//! instanced at every place the caller scattered. The plants sway in the
//! frame's wind and fade out with distance; everything is lit by the same
//! sun, two shadow cascades, sky and haze as the trees, the stones cast
//! into the near cascade, and the reeds and stones stand in the creek's
//! mirror. With no undergrowth set the forest draws exactly as before.
mod gpu;
pub(super) mod mesh;
mod patches;
pub(super) use patches::PatchView;

pub(crate) use gpu::{UndergrowthGpu, UndergrowthPipelines};

use bytemuck::{Pod, Zeroable};

use crate::{
    device::{RenderError, Result},
    forest::ForestRenderer,
};

/// One placed plant or stone (`32` bytes).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct UndergrowthInstance {
    /// `[world_x, world_y, world_z, uniform_scale]`; the mesh's base stands
    /// at the world point.
    pub pos_scale: [f32; 4],
    /// `[yaw_radians, tilt_or_squash, ground_ao, tint_variant]`: a plant's
    /// lean in radians or a stone's vertical squash, the ground's shade in
    /// `0..=1`, and a colour variant in `0..=1`.
    pub rot_tint: [f32; 4],
}

/// Every undergrowth layer the forest floor carries, by kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UndergrowthData {
    /// Sunlit meadow grass tufts.
    pub tufts: Vec<UndergrowthInstance>,
    /// Shaded woodland fern rosettes.
    pub fronds: Vec<UndergrowthInstance>,
    /// Tall reeds and sedges along the shoreline.
    pub reeds: Vec<UndergrowthInstance>,
    /// Mossy boulders and river cobbles.
    pub stones: Vec<UndergrowthInstance>,
}

impl UndergrowthData {
    /// The layers in draw order: tufts, fronds, reeds, stones.
    pub fn layers(&self) -> [&[UndergrowthInstance]; 4] {
        [&self.tufts, &self.fronds, &self.reeds, &self.stones]
    }

    /// Instances across every layer.
    pub fn len(&self) -> usize {
        self.layers().iter().map(|l| l.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Refuses an instance holding a non-finite number or a scale that is
    /// not positive, by layer and index.
    pub fn validate(&self) -> Result<()> {
        let names = ["tufts", "fronds", "reeds", "stones"];
        for (name, layer) in names.iter().zip(self.layers()) {
            for (i, item) in layer.iter().enumerate() {
                let finite = item
                    .pos_scale
                    .iter()
                    .chain(&item.rot_tint)
                    .all(|v| v.is_finite());
                if !finite || item.pos_scale[3] <= 0.0 {
                    return Err(RenderError::Scene(format!(
                        "undergrowth: {name}[{i}] is {item:?}"
                    )));
                }
            }
        }
        Ok(())
    }
}

impl ForestRenderer {
    /// Lays this undergrowth on the forest floor, uploaded once, or clears
    /// it with `None`. A layer too large for the device is refused by name
    /// with the bytes it needed. The stones cast into the near shadow
    /// cascade, so the cached maps are redrawn.
    pub fn set_undergrowth(&mut self, data: Option<&UndergrowthData>) -> Result<()> {
        self.set_floor_layers(data, None)
    }

    pub(super) fn set_floor_layers(
        &mut self,
        data: Option<&UndergrowthData>,
        litter: Option<&mesh::GrowthMesh>,
    ) -> Result<()> {
        self.undergrowth = match data {
            Some(data) => {
                data.validate()?;
                if self.undergrowth_pipelines.is_none() {
                    self.undergrowth_pipelines = Some(UndergrowthPipelines::new(
                        &self.gpu,
                        self.scene.layout(),
                        self.csm.layout(),
                        &self.batch,
                        self.hdr.surface(),
                    ));
                }
                let pipelines = self
                    .undergrowth_pipelines
                    .as_ref()
                    .expect("built just above");
                Some(UndergrowthGpu::upload(&self.gpu, pipelines, data, litter)?)
            }
            None => None,
        };
        self.scene.bank_side = 0.;
        self.shadow_state.invalidate();
        self.near_shadow_state.invalidate();
        Ok(())
    }

    /// Whether the floor carries undergrowth.
    pub fn has_undergrowth(&self) -> bool {
        self.undergrowth.is_some()
    }

    /// The undergrowth and its pipelines, while some is set.
    pub(super) fn undergrowth_parts(&self) -> Option<(&UndergrowthGpu, &UndergrowthPipelines)> {
        Some((
            self.undergrowth.as_ref()?,
            self.undergrowth_pipelines.as_ref()?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_instance_is_thirty_two_bytes_and_a_bad_one_is_refused_by_name() {
        assert_eq!(size_of::<UndergrowthInstance>(), 32);
        assert_eq!(size_of::<mesh::UndergrowthVertex>(), 32);
        let good = UndergrowthInstance {
            pos_scale: [1.0, 2.0, 3.0, 0.8],
            rot_tint: [0.5, 0.1, 0.2, 0.7],
        };
        let mut data = UndergrowthData {
            tufts: vec![good; 3],
            stones: vec![good],
            ..Default::default()
        };
        data.validate().unwrap();
        assert_eq!((data.len(), data.is_empty()), (4, false));
        data.reeds.push(UndergrowthInstance {
            pos_scale: [f32::NAN, 0.0, 0.0, 1.0],
            ..good
        });
        let refused = data.validate().unwrap_err().to_string();
        assert!(refused.contains("reeds[0]"), "{refused}");
        data.reeds[0] = UndergrowthInstance {
            pos_scale: [0.0, 0.0, 0.0, 0.0],
            ..good
        };
        assert!(data.validate().is_err());
        assert!(UndergrowthData::default().is_empty());
    }
}
