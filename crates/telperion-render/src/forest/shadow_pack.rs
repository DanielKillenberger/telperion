//! Both orthographic cascades sample the same leaves of a crown.
//! Only the texel footprint and the near map's caster volume differ.
use std::collections::BTreeMap;
use telperion_core::surface::Bounds;

use crate::{
    buffer::Owned,
    device::{Gpu, Result},
    forest::{
        arena::{FoliageArena, FoliageSpan, WoodArena, DETAIL_PAGE_FLAG},
        batch::{coprime_golden_step, ForestBatch, ForestLightUniform, PackFoliageJob, WoodDraws},
        csm::{intersects_near_frustum, NearViews},
        gpu_table::ForestGpuTable,
        hero_pool::HeroPool,
        pack_cache::FoliageBatchSlot,
        tree::{ForestBlossom, ForestTree, Part},
    },
    scene::SceneRow,
    shadow::Light,
    Camera,
};

/// Smoothly saturate the number of independent samples at one per 2x2
/// footprint on the crown. Keep enough samples for the 16x expansion limit.
/// Fractional counts become fractional *area* on the last leaf, so crossing a
/// whole number leaves every earlier caster in place at the same scale.
fn sample_count(resident: u32, total: u32, crown: Bounds, footprint: f64, stride: f64) -> f32 {
    let d = crown.max - crown.min;
    let area = (d.x * d.y + d.x * d.z + d.y * d.z) / 3.0;
    let n = f64::from(resident);
    let overlap = 4.0 * footprint * footprint * n / area.max(1e-9);
    let floor = (f64::from(total) / (16.0 * 16.0)).max(1.0).min(n);
    (n / (stride.max(1.0) + overlap)).clamp(floor, n) as f32
}

pub(super) struct ShadowFootprint<'a> {
    pub camera: &'a Camera,
    pub planes: [[f32; 4]; 6],
    pub ppm: f64,
    pub stable: bool,
    pub world_texel: f64,
    pub near_texel: Option<f64>,
    pub stride: f64,
}

impl ShadowFootprint<'_> {
    pub(super) fn metadata(&self, tree: &ForestTree) -> [f32; 4] {
        let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
        // The curve arena stops emitting a tree once its bounding sphere
        // leaves the camera. Ease out its overlay and limb wind while that
        // sphere crosses the edge. Off-screen trunks and leaves still cast.
        let edge = if tree.detail_blend > 0.0 || tree.wind_blend() > 0.0 {
            let radius = 0.5 * (tree.world_bounds.max - tree.world_bounds.min).length();
            let margin = self
                .planes
                .iter()
                .map(|p| {
                    f64::from(p[0]) * centre.x
                        + f64::from(p[1]) * centre.y
                        + f64::from(p[2]) * centre.z
                        + f64::from(p[3])
                })
                .fold(0.0, f64::min);
            let t = (1.0 + margin / radius.max(1e-6)).clamp(0.0, 1.0) as f32;
            t * t * (3.0 - 2.0 * t)
        } else {
            0.0
        };
        let Some(span) = &tree.foliage else {
            return [edge, 0.0, 0.0, 0.0];
        };
        let [wide, near] = self.casters(tree, span);
        [edge, span.resident_count as f32, wide, near]
    }

    /// How many of the leaves or groups in `span`, a crown of `tree`, the wide
    /// and the near map draw.
    pub(super) fn casters(&self, tree: &ForestTree, span: &FoliageSpan) -> [f32; 2] {
        let centre = (tree.world_bounds.min + tree.world_bounds.max) * 0.5;
        let crown = tree.crown.unwrap_or(tree.local_bounds);
        // Euclidean distance stays continuous on a pan, including behind the eye.
        let pixel = (centre - self.camera.position).length() / self.ppm;
        let count = |width| {
            sample_count(
                span.resident_count,
                span.total_count,
                crown,
                width,
                self.stride,
            )
        };
        let world = if self.near_texel.is_some() {
            self.world_texel
        } else {
            self.world_texel.max(pixel)
        };
        [
            count(world),
            self.near_texel.map_or(0.0, |texel| {
                count(if self.stable { texel } else { texel.max(pixel) })
            }),
        ]
    }
}

