//! Demand still grows to full detail when the first draw used strips.
use super::*;

#[test]
fn a_short_output_keeps_the_whole_run_across_scan_blocks() {
    check_short_run(false);
}

#[test]
fn packed_strip_ends_cover_the_same_run_before_tubes_return() {
    check_short_run(true);
}

fn check_short_run(packed: bool) {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut arena = ForestCurveArena::new(&gpu);
    let mut table = ForestGpuTable::new(&gpu.device.limits());
    table.woodland = true;
    let bounds = Bounds {
        min: Vec3::new(-1., 0., -1.),
        max: Vec3::new(1., 5., 1.),
    };
    push_dummy_tree_row(&mut table, 0, bounds);
    table.sync(&gpu);
    let span = arena
        .push_curve(Some(&gpu), 0, &synthetic_curve(301, 0.028, true), false)
        .unwrap()
        .unwrap();
    let camera = Camera {
        position: Vec3::new(0., 2.5, 12.),
        target: Vec3::new(0., 2.5, 0.),
        field_of_view: FIELD_OF_VIEW,
        near: 0.05,
        far: 100.,
    };
    arena.near.as_mut().unwrap().shared.packed = packed;
    arena.set_speculative_vert_cap_for_test(Some(3000));
    for first in [true, false] {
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
        arena.dispatch(&mut encoder.begin_compute_pass(&Default::default()));
        arena.finish(&mut encoder);
        gpu.submit([encoder.finish()]);
        arena.submitted();
        assert!(!arena.complete());
        let (drawn, again) = arena.read_drawn_triangles_blocking(&gpu).unwrap();
        assert_eq!(arena.complete(), !first);
        let (vb, ib, args, _) = arena.draw_targets(false).next().unwrap();
        let args: [u32; 20] = bytemuck::pod_read_unaligned(&read_buffer_head(&gpu, args, 80));
        assert_eq!((args[5], args[6]), (4800, 14400));
        assert_eq!(again, first);
        assert_eq!(drawn < 4800, first);
        let stride = FOREST_WOOD_VERTEX_FLOATS as usize;
        let raw = read_buffer_head(&gpu, vb, vb.size());
        let vertices: &[f32] = bytemuck::cast_slice(&raw);
        let indices = read_buffer_head(&gpu, ib, u64::from(args[0]) * 4);
        // Each triangle bridges two consecutive rings. A clipped prefix
        // can never reach the last one, even if the total looks plausible.
        let mut present = [false; 300];
        assert_eq!(args[9] != 0, packed && first);
        assert_eq!(args[0] + 12 * args[9], 3 * drawn);
        for k in 0..args[9] as usize {
            let b = args[7] as usize * stride + 36 * k;
            let station = |end: usize| (vertices[b + end * 18 + 11] * 60.).round() as usize;
            let start = station(0);
            assert_eq!(station(1), start + 1);
            assert!(!present[start]);
            present[start] = true;
        }
        for triangle in bytemuck::cast_slice::<_, u32>(&indices).chunks_exact(3) {
            let station = |i: u32| (vertices[i as usize * stride + 6] * 60.).round() as usize;
            let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(station);
            let start = a.min(b).min(c);
            assert_eq!(a.max(b).max(c), start + 1);
            present[start] = true;
        }
        assert_eq!(present.iter().filter(|&&seen| seen).count(), 300);
    }
}
