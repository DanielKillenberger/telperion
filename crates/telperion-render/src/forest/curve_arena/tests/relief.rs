use super::*;
use telperion_core::surface::CambialSite;

#[test]
fn parenchyma_gpu_raises_only_the_scar_face() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut curve = synthetic_curve(2, 0.5, true);
    for pt in &mut curve.points {
        pt.centre = Vec3::new(0., pt.along, 0.);
        pt.radius = 0.5;
    }
    curve.sites.push(CambialSite {
        first: 0,
        direction: [1., 0., 0.],
        along: 2.5,
        span: 0.3,
        amplitude: 0.2,
        sharpness: 8.,
        fold: 0.2,
    });
    for full in [false, true] {
        let (pts, segs) = super::super::pack::pack_tree_curve(&curve, full, &[]);
        let end = segs.last().unwrap().p0 as usize + 2;
        // The old landmark list left 75 mm gaps. Across this 0.6 m
        // scar the revised chord budget calls for steps below 15 mm.
        for pair in pts[..end].windows(2) {
            let a = CurvePoint::unpack(&pair[0]).along;
            let b = CurvePoint::unpack(&pair[1]).along;
            if a < 2.7999 && b > 2.2001 {
                assert!(b > a && b - a < 0.015, "{a}..{b}");
            }
        }
        assert!(pts[..end]
            .iter()
            .any(|pt| (CurvePoint::unpack(pt).along - 2.5).abs() < 1e-6));
    }
    let raw = vertices(&gpu, &curve);
    let mut lo = 0f32;
    let mut hi = 0f32;
    for v in bytemuck::cast_slice::<_, f32>(&raw).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        assert!(v[..9].iter().all(|f| f.is_finite()));
        lo = lo.min(v[0]);
        hi = hi.max(v[0]);
    }
    assert!(
        (hi - 0.7).abs() < 0.035 && (lo + 0.5).abs() < 0.035,
        "{lo}..{hi}"
    );
}

fn vertices(gpu: &Gpu, curve: &Curve) -> Vec<u8> {
    surfaced(gpu, curve, false)
}

fn surfaced(gpu: &Gpu, curve: &Curve, detail: bool) -> Vec<u8> {
    surfaced_from(gpu, curve, detail, if detail { 0.6 } else { 8. }, |_, _| ())
}

/// Surfaced for an eye `away` metres from the axis, once `dressed`.
fn surfaced_from(
    gpu: &Gpu,
    curve: &Curve,
    detail: bool,
    away: f64,
    dressed: impl Fn(&mut ForestCurveArena, &mut ForestGpuTable),
) -> Vec<u8> {
    let mut arena = ForestCurveArena::new(gpu);
    let mut table = ForestGpuTable::new(&gpu.device.limits());
    push_dummy_tree_row(
        &mut table,
        0,
        Bounds {
            min: Vec3::new(-1., 0., -1.),
            max: Vec3::new(1., 5., 1.),
        },
    );
    let span = if detail {
        table.trees_mut()[0].wind_meta[3] = 1.;
        let (pts, segs) = pack_detail_tree_curve(curve, &[]);
        arena.push_packed(Some(gpu), 0, &pts, &segs, Default::default())
    } else {
        arena.push_curve(Some(gpu), 0, curve, false)
    }
    .unwrap()
    .unwrap();
    dressed(&mut arena, &mut table);
    table.sync(gpu);
    let camera = Camera {
        position: Vec3::new(0., 2., away),
        target: Vec3::new(0., 2., 0.),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.,
    };
    // The close bud can exceed the initial two-ring estimate. Mirror
    // the renderer's feedback redraw before examining emitted vertices.
    let mut redraws = 0;
    let tris = loop {
        arena
            .prepare_selected(
                gpu,
                &table,
                &[(span, false, 100.)],
                1,
                &camera,
                (1920, 1080),
                true,
            )
            .unwrap();
        let mut encoder = gpu.encoder(&Default::default());
        arena.clear_cursor(&mut encoder);
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            arena.dispatch(&mut pass);
        }
        arena.finish(&mut encoder);
        gpu.submit([encoder.finish()]);
        arena.submitted();
        let (tris, grow) = arena.read_drawn_triangles_blocking(gpu).unwrap();
        if !grow {
            break tris;
        }
        redraws += 1;
        assert!(redraws <= 2);
    };
    assert!(tris > 0);
    let (vb, ib, indirect, _) = arena.draw_targets(false).next().unwrap();
    let args: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(gpu, indirect, 32));
    assert_eq!(args[0], args[6]);
    assert_eq!(u64::from(args[0]), u64::from(tris) * 3);
    let count = args[5];
    if detail {
        let bytes = read_buffer_head(gpu, ib, 4 * u64::from(args[0]));
        let mut used = vec![false; count as usize];
        for &index in bytemuck::cast_slice::<_, u32>(&bytes) {
            used[(index - args[7]) as usize] = true;
        }
        assert!(used.iter().all(|&v| v));
    }
    read_buffer_head(gpu, vb, u64::from(count) * FOREST_WOOD_VERTEX_FLOATS * 4)
}

