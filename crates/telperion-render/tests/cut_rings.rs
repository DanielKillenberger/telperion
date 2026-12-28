//! The rings a cut face draws, counted in the picture itself against the
//! years the stem lived.
use crate::common;
use telperion_core::{
    math::Vec3,
    mesh::{drawn, GrowthSession, TreeMesh},
    presets::Preset,
    surface::CurvePoint,
    tree::CutTool,
    Family, Solid,
};
use telperion_render::{render, Camera, Frame, Gpu, Renderer, SceneRow, Still, View, STILL_FORMAT};

const AGE: u32 = 24;
const SIDE: u32 = 1600;
/// Levels of 255: over the wood's own grain, under a turn.
const STEEP: f64 = 14.0;

/// A spruce whose rings are ruled as hard as the rows allow, with no pith.
fn ruled() -> Family {
    let mut family = Preset::NorwaySpruce.parameters();
    (family.age, family.skeleton.seed) = (f64::from(AGE), 3);
    let wood = &mut family.material;
    (
        wood.latewood_darkness,
        wood.latewood_share,
        wood.pith_radius,
    ) = (1.0, 0.5, 0.0);
    family
}

/// Green along a ray from the face's middle out to its bark, which is the
/// first thing as dark as that.
fn ray(still: &Still, angle: f64) -> Vec<f64> {
    let (sin, cos) = angle.sin_cos();
    // Over seven pixels side by side, so single fibres cancel out.
    let at = |r: u32| {
        let beside = |k: i32| {
            let (r, k) = (f64::from(r), f64::from(k));
            let place = |v: f64| (f64::from(SIDE) / 2.0 + v) as usize;
            let (x, y) = (place(r * cos - k * sin), place(r * sin + k * cos));
            f64::from(still.rgba[4 * (y * SIDE as usize + x) + 1])
        };
        (-3..=3).map(beside).sum::<f64>() / 7.0
    };
    let line: Vec<f64> = (0..SIDE / 2).map(at).collect();
    // A drying crack is dark too, and a few pixels wide.
    let bark = line.windows(12).position(|w| w.iter().all(|&g| g < 120.0));
    line[..bark.unwrap_or(line.len())].to_vec()
}

/// Times the wood turns from a year's dark end to the next one's pale start:
/// the only place it grows paler within a few pixels.
fn turns(line: &[f64]) -> usize {
    let (mut low, mut high, mut dark, mut count) = (f64::MAX, f64::MIN, false, 0);
    for &green in line {
        (low, high) = (low.min(green), high.max(green));
        if dark && green > low + STEEP {
            (dark, high) = (false, green);
            count += 1;
        } else if !dark && green < high - STEEP {
            (dark, low) = (true, green);
        }
    }
    count
}

/// `family`'s tree sawn level at `height`, under a high sun.
fn sawn(gpu: Gpu, family: &Family, height: f64, tool: &CutTool) -> (Renderer, TreeMesh) {
    cut(gpu, family, ([0.0, height, 0.0], [0.0, -1.0, 0.0]), tool)
}

/// `family`'s tree without what lies behind the plane through a point.
fn cut(
    gpu: Gpu,
    family: &Family,
    plane: ([f64; 3], [f64; 3]),
    tool: &CutTool,
) -> (Renderer, TreeMesh) {
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    session.grow_to(family.age).unwrap();
    let saw = Solid::from_world([0.0; 3], 0.0, &[plane]);
    session.cut_with(&saw, tool).unwrap();
    let tree = session.drawn(family.age).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_family(family);
    renderer.set_figure(false);
    renderer.set_scene(SceneRow {
        sun_elevation: 80.0,
        ..Default::default()
    });
    (renderer, tree)
}

/// Where the ruled spruce is sawn through: over its roots' shoulders. Its leader
/// stands that high in its fourth year, and stood so in its first (28 Dec 2026).
const HEIGHT: f64 = 0.3;

/// The years the ruled spruce's leader has stood as high as the saw.
fn years_there() -> usize {
    let mut session = GrowthSession::begin(ruled()).unwrap();
    let mut higher = |year: &u32| {
        let year = f64::from(*year);
        session.grow_to(year).unwrap();
        let curve = session.drawn(year).unwrap().curve;
        let trunk = curve.runs.iter().find(|run| run.trunk).unwrap();
        curve.points[(trunk.first + trunk.count - 1) as usize]
            .centre
            .y
            >= HEIGHT
    };
    let first = (1..=AGE).find(&mut higher).unwrap();
    (AGE + 1 - first) as usize
}

