//! Static closed-tube wood buffers packed from `telperion_core::surface::CoarseWood`
//! into the exact 40-byte (`10 × u32`) vertex layout that `wood.wgsl` and `shadow.wgsl`
//! read, enabling Mid/Far forest tiers to draw wood with zero per-frame curve surfacing.
use crate::buffer::Owned;
use crate::curve::VERTEX_FLOATS;
use crate::device::{Gpu, RenderError, Result};
use telperion_core::surface::CoarseWood;
use wgpu::util::DeviceExt;

const VERTEX_WORDS: usize = VERTEX_FLOATS as usize;
const VERTEX_BYTES: u64 = VERTEX_FLOATS * 4;
const INDEX_BYTES: u64 = 4;

/// Pre-tessellated coarse wood uploaded once to vertex and index buffers.
#[allow(dead_code)]
pub(crate) struct StaticWood {
    vertices: Owned,
    indices: Owned,
    index_count: u32,
    vertex_count: u32,
}

/// Packs `coarse` into interleaved 40-byte vertices:
/// `[px, py, pz, nx, ny, nz, u, v, radius, limb_idx]`.
pub(crate) fn pack_vertices(coarse: &CoarseWood, run_to_limb: &[u32]) -> Vec<[u32; VERTEX_WORDS]> {
    let mesh = &coarse.mesh;
    let count = mesh.radii.len();
    debug_assert_eq!(mesh.positions.len(), count * 3);
    debug_assert_eq!(mesh.normals.len(), count * 3);
    debug_assert_eq!(mesh.coords.len(), count * 2);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let p = &mesh.positions[i * 3..i * 3 + 3];
        let n = &mesh.normals[i * 3..i * 3 + 3];
        let c = &mesh.coords[i * 2..i * 2 + 2];
        let r = mesh.radii[i];
        let limb = coarse
            .vertex_runs
            .get(i)
            .and_then(|&run| run_to_limb.get(run as usize))
            .copied()
            .unwrap_or(0);
        out.push([
            p[0].to_bits(),
            p[1].to_bits(),
            p[2].to_bits(),
            n[0].to_bits(),
            n[1].to_bits(),
            n[2].to_bits(),
            c[0].to_bits(),
            c[1].to_bits(),
            r.to_bits(),
            limb,
        ]);
    }
    out
}

/// Validates that static wood vertex and index buffers fit `u32` counts and
/// `limits.max_buffer_size`, returning a named `RenderError::Oversize` on
/// overflow or when a buffer exceeds the device's granted limit.
pub(crate) fn check_limits(
    limits: &wgpu::Limits,
    vertex_count: usize,
    index_count: usize,
) -> Result<(u32, u32)> {
    let max_buffer = limits.max_buffer_size;
    let vertex_limit = max_buffer.min(u64::from(u32::MAX) * VERTEX_BYTES);
    let vertex_bytes = (vertex_count as u64)
        .checked_mul(VERTEX_BYTES)
        .unwrap_or(u64::MAX);
    if vertex_count > u32::MAX as usize || vertex_bytes > max_buffer {
        return Err(RenderError::Oversize {
            buffer: "static wood vertices",
            bytes: vertex_bytes,
            limit: vertex_limit,
        });
    }
    let index_limit = max_buffer.min(u64::from(u32::MAX) * INDEX_BYTES);
    let index_bytes = (index_count as u64)
        .checked_mul(INDEX_BYTES)
        .unwrap_or(u64::MAX);
    if index_count > u32::MAX as usize || index_bytes > max_buffer {
        return Err(RenderError::Oversize {
            buffer: "static wood indices",
            bytes: index_bytes,
            limit: index_limit,
        });
    }
    Ok((vertex_count as u32, index_count as u32))
}

