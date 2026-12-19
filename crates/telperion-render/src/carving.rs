//! A portrait carved into a trunk's lower bark: an optional overlay a page
//! gives a tree (the Schrottwichtel gift), drawn by the wood's own lighting.
//! A tree with no carving draws exactly as it did: the table is empty, the
//! shaders never sample the map, and the map is one texel until a carving
//! arrives.
use crate::device::{Gpu, RenderError, Result};

/// The carving map's edge in texels: `R` relief height, `G` burn, `B` mask.
pub const CARVING_SIDE: u32 = 512;
/// The most trees one renderer carves at once.
pub const MAX_CARVINGS: usize = 16;
const MIPS: u32 = CARVING_SIDE.ilog2() + 1;
const NONE: u32 = u32::MAX;

/// Where on the lower trunk a carving sits and how it is cut, in the
/// tree's own frame: heights above its foot in metres, angles in radians
/// around the vertical through its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrunkCarving {
    pub y_min: f32,
    pub y_max: f32,
    pub yaw_center: f32,
    pub half_angle: f32,
    pub relief_strength: f32,
    pub burn_strength: f32,
}

impl TrunkCarving {
    /// Refuses a window that is empty, inverted, wraps the trunk, or a
    /// strength outside `[0, 1]`, by name.
    pub fn checked(self) -> Result<Self> {
        let finite = [
            self.y_min,
            self.y_max,
            self.yaw_center,
            self.half_angle,
            self.relief_strength,
            self.burn_strength,
        ]
        .iter()
        .all(|v| v.is_finite());
        let unit = |v: f32| (0.0..=1.0).contains(&v);
        if !finite
            || self.y_min < 0.0
            || self.y_max <= self.y_min
            || self.y_max - self.y_min > 4.0
            || !(0.05..=std::f32::consts::PI).contains(&self.half_angle)
            || !unit(self.relief_strength)
            || !unit(self.burn_strength)
        {
            return Err(RenderError::InvalidInput(format!(
                "a trunk carving needs 0 <= yMin < yMax <= yMin + 4, halfAngle in [0.05, pi] \
                 and strengths in [0, 1]; got {self:?}"
            )));
        }
        Ok(self)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Slot {
    window: [f32; 4],
    style: [f32; 4],
    /// The trunk's axis `[x, z]` at the window's foot, then at its top.
    axis: [f32; 4],
    owner: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Table {
    count: [u32; 4],
    slots: [Slot; MAX_CARVINGS],
}

/// The carved trees' maps, one array layer each, and the table the wood
/// shaders read them through.
pub(crate) struct Carvings {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    table: wgpu::Buffer,
    pub(crate) caster: wgpu::BindGroup,
    /// Owner, layer, window, and the trunk's axis at the window's foot and
    /// top, in table order.
    slots: Vec<(u32, u32, TrunkCarving, [f32; 4])>,
}

impl Carvings {
    pub(crate) fn caster_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("carved wood shadow"),
                entries: &Self::layout_entries(),
            })
    }