/// A trunk gets more sides as the eye comes nearer. The corners of its rings
/// stay where they were or slide on: none is anywhere another was not close
/// by. So too where furrowed bark comes onto the mesh, and on a carved trunk
/// above its carving, at a span's ends and between them.
#[test]
fn a_nearer_trunk_gains_corners_and_shifts_none() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let ridge = 0.04;
    // Where vertices four pixels apart are a ridge apart.
    let set_in = ridge * 540.0 / (0.5 * FIELD_OF_VIEW.to_radians()).tan() / 4.0;
    let smooth = |_: &mut ForestCurveArena, _: &mut ForestGpuTable| ();
    let furrowed = |_: &mut ForestCurveArena, table: &mut ForestGpuTable| {
        let tree = &mut table.trees_mut()[0];
        tree.bark_relief_a = [1.0, 1.0, 0.0, 0.0];
        tree.bark_relief_b = [0.0, 0.0, 1.0, ridge as f32];
    };
    let carved = |arena: &mut ForestCurveArena, _: &mut ForestGpuTable| {
        arena.bands[0] = [0.0, 1.0, 2.0, 1.0];
    };
    let both = |arena: &mut ForestCurveArena, table: &mut ForestGpuTable| {
        furrowed(arena, table);
        carved(arena, table);
    };
    comes_near(
        &gpu,
        "smooth",
        &[0., 5.],
        [200.0, 3.0, 0.97],
        (4, 0.02),
        smooth,
    );
    let sets_in = [1.05 * set_in, 0.8 * set_in, 0.997];
    comes_near(&gpu, "furrowed", &[0., 5.], sets_in, (3, 0.02), furrowed);
    comes_near(&gpu, "carved", &[5.], [200.0, 3.0, 0.97], (4, 0.02), carved);
    // Four metres up it stays in view so far.
    let doubles = [0.75 * set_in, 0.52 * set_in, 0.99];
    comes_near(&gpu, "both", &[4.], doubles, (2, 0.002), both);
}

