use super::*;

pub(super) fn fork(r: f64, degrees: f64) -> Curve {
    let point = |centre, radius, along, normal, binormal| CurvePoint {
        centre,
        radius,
        along,
        normal,
        binormal,
        sky_visibility: 1.,
    };
    let run = |first, count, trunk, largest_radius| CurveRun {
        first,
        count,
        trunk,
        largest_radius,
        parent: if trunk { u32::MAX } else { 0 },
        section: None,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dir = Vec3::new(sin, cos, 0.);
    let mut points = vec![
        point(Vec3::ZERO, 0.5, 0., Vec3::Z, Vec3::X),
        point(Vec3::Y * 10., 0.5, 10., Vec3::Z, Vec3::X),
    ];
    for i in 0..=40 {
        let s = i as f64 * 0.1;
        points.push(point(
            Vec3::Y * 3. + dir * s,
            r,
            s + 3.,
            Vec3::Z.cross(dir),
            Vec3::Z,
        ));
    }
    Curve::of_runs(points, vec![run(0, 2, true, 0.5), run(2, 41, false, r)])
}

#[test]
fn fine_exits_have_no_fillet_records() {
    for r in [0.002, 0.025] {
        assert!(fork(r, 45.).fillets.is_empty());
    }
}

#[test]
fn exit_tracks_parent_between_contacts_and_preserves_the_cap() {
    for angle in [25., 45., 90., 120.] {
        let c = fork(0.12, angle);
        let f = &c.fillets[0];
        let parent = Surface {
            search: Default::default(),
            curve: &c,
            run: &c.runs[0],
            points: c.run_points(&c.runs[0]),
        };
        let child = Surface {
            search: Default::default(),
            curve: &c,
            run: &c.runs[1],
            points: c.run_points(&c.runs[1]),
        };
        let at = |s: f64, a: f64| {
            let i = child.points.partition_point(|p| p.along < s).max(1);
            let p = station(&child.points[i - 1], &child.points[i], s);
            child.vertex(&p, a, i)
        };
        assert!(f.valid());
        let mut checked = 0;
        for i in 0..64 {
            let a = TAU * i as f64 / 64.;
            let (m, b) = (f.meridians[i / 2], f.meridians[(i / 2 + 1) % 32]);
            assert!(parent.wall(at(3., a).0).residual < 0.);
            if m[1] < 1. || b[1] < 1. {
                continue;
            }
            let s = if i % 2 == 0 {
                m[0] as f64
            } else {
                (m[0] as f64 + b[0] as f64) * 0.5
            };
            let (x, n) = at(s, a);
            let wall = parent.wall(x);
            let (err, dot) = if i % 2 == 0 {
                (0.001, 0.999)
            } else {
                (0.02, 0.99)
            };
            assert!(
                wall.residual.abs() < 0.12 * err && wall.n.dot(n) > dot,
                "{angle} {i} {} {}",
                wall.residual,
                wall.n.dot(n)
            );
            for j in 1..=10 {
                let d = s + 0.011 * j as f64;
                let (p, n) = at(d, a);
                let turn = at(d, a + 0.0001).0 - p;
                let along = at(d + 0.00001, a).0 - p;
                assert!(turn.cross(along).dot(n) > 0., "fold {angle} {i} {j}");
            }
            checked += 1;
        }
        assert!(checked > 48, "{angle} {checked}");
    }
}

#[test]
fn oversized_buried_ring_is_contained_by_the_parent() {
    let mut c = fork(0.12, 90.);
    c.points[2].radius = 0.6;
    c.fillets.clear();
    c.prepare_fillets(0..2);
    assert!(c.fillets[0].header[5] > 0.);
    let surface = |i| Surface {
        search: Default::default(),
        curve: &c,
        run: &c.runs[i],
        points: c.run_points(&c.runs[i]),
    };
    let (parent, child) = (surface(0), surface(1));
    for j in 0..128 {
        let x = child.vertex(&child.points[0], TAU * j as f64 / 128., 1).0;
        assert!(parent.wall(x).residual < 0.);
    }
}

#[test]
fn periodic_handoff_has_shared_slopes_and_no_overshoot() {
    let mut f = fork(0.12, 90.).fillets.remove(0);
    for (i, m) in f.meridians.iter_mut().enumerate() {
        let theta = i as f64 * TAU / 32.;
        m[11] = (0.5 * (theta * 3. + 0.2).sin()) as f32;
        m[1] = (0.75 + 0.2 * theta.cos()) as f32;
    }
    f.prepare_slopes();
    assert!(f.valid());
    assert_eq!(f.words().count() * 4, 2080);
    let sample = |theta| f.sample(3.62, theta).unwrap().signal;
    for i in 0..32 {
        let theta = i as f64 * TAU / 32.;
        let (left, right) = (sample(theta - 1e-7), sample(theta + 1e-7));
        for (l, r) in [(left.0, right.0), (left.1, right.1)] {
            assert!(l.distance(r) < 1e-5, "{i} {l:?} {r:?}");
        }
        let a = f.meridians[i][11] as f64;
        let b = f.meridians[(i + 1) % 32][11] as f64;
        assert!((sample(theta).0.x - a).abs() < 1e-10);
        for j in 1..16 {
            let x = theta + TAU / 32. * j as f64 / 16.;
            let (g, w) = sample(x);
            assert!((a.min(b)..=a.max(b)).contains(&g.x));
            let lo = sample(x - 1e-6);
            let hi = sample(x + 1e-6);
            assert!((g.y - (hi.0.x - lo.0.x) / 2e-6).abs() < 1e-6);
            assert!((w.y - (hi.1.x - lo.1.x) / 2e-6).abs() < 1e-6);
        }
    }
    f.meridians[0][12] += 1.;
    assert!(!f.valid());
}

#[test]
fn parent_chart_roundtrip_across_the_turn() {
    let mut circle = (0., 0.);
    for theta in [-0.011, TAU + 0.011] {
        for (ds, r) in [(-0.6, 0.35), (0., 0.5), (0.8, 0.75)] {
            let word = parent_chart(ds, theta, r, 0.5);
            assert!(word.is_normal() && word > 0.);
            let code = word.to_bits() - 0x0080_0000;
            let s = ((code >> 11) & 1023) as f64 - 512.;
            let radius = (code >> 21) as f64;
            let angle = (code & 2047) as f64 * TAU / 2048.;
            assert!((0.5 * s / (512. - s.abs()) - ds).abs() < 0.008);
            assert!((0.5 * radius / (511. - radius) - r).abs() < 0.005);
            assert!((angle - theta).cos() > 0.999998);
            circle.0 += angle.cos();
            circle.1 += angle.sin();
        }
    }
    assert!(circle.0 > 5.99 && circle.1.abs() < 1e-6);
}

/// On a flare the bearer's bark fans towards its roots. The skirt reads the
/// bearer's bark where the bearer draws it, or the two reliefs disagree and
/// the join tears.
#[test]
fn a_skirt_on_a_flare_reads_the_bark_the_bearer_draws_there() {
    let mut c = fork(0.12, 90.);
    c.collars = vec![crate::pipeline::surface::buttress::TrunkCollar {
        dir_x: 0.98,
        dir_z: 0.199,
        sharpness: 30.,
        amplitude: 0.3,
        rise: 12.,
    }];
    c.bark_relief = [0.9, 0.9, 0., 0., 0., 0., 0.032];
    c.fillets.clear();
    c.prepare_fillets(0..2);
    let f = &c.fillets[0];
    let [cap, reference] = [f.header[3], f.header[6]].map(f64::from);
    let mut fanned = 0f64;
    for m in f.meridians.iter().filter(|m| m[1] > 0.) {
        let code = m[15].to_bits() - 0x0080_0000;
        let s = ((code >> 11) & 1023) as f64 - 512.;
        let along = cap + reference * s / (512. - s.abs());
        let stored = (code & 2047) as f64 * TAU / 2048.;
        let azimuth = f64::from(m[2]).atan2(f64::from(m[4]));
        let point = CurvePoint {
            centre: Vec3::Y * along,
            along,
            ..c.points[0]
        };
        let (drawn, _) = c.bark_chart(&point, azimuth, true, false);
        assert!((stored - drawn).cos() > 0.99998, "{stored} against {drawn}");
        fanned = fanned.max((drawn - azimuth).abs());
    }
    assert!(fanned > 0.05, "the flare turns the bark, {fanned}");
}

#[test]
fn parent_chart_extremes_survive_the_wire_but_singular_codes_do_not() {
    let f = fork(0.12, 90.).fillets.remove(0);
    let mut words: [u32; Fillet::WORDS] = f.words().collect::<Vec<_>>().try_into().unwrap();
    let first_chart = 8 + 15;
    let bias = 0x0080_0000;
    for (offset, radius, s, r) in [(-1e6, 1e-9, 1, 1), (1e6, 1e6, 1023, 510)] {
        let word = parent_chart(offset, -TAU / 2048., radius, 0.5);
        assert!(word.is_normal() && word.is_sign_positive());
        assert_eq!(word.to_bits(), bias + ((r << 21) | (s << 11) | 2047));
        words[first_chart] = word.to_bits();
        assert_eq!(Fillet::decode(&words).unwrap().meridians[0][15], word);
    }
    // Each of these finite payloads would make one inverse singular
    // or give a zero radius. Reject it before either renderer sees it.
    for payload in [1 << 21, 512 << 11, (511 << 21) | (512 << 11)] {
        words[first_chart] = bias + payload;
        assert!(Fillet::decode(&words).is_none());
    }
    for bad in [1, f32::INFINITY.to_bits(), f32::NAN.to_bits()] {
        words[first_chart] = bad;
        assert!(Fillet::decode(&words).is_none());
    }
}

#[test]
fn stored_collar_support_is_continuous_across_the_wire_and_azimuth_wrap() {
    let f = fork(0.12, 90.).fillets.remove(0);
    let mut words: [u32; Fillet::WORDS] = f.words().collect::<Vec<_>>().try_into().unwrap();
    // Run index followed by the seven header words.
    for tissue in [0_f32, 0.37, 1.] {
        words[5] = tissue.to_bits();
        let stored = Fillet::decode(&words).unwrap();
        assert_eq!(stored.header[4], tissue);
        assert_eq!(stored.meridians, f.meridians);
        let along = f.meridians[0][0] as f64 + 0.4 * f.header[0] as f64;
        let left = stored.sample(along, TAU - 1e-7).unwrap();
        let right = stored.sample(along, 1e-7).unwrap();
        assert!(left.support > 0. && (left.support - right.support).abs() < 1e-5);
        assert!((left.return_at - right.return_at).abs() < 1e-5);
    }
    for bad in [-0.1_f32, 1.001, f32::NAN, f32::INFINITY] {
        words[5] = bad.to_bits();
        assert!(Fillet::decode(&words).is_none());
    }
}

#[test]
fn the_crossing_search_lands_within_reach_in_few_steps() {
    let near = 5e-5;
    let bends: [fn(f64) -> f64; 4] = [
        |s| s - 0.3712,
        |s| (6. * (s - 0.3712)).tanh(),
        |s| (s - 0.3712) * (0.05 + s * s),
        |s| (s - 0.3712).signum(),
    ];
    // Bisection takes 15 on this span.
    for (bend, most) in bends.into_iter().zip([6, 7, 8, 16]) {
        let asked = std::cell::Cell::new(0);
        let at = rise([0., 1.], [bend(0.), bend(1.)], near, |s| {
            asked.set(asked.get() + 1);
            bend(s)
        });
        assert!((at - 0.3712).abs() <= near, "{at}");
        assert!(asked.get() <= most, "{} steps", asked.get());
    }
}
