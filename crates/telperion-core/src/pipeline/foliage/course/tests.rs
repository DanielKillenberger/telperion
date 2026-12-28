use super::{super::rosette::frame, *};
use crate::presets::Preset;

const GIRTH: f64 = 0.0017;

/// A sword fern's stalk with `arch`, `sag` and `wander`.
fn stalk(arch: f64, sag: f64, wander: f64) -> CanopyParams {
    CanopyParams {
        rachis_length: 0.44,
        rachis_arch: arch,
        frond_sag: sag,
        frond_wander: wander,
        ..Preset::DatePalm.parameters().canopy
    }
}

/// A foot `high` over the ground, leaning `lean` degrees out.
fn foot(high: f64, lean: f64) -> Frame {
    let (out, up) = lean.to_radians().sin_cos_fixed();
    let heading = Vec3::new(out, up, 0.);
    (Vec3::new(0.1, high, 0.2), heading, frame(heading).0)
}

fn stations() -> impl Iterator<Item = f64> {
    (0..=97).map(|i| i as f64 / 97.)
}

/// The causes act by degree from nothing: at almost none of any the
/// stalk is the arch `leaflet::rachis` draws, in the air, where it meets the
/// ground and where it starts below it.
#[test]
fn course_converges_to_closed_form_at_zero() {
    for arch in [-1., -0.156, 0., 0.156, 1.] {
        for (high, lean) in [(1., 10.), (1., 90.), (0.1, 130.), (0.3, 180.), (-0.2, 40.)] {
            for (sag, wander, twist) in [(1e-9, 0., 0.), (0., 1e-9, 0.), (0., 0., 1e-9)] {
                let p = CanopyParams {
                    frond_twist: twist,
                    ..stalk(arch, sag, wander)
                };
                let from = foot(high, lean);
                let course = Course::of(from, &p, GIRTH, (7, 1., 1.)).unwrap();
                for t in stations() {
                    let (at, run) = rachis(from.0, from.1, from.2, &p, GIRTH, t);
                    let [on, along, lift] = course.at(t);
                    let off = (at.distance(on), run.distance(along) + lift.distance(from.2));
                    assert!(
                        off.0 < 1e-6 && off.1 < 1e-5,
                        "arch {arch} from {high} m at {lean}°, {t}: {off:?}"
                    );
                }
            }
        }
    }
}

/// A stalk twists about itself and stays where it was: a straight one keeps
/// its line while its blade turns, each frond its own way, and twice as far
/// where the row says twice as much. One that starts against the ground lies
/// on it as it did.
#[test]
fn a_twist_turns_the_blade_and_bends_no_stalk() {
    let from = foot(2., 40.);
    let twisted = |from, key, twist| {
        let p = CanopyParams {
            frond_twist: twist,
            ..stalk(0., 0., 0.)
        };
        Course::of(from, &p, GIRTH, (key, 1., 1.)).unwrap()
    };
    let of = |key, twist| twisted(from, key, twist);
    // How far the blade has turned about the stalk by share `t`.
    let turn = |c: &Course, t: f64| {
        let ([_, run, was], [_, _, now]) = (c.at(0.), c.at(t));
        was.cross(now).dot(run).atan2(was.dot(now))
    };
    let (mut left, mut back, mut most) = (0, 0, 0f64);
    for key in 0..200 {
        let (some, twice) = (of(key, 1.), of(key, 2.));
        for t in stations() {
            let [at, run, _] = twice.at(t);
            let along = from.1 * (0.44 * t);
            assert!(at.distance(from.0 + along) < 1e-9 && run.distance(from.1) < 1e-9);
            let turns = [turn(&some, t), turn(&twice, t)];
            assert!((turns[1] - 2. * turns[0]).abs() < 0.01, "{key}: {turns:?}");
        }
        let (half, end) = (turn(&twice, 0.5), turn(&twice, 1.));
        left += usize::from(end < 0.);
        back += usize::from((end - half) * half < 0.);
        most = most.max(end.abs());
    }
    assert!((70..130).contains(&left), "{left} of 200 end turned left");
    assert!(
        (40..130).contains(&back),
        "{back} of 200 turn back half way"
    );
    assert!((1. ..2.).contains(&most), "{most}");
    for (high, lean) in [(0.001, 40.), (0.001, 80.), (0.1, 130.)] {
        let from = foot(high, lean);
        for key in 0..50 {
            let course = twisted(from, key, 3.5);
            for t in stations() {
                let p = stalk(0., 0., 0.);
                let (at, run) = rachis(from.0, from.1, from.2, &p, GIRTH, t);
                let [on, along, _] = course.at(t);
                let off = (on - at, along.distance(run));
                assert!(
                    off.0.length() < 1e-6 && off.1 < 1e-5,
                    "{high} m, {lean}°, {key}, {t}: {off:?}"
                );
            }
        }
    }
}

/// No bend is cut off: under the heaviest blade the rows allow, the thin end
/// of the stalk hangs straight down and is at rest there.
#[test]
fn the_heaviest_blade_hangs_straight_down() {
    for lean in [5., 70., 150.] {
        let course = Course::of(foot(2., lean), &stalk(0., 50., 0.), GIRTH, (1, 1., 1.)).unwrap();
        for t in stations().filter(|t| *t > 0.8) {
            let [_, run, _] = course.at(t);
            assert!(run.y < -0.999, "{lean}°, {t}: {run:?}");
        }
    }
}

