//! A forest growing year by year from packed trees (fast-live-forest-growth).
use telperion_core::{
    math::Vec3,
    mesh::{GrowthSession, TreeMesh},
    presets::Preset,
    Detail, Family,
};

use super::tests::{forest, image, place, CAMERA};
use crate::{
    forest::{arena::WoodArena, wind_pool::LIMB_BYTES, ForestRenderer, TreePlacement},
    trace, SceneRow,
};

const TREES: usize = 8;

fn families() -> Vec<Family> {
    (0..TREES)
        .map(|i| {
            let mut family = Family::default();
            family.skeleton.seed = 40 + i as u32;
            family.age = 6. + i as f64;
            family
        })
        .collect()
}

/// A sapling keeps every twig; later years are packed coarse, as the valley does.
fn year(session: &GrowthSession, age: u32) -> (TreeMesh, bool) {
    let young = age <= 4;
    let detail = if young {
        Detail::default()
    } else {
        Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.3,
        }
    };
    let mesh = session.drawn_with_detail(f64::from(age), detail).unwrap();
    (mesh, young)
}

#[test]
fn a_growing_forest_refills_its_holes_and_draws_as_a_fresh_one() {
    let Some(mut grown) = forest() else { return };
    let families = families();
    let mut sessions: Vec<GrowthSession> = families
        .iter()
        .map(|family| GrowthSession::begin(family.clone()).unwrap())
        .collect();
    let last = sessions.iter().map(GrowthSession::horizon).max().unwrap();
    let mut finals: Vec<Option<(TreeMesh, bool)>> = vec![None; TREES];
    let (mut peak, mut largest) = (0, 0);
    for age in 1..=last {
        for (i, session) in sessions.iter_mut().enumerate() {
            if age > session.horizon() {
                continue;
            }
            session.grow_to(f64::from(age)).unwrap();
            let (mesh, young) = year(session, age);
            let bytes = ForestRenderer::pack_tree(&mesh, young).unwrap();
            if age == 1 {
                let id = grown.add_packed_tree(&bytes, &families[i], place(i));
                assert_eq!(id.unwrap(), i);
            } else {
                grown.update_packed_tree(i, &bytes, None).unwrap();
            }
            finals[i] = Some((mesh, young));
        }
        // Growth repacks no whole forest: what a tree left is what the next one takes.
        assert_eq!(grown.growth_compactions(), 0);
        peak = peak.max(grown.live_bytes);
        largest = largest.max(grown.live_bytes + grown.growth_spare_bytes());
        image(&mut grown);
    }
    // The arenas never held more than the trees themselves and one round of
    // what they had just left: under twice the largest forest they drew (a
    // sapling with all its twigs outweighs the coarse tree it becomes),
    // against the many forests' worth an append-only arena would have kept.
    assert!(
        largest < 2 * peak,
        "arenas reached {largest} B for {peak} B peak of trees"
    );
    let bounds = grown.bounds();
    let before = image(&mut grown);
    let live_bytes = grown.live_bytes;
    let grown_meta: Vec<_> = grown
        .trees
        .iter()
        .map(|t| (t.world_bounds, t.crown, t.foliage.map(|s| s.total_count)))
        .collect();

    // One settle pass after growth closes the holes and changes nothing.
    let spare = grown.growth_spare_bytes();
    assert_eq!(grown.compact_if_fragmented(), spare * 4 > grown.live_bytes);
    grown.compact_growth_arenas();
    assert!(grown.growth_compactions() <= 1 + u32::from(spare * 4 > grown.live_bytes));
    assert_eq!(grown.growth_spare_bytes(), 0);
    assert_eq!(grown.bounds(), bounds);
    assert!(image(&mut grown) == before, "settling changed pixels");
    drop(grown);

    let Some(mut fresh) = forest() else { return };
    for (i, state) in finals.iter().enumerate() {
        let (mesh, young) = state.as_ref().unwrap();
        let blade = crate::material_atlas::anatomy(&mesh.foliage.element).unwrap();
        fresh
            .add_streamed(mesh, &families[i], place(i), blade, *young)
            .unwrap();
    }
    // Byte for byte the trees a mesh would have packed, in the bounds only
    // they span, and the same picture.
    assert_eq!(fresh.live_bytes, live_bytes);
    assert_eq!(fresh.bounds(), bounds);
    for (a, &(world_bounds, crown, total_count)) in fresh.trees.iter().zip(&grown_meta) {
        assert_eq!(a.world_bounds, world_bounds);
        assert_eq!(a.crown, crown);
        assert_eq!(a.foliage.map(|s| s.total_count), total_count);
    }
    assert!(
        image(&mut fresh) == before,
        "a refilled arena changed pixels"
    );
}

