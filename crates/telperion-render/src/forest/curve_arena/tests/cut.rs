//! A felled tree's cut as `forest_curve.wgsl` emits it
//! (`forest-physical-felling`): level through a leaning trunk.
use super::*;
use telperion_core::tree::CutTool;

/// The bit of a vertex's limb word that turns it with the fallen tree
/// (`forest_fell.wgsl`).
const FELL_HINGED: u32 = 0x8000_0000;
const CUT: f32 = 0.6;
/// What marks a vertex on a sawn end's face or rim (`chart.wgsl`).
const SAWN_FLUSH: u32 = 126;
/// A stump's wood ends this far under the cut (`FELL_STUMP_GAP`).
const STUMP_GAP: f32 = 1e-4;

/// A trunk through `centres`, each point's ring square to the span that
/// reaches it.
fn trunk(centres: &[Vec3]) -> Curve {
    let mut along = 0.0;
    let point = |(k, &centre): (usize, &Vec3)| {
        let span = centres[k.max(1)] - centres[k.max(1) - 1];
        along += if k == 0 { 0.0 } else { span.length() };
        CurvePoint {
            centre,
            radius: 0.2 - 0.02 * k as f64,
            along,
            normal: Vec3::new(span.y, -span.x, 0.0).normalized(),
            binormal: -Vec3::Z,
            sky_visibility: 1.0,
        }
    };
    Curve {
        points: centres.iter().enumerate().map(point).collect(),
        runs: vec![CurveRun {
            first: 0,
            count: centres.len() as u32,
            largest_radius: 0.2,
            trunk: true,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
        }],
        height: 3.0,
        ..Curve::default()
    }
}

/// The saw goes through level: the stump's face and the fallen tree's butt
/// are the same ring in the cut's plane, whether the trunk leans 27 degrees
/// all the way up or bends upright just over the cut.
#[test]
fn a_trunks_cut_faces_are_level_and_meet() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let at = |x: f64, y: f64| Vec3::new(x, y, 0.0);
    let leaning = [at(0.0, 0.0), at(0.5, 1.0), at(1.0, 2.0), at(1.5, 3.0)];
    let bent = [at(0.0, 0.0), at(0.5, 1.0), at(0.5, 2.0)];
    for centres in [&leaning[..], &bent[..]] {
        cut_faces_are_level_and_meet(&gpu, &trunk(centres));
    }
}

/// A carving on a leaning trunk is cut around the trunk where it stands,
/// not around the vertical through its foot (gift review S1): the packed
/// trunk's axis at 1.5 m is half way between its 1 m and 2 m centres.
#[test]
fn a_leaning_trunks_axis_is_read_from_its_packed_curve() {
    let at = |x: f64, y: f64| Vec3::new(x, y, 0.0);
    let leaning = trunk(&[at(0.0, 0.0), at(0.5, 1.0), at(1.0, 2.0), at(1.5, 3.0)]);
    let (points, segments) = pack_detail_tree_curve(&leaning, &[0]);
    let line = trunk_line(&points, &segments);
    assert!(line.len() >= 4, "{line:?}");
    let axis = crate::carving::axis_at(&line, 1.5);
    assert!(
        (axis[0] - 0.75).abs() < 1e-4 && axis[1].abs() < 1e-4,
        "{axis:?}"
    );
    assert_eq!(crate::carving::axis_at(&line, -1.0), [0.0, 0.0]);
    assert_eq!(crate::carving::axis_at(&line, 9.0), [1.5, 0.0]);
    assert_eq!(crate::carving::axis_at(&[], 1.0), [0.0, 0.0]);
}

/// The vertices the tessellator emits for `trunk` cut at `cut` and a
/// hundredth of a radian into its fall toward +x.
fn felled(gpu: &Gpu, trunk: &Curve, cut: f32) -> Vec<f32> {
    let (points, segments) = pack_detail_tree_curve(trunk, &[0]);
    emitted(gpu, &points, &segments, cut)
}