    fn caster_group(gpu: &Gpu, view: &wgpu::TextureView, table: &wgpu::Buffer) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("carved wood shadow"),
            layout: &Self::caster_layout(gpu),
            entries: &Self::bindings(view, table),
        })
    }

    pub(crate) fn bands(&self) -> [[f32; 4]; MAX_CARVINGS] {
        let mut bands = [[0.; 4]; MAX_CARVINGS];
        for (dst, &(tree, _, c, _)) in bands.iter_mut().zip(&self.slots) {
            *dst = [tree as f32, c.y_min, c.y_max, c.half_angle];
        }
        bands
    }

    pub(crate) fn new(gpu: &Gpu) -> Self {
        let (texture, view) = map(gpu, 1, 1, 1);
        let table = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("trunk carvings"),
            size: size_of::<Table>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let carvings = Self {
            caster: Self::caster_group(gpu, &view, &table),
            texture,
            view,
            table,
            slots: Vec::new(),
        };
        carvings.write_table(gpu);
        carvings
    }

    /// Carves `rgba` (`CARVING_SIDE`² RGBA8) into tree `owner`'s trunk,
    /// replacing any carving it had. Returns whether the map was made again,
    /// in which case every group holding it must be rebound.
    pub(crate) fn set(
        &mut self,
        gpu: &Gpu,
        owner: u32,
        rgba: &[u8],
        carving: TrunkCarving,
        trunk: &[[f32; 3]],
        capacity: u32,
    ) -> Result<bool> {
        let carving = carving.checked()?;
        let expected = (CARVING_SIDE * CARVING_SIDE * 4) as usize;
        if rgba.len() != expected {
            return Err(RenderError::InvalidInput(format!(
                "a trunk carving map is {CARVING_SIDE}x{CARVING_SIDE} RGBA8 ({expected} bytes), got {} bytes",
                rgba.len()
            )));
        }
        // The dormant map is one texel; the first carving makes the whole
        // array at once, so no carving's layer is ever lost to a regrowth.
        let grown = self.texture.width() != CARVING_SIDE;
        let layers = if grown {
            capacity.min(MAX_CARVINGS as u32)
        } else {
            self.texture.depth_or_array_layers()
        };
        let at = self.slots.iter().position(|s| s.0 == owner);
        let layer = match at {
            Some(i) => self.slots[i].1,
            None => (0..layers)
                .find(|l| self.slots.iter().all(|s| s.1 != *l))
                .ok_or_else(|| {
                    RenderError::InvalidInput(format!(
                        "at most {layers} trees carry a trunk carving at once"
                    ))
                })?,
        };
        if grown {
            (self.texture, self.view) = map(gpu, CARVING_SIDE, layers, MIPS);
            self.caster = Self::caster_group(gpu, &self.view, &self.table);
        }
        upload(gpu, &self.texture, layer, rgba);
        let axis = window_axis(trunk, &carving);
        match at {
            Some(i) => (self.slots[i].2, self.slots[i].3) = (carving, axis),
            None => self.slots.push((owner, layer, carving, axis)),
        }
        self.write_table(gpu);
        Ok(grown)
    }

    /// The bytes the carvings hold on the GPU: none while dormant, else
    /// every layer's full mip chain and the table.
    pub(crate) fn bytes(&self) -> u64 {
        if self.texture.width() != CARVING_SIDE {
            return 0;
        }
        let layer: u64 = (0..MIPS)
            .map(|m| 4 * u64::from(CARVING_SIDE >> m).pow(2))
            .sum();
        layer * u64::from(self.texture.depth_or_array_layers())
            + std::mem::size_of::<Table>() as u64
    }

    /// Moves tree `owner`'s carving onto the axis of a trunk it now stands
    /// on (a regrown tree on stage); a tree with none is left as it is.
    pub(crate) fn recentre(&mut self, gpu: &Gpu, owner: u32, trunk: &[[f32; 3]]) {
        let Some(slot) = self.slots.iter_mut().find(|s| s.0 == owner) else {
            return;
        };
        slot.3 = window_axis(trunk, &slot.2);
        self.write_table(gpu);
    }

    /// Tree `owner`'s axis at its window's foot and top, as the table holds it.
    #[cfg(test)]
    pub(crate) fn axis_of(&self, owner: u32) -> Option<[f32; 4]> {
        self.slots.iter().find(|s| s.0 == owner).map(|s| s.3)
    }

    /// Lets tree `owner`'s carving go; a tree with none is left as it is.
    pub(crate) fn clear(&mut self, gpu: &Gpu, owner: u32) {
        let before = self.slots.len();
        self.slots.retain(|s| s.0 != owner);
        if self.slots.len() != before {
            self.write_table(gpu);
        }
    }

    /// Lets every carving go, the map back to one texel. Returns whether
    /// the map was made again.
    pub(crate) fn clear_all(&mut self, gpu: &Gpu) -> bool {
        self.slots.clear();
        self.write_table(gpu);
        if self.texture.width() == 1 {
            return false;
        }
        (self.texture, self.view) = map(gpu, 1, 1, 1);
        self.caster = Self::caster_group(gpu, &self.view, &self.table);
        true
    }

    fn write_table(&self, gpu: &Gpu) {
        let mut table = Table {
            count: [self.slots.len() as u32, 0, 0, 0],
            slots: [Slot {
                owner: [NONE; 4],
                ..Slot::default()
            }; MAX_CARVINGS],
        };
        for (slot, &(owner, layer, c, axis)) in table.slots.iter_mut().zip(&self.slots) {
            *slot = Slot {
                window: [c.y_min, c.y_max, c.yaw_center, c.half_angle],
                style: [c.relief_strength, c.burn_strength, 0.0, 0.0],
                axis,
                owner: [owner, layer, 0, 0],
            };
        }
        gpu.queue
            .write_buffer(&self.table, 0, bytemuck::bytes_of(&table));
    }

    pub(crate) fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 2] {
        [
            wgpu::BindGroupLayoutEntry {
                binding: 10,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 11,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ]
    }

    pub(crate) fn entries(&self) -> [wgpu::BindGroupEntry<'_>; 2] {
        Self::bindings(&self.view, &self.table)
    }

    fn bindings<'a>(
        view: &'a wgpu::TextureView,
        table: &'a wgpu::Buffer,
    ) -> [wgpu::BindGroupEntry<'a>; 2] {
        [
            wgpu::BindGroupEntry {
                binding: 10,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 11,
                resource: table.as_entire_binding(),
            },
        ]
    }
}

