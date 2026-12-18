//! The wind's limbs on the device: one storage buffer of `Limb` the wood,
//! foliage and shadow shaders read, each a limb's pose and its twigs. The
//! solver that writes them is `telperion_core::wind`, the one every consumer
//! shares; at rest the buffer holds one 112-byte identity limb.

use telperion_core::wind::TWIG_SLOTS;
pub use telperion_core::wind::{Contact, LimbPose, TwigImpulseSlot, TwigPose, WindSolver};

use crate::{
    buffer::{self, Held},
    device::Gpu,
};

#[cfg(test)]
mod cost;
#[cfg(test)]
mod frames;
pub(crate) mod grid;
#[cfg(test)]
mod tests;

/// One limb as `wind.wgsl` reads it: its pose, then its twigs (112 bytes).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Limb {
    pose: LimbPose,
    twig: TwigPose,
}

impl Limb {
    pub(crate) const IDENTITY: Self = Self {
        pose: LimbPose::IDENTITY,
        twig: TwigPose {
            whip: [0.0; 3],
            core: 0.0,
            reach: 0.0,
            root: 0.0,
            reserved: [0.0; 2],
        },
    };

    // Forest-only lanes. The sign selects the visible curve page for
    // prewarmed Heroes. The other lanes keep their CPU solver semantics.
    pub(crate) fn set_mid(&mut self, owner: u32, count: f32) {
        self.twig.reserved = [owner as f32, count];
    }

    // Hero bend.w is the aerial-root pin height. Only compact joints
    // have a spare dir.w, read from the first joint of the page.
    pub(crate) fn set_mid_weight(joints: &mut [Self], weight: f32) {
        if let Some(first) = joints.first_mut() {
            first.pose.dir[3] = weight;
        }
    }

    pub(crate) fn set_caster_owner(&mut self, owner: u32) {
        self.pose.bend[3] = owner as f32;
    }

    /// Compact static joints share the pose buffer. The sign of the
    /// descriptor blend selects this interpretation in forest_wind.wgsl.
    pub(crate) fn joint(limb: &telperion_core::motion::MotionLimb, count: usize) -> Self {
        let mut result = Self::IDENTITY;
        let delta = std::array::from_fn::<_, 3, _>(|i| limb.tip[i] - limb.pivot[i]);
        let length = delta.iter().map(|n| n * n).sum::<f32>().sqrt().max(1e-6);
        result.pose.base_rest[..3].copy_from_slice(&limb.pivot);
        result.pose.dir[..3].copy_from_slice(&delta.map(|v| v / length));
        result.pose.base_world[3] = limb.parent.min(count as u32) as f32;
        if limb.parent != u32::MAX {
            result.pose.base_rest[3] = limb.compliance / length;
        }
        result
    }

    /// Each limb's pose beside its twigs, as the buffer holds them.
    pub(crate) fn pair<'a>(
        poses: &'a [LimbPose],
        twigs: &'a [TwigPose],
    ) -> impl Iterator<Item = Self> + 'a {
        let twigs = poses.iter().zip(twigs);
        twigs.map(|(&pose, &twig)| Self { pose, twig })
    }
}

/// The contact impulses ringing in a tree's twigs, as its frame's block and
/// its sun's read them: none on a tree no contact has brushed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwigSlots {
    pub(crate) slots: [TwigImpulseSlot; TWIG_SLOTS],
    pub(crate) count: u32,
}

impl TwigSlots {
    pub(crate) fn of(solver: &WindSolver) -> Self {
        let ring = solver.twig_contacts();
        Self {
            slots: *ring.slots(),
            count: ring.count() as u32,
        }
    }
}

/// Shared GPU limb pose storage buffer and bind group (`@binding(0)`).
pub struct WindGpu {
    layout: wgpu::BindGroupLayout,
    limbs: Option<Held>,
    group: wgpu::BindGroup,
    /// The limbs last written, kept so a frame allocates nothing.
    staged: Vec<Limb>,
}

impl WindGpu {
    pub(crate) fn make_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wind limbs"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            })
    }

    pub fn new(gpu: &Gpu) -> Self {
        Self::with_layout(gpu, Self::make_layout(gpu))
    }

    pub(crate) fn with_layout(gpu: &Gpu, layout: wgpu::BindGroupLayout) -> Self {
        let mut limbs = None;
        buffer::write(
            gpu,
            &mut limbs,
            "wind limb poses",
            wgpu::BufferUsages::STORAGE,
            bytemuck::bytes_of(&Limb::IDENTITY),
        );
        let group = make_group(gpu, &layout, limbs.as_ref().unwrap().buffer());
        Self {
            layout,
            limbs,
            group,
            staged: Vec::new(),
        }
    }

    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub fn group(&self) -> &wgpu::BindGroup {
        &self.group
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.limbs.as_ref().map_or(0, |h| h.buffer().size())
    }

    /// Writes the solver's limbs, each pose beside its twigs.
    pub fn upload(&mut self, gpu: &Gpu, solver: &WindSolver) {
        self.staged.clear();
        self.staged
            .extend(Limb::pair(solver.poses(), solver.twigs()));
        if self.staged.is_empty() {
            self.staged.push(Limb::IDENTITY);
        }
        let prev_size = self.limbs.as_ref().map(|h| h.buffer().size());
        buffer::write(
            gpu,
            &mut self.limbs,
            "wind limb poses",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(&self.staged),
        );
        if self.limbs.as_ref().map(|h| h.buffer().size()) != prev_size {
            self.group = make_group(gpu, &self.layout, self.limbs.as_ref().unwrap().buffer());
        }
    }
}

pub(crate) fn make_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("wind limbs"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}
