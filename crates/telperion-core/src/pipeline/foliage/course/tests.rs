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
                let course = Course::of(from, &p, GIRTH, None, 7).unwrap();
                for t in stations() {
                    let (at, run) = rachis(from.0, from.1, from.2, &p, GIRTH, t);
                    let [on, along, _] = course.at(t);
                    let off = (at.distance(on), run.distance(along));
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
        let course = Course::of(foot(2., lean), &stalk(0., 50., 0.), GIRTH, None, 1).unwrap();
        for t in stations().filter(|t| *t > 0.8) {
            let [_, run, _] = course.at(t);
            assert!(run.y < -0.999, "{lean}°, {t}: {run:?}");
        }
    }
}

/// Leaflets joined into one sheet are drawn once for every frond, so the
/// stalk bends below the sheet and keeps the sheet's own arch within it.
#[test]
fn joined_frond_bases_follow_the_stalk_course() {
    let (from, sheet) = (foot(1., 30.), 0.4);
    let own = |[_, run, face]: [Vec3; 3], v: Vec3| {
        Vec3::new(v.dot(run), v.dot(face), v.dot(run.cross(face)))
    };
    for arch in [-0.3, 0., 0.3] {
        let still = stalk(arch, 0., 0.);
        let mean = |t: f64| {
            let (at, run) = rachis(from.0, from.1, from.2, &still, GIRTH, t);
            [at, run, (from.2 - run * run.dot(from.2)).normalized()]
        };
        let course = Course::of(from, &stalk(arch, 2., 4.), GIRTH, Some(sheet), 3).unwrap();
        let (end, was) = (course.at(1.), mean(1.));
        assert!(end[0].distance(was[0]) > 0.03, "the petiole is not bent");
        for t in stations().filter(|t| *t >= sheet) {
            let stood = own(end, course.at(t)[0] - end[0]);
            let drawn = own(was, mean(t)[0] - was[0]);
            assert!(
                stood.distance(drawn) < 1e-9,
                "{arch} {t}: {stood:?} {drawn:?}"
            );
        }
    }
}
