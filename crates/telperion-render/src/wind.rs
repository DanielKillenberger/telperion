//! The wind's limbs on the device: one storage buffer of `Limb` the wood,
//! foliage and shadow shaders read, each a limb's pose and its twigs. The
//! solver that writes them is `telperion_core::wind`, the one every consumer
//! shares; at rest the buffer holds one 112-byte identity limb. Beside it
//! stand the rides of `limbs.wgsl`, which limb draws each branch.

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

/// The table of one entry: each limb draws what names it (`limbs.wgsl`).
pub(crate) const RIDES_ITSELF: [u32; 2] = [0; 2];

/// Shared GPU limb pose and ride storage buffers and their bind group.
pub struct WindGpu {
    layout: wgpu::BindGroupLayout,
    limbs: Option<Held>,
    rides: Option<Held>,
    group: wgpu::BindGroup,
    /// The limbs last written, kept so a frame allocates nothing.
    staged: Vec<Limb>,
}

impl WindGpu {
    pub(crate) fn make_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        // A leaf's fragments ask the rides for the limb whose colour it keeps.
        let entry = |binding, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wind limbs"),
                entries: &[
                    entry(0, wgpu::ShaderStages::VERTEX),
                    entry(1, wgpu::ShaderStages::VERTEX_FRAGMENT),
                ],
            })
    }

    pub fn new(gpu: &Gpu) -> Self {
        Self::with_layout(gpu, Self::make_layout(gpu))
    }

    pub(crate) fn with_layout(gpu: &Gpu, layout: wgpu::BindGroupLayout) -> Self {
        let (mut limbs, mut rides) = (None, None);
        write(gpu, &mut limbs, &[Limb::IDENTITY]);
        write(gpu, &mut rides, &[RIDES_ITSELF]);
        let group = group_of(gpu, &layout, &limbs, &rides);
        Self {
            layout,
            limbs,
            rides,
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
        [&self.limbs, &self.rides]
            .into_iter()
            .flatten()
            .map(|h| h.buffer().size())
            .sum()
    }

    /// Writes the solver's limbs, each pose beside its twigs, and the rides
    /// of a waking solver when they changed.
    pub fn upload(&mut self, gpu: &Gpu, solver: &mut WindSolver) {
        self.staged.clear();
        self.staged
            .extend(Limb::pair(solver.poses(), solver.twigs()));
        if self.staged.is_empty() {
            self.staged.push(Limb::IDENTITY);
        }
        let mut moved = write(gpu, &mut self.limbs, &self.staged);
        if let Some(rides) = solver.take_rides() {
            moved |= write(gpu, &mut self.rides, rides);
        }
        if moved {
            self.group = group_of(gpu, &self.layout, &self.limbs, &self.rides);
        }
    }
}

/// Writes `rows` into `held`. Whether that took another buffer.
fn write<T: bytemuck::Pod>(gpu: &Gpu, held: &mut Option<Held>, rows: &[T]) -> bool {
    let size = |held: &Option<Held>| held.as_ref().map(|h| h.buffer().size());
    let before = size(held);
    buffer::write(
        gpu,
        held,
        "wind limbs",
        wgpu::BufferUsages::STORAGE,
        bytemuck::cast_slice(rows),
    );
    size(held) != before
}

fn group_of(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    limbs: &Option<Held>,
    rides: &Option<Held>,
) -> wgpu::BindGroup {
    let bound = |held: &Option<Held>| held.as_ref().expect("written").buffer().clone();
    make_group(gpu, layout, &bound(limbs), &bound(rides))
}

pub(crate) fn make_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    limbs: &wgpu::Buffer,
    rides: &wgpu::Buffer,
) -> wgpu::BindGroup {
    let buffers = [limbs, rides];
    let entries = [0, 1].map(|i| wgpu::BindGroupEntry {
        binding: i as u32,
        resource: buffers[i].as_entire_binding(),
    });
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("wind limbs"),
        layout,
        entries: &entries,
    })
}
