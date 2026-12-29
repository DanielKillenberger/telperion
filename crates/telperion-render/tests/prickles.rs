//! Prickles as they are drawn: on a bare tree too, which shows no flower, and
//! thinning out with distance until none is left, each by degree.
use crate::common;
use telperion_core::{math::Vec3, mesh, presets::Preset, Family};
use telperion_render::{render, Camera, Gpu, Renderer, SceneRow, Still, View, STILL_FORMAT};

/// A young cherry in flower, its bark bearing so many prickles a square metre.
fn cherry(per_square_metre: f64) -> Family {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 18.0;
    let form = &mut family.traits.form;
    (form.prickle_density, form.prickle_length) = (per_square_metre, 0.03);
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
    let target = Vec3::new(0.0, 2.5, 0.0);
    let camera = Camera {
        position: target + Vec3::Z * metres,
        target,
        field_of_view: 40.0,
        near: 0.05,
        far: 400.0,
    };
    render(&mut renderer, &camera, 480, 480).unwrap()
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