/// As `felled`, of a tree that is packed already.
fn emitted(
    gpu: &Gpu,
    points: &[CurvePointGpu],
    segments: &[CurveSegmentGpu],
    cut: f32,
) -> Vec<f32> {
    let limits = gpu.device.limits();
    let (page, span) = paged(gpu, 0, points, segments);
    let bounds = Bounds {
        min: Vec3::new(-1.0, 0.0, -1.0),
        max: Vec3::new(2.5, 3.0, 1.0),
    };
    let mut table = ForestGpuTable::new(&limits);
    push_dummy_tree_row(&mut table, 0, bounds);
    table.trees_mut()[0].fell = [0.0, -1.0, 0.01, cut];
    table.sync(gpu);
    let mut arena = ForestCurveArena::new(gpu);
    let view = Camera {
        position: Vec3::new(0.5, 1.0, 5.0),
        target: Vec3::new(0.5, 1.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    arena
        .prepare_selected_with_detail(
            gpu,
            &table,
            &[],
            &[(span, 25.0)],
            std::slice::from_ref(&page),
            7,
            1,
            &view,
            (1920, 1080),
            true,
            true,
            false,
        )
        .expect("prepared");
    let mut encoder = gpu.encoder(&Default::default());
    arena.clear_cursor(&mut encoder);
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        arena.dispatch(&mut pass);
    }
    arena.finish(&mut encoder);
    gpu.submit([encoder.finish()]);
    arena.submitted();
    let _ = arena.read_drawn_triangles_blocking(gpu).expect("drawn");
    let (vertices, _, args, _) = arena.draw_targets(false).next().expect("a target");
    let args: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(gpu, args, 32));
    let bytes = u64::from(args[5]) * FOREST_WOOD_VERTEX_FLOATS * 4;
    let raw = read_buffer_head(gpu, vertices, bytes);
    bytemuck::cast_slice(&raw).to_vec()
}

/// The vertices of a cut's face, the stump's or the fallen tree's: a face's
/// carry their radius negated.
fn face(floats: &[f32], hinged: bool) -> Vec<[f32; 3]> {
    floats
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .filter(|v| v[8] < 0.0 && (v[10].to_bits() & FELL_HINGED != 0) == hinged)
        .map(|v| [v[0], v[1], v[2]])
        .collect()
}

fn cut_faces_are_level_and_meet(gpu: &Gpu, trunk: &Curve) {
    let floats = felled(gpu, trunk, CUT);
    let (stump, butt) = (face(&floats, false), face(&floats, true));
    assert!(
        stump.len() >= 8,
        "the stump's face: {} vertices",
        stump.len()
    );
    assert_eq!(stump.len(), butt.len(), "one ring, cut in two");
    for (low, high) in stump.iter().zip(&butt) {
        assert!((low[1] - (CUT - STUMP_GAP)).abs() < 1e-6, "stump {low:?}");
        assert!((high[1] - CUT).abs() < 1e-6, "butt {high:?}");
        let apart = (low[0] - high[0]).hypot(low[2] - high[2]);
        assert!(apart < 1e-4, "the faces part by {apart} m");
    }
    // The bark's relief stays off the mesh at both rims, or it would stand
    // clear of the face it meets; away from the cut the mesh carries it all.
    let mut rims = [0; 2];
    for v in floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        let (held, off) = (v[4].to_bits() & 127, (v[1] - CUT).abs());
        if v[8] > 0.0 && off < 2.0 * STUMP_GAP {
            assert_eq!(held, 127, "a rim's vertex {v:?}");
            rims[usize::from(v[10].to_bits() & FELL_HINGED != 0)] += 1;
        }
        assert!(off < 0.081 || held == 0, "off the cut {v:?}");
    }
    assert!(rims.iter().all(|&n| n >= 8), "rims of {rims:?} vertices");
    // A level cut through a leaning trunk is longer the way it leans.
    let wide = |axis: usize| {
        let (low, high) = stump.iter().fold((f32::MAX, f32::MIN), |(low, high), v| {
            (low.min(v[axis]), high.max(v[axis]))
        });
        high - low
    };
    assert!(wide(0) > 1.05 * wide(2), "{} by {} m", wide(0), wide(2));
}

