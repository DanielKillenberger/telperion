//! Light through a leaf takes the season's colour, as light off it does, in
//! the Studio and the Forest shader alike.
use crate::common;
use telperion_core::{
    foliage::{ElementParams, Instances, Reference},
    material::MaterialParams,
    math::Vec3,
    mesh::{self, Foliage, TreeMesh},
    pipeline::executor,
    surface::Bounds,
    Family,
};
use telperion_render::{
    render, Camera, ForestRenderer, ForestTier, Gpu, Renderer, SceneRow, Still, TierPolicy, View,
    STILL_FORMAT,
};

const SIZE: u32 = 160;

/// A sun of strength `sun` behind the subject, dim enough that the tone curve
/// keeps the leaves' hue.
fn scene(sun: f64) -> SceneRow {
    SceneRow {
        sun_azimuth: 180.0,
        sun_elevation: 8.0,
        sun_red: sun,
        sun_green: sun,
        sun_blue: sun,
        sky_glow: 0.0,
        haze_distance: 0.0,
        ..SceneRow::default()
    }
}

fn studio(gpu: &Gpu, tree: &TreeMesh, family: &Family, sun: f64, camera: &Camera) -> Still {
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    renderer.set_view(View::Whole);
    renderer.set_figure(false);
    renderer.set_scene(scene(sun));
    renderer.submit(tree).unwrap();
    renderer.set_family(family);
    render(&mut renderer, camera, SIZE, SIZE).unwrap()
}

fn forest(gpu: &Gpu, tree: &TreeMesh, family: &Family, sun: f64, camera: &Camera) -> Still {
    let mut forest = ForestRenderer::with_samples(gpu.clone(), STILL_FORMAT, 4);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..Default::default()
    });
    forest.set_scene(scene(sun));
    forest.add_tree(tree, family, Default::default()).unwrap();
    forest.render(camera, SIZE, SIZE).unwrap()
}

type Draw = fn(&Gpu, &TreeMesh, &Family, f64, &Camera) -> Still;
const DRAWS: [(&str, Draw); 2] = [("studio", studio), ("forest", forest)];

/// The family at `clock` of its autumn, or `-clock` before its leaves are out.
fn at_season(mut family: Family, clock: f64, anthocyanin: f64) -> Family {
    family.bloom.anthocyanin = anthocyanin;
    let bloom = &family.bloom;
    let phase = if clock < 0.0 {
        bloom.budburst + 0.1
    } else {
        bloom.senescence + clock * bloom.senescence_duration
    };
    family.age += (phase - bloom.phase(family.age)).rem_euclid(1.0);
    family
}

/// One flat upright blade and nothing else.
fn blade() -> TreeMesh {
    let min = Vec3::new(-0.1, 1.0, -0.1);
    let max = Vec3::new(0.1, 1.2, 0.1);
    let mut instances = Instances::new(Reference::spanning(min, max));
    instances.push(&[
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 1., 0., 1.,
    ]);
    TreeMesh {
        wood: None,
        curve: Default::default(),
        foliage: Foliage {
            element: executor::element(ElementParams {
                cup: 0.0,
                curl: 0.0,
                ..Default::default()
            })
            .unwrap(),
            instances,
        },
        organ: None,
        thorns: None,
        bounds: Bounds { min, max },
        motion: Default::default(),
    }
}

/// The light transmission alone adds to the picture, per channel.
fn through(draw: Draw, gpu: &Gpu, family: &Family) -> [f64; 3] {
    let tree = blade();
    let target = Vec3::new(0.0, 1.055, 0.0);
    let camera = Camera {
        position: target + Vec3::new(0.0, 0.0, 0.2),
        target,
        field_of_view: 38.0,
        near: 0.001,
        far: 20.0,
    };
    let mut opaque = family.clone();
    opaque.material.transmission_strength = 0.0;
    let lit = draw(gpu, &tree, family, 0.2, &camera);
    let dark = draw(gpu, &tree, &opaque, 0.2, &camera);
    let mut sum = [0.0; 3];
    for (a, b) in lit.rgba.chunks(4).zip(dark.rgba.chunks(4)) {
        for (total, k) in sum.iter_mut().zip(0..3) {
            *total += f64::from(a[k]) - f64::from(b[k]);
        }
    }
    sum
}

#[test]
fn light_through_a_blade_follows_its_season() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = common::ordinary();
    family.material = MaterialParams {
        transmission_red: 0.20,
        transmission_green: 0.60,
        transmission_blue: 0.10,
        transmission_strength: 1.0,
        ..family.material
    };
    // An upright blade in full sky turns between 0.08 and 0.54 of the clock.
    let season = |clock, red| at_season(family.clone(), clock, red);
    for (name, draw) in DRAWS {
        let summer = through(draw, &gpu, &season(0.0, 1.0));
        let spring = through(draw, &gpu, &season(-1.0, 1.0));
        let crimson = through(draw, &gpu, &season(0.34, 1.0));
        let gold = through(draw, &gpu, &season(0.34, 0.0));
        assert!(
            summer[1] > 1.3 * summer[0] && summer[1] > 1.3 * summer[2],
            "{name}: a summer leaf passes {summer:.0?}, not green"
        );
        assert!(
            spring[0] / spring[1] > 1.15 * summer[0] / summer[1],
            "{name}: a young leaf passes {spring:.0?}, no warmer than {summer:.0?}"
        );
        assert!(
            crimson[0] > 2.0 * crimson[1].max(0.0),
            "{name}: a crimson leaf passes {crimson:.0?}, not red"
        );
        assert!(
            gold[0] > 1.1 * gold[1] && gold[1] > 1.3 * gold[2],
            "{name}: a gold leaf passes {gold:.0?}, not gold"
        );
    }
}

/// Once every leaf has turned, no use of the row draws its summer colour:
/// neither the light through a blade nor the crown's own bounce.
#[test]
fn a_turned_crown_keeps_nothing_of_its_summer_transmission() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = common::ordinary();
    family.age = 12.0;
    let tree = mesh::drawn(&family).unwrap();
    let family = at_season(family, 0.95, 1.0);
    let (min, max) = (tree.bounds.min, tree.bounds.max);
    let target = (min + max) * 0.5;
    let camera = Camera {
        position: target + Vec3::new(0.0, 0.0, 1.6 * (max.y - min.y)),
        target,
        field_of_view: 38.0,
        near: 0.05,
        far: 200.0,
    };
    for (name, draw) in DRAWS {
        for strength in [0.0, 1.0] {
            let [green, blue] = [[0.05, 0.9, 0.05], [0.05, 0.05, 0.9]].map(|row| {
                let mut family = family.clone();
                let m = &mut family.material;
                m.transmission_strength = strength;
                (m.sky_occlusion_strength, m.interior_darkening) = (1.0, 1.0);
                [
                    m.transmission_red,
                    m.transmission_green,
                    m.transmission_blue,
                ] = row;
                draw(&gpu, &tree, &family, 0.0, &camera)
            });
            let step = green.rgba.iter().zip(&blue.rgba);
            let step = step.map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(
                step <= 1,
                "{name}, strength {strength}: the summer row still moves a pixel by {step}"
            );
        }
    }
}