/// The shadow light's `caster.y`: the wind's strength in a pass that
/// follows wind, `-1` in a calm pass that follows a contact's push, where
/// only the trees carrying limbs move, and `0` in a still pass (the wide
/// cascade's always), which moves nothing.
fn caster_motion(wind: Option<(u64, f32, f64, f64, f64)>) -> f32 {
    match wind {
        Some((.., strength, _)) if strength > 0.0 => strength as f32,
        Some(_) => -1.0,
        None => 0.0,
    }
}

#[derive(PartialEq)]
struct ShadowKey {
    fruit: Vec<usize>,
    revision: u64,
    light: Light,
    wind: Option<(u64, f32, f64, f64, f64)>,
    // Full fractional count and independent curve/wind glides affect depth.
    casters: Vec<(usize, f32, f32, f32, [f32; 2])>,
    blossoms: Vec<BlossomCaster>,
}

/// The petals or the fruit of a tree, and how many of them a map draws.
#[derive(Clone, Copy, PartialEq)]
struct BlossomCaster {
    row: u32,
    span: FoliageSpan,
    count: f32,
}

impl BlossomCaster {
    /// The fruit of a near tree casts its own shadow (`fruit`).
    fn all<'a>(
        (i, tree): (usize, &'a ForestTree),
        table: &'a ForestGpuTable,
        fruit: &[usize],
        near: bool,
    ) -> impl Iterator<Item = Self> + 'a {
        let own = fruit.contains(&i);
        let casts = move |b: &&ForestBlossom| b.part == Part::Petals || !own;
        tree.blossoms.iter().filter(casts).map(move |b| Self {
            row: table.blossom_id(b.row),
            span: b.span,
            count: table.blossom_casters(b.row)[usize::from(near)],
        })
    }
}

#[derive(PartialEq)]
struct PackKey {
    revision: u64,
    detail_revision: u64,
    // Repack only when the sample count or participating pages change.
    counts: Vec<(usize, u32, [bool; 2])>,
    blossoms: Vec<(u32, u32)>,
}

#[derive(Default)]
pub(super) struct ShadowState {
    key: Option<ShadowKey>,
    walking: Option<(Camera, (u32, u32))>,
    reused: bool,
    pub(super) wood_packs: Vec<WoodDraws>,
    pub(super) foliage_packs: BTreeMap<(u32, u32), FoliageBatchSlot>,
    pub(super) bucket_lights: Vec<(Owned, wgpu::BindGroup)>,
    pub(super) detail_bucket_lights: Vec<(Owned, wgpu::BindGroup)>,
    pub(super) detail_light: Option<(Owned, wgpu::BindGroup)>,
    pack_key: Option<PackKey>,
    pub(super) dirty: bool,
}

