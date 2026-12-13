//! Lazy WebGPU wireframe overlay for fitted collision capsules.
//!
//! Dormant until populated: holds zero GPU buffers or pipelines while off, and
//! releases all GPU resources when cleared. Drawn at the end of the solo
//! vegetation pass with depth writes disabled (visible high-contrast cyan +
//! occluded low-opacity cyan) and wind-tracked via `WindGpu`.
use bytemuck::{Pod, Zeroable};

use crate::{
    device::{Gpu, RenderError, Result},
    pass::Surface,
    scene::DEPTH_FORMAT,
};

const RING_SEGMENTS: usize = 16;
const ARC_SEGMENTS: usize = 8;

/// One vertex of the reusable unit wire capsule template.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct WireVertex {
    pub local: [f32; 3],
    pub end_select: f32,
}

/// One per-capsule GPU instance (32 bytes, 16-byte aligned).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct OverlayCapsule {
    /// Endpoint A in rest-space tree-local metres (`xyz`) and radius (`w`).
    pub a_radius: [f32; 4],
    /// Endpoint B in rest-space tree-local metres.
    pub b: [f32; 3],
    /// `WindSolver` limb index matching `Wood::submit`.
    pub limb: u32,
}

/// Snapshot of collider overlay state for R4 dormant/resource verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverlayStats {
    pub active: bool,
    pub allocated: bool,
    pub count: u32,
    pub allocations: u64,
    pub draws: u64,
}

/// Generates line-list vertices for one unit wire capsule: three rings (A, mid, B),
/// four longitudinal rails, and two orthogonal meridian semicircles on each cap.
pub(crate) fn wire_capsule_vertices() -> Vec<WireVertex> {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let mut verts = Vec::with_capacity(RING_SEGMENTS * 6 + 8 + ARC_SEGMENTS * 8);

    // Three equatorial rings at end A (0.0), mid-shaft (0.5), and end B (1.0).
    for end_select in [0.0f32, 0.5, 1.0] {
        for i in 0..RING_SEGMENTS {
            let t0 = (i as f32 / RING_SEGMENTS as f32) * TAU;
            let t1 = ((i + 1) as f32 / RING_SEGMENTS as f32) * TAU;
            verts.push(WireVertex {
                local: [t0.cos(), 0.0, t0.sin()],
                end_select,
            });
            verts.push(WireVertex {
                local: [t1.cos(), 0.0, t1.sin()],
                end_select,
            });
        }
    }

    // Four longitudinal rails connecting end A to end B.
    for k in 0..4 {
        let theta = k as f32 * FRAC_PI_2;
        let local = [theta.cos(), 0.0, theta.sin()];
        verts.push(WireVertex {
            local,
            end_select: 0.0,
        });
        verts.push(WireVertex {
            local,
            end_select: 1.0,
        });
    }

    // Rounded ends: two orthogonal meridian semicircles on bottom cap (A, -Y)
    // and top cap (B, +Y).
    for (end_select, sign) in [(0.0f32, -1.0f32), (1.0f32, 1.0f32)] {
        for i in 0..ARC_SEGMENTS {
            let a0 = (i as f32 / ARC_SEGMENTS as f32) * PI;
            let a1 = ((i + 1) as f32 / ARC_SEGMENTS as f32) * PI;
            // XY plane arc
            verts.push(WireVertex {
                local: [a0.cos(), sign * a0.sin(), 0.0],
                end_select,
            });
            verts.push(WireVertex {
                local: [a1.cos(), sign * a1.sin(), 0.0],
                end_select,
            });
            // ZY plane arc
            verts.push(WireVertex {
                local: [0.0, sign * a0.sin(), a0.cos()],
                end_select,
            });
            verts.push(WireVertex {
                local: [0.0, sign * a1.sin(), a1.cos()],
                end_select,
            });
        }
    }

    verts
}

/// Validates and unpacks 7-float-per-capsule geometry (`ax, ay, az, bx, by, bz, radius`)
/// and per-capsule curve run indices into GPU instances using `run_to_limb`.
pub fn unpack_capsules(
    geometry: &[f32],
    runs: &[u32],
    run_to_limb: &[u32],
) -> Result<Vec<OverlayCapsule>> {
    let expected = runs
        .len()
        .checked_mul(7)
        .ok_or_else(|| RenderError::InvalidInput("collider count overflow".into()))?;
    if geometry.len() != expected {
        return Err(RenderError::InvalidInput(format!(
            "collider geometry length {} disagrees with {} runs",
            geometry.len(),
            runs.len()
        )));
    }
    let mut out = Vec::with_capacity(runs.len());
    for (chunk, &run) in geometry.chunks_exact(7).zip(runs.iter()) {
        if !chunk.iter().all(|v| v.is_finite()) || chunk[6] < 0.0 {
            return Err(RenderError::InvalidInput(
                "collider capsule geometry".into(),
            ));
        }
        let limb = run_to_limb.get(run as usize).copied().unwrap_or(0);
        out.push(OverlayCapsule {
            a_radius: [chunk[0], chunk[1], chunk[2], chunk[6]],
            b: [chunk[3], chunk[4], chunk[5]],
            limb,
        });
    }
    Ok(out)
}