/// A fern's frond opens from its foot: made as a coil of more than two
/// turns, short and with small leaflets, it is the open frond to the bit
/// once its unrolling is behind it, and close to it just before.
#[test]
fn a_frond_unrolls_from_its_foot() {
    let open = stalk(0.156, 0.8, 1.);
    let rolled = CanopyParams {
        frond_unrolling: 0.2,
        ..open
    };
    let of = |p: &CanopyParams, age| Course::of(foot(2., 20.), p, GIRTH, (7, age, 1.)).unwrap();
    let turns = |c: &Course| -> f64 {
        let runs: Vec<Vec3> = (0..=400).map(|i| c.at(i as f64 / 400.)[1]).collect();
        let turn = |w: &[Vec3]| w[0].dot(w[1]).clamp(-1., 1.).acos();
        runs.windows(2).map(turn).sum::<f64>() / std::f64::consts::TAU
    };
    let grown = of(&open, 0.2);
    let (new, half) = (of(&rolled, 0.), of(&rolled, 0.1));
    assert!(turns(&new) > 1.7 && turns(&new) > turns(&half) && turns(&half) > turns(&grown));
    let reach =
        |c: &Course| stations().fold(0f64, |far, t| far.max(c.at(t)[0].distance(foot(2., 20.).0)));
    assert!(reach(&new) < 0.2 * reach(&grown), "{}", reach(&new));
    let size = |c: &Course, t| c.furled(t).map_or(1., |(_, size)| size);
    assert!(size(&half, 0.) == 1. && size(&half, 1.) < 0.31);
    assert!(new.furled(0.5).is_some() && grown.furled(0.5).is_none());
    let (done, nearly) = (of(&rolled, 0.2), of(&rolled, 0.2 - 1e-9));
    for t in stations() {
        assert_eq!(done.at(t), grown.at(t));
        assert!(nearly.at(t)[0].distance(grown.at(t)[0]) < 1e-6);
    }
}

/// With no other cause a frond that unrolls still takes a course, and once
/// open it is the closed form again.
#[test]
fn an_open_frond_of_no_other_cause_takes_no_course() {
    let p = CanopyParams {
        frond_unrolling: 0.2,
        ..stalk(0.156, 0., 0.)
    };
    let of = |age| Course::of(foot(2., 20.), &p, GIRTH, (7, age, 1.));
    assert!(of(0.1).is_some() && of(0.2).is_none() && of(1.).is_none());
}

/// A rolled stalk on the ground is as short as one in the air: the ground
/// turns its pieces and lengthens none.
#[test]
fn a_rolled_frond_at_ground_keeps_its_short_length() {
    let p = CanopyParams {
        rachis_length: 1.,
        frond_unrolling: 0.2,
        ..stalk(0., 0., 0.)
    };
    for (high, lean, age) in [
        (0., 0., 0.),
        (0., 0., 0.12),
        (0.1, 130., 0.05),
        (0.3, 180., 0.1),
    ] {
        let along = |high: f64| {
            let course = Course::of(foot(high, lean), &p, 0.01, (7, age, 1.)).unwrap();
            let points: Vec<Vec3> = (0..=320).map(|i| course.at(i as f64 / 320.)[0]).collect();
            points.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>()
        };
        let (ground, air) = (along(high), along(5.));
        assert!(
            ground < 1.05 * air,
            "{high} m, {lean}°, {age}: {ground} of {air}"
        );
    }
}

/// Leaflets stand on the stalk as it is drawn: where the ground lays a coil
/// down, the direction it gives them is the one the drawn path runs in. In
/// the piece beside a corner, of the path or of its arch, it eases round.
#[test]
fn a_grounded_coils_frame_follows_its_drawn_path() {
    let p = CanopyParams {
        rachis_length: 1.,
        frond_unrolling: 0.2,
        ..stalk(0., 0., 0.)
    };
    let between = |a: Vec3, b: Vec3| a.dot(b).clamp(-1., 1.).acos().to_degrees();
    for (high, lean, age) in [(0., 0., 0.), (0., 0., 0.12), (0.1, 130., 0.05)] {
        let from = foot(high, lean);
        let course = Course::of(from, &p, 0.001, (7, age, 1.)).unwrap();
        let arch = |t: f64| rachis(from.0, from.1, from.2, &p, 0.001, t).1;
        let drawn = |i: usize| {
            let [from, to] = [-0.25, 0.25].map(|by| course.at(middle(i) + by * SHARE)[0]);
            [(to - from).normalized(), arch(middle(i))]
        };
        for i in 0..STEPS {
            let own = drawn(i);
            let beside = [drawn(i.max(1) - 1), drawn((i + 1).min(STEPS - 1))];
            let corner = beside
                .iter()
                .flat_map(|b| [between(b[0], own[0]), between(b[1], own[1])])
                .fold(0., f64::max);
            let off = between(course.at(middle(i))[1], own[0]);
            assert!(
                off < 1. + 0.5 * corner,
                "{high} m, {lean}°, {age}, piece {i}: {off}° off at a corner of {corner}°"
            );
        }
    }
}

/// A split blade's short stalk is rolled whole, however little of the
/// rachis it covers.
#[test]
fn a_split_young_frond_keeps_the_whole_coil() {
    let p = CanopyParams {
        frond_unrolling: 0.2,
        ..stalk(0., 0., 0.)
    };
    let turned = |end: f64| -> f64 {
        let course = Course::of(foot(2., 0.), &p, GIRTH, (7, 0., end)).unwrap();
        let runs: Vec<Vec3> = (0..=400)
            .map(|i| course.at(end * i as f64 / 400.)[1])
            .collect();
        let turn = |w: &[Vec3]| w[0].dot(w[1]).clamp(-1., 1.).acos();
        runs.windows(2).map(turn).sum()
    };
    assert!(
        (turned(0.1) - turned(1.)).abs() < 1e-6,
        "{} {}",
        turned(0.1),
        turned(1.)
    );
}
