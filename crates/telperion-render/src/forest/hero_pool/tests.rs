//! LRU promotion and eviction of mesh, recipe and streamed Hero sources.
use super::*;
use crate::{pass::Surface, STILL_FORMAT};
use telperion_core::{mesh, presets::Preset};

fn make_context(gpu: &Gpu) -> (Scene, Shadow, FoliagePipelines, wgpu::BindGroupLayout) {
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
    (scene, shadow, foliage_pipelines, wind_layout)
}

#[test]
fn hero_pool_promotes_mesh_and_recipe_and_evicts_lru_non_wanted() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (scene, shadow, pipelines, wind_layout) = make_context(&gpu);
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

    let mut foliage_arena = FoliageArena::new(&gpu.device.limits());
    let mut pool = HeroPool::with_capacity(2);
    assert!(pool.is_empty());

    // Frame 1: promote 0 and 1 from Arc<TreeMesh>.
    let n = pool
        .promote(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            &[0, 1],
            lookup,
        )
        .expect("promote 0,1");
    assert_eq!(n, 2);
    assert_eq!(pool.len(), 2);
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
        .promote(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            &[0],
            inc_lookup,
        )
        .expect("promote 0");
    let single_slot_bytes = inc_pool.last_upload_bytes();
    inc_pool
        .promote(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            &[0, 1, 2, 3],
            inc_lookup,
        )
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
        .promote(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            &[0],
            lookup,
        )
        .expect("touch 0");
    assert_eq!(n, 0);

    // Frame 3: promote 2 (Recipe) while wanting [0, 2]; slot 1 must be evicted, 0 retained.
    let n = pool
        .promote(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            &[0, 2],
            lookup,
        )
        .expect("promote 2");
    assert_eq!(n, 1);
    assert_eq!(pool.len(), 2);
    assert!(pool.get(0).is_some(), "wanted slot 0 must stay resident");
    assert!(pool.get(2).is_some(), "recipe slot 2 must be promoted");
    assert!(
        pool.get(1).is_none(),
        "LRU non-wanted slot 1 must be evicted"
    );

    // Frame 4: requesting more wanted slots than capacity never evicts another wanted slot.
    let n = pool
        .promote(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            &[0, 2, 1],
            lookup,
        )
        .expect("over-capacity wanted");
    assert_eq!(n, 0);
    assert_eq!(pool.len(), 2);

    // A streamed tree is promoted only from a mesh handed to `promote_mesh`;
    // looked up as a source it refuses rather than generating anything.
    let streaming = HeroSource::Streaming { full_wood: false };
    assert!(streaming.resolve().is_err());
    let full = pool.get(0).is_some() && pool.get(2).is_some();
    assert!(full);
    let refused = pool
        .promote_mesh(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            (
                7,
                &Arc::new(mesh::drawn(&f1).expect("tree 7")).into(),
                [0.0; 4],
            ),
            &[0, 2],
            |_| true,
        )
        .expect("protected pool");
    assert!(!refused, "a full pool of protected slots evicts nothing");
    let placed = pool
        .promote_mesh(
            &gpu,
            &scene,
            &shadow,
            &pipelines,
            &mut foliage_arena,
            &wind_layout,
            (
                7,
                &Arc::new(mesh::drawn(&f1).expect("tree 7")).into(),
                [0.0; 4],
            ),
            &[0],
            |_| true,
        )
        .expect("evict 2 for 7");
    assert!(placed && pool.get(7).is_some() && pool.get(2).is_none());

    pool.clear();
    assert!(pool.is_empty());
    assert_eq!(pool.bytes(), 0);
}
