//! Sculpted ground under a forest (fn-392): a caller-built triangle mesh
//! whose vertices carry four cover weights, uploaded once and drawn lit in the
//! vegetation pass and depth-only into the shared shadow map. With no terrain
//! set the forest stands on the scene's flat ground disc, exactly as before.
use telperion_core::{math::Vec3, surface::Bounds};
use wgpu::util::DeviceExt;

use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    forest::{batch::ForestBatch, reflection::PlanarReflection, ForestRenderer},
    pass::{depth_only_prepass_pipeline, depth_pipeline, lit_pipeline, Depth, Stage, Surface},
    shaders,
};

/// Bytes in one uploaded vertex: position, normal and cover, as `f32`s.
const VERTEX_BYTES: u64 = 40;
const INDEX_BYTES: u64 = 4;
const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x4];

/// A terrain surface as the caller built it. Each vertex has a unit normal
/// and four `meta` channels in `0..=1`:
/// - `x`: water signed-distance encoding,
///   `clamp(0.5 - signed_dist_from_waterline_m / 12.0, 0.0, 1.0)` (`0.0` = dry
///   land `>= +6 m`, `0.5` = exact waterline, `1.0` = open water `<= -6 m`).
/// - `y`: sunlit meadow cover (`0.0` woodland floor, `1.0` open meadow).
/// - `z`: path signed-distance encoding,
///   `clamp(0.5 - signed_dist_from_path_edge_m / 6.0, 0.0, 1.0)` (`0.0` =
///   off-path `>= +3 m`, `0.5` = path edge, `1.0` = path interior `<= -3 m`).
/// - `w`: canopy/trunk shade (`0.0` open sky, `1.0` deep wooded shade).
/// Indices are triangles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TerrainMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub meta: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl TerrainMesh {
    /// Refuses a mesh whose attribute lists disagree, whose indices point
    /// past its vertices, or that holds a non-finite number.
    pub fn validate(&self) -> Result<()> {
        let count = self.positions.len();
        let refuse = |detail: String| Err(RenderError::Scene(format!("terrain: {detail}")));
        if self.normals.len() != count || self.meta.len() != count {
            return refuse(format!(
                "{count} positions, {} normals and {} covers",
                self.normals.len(),
                self.meta.len()
            ));
        }
        if self.indices.len() % 3 != 0 {
            return refuse(format!(
                "{} indices is not whole triangles",
                self.indices.len()
            ));
        }
        if let Some(index) = self.indices.iter().find(|&&i| i as usize >= count) {
            return refuse(format!("index {index} past {count} vertices"));
        }
        let finite = |v: &[f32]| v.iter().all(|x| x.is_finite());
        if !(self.positions.iter().all(|p| finite(p))
            && self.normals.iter().all(|n| finite(n))
            && self.meta.iter().all(|m| finite(m)))
        {
            return refuse("a value is not finite".into());
        }
        Ok(())
    }

    /// The box the surface stands in; `None` for an empty mesh.
    pub fn bounds(&self) -> Option<Bounds> {
        let first = self.positions.first()?;
        let (mut low, mut high) = (*first, *first);
        for p in &self.positions {
            for axis in 0..3 {
                low[axis] = low[axis].min(p[axis]);
                high[axis] = high[axis].max(p[axis]);
            }
        }
        let point = |p: [f32; 3]| Vec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]));
        Some(Bounds {
            min: point(low),
            max: point(high),
        })
    }

    /// The interleaved vertex words the device reads.
    fn interleaved(&self) -> Vec<f32> {
        let mut words = Vec::with_capacity(self.positions.len() * 10);
        for ((p, n), m) in self.positions.iter().zip(&self.normals).zip(&self.meta) {
            words.extend_from_slice(p);
            words.extend_from_slice(n);
            words.extend_from_slice(m);
        }
        words
    }
}