/// A sapling's far wood has its every twig. When the trees outgrow that, the
/// card gets the room back while they still grow, and the picture is the one
/// of a forest that never held it.
#[test]
fn the_far_wood_saplings_outgrow_is_given_back_as_they_grow() {
    let (Some(mut grown), Some(mut fresh)) = (forest(), forest()) else {
        return;
    };
    let limits = wgpu::Limits {
        max_buffer_size: 1 << 21,
        ..wgpu::Limits::default()
    };
    grown.wood_arena = WoodArena::new(&limits);
    let mut family = Preset::SilverBirch.parameters();
    let [young, old] = [(12., true), (24., false)].map(|(age, every_twig)| {
        family.age = age;
        let mesh = telperion_core::mesh::drawn(&family).unwrap();
        ForestRenderer::pack_tree(&mesh, every_twig).unwrap()
    });
    for i in 0..TREES {
        grown.add_packed_tree(&young, &family, place(i)).unwrap();
        fresh.add_packed_tree(&old, &family, place(i)).unwrap();
    }
    image(&mut grown);
    let saplings = grown.wood_arena.bytes();
    for i in 0..TREES {
        grown.update_packed_tree(i, &old, None).unwrap();
    }
    let (held, needed) = (grown.wood_arena.bytes(), fresh.wood_arena.bytes());
    println!("{saplings} B of saplings, then {held}, and {needed} are needed");
    assert!(saplings > 3 << 20 && held <= (1 << 21) + 2 * needed);
    assert!(image(&mut grown) == image(&mut fresh));
}

/// Equal packs traded through one hole end with no hole left and the trees
/// out of order; a settle still puts them where a fresh forest holds them.
#[test]
fn a_settle_restores_a_fresh_forests_order_with_no_hole_left() {
    let Some(mut forest) = forest() else { return };
    let mut family = Family::default();
    family.age = 6.;
    let mesh = telperion_core::mesh::drawn(&family).unwrap();
    let bytes = ForestRenderer::pack_tree(&mesh, false).unwrap();
    for i in 0..2 {
        forest.add_packed_tree(&bytes, &family, place(i)).unwrap();
    }
    let spans = |f: &ForestRenderer| -> Vec<_> {
        let of = |t: &crate::forest::tree::ForestTree| (t.curve_span, t.wood_far, t.foliage);
        f.trees.iter().map(of).collect()
    };
    let (fresh, before) = (spans(&forest), image(&mut forest));
    for i in [0, 1, 0] {
        forest.update_packed_tree(i, &bytes, None).unwrap();
    }
    assert_eq!(forest.growth_spare_bytes(), 0);
    assert_ne!(spans(&forest), fresh, "the trees traded places");
    forest.compact_growth_arenas();
    assert_eq!(spans(&forest), fresh);
    assert!(image(&mut forest) == before, "settling changed pixels");
}