/// Walks up to a trunk by a share of the way at a time and holds its rings at
/// the heights `rings`; at last they have `gained` times the corners, and none
/// ever moved `far`.
fn comes_near(
    gpu: &Gpu,
    name: &str,
    rings: &[f32],
    [from, to, by]: [f64; 3],
    (gained, far): (usize, f32),
    dressed: impl Fn(&mut ForestCurveArena, &mut ForestGpuTable),
) {
    let mut curve = synthetic_curve(3, 0.5, true);
    for (pt, (y, radius)) in curve
        .points
        .iter_mut()
        .zip([(0., 0.5), (3., 0.5), (5., 0.4)])
    {
        pt.centre = Vec3::new(0., y, 0.);
        pt.along = y;
        pt.radius = radius;
    }
    curve.bark_relief = [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.04];
    let corners = |away: f64| -> Vec<[f32; 3]> {
        bytemuck::cast_slice::<_, f32>(&surfaced_from(gpu, &curve, false, away, &dressed))
            .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
            .map(|v| [v[0], v[1], v[2]])
            .filter(|v| rings.iter().any(|y| (v[1] - y).abs() < 0.01))
            .collect()
    };
    let furthest = |of: &[[f32; 3]], from: &[[f32; 3]]| {
        let apart = |a: &[f32; 3], b: &[f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>();
        let nearest = |a| from.iter().map(|b| apart(a, b)).fold(f32::MAX, f32::min);
        of.iter().map(nearest).fold(0.0, f32::max).sqrt()
    };
    let mut away = from;
    let mut before = corners(away);
    let first = before.len();
    while away > to {
        away *= by;
        let now = corners(away);
        let moved = furthest(&now, &before).max(furthest(&before, &now));
        assert!(moved < far, "{name}: a corner moved {moved} m at {away} m");
        before = now;
    }
    let last = before.len();
    assert!(last >= gained * first, "{name}: {first} to {last} corners");
}

#[test]
fn forest_filleted_exit_accepts_parent_normal_at_weld() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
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
    let mut pts = vec![
        point(Vec3::ZERO, 0.5, 0., Vec3::Z, Vec3::X),
        point(Vec3::Y * 4., 0.5, 4., Vec3::Z, Vec3::X),
    ];
    for x in [0., 0.5, 1.] {
        pts.push(point(Vec3::new(x, 2., 0.), 0.12, 2. + x, Vec3::Y, Vec3::Z));
    }
    let runs = vec![run(0, 2, true, 0.5), run(2, 3, false, 0.12)];
    let c = Curve::of_runs(pts.clone(), runs.clone());
    assert_eq!(c.fillets.len(), 1);
    let raw = vertices(&gpu, &c);
    let at = bytemuck::cast_slice::<_, f32>(&raw)
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .find(|v| {
            let ([s, angle, r], _, _) = charts(v);
            r > 0. && r < 0.2 && (s - 2.5).abs() < 1e-5 && angle.abs() < 1e-5
        })
        .unwrap();
    let (child, parent, w) = charts(at);
    assert_eq!(w, 1.);
    assert!(
        (child[2] - 0.12 / (std::f32::consts::PI / 13.).cos().sqrt()).abs() < 0.0002,
        "{child:?} {parent:?} {at:?}"
    );
    assert!((parent[0] - at[1]).abs() < 0.002);
    assert!((parent[1] - std::f32::consts::FRAC_PI_2).abs() < 0.002);
    assert!((parent[2] - 0.5).abs() < 0.002);
    assert!(
        (at[0] - 0.5).abs() < 0.00012 && at[1] > 2.14 && at[3] > 0.999,
        "{at:?}"
    );

    // A collar without any healed wounds still carries real tissue.
    assert_eq!(at[10].to_bits() >> 24, 0);
    let mut stored = c.clone();
    stored.fillets[0].header[4] = 0.75;
    let covered = vertices(&gpu, &stored);
    assert!(bytemuck::cast_slice::<_, f32>(&covered)
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .any(|v| charts(v).2 == 1. && v[10].to_bits() >> 24 == 95));

    // High in the canopy the old 11-bit mantissa could collapse two
    // nearby rings to the same row. Exercise the actual GPU encoder.
    let shift = 18.0033;
    for pt in &mut pts {
        pt.along += shift;
    }
    let shifted = Curve::of_runs(pts, runs);
    let raw = vertices(&gpu, &shifted);
    let row = bytemuck::cast_slice::<_, f32>(&raw)
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .find(|v| {
            (v[0] - at[0]).abs() < 1e-4
                && (v[1] - at[1]).abs() < 1e-4
                && v[2].abs() < 1e-5
                && charts(v).2 == 1.
        })
        .unwrap();
    assert!((charts(row).0[0] - (2.5 + shift as f32)).abs() <= 0.00025);
}

// Mirror the vertex-stage decode for wood readback. Ordinary vertices
// and felling faces retain their original chart verbatim.
fn charts(v: &[f32]) -> ([f32; 3], [f32; 3], f32) {
    if v[8] < 8589934592.0 {
        return ([v[6], v[7], v[8]], [0.; 3], 0.);
    }
    assert!(v[6..=8].iter().all(|x| x.is_normal()));
    let code = v[8].to_bits() - 0x50000000;
    let chart = |word: f32, r: u32| {
        let bits = word.to_bits() - 0x00800000;
        let along = f32::from_bits(0x3f800000 + ((bits >> 11) << 8)) - 1.;
        let turn = (bits & 2047) as f32 * (std::f32::consts::TAU / 2048.);
        [along, turn, 0.3 * r as f32 / (4095 - r) as f32]
    };
    (
        chart(v[6], code & 4095),
        chart(v[7], (code >> 12) & 4095),
        (code >> 24) as f32 / 31.,
    )
}