/// Whether both buffers fit the device, by name when one does not.
pub(crate) fn check_limits(
    limits: &wgpu::Limits,
    vertex_count: usize,
    index_count: usize,
) -> Result<u32> {
    let max = limits.max_buffer_size;
    for (buffer, count, unit) in [
        ("terrain vertices", vertex_count, VERTEX_BYTES),
        ("terrain indices", index_count, INDEX_BYTES),
    ] {
        let bytes = (count as u64).checked_mul(unit).unwrap_or(u64::MAX);
        if count > u32::MAX as usize || bytes > max {
            return Err(RenderError::Oversize {
                buffer,
                bytes,
                limit: max.min(u64::from(u32::MAX) * unit),
            });
        }
    }
    Ok(index_count as u32)
}

/// The pipelines the ground is drawn through, compiled once: lit into the
/// frame, lit at one sample into the creek's mirror, and into the sun's map.
pub(crate) struct TerrainPipelines {
    depth: crate::later::Later<wgpu::RenderPipeline>,
    lit: crate::later::Later<wgpu::RenderPipeline>,
    mirror: crate::later::Later<wgpu::RenderPipeline>,
    caster: crate::later::Later<wgpu::RenderPipeline>,
}

impl TerrainPipelines {
    pub(crate) fn new(
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        mirror_layout: &wgpu::BindGroupLayout,
        batch: &ForestBatch,
        surface: Surface,
    ) -> Self {
        let module = crate::later::Module::new(gpu, "forest terrain", shaders::forest_terrain);
        let buffer = |attributes| {
            Some(wgpu::VertexBufferLayout {
                array_stride: VERTEX_BYTES,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let groups = [
            Some(scene_layout),
            None,
            Some(shadow_layout),
            Some(mirror_layout),
        ];
        let depth = depth_only_prepass_pipeline(
            gpu,
            &groups,
            &module,
            surface.samples,
            &[buffer(&ATTRIBUTES)],
            Stage {
                vertex: "vertex",
                fragment: "depth_only",
            },
            "forest terrain depth",
        );
        let lit = lit_pipeline(
            gpu,
            &groups,
            &module,
            surface,
            &[buffer(&ATTRIBUTES)],
            Depth::Prepassed,
            Stage::LIT,
            "forest terrain",
        );
        let mirror = lit_pipeline(
            gpu,
            &groups,
            &module,
            Surface {
                format: surface.format,
                samples: 1,
            },
            &[buffer(&ATTRIBUTES)],
            Depth::Surface,
            Stage {
                vertex: "vertex",
                fragment: "mirror_fragment",
            },
            "forest terrain mirror",
        );
        let caster = depth_pipeline(
            gpu,
            &[Some(batch.shadow_light_layout())],
            &batch.shadow_module,
            "terrain",
            &[buffer(&ATTRIBUTES[..1])],
            "forest terrain shadow",
        );
        Self {
            depth,
            lit,
            mirror,
            caster,
        }
    }
}

/// One uploaded surface: its buffers, its box and its triangle count.
pub(crate) struct TerrainGpu {
    vertices: Owned,
    indices: Owned,
    index_count: u32,
    pub(crate) bounds: Bounds,
}

impl TerrainGpu {
    pub(crate) fn upload(gpu: &Gpu, mesh: &TerrainMesh) -> Result<Self> {
        mesh.validate()?;
        let index_count = check_limits(
            &gpu.device.limits(),
            mesh.positions.len(),
            mesh.indices.len(),
        )?;
        let bounds = mesh
            .bounds()
            .ok_or_else(|| RenderError::Scene("terrain: a surface with no vertices".into()))?;
        let init = |label, contents: &[u8], usage| {
            Owned::new(
                gpu,
                gpu.device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some(label),
                        contents,
                        usage,
                    }),
            )
        };
        Ok(Self {
            vertices: init(
                "terrain vertices",
                bytemuck::cast_slice(&mesh.interleaved()),
                wgpu::BufferUsages::VERTEX,
            ),
            indices: init(
                "terrain indices",
                bytemuck::cast_slice(&mesh.indices),
                wgpu::BufferUsages::INDEX,
            ),
            index_count,
            bounds,
        })
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.vertices.size() + self.indices.size()
    }

    pub(crate) fn triangles(&self) -> u32 {
        self.index_count / 3
    }

    /// Depth-only draw of the valley ground for the screen-space occlusion prepass.
    pub(crate) fn draw_depth(&self, pipelines: &TerrainPipelines, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&pipelines.depth);
        self.draw_indexed(pass);
    }

