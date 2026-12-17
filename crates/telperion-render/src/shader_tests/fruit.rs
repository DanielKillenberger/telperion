//! Exercise the actual vertex and material functions on singular frames.
#[test]
fn fruit_frame_and_pedicel_limits() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let foliage = include_str!("../shaders/foliage.wgsl");
    let stalk = foliage
        .split_once("fn fruit_stalk(")
        .unwrap()
        .1
        .split_once("@vertex")
        .unwrap()
        .0;
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let x = vec3f(1,0,0);
    let y = vec3f(0,1,0);
    let n = vec3f(0,0,1);
    let t = f32(id.x) / 63.0;
    let eps = exp2(-f32(id.x));
    let slope = vec3f(2,3,0);
    let a = fruit_normal(slope,1,n,1,x,y,x,x+eps*y);
    let b = fruit_normal(slope,1,n,eps,x,y,x,n+eps*y);
    let c = fruit_normal(slope,1,n,1,x,y,x,x);
    let d = fruit_normal(slope,1,n,1,x,y,x,vec3f(0));
    result[id.x] = vec4f(distance(a,n),distance(b,n),distance(c,n),distance(d,n));

    let stalk = vec2f(0.001,0.02);
    let unloaded = fruit_stalk(x,n,t,stalk,0,1);
    let sessile = fruit_stalk(x,n,t,vec2f(stalk.x,0),10,1);
    let arch = fruit_stalk(x,n,0.5,stalk,10,t);
    let vertical = fruit_stalk(y,n,0.5,stalk,10,t);
    result[id.x+64u] = vec4f(length(unloaded),length(sessile),arch.y,length(vertical)+length(arch.xz));
}
"#;
    let source = [
        telperion_materials::wgsl::MATERIAL_MATH,
        "fn fruit_stalk(",
        stalk,
        probe,
    ]
    .concat();
    let raw = super::compute_probe(&gpu, source, 1, 128);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let (normal, stalk) = rows.split_at(64);
    assert!(normal[0][0] > 0.);
    for &[a, b, c, d] in normal {
        assert!(a <= 0.25 && b <= 0.25);
        assert_eq!([c, d], [0.; 2]);
    }
    assert_eq!(normal[63], [0.; 4]);
    for &[unloaded, sessile, _, off_axis] in stalk {
        assert_eq!([unloaded, sessile, off_axis], [0.; 3]);
    }
    assert_eq!(stalk[0][2], 0.);
    assert!(stalk.windows(2).all(|w| w[0][2] < w[1][2]));
}