/// A cut the fall makes at the top of the trunk's last span leaves the whole
/// trunk as the stump, closed by its face at that height, and no wood of it
/// turns; the same trunk cut inside that span has no wood drawn over the
/// cut, which is why `Fall::begin` never asks for it.
#[test]
fn a_cut_at_the_trunks_top_leaves_the_whole_trunk_a_closed_stump() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let at = |x: f64, y: f64| Vec3::new(x, y, 0.0);
    let bent = trunk(&[at(0.0, 0.0), at(0.5, 1.0), at(0.5, 2.0)]);
    let hinged = |floats: &[f32]| {
        let vertices = floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize);
        vertices
            .filter(|v| v[10].to_bits() & FELL_HINGED != 0)
            .count()
    };
    let top = felled(&gpu, &bent, 2.0);
    let stump = face(&top, false);
    assert!(
        stump.len() >= 8,
        "the stump's face: {} vertices",
        stump.len()
    );
    for v in &stump {
        assert!((v[1] - (2.0 - STUMP_GAP)).abs() < 1e-6, "stump {v:?}");
    }
    assert_eq!(hinged(&top), 0, "nothing of the trunk is over its top");
    // The defect the fall steers clear of: half a metre of trunk is gone.
    let inside = felled(&gpu, &bent, 1.5);
    assert!(face(&inside, false).len() >= 8);
    assert_eq!(hinged(&inside), 0, "the last span has no span to draw it");
}

/// The tessellator draws the wood between the cut and the top of the span
/// that crosses it from the trunk's next span, so no cut may cross a
/// trunk's last one. `Fall::begin` holds that for every shipped family,
/// sapling to old tree, at either detail, with its root collars or without
/// them, wherever the caller asks for the cut; and both details saw the
/// same trunk, so a tree's Hero is cut where its forest curve is.
#[test]
fn no_cut_crosses_a_grown_trunks_last_span() {
    use crate::forest::felling::{Fall, FellShape};
    use telperion_core::params;
    const TRUNK: u32 = 2;
    const SURFACE_ROOT: u32 = 8;
    let coarse = Detail {
        min_wood_radius: 0.014,
        foliage_prefix: 0.30,
    };
    let mut snapped = 0;
    for &(_, id, _, _) in params::CATALOGUE {
        for age in [1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 14.0, 25.0, 40.0] {
            let (mut trees, mut tall) = (Vec::new(), None);
            for (full, detail, collars) in [
                (true, Detail::default(), true),
                (false, coarse, true),
                (true, Detail::default(), false),
                (false, coarse, false),
            ] {
                let mut family = params::by_identity(id).expect("a catalogue family");
                family.age = age;
                if !collars {
                    family.traits.roots.plate = 0.0;
                    family.traits.roots.reach = 0.0;
                }
                let built = mesh::drawn_with_detail(&family, detail).expect("the tree grew");
                let (points, segments) = pack_tree_curve(&built.curve, full, &[]);
                let y = |p: u32| f32::from_bits(points[p as usize][1]);
                let trunk: Vec<u32> = segments
                    .iter()
                    .filter(|s| s.flags & TRUNK != 0 && s.flags & SURFACE_ROOT == 0)
                    .map(|s| s.p0)
                    .collect();
                let top = trunk_top(&points, &segments).expect("a trunk");
                let last = *trunk.last().expect("a trunk");
                assert_eq!(top, [y(last).min(y(last + 1)), y(last).max(y(last + 1))]);
                // The whole tree's height, at either detail.
                let height: f64 = *tall.get_or_insert(built.bounds.max.y.max(0.5));
                let shape = FellShape {
                    base: Vec3::ZERO,
                    height,
                    crown_base: 0.5 * height,
                    crown_radius: 0.2 * height,
                    trunk_top: Some(top.map(f64::from)),
                };
                let spans: Vec<_> = trunk.iter().map(|&p| (p, y(p), y(p + 1))).collect();
                trees.push((shape, 0.5 * (top[0] + top[1]), spans));
            }
            // Near and far the tree is sawn at one height, though its last span
            // may begin at another point of the trunk. Under 0.1 m the coarse
            // tree has fewer of the root collar's rings: a seedling of two years
            // sawn at 2 cm may keep its stem in one picture and not in the other.
            for pair in trees.chunks(2) {
                // The default, a sweep up the tree, and the last spans themselves.
                let height = pair[0].0.height;
                let sweep = (1..=60).map(|k| 0.005 * f64::from(k) * height);
                let inside = pair.iter().map(|tree| f64::from(tree.1));
                for asked in sweep.chain([0.6]).chain(inside) {
                    let reach = asked.min(0.25 * height);
                    let [near, far] = [0, 1].map(|of| {
                        let (shape, _, spans) = &pair[of];
                        let fall = Fall::begin(*shape, asked, [1.0, 0.0], &|_, _| 0.0);
                        let cut = fall.cut_height() as f32;
                        snapped += usize::from(fall.cut_height() > reach.max(1e-3));
                        for (k, &(p, low, high)) in spans.iter().enumerate() {
                            // `fell_segment`: the span's low end is stump, and
                            // wood of it stands over the cut.
                            if low.min(high) < cut && high > cut {
                                assert_eq!(
                                    spans.get(k + 1).map(|s| s.0),
                                    Some(p + 1),
                                    "{id} at {age}, tree {of}: a cut asked at {asked} m and \
                                     made at {cut} m crosses the last of {} trunk spans",
                                    spans.len()
                                );
                            }
                        }
                        cut
                    });
                    let (asked, same) = (reach, (near - far).abs() < 1e-3);
                    assert!(
                        same || asked < 0.1,
                        "{id} at {age}: {asked} m, {near} m, {far} m"
                    );
                }
            }
        }
    }
    // Date palms' first years: the only trunks short enough to be asked.
    assert!(snapped > 0, "no cut was asked inside a last span");
}