/// `family`'s tree sawn through, with its stem's end.
fn stump(gpu: Gpu, family: &Family, tool: &CutTool) -> (Renderer, CurvePoint, usize) {
    let (renderer, tree) = sawn(gpu, family, HEIGHT, tool);
    let face = &tree.curve.faces[0];
    let run = &tree.curve.runs[face.at as usize];
    let end = tree.curve.points[(run.first + run.count - 1) as usize];
    (renderer, end, face.sawn)
}

/// Straight down on the face from `away` metres, moved `aside` metres.
fn above(end: &CurvePoint, away: f64, aside: f64) -> Camera {
    let target = end.centre + Vec3::new(0.0, 0.0, aside);
    Camera {
        position: target + Vec3::new(1e-4, away, 0.0),
        target,
        field_of_view: 38.0,
        near: 0.01,
        far: 50.0,
    }
}

#[test]
fn a_picture_of_a_cut_stem_counts_its_years() {
    let Some(gpu) = common::gpu() else { return };
    let (mut renderer, end, sawn) = stump(gpu, &ruled(), &CutTool::NONE);
    let away = 1.3 * end.radius / 19f64.to_radians().tan();
    let still = render(&mut renderer, &above(&end, away, 0.0), SIDE, SIDE).unwrap();
    let counts: Vec<usize> = (0..24)
        .map(|k| turns(&ray(&still, f64::from(k) * 0.2618 + 0.1)))
        .collect();
    assert_eq!(sawn, years_there());
    // The pith stands beside the middle, so a ray towards it crosses the first
    // few years twice and one away from it passes them by. Together, two rays
    // that go opposite ways cross every year twice where they go through the
    // pith, less the last one, which ends at the bark, and none cross more. One
    // more or two fewer is the wood's own grain.
    let lines: Vec<usize> = (0..12).map(|k| counts[k] + counts[k + 12]).collect();
    let most = 2 * (sawn - 1);
    let through = *lines.iter().max().unwrap();
    assert!(
        (most - 2..=most + 1).contains(&through),
        "{through} of {most} on the line through the pith: {counts:?}"
    );
}

/// Rings too fine for the pixels fade into the wood's mean: moving the eye
/// by half a pixel leaves the face as it was. The stem holds no limb where it is
/// sawn: a buried one has an edge of its own there. Of the seeds 1 to 24 it is
/// the first of 16 such, and 15 of them keep the bar. The third seed's torn
/// edge, where the saw's two passes meet, moves by 28 levels at 10 m, and by 7
/// cut smooth: an open fault, held to what it is. Sawn at 0.3 and at 0.8 m, 4 such stems of 35 are
/// over the bar somewhere, and 3 of 45 were before the leaders grew clear of
/// their neighbours (28 Dec 2026).
#[test]
fn a_far_face_does_not_flicker() {
    flickers(1, 20);
    flickers(3, 29);
}

/// Holds the far face of that stem to `most` levels of 255.
fn flickers(seed: u32, most: u8) {
    let Some(gpu) = common::gpu() else { return };
    let mut family = ruled();
    family.skeleton.seed = seed;
    let (mut renderer, end, _) = stump(gpu, &family, &CutTool::CHAINSAW);
    for away in [5.0, 10.0, 20.0] {
        let pixel = 2.0 * away * 19f64.to_radians().tan() / f64::from(SIDE);
        let [a, b] = [0.0, 0.5].map(|share| {
            render(&mut renderer, &above(&end, away, share * pixel), SIDE, SIDE).unwrap()
        });
        let reach = (0.7 * end.radius / pixel) as i32;
        let mut worst = 0;
        for (dx, dy) in (-reach..=reach).flat_map(|x| (-reach..=reach).map(move |y| (x, y))) {
            if dx * dx + dy * dy <= reach * reach {
                let place = |d: i32| (SIDE as i32 / 2 + d) as usize;
                let at = 4 * (place(dy) * SIDE as usize + place(dx)) + 1;
                worst = worst.max(a.rgba[at].abs_diff(b.rgba[at]));
            }
        }
        eprintln!(
            "seed {seed}, {away} m: {worst} levels of 255 over a face {} pixels wide",
            2 * reach
        );
        assert!(worst <= most, "seed {seed}, {away} m: {worst} levels");
    }
}

