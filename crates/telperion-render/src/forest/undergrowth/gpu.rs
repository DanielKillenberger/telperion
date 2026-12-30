//! The undergrowth on the device: each kind's uniform, the plants tessellated from their curves for every view
//! (`curve_arena/floor.rs`), and the layers still drawn as one shared mesh.
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use super::{
    beds::{self, Bed, Sight},
    blades::{self, Kind},
    fern,
    mesh::{self, GrowthMesh},
    pipelines::{UndergrowthPipelines, STRIDE},
    UndergrowthData,
};
use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    forest::{
        curve_arena::{CurvePointGpu, FloorJobs, ForestCurveArena},
        reflection::WATER_PLANE,
        ForestStats,
    },
};

/// The kinds, in the order of `UndergrowthData::layers`.
const TUFTS: usize = 0;
const FRONDS: usize = 1;
const REEDS: usize = 2;
const STONES: usize = 3;
const NAMES: [&str; 4] = [
    "undergrowth tufts",
    "undergrowth fronds",
    "undergrowth reeds",
    "undergrowth stones",
];

/// What one kind is drawn as (`64` bytes): `fade` = `(fade_start_m,
/// fade_end_m, translucency, kind)`, `root` = root colour and sway, `tip` =
/// tip colour and the water's height, `accent` = the tips' warm colour
/// (a stone's moss).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
struct KindUniform {
    fade: [f32; 4],
    root: [f32; 4],
    tip: [f32; 4],
    accent: [f32; 4],
}

/// The four kinds' looks in linear albedo: damp dark-green roots rising to
/// sunlit green with straw tips; cool fern green; rush green to ochre;
/// cool and warm granite under emerald moss.
fn kinds() -> [KindUniform; 4] {
    let water = WATER_PLANE as f32;
    let kind =
        |fade: [f32; 3], id: f32, root: [f32; 4], tip: [f32; 3], accent: [f32; 3]| KindUniform {
            fade: [fade[0], fade[1], fade[2], id],
            root,
            tip: [tip[0], tip[1], tip[2], water],
            accent: [accent[0], accent[1], accent[2], 0.0],
        };
    [
        kind(
            [58.0, 96.0, 0.9],
            0.0,
            [0.040, 0.062, 0.020, 0.55],
            [0.118, 0.172, 0.050],
            [0.255, 0.205, 0.090],
        ),
        kind(
            [54.0, 90.0, 1.1],
            1.0,
            [0.026, 0.058, 0.022, 0.22],
            [0.072, 0.138, 0.046],
            [0.135, 0.150, 0.052],
        ),
        kind(
            [72.0, 118.0, 0.7],
            2.0,
            [0.038, 0.066, 0.030, 0.75],
            [0.150, 0.148, 0.060],
            [0.290, 0.225, 0.100],
        ),
        kind(
            [1.0e5, 1.0e5, 0.0],
            3.0,
            [0.150, 0.152, 0.158, 0.0],
            [0.205, 0.182, 0.150],
            [0.052, 0.085, 0.030],
        ),
    ]
}

/// One layer drawn as a shared mesh: its instances, bed by bed, up to `far`
/// metres away.
struct Layer {
    vertices: Owned,
    indices: Owned,
    index_count: u32,
    group: wgpu::BindGroup,
    instances: Option<(Owned, u32)>,
    beds: Vec<Bed>,
    far: f32,
}

/// One kind drawn from its curves: the plants in the arena's page of the same
/// place, from row `first` on.
struct Blades {
    kind: Kind,
    first: u32,
    sway: f32,
    /// The largest plant's scale.
    most: f32,
    beds: Vec<Bed>,
    group: wgpu::BindGroup,
}

/// Every layer uploaded, ready to draw.
pub(crate) struct UndergrowthGpu {
    blades: Vec<Blades>,
    stones: Layer,
    kinds: Vec<Owned>,
}

/// How many instances a layer of this length draws, by name when its
/// buffer would pass the device's largest.
fn fit(limits: &wgpu::Limits, name: &'static str, count: usize) -> Result<u32> {
    let bytes = (count as u64).checked_mul(STRIDE).unwrap_or(u64::MAX);
    let limit = limits.max_buffer_size.min(u64::from(u32::MAX) * STRIDE);
    if bytes > limit {
        return Err(RenderError::Oversize {
            buffer: name,
            bytes,
            limit,
        });
    }
    Ok(count as u32)
}