#[test]
fn storage_lip_carries_maturity_without_setting_the_hinge() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut curve = synthetic_curve(2, 0.5, true);
    for pt in &mut curve.points {
        pt.centre = Vec3::new(0., pt.along, 0.);
        pt.radius = 0.5;
    }
    curve.sites.push(CambialSite {
        first: 0,
        direction: [1., 0., 0.],
        along: 2.5,
        span: 0.3,
        amplitude: 0.1,
        sharpness: 8.,
        fold: 0.02,
    });
    let raw = vertices(&gpu, &curve);
    let mut peak = 0;
    for v in bytemuck::cast_slice::<_, f32>(&raw).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        let code = v[10].to_bits() >> 24;
        assert!(code <= 96);
        peak = peak.max(code);
        if (v[6] - 2.5).abs() >= 0.3 {
            assert_eq!(code, 0);
        }
    }
    assert_eq!(peak, 95);
}

#[test]
fn aerial_round_section_matches_analytic_cpu_profile_on_forest_device() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    // A horizontal emergence exposes the entire vertical section to the oval
    // rule. A vertical drop alone would hide a mistaken surface-root flag.
    let mut curve = synthetic_curve(2, 0.12, false);
    curve.runs[0].root = true;
    curve.runs[0].aerial = true;
    for (i, p) in curve.points.iter_mut().enumerate() {
        p.centre = Vec3::new(i as f64 - 0.5, 2., 0.);
        p.radius = 0.12;
        p.along = i as f64;
        p.normal = Vec3::Y;
        p.binormal = Vec3::Z;
    }
    let raw = vertices(&gpu, &curve);
    let mut checked = 0;
    for v in bytemuck::cast_slice::<_, f32>(&raw).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        if v[8] <= 0. {
            continue;
        }
        let (s, c) = v[7].sin_cos();
        // Forest adjusts the polygon radius for its side count. Compare
        // against that radius in the same bark chart as the emitter.
        assert!(
            (v[8] - 0.12).abs() < 0.01 && (v[1] - 2. - v[8] * c).hypot(v[2] - v[8] * s) < 0.001
        );
        assert!(v[4] * c + v[5] * s >= 0.999);
        checked += 1;
    }
    assert!(checked >= 6);
}

#[test]
fn elliptical_surface_root_keeps_constant_perimeter_chart_radius_around_ring() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    // Horizontal exposed surface root at y=0.20 with r=0.24 has strong elliptical flattening
    // (`a = (r - y)/0.6 = 0.0667`, ~3.6:1 aspect ratio, `load_factor > 10`).
    // Its 3D cross-section must be strongly elliptical while its emitted bark chart radius
    // equals the constant perimeter-equivalent `base_r * perim_scale` around the entire ring
    // (never multiplying `oval_scale` twice).
    let mut curve = synthetic_curve(2, 0.24, false);
    curve.runs[0].root = true;
    curve.runs[0].aerial = false;
    for (i, p) in curve.points.iter_mut().enumerate() {
        p.centre = Vec3::new(i as f64 - 0.5, 0.20, 0.);
        p.radius = 0.24;
        p.along = i as f64;
        p.normal = Vec3::Y;
        p.binormal = Vec3::Z;
    }
    let raw = vertices(&gpu, &curve);
    let mut chart_radii = Vec::new();
    let mut geom_radii = Vec::new();
    for v in bytemuck::cast_slice::<_, f32>(&raw).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        if v[8] > 0.0 && (v[6] - 0.0).abs() < 1e-4 {
            chart_radii.push(v[8]);
            geom_radii.push((v[1] - 0.20).hypot(v[2]));
        }
    }
    assert!(
        chart_radii.len() >= 8,
        "expected full ring of elliptical root vertices"
    );
    let min_g = geom_radii.iter().copied().fold(f32::INFINITY, f32::min);
    let max_g = geom_radii.iter().copied().fold(0.0f32, f32::max);
    assert!(
        max_g > min_g * 1.5,
        "fixture must be strongly elliptical (min_g={min_g}, max_g={max_g})"
    );
    let min_r = chart_radii.iter().copied().fold(f32::INFINITY, f32::min);
    let max_r = chart_radii.iter().copied().fold(0.0f32, f32::max);
    assert!(
        (max_r - min_r) < 1e-4 && min_r < 0.22,
        "elliptical root chart radius must stay constant around one ring (min={min_r}, max={max_r})"
    );

    // Continuity across the circular->elliptical onset (`y = 0.096` for `r = 0.24`):
    // chart radius must transition smoothly from `0.24` without jumping by the polygon `r_match` factor.
    let ring_chart_r = |y: f64| -> f32 {
        let mut c = synthetic_curve(2, 0.24, false);
        c.runs[0].root = true;
        c.runs[0].aerial = false;
        for (i, p) in c.points.iter_mut().enumerate() {
            p.centre = Vec3::new(i as f64 - 0.5, y, 0.);
            p.radius = 0.24;
            p.along = i as f64;
            p.normal = Vec3::Y;
            p.binormal = Vec3::Z;
        }
        let bytes = vertices(&gpu, &c);
        bytemuck::cast_slice::<_, f32>(&bytes)
            .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
            .find(|v| v[8] > 0.0 && v[6].abs() < 1e-4)
            .unwrap()[8]
    };
    let r_round = ring_chart_r(0.095);
    let r_onset = ring_chart_r(0.097);
    assert!(
        (r_round - 0.24).abs() < 1e-4 && (r_round - r_onset).abs() < 0.002,
        "surface-root chart radius must stay continuous across elliptical onset (round={r_round}, onset={r_onset})"
    );
}