struct OverlayGpu {
    visible: wgpu::RenderPipeline,
    occluded: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    vertex_count: u32,
    instances: wgpu::Buffer,
    instance_capacity: usize,
}

impl OverlayGpu {
    fn new(
        gpu: &Gpu,
        surface: Surface,
        scene_layout: &wgpu::BindGroupLayout,
        wind_layout: &wgpu::BindGroupLayout,
        initial: &[OverlayCapsule],
    ) -> Self {
        let shader =
            crate::shaders::module(gpu, "collider overlay", crate::shaders::collider_overlay());
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("collider overlay"),
                bind_group_layouts: &[Some(scene_layout), Some(wind_layout)],
                immediate_size: 0,
            });
        let make = |label: &'static str, fragment: &'static str, compare: wgpu::CompareFunction| {
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(label),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vertex"),
                        compilation_options: Default::default(),
                        buffers: &[
                            Some(wgpu::VertexBufferLayout {
                                array_stride: std::mem::size_of::<WireVertex>() as u64,
                                step_mode: wgpu::VertexStepMode::Vertex,
                                attributes: &[
                                    wgpu::VertexAttribute {
                                        format: wgpu::VertexFormat::Float32x3,
                                        offset: 0,
                                        shader_location: 0,
                                    },
                                    wgpu::VertexAttribute {
                                        format: wgpu::VertexFormat::Float32,
                                        offset: 12,
                                        shader_location: 1,
                                    },
                                ],
                            }),
                            Some(wgpu::VertexBufferLayout {
                                array_stride: std::mem::size_of::<OverlayCapsule>() as u64,
                                step_mode: wgpu::VertexStepMode::Instance,
                                attributes: &[
                                    wgpu::VertexAttribute {
                                        format: wgpu::VertexFormat::Float32x4,
                                        offset: 0,
                                        shader_location: 2,
                                    },
                                    wgpu::VertexAttribute {
                                        format: wgpu::VertexFormat::Float32x3,
                                        offset: 16,
                                        shader_location: 3,
                                    },
                                    wgpu::VertexAttribute {
                                        format: wgpu::VertexFormat::Uint32,
                                        offset: 28,
                                        shader_location: 4,
                                    },
                                ],
                            }),
                        ],
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some(fragment),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: surface.format,
                            blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                    }),
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::LineList,
                        cull_mode: None,
                        ..Default::default()
                    },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(compare),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: wgpu::MultisampleState {
                        count: surface.samples,
                        alpha_to_coverage_enabled: false,
                        ..Default::default()
                    },
                    multiview_mask: None,
                    cache: None,
                })
        };

        let visible = make(
            "collider overlay visible",
            "fragment_visible",
            wgpu::CompareFunction::LessEqual,
        );
        let occluded = make(
            "collider overlay occluded",
            "fragment_occluded",
            wgpu::CompareFunction::Greater,
        );

        let verts = wire_capsule_vertices();
        let vertices =
            create_vertex_buffer(gpu, "collider wire mesh", bytemuck::cast_slice(&verts));
        let cap = initial.len().max(1);
        let instances = create_instance_buffer(gpu, cap);
        gpu.queue
            .write_buffer(&instances, 0, bytemuck::cast_slice(initial));
        Self {
            visible,
            occluded,
            vertices,
            vertex_count: verts.len() as u32,
            instances,
            instance_capacity: cap,
        }
    }

    fn upload(&mut self, gpu: &Gpu, capsules: &[OverlayCapsule]) -> bool {
        let mut reallocated = false;
        if capsules.len() > self.instance_capacity {
            self.instances = create_instance_buffer(gpu, capsules.len());
            self.instance_capacity = capsules.len();
            reallocated = true;
        }
        gpu.queue
            .write_buffer(&self.instances, 0, bytemuck::cast_slice(capsules));
        reallocated
    }
}

fn create_vertex_buffer(gpu: &Gpu, label: &str, bytes: &[u8]) -> wgpu::Buffer {
    let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes.len().max(16) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue.write_buffer(&buf, 0, bytes);
    buf
}

