//! A leaf hides what is behind it everywhere inside its outline, at each size
//! it is seen at.
use crate::common;
use telperion_core::{
    foliage::{Element, ElementParams, Instances, Reference},
    math::Vec3,
    mesh::{self, Foliage, TreeMesh},
    params,
    pipeline::executor,
    presets::Preset,
    surface::Bounds,
    Family,
};
use telperion_render::{render, Camera, Renderer, STILL_FORMAT};

const SIZE: usize = 480;
const FIELD: f64 = 40.0;
/// How high the leaf hangs over the ground.
const HIGH: f64 = 10.0;

/// One leaf alone, facing the eye.
fn alone(element: Element) -> TreeMesh {
    let (min, max) = (
        Vec3::new(-2.0, HIGH - 2.0, -2.0),
        Vec3::new(2.0, HIGH + 2.0, 2.0),
    );
    let mut instances = Instances::new(Reference::spanning(min, max));
    instances.push(&[
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        HIGH as f32,
        0.0,
        1.0,
    ]);
    TreeMesh {
        wood: None,
        curve: Default::default(),
        foliage: Foliage { element, instances },
        organ: None,
        thorns: None,
        bounds: Bounds { min, max },
        motion: Default::default(),
    }
}

/// What of each pixel the leaf hides. The frame spans `view` metres about a
/// place `up` the leaf.
fn cover(
    renderer: &mut Renderer,
    leaf: &TreeMesh,
    family: &Family,
    [up, view]: [f64; 2],
) -> Vec<f64> {
    common::mask_leaves(renderer, leaf, family);
    let target = Vec3::new(0.0, HIGH + up, 0.0);
    let away = 0.5 * view / (0.5 * FIELD).to_radians().tan();
    let camera = Camera {
        position: target + Vec3::new(0.0, 0.0, away),
        target,
        field_of_view: FIELD,
        near: 0.002,
        far: 100.0,
    };
    let still = render(renderer, &camera, SIZE as u32, SIZE as u32).unwrap();
    let pixels = still.rgba.as_chunks::<4>().0;
    let light = pixels.iter().map(|p| common::linear(p[1]));
    let grey = light.clone().fold(0.0, f64::max);
    light.map(|l| l / grey).collect()
}

/// The pixels beside the leaf: those the frame's border reaches through pixels
/// of which the leaf hides nothing.
fn beside(cover: &[f64]) -> Vec<bool> {
    let mut beside = vec![false; SIZE * SIZE];
    let ends = [0, SIZE - 1];
    let mut next: Vec<_> = (0..SIZE)
        .flat_map(|k| ends.into_iter().flat_map(move |e| [(k, e), (e, k)]))
        .collect();
    while let Some((x, y)) = next.pop() {
        let k = y * SIZE + x;
        if beside[k] || cover[k] > 0.0 {
            continue;
        }
        beside[k] = true;
        let (left, up) = (x.saturating_sub(1), y.saturating_sub(1));
        let (right, down) = ((x + 1).min(SIZE - 1), (y + 1).min(SIZE - 1));
        next.extend([(left, y), (right, y), (x, up), (x, down)]);
    }
    beside
}

/// The pixels inside the leaf, two or more from its outline, whether or not the
/// leaf hides them.
fn inside(cover: &[f64]) -> Vec<usize> {
    let beside = beside(cover);
    let near = |c: usize| c - 2..=c + 2;
    let all = (2..SIZE - 2).flat_map(|y| (2..SIZE - 2).map(move |x| (x, y)));
    all.filter(|&(x, y)| near(y).all(|y| near(x).all(|x| !beside[y * SIZE + x])))
        .map(|(x, y)| y * SIZE + x)
        .collect()
}

/// A patch that lets everything through lies inside the leaf too.
#[test]
fn a_hole_in_a_leaf_is_counted() {
    let within = |k: usize, span: std::ops::Range<usize>| {
        span.contains(&(k % SIZE)) && span.contains(&(k / SIZE))
    };
    let leaf = (0..SIZE * SIZE).map(|k| within(k, 100..300) && !within(k, 192..208));
    let cover: Vec<f64> = leaf.map(|hides| f64::from(u8::from(hides))).collect();
    let inside = inside(&cover);
    assert_eq!((inside.len(), open(&cover, &inside)), (196 * 196, 16 * 16));
}

/// How many of the pixels `inside` show what is behind the leaf.
fn open(cover: &[f64], inside: &[usize]) -> usize {
    inside.iter().filter(|&&k| cover[k] < 0.95).count()
}

/// A blade as narrow as a leaflet's, from half the frame long to a tenth.
#[test]
fn a_narrow_blade_is_whole_inside_its_outline() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let family = Preset::EuropeanBeech.parameters();
    let blade = alone(
        executor::element(ElementParams {
            length: 0.1,
            width: 0.023,
            widest_at: 0.5,
            curl: 0.0,
            cup: 0.0,
            axial_segments: 17,
            cross_segments: 4,
            ..ElementParams::default()
        })
        .unwrap(),
    );
    let mut failed = 0;
    for view in [0.2, 0.3, 0.5, 1.0] {
        let drawn = cover(&mut renderer, &blade, &family, [0.05, view]);
        let inside = inside(&drawn);
        let open = open(&drawn, &inside);
        println!("{view} m across: {open} of {} pixels", inside.len());
        assert!(inside.len() > 100, "{view} m across: {}", inside.len());
        failed += open;
    }
    assert_eq!(failed, 0, "pixels show what is behind the blade");
}

/// The windmill palm's hub, where its leaflets are narrowest and joined. On a
/// fold between two of them a lone pixel may miss a sample: 62 of 226 576 did,
/// where before 88 885 pixels let the sky through. At one sample a pixel, where
/// it is hidden or not, 0.6 % of them stay open in the wider view, before 1.3.
#[test]
fn a_fan_palms_hub_is_whole() {
    let Some(gpu) = common::gpu() else { return };
    let start = include_bytes!("../../../apps/studio/maker/starts/chinese-windmill-palm.tree.json");
    let family = params::saved::read(start).unwrap();
    let leaf = alone(mesh::drawn(&family).unwrap().foliage.element);
    let [mut four, mut one] =
        [4, 1].map(|samples| Renderer::with_samples(gpu.clone(), STILL_FORMAT, samples));
    let [close, wider] = [0.1, 0.2].map(|view| cover(&mut four, &leaf, &family, [0.05, view]));
    let lone = cover(&mut one, &leaf, &family, [0.05, 0.2]);
    // What lies inside is read off the four samples.
    for (drawn, seen, most) in [(&close, &close, 0.001), (&lone, &wider, 0.009)] {
        let inside = inside(seen);
        let share = open(drawn, &inside) as f64 / inside.len() as f64;
        println!("{share:.5} of {} pixels", inside.len());
        assert!(inside.len() > 50_000, "{} pixels inside", inside.len());
        assert!(share < most, "{share:.5} of the leaf's inside is open");
    }
}