impl crate::Renderer {
    /// Carves `rgba` (`CARVING_SIDE`² RGBA8: relief, burn, mask) into the
    /// trunk of the tree on stage, and of every tree submitted after it until
    /// it is cleared. A map of another size or a window out of bounds is
    /// refused by name and the bark is left as it was.
    pub fn set_trunk_carving(&mut self, rgba: &[u8], carving: TrunkCarving) -> Result<()> {
        let trunk = self.trunk_line();
        if self
            .atlas
            .carvings
            .set(&self.gpu, 0, rgba, carving, &trunk, 1)?
        {
            self.shadow.rebind(&self.gpu, &self.atlas);
        }
        self.sun.forget();
        Ok(())
    }

    /// Lets the carving go; the bark draws as it did before it was set.
    pub fn clear_trunk_carving(&mut self) {
        self.atlas.carvings.clear(&self.gpu, 0);
        self.sun.forget();
    }

    /// The trunk's axis point and radius nearest `height` above the foot, in
    /// the tree's own metres, or `None` before a tree is up: where a page
    /// aims its camera at a carving and how wide the bole is there.
    pub fn trunk_at(&self, height: f64) -> Option<([f64; 3], f64)> {
        self.trunk_point(height)
    }

    /// The trunk on stage as its axis points.
    pub(crate) fn trunk_line(&self) -> Vec<[f32; 3]> {
        self.trunk.iter().map(|p| [p[0], p[1], p[2]]).collect()
    }

    fn trunk_point(&self, height: f64) -> Option<([f64; 3], f64)> {
        self.trunk
            .iter()
            .min_by(|a, b| {
                (f64::from(a[1]) - height)
                    .abs()
                    .total_cmp(&(f64::from(b[1]) - height).abs())
            })
            .map(|p| ([p[0], p[1], p[2]].map(f64::from), f64::from(p[3])))
    }
}

/// The trunk's axis `[x, z]` at the carving window's foot, then its top:
/// the shader follows the line between, so a steep lean keeps the face on
/// the bark from chin to brow.
pub(crate) fn window_axis(trunk: &[[f32; 3]], carving: &TrunkCarving) -> [f32; 4] {
    let [x0, z0] = axis_at(trunk, carving.y_min);
    let [x1, z1] = axis_at(trunk, carving.y_max);
    [x0, z0, x1, z1]
}