    /// Draws the lit surface; the scene, shadow and mirror groups are bound.
    pub(crate) fn draw(&self, pipelines: &TerrainPipelines, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&pipelines.lit);
        self.draw_indexed(pass);
    }

    /// Draws what stands above the water into the creek's mirror.
    pub(crate) fn draw_mirror(
        &self,
        pipelines: &TerrainPipelines,
        pass: &mut wgpu::RenderPass<'_>,
    ) {
        pass.set_pipeline(&pipelines.mirror);
        self.draw_indexed(pass);
    }

    /// Draws the surface into the sun's map under the forest's light.
    pub(crate) fn draw_shadow(
        &self,
        pipelines: &TerrainPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        light: &wgpu::BindGroup,
    ) {
        pass.set_pipeline(&pipelines.caster);
        pass.set_bind_group(0, light, &[]);
        self.draw_indexed(pass);
    }

    fn draw_indexed(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.index_count, 0, 0..1);
    }

    /// What the sun's map must hold for the ground: the full terrain bounds
    /// (`min..max` X, Y, Z) so hillsides above or beyond the trees always cast
    /// shadows, whether 0, 1, or 1,024 trees are present.
    pub(crate) fn caster_bounds(&self) -> Bounds {
        caster_bounds(self.bounds)
    }
}

/// Shadow caster bounds for a terrain surface: its full `min..max` X, Y, Z
/// box, unclipped by any tree footprint.
pub(crate) fn caster_bounds(terrain: Bounds) -> Bounds {
    terrain
}

impl ForestRenderer {
    /// Stands the forest on this sculpted surface in place of the flat
    /// ground disc, under the valley's clouded sky with the creek's mirror,
    /// or back on the disc with `None`. The surface casts into the shared
    /// shadow map, so the cached map is redrawn.
    pub fn set_terrain(&mut self, terrain: Option<&TerrainMesh>) -> Result<()> {
        self.terrain = match terrain {
            Some(mesh) => {
                let uploaded = TerrainGpu::upload(&self.gpu, mesh)?;
                let mirror = match self.reflection.take() {
                    Some(mirror) => mirror,
                    None => PlanarReflection::new(
                        &self.gpu,
                        &self.scene,
                        self.csm.layout(),
                        &self.batch,
                        self.hdr.surface(),
                    ),
                };
                if self.terrain_pipelines.is_none() {
                    self.terrain_pipelines = Some(TerrainPipelines::new(
                        &self.gpu,
                        self.scene.layout(),
                        self.csm.layout(),
                        mirror.layout(),
                        &self.batch,
                        self.hdr.surface(),
                    ));
                }
                self.reflection = Some(mirror);
                self.scene.set_scatter(1.0);
                Some(uploaded)
            }
            None => {
                if let Some(mirror) = self.reflection.as_mut() {
                    mirror.release();
                }
                self.scene.set_scatter(0.0);
                None
            }
        };
        self.revision = self.revision.wrapping_add(1);
        self.shadow_state.invalidate();
        self.near_shadow_state.invalidate();
        Ok(())
    }

    /// Whether the forest stands on sculpted ground rather than the disc.
    pub fn has_terrain(&self) -> bool {
        self.terrain.is_some()
    }

    /// The surface and its pipelines, while one is set.
    pub(super) fn terrain_parts(&self) -> Option<(&TerrainGpu, &TerrainPipelines)> {
        Some((self.terrain.as_ref()?, self.terrain_pipelines.as_ref()?))
    }

    /// The surface, its pipelines and the creek's mirror, while one is set.
    pub(super) fn valley_parts(
        &self,
    ) -> Option<(&TerrainGpu, &TerrainPipelines, &PlanarReflection)> {
        let (terrain, pipelines) = self.terrain_parts()?;
        Some((terrain, pipelines, self.reflection.as_ref()?))
    }
}

#[cfg(test)]
mod tests;
