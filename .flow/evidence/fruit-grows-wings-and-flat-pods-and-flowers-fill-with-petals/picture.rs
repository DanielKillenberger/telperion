//! Copy into crates/telperion-render/examples/ to run.
//! zz_fruit <family.json> <out.png> <distance m> <lit|against|edge> [size] [age] [whole]
use telperion_core::{math::Vec3, mesh, params::saved};
use telperion_render::{
    hero_pose, render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, GROUND_REACH,
    STILL_FORMAT,
};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut f = saved::read(&std::fs::read(&a[0]).unwrap()).unwrap();
    if let Some(age) = a.get(5) {
        f.age = age.parse().unwrap();
    }
    let size: u32 = a.get(4).map_or(900, |s| s.parse().unwrap());
    let d: f64 = a[2].parse().unwrap();
    let tree = mesh::drawn(&f).unwrap();
    let organ = tree.organ.as_ref().expect("flowers");
    let hero = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let toward = Vec3::new(hero.position.x, 0., hero.position.z).normalized();
    let top = tree.bounds.max.y;
    let r = &organ.instances.reference;
    let most = organ
        .instances
        .leaves
        .iter()
        .map(|l| r.scale(*l))
        .fold(0., f64::max);
    println!(
        "{} organs, near {} triangles, scale {most:.3}",
        organ.instances.len(),
        organ.element.indices.len() / 3
    );
    let at = organ
        .instances
        .leaves
        .iter()
        .filter(|l| r.scale(**l) > 0.6 * most && r.scale(**l) < 1.5)
        .map(|l| r.position(*l))
        .filter(|p| (0.2..0.7).contains(&(p.y / top)))
        .max_by(|x, y| x.dot(toward).total_cmp(&y.dot(toward)))
        .expect("one");
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    let mut ren = Renderer::new(gpu, STILL_FORMAT);
    ren.submit_at(&tree, Level::Chosen).unwrap();
    ren.set_family(&f);
    ren.set_view(View::Whole);
    let azimuth = toward.x.atan2(toward.z).to_degrees();
    let sun = match a[3].as_str() {
        "against" => azimuth + 170.,
        _ => azimuth + 35.,
    };
    ren.set_scene(SceneRow {
        sun_azimuth: sun,
        sun_elevation: if a[3] == "against" { 22. } else { 42. },
        ..SceneRow::default()
    });
    let target = at - Vec3::Y * (0.1 * d);
    let cam = if d <= 0. {
        hero
    } else {
        Camera {
            position: target + toward * d + Vec3::Y * (0.05 * d),
            target,
            field_of_view: 38.,
            near: 0.005,
            far: 500.,
        }
    };
    let still = render(&mut ren, &cam, size, size).unwrap();
    write_png(std::path::Path::new(&a[1]), &still).unwrap();
}
