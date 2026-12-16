use super::*;
use telperion_core::surface::CambialSite;

#[test]
fn parenchyma_gpu_raises_only_the_scar_face() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut curve = synthetic_curve(2, 0.5, true);
    for pt in &mut curve.points {
        pt.centre = Vec3::new(0., pt.along, 0.);
        pt.radius = 0.5;
    }
    curve.sites.push(CambialSite {
        first: 0,
        direction: [1., 0., 0.],
        along: 2.5,
        span: 0.3,
        amplitude: 0.2,
        sharpness: 8.,
        fold: 0.2,
    });
    for full in [false, true] {
        let (pts, segs) = super::super::pack::pack_tree_curve(&curve, full);
        let end = segs.last().unwrap().p0 as usize + 2;
        // The old landmark list left 75 mm gaps. Across this 0.6 m
        // scar the revised chord budget calls for steps below 15 mm.
        for pair in pts[..end].windows(2) {
            let a = CurvePoint::unpack(&pair[0]).along;
            let b = CurvePoint::unpack(&pair[1]).along;
            if a < 2.7999 && b > 2.2001 {
                assert!(b > a && b - a < 0.015, "{a}..{b}");
            }
        }
        assert!(pts[..end]
            .iter()
            .any(|pt| (CurvePoint::unpack(pt).along - 2.5).abs() < 1e-6));
    }
    let mut arena = ForestCurveArena::new(&gpu);
    let mut table = ForestGpuTable::new(&gpu.device.limits());
    push_dummy_tree_row(
        &mut table,
        0,
        Bounds {
            min: Vec3::new(-1., 0., -1.),
            max: Vec3::new(1., 5., 1.),
        },
    );
    let span = arena.push_curve(0, &curve, false).unwrap().unwrap();
    table.sync(&gpu);
    arena.sync(&gpu);
    let camera = Camera {
        position: Vec3::new(0., 2., 8.),
        target: Vec3::new(0., 2., 0.),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.,
    };
    arena
        .prepare_selected(
            &gpu,
            &table,
            &[(span, false, 100.)],
            1,
            &camera,
            (1920, 1080),
            true,
        )
        .unwrap();
    let mut encoder = gpu.encoder(&Default::default());
    arena.clear_cursor(&mut encoder);
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        arena.dispatch(&mut pass);
    }
    arena.finish(&mut encoder);
    gpu.submit([encoder.finish()]);
    arena.submitted();
    let (tris, _) = arena.read_drawn_triangles_blocking(&gpu).unwrap();
    let (vb, _, _, _) = arena.draw_targets(false).next().unwrap();
    let raw = read_buffer_head(&gpu, vb, u64::from(tris) * FOREST_WOOD_VERTEX_FLOATS * 4);
    let mut lo = 0f32;
    let mut hi = 0f32;
    for v in bytemuck::cast_slice::<_, f32>(&raw).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        assert!(v[..9].iter().all(|f| f.is_finite()));
        lo = lo.min(v[0]);
        hi = hi.max(v[0]);
    }
    assert!(
        (hi - 0.7).abs() < 0.035 && (lo + 0.5).abs() < 0.035,
        "{lo}..{hi}"
    );
}
