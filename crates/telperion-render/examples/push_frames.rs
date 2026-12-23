//! A drag of Studio's brush across a preset, a picture every other step
//! (`pushing-moves-branches-not-only-twigs`): pressed over a third of a
//! second, held to one second, let go for the rest.
//!
//!   cargo run --profile ci -p telperion-render --example push_frames -- \
//!     norway-spruce out/ 90 -120 0 -80 0.5
//! where the pointer starts 90 px right of and 120 px below the middle and
//! is dragged 80 px down, on Studio's canvas at 1280x900, with the wheel
//! turned to half the distance Studio opens at and the start in the middle.
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    hero_pose, render, write_png, Camera, Contact, Gpu, Renderer, GROUND_REACH, STILL_FORMAT,
};

const CANVAS: (u32, u32) = (914, 705);
const PUSH: f64 = 8.0;
const DRAGGED: usize = 20;
const HELD: usize = 60;
const STEPS: usize = 180;

fn f3(v: Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

/// `brush` of `limb-poke.ts` for a pointer at `(x, y)` pixels from the
/// middle, pushing along the screen direction `(across, up)`.
fn brush(
    camera: &Camera,
    lo: Vec3,
    hi: Vec3,
    (x, y): (f64, f64),
    push: (f64, f64),
) -> Vec<Contact> {
    let forward = (camera.target - camera.position).normalized();
    let right = forward.cross(Vec3::Y).normalized();
    let up = right.cross(forward);
    let focal = f64::from(CANVAS.1) / (2.0 * (camera.field_of_view.to_radians() / 2.0).tan());
    let size = hi - lo;
    let radius = 0.17 * size.x.max(size.y).max(size.z);
    let ray = forward + right * (x / focal) + up * (y / focal);
    let depth = ((lo + hi) * 0.5 - camera.position).dot(forward);
    let centre = camera.position + ray * depth;
    let ray = ray.normalized();
    let mid = ((lo - centre).dot(ray) + (hi - centre).dot(ray)) / 2.0;
    let span = (ray.x * size.x).abs() + (ray.y * size.y).abs() + (ray.z * size.z).abs();
    let steps = (span / (0.75 * radius)).ceil().max(1.0) as usize;
    let push = (right * push.0 + up * push.1) * PUSH;
    (0..=steps)
        .map(|i| {
            let at = centre + ray * (mid + span * (i as f64 / steps as f64 - 0.5));
            Contact::new(f3(at), radius as f32, f3(push)).unwrap()
        })
        .collect()
}

/// `hero` at `near` of its distance, turned to what stood at pixel `from`,
/// and where that pixel stands now.
fn closer(hero: &Camera, from: (f64, f64), near: f64) -> (Camera, (f64, f64)) {
    if near == 1.0 {
        return (*hero, from);
    }
    let forward = hero.target - hero.position;
    let right = forward.cross(Vec3::Y).normalized();
    let up = right.cross(forward.normalized());
    let tangent = (hero.field_of_view.to_radians() / 2.0).tan();
    let metre = f64::from(CANVAS.1) / (2.0 * tangent * forward.length());
    let target = hero.target + right * (from.0 / metre) + up * (from.1 / metre);
    let camera = Camera {
        position: target - forward * near,
        target,
        ..*hero
    };
    (camera, (0.0, 0.0))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let family = Preset::from_id(&args[1]).expect("a preset id").parameters();
    let out = std::path::PathBuf::from(&args[2]);
    std::fs::create_dir_all(&out)?;
    let px = |i: usize| args[i].parse::<f64>().expect("a number of pixels");
    let (from, drag) = ((px(3), px(4)), (px(5), px(6)));
    let along = drag.0.hypot(drag.1);

    let tree = mesh::drawn(&family)?;
    let hero = hero_pose(
        tree.bounds,
        f64::from(CANVAS.0) / f64::from(CANVAS.1),
        GROUND_REACH,
    );
    let near = args.get(7).map_or(1.0, |_| px(7));
    let (camera, from) = closer(&hero, from, near);
    let mut renderer = Renderer::new(pollster::block_on(Gpu::request(None))?, STILL_FORMAT);
    renderer.submit(&tree)?;
    renderer.set_family(&family);
    for _ in 0..3 {
        render(&mut renderer, &camera, CANVAS.0, CANVAS.1)?;
    }
    for step in 0..=STEPS {
        if step > 0 {
            let done = (step as f64 / DRAGGED as f64).min(1.0);
            let at = (from.0 + drag.0 * done, from.1 + drag.1 * done);
            let push = (drag.0 / along, drag.1 / along);
            let pressing = if step <= HELD {
                brush(&camera, tree.bounds.min, tree.bounds.max, at, push)
            } else {
                Vec::new()
            };
            renderer.set_contacts(&pressing);
            renderer.set_wind_time(step as f32 / 60.0);
        }
        if step % 2 == 0 {
            let still = render(&mut renderer, &camera, CANVAS.0, CANVAS.1)?;
            write_png(&out.join(format!("{step:03}.png")), &still)?;
        }
    }
    Ok(())
}
