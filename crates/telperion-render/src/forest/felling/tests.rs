use telperion_core::{math::Vec3, mesh, presets::Preset, surface::Bounds};

use super::{
    aim, pick::ray_tree, shape::hinged, stand::pushes, Fall, FellShape, FellState, FALL_SECONDS,
    GRAVITY, RESTITUTION, STEP,
};
use crate::{
    forest::{contact::local_contacts, TreePlacement},
    wind::{LimbPose, WindSolver},
};

mod gpu;
mod saw;

fn flat(_: f64, _: f64) -> f64 {
    0.0
}

fn shape(height: f64) -> FellShape {
    FellShape {
        base: Vec3::ZERO,
        height,
        crown_base: 0.4 * height,
        crown_radius: 0.2 * height,
        trunk_top: None,
    }
}

pub(super) fn oak() -> (telperion_core::Family, mesh::TreeMesh) {
    oak_at(20.0)
}

pub(super) fn oak_at(age: f64) -> (telperion_core::Family, mesh::TreeMesh) {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = age;
    let built = mesh::drawn(&oak).expect("oak drawn");
    (oak, built)
}

/// The most any limb is bent, in degrees.
pub(super) fn bend_deg(poses: &[LimbPose]) -> f64 {
    let bend = |p: &LimbPose| {
        p.bend[..3]
            .iter()
            .map(|&b| f64::from(b).powi(2))
            .sum::<f64>()
    };
    poses
        .iter()
        .map(bend)
        .fold(0.0, f64::max)
        .sqrt()
        .to_degrees()
}

#[test]
fn a_fall_is_a_rod_hinged_at_its_foot_and_lands_inside_its_window() {
    for height in [5.0, 12.0, 24.0, 45.0] {
        let mut fall = Fall::begin(shape(height), 0.6, [1.0, 0.0], &flat);
        let length = height - fall.cut_height();
        let kick = fall.speed();
        let (mut time, mut last) = (0.0, kick);
        assert!(kick > 0.0, "{height} m: the feller pushes it over");
        while fall.speed() >= last {
            // Energy of a rod about its foot: w^2 = w0^2 + (3g / L)(1 - cos).
            let energy = kick * kick + 3.0 * GRAVITY / length * (1.0 - fall.tilt().cos());
            let drift = (fall.speed().powi(2) - energy).abs();
            assert!(
                drift <= 0.03 * energy + 1e-6,
                "{height} m: {drift} of {energy}"
            );
            last = fall.speed();
            fall.step(STEP);
            time += STEP;
        }
        assert_eq!(fall.tilt(), fall.rest_tilt(), "{height} m strikes at rest");
        assert!(
            (FALL_SECONDS.0 - 0.02..=FALL_SECONDS.1 + 0.02).contains(&time),
            "{height} m fell in {time} s"
        );
        // The tallest tree needs the hardest push to be down in time.
        assert!(
            last > 2.0 * kick,
            "{height} m gathers speed: {last} from {kick}"
        );
    }
}

#[test]
fn the_fall_is_the_same_however_the_frames_divide_it() {
    let run = |dt: f64, frames: usize| {
        let mut fall = Fall::begin(shape(18.0), 0.6, [0.6, 0.8], &flat);
        (0..frames).for_each(|_| {
            fall.step(dt);
        });
        fall.tilt()
    };
    assert_eq!(run(1.0 / 60.0, 120), run(1.0 / 30.0, 60));
    assert!((run(1.0 / 60.0, 120) - run(1.0 / 240.0, 480)).abs() < 1e-9);
    // A frame of half a second, or of the whole two, loses none of it.
    assert_eq!(run(0.5, 4), run(1.0 / 60.0, 120));
    assert_eq!(run(2.0, 1), run(1.0 / 60.0, 120));
    let mut fall = Fall::begin(shape(18.0), 0.6, [0.6, 0.8], &flat);
    assert!(!fall.step(f64::INFINITY) && !fall.step(f64::NAN) && !fall.step(-1.0));
    assert!(fall.step(60.0), "a minute in one frame");
    assert_eq!(fall.state(), FellState::Resting);
}