impl ShadowState {
    pub(super) fn new() -> Self {
        Self::default()
    }
    pub(super) fn clear(&mut self) {
        *self = Self::new();
    }
    pub(super) fn invalidate(&mut self) {
        self.key = None;
        self.pack_key = None;
    }
    pub(super) fn mark_dormant(&mut self) {
        self.key = None;
        self.reused = true;
        self.dirty = false;
    }
    /// Carry the fitted light with its map for at most one short step.
    /// A turn, pause, interaction or changed scene starts a fresh pair.
    pub(super) fn walking_light(
        &mut self,
        view: Option<(Camera, (u32, u32))>,
        light: Option<Light>,
        revision: u64,
        time: f32,
        row: &SceneRow,
    ) -> Option<Light> {
        let prior = self.walking.take();
        let (camera, size) = view?;
        let next = light?;
        self.walking = view;
        let (old, previous_size) = prior?;
        let key = self.key.as_ref()?;
        let (_, then, direction, strength, gust) = key.wind?;
        let step = (camera.position - old.position).length();
        if revision != key.revision
            || next.direction != key.light.direction
            || (direction, strength, gust) != (row.wind_direction, row.wind_strength, row.wind_gust)
            || time <= then
            || time - then > 0.035
            || size != previous_size
            || camera.field_of_view != old.field_of_view
            || camera.near != old.near
            || camera.far != old.far
            || step == 0.
            || step > 0.05
            || camera.turned_from(&old) > 0.01
        {
            return None;
        }
        self.walking = None;
        self.reused = true;
        Some(key.light)
    }
    pub(super) fn cached(&self) -> bool {
        self.reused
    }
    pub(super) fn wood_bytes(&self) -> u64 {
        self.wood_packs.iter().map(WoodDraws::bytes).sum::<u64>()
            + self.detail_light.as_ref().map_or(0, |(b, _)| b.size())
    }

