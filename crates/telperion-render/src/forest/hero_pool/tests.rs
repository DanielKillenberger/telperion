//! LRU promotion and eviction of mesh, recipe and streamed Hero sources.
use std::sync::Arc;

use super::*;
use crate::{
    foliage::FoliagePipelines,
    forest::{
        arena::FoliageArena,
        wire::{encode_detail, DetailPacket, PacketBytes},
    },
    pass::Surface,
    scene::Scene,
    shadow::Shadow,
    wind::WindGpu,
    STILL_FORMAT,
};
use telperion_core::{mesh, presets::Preset};

fn make_context(gpu: &Gpu) -> (Scene, FoliagePipelines) {
    let surface = Surface {
        format: STILL_FORMAT,
        samples: 1,
    };
    let atlas = crate::material_atlas::MaterialAtlas::new(gpu);
    let shadow = Shadow::new(gpu, &atlas);
    let scene = Scene::new(gpu, surface, surface, &shadow);
    let wind_layout = WindGpu::make_layout(gpu);
    let foliage_pipelines =
        FoliagePipelines::new(gpu, scene.layout(), &shadow, &wind_layout, surface, surface);
    (scene, foliage_pipelines)
}

#[test]
fn hero_pool_promotes_mesh_and_recipe_and_evicts_lru_non_wanted() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (scene, pipelines) = make_context(&gpu);
    let mut f0 = Preset::OregonWhiteOak.parameters();
    f0.age = 10.0;
    let m0 = Arc::new(mesh::drawn(&f0).expect("tree 0"));
    let mut f1 = Preset::SilverBirch.parameters();
    f1.age = 10.0;
    let m1 = Arc::new(mesh::drawn(&f1).expect("tree 1"));
    let mut f2 = Preset::NorwaySpruce.parameters();
    f2.age = 10.0;

    let sources = [
        HeroSource::Mesh(m0),
        HeroSource::Mesh(m1),
        HeroSource::Recipe(Box::new(f2)),
    ];
    let lookup = |id: usize| sources.get(id).map(|s| (s, [0.0; 4]));

    let mut arena = FoliageArena::new(&gpu.device.limits());
    let mut with = Placing {
        gpu: &gpu,
        scene: &scene,
        pipelines: &pipelines,
        arena: &mut arena,
    };
    let mut pool = HeroPool::with_capacity(2);
    assert!(pool.is_empty());

    // Frame 1: promote 0 and 1 from Arc<TreeMesh>.
    let n = pool
        .ensure_heroes(&mut with, &[0, 1], lookup)
        .expect("promote 0,1");
    assert_eq!(n.len(), 2);
    assert_eq!(pool.len(), 2);
    // A mesh at hand keeps its leaf's sections: Hero and Mid share a bucket.
    for id in [0, 1] {
        let item = sources[id]
            .resolve(id, &gpu.device.limits())
            .expect("at hand");
        let element = item.element.as_ref().unwrap();
        assert!(element.anatomy.is_some());
        let mid = with.arena.intern_element(element).expect("interned");
        let hero = pool.detail_foliage_span(id).expect("in leaf");
        assert_eq!(hero.0.bucket, mid);
    }
    let upload_slot1 = pool.last_upload_bytes();
    assert!(
        upload_slot1 > 0,
        "second slot must upload its own detail bytes"
    );
    // Incremental upload invariant: promoting one additional identical tree must
    // upload ONLY that tree's bytes, never repacking all resident slots.
    let mut inc_pool = HeroPool::with_capacity(4);
    let identical: Vec<HeroSource> = (0..4).map(|_| sources[0].clone()).collect();
    let inc_lookup = |id: usize| identical.get(id).map(|s| (s, [0.0; 4]));
    inc_pool
        .ensure_heroes(&mut with, &[0], inc_lookup)
        .expect("promote 0");
    let single_slot_bytes = inc_pool.last_upload_bytes();
    inc_pool
        .ensure_heroes(&mut with, &[0, 1, 2, 3], inc_lookup)
        .expect("promote 1..3");
    assert_eq!(
        inc_pool.last_upload_bytes(),
        single_slot_bytes,
        "4th slot promotion must upload O(1 slot) bytes ({}), not all 4 slots",
        single_slot_bytes
    );
    assert!(pool.bytes() > 0);
    assert!(
        pool.bytes() < 32 * 1024 * 1024,
        "2 compact detail slots must stay well under 32 MiB, got {} B",
        pool.bytes()
    );
    assert!(pool.get(0).is_some() && pool.get(1).is_some());
    assert!(pool.detail_curve_span(0).is_some());
    assert!(pool.detail_foliage_span(0).is_some());
    assert!(
        pool.detail_curve_span(0).unwrap().segment_count > 0,
        "promoted slot must have curve segments for the shared shadow draw"
    );

    // Frame 2: touch slot 0 so slot 1 becomes the LRU victim.
    let n = pool
        .ensure_heroes(&mut with, &[0], lookup)
        .expect("touch 0");
    assert_eq!(n.len(), 0);

    // Frame 3: promote 2 (Recipe) while wanting [0, 2]; slot 1 must be evicted, 0 retained.
    let n = pool
        .ensure_heroes(&mut with, &[0, 2], lookup)
        .expect("promote 2");
    assert_eq!(n.len(), 1);
    assert_eq!(pool.len(), 2);
    assert!(pool.get(0).is_some(), "wanted slot 0 must stay resident");
    assert!(pool.get(2).is_some(), "recipe slot 2 must be promoted");
    assert!(
        pool.get(1).is_none(),
        "LRU non-wanted slot 1 must be evicted"
    );

    // Frame 4: requesting more wanted slots than capacity never evicts another wanted slot.
    let n = pool
        .ensure_heroes(&mut with, &[0, 2, 1], lookup)
        .expect("over-capacity wanted");
    assert_eq!(n.len(), 0);
    assert_eq!(pool.len(), 2);

    // A streamed tree is never made ready from its source: looked up as one
    // it refuses rather than generating anything.
    let streaming = HeroSource::Streaming { full_wood: false };
    assert!(streaming.resolve(0, &wgpu::Limits::default()).is_err());
    // A full pool of protected slots evicts nothing for a submitted detail.
    assert_eq!(pool.slot_for(7, &[0, 2], |_| true), None);
    let index = pool.slot_for(7, &[0], |_| true).expect("2 goes for 7");
    let seven = Arc::new(mesh::drawn(&f1).expect("tree 7"));
    let bytes = encode_detail(&seven.into()).expect("packed");
    let detail = DetailPacket::read(PacketBytes::Here(bytes.into())).expect("whole");
    let size = detail.size();
    let item = NearDetail::new(7, detail, false, 0);
    pool.stage(item);

    // Written a share at a time, it is in no slot until all of it is there.
    let share = 64 * 1024;
    let mut pictures = 1;
    while !pool.send_staged(&gpu, with.pipelines, &mut share.clone()) {
        assert!(pool.get(7).is_none() && pool.get(2).is_some());
        pictures += 1;
    }
    assert_eq!(pictures, size.div_ceil(share), "{size} bytes");
    let item = pool.staged.take().expect("staged");
    pool.place(&mut with, item, [0.0; 4], index)
        .expect("placed");
    assert!(pool.get(7).is_some() && pool.get(2).is_none());

    // Flowers on their way count beside the pages, and go with a restart.
    let mut cherry = Preset::YoshinoCherry.parameters();
    cherry.age = 9.0;
    cherry.bloom.old_wood_flowering = 1.0;
    let mesh = Arc::new(mesh::drawn(&cherry).expect("in flower"));
    pool.stage(NearDetail::of(8, &mesh.into()).expect("packed"));
    pool.send_staged(&gpu, with.pipelines, &mut share.clone());
    let with_organ = pool.spare_bytes();
    let mut item = pool.staged.take().expect("staged");
    assert!(item.organ.is_some() && pool.spare_bytes() < with_organ);
    item.restart();
    assert!(item.organ.is_none());

    pool.clear();
    assert!(pool.is_empty());
    assert_eq!(pool.bytes(), 0);
}

#[test]
fn retained_detail_survives_repeated_promotions() {
    let mut family = Preset::SilverBirch.parameters();
    family.age = 6.0;
    let mesh = Arc::new(mesh::drawn(&family).unwrap());
    let limits = wgpu::Limits::default();
    let source = HeroSource::prepared(mesh.clone(), &limits).unwrap();
    let original = HeroSource::Mesh(mesh);
    assert_eq!(original.flowers(), source.flowers());
    let expected = original.resolve(7, &limits).unwrap();
    let HeroSource::Prepared { bytes, .. } = &source else {
        unreachable!()
    };
    let packet = PacketBytes::Here(bytes.clone());
    for _ in 0..2 {
        let item = source.resolve(7, &limits).unwrap();
        assert_eq!(item.tree_id, 7);
        assert!(item.detail.is(&packet));
        assert_eq!(item.detail.counts(), expected.detail.counts());
        for range in expected.detail.arrays() {
            expected.detail.with(range.clone(), &mut vec![], |a| {
                item.detail.with(range, &mut vec![], |b| assert!(a == b));
            });
        }
        assert!(item.element.as_ref().unwrap().anatomy.is_some());
        assert!(!item.whole());
    }
}