#[test]
fn shoot_links_match_the_bearer_normal_and_end_in_a_closed_bud_on_device() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let point = |centre, radius, along, normal, binormal| CurvePoint {
        centre,
        radius,
        along,
        normal,
        binormal,
        sky_visibility: 1.,
    };
    let points = vec![
        point(Vec3::Y * 1.9, 0.02, 1.9, Vec3::Z, Vec3::X),
        point(Vec3::Y * 2.1, 0.02, 2.1, Vec3::Z, Vec3::X),
        point(Vec3::Y * 2., 0.004, 2., Vec3::Y, Vec3::Z),
        point(Vec3::new(0.10, 2., 0.), 0.004, 2.1, Vec3::Y, Vec3::Z),
        // About 2.6 px at this camera. The error-scaled neck used to
        // collapse to a disc and disagree with the Forest meridian.
        point(Vec3::Y * 2., 0.001, 2., Vec3::Y, -Vec3::Z),
        point(Vec3::new(-0.10, 2., 0.), 0.001, 2.1, Vec3::Y, -Vec3::Z),
    ];
    let stem = CurveRun {
        first: 0,
        count: 2,
        trunk: true,
        parent: u32::MAX,
        largest_radius: 0.02,
        root: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        section: None,
    };
    let branch = CurveRun {
        first: 2,
        trunk: false,
        parent: 0,
        largest_radius: 0.004,
        ..stem
    };
    let small = CurveRun {
        first: 4,
        largest_radius: 0.001,
        ..branch
    };
    let curve = Curve::of_runs(points, vec![stem, branch, small]);
    let bytes = surfaced(&gpu, &curve, true);
    let vertices =
        bytemuck::cast_slice::<_, f32>(&bytes).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize);
    // Compare the same meridian on both devices' sweeps. Forest uses
    // fewer sides and compensates the circumradius for the projected area.
    let mut family = Preset::SilverBirch.parameters();
    family.age = 5.;
    let mut tree = mesh::drawn(&family).unwrap();
    tree.foliage.instances = Default::default();
    tree.curve = curve;
    tree.bounds = tree.curve.bounds().unwrap();
    let mut hero = crate::Renderer::new(gpu.clone(), crate::STILL_FORMAT);
    hero.submit(&tree).unwrap();
    let camera = Camera {
        position: Vec3::new(0., 2., 0.6),
        target: Vec3::new(0., 2., 0.),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.,
    };
    crate::render(&mut hero, &camera, 1920, 1080).unwrap();
    let (hero_vertices, _, _) = hero.curve_mesh().unwrap();
    let meridian = |v: &[f32]| v[0] > 0.075 && v[1] > 2. && v[2].abs() < 1e-6;
    let mut compared = 0;
    for v in vertices.clone().filter(|v| meridian(v)) {
        let h = hero_vertices
            .chunks_exact(10)
            .find(|h| meridian(h) && (v[0] - h[0]).abs() < 1e-6)
            .unwrap();
        assert!((v[1] - h[1]).abs() < 0.00025);
        assert!(v[3] * h[3] + v[4] * h[4] + v[5] * h[5] > 0.999);
        compared += 1;
    }
    assert!(compared >= 9);
    for (x, radius) in [(-0.0964, 0.00074), (-0.0982, 0.00108)] {
        for mut sweep in [vertices.clone(), hero_vertices.chunks_exact(10)] {
            assert!(
                sweep.any(|v| (v[0] - x).abs() < 1e-6
                    && v[1] > 2.
                    && v[2].abs() < 1e-6
                    && (v[1] - 2. - radius).abs() < 0.00013
                    && v[4] > 0.999),
                "missing tangent at {x}"
            );
        }
    }
    assert!(vertices.clone().any(|v| v[1] > 2.004
        && (v[0] - 0.02).abs() < 0.0005
        && v[3] > 0.99
        && charts(v).2 > 0.95));
    assert!(vertices
        .clone()
        .any(|v| v[0] > 0.097 && v[0] < 0.1 && v[3] > 0.3 && v[4] > 0.3));
    // A narrower collar, a full bud shoulder, then a rounded apex.
    assert!(vertices
        .clone()
        .any(|v| v[0] > 0.090 && v[0] < 0.099 && (v[1] - 2.).hypot(v[2]) > 0.00415));
    assert!(vertices
        .clone()
        .any(|v| v[0] > 0.098 && v[0] < 0.1 && (v[1] - 2.).hypot(v[2]) < 0.0025));
    assert!(vertices
        .clone()
        .any(|v| v[0] == 0.1 && v[1] == 2. && v[2] == 0. && v[3] > 0.999));
}