impl UndergrowthGpu {
    /// The layers, and the rows of each kind that is drawn from its curves for
    /// the arena to hold (`ForestCurveArena::set_floor`).
    pub(crate) fn upload(
        gpu: &Gpu,
        pipelines: &UndergrowthPipelines,
        data: &UndergrowthData,
    ) -> Result<(Self, Vec<Vec<CurvePointGpu>>)> {
        let limits = gpu.device.limits();
        let init = |label: &str, contents: &[u8], usage| {
            let desc = wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            };
            Owned::new(gpu, gpu.device.create_buffer_init(&desc))
        };
        let looks = kinds();
        let uniforms: Vec<Owned> = (looks.iter())
            .map(|look| {
                let bytes = bytemuck::bytes_of(look);
                init("undergrowth kind", bytes, wgpu::BufferUsages::UNIFORM)
            })
            .collect();
        let group = |i: usize| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("undergrowth kind"),
                layout: &pipelines.kind_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms[i].as_entire_binding(),
                }],
            })
        };
        let layer = |i: usize, shape: &GrowthMesh| -> Result<Layer> {
            let count = fit(&limits, NAMES[i], data.layers()[i].len())?;
            let (placed, beds) = beds::lay(data.layers()[i], shape.reach());
            let bytes = bytemuck::cast_slice(&placed);
            Ok(Layer {
                vertices: init(
                    "undergrowth mesh",
                    bytemuck::cast_slice(&shape.vertices),
                    wgpu::BufferUsages::VERTEX,
                ),
                indices: init(
                    "undergrowth mesh indices",
                    bytemuck::cast_slice(&shape.indices),
                    wgpu::BufferUsages::INDEX,
                ),
                index_count: shape.indices.len() as u32,
                group: group(i),
                instances: (count > 0)
                    .then(|| (init(NAMES[i], bytes, wgpu::BufferUsages::VERTEX), count)),
                beds,
                far: looks[i].fade[1],
            })
        };
        let (fern, leaflets) = fern::fern();
        let mut blades = Vec::new();
        let mut pages = Vec::new();
        let shapes = [
            (TUFTS, blades::tuft(), [0.0; 2]),
            (FRONDS, fern, leaflets),
            (REEDS, blades::reed(), [0.0; 2]),
        ];
        for (i, shape, leaflets) in shapes {
            let [near, far, ..] = looks[i].fade;
            let kind = Kind {
                blades: shape,
                leaflets,
                fade: [near, far],
                mirrored: i == REEDS,
            };
            let (placed, beds) = beds::lay(data.layers()[i], kind.reach());
            let (rows, first) = kind.rows(&placed);
            pages.push(rows);
            blades.push(Blades {
                kind,
                first,
                sway: looks[i].root[3],
                most: placed.iter().map(|p| p.pos_scale[3]).fold(0.0, f32::max),
                beds,
                group: group(i),
            });
        }
        let growth = Self {
            blades,
            stones: layer(STONES, &mesh::stone())?,
            kinds: uniforms,
        };
        Ok((growth, pages))
    }

    /// Bytes the undergrowth holds on the device beside its curves.
    pub(crate) fn bytes(&self) -> u64 {
        let stones = &self.stones;
        let instances = stones.instances.as_ref().map_or(0, |(b, _)| b.size());
        let kinds = self.kinds.iter().map(|kind| kind.size()).sum::<u64>();
        stones.vertices.size() + stones.indices.size() + instances + kinds
    }

    /// What each kind of blade draws in this wind: the beds `eye` or, where it
    /// is mirrored, the creek's eye holds. A metre at one spans `pixels`.
    pub(crate) fn jobs(
        &self,
        eye: Sight,
        creek: Option<Sight>,
        pixels: f32,
        wind: f32,
    ) -> Vec<FloorJobs> {
        let sights: Vec<Sight> = [eye].into_iter().chain(creek).collect();
        let jobs = self.blades.iter().map(|blades| {
            let kind = &blades.kind;
            let creek = kind.mirrored && sights.len() > 1;
            let sights = &sights[..if creek { 2 } else { 1 }];
            let runs = beds::runs(sights, &blades.beds, kind.fade[1], |away| {
                kind.steps(away, blades.most, pixels)
            });
            kind.jobs(blades.first, &runs, wind * blades.sway, creek)
        });
        jobs.collect()
    }

    fn draw_layer(
        layer: &Layer,
        sight: &Sight,
        pass: &mut wgpu::RenderPass<'_>,
        stats: &mut ForestStats,
    ) {
        let Some((instances, _)) = layer.instances.as_ref() else {
            return;
        };
        pass.set_bind_group(1, &layer.group, &[]);
        pass.set_vertex_buffer(0, layer.vertices.slice(..));
        pass.set_vertex_buffer(1, instances.slice(..));
        pass.set_index_buffer(layer.indices.slice(..), wgpu::IndexFormat::Uint32);
        for (run, ()) in beds::runs(std::slice::from_ref(sight), &layer.beds, layer.far, |_| ()) {
            stats.draw_calls += 1;
            let triangles = (layer.index_count / 3).saturating_mul(run.len() as u32);
            stats.triangles = stats.triangles.saturating_add(triangles);
            pass.draw_indexed(0..layer.index_count, 0, run);
        }
    }

    /// Draws the kinds `wanted` as the arena holds their curves now, and how
    /// many triangles that was when last heard.
    fn draw_blades(
        &self,
        wanted: impl Fn(&Kind) -> bool,
        curves: &ForestCurveArena,
        pass: &mut wgpu::RenderPass<'_>,
        stats: &mut ForestStats,
    ) -> u32 {
        let mut drawn = 0u32;
        for (i, blades) in self.blades.iter().enumerate() {
            let Some((vertices, indices, args, triangles)) =
                curves.floor_target(i).filter(|_| wanted(&blades.kind))
            else {
                continue;
            };
            pass.set_bind_group(1, &blades.group, &[]);
            pass.set_vertex_buffer(0, vertices.slice(..));
            pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed_indirect(args, 0);
            stats.draw_calls += 1;
            stats.triangles = stats.triangles.saturating_add(triangles);
            drawn = drawn.saturating_add(triangles);
        }
        drawn
    }

    /// Draws every layer in `sight` lit into the frame, plants then stones, under the
    /// scene's group and the forest's two shadow cascades; how many triangles
    /// of it are the curves'.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &self,
        pipelines: &UndergrowthPipelines,
        curves: &ForestCurveArena,
        pass: &mut wgpu::RenderPass<'_>,
        scene: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        sight: &Sight,
        stats: &mut ForestStats,
    ) -> u32 {
        pass.set_bind_group(0, scene, &[]);
        pass.set_bind_group(2, shadow, &[]);
        pass.set_pipeline(&pipelines.blade);
        let drawn = self.draw_blades(|_| true, curves, pass, stats);
        pass.set_pipeline(&pipelines.stone);
        Self::draw_layer(&self.stones, sight, pass, stats);
        drawn
    }

    /// Draws the reeds and stones above the water into the creek's mirror; how
    /// many triangles of it are the curves'.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_mirror(
        &self,
        pipelines: &UndergrowthPipelines,
        curves: &ForestCurveArena,
        pass: &mut wgpu::RenderPass<'_>,
        scene: &wgpu::BindGroup,
        shadow: &wgpu::BindGroup,
        sight: &Sight,
        stats: &mut ForestStats,
    ) -> u32 {
        pass.set_bind_group(0, scene, &[]);
        pass.set_bind_group(2, shadow, &[]);
        pass.set_pipeline(&pipelines.blade_mirror);
        let drawn = self.draw_blades(|kind| kind.mirrored, curves, pass, stats);
        pass.set_pipeline(&pipelines.stone_mirror);
        Self::draw_layer(&self.stones, sight, pass, stats);
        drawn
    }

    /// How many triangles the creek's mirror took of the curves, as last heard.
    pub(crate) fn mirrored_triangles(&self, curves: &ForestCurveArena) -> u32 {
        let mirrored = self
            .blades
            .iter()
            .enumerate()
            .filter(|(_, blades)| blades.kind.mirrored);
        mirrored
            .filter_map(|(i, _)| Some(curves.floor_target(i)?.3))
            .sum()
    }

    /// Whether the floor carries any shadow-casting stones.
    pub(crate) fn has_stones(&self) -> bool {
        self.stones.instances.is_some()
    }

    /// Draws the stones depth-only into a shadow map under this light.
    pub(crate) fn draw_caster(
        &self,
        pipelines: &UndergrowthPipelines,
        pass: &mut wgpu::RenderPass<'_>,
        light: &wgpu::BindGroup,
    ) {
        let layer = &self.stones;
        let Some((instances, count)) = layer.instances.as_ref() else {
            return;
        };
        pass.set_pipeline(&pipelines.stone_caster);
        pass.set_bind_group(0, light, &[]);
        pass.set_vertex_buffer(0, layer.vertices.slice(..));
        pass.set_vertex_buffer(1, instances.slice(..));
        pass.set_index_buffer(layer.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..layer.index_count, 0, 0..*count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_layer_past_the_device_is_refused_by_name_with_its_bytes() {
        let limits = wgpu::Limits {
            max_buffer_size: 3_200,
            ..wgpu::Limits::default()
        };
        assert_eq!(fit(&limits, NAMES[0], 100).unwrap(), 100);
        let refused = fit(&limits, NAMES[3], 101).unwrap_err().to_string();
        assert!(refused.contains("undergrowth stones"), "{refused}");
        assert!(refused.contains("3232"), "{refused}");
        assert_eq!(size_of::<KindUniform>(), 64);
        let looks = kinds();
        assert!(looks[..STONES].iter().all(|k| k.fade[0] < k.fade[1]));
        assert!(looks.iter().all(|k| k.tip[3] == WATER_PLANE as f32));
    }
}
