//! Copy into crates/telperion-render/examples/ to run.
//! zz_far <family.json>...: at each distance, how much of the picture red fruit covers at 400 px beside
//! the same view at 1600 px, and how much that share and the pixels change as the camera moves a quarter pixel.
use telperion_core::{math::Vec3, mesh, params::saved};
use telperion_render::{
    hero_pose, render, Camera, Gpu, Level, Renderer, View, GROUND_REACH, STILL_FORMAT,
};
fn red(p: &[u8]) -> bool {
    p[0] as i32 > 30 && p[0] as i32 > 2 * p[1].max(p[2]) as i32
}
fn share(s: &telperion_render::Still) -> f64 {
    let c = s.rgba.chunks_exact(4);
    c.clone().filter(|p| red(p)).count() as f64 / c.len() as f64
}
fn main() {
    let mut ren = Renderer::new(
        pollster::block_on(Gpu::request(None)).unwrap(),
        STILL_FORMAT,
    );
    for path in std::env::args().skip(1) {
        let mut f = saved::read(&std::fs::read(&path).unwrap()).unwrap();
        f.age = 18.;
        let m = &mut f.material;
        (m.fruit_red, m.fruit_green, m.fruit_blue) = (0.9, 0.0, 0.0);
        if std::env::var("PETALS").is_ok() {
            (m.bloom_front_red, m.bloom_front_green, m.bloom_front_blue) = (0.9, 0.0, 0.0);
            (m.bloom_back_red, m.bloom_back_green, m.bloom_back_blue) = (0.9, 0.0, 0.0);
            m.bloom_eye_share = 0.;
        }
        let tree = mesh::drawn(&f).unwrap();
        ren.submit_at(
            &tree,
            if std::env::var("FINEST").is_ok() {
                Level::Forced(tree.organ.as_ref().unwrap().element.levels.len() as u32 - 1)
            } else {
                Level::Chosen
            },
        )
        .unwrap();
        ren.set_family(&f);
        ren.set_view(View::Whole);
        let hero = hero_pose(tree.bounds, 1.0, GROUND_REACH);
        let toward = Vec3::new(hero.position.x, 0., hero.position.z).normalized();
        let side = toward.cross(Vec3::Y);
        let target =
            Vec3::new(0., 0.45 * tree.bounds.max.y, 0.) + toward * tree.bounds.max.x.max(1.);
        for d in [1., 3., 8., 20., 50.] {
            let view = |step: f64| Camera {
                position: target + toward * d + side * (step * d * 0.69 / 400.),
                target: target + side * (step * d * 0.69 / 400.),
                field_of_view: 38.,
                near: 0.02,
                far: 900.,
            };
            let fine = share(&render(&mut ren, &view(0.), 1600, 1600).unwrap());
            let run: Vec<_> = (0..5)
                .map(|k| render(&mut ren, &view(k as f64 * 0.25), 400, 400).unwrap())
                .collect();
            let mean = |s: &telperion_render::Still| [0, 1, 2].map(|k| {
                let c = s.rgba.chunks_exact(4);
                c.clone().map(|p| (p[k] as f64 / 255.).powf(2.2)).sum::<f64>() / c.len() as f64 * 100.
            });
            let (a, b) = (mean(&render(&mut ren, &view(0.), 1600, 1600).unwrap()), mean(&run[0]));
            println!("  mean light fine {a:.2?} coarse {b:.2?}");
            let shares: Vec<f64> = run.iter().map(share).collect();
            let change = run
                .windows(2)
                .map(|w| {
                    w[0].rgba
                        .iter()
                        .zip(&w[1].rgba)
                        .map(|(a, b)| a.abs_diff(*b) as f64)
                        .sum::<f64>()
                        / w[0].rgba.len() as f64
                })
                .sum::<f64>()
                / 4.;
            let (lo, hi) = shares
                .iter()
                .fold((1f64, 0f64), |(l, h), s| (l.min(*s), h.max(*s)));
            println!(
                "{:28} {d:4} m  fine {:.4}  coarse {:.4}..{:.4}  ratio {:.2}  change {change:.2}",
                path.rsplit('/').next().unwrap(),
                fine,
                lo,
                hi,
                shares[0] / fine.max(1e-9)
            );
        }
    }
}