/// The trunk's axis point at height `y` as `[x, z]`, between the two
/// points that span it; the foot's vertical with no trunk.
pub(crate) fn axis_at(trunk: &[[f32; 3]], y: f32) -> [f32; 2] {
    let below = trunk
        .iter()
        .filter(|p| p[1] <= y)
        .max_by(|a, b| a[1].total_cmp(&b[1]));
    let above = trunk
        .iter()
        .filter(|p| p[1] > y)
        .min_by(|a, b| a[1].total_cmp(&b[1]));
    match (below, above) {
        (Some(a), Some(b)) => {
            let t = (y - a[1]) / (b[1] - a[1]);
            [a[0] + t * (b[0] - a[0]), a[2] + t * (b[2] - a[2])]
        }
        (Some(p), None) | (None, Some(p)) => [p[0], p[2]],
        (None, None) => [0.0, 0.0],
    }
}

/// Each trunk point as `[x, y, z, radius]`, kept with the tree on stage for
/// `Renderer::trunk_at`.
pub(crate) fn trunk_profile(curve: &telperion_core::surface::Curve) -> Vec<[f32; 4]> {
    curve
        .runs
        .iter()
        .filter(|run| run.trunk)
        .flat_map(|run| &curve.points[run.first as usize..(run.first + run.count) as usize])
        .map(|p| [p.centre.x, p.centre.y, p.centre.z, p.radius].map(|v| v as f32))
        .collect()
}

fn map(gpu: &Gpu, side: u32, layers: u32, mips: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("trunk carving maps"),
        size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: layers,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    (texture, view)
}

/// Writes `rgba` and its box-filtered mips into one layer.
fn upload(gpu: &Gpu, texture: &wgpu::Texture, layer: u32, rgba: &[u8]) {
    let mut level = rgba.to_vec();
    let mut side = CARVING_SIDE;
    for mip in 0..MIPS {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: mip,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &level,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(side * 4),
                rows_per_image: Some(side),
            },
            wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
        );
        if side > 1 {
            level = halve(&level, side as usize);
            side /= 2;
        }
    }
}

/// One mip down: each texel the mean of the four above it.
pub(crate) fn halve(rgba: &[u8], side: usize) -> Vec<u8> {
    let half = side / 2;
    let mut out = vec![0u8; half * half * 4];
    for y in 0..half {
        for x in 0..half {
            for c in 0..4 {
                let at = |dx: usize, dy: usize| {
                    u32::from(rgba[((2 * y + dy) * side + 2 * x + dx) * 4 + c])
                };
                let sum = at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1);
                out[(y * half + x) * 4 + c] = ((sum + 2) / 4) as u8;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> TrunkCarving {
        TrunkCarving {
            y_min: 0.8,
            y_max: 1.6,
            yaw_center: 0.0,
            half_angle: 0.9,
            relief_strength: 0.8,
            burn_strength: 0.4,
        }
    }

    #[test]
    fn a_window_outside_its_bounds_is_refused_by_name() {
        assert!(window().checked().is_ok());
        for bad in [
            TrunkCarving {
                y_max: 0.5,
                ..window()
            },
            TrunkCarving {
                y_min: -0.1,
                ..window()
            },
            TrunkCarving {
                half_angle: 4.0,
                ..window()
            },
            TrunkCarving {
                relief_strength: 1.5,
                ..window()
            },
            TrunkCarving {
                burn_strength: f32::NAN,
                ..window()
            },
        ] {
            let error = bad.checked().unwrap_err().to_string();
            assert!(error.contains("trunk carving"), "{error}");
        }
    }

    #[test]
    fn a_mip_is_the_mean_of_its_four_texels() {
        let rgba = [
            0u8, 10, 20, 255, 4, 10, 20, 255, 8, 10, 20, 255, 12, 10, 20, 255,
        ];
        assert_eq!(halve(&rgba, 2), vec![6, 10, 20, 255]);
    }

    #[test]
    fn the_table_matches_its_wgsl_size() {
        // count (16) + 16 slots of four vec4s (64 each).
        assert_eq!(size_of::<Table>(), 16 + 16 * 64);
    }
}
