//! Prickles as they are drawn: on a bare tree too, which shows no flower, and
//! thinning out with distance until none is left, each by degree.
use crate::common;
use telperion_core::{math::Vec3, mesh, presets::Preset, Family};
use telperion_render::{
    render, Camera, ForestRenderer, Gpu, Renderer, SceneRow, Still, TreePlacement, View,
    STILL_FORMAT,
};

/// A young cherry in flower, its bark bearing so many prickles a square metre.
fn cherry(per_square_metre: f64) -> Family {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 18.0;
    let form = &mut family.traits.form;
    (form.prickle_density, form.prickle_length) = (per_square_metre, 0.08);
    family
}

/// The bare trunk of `family` from so far off.
fn trunk(gpu: &Gpu, family: &Family, flowers: bool, metres: f64) -> Still {
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    let mut tree = mesh::drawn(family).unwrap();
    if !flowers {
        tree.organ = None;
    }
    renderer.submit(&tree).unwrap();
    renderer.set_family(family);
    renderer.set_view(View::Bare);
    renderer.set_scene(SceneRow {
        wind_strength: 0.0,
        ..SceneRow::default()
    });
    render(&mut renderer, &before(metres), 480, 480).unwrap()
}

/// A camera so far off the trunk.
fn before(metres: f64) -> Camera {
    let target = Vec3::new(0.0, 2.5, 0.0);
    Camera {
        position: target + Vec3::Z * metres,
        target,
        field_of_view: 40.0,
        near: 0.05,
        far: 400.0,
    }
}

/// How many pixels of two pictures differ enough to be seen.
fn apart(a: &Still, b: &Still) -> usize {
    let pixels = a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4));
    let differs = |(a, b): &(&[u8], &[u8])| (0..3).any(|c| a[c].abs_diff(b[c]) > 8);
    pixels.filter(differs).count()
}

#[test]
fn a_bare_tree_shows_its_prickles_and_no_flower() {
    let Some(gpu) = common::gpu() else { return };
    let [smooth, prickly] = [0.0, 200.0].map(cherry);
    let of = |family, flowers| trunk(&gpu, family, flowers, 1.2);
    let bark = of(&smooth, true);
    let seen = [false, true].map(|flowers| apart(&bark, &of(&prickly, flowers)));
    // Flowers cover far more of this crown. A few pixels turn, since a tree with
    // flowers rounds the places of its prickles otherwise.
    assert!(seen[1].abs_diff(seen[0]) < seen[0] / 5, "{seen:?}");
    let prickly = seen[1];
    assert!(prickly > 100, "{prickly} pixels show prickles");
    // All a bare tree shows more for them is they themselves.
    assert!(prickly < 480 * 480 / 10, "{prickly} pixels differ");
}

#[test]
fn prickles_thin_out_with_distance_until_none_is_left() {
    let Some(gpu) = common::gpu() else { return };
    let (smooth, prickly) = (cherry(0.0), cherry(200.0));
    let seen = [1.2, 2.4, 4.8, 60.0].map(|metres| {
        let of = |family| trunk(&gpu, family, true, metres);
        apart(&of(&smooth), &of(&prickly))
    });
    assert!(seen.is_sorted_by(|near, far| near > far), "{seen:?}");
    assert_eq!(seen[3], 0, "{seen:?}");
}

/// How much light two pictures differ by, in all.
fn light(a: &Still, b: &Still) -> f64 {
    let pixels = a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4));
    let most = |(a, b): (&[u8], &[u8])| (0..3).map(|c| a[c].abs_diff(b[c])).max();
    pixels.filter_map(most).map(f64::from).sum()
}

/// One that grows a hair longer looks a hair longer, far off as near: none
/// comes or goes for it. Which pixels a small thing's edge takes is chance, so
/// it is asked of six lengths: 0.065 of the light they make turns, and 0.13
/// where each is drawn or not by a draw of its own length.
#[test]
fn a_far_prickle_does_not_flicker_as_it_grows() {
    let Some(gpu) = common::gpu() else { return };
    let smooth = trunk(&gpu, &cherry(0.0), false, 5.0);
    let of = |longer: f64| {
        let mut family = cherry(800.0);
        family.traits.form.prickle_length *= longer;
        trunk(&gpu, &family, false, 5.0)
    };
    let (mut seen, mut turned) = (0.0, 0.0);
    for longer in [1.0, 1.007, 1.014, 1.021, 1.028, 1.035] {
        let (now, soon) = (of(longer), of(longer * 1.01));
        assert!(apart(&smooth, &now) > 100, "no prickle shows");
        seen += light(&smooth, &now);
        turned += light(&now, &soon);
    }
    println!("{turned} of {seen} turned: {}", turned / seen);
    assert!(turned < 0.09 * seen, "{turned} of {seen} turned");
}

/// A tree of a landscape comes with no prickles and takes them with its near
/// detail, while the wind blows.
#[test]
fn a_streamed_tree_takes_its_prickles_with_its_near_detail() {
    let Some(gpu) = common::gpu() else { return };
    let [smooth, prickly] = [0.0, 200.0].map(|density| {
        let family = cherry(density);
        let coarse = mesh::Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.3,
        };
        let coarse = mesh::drawn_with_detail(&family, coarse).unwrap();
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_scene(SceneRow {
            wind_strength: 0.6,
            ..SceneRow::default()
        });
        let place = TreePlacement::new(Vec3::ZERO, 0.0);
        let id = forest.add_tree_streaming(&coarse, &family, place).unwrap();
        let far = forest.render(&before(1.2), 480, 480).unwrap();
        let near = std::sync::Arc::new(mesh::drawn(&family).unwrap());
        forest.submit_hero_mesh(id, near).unwrap();
        let blown = (1..=32).map(|frame| {
            forest.set_wind_time(frame as f32 / 30.0);
            let still = forest.render(&before(1.2), 480, 480).unwrap();
            assert!(forest.frame_error().is_none());
            still
        });
        let near = blown.last().unwrap();
        assert_eq!(forest.last_stats().hero_trees, 1);
        [far, near]
    });
    let [far, near] = [0, 1].map(|k| apart(&smooth[k], &prickly[k]));
    assert!(near > 100 && far < near / 10, "{far} and {near} pixels");
}