#[allow(dead_code)]
impl StaticWood {
    /// Uploads `coarse` as static vertex and index buffers. Returns `Ok(None)`
    /// when `coarse` carries no geometry, or `Err(RenderError::Oversize)` when
    /// either buffer overflows `u32` counts or `max_buffer_size`.
    pub(crate) fn from_coarse(
        gpu: &Gpu,
        coarse: &CoarseWood,
        run_to_limb: &[u32],
    ) -> Result<Option<Self>> {
        if coarse.mesh.radii.is_empty() || coarse.mesh.indices.is_empty() {
            return Ok(None);
        }
        let (vertex_count, index_count) = check_limits(
            &gpu.device.limits(),
            coarse.mesh.radii.len(),
            coarse.mesh.indices.len(),
        )?;
        let packed = pack_vertices(coarse, run_to_limb);
        let vertices = Owned::new(
            gpu,
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("static wood vertices"),
                    contents: bytemuck::cast_slice(&packed),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
        );
        let indices = Owned::new(
            gpu,
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("static wood indices"),
                    contents: bytemuck::cast_slice(&coarse.mesh.indices),
                    usage: wgpu::BufferUsages::INDEX,
                }),
        );
        Ok(Some(Self {
            vertices,
            indices,
            index_count,
            vertex_count,
        }))
    }

    pub(crate) fn index_count(&self) -> u32 {
        self.index_count
    }

    pub(crate) fn vertex_count(&self) -> u32 {
        self.vertex_count
    }

    pub(crate) fn triangles(&self) -> u32 {
        self.index_count / 3
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.vertices.size() + self.indices.size()
    }

    pub(crate) fn vertices(&self) -> &wgpu::Buffer {
        &self.vertices
    }

    pub(crate) fn indices(&self) -> &wgpu::Buffer {
        &self.indices
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wind::WindSolver;
    use telperion_core::{mesh, presets::Preset};

    #[test]
    fn static_wood_packs_40_byte_vertices_and_limb_indices_for_oak() {
        assert_eq!(std::mem::size_of::<[u32; VERTEX_WORDS]>(), 40);

        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 20.0;
        let built = mesh::drawn(&oak).expect("oak drawn");
        let coarse = built
            .curve
            .coarse_prefix(0.03, 0.02)
            .expect("coarse oak wood");
        assert!(!coarse.mesh.radii.is_empty());
        assert!(!coarse.mesh.indices.is_empty());

        let mut solver = WindSolver::default();
        solver.set_tree(&built.curve, built.motion, built.bounds, None, None);
        let run_to_limb = solver.run_to_limb();
        assert_eq!(run_to_limb.len(), built.curve.runs.len());

        let packed = pack_vertices(&coarse, run_to_limb);
        assert_eq!(packed.len(), coarse.mesh.radii.len());
        assert_eq!(
            std::mem::size_of_val(packed.as_slice()),
            coarse.mesh.radii.len() * 40
        );

        let mut saw_nonzero_limb = false;
        for (i, words) in packed.iter().enumerate() {
            assert_eq!(f32::from_bits(words[0]), coarse.mesh.positions[i * 3]);
            assert_eq!(f32::from_bits(words[1]), coarse.mesh.positions[i * 3 + 1]);
            assert_eq!(f32::from_bits(words[2]), coarse.mesh.positions[i * 3 + 2]);
            assert_eq!(f32::from_bits(words[3]), coarse.mesh.normals[i * 3]);
            assert_eq!(f32::from_bits(words[4]), coarse.mesh.normals[i * 3 + 1]);
            assert_eq!(f32::from_bits(words[5]), coarse.mesh.normals[i * 3 + 2]);
            assert_eq!(f32::from_bits(words[6]), coarse.mesh.coords[i * 2]);
            assert_eq!(f32::from_bits(words[7]), coarse.mesh.coords[i * 2 + 1]);
            assert_eq!(f32::from_bits(words[8]), coarse.mesh.radii[i]);
            let run = coarse.vertex_runs[i] as usize;
            let expected_limb = run_to_limb.get(run).copied().unwrap_or(0);
            assert_eq!(words[9], expected_limb);
            if expected_limb > 0 {
                saw_nonzero_limb = true;
            }
        }
        assert!(
            saw_nonzero_limb,
            "coarse oak should map at least one branch vertex to a non-root limb"
        );

        // Out-of-bounds run_to_limb falls back safely to limb 0.
        let fallback = pack_vertices(&coarse, &[]);
        assert!(fallback.iter().all(|w| w[9] == 0));

        // When a GPU is present, verify upload sizing and empty refusal.
        if let Ok(gpu) = pollster::block_on(Gpu::request(None)) {
            assert!(StaticWood::from_coarse(&gpu, &CoarseWood::default(), &[])
                .expect("empty coarse wood is Ok(None)")
                .is_none());
            let uploaded = StaticWood::from_coarse(&gpu, &coarse, run_to_limb)
                .expect("coarse wood fits device limits")
                .expect("uploaded coarse wood");
            assert_eq!(uploaded.vertex_count(), coarse.mesh.radii.len() as u32);
            assert_eq!(uploaded.index_count(), coarse.mesh.indices.len() as u32);
            assert_eq!(uploaded.triangles(), (coarse.mesh.indices.len() / 3) as u32);
            let expected_bytes =
                coarse.mesh.radii.len() as u64 * 40 + coarse.mesh.indices.len() as u64 * 4;
            assert_eq!(uploaded.bytes(), expected_bytes);
        }
    }

    #[test]
    fn static_wood_limit_check_refuses_oversize_and_overflow_by_name() {
        let limits = wgpu::Limits {
            max_buffer_size: 4_096,
            ..wgpu::Limits::default()
        };
        assert_eq!(check_limits(&limits, 100, 1_000).unwrap(), (100, 1_000));

        // Vertices over max_buffer_size (103 * 40 = 4120 > 4096).
        let err = check_limits(&limits, 103, 12).expect_err("oversize vertices must fail");
        assert!(
            matches!(
                err,
                RenderError::Oversize {
                    buffer: "static wood vertices",
                    bytes: 4_120,
                    limit: 4_096,
                }
            ),
            "unexpected error: {err:?}"
        );

        // Indices over max_buffer_size (1025 * 4 = 4100 > 4096).
        let err = check_limits(&limits, 10, 1_025).expect_err("oversize indices must fail");
        assert!(
            matches!(
                err,
                RenderError::Oversize {
                    buffer: "static wood indices",
                    bytes: 4_100,
                    limit: 4_096,
                }
            ),
            "unexpected error: {err:?}"
        );

        // Checked multiplication overflow / u32::MAX count overflow.
        let huge = wgpu::Limits {
            max_buffer_size: u64::MAX,
            ..wgpu::Limits::default()
        };
        let err = check_limits(&huge, usize::MAX, 3).expect_err("vertex overflow must fail");
        assert!(
            matches!(
                err,
                RenderError::Oversize {
                    buffer: "static wood vertices",
                    ..
                }
            ),
            "unexpected error: {err:?}"
        );
        let err = check_limits(&huge, 3, usize::MAX).expect_err("index overflow must fail");
        assert!(
            matches!(
                err,
                RenderError::Oversize {
                    buffer: "static wood indices",
                    ..
                }
            ),
            "unexpected error: {err:?}"
        );
    }
}