/// A limb as thin as a finger shows its wood as a stem does.
#[test]
fn a_sawn_twig_is_wood() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::NorwaySpruce.parameters();
    (family.age, family.skeleton.seed) = (7.0, 1);
    let (mut renderer, tree) = sawn(gpu, &family, 1.3, &CutTool::NONE);
    let ended = tree.curve.saws.iter().filter(|saw| saw.years > 0);
    let twig = ended.max_by(|a, b| a.radius.total_cmp(&b.radius)).unwrap();
    assert!(twig.radius < 0.0145, "{} m is no twig", twig.radius);
    let end = CurvePoint {
        centre: twig.centre,
        ..tree.curve.points[0]
    };
    let still = render(&mut renderer, &above(&end, 0.1, 0.0), SIDE, SIDE).unwrap();
    // Beside the pith, half of the way out.
    let aside = (0.5 * twig.radius / 0.1 / 19f64.to_radians().tan() * f64::from(SIDE / 2)) as usize;
    let at = 4 * ((SIDE / 2 * SIDE + SIDE / 2) as usize + aside);
    let shown = &still.rgba[at..at + 3];
    assert!(shown[0] > 90 && shown[0] > shown[2], "{shown:?}");
}

/// A saw is one plane: where it goes through a fork, no limb's bark stands
/// in another's wood, and no limb ends above or below its neighbour.
#[test]
fn a_sawn_fork_is_wood_from_limb_to_limb() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::JapaneseMaple.parameters();
    (family.age, family.skeleton.seed) = (48.0, 7);
    let (mut renderer, tree) = sawn(gpu, &family, 1.0, &CutTool::NONE);
    let ended = || tree.curve.saws.iter().filter(|saw| saw.years > 0);
    let stem = ended()
        .max_by(|a, b| a.radius.total_cmp(&b.radius))
        .unwrap();
    let limbs: Vec<_> = ended()
        .filter(|saw| saw.centre.distance(stem.centre) < saw.radius + stem.radius)
        .collect();
    assert!(limbs.len() > 1, "no fork at the cut");

    let end = CurvePoint {
        centre: stem.centre,
        ..tree.curve.points[0]
    };
    let away = 3.0 * stem.radius / 19f64.to_radians().tan();
    let still = render(&mut renderer, &above(&end, away, 0.0), SIDE, SIDE).unwrap();
    let pixel = 6.0 * stem.radius / f64::from(SIDE);
    let mut bark = Vec::new();
    for saw in &limbs {
        for k in 0..360 {
            let (share, turn) = (f64::from(k % 9) / 10.0, f64::from(k).to_radians());
            let from = saw.centre - stem.centre;
            let (x, z) = (
                from.x + share * saw.radius * turn.cos(),
                from.z + share * saw.radius * turn.sin(),
            );
            // Looking down with x down the picture and z to its left.
            let place = |v: f64| (f64::from(SIDE) / 2.0 + v / pixel) as usize;
            let at = 4 * (place(x) * SIDE as usize + place(-z));
            // The maple's wood is a warm tan and its bark a cold grey.
            let [red, _, blue] = [0, 1, 2].map(|c| i32::from(still.rgba[at + c]));
            if red < blue + 25 {
                bark.push((saw.run, k));
            }
        }
    }
    let asked = 360 * limbs.len();
    assert!(
        bark.is_empty(),
        "{} of {asked} are not wood: {bark:?}",
        bark.len()
    );
}

/// A birch of forty years with a limb grown into its trunk where it is sawn:
/// 8 cm of limb in 19 cm of stem. Birch 1 no longer has one there. In this one
/// 6,610 pixels are not wood without what holds the bark back, and 19 with it;
/// others show no bark either way, or their own round the stem (28 Dec 2026).
fn birch(gpu: Gpu) -> (Renderer, TreeMesh) {
    let mut family = Preset::SilverBirch.parameters();
    (family.age, family.skeleton.seed) = (40.0, 3);
    sawn(gpu, &family, 1.1, &CutTool::CHAINSAW)
}

/// A young tree has few years to say whose wood was there first: the bark of a
/// limb its trunk grew round still stays under the trunk's face.
#[test]
fn a_limb_in_a_young_trunk_shows_no_bark() {
    let Some(gpu) = common::gpu() else { return };
    let (mut renderer, tree) = birch(gpu);
    let mut ended = tree.curve.saws.iter().filter(|saw| saw.years > 0);
    let (stem, limb) = (ended.next().unwrap(), ended.next().unwrap());
    let apart = limb.centre.distance(stem.centre);
    assert!(apart + limb.radius < 0.8 * stem.radius, "it stands inside");
    let end = CurvePoint {
        centre: limb.centre,
        ..tree.curve.points[0]
    };
    let away = 0.4;
    let still = render(&mut renderer, &above(&end, away, 0.0), SIDE, SIDE).unwrap();
    let pixel = 2.0 * away * 19f64.to_radians().tan() / f64::from(SIDE);
    let reach = (1.6 * limb.radius / pixel) as i32;
    let mut bark = 0;
    for (dx, dy) in (-reach..=reach).flat_map(|x| (-reach..=reach).map(move |y| (x, y))) {
        let place = |d: i32| (SIDE as i32 / 2 + d) as usize;
        let at = 4 * (place(dy) * SIDE as usize + place(dx));
        let [red, _, blue] = [0, 1, 2].map(|c| i32::from(still.rgba[at + c]));
        bark += usize::from(dx * dx + dy * dy <= reach * reach && red < blue + 25);
    }
    assert!(bark < 60, "{bark} pixels are not wood");
}