#[test]
fn a_refused_packed_update_leaves_the_tree_and_the_arenas_as_they_were() {
    let Some(mut forest) = forest() else { return };
    let mut family = Family::default();
    family.age = 6.;
    let mesh = telperion_core::mesh::drawn(&family).unwrap();
    let bytes = ForestRenderer::pack_tree(&mesh, false).unwrap();
    forest.add_packed_tree(&bytes, &family, place(0)).unwrap();
    let before = image(&mut forest);
    let (live, span) = (forest.live_bytes, forest.trees[0].curve_span);
    assert!(forest
        .update_packed_tree(0, &bytes[..bytes.len() - 4], None)
        .is_err());
    assert!(forest.update_packed_tree(1, &bytes, None).is_err());

    // Malformed curve collar prefix, reversed element LOD range, and forged
    // element_key against an already-interned bucket are all refused cleanly.
    let decoded = crate::forest::wire::decode_packed_tree(&bytes).unwrap();
    let elem = decoded.element.decode().unwrap();
    let mut bad_curve = decoded.tree.clone();
    bad_curve.segments[0].flags |= crate::forest::curve_arena::FLAG_TRUNK_COLLARS;
    bad_curve.segments[0].p0 = (bad_curve.points.len() + 3) as u32;
    let bad_curve_bytes = crate::forest::wire::encode_packed_tree(&bad_curve, &elem).unwrap();
    assert!(forest
        .update_packed_tree(0, &bad_curve_bytes, None)
        .is_err());

    let mut bad_elem = elem.clone();
    bad_elem.levels = vec![telperion_core::foliage::Level {
        indices: 3..1,
        deviation: 0.0,
    }];
    let bad_elem_bytes = crate::forest::wire::encode_packed_tree(&decoded.tree, &bad_elem).unwrap();
    assert!(forest.update_packed_tree(0, &bad_elem_bytes, None).is_err());

    let mut forged_key = bytes.clone();
    let needle = decoded.element.key.0.to_le_bytes();
    let pos = forged_key
        .windows(8)
        .position(|w| w == needle)
        .expect("element hash in wire");
    forged_key[pos] ^= 0xff;
    assert!(forest.update_packed_tree(0, &forged_key, None).is_err());

    assert_eq!(forest.live_bytes, live);
    assert_eq!(forest.trees[0].curve_span, span);
    assert_eq!(forest.growth_spare_bytes(), 0);
    assert!(image(&mut forest) == before);
}

/// The trees' table is full only once the arenas hold the tree, some of them
/// in a new buffer: the pictures after go on without the ones let go.
#[test]
fn a_tree_refused_after_the_arenas_grew_leaves_the_picture_as_it_was() {
    let Some(mut forest) = forest() else { return };
    let row = 1024;
    forest.gpu_table = crate::forest::gpu_table::ForestGpuTable::new(&wgpu::Limits {
        max_buffer_size: row,
        max_storage_buffer_binding_size: row,
        ..wgpu::Limits::default()
    });
    let mut family = Family::default();
    let packed = |family: &Family| {
        let mesh = telperion_core::mesh::drawn(family).unwrap();
        ForestRenderer::pack_tree(&mesh, false).unwrap()
    };
    family.age = 6.;
    let small = packed(&family);
    let held = (row / size_of::<crate::forest::gpu_table::ForestTreeGpu>() as u64) as usize;
    for i in 0..held {
        forest.add_packed_tree(&small, &family, place(i)).unwrap();
    }
    let before = image(&mut forest);
    let bytes = |f: &ForestRenderer| f.wood_arena.bytes() + f.curve_arena.bytes();
    let stood = bytes(&forest);
    family.age = 14.;
    let refused = forest.add_packed_tree(&packed(&family), &family, place(held));
    let full =
        |e| matches!(e, crate::RenderError::Oversize { buffer, .. } if buffer == "forest trees");
    assert!(refused.is_err_and(full));
    assert!(bytes(&forest) > stood, "no array grew");
    assert!(image(&mut forest) == before);
}

/// What the device refuses while trees are placed fails the next picture by
/// name, and only that one.
#[test]
fn a_buffer_refused_between_pictures_fails_the_next_one_by_name() {
    let Some(mut forest) = forest() else { return };
    let before = image(&mut forest);
    drop(forest.arrange(|forest| {
        let size = forest.gpu.device.limits().max_buffer_size + 4;
        forest.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("more than there is"),
            size,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        })
    }));
    let Err(crate::RenderError::DeviceRefused { detail, .. }) = forest.render(&CAMERA, 64, 64)
    else {
        panic!("the refusal was lost");
    };
    assert!(detail.contains("more than there is"), "{detail}");
    assert!(image(&mut forest) == before);
}

