//! What a frame costs on this device with the wind's clock running
//! (`gpu-twig-brush-flex` R4): an age-40 oak at 1920x1080, every frame a
//! step of the solver, so the sun's map is drawn again with the wood and
//! the leaves. A measurement, never a gate: run it here and on the base it
//! is compared with, alternately, on a device nothing else is drawing on.
use telperion_core::{mesh, presets::Preset};

use crate::{
    hero_pose, timing::Session, Contact, Frame, Gpu, Renderer, SceneRow, View, GROUND_REACH,
    STILL_FORMAT,
};

const SIZE: (u32, u32) = (1920, 1080);
const WARMUP: usize = 30;
const MEASURED: usize = 240;

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

#[test]
#[ignore = "a measurement, on a quiet device"]
fn what_a_windy_frame_costs() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        println!("inconclusive: no device");
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 40.0;
    let tree = mesh::drawn(&oak).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_family(&oak);
    let camera = hero_pose(tree.bounds, SIZE.0 as f64 / SIZE.1 as f64, GROUND_REACH);
    let frame = Frame::new(&renderer, "cost", SIZE);
    let session = Session::new(renderer.gpu()).expect("a device with timestamps");

    // A brush's row across the crown, a sphere each 1.5 m, as Studio lays one.
    let (low, high) = (tree.bounds.min, tree.bounds.max);
    let height = (0.65 * (high.y - low.y) + low.y) as f32;
    let brush: Vec<Contact> = (0..=((high.x - low.x) / 1.5) as usize)
        .map(|k| {
            let x = low.x as f32 + 1.5 * k as f32;
            Contact::new([x, height, 0.0], 2.0, [0.0, -5.7, 5.7]).unwrap()
        })
        .collect();

    let mut seconds = 0.0f32;
    for view in [View::Whole, View::Bare] {
        renderer.set_view(view);
        for (state, strength, brushed) in [
            ("calm", 0.0, false),
            ("wind", 0.85, false),
            ("wind and brush", 0.85, true),
        ] {
            renderer.set_scene(SceneRow {
                wind_strength: strength,
                wind_direction: 30.0,
                wind_gust: 0.45,
                ..SceneRow::default()
            });
            renderer.set_contacts(if brushed { &brush } else { &[] });
            let mut passes = Vec::with_capacity(MEASURED);
            for step in 0..WARMUP + MEASURED {
                seconds += 1.0 / 60.0;
                renderer.set_wind_time(seconds);
                renderer.draw_timed(&camera, SIZE, frame.target(), session.timed());
                session.resolve(renderer.gpu());
                let ms = session.read_ms(renderer.gpu()).unwrap();
                if step >= WARMUP {
                    passes.push(ms);
                }
            }
            let of = |k: usize| median(passes.iter().map(|ms| ms[k]).collect());
            let whole = median(passes.iter().map(|ms| ms.iter().sum()).collect());
            println!(
                "COST {view:?} {state}: frame {whole:.3} ms (camera {:.3}, selection {:.3}, \
                 sun {:.3}, surfacing {:.3})",
                of(0),
                of(1),
                of(2),
                of(3),
            );
        }
    }
}