/// Wood is drawn from outside alone, so one would see into a sawn trunk or limb,
/// a palm's old leaf base or a tip wider than a shoot: each closes in a point,
/// near and far.
#[test]
fn stout_wood_that_ends_is_closed() {
    use telperion_core::{mesh::GrowthSession, Solid};
    let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, 2.0, 0.0], [0.0, -1.0, 0.0])]);
    for (id, sawn) in [
        ("date-palm", false),
        ("telperion", false),
        ("silver-birch", true),
    ] {
        let mut family = telperion_core::presets::by_identity(id).unwrap();
        family.age = 25.0;
        let mut tree = GrowthSession::begin(family).unwrap();
        tree.grow_to(25.0).unwrap();
        if sawn {
            tree.cut_with(&above, &CutTool::CHAINSAW).unwrap();
        }
        let curve = tree.drawn(25.0).unwrap().curve;
        let stout = |r: &CurveRun| {
            let end = curve.run_points(r).last().unwrap().radius;
            let faced = r.cut || r.section.is_some();
            !r.root && end >= if faced { 0.014 } else { 0.025 } && (faced || !r.trunk)
        };
        let ends = curve.runs.iter().filter(|r| stout(r)).count();
        assert!(ends > 2, "{id}: {ends} stout ends");
        let far = pack_tree_curve(&curve, false, &[]);
        let near = pack_tree_curve(&curve, true, &[]);
        let close = pack_detail_tree_curve(&curve, &[]);
        for (view, (points, segments)) in [("far", far), ("near", near), ("close", close)] {
            let mut closed = 0;
            for pair in segments.windows(2) {
                let p = pair[1].p0 as usize;
                let [last, end] = [0, 1].map(|k| points[p + k][3] & 0x7fff_ffff);
                if end == 0 && f64::from(f32::from_bits(last)) >= WOOD_CURVE_MIN_RADIUS {
                    closed += 1;
                    // Drawn as a shoot it would have fewer sides at the rim
                    // than the limb it closes, whose relief asks for more.
                    let [a, b] = [0, 1].map(|k| super::super::sites::is_shoot(pair[k].flags));
                    assert_eq!(a, b, "{id}, {view}: the strip at point {p}");
                }
            }
            assert_eq!(closed, ends, "{id}, {view}");
        }
    }
}

