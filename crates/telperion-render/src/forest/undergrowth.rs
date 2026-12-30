//! The forest floor's undergrowth (fn-393): meadow tufts, fern rosettes,
//! reed beds and stones, at every place the caller scattered that a view
//! holds. Grass, ferns and reeds are drawn from their curves, as finely as the
//! view needs; the stones are one shared mesh. The plants sway in the
//! frame's wind and fade out with distance; everything is lit by the same
//! sun, two shadow cascades, sky and haze as the trees, the stones cast
//! into the near cascade, and the reeds and stones stand in the creek's
//! mirror. With no undergrowth set the forest draws exactly as before.
mod beds;
pub(in crate::forest) mod blades;
pub(in crate::forest) mod fern;
mod gpu;
pub(in crate::forest) mod mesh;
mod pipelines;

pub(crate) use beds::Sight;
pub(crate) use gpu::UndergrowthGpu;
pub(crate) use pipelines::UndergrowthPipelines;

use bytemuck::{Pod, Zeroable};

use crate::{
    device::{RenderError, Result},
    forest::{reflection::MirrorPlan, ForestRenderer},
    select::frame::pixels_per_metre,
    Camera,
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
                let (growth, rows) = UndergrowthGpu::upload(&self.gpu, pipelines, data)?;
                self.curve_arena.set_floor(&self.gpu, &rows)?;
                Some(growth)
            }
            None => {
                self.curve_arena.set_floor(&self.gpu, &[])?;
                None
            }
        };
        self.shadow_state.invalidate();
        self.near_shadow_state.invalidate();
        Ok(())
    }

    /// Draws the floor's blades anew for this view and the creek's mirror.
    pub(super) fn prepare_floor(
        &mut self,
        camera: &Camera,
        size: (u32, u32),
        mirror: Option<&MirrorPlan>,
    ) -> Result<()> {
        let Some(growth) = self.undergrowth.as_ref() else {
            return Ok(());
        };
        let creek = mirror.map(|plan| Sight::new(&plan.camera, plan.size));
        let pixels = pixels_per_metre(f64::from(size.1.max(1)), camera.field_of_view) as f32;
        let wind = self.scene.row().wind_strength as f32;
        let jobs = growth.jobs(Sight::new(camera, size), creek, pixels, wind);
        self.curve_arena
            .prepare_floor(&self.gpu, jobs, camera, size)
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

    /// The first still tells the triangles of the second, the creek's reeds
    /// with them, and what the reeds hold counts as the floor's, not as wood.
    #[test]
    fn a_first_still_counts_its_mirrored_reeds_and_their_bytes_are_the_floors() {
        use crate::forest::landscape::landscape_terrain;
        use telperion_core::math::Vec3;
        let Ok(gpu) = pollster::block_on(crate::device::Gpu::request(None)) else {
            return;
        };
        let mut forest = ForestRenderer::new(gpu, crate::STILL_FORMAT);
        forest.set_terrain(Some(&landscape_terrain(&[]))).unwrap();
        let bare = forest.gpu_bytes();
        let reed = |i: i32| UndergrowthInstance {
            pos_scale: [0.3 * i as f32, 0.1, 0.0, 1.0],
            rot_tint: [i as f32, 0.0, 0.5, 0.5],
        };
        let reeds = UndergrowthData {
            reeds: (-20..20).map(reed).collect(),
            ..Default::default()
        };
        forest.set_undergrowth(Some(&reeds)).unwrap();
        let laid = forest.gpu_bytes();
        assert_eq!(laid.wood_arena, bare.wood_arena);
        assert!(laid.undergrowth > bare.undergrowth + 40 * 32);
        let camera = Camera {
            position: Vec3::new(0.0, 2.0, 9.0),
            target: Vec3::new(0.0, 0.3, 0.0),
            field_of_view: crate::FIELD_OF_VIEW,
            near: 0.1,
            far: 500.0,
        };
        let mut still = || forest.render(&camera, 640, 360).unwrap().stats.triangles;
        let first = still();
        assert_eq!(first, still());
        let mirrored = |forest: &ForestRenderer| {
            let floor = forest.undergrowth.as_ref().unwrap();
            floor.mirrored_triangles(&forest.curve_arena)
        };
        assert!(forest.reflection.as_ref().is_some_and(|m| m.active()));
        assert!(mirrored(&forest) > 1000);
        assert!(forest.gpu_bytes().undergrowth > laid.undergrowth);
    }

    /// The creek walk at 2560x1440: each kind's blades take what the view
    /// needs, not what the floor has: 105,000 tufts, 13,000 ferns and 11,000
    /// reeds, 3.55 M triangles when each was one mesh.
    #[test]
    fn the_creeks_blades_take_few_triangles_wherever_the_walk_is() {
        use crate::forest::landscape::{landscape_specs, landscape_undergrowth, terrain_height};
        use telperion_core::math::Vec3;
        let Ok(gpu) = pollster::block_on(crate::device::Gpu::request(None)) else {
            return;
        };
        let mut forest = ForestRenderer::new(gpu, crate::STILL_FORMAT);
        let floor = landscape_undergrowth(&landscape_specs(1024));
        forest.set_undergrowth(Some(&floor)).unwrap();
        forest.set_scene(crate::forest::landscape::landscape_scene_row());
        let on = Vec3::new(-0.848, 0., 0.53);
        let mut most = 0;
        for step in 0..12 {
            let foot = Vec3::new(-10.225, 0., -86.889) + on * (3. * f64::from(step));
            let ground = terrain_height(foot.x, foot.z).max(0.);
            let position = foot + Vec3::new(0., ground + 1.7, 0.);
            let camera = Camera {
                position,
                target: position + on * 30. + Vec3::new(0., 3.3, 0.),
                field_of_view: crate::FIELD_OF_VIEW,
                near: 0.1,
                far: 1500.,
            };
            forest.render(&camera, 2560, 1440).unwrap();
            let drawn = [0, 1, 2].map(|kind| {
                let target = forest.curve_arena.floor_target(kind);
                target.map_or(0, |(.., triangles)| triangles)
            });
            most = most.max(drawn.iter().sum());
        }
        assert!((50_000..1_200_000).contains(&most), "{most} triangles");
    }
}