fn create_instance_buffer(gpu: &Gpu, capacity: usize) -> wgpu::Buffer {
    let bytes = (capacity.max(1) * std::mem::size_of::<OverlayCapsule>()) as u64;
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("collider overlay instances"),
        size: bytes,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[derive(Default)]
pub struct ColliderOverlay {
    gpu: Option<OverlayGpu>,
    count: u32,
    allocations: u64,
    draws: u64,
}

impl ColliderOverlay {
    /// Uploads capsule instances, lazily creating GPU resources on first non-empty
    /// call. An empty slice clears and releases all GPU resources immediately.
    pub fn set(
        &mut self,
        gpu: &Gpu,
        surface: Surface,
        scene_layout: &wgpu::BindGroupLayout,
        wind_layout: &wgpu::BindGroupLayout,
        capsules: &[OverlayCapsule],
    ) {
        if capsules.is_empty() {
            self.clear();
            return;
        }
        match &mut self.gpu {
            Some(res) => {
                if res.upload(gpu, capsules) {
                    self.allocations += 1;
                }
            }
            None => {
                self.gpu = Some(OverlayGpu::new(
                    gpu,
                    surface,
                    scene_layout,
                    wind_layout,
                    capsules,
                ));
                self.allocations += 1;
            }
        }
        self.count = capsules.len() as u32;
    }

    /// Removes the overlay and drops all GPU buffers and pipelines.
    pub fn clear(&mut self) {
        self.gpu = None;
        self.count = 0;
    }

    pub fn stats(&self) -> OverlayStats {
        OverlayStats {
            active: self.gpu.is_some() && self.count > 0,
            allocated: self.gpu.is_some(),
            count: self.count,
            allocations: self.allocations,
            draws: self.draws,
        }
    }

    /// Draws occluded then visible wireframe edges inside the solo vegetation pass.
    /// Does not modify ordinary `FrameStats`.
    pub fn draw<'a>(
        &'a mut self,
        pass: &mut wgpu::RenderPass<'a>,
        wind_group: &'a wgpu::BindGroup,
    ) {
        let Some(res) = self.gpu.as_ref() else {
            return;
        };
        if self.count == 0 {
            return;
        }
        pass.set_bind_group(1, wind_group, &[]);
        pass.set_vertex_buffer(0, res.vertices.slice(..));
        pass.set_vertex_buffer(1, res.instances.slice(..));

        pass.set_pipeline(&res.occluded);
        pass.draw(0..res.vertex_count, 0..self.count);

        pass.set_pipeline(&res.visible);
        pass.draw(0..res.vertex_count, 0..self.count);

        self.draws += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mirrors `collider_overlay.wgsl::vertex` rest-space transform for CPU verification.
    fn eval_wire_point(v: WireVertex, c: OverlayCapsule) -> [f32; 3] {
        let a = [c.a_radius[0], c.a_radius[1], c.a_radius[2]];
        let r = c.a_radius[3];
        let b = c.b;
        let delta = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let seg_len = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        let axis = if seg_len > 1e-6 {
            [delta[0] / seg_len, delta[1] / seg_len, delta[2] / seg_len]
        } else {
            [0.0, 1.0, 0.0]
        };
        let ref_up = if axis[1].abs() < 0.99 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let cross = |u: [f32; 3], w: [f32; 3]| {
            [
                u[1] * w[2] - u[2] * w[1],
                u[2] * w[0] - u[0] * w[2],
                u[0] * w[1] - u[1] * w[0],
            ]
        };
        let tx_raw = cross(ref_up, axis);
        let tx_len = (tx_raw[0] * tx_raw[0] + tx_raw[1] * tx_raw[1] + tx_raw[2] * tx_raw[2]).sqrt();
        let t_x = [tx_raw[0] / tx_len, tx_raw[1] / tx_len, tx_raw[2] / tx_len];
        let t_z = cross(axis, t_x);
        let s = v.end_select;
        let anchor = [
            a[0] * (1.0 - s) + b[0] * s,
            a[1] * (1.0 - s) + b[1] * s,
            a[2] * (1.0 - s) + b[2] * s,
        ];
        [
            anchor[0] + (t_x[0] * v.local[0] + axis[0] * v.local[1] + t_z[0] * v.local[2]) * r,
            anchor[1] + (t_x[1] * v.local[0] + axis[1] * v.local[1] + t_z[1] * v.local[2]) * r,
            anchor[2] + (t_x[2] * v.local[0] + axis[2] * v.local[1] + t_z[2] * v.local[2]) * r,
        ]
    }

    #[test]
    fn wire_capsule_geometry_has_unit_offsets_rings_rails_and_caps() {
        let verts = wire_capsule_vertices();
        assert_eq!(verts.len() % 2, 0, "line list pairs");
        assert_eq!(verts.len(), RING_SEGMENTS * 6 + 8 + ARC_SEGMENTS * 8);
        for v in &verts {
            let len = (v.local[0] * v.local[0] + v.local[1] * v.local[1] + v.local[2] * v.local[2])
                .sqrt();
            assert!((len - 1.0).abs() < 1e-5, "unit sphere direction: {v:?}");
            assert!((0.0..=1.0).contains(&v.end_select));
        }
        // Has bottom cap (-Y), top cap (+Y), and longitudinal rails spanning 0 -> 1.
        assert!(verts.iter().any(|v| v.local[1] < -0.9));
        assert!(verts.iter().any(|v| v.local[1] > 0.9));
        assert!(verts
            .chunks_exact(2)
            .any(|seg| seg[0].end_select == 0.0 && seg[1].end_select == 1.0));
    }

    #[test]
    fn capsule_transform_handles_sphere_vertical_and_branching_limbs_without_nan() {
        let verts = wire_capsule_vertices();
        let cases = [
            // Sphere (a == b)
            OverlayCapsule {
                a_radius: [1.0, 2.0, -0.5, 0.25],
                b: [1.0, 2.0, -0.5],
                limb: 0,
            },
            // Exact vertical limb (+Y)
            OverlayCapsule {
                a_radius: [0.0, 0.0, 0.0, 0.3],
                b: [0.0, 4.0, 0.0],
                limb: 0,
            },
            // Downward vertical limb (-Y)
            OverlayCapsule {
                a_radius: [0.0, 3.0, 0.0, 0.15],
                b: [0.0, 1.0, 0.0],
                limb: 1,
            },
            // Angled branching limb
            OverlayCapsule {
                a_radius: [0.2, 2.0, -0.1, 0.08],
                b: [1.6, 2.9, 0.7],
                limb: 2,
            },
        ];
        for (i, c) in cases.iter().enumerate() {
            let mut max_y = f32::MIN;
            let mut min_y = f32::MAX;
            for &v in &verts {
                let p = eval_wire_point(v, *c);
                assert!(
                    p.iter().all(|x| x.is_finite()),
                    "case {i} produced non-finite vertex {p:?}"
                );
                if i == 0 {
                    // Sphere: every wire point sits at exact radius from centre.
                    let dx = p[0] - c.a_radius[0];
                    let dy = p[1] - c.a_radius[1];
                    let dz = p[2] - c.a_radius[2];
                    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                    assert!(
                        (dist - c.a_radius[3]).abs() < 1e-5,
                        "sphere distance {dist} != {}",
                        c.a_radius[3]
                    );
                }
                max_y = max_y.max(p[1]);
                min_y = min_y.min(p[1]);
            }
            if i == 1 {
                // Vertical trunk from y=0..4 with radius 0.3 spans -0.3..4.3.
                assert!((min_y - (-0.3)).abs() < 1e-4, "min_y={min_y}");
                assert!((max_y - 4.3).abs() < 1e-4, "max_y={max_y}");
            }
        }
    }

    #[test]
    fn unpack_maps_runs_to_limbs_and_rejects_malformed_inputs() {
        let geom = [
            0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.2, // run 0 -> limb 0
            0.0, 2.0, 0.0, 1.0, 3.0, 0.0, 0.1, // run 2 -> limb 5
            1.0, 3.0, 0.0, 1.0, 3.0, 0.0, 0.05, // sphere, run 99 -> fallback 0
        ];
        let runs = [0u32, 2, 99];
        let run_to_limb = [0u32, 3, 5];
        let out = unpack_capsules(&geom, &runs, &run_to_limb).unwrap();
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].limb, 0);
        assert_eq!(out[1].limb, 5);
        assert_eq!(out[2].limb, 0);
        assert_eq!(out[2].a_radius[3], 0.05);

        // Length mismatch
        assert!(unpack_capsules(&geom[..6], &[0], &run_to_limb).is_err());
        // Negative radius
        let mut neg = geom;
        neg[6] = -0.1;
        assert!(unpack_capsules(&neg, &runs, &run_to_limb).is_err());
        // NaN coordinate
        let mut nan = geom;
        nan[2] = f32::NAN;
        assert!(unpack_capsules(&nan, &runs, &run_to_limb).is_err());
    }

    #[test]
    fn dormant_overlay_starts_with_zero_allocations_and_draws() {
        let mut overlay = ColliderOverlay::default();
        assert_eq!(
            overlay.stats(),
            OverlayStats {
                active: false,
                allocated: false,
                count: 0,
                allocations: 0,
                draws: 0,
            }
        );
        overlay.clear();
        assert_eq!(overlay.stats().allocations, 0);
        assert_eq!(overlay.stats().draws, 0);
    }
}