/// The run of an oak of 25 years cut level at `high` that `is` the one asked.
fn cut_oak(
    high: f64,
    tool: CutTool,
    is: impl Fn(&CurveRun, CurvePoint) -> bool,
) -> (Curve, CurvePoint) {
    use telperion_core::{mesh::GrowthSession, presets, Solid};
    let mut tree = GrowthSession::begin(presets::by_identity("oregon-white-oak").unwrap()).unwrap();
    tree.grow_to(25.0).unwrap();
    let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, high, 0.0], [0.0, -1.0, 0.0])]);
    tree.cut_with(&above, &tool).unwrap();
    let mut curve = tree.drawn(25.0).unwrap().curve;
    let end = |r: &CurveRun| *curve.run_points(r).last().unwrap();
    let k = curve.runs.iter().position(|r| is(r, end(r)));
    let k = k.expect("the end");
    let (own, end) = (curve.runs[k], end(&curve.runs[k]));
    curve.runs = vec![own];
    curve.faces.retain(|f| f.at == k as u32);
    curve.faces[0].at = 0;
    (curve, end)
}

/// Where a vertex stands from `end`: along `up` and across it.
fn from_end(v: &[f32], end: CurvePoint, up: Vec3) -> (f64, f64) {
    let at = Vec3::new(v[0].into(), v[1].into(), v[2].into()) - end.centre;
    (at.dot(up), at.cross(up).length())
}

/// What a saw cut ends in a face on the saw's own plane, however the limb leans,
/// on a stump whose roots' ribs stand out over it as on a leaning limb. The
/// bark's last ring and the face's have the same corners, so nothing shows
/// between them.
#[test]
fn a_sawn_end_is_a_face_flush_with_its_bark() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let stump = cut_oak(0.15, CutTool::CHAINSAW, |r, _| r.trunk);
    let ribs = |c: &telperion_core::surface::TrunkCollar| c.rise > 0.3 && c.amplitude > 0.01;
    assert!(stump.0.collars.iter().any(ribs), "no rib rises past it");
    let limb = cut_oak(2.2, CutTool::CHAINSAW, |r, end| {
        r.cut && !r.trunk && end.radius > 0.03 && end.normal.cross(end.binormal).y < 0.9
    });
    for (curve, end) in [stump, limb] {
        let floats = felled(&gpu, &curve, 0.0);
        let up = curve.faces[0].plane.normal;
        assert!(up.y > 0.999, "a level saw");
        let (mut face, mut rim) = (Vec::new(), Vec::new());
        for v in floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
            let (along, _) = from_end(v, end, up);
            assert!(along < 1e-4, "{along} m past the saw");
            let at = [v[0], v[1], v[2]].map(f32::to_bits);
            if v[8] < 0.0 {
                let y = f64::from(v[4]);
                assert!((f64::from(v[3]) - up.x).abs() < 1e-3 && (y - up.y).abs() < 1e-2);
                face.push(at);
            } else if v[4].to_bits() & 127 == SAWN_FLUSH {
                rim.push(at);
            }
        }
        assert!(face.len() >= 8, "a face of {} corners", face.len());
        assert_eq!(rim, face, "the bark's last ring is the face's");
    }
}

/// Wood that wind broke has no face but ends in a point, under the ribs of roots
/// that rise past it too, or one would see into it.
#[test]
fn the_point_that_closes_an_end_stands_under_every_rib() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (curve, end) = cut_oak(0.15, CutTool::BREAK, |r, _| r.trunk);
    let up = end.normal.cross(end.binormal);
    let floats = felled(&gpu, &curve, 0.0);
    let vertices = floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize);
    assert!(vertices.clone().all(|v| v[8] >= 0.0), "a face of cut wood");
    let (point, wall): (Vec<_>, Vec<_>) = vertices
        .map(|v| from_end(v, end, up))
        .partition(|v| v.0 > 5e-4);
    assert!(wall.iter().any(|v| v.1 > end.radius + 0.01), "no rib");
    assert!(point.len() >= 3, "{} vertices close it", point.len());
    assert!(point.iter().all(|v| v.1 < 1e-5), "a hole: {point:?}");
}