/// A sapling's bole is as slight as the sapling: its envelope stands clear
/// of the ground, and it comes down flat like any tree.
#[test]
fn a_sapling_falls_flat_too() {
    for height in [0.5, 0.8, 1.5, 2.5] {
        let sapling = FellShape {
            base: Vec3::ZERO,
            height,
            crown_base: 0.4 * height,
            crown_radius: 0.35 * height,
            trunk_top: None,
        };
        let fall = Fall::begin(sapling, 0.6, [1.0, 0.0], &flat);
        let upright = fall.clearance(0.0, &flat);
        assert!(upright > 0.0, "{height} m stands {upright} m in the ground");
        let rest = fall.rest_tilt();
        assert!(
            (75.0..=110.0).contains(&rest.to_degrees()),
            "{height} m lies at {} degrees",
            rest.to_degrees()
        );
        assert!(fall.clearance(rest, &flat).abs() < 1e-6);
        assert!(fall.clearance(rest - 0.02, &flat) > 0.0);
        println!(
            "sapling {height} m: {upright:.3} m clear upright, lies at {:.1} deg",
            rest.to_degrees()
        );
    }
}

/// The year a tree was felled in may reach the forest after the cut: the
/// fall takes the grown tree's envelope and keeps its own motion.
#[test]
fn a_fall_refits_to_the_tree_as_it_has_grown_since_the_cut() {
    let aim = [0.6, 0.8];
    let mut fall = Fall::begin(shape(10.0), 0.6, aim, &flat);
    (0..240).for_each(|_| {
        fall.step(STEP);
    });
    let (tilt, speed, reach) = (fall.tilt(), fall.speed(), fall.reach());
    fall.regrow(shape(14.0), &flat);
    let grown = Fall::begin(shape(14.0), 0.6, aim, &flat);
    assert_eq!(fall.state(), FellState::Falling);
    assert_eq!(fall.tilt(), tilt);
    assert!(fall.speed() >= speed);
    assert_eq!((fall.cut_height(), fall.aim()), (0.6, aim));
    assert_eq!(
        (fall.rest_tilt(), fall.reach()),
        (grown.rest_tilt(), grown.reach())
    );
    // Refitting after 1 frame or 30 frames keeps first strike within 2.2–3.0 s.
    for delay_frames in [1usize, 30] {
        let mut delayed = Fall::begin(shape(10.0), 0.6, aim, &flat);
        let mut t = 0.0;
        for _ in 0..delay_frames {
            delayed.step(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        delayed.regrow(shape(14.0), &flat);
        while delayed.speed() >= 0.0 && delayed.state() == FellState::Falling && t < 5.0 {
            delayed.step(STEP);
            t += STEP;
        }
        assert!(
            (2.2..=3.0).contains(&t),
            "refit after {delay_frames} frames struck at {t:.3} s"
        );
    }
    assert!(
        fall.reach() > 1.3 * reach,
        "{} m from {reach}",
        fall.reach()
    );
    assert_ne!(
        fall.rest_tilt(),
        Fall::begin(shape(10.0), 0.6, aim, &flat).rest_tilt()
    );
    while fall.state() == FellState::Falling {
        fall.step(STEP);
    }
    assert_eq!(fall.tilt(), grown.rest_tilt());
    // A log already lying lies on its new envelope.
    fall.regrow(shape(18.0), &flat);
    let older = Fall::begin(shape(18.0), 0.6, aim, &flat);
    assert_eq!(
        (fall.state(), fall.tilt()),
        (FellState::Resting, older.rest_tilt())
    );
    assert!(fall.clearance(fall.tilt(), &flat).abs() < 1e-6);
}

#[test]
fn it_falls_where_asked_else_downhill_else_away_from_the_eye() {
    let base = Vec3::new(10.0, 0.0, -4.0);
    let eye = Vec3::new(10.0, 2.0, 20.0);
    let slope = |x: f64, z: f64| 0.2 * x - 0.1 * z;
    assert_eq!(aim(base, [0.0, -3.0], eye, &slope), [0.0, -1.0]);
    let down = aim(base, [0.0, 0.0], eye, &slope);
    let len = 0.2_f64.hypot(0.1);
    assert!((down[0] + 0.2 / len).abs() < 1e-9 && (down[1] - 0.1 / len).abs() < 1e-9);
    assert_eq!(aim(base, [0.0, 0.0], eye, &flat), [0.0, -1.0]);
    assert_eq!(aim(base, [f64::NAN, 0.0], base, &flat), [1.0, 0.0]);
}

#[test]
fn the_log_lies_flush_on_the_slope_it_falls_to() {
    let rest = |grade: f64| {
        let ground = move |x: f64, _: f64| grade * x;
        let fall = Fall::begin(shape(18.0), 0.6, [1.0, 0.0], &ground);
        let touch = fall.clearance(fall.rest_tilt(), &ground);
        assert!(
            touch.abs() < 1e-6,
            "grade {grade}: {touch} m off the ground"
        );
        assert!(fall.clearance(fall.rest_tilt() - 0.02, &ground) > 0.0);
        fall.rest_tilt()
    };
    let (up, level, down) = (rest(0.3), rest(0.0), rest(-0.3));
    assert!(up < level && level < down, "{up} {level} {down}");
    // The lying trunk turns with the ground under it.
    let grade = 0.3_f64.atan();
    assert!((level - up - grade).abs() < 0.06, "uphill {}", level - up);
    assert!(
        (down - level - grade).abs() < 0.06,
        "downhill {}",
        down - level
    );
}

#[test]
fn it_strikes_bounces_settles_and_can_be_cleared_to_its_stump() {
    let mut fall = Fall::begin(shape(18.0), 0.6, [1.0, 0.0], &flat);
    assert_eq!(fall.state(), FellState::Falling);
    assert!(!fall.clear_log(), "a falling tree is not cleared");
    let (mut strike, mut lifted, mut time) = (0.0_f64, 0.0_f64, 0.0);
    while fall.state() == FellState::Falling {
        let before = fall.speed();
        fall.step(STEP);
        time += STEP;
        if before > 0.0 && fall.speed() < 0.0 && strike == 0.0 {
            strike = before;
            assert!((fall.speed() / before + RESTITUTION).abs() < 0.01);
        }
        if strike > 0.0 {
            lifted = lifted.max(fall.rest_tilt() - fall.tilt());
        }
        assert!(time < 12.0, "the tree never settles");
    }
    assert!(strike > 0.5, "it strikes at {strike} rad/s");
    assert!(lifted > 0.002 && lifted < 0.2, "it bounces {lifted} rad");
    assert_eq!((fall.tilt(), fall.speed()), (fall.rest_tilt(), 0.0));
    assert!(
        fall.spheres(0).is_empty(),
        "a lying tree presses on nothing"
    );
    assert!(!fall.step(1.0), "a lying tree does not move");
    assert!(fall.clear_log());
    assert_eq!(fall.state(), FellState::StumpOnly);
    assert!(!fall.clear_log());
}

#[test]
fn the_envelope_spheres_move_at_omega_cross_r() {
    let aim = [0.6, 0.8];
    let mut fall = Fall::begin(shape(18.0), 0.6, aim, &flat);
    while fall.tilt() < 40.0_f64.to_radians() {
        fall.step(STEP);
    }
    let spheres = fall.spheres(7);
    assert!(
        (6..=8).contains(&spheres.len()),
        "{} spheres",
        spheres.len()
    );
    let omega = Vec3::new(aim[1], 0.0, -aim[0]) * fall.speed();
    for s in &spheres {
        let wide = |a: [f32; 3]| Vec3::new(a[0].into(), a[1].into(), a[2].into());
        let arm = wide(s.centre) - fall.pivot();
        let off = (wide(s.velocity) - omega.cross(arm)).length();
        assert!(off < 1e-4, "velocity is {off} m/s off omega x r");
        assert!(arm.length() <= fall.reach() && s.radius > 0.0 && s.tree == 7);
        assert!(wide(s.velocity).y < 0.0, "every sphere is coming down");
    }
}

#[test]
fn the_hinge_carries_the_trunk_toward_the_aim() {
    let aim = [0.6, 0.8];
    let top = hinged(
        Vec3::new(0.0, 10.6, 0.0),
        0.6,
        [aim[1], -aim[0]],
        90.0_f64.to_radians(),
    );
    assert!((top - Vec3::new(6.0, 0.6, 8.0)).length() < 1e-9, "{top:?}");
    let pivot = hinged(Vec3::new(0.0, 0.6, 0.0), 0.6, [aim[1], -aim[0]], 1.0);
    assert_eq!(pivot, Vec3::new(0.0, 0.6, 0.0));
}

/// Chrome's compiler refuses a screen derivative after a branch that differs
/// between pixels; naga, and so every native test, accepts it. The cut
/// face leaves the wood shader after the last of them.
#[test]
fn the_cut_face_branches_after_every_screen_derivative() {
    let source = crate::shaders::forest_wood();
    let shade = source
        .find("fn shade_forest_wood")
        .expect("the wood's shade");
    let body = &source[shade..];
    let branch = body.find("return shade_cut_face").expect("the cut face");
    for derivative in ["dpdx(", "dpdy(", "fwidth("] {
        let last = body.rfind(derivative).expect("a screen footprint");
        assert!(last < branch, "{derivative} follows the cut face's branch");
    }
}

#[test]
fn a_ray_picks_the_bole_or_the_crown_it_meets_first() {
    let bounds = Bounds {
        min: Vec3::new(-4.0, 0.0, -4.0),
        max: Vec3::new(4.0, 12.0, 4.0),
    };
    let crown = Some(Bounds {
        min: Vec3::new(-4.0, 5.0, -4.0),
        max: Vec3::new(4.0, 12.0, 4.0),
    });
    let pick = |from: Vec3, to: Vec3| ray_tree(from, (to - from).normalized(), bounds, crown);
    let eye = Vec3::new(0.0, 1.5, 20.0);
    let bole = pick(eye, Vec3::new(0.0, 1.5, 0.0)).expect("the bole");
    assert!((bole - (20.0 - 0.36)).abs() < 1e-9, "{bole}");
    let leaves = pick(eye, Vec3::new(0.0, 8.5, 0.0)).expect("the crown");
    assert!(leaves > 15.0 && leaves < 20.0, "{leaves}");
    assert_eq!(pick(eye, Vec3::new(6.0, 1.5, 0.0)), None, "beside the bole");
    assert_eq!(pick(eye, Vec3::new(0.0, 14.0, 0.0)), None, "over the top");
    assert_eq!(pick(eye, Vec3::new(0.0, 1.5, 40.0)), None, "behind the eye");
}

/// The bole is a cylinder with ends: a ray from over the tree meets its
/// top, straight down the axis or aslant past the wall above it.
#[test]
fn a_ray_from_above_meets_the_bole_at_its_end() {
    let bounds = Bounds {
        min: Vec3::new(-4.0, 0.0, -4.0),
        max: Vec3::new(4.0, 12.0, 4.0),
    };
    let pick = |from: Vec3, to: Vec3| ray_tree(from, (to - from).normalized(), bounds, None);
    let over = Vec3::new(0.0, 30.0, 0.0);
    let axial = pick(over, Vec3::ZERO).expect("down the axis");
    assert!((axial - 18.0).abs() < 1e-9, "{axial}");
    // Crosses the cylinder's wall 3.6 m over the top, and its axis at the top.
    let aslant = Vec3::new(1.0, 22.0, 0.0);
    let top = pick(aslant, Vec3::new(0.0, 12.0, 0.0)).expect("through the top");
    assert!((top - 101.0_f64.sqrt()).abs() < 1e-9, "{top}");
    let from_below = pick(Vec3::new(0.0, -5.0, 0.0), over).expect("up the axis");
    assert!((from_below - 5.0).abs() < 1e-9, "{from_below}");
    let beside = Vec3::new(2.0, 22.0, 0.0);
    assert_eq!(
        pick(beside, Vec3::new(2.0, 0.0, 0.0)),
        None,
        "past the bole"
    );
    assert_eq!(pick(over, Vec3::new(0.0, 40.0, 0.0)), None, "away from it");
}

/// Tree A falls past tree B, which stands in calm air: B's limbs are bent
/// by the passing crown and spring back once A lies.
#[test]
fn a_falling_tree_bends_its_neighbour_which_springs_back() {
    let (_, built) = oak();
    let height = built.bounds.max.y;
    let crown = crate::submit::crown_of(&built.foliage).unwrap_or(built.bounds);
    let mut neighbour = WindSolver::default();
    neighbour.set_tree(&built.curve, built.motion, built.bounds, None, None);
    let at = TreePlacement::new(Vec3::new(0.62 * height, 0.0, 0.22 * height), 1.1);
    let felled = FellShape {
        base: Vec3::ZERO,
        height,
        crown_base: crown.min.y,
        crown_radius: crown.max.x.max(crown.max.z),
        trunk_top: None,
    };
    let mut fall = Fall::begin(felled, 0.6, [1.0, 0.0], &flat);
    let (mut peak, mut frame) = (0.0_f64, 0);
    let mut tick = |neighbour: &mut WindSolver, fall: &Fall| {
        let world: Vec<_> = pushes(&fall.spheres(0)).collect();
        neighbour.set_contacts(&local_contacts(&at, &world));
        frame += 1;
        neighbour.advance_lagged(frame as f32 / 60.0, 0.0, 0.0, 0.0, 0.0);
        bend_deg(neighbour.poses())
    };
    while fall.state() == FellState::Falling {
        fall.step(1.0 / 60.0);
        peak = peak.max(tick(&mut neighbour, &fall));
    }
    let mut left = 0.0;
    for _ in 0..600 {
        left = tick(&mut neighbour, &fall);
    }
    println!("neighbour limb deflection: peak {peak:.2} deg, {left:.3} deg ten seconds on");
    assert!(peak > 3.0, "the neighbour bends {peak} degrees");
    assert!(
        left < 0.05 * peak,
        "it springs back: {left} of {peak} degrees"
    );
}

/// A ground to land on leaves the native renderer free to cross threads, as
/// it was before a forest could be felled.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_ground_leaves_the_native_renderer_send_and_sync() {
    fn crosses<T: Send + Sync>() {}
    crosses::<crate::ForestRenderer>();
}