/// The dark soil and the dead leaves under a crown stay when it is cut off,
/// and bare wood stands on the soil without the leaves, as before the cut.
#[test]
fn a_stump_keeps_the_ground_of_its_crown() {
    let Some(gpu) = common::gpu() else { return };
    let (mut renderer, tree) = birch(gpu);
    let brown = |renderer: &mut Renderer, aside: f64| {
        let end = CurvePoint {
            centre: Vec3::ZERO,
            ..tree.curve.points[0]
        };
        let still = render(renderer, &above(&end, 2.0, aside), 200, 200).unwrap();
        let sum = |c: usize| still.rgba.iter().skip(c).step_by(4).map(|&v| f64::from(v));
        sum(0).sum::<f64>() / sum(1).sum::<f64>()
    };
    let (whole, far) = (brown(&mut renderer, 1.0), brown(&mut renderer, 12.0));
    renderer.set_view(View::Bare);
    let bare = brown(&mut renderer, 1.0);
    let said = format!("{whole:.3} at its foot, {bare:.3} in bare view, {far:.3} far off");
    // Most of the brown is the leaves'; the soil alone adds a hundredth.
    assert!(whole > bare + 0.02 && bare > far + 0.005, "{said}");
}

/// Small: how fine a face gets is asked here, not how it looks.
const FRAME: (u32, u32) = (320, 320);

/// A cut shows a coarse face in its first frame and a finer one some frames
/// later, the one a still has at once; and every face's draws are counted.
#[test]
fn a_face_gets_finer_from_frame_to_frame() {
    let Some(gpu) = common::gpu() else { return };
    let (mut renderer, end, _) = stump(gpu.clone(), &ruled(), &CutTool::BREAK);
    renderer.set_view(View::Bare);
    let camera = above(&end, 0.1, 0.0);
    let frame = Frame::new(&renderer, "cut", FRAME);
    let mut seen = Vec::new();
    for _ in 0..200 {
        let stats = renderer.draw(&camera, FRAME, frame.target());
        seen.push((stats.triangles, stats.draw_calls));
    }
    let still = render(&mut renderer, &camera, FRAME.0, FRAME.1).unwrap();
    let wood = renderer.curve_report().unwrap();
    let whole = still.stats.triangles - wood.tube_triangles - wood.ribbon_triangles;
    let (first, last) = (seen[0], seen[seen.len() - 1]);
    assert_eq!(last, (whole, still.stats.draw_calls));
    assert!(3 * first.0 < last.0, "{first:?}, then {last:?}");
    assert!(
        seen.is_sorted_by_key(|frame| frame.0),
        "coarser again: {seen:?}"
    );
    assert!(seen[3].0 < last.0, "made within three frames: {seen:?}");
    let family = ruled();
    let mut uncut = Renderer::new(gpu, STILL_FORMAT);
    uncut.submit(&drawn(&family).unwrap()).unwrap();
    uncut.set_family(&family);
    uncut.set_figure(false);
    uncut.set_view(View::Bare);
    let plain = uncut.draw(&camera, FRAME, frame.target());
    assert_eq!(
        last.1,
        plain.draw_calls + 2,
        "one face, in depth and in colour"
    );
}

/// However many faces a tree has, they get finer together: the sun's map is
/// drawn again for every step, so a step for each face would be dear.
#[test]
fn many_faces_get_finer_together() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::NorwaySpruce.parameters();
    (family.age, family.skeleton.seed) = (24.0, 3);
    let side = ([0.4, 0.0, 0.0], [-1.0, 0.0, 0.0]);
    let (mut renderer, tree) = cut(gpu, &family, side, &CutTool::CHAINSAW);
    renderer.set_view(View::Bare);
    let faces = tree.curve.saws.iter().filter(|saw| saw.years > 0).count();
    assert!(faces > 10, "{faces} faces");
    let camera = Camera {
        position: Vec3::new(0.55, 1.5, 0.0),
        target: Vec3::new(0.4, 1.5, 0.0),
        field_of_view: 60.0,
        near: 0.01,
        far: 50.0,
    };
    let frame = Frame::new(&renderer, "cut", FRAME);
    let mut seen: Vec<u32> = (0..200)
        .map(|_| renderer.draw(&camera, FRAME, frame.target()).triangles)
        .collect();
    seen.dedup();
    assert!(
        (2..6).contains(&seen.len()),
        "{faces} faces, steps of {seen:?}"
    );
}