/// A trunk of one span that ends in a point has no span before it.
#[test]
fn a_trunk_of_one_span_has_a_top() {
    let mut points = [trunk(&[Vec3::ZERO, Vec3::Y]).points[0].pack(); 2];
    points[1][1] = 1f32.to_bits();
    points[1][3] = 0;
    let flags = 2;
    let segments = [CurveSegmentGpu { p0: 0, flags }];
    assert_eq!(trunk_top(&points, &segments), Some([0.0, 1.0]));
}

/// A tree that already has a sawn limb keeps that face and its rim when it is
/// felled lower down.
#[test]
fn a_sawn_end_stays_flush_on_a_tree_that_is_felled() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (curve, _) = cut_oak(2.2, CutTool::CHAINSAW, |r, _| r.trunk);
    let floats = felled(&gpu, &curve, CUT);
    let marks = |v: &[f32]| v[4].to_bits() & 127 == SAWN_FLUSH;
    let vertices = floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize);
    let (face, rim): (Vec<_>, Vec<_>) = vertices.filter(|v| marks(v)).partition(|v| v[8] < 0.0);
    assert!(face.len() >= 8 && face.len() == rim.len());
    assert!(face.iter().all(|v| v[1] > 2.0), "the felled cut's own face");
}

/// A limb that runs far just under the saw and then turns up through it stops
/// under the plane over all its length.
#[test]
fn a_limb_that_crept_under_the_saw_stays_under_it() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (mut curve, _) = cut_oak(2.2, CutTool::CHAINSAW, |r, _| r.trunk);
    let bent = [(-0.6, 0.985), (-0.3, 0.99), (0.0, 0.99), (0.02, 1.0)];
    let bent = trunk(&bent.map(|(x, y)| Vec3::new(x, y, 0.0)));
    let points = curve.runs[0].first as usize..;
    curve.points.splice(
        points,
        bent.points
            .iter()
            .map(|p| CurvePoint { radius: 0.02, ..*p }),
    );
    (curve.runs[0].count, curve.runs[0].trunk) = (4, false);
    curve.runs[0].largest_radius = 0.02;
    curve.collars.clear();
    curve.faces[0].plane.offset = 1.0;
    let floats = felled(&gpu, &curve, 0.0);
    let heights = floats
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .map(|v| v[1]);
    let top = heights.fold(0.0, f32::max);
    assert!(
        (0.99..1.0001).contains(&top),
        "{top} under a saw at one metre"
    );
}

/// A span marked as near a saw on a limb that has none is drawn as it was,
/// whether a sawn limb comes after it or none does.
#[test]
fn a_saw_reaches_no_limb_but_its_own() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (sawn, _) = cut_oak(2.2, CutTool::CHAINSAW, |r, _| r.trunk);
    let uncut = trunk(&[0.0, 1.0, 2.0, 3.0].map(|y| Vec3::new(1.0, y, 0.0)));
    for before in [true, false] {
        let mut curve = sawn.clone();
        curve.collars.clear();
        let mut other = uncut.runs[0];
        other.first = curve.points.len() as u32;
        curve.points.extend(&uncut.points);
        curve.runs.insert(usize::from(!before), other);
        curve.faces[0].at = u32::from(before);
        let (points, mut segments) = pack_detail_tree_curve(&curve, &[0, 0]);
        let plain = emitted(&gpu, &points, &segments, 0.0);
        let own = |s: &CurveSegmentGpu| f32::from_bits(points[s.p0 as usize][0]) == 1.0;
        let last = segments.iter().rposition(own).expect("the uncut limb");
        assert_eq!(last + 1 == segments.len(), !before);
        segments[last].flags |= super::super::pack::FLAG_BY_SAW;
        let marked = emitted(&gpu, &points, &segments, 0.0);
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert!(bits(&plain) == bits(&marked), "sawn after it: {before}");
    }
}