/// A sapling carved in its first year keeps the face on its trunk as it
/// grows: every update moves the carving onto the new state's axis.
#[test]
fn a_carving_follows_its_trunk_through_every_growth_update() {
    use crate::carving::{window_axis, TrunkCarving, CARVING_SIDE};
    let Some(mut forest) = forest() else { return };
    let mut family = Family::default();
    family.skeleton.seed = 47;
    family.age = 14.;
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    let carving = TrunkCarving {
        y_min: 0.2,
        y_max: 0.6,
        yaw_center: 0.0,
        half_angle: 0.6,
        relief_strength: 0.8,
        burn_strength: 0.5,
    };
    let rgba = vec![0u8; (CARVING_SIDE * CARVING_SIDE * 4) as usize];
    let mut axes = Vec::new();
    for age in 2..=14 {
        session.grow_to(f64::from(age)).unwrap();
        let (mesh, young) = year(&session, age);
        let bytes = ForestRenderer::pack_tree(&mesh, young).unwrap();
        if age == 2 {
            forest.add_packed_tree(&bytes, &family, place(0)).unwrap();
            forest.set_tree_trunk_carving(0, &rgba, carving).unwrap();
        } else {
            forest.update_packed_tree(0, &bytes, None).unwrap();
        }
        let axis = forest.atlas.carvings.axis_of(0).unwrap();
        assert_eq!(
            axis,
            window_axis(&forest.trees[0].trunk_line, &carving),
            "age {age}"
        );
        axes.push(axis);
    }
    assert_ne!(
        axes.first(),
        axes.last(),
        "the trunk never moved under its carving"
    );
}

/// What the page's thread copies and hands to the card for one more tree is
/// that tree, however large the arrays it joins, also where one of them moves
/// into a larger buffer.
#[test]
fn planting_a_tree_costs_that_tree_while_every_array_grows() {
    /// Rounding, and what a frame's bookkeeping may add.
    const MORE: u64 = 1024;
    let Some(mut forest) = forest() else { return };
    forest.set_scene(SceneRow {
        wind_strength: 0.4,
        ..Default::default()
    });
    let mut family = Family::default();
    family.age = 9.;
    let mesh = telperion_core::mesh::drawn(&family).unwrap();
    let bytes = ForestRenderer::pack_tree(&mesh, true).unwrap();
    let held = |forest: &ForestRenderer| -> [u64; 7] {
        let wood = &forest.wood_arena.pages()[0];
        let curve = &forest.curve_arena.pages()[0];
        let foliage = &forest.foliage_arena.pages()[0];
        [
            wood.vertices.bytes(),
            wood.indices.bytes(),
            curve.points.bytes(),
            curve.segments.bytes(),
            foliage.placements.bytes(),
            foliage.clusters.bytes(),
            forest.wind_pool.bytes(),
        ]
    };
    let mut grown = [0; 7];
    let mut over = Vec::new();
    let mut before = None;
    for i in 0..24 {
        let at = Vec3::new((i % 6) as f64 * 2. - 5., 0., -2. * (i / 6) as f64);
        forest
            .add_packed_tree(&bytes, &family, TreePlacement::new(at, 0.))
            .unwrap();
        forest.set_wind_time(1. + i as f32 / 60.);
        image(&mut forest);
        let moved = trace::take_moved();
        let tree = &forest.trees[i];
        let own = forest.packed_bytes(tree) + tree.mid_limbs.len() as u64 * LIMB_BYTES;
        if moved > own + MORE {
            over.push((i, moved, own));
        }
        let now = held(&forest);
        if let Some(before) = before.replace(now) {
            for (times, (now, before)) in grown.iter_mut().zip(now.iter().zip(before)) {
                *times += u32::from(*now > before);
            }
        }
    }
    assert!(grown.iter().all(|&times| times >= 2), "{grown:?}");
    assert!(over.is_empty(), "tree, bytes, its own: {over:?}");
}
