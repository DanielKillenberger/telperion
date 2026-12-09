use super::*;

fn quad() -> TerrainMesh {
    TerrainMesh {
        positions: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.5, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 2.0, 1.0],
        ],
        normals: vec![[0.0, 1.0, 0.0]; 4],
        meta: vec![[0.0, 1.0, 0.0, 0.0]; 4],
        indices: vec![0, 1, 2, 2, 1, 3],
    }
}

#[test]
fn a_sound_mesh_is_taken_and_its_box_holds_every_vertex() {
    let mesh = quad();
    mesh.validate().unwrap();
    let b = mesh.bounds().unwrap();
    assert_eq!((b.min.y, b.max.y), (0.0, 2.0));
    assert_eq!(mesh.interleaved().len(), 40);
    assert_eq!(&mesh.interleaved()[10..13], &[1.0, 0.5, 0.0]);
}

#[test]
fn a_broken_mesh_is_refused_by_what_is_wrong() {
    let mut short = quad();
    short.normals.pop();
    assert!(short
        .validate()
        .unwrap_err()
        .to_string()
        .contains("normals"));
    let mut past = quad();
    past.indices[5] = 9;
    assert!(past.validate().unwrap_err().to_string().contains("index 9"));
    let mut torn = quad();
    torn.indices.pop();
    assert!(torn
        .validate()
        .unwrap_err()
        .to_string()
        .contains("triangles"));
    let mut nan = quad();
    nan.positions[1][1] = f32::NAN;
    assert!(nan.validate().unwrap_err().to_string().contains("finite"));
    assert!(TerrainMesh::default().bounds().is_none());
}

#[test]
fn an_oversize_surface_is_refused_by_name() {
    let limits = wgpu::Limits {
        max_buffer_size: 4_000,
        ..wgpu::Limits::default()
    };
    assert_eq!(check_limits(&limits, 100, 999).unwrap(), 999);
    let error = check_limits(&limits, 101, 3).unwrap_err().to_string();
    assert!(error.contains("terrain vertices"), "{error}");
    let error = check_limits(&limits, 3, 1_001).unwrap_err().to_string();
    assert!(error.contains("terrain indices"), "{error}");
}

#[test]
fn caster_bounds_preserves_full_terrain_span() {
    let mut hill = quad();
    hill.positions = vec![
        [-200.0, -2.5, -180.0],
        [240.0, 42.0, -180.0],
        [-200.0, 5.0, 210.0],
        [240.0, 18.0, 210.0],
    ];
    let expected = hill.bounds().unwrap();
    assert_eq!(expected.min, Vec3::new(-200.0, -2.5, -180.0));
    assert_eq!(expected.max, Vec3::new(240.0, 42.0, 210.0));
    assert_eq!(caster_bounds(expected), expected);
    if let Ok(gpu) = pollster::block_on(Gpu::request(None)) {
        let uploaded = TerrainGpu::upload(&gpu, &hill).unwrap();
        assert_eq!(uploaded.caster_bounds(), expected);
    }
}