#[test]
fn shoot_links_keep_sapling_buttresses_on_device() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut tree = synthetic_curve(3, 0.020, true);
    for (i, p) in tree.points.iter_mut().enumerate() {
        p.along = [0., 0.22, 0.45][i];
        p.centre = Vec3::Y * p.along;
        p.normal = Vec3::X;
        p.binormal = -Vec3::Z;
    }
    tree.collars.push(telperion_core::surface::TrunkCollar {
        dir_x: 1.,
        dir_z: 0.,
        sharpness: 8.,
        amplitude: 0.006,
        rise: 0.18,
    });
    let raw = surfaced(&gpu, &tree, true);
    let verts =
        bytemuck::cast_slice::<_, f32>(&raw).chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize);
    assert!(
        verts.clone().any(|v| v[1] == 0. && v[0] > 0.024),
        "root rib lost"
    );
    assert!(
        verts
            .clone()
            .any(|v| v[1] > 0.44 && v[1] < 0.45 && v[4] > 0.3),
        "tip lost"
    );
    assert!(verts
        .into_iter()
        .all(|v| v[..6].iter().all(|x| x.is_finite())));
}

#[test]
fn independent_stems_keep_their_downhill_ring_on_device() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    // At x = 0.4 m the ground drops by 48 mm. Use vertical stems so
    // every vertex of the start ring must be exactly at the local height.
    for radius in [0.012, 0.06] {
        let mut curve = synthetic_curve(2, radius, true);
        for point in &mut curve.points {
            point.centre = Vec3::new(0., point.along, -7.);
            point.binormal = -Vec3::Z;
        }
        let mut cane = curve.runs[0];
        cane.first = 2;
        cane.trunk = false;
        curve.runs.push(cane);
        curve.points.extend_from_within(..2);
        for p in &mut curve.points[2..] {
            p.centre = p.centre + Vec3::new(0.4, -0.048, 0.);
        }
        if radius < 0.025 {
            assert_ne!(curve.shoot_links()[1] & 0x80000000, 0);
        }
        for detail in [false, true] {
            let raw = surfaced(&gpu, &curve, detail);
            let mut ring = 0;
            for v in bytemuck::cast_slice::<_, f32>(&raw)
                .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
            {
                if v[0] > 0.2 && v[6].abs() < 0.0001 {
                    assert!(
                        (v[1] + 0.048).abs() < 0.001,
                        "{detail} {radius} {:?}",
                        &v[..9]
                    );
                    ring += 1;
                }
            }
            assert!(ring >= 3, "{detail} {radius}");
        }
    }
}
