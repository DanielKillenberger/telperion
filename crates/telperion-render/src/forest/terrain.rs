//! Sculpted ground under a forest (fn-392): a caller-built triangle mesh
//! whose vertices carry four cover weights, uploaded once and drawn lit in the
//! vegetation pass and depth-only into the shared shadow map. With no terrain
//! set the forest stands on the scene's flat ground disc, exactly as before.
use telperion_core::{math::Vec3, surface::Bounds};
use wgpu::util::DeviceExt;

use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    forest::{batch::ForestBatch, ForestRenderer},
    pass::{depth_pipeline, lit_pipeline, Depth, Stage, Surface},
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

/// The two pipelines the ground is drawn through, compiled once.
pub(crate) struct TerrainPipelines {
    lit: wgpu::RenderPipeline,
    caster: wgpu::RenderPipeline,
}

impl TerrainPipelines {
    pub(crate) fn new(
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        batch: &ForestBatch,
        surface: Surface,
    ) -> Self {
        let module = shaders::module(gpu, "forest terrain", shaders::forest_terrain());
        let buffer = |attributes| {
            Some(wgpu::VertexBufferLayout {
                array_stride: VERTEX_BYTES,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let lit = lit_pipeline(
            gpu,
            &[Some(scene_layout), None, Some(shadow_layout)],
            &module,
            surface,
            &[buffer(&ATTRIBUTES)],
            Depth::Surface,
            Stage::LIT,
            "forest terrain",
        );
        let caster = depth_pipeline(
            gpu,
            &[Some(batch.shadow_light_layout())],
            &batch.shadow_module,
            "terrain",
            &[buffer(&ATTRIBUTES[..1])],
            "forest terrain shadow",
        );
        Self { lit, caster }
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

    /// Draws the lit surface; the scene and shadow groups are already bound.
    pub(crate) fn draw(&self, pipelines: &TerrainPipelines, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&pipelines.lit);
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
    /// ground disc, or back on the disc with `None`. The surface casts into
    /// the shared shadow map, so the cached map is redrawn.
    pub fn set_terrain(&mut self, terrain: Option<&TerrainMesh>) -> Result<()> {
        self.terrain = match terrain {
            Some(mesh) => {
                let uploaded = TerrainGpu::upload(&self.gpu, mesh)?;
                if self.terrain_pipelines.is_none() {
                    self.terrain_pipelines = Some(TerrainPipelines::new(
                        &self.gpu,
                        self.scene.layout(),
                        self.shadow.layout(),
                        &self.batch,
                        self.surface(),
                    ));
                }
                Some(uploaded)
            }
            None => None,
        };
        self.revision = self.revision.wrapping_add(1);
        self.shadow_state.invalidate();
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> TerrainMesh {
        TerrainMesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.5, 0.0],
                [0.0, 0.0, 1.0],
                [1.0, 2.0, 1.0],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 4],
            meta: vec![[0.0, 1.0, 0.0, 0.0]; 4],
            indices: vec![0, 1, 2, 2, 1, 3],
        }
    }

    #[test]
    fn a_sound_mesh_is_taken_and_its_box_holds_every_vertex() {
        let mesh = quad();
        mesh.validate().unwrap();
        let b = mesh.bounds().unwrap();
        assert_eq!((b.min.y, b.max.y), (0.0, 2.0));
        assert_eq!(mesh.interleaved().len(), 40);
        assert_eq!(&mesh.interleaved()[10..13], &[1.0, 0.5, 0.0]);
    }

    #[test]
    fn a_broken_mesh_is_refused_by_what_is_wrong() {
        let mut short = quad();
        short.normals.pop();
        assert!(short
            .validate()
            .unwrap_err()
            .to_string()
            .contains("normals"));
        let mut past = quad();
        past.indices[5] = 9;
        assert!(past.validate().unwrap_err().to_string().contains("index 9"));
        let mut torn = quad();
        torn.indices.pop();
        assert!(torn
            .validate()
            .unwrap_err()
            .to_string()
            .contains("triangles"));
        let mut nan = quad();
        nan.positions[1][1] = f32::NAN;
        assert!(nan.validate().unwrap_err().to_string().contains("finite"));
        assert!(TerrainMesh::default().bounds().is_none());
    }

    #[test]
    fn an_oversize_surface_is_refused_by_name() {
        let limits = wgpu::Limits {
            max_buffer_size: 4_000,
            ..wgpu::Limits::default()
        };
        assert_eq!(check_limits(&limits, 100, 999).unwrap(), 999);
        let error = check_limits(&limits, 101, 3).unwrap_err().to_string();
        assert!(error.contains("terrain vertices"), "{error}");
        let error = check_limits(&limits, 3, 1_001).unwrap_err().to_string();
        assert!(error.contains("terrain indices"), "{error}");
    }

    #[test]
    fn caster_bounds_preserves_full_terrain_span() {
        let mut hill = quad();
        hill.positions = vec![
            [-200.0, -2.5, -180.0],
            [240.0, 42.0, -180.0],
            [-200.0, 5.0, 210.0],
            [240.0, 18.0, 210.0],
        ];
        let expected = hill.bounds().unwrap();
        assert_eq!(expected.min, Vec3::new(-200.0, -2.5, -180.0));
        assert_eq!(expected.max, Vec3::new(240.0, 42.0, 210.0));
        assert_eq!(caster_bounds(expected), expected);
        if let Ok(gpu) = pollster::block_on(Gpu::request(None)) {
            let uploaded = TerrainGpu::upload(&gpu, &hill).unwrap();
            assert_eq!(uploaded.caster_bounds(), expected);
        }
    }
}
