use super::*;
use crate::{sun_light, Camera, Renderer, SceneRow, View, STILL_FORMAT};
use telperion_core::math::Vec3;

// On a black background, draw a one-pixel twig and a wide reference
// at 12 m, then another such pair at 20 cm. At x=110 only sample zero
// sees the background. The quarter-size march reads x=4k+2, sample zero,
// so none of the three thin edges has a matching depth in its footprint.
const EDGES: &str = "
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0, 1);
}
struct Fragment { @location(0) colour: vec4f, @builtin(frag_depth) depth: f32 }
@fragment fn fragment(@builtin(position) pos: vec4f, @builtin(sample_index) i: u32) -> Fragment {
    let x = u32(pos.x);
    var z = 12.0;
    if x == 160 || (x >= 176 && x < 200) {
        z = 0.2;
    } else if !(x == 96 || (x == 110 && i != 0) || (x >= 120 && x < 144)) {
        discard;
    }
    return Fragment(vec4f(0, 0, 0, 1), (1.0 - 0.1 / z) / (1.0 - 0.1 / 200.0));
}";

#[test]
fn thin_msaa_edges_receive_only_the_fog_in_front_of_them() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut r = Renderer::with_samples(gpu, STILL_FORMAT, 4);
    if r.samples() != 4 {
        return;
    }
    let camera = Camera {
        position: Vec3::new(0., 2., 0.),
        target: Vec3::new(0., 2., -1.),
        field_of_view: 12.,
        near: 0.1,
        far: 200.,
    };
    r.hdr.ready(&r.gpu, SIZE, Grade::default());
    let frame = Frame::new(&r, "edges", SIZE);
    let module = shaders::module(&r.gpu, "edges", EDGES.into());
    let edges = pass::pipeline(
        &r.gpu,
        &[],
        &crate::later::Module::from({
            let module = module.clone();
            move || module
        }),
        r.hdr.surface(),
        &[],
        pass::Depth::Surface,
        "edges",
    );
    let mut draw = |fog| {
        // Isolate ambient scattering from changes in shadow visibility.
        r.set_scene(SceneRow {
            sun_red: 0.,
            sun_green: 0.,
            sun_blue: 0.,
            volumetric_fog: fog,
            volumetric_height: 200.,
            ..Default::default()
        });
        let gpu = &r.gpu;
        let light = sun_light(r.scene.row(), &[]);
        r.scene
            .set_frame(gpu, &camera, SIZE, &light, View::default());
        let mut encoder = gpu.encoder(&Default::default());
        {
            let mut pass = pass::pass(
                &mut encoder,
                "edges",
                r.hdr.scene(),
                Some(wgpu::Color::BLACK),
                None,
            );
            pass.set_pipeline(&edges);
            pass.draw(0..3, 0..1);
        }
        r.hdr.scatter(gpu, &mut encoder, &r.scene, &r.shadow, None);
        r.hdr.present(&mut encoder, frame.target(), false, None);
        gpu.submit([encoder.finish()]);
        readback(gpu, &frame, SIZE.0, SIZE.1, Default::default())
            .unwrap()
            .rgba
    };
    let off = draw(0.);
    for fog in [1., 4.] {
        let pixels = draw(fog);
        let [sky, twig, edge, branch, near, trunk] =
            [80, 96, 110, 132, 160, 188].map(|x| pixels[(32 * 256 + x) * 4 + 1]);
        assert!(branch > 20 && sky > branch, "sky {sky}, branch {branch}");
        assert!(twig.abs_diff(branch) <= 10, "twig {twig}, branch {branch}");
        assert!(
            edge >= branch.saturating_sub(5) && edge <= sky,
            "edge {edge}, branch {branch}, sky {sky}"
        );
        assert!(
            trunk < branch / 2 && near.abs_diff(trunk) <= 5,
            "near {near}, trunk {trunk}"
        );
    }
    assert_eq!(off, draw(0.));
}
