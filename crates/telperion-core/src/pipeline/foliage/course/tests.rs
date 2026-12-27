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

/// The two causes act by degree from nothing: at almost none of either the
/// stalk is the arch `leaflet::rachis` draws, in the air, where it meets the
/// ground and where it starts below it.
#[test]
fn course_converges_to_closed_form_at_zero() {
    for arch in [-1., -0.156, 0., 0.156, 1.] {
        for (high, lean) in [(1., 10.), (1., 90.), (0.1, 130.), (0.3, 180.), (-0.2, 40.)] {
            for (sag, wander) in [(1e-9, 0.), (0., 1e-9)] {
                let p = stalk(arch, sag, wander);
                let from = foot(high, lean);
                let course = Course::of(from, &p, GIRTH, (7, 1.)).unwrap();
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

/// No bend is cut off: under the heaviest blade the rows allow, the thin end
/// of the stalk hangs straight down and is at rest there.
#[test]
fn the_heaviest_blade_hangs_straight_down() {
    for lean in [5., 70., 150.] {
        let course = Course::of(foot(2., lean), &stalk(0., 50., 0.), GIRTH, (1, 1.)).unwrap();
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
    let of = |p: &CanopyParams, age| Course::of(foot(2., 20.), p, GIRTH, (7, age)).unwrap();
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
    let of = |age| Course::of(foot(2., 20.), &p, GIRTH, (7, age));
    assert!(of(0.1).is_some() && of(0.2).is_none() && of(1.).is_none());
}