    pub(super) fn foliage_bytes(&self) -> u64 {
        let packs: u64 = self.foliage_packs.values().map(|s| s.pack.bytes()).sum();
        let lights: u64 = self
            .bucket_lights
            .iter()
            .chain(self.detail_bucket_lights.iter())
            .map(|(b, _)| b.size())
            .sum();
        packs + lights
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn plan(
        &mut self,
        trees: &[ForestTree],
        table: &ForestGpuTable,
        fruit: &[usize],
        revision: u64,
        wind_revision: u64,
        wind_time: f32,
        row: &SceneRow,
        contact_posed: bool,
        grid_pulsing: bool,
        light: Light,
        base_only: bool,
        near: Option<&NearViews>,
    ) -> bool {
        // The wide cascade stays still and cached under steady ambient wind
        // (its ~20 cm texels hide gentle sway while near cascade animates
        // close shadows); only an explicit gust pulse (`grid_pulsing`) animates
        // wide casters. Tight/near passes follow wind, pulses and contact pushes.
        let wind = (grid_pulsing || (!base_only && (row.wind_strength > 0.0 || contact_posed)))
            .then_some((
                wind_revision,
                wind_time,
                row.wind_direction,
                row.wind_strength,
                row.wind_gust,
            ));
        let reached = |tree: &ForestTree| {
            near.is_none_or(|views| {
                intersects_near_frustum(tree.world_bounds, &light)
                    && (base_only || views.meets_shadow(tree.world_bounds, &light))
            })
        };
        let blossoms = trees.iter().enumerate().filter(|(_, tree)| reached(tree));
        let blossoms = blossoms.flat_map(|of| BlossomCaster::all(of, table, fruit, near.is_some()));
        let blossoms = blossoms.collect();
        let casters = trees
            .iter()
            .zip(table.trees())
            .enumerate()
            .filter(|(_, (tree, _))| reached(tree))
            .map(|(i, (tree, r))| {
                (
                    i,
                    r.shadow_meta[if near.is_some() { 3 } else { 2 }],
                    if base_only {
                        0.0
                    } else {
                        tree.detail_blend * r.shadow_meta[0]
                    },
                    if wind.is_none() {
                        0.
                    } else if r.wind_meta[2] > 0. {
                        r.wind_meta[2] * r.shadow_meta[0]
                    } else {
                        r.wind_meta[2]
                    },
                    // The cached map holds every tree's base crown, whole: a near
                    // tree trading it for its detail page changes nothing here.
                    if base_only {
                        [1.0, 0.0]
                    } else {
                        [r.base_min_scale[3], r.base_ext_scale[3]]
                    },
                )
            })
            .collect();
        let key = ShadowKey {
            fruit: fruit.to_vec(),
            revision,
            light,
            wind,
            casters,
            blossoms,
        };
        // A lateral pan can change projected area by a fraction of a
        // single leaf. Compare against the last rendered map (never the
        // previous request) so sub-leaf motion cannot accumulate drift.
        self.reused = self.key.as_ref().is_some_and(|old| {
            old.fruit == key.fruit
                && old.revision == key.revision
                && old.light == key.light
                && old.wind == key.wind
                && old.casters.len() == key.casters.len()
                && old.blossoms.len() == key.blossoms.len()
                && old.blossoms.iter().zip(&key.blossoms).all(|(a, b)| {
                    a.row == b.row && a.span == b.span && (a.count - b.count).abs() < 0.25
                })
                && old.casters.iter().zip(&key.casters).all(|(a, b)| {
                    a.0 == b.0 && (a.1 - b.1).abs() < 0.25 && a.2 == b.2 && a.3 == b.3 && a.4 == b.4
                })
        });
        if !self.reused {
            self.key = Some(key);
        }
        !self.reused
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_packs(
        &mut self,
        gpu: &Gpu,
        batch: &ForestBatch,
        wood_arena: &WoodArena,
        foliage_arena: &FoliageArena,
        trees: &[ForestTree],
        hero_pool: &HeroPool,
        wood_light: &Owned,
        base_only: bool,
        near: bool,
    ) -> Result<()> {
        let plan = self.key.as_ref().expect("shadow plan before packs");
        let motion = caster_motion(plan.wind);
        // A negative map uses the whole base crown. The near map
        // keeps its own finer caster count even with the base crown.
        let map = match (near, base_only) {
            (true, true) => -2.,
            (true, false) => 1.,
            (false, true) => -1.,
            (false, false) => 0.,
        };
        let uniform = ForestLightUniform {
            matrix: plan.light.view_projection,
            caster: [0.0, motion, 0.0, 0.0],
            centre: [0.0; 4],
        };
        ForestBatch::write_shadow_light(gpu, wood_light, &uniform);
        if !base_only
            && plan
                .casters
                .iter()
                .any(|&(_, _, detail, _, _)| detail > 0.0)
        {
            let (buf, _) = self.detail_light.get_or_insert_with(|| {
                batch.create_shadow_light_buffer(gpu, "forest curve shadow light")
            });
            ForestBatch::write_shadow_light(
                gpu,
                buf,
                &ForestLightUniform {
                    caster: [plan.light.texel_size as f32, motion, 0.0, 0.0],
                    ..uniform
                },
            );
        } else {
            self.detail_light = None;
        }

        for (b, bucket) in foliage_arena.buckets().iter().enumerate() {
            for (detail, lights) in [
                (false, &mut self.bucket_lights),
                (true, &mut self.detail_bucket_lights),
            ] {
                if b == lights.len() {
                    lights
                        .push(batch.create_shadow_light_buffer(gpu, "forest shadow bucket light"));
                }
                ForestBatch::write_shadow_light(
                    gpu,
                    &lights[b].0,
                    &ForestLightUniform {
                        matrix: plan.light.view_projection,
                        caster: [map, motion, 16.0, detail as u8 as f32],
                        centre: bucket.caster_shape,
                    },
                );
            }
        }
        // Keep the same caster seats when a blast starts in calm. Switching
        // between independently quantized pages would move distant shadows.

        let key = PackKey {
            revision: plan.revision,
            detail_revision: if base_only {
                0
            } else {
                hero_pool.detail_revision()
            },
            counts: plan
                .casters
                .iter()
                .map(|&(i, count, _, _, scales)| (i, count.ceil() as u32, scales.map(|s| s > 0.)))
                .collect(),
            blossoms: plan
                .blossoms
                .iter()
                .map(|b| (b.row, b.count.ceil() as u32))
                .collect(),
        };
        if self.pack_key.as_ref() == Some(&key) {
            self.dirty = false;
            return Ok(());
        }

        WoodDraws::prepare(
            &mut self.wood_packs,
            gpu,
            wood_arena.pages().len(),
            key.counts.iter().filter_map(|&(i, _, _)| trees[i].wood_far),
        )?;
        let mut fol_jobs: BTreeMap<(u32, u32), (Vec<PackFoliageJob>, u32)> = BTreeMap::new();

        let mut add = |span: &FoliageSpan, page, tree_id, count| {
            let (jobs, offset) = fol_jobs.entry((span.bucket, page)).or_default();
            jobs.push(PackFoliageJob {
                placement_base: span.first_placement,
                out_offset: *offset,
                count,
                tree_id,
                stride: 1,
                resident_count: span.resident_count,
                perm_step: coprime_golden_step(span.resident_count),
                _pad2: 0,
            });
            *offset += count;
        };
        for &(i, count, [draw_base, draw_detail]) in &key.counts {
            let Some(base) = trees[i].foliage else {
                continue;
            };
            let detail = hero_pool.detail_foliage_span(i);
            if draw_base {
                add(&base, base.page, i as u32, count);
            }
            if let Some((span, _)) = detail.filter(|_| draw_detail) {
                add(&span, span.page | DETAIL_PAGE_FLAG, i as u32, count);
            }
        }
        for (BlossomCaster { row, span, .. }, &(_, count)) in
            plan.blossoms.iter().zip(&key.blossoms)
        {
            add(span, span.page, *row, count);
        }
        for (&bp, slot) in &mut self.foliage_packs {
            if !fol_jobs.contains_key(&bp) {
                slot.pack.prepare(gpu, &[], 0)?;
            }
        }
        for (bp, (jobs, total)) in &fol_jobs {
            let slot = self
                .foliage_packs
                .entry(*bp)
                .or_insert_with(|| FoliageBatchSlot::new(gpu));
            slot.pack.prepare(gpu, jobs, *total)?;
            let is_detail = (bp.1 & DETAIL_PAGE_FLAG) != 0;
            let raw_page = bp.1 & !DETAIL_PAGE_FLAG;
            if is_detail {
                if let Some(dpage) = hero_pool.detail_foliage_page(raw_page) {
                    if let Some(pb) = dpage.placements_buffer() {
                        slot.sync_group(gpu, batch, pb, dpage.generation());
                    }
                }
            } else if let Some(page) = foliage_arena.page(raw_page) {
                if let Some(pb) = page.buffer() {
                    slot.sync_group(gpu, batch, pb, page.generation());
                }
            }
        }
        self.pack_key = Some(key);
        self.dirty = true;
        Ok(())
    }

    pub(super) fn dispatch_packs(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        batch: &ForestBatch,
    ) {
        if !self.dirty {
            return;
        }
        for slot in self.foliage_packs.values() {
            batch.dispatch_pack_foliage(gpu, pass, &slot.pack);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::math::Vec3;

    #[test]
    fn crown_footprint_crosses_an_integer_one_fractional_caster_at_a_time() {
        let crown = Bounds {
            min: Vec3::ZERO,
            max: Vec3::new(4.0, 4.0, 4.0),
        };
        // 400 resident samples on 16 m². At 10 cm the 2x2 footprint
        // gives exactly two resident leaves per selected caster.
        let count = |width| sample_count(400, 1000, crown, width, 1.0);
        let (before, at, after) = (count(0.09999), count(0.1), count(0.10001));
        assert_eq!(at, 200.0);
        assert!((200.0..200.03).contains(&before) && before > at);
        assert!((199.97..200.0).contains(&after));
        assert!(count(0.05) > before && count(0.20) < after);
        assert!(count(100.0) * 16.0 * 16.0 >= 1000.0);
    }

    #[test]
    fn only_a_pass_that_follows_motion_opens_the_sway() {
        assert_eq!(caster_motion(Some((3, 1.5, 35.0, 0.6, 0.5))), 0.6);
        assert_eq!(caster_motion(Some((3, 1.5, 35.0, 0.0, 0.5))), -1.0);
        assert_eq!(caster_motion(None), 0.0);
    }

    #[test]
    fn a_short_step_borrows_the_map_with_its_transform_only_once() {
        let mut near = ShadowState::new();
        let row = SceneRow {
            wind_strength: 0.44,
            ..Default::default()
        };
        let light = crate::shadow::light(&row, &[]);
        let mut shifted = light;
        shifted.view_projection[12] += 0.01;
        let table = ForestGpuTable::new(&wgpu::Limits::default());
        let view = |x, turn| {
            Some((
                Camera {
                    position: Vec3::new(x, 1.6, 0.),
                    target: Vec3::new(x + turn, 1.6, 5.),
                    field_of_view: 38.,
                    near: 0.2,
                    far: 400.,
                },
                (2560, 1440),
            ))
        };
        assert_eq!(
            near.walking_light(view(0., 0.), Some(light), 1, 1., &row),
            None
        );
        near.plan(
            &[],
            &table,
            &[],
            1,
            1,
            1.,
            &row,
            false,
            false,
            light,
            false,
            None,
        );
        assert_eq!(
            near.walking_light(view(0.02, 0.), Some(shifted), 1, 1.016, &row),
            Some(light)
        );
        assert_eq!(
            near.walking_light(view(0.04, 0.), Some(shifted), 1, 1.032, &row),
            None
        );
        near.plan(
            &[],
            &table,
            &[],
            1,
            2,
            1.032,
            &row,
            false,
            false,
            shifted,
            false,
            None,
        );
        assert_eq!(
            near.walking_light(view(0.06, 1.), Some(light), 1, 1.048, &row),
            None
        );
        assert_eq!(
            near.walking_light(view(0.08, 1.), Some(light), 2, 1.064, &row),
            None
        );
    }

    #[test]
    fn wide_cascade_stays_cached_under_steady_wind_but_redraws_on_pulse() {
        let mut wide = ShadowState::new();
        let mut near = ShadowState::new();
        let table = ForestGpuTable::new(&wgpu::Limits::default());
        let windy = SceneRow {
            wind_strength: 0.4,
            wind_direction: 30.0,
            wind_gust: 0.5,
            ..Default::default()
        };
        let light = crate::shadow::light(&windy, &[]);
        let views = NearViews {
            planes: Vec::new(),
            low: 0.0,
        };
        // First draw builds both cascades.
        assert!(wide.plan(
            &[],
            &table,
            &[],
            1,
            1,
            1.0,
            &windy,
            false,
            false,
            light,
            true,
            None
        ));
        assert!(near.plan(
            &[],
            &table,
            &[],
            1,
            1,
            1.0,
            &windy,
            false,
            false,
            light,
            false,
            Some(&views)
        ));
        // Advancing steady ambient wind keeps wide cached and redraws near.
        assert!(!wide.plan(
            &[],
            &table,
            &[],
            1,
            2,
            1.02,
            &windy,
            false,
            false,
            light,
            true,
            None
        ));
        assert!(wide.cached());
        assert!(near.plan(
            &[],
            &table,
            &[],
            1,
            2,
            1.02,
            &windy,
            false,
            false,
            light,
            false,
            Some(&views)
        ));
        // An active emitter pulse invalidates the wide cascade, then re-caches once expired.
        assert!(wide.plan(
            &[],
            &table,
            &[],
            1,
            3,
            1.04,
            &windy,
            false,
            true,
            light,
            true,
            None
        ));
        assert!(!wide.cached());
        assert!(wide.plan(
            &[],
            &table,
            &[],
            1,
            4,
            4.10,
            &windy,
            false,
            false,
            light,
            true,
            None
        ));
        assert!(!wide.plan(
            &[],
            &table,
            &[],
            1,
            5,
            4.12,
            &windy,
            false,
            false,
            light,
            true,
            None
        ));
        assert!(wide.cached());
    }
}
