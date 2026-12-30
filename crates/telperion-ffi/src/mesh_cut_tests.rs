//! `telperion_mesh_cut`: the two halves are the mesh that was cut, no more and
//! no less, each with the wood it bared.
use super::*;
use crate::{cut_wood::sorted, season_tests::Grown};
use std::{ptr, slice};
use telperion_core::math::Vec3;

mod saved;
mod stems;

fn saw(point: [f32; 3], normal: [f32; 3]) -> TelperionCutRegion {
    let mut region: TelperionCutRegion = unsafe { std::mem::zeroed() };
    region.kind = TELPERION_CUT_HALF_SPACE;
    region.origin = point;
    region.normal = normal;
    region
}

fn cut(
    mesh: &TelperionMesh,
    grown: &Grown,
    region: &TelperionCutRegion,
) -> Option<[Box<TelperionMesh>; 2]> {
    cut_with(mesh, grown, region, ptr::null())
}

fn cut_with(
    mesh: &TelperionMesh,
    grown: &Grown,
    region: &TelperionCutRegion,
    tool: *const TelperionCutTool,
) -> Option<[Box<TelperionMesh>; 2]> {
    let mut halves = [ptr::null_mut(); 2];
    let [standing, piece] = &mut halves;
    unsafe {
        let made = telperion_mesh_cut(mesh, grown.0, region, tool, standing, piece);
        assert_eq!(made, TelperionStatus::Ok);
        (!halves[0].is_null()).then(|| halves.map(|half| Box::from_raw(half)))
    }
}

/// The wood of a level, 0 the finest.
fn wood(mesh: &TelperionMesh, level: u32) -> TelperionWoodView {
    unsafe {
        if level == 0 {
            let mut view = std::mem::zeroed();
            assert_eq!(telperion_mesh_wood(mesh, &mut view), TelperionStatus::Ok);
            return view;
        }
        let mut view: TelperionWoodLevel = std::mem::zeroed();
        let read = telperion_mesh_wood_level(mesh, level - 1, &mut view);
        assert_eq!(read, TelperionStatus::Ok);
        view.wood
    }
}

fn faces(mesh: &TelperionMesh, level: u32) -> TelperionCutFacesView {
    unsafe {
        let mut view = std::mem::zeroed();
        let read = telperion_mesh_cut_faces(mesh, level, &mut view);
        assert_eq!(read, TelperionStatus::Ok);
        view
    }
}

type Corners = [[f64; 3]; 3];

unsafe fn triangles(positions: *const f32, indices: *const u32, count: u32) -> Vec<Corners> {
    if count == 0 {
        return Vec::new();
    }
    let indices = slice::from_raw_parts(indices, count as usize);
    let at = |v: u32| [0, 1, 2].map(|c| f64::from(*positions.add(3 * v as usize + c)));
    let corners = indices.as_chunks::<3>().0.iter();
    corners.map(|t| t.map(at)).collect()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|c| a[c] - b[c])
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|c| a[(c + 1) % 3] * b[(c + 2) % 3] - a[(c + 2) % 3] * b[(c + 1) % 3])
}

/// Twice the sum of the triangles' areas, each with its direction.
fn area(triangles: &[Corners]) -> (f64, [f64; 3]) {
    let mut out = (0.0, [0.0; 3]);
    for [a, b, c] in triangles {
        let n = cross(sub(*b, *a), sub(*c, *a));
        out.0 += n.iter().map(|v| v * v).sum::<f64>().sqrt();
        out.1 = std::array::from_fn(|k| out.1[k] + n[k]);
    }
    out
}

/// The same of what the rims the triangles leave open would take to close, of
/// those above `height` and of those below: an edge no neighbour goes back
/// along is a rim's.
fn openings(triangles: &[Corners], height: f64) -> [[f64; 3]; 2] {
    let bits = |p: [f64; 3]| p.map(f64::to_bits);
    let mut edges = std::collections::HashMap::new();
    for [a, b, c] in triangles {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let (from, to) = (*from, *to);
            let way = if bits(from) < bits(to) { 1.0 } else { -1.0 };
            let ends = if way > 0.0 { (from, to) } else { (to, from) };
            let edge = (bits(ends.0), bits(ends.1));
            edges.entry(edge).or_insert((ends, 0.0)).1 += way;
        }
    }
    let mut out = [[0.0; 3]; 2];
    for ((from, to), way) in edges.into_values() {
        let n = cross(from, to);
        let side = &mut out[usize::from(from[1] + to[1] < 2.0 * height)];
        *side = std::array::from_fn(|c| side[c] + way * n[c]);
    }
    out
}

fn wood_triangles(mesh: &TelperionMesh, level: u32) -> Vec<Corners> {
    let view = wood(mesh, level);
    unsafe { triangles(view.positions, view.indices, view.index_count) }
}

fn mass(mesh: &TelperionMesh) -> TelperionMeshMass {
    unsafe {
        let mut out = std::mem::zeroed();
        assert_eq!(telperion_mesh_mass(mesh, &mut out), TelperionStatus::Ok);
        out
    }
}

/// All of a mesh's wood is in one half or the other at every level, and each
/// half is closed by its faces: the areas of a closed surface cancel out. The
/// coarser levels leave the ends of thin twigs open, and there each half is as
/// open as the whole is on its side of the saw.
#[test]
fn both_halves_make_up_the_mesh_and_are_closed() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let region = saw([0., 1.2, 0.], [0., -1., 0.]);
    let halves = cut(&whole, &grown, &region).unwrap();
    for level in 0..=whole.wood_levels.len() as u32 {
        let all = wood_triangles(&whole, level);
        let (before, _) = area(&all);
        let [above, below] = openings(&all, 1.2);
        let mut after = 0.0;
        for (half, had) in halves.iter().zip([below, above]) {
            let wood = area(&wood_triangles(half, level));
            let view = faces(half, level);
            let face = unsafe { triangles(view.positions, view.indices, view.index_count) };
            let face = area(&face);
            assert!(face.0 > 0.01, "level {level} has no face");
            let left: f64 = (0..3)
                .map(|c| (wood.1[c] + face.1[c] - had[c]).powi(2))
                .sum::<f64>()
                .sqrt();
            println!("level {level}: open {left:.6} of face {:.6}", face.0);
            assert!(left < 1e-3 * face.0, "level {level} is open");
            after += wood.0;
        }
        assert!((after - before).abs() < 1e-5 * before);
    }
    let [standing, piece] = &halves;
    let leaves = |mesh: &TelperionMesh| mesh.leaf_count;
    assert_eq!(leaves(standing) + leaves(piece), leaves(&whole));
    assert!(leaves(piece) > 9 * leaves(standing));
    let [all, stump, log] = [&whole, standing, piece].map(|half| mass(half));
    assert!((stump.mass_kg + log.mass_kg - all.mass_kg).abs() < 1e-6 * all.mass_kg);
    assert!(log.center[1] > 1.2 && stump.center[1] < 1.2 && stump.mass_kg > 1.0);
    println!("tree {:.1} kg, piece {:.1} kg", all.mass_kg, log.mass_kg);
}

/// A face looks up from the stump and down from the piece, and names a row of
/// the table with the tree's years behind it.
#[test]
fn a_face_looks_out_of_its_half() {
    let grown = Grown::new("scots-pine", &[], 25);
    let whole = grown.seasonal();
    assert_eq!(
        faces(&whole, 0).vertex_count + faces(&whole, 0).table_count,
        0
    );
    let halves = cut(&whole, &grown, &saw([0., 1.0, 0.], [0., -1., 0.])).unwrap();
    for (half, side) in halves.iter().zip([1.0f32, -1.0]) {
        let view = faces(half, 0);
        let n = view.vertex_count as usize;
        let (up, places, table) = unsafe {
            let normals = slice::from_raw_parts(view.normals, 3 * n);
            let up: f32 = normals.as_chunks::<3>().0.iter().map(|n| n[1]).sum();
            let places = slice::from_raw_parts(view.places, 4 * n).as_chunks::<4>().0;
            let table = slice::from_raw_parts(view.table, view.table_count as usize);
            (up / n as f32, places, table)
        };
        assert!(up * side > 0.5, "{up}");
        assert!(places.iter().all(|p| p[3] == side));
        let row = places[0][0] as usize;
        assert!(table[row + 5] > 0.99, "it looks along the trunk");
        let years = table[row + 32];
        assert!((15.0..=25.0).contains(&years), "{years} years at a metre");
    }
}

/// A second cut takes the first one's faces where their limbs fall, and a
/// piece is not cut.
#[test]
fn a_standing_half_is_cut_again() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let top = f64::from(wood(&whole, 0).bounds_max[1]) as f32;
    let high = saw([0., 0.6 * top, 0.], [0., -1., 0.]);
    let low = saw([0., 1.0, 0.], [0., -1., 0.]);
    let [standing, crown] = cut(&whole, &grown, &high).unwrap();
    assert!(
        cut(&standing, &grown, &high).is_none(),
        "nothing left there"
    );
    let [stump, log] = cut(&standing, &grown, &low).unwrap();
    let count = |mesh: &TelperionMesh| faces(mesh, 0).vertex_count;
    assert!(count(&log) > count(&crown) && count(&stump) > 0);
    let weights = [&stump, &log, &crown, &whole].map(|mesh| mass(mesh).mass_kg);
    let sum: f64 = weights[..3].iter().sum();
    assert!((sum - weights[3]).abs() < 1e-6 * weights[3]);
    let mut halves = [ptr::null_mut(); 2];
    let [a, b] = &mut halves;
    let refused = unsafe { telperion_mesh_cut(&*log, grown.0, &low, ptr::null(), a, b) };
    assert_eq!(refused, TelperionStatus::ErrInvalidArg);
}

/// Colliders end at the cut, and a solver of either half swings its own limbs.
#[test]
fn colliders_and_wind_go_with_their_half() {
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    let [standing, piece] = cut(&whole, &grown, &saw([0., 1.2, 0.], [0., -1., 0.])).unwrap();
    // Round ends and all, the capsules of either half stop at the cut.
    let highest = standing.capsules.iter();
    let highest = highest.map(|c| c.a[1].max(c.b[1]) + c.radius);
    let highest = highest.fold(f32::MIN, f32::max);
    assert!((highest - 1.2).abs() < 0.05, "{highest}");
    let lowest = piece.capsules.iter().find(|c| c.order == 0).unwrap();
    let foot = lowest.a[1] - lowest.radius;
    assert!((foot - 1.2).abs() < 0.05, "{foot}");
    for half in [&standing, &piece] {
        unsafe {
            let mut solver = ptr::null_mut();
            assert_eq!(
                telperion_wind_create(&**half, &mut solver),
                TelperionStatus::Ok
            );
            let mut info: TelperionLimbInfo = std::mem::zeroed();
            let read = telperion_wind_limb_info(solver, 0, &mut info);
            assert_eq!(read, TelperionStatus::Ok);
            let foot = if ptr::eq(half, &piece) { 1.2 } else { 0.0 };
            assert!((info.pivot[1] - foot).abs() < 0.1, "{:?}", info.pivot);
            // Where the other half's wood was nothing is left to hit. The half's
            // wood says what is its own: a limb under 3 cm has no capsule.
            for other in standing.capsules.iter().chain(&piece.capsules) {
                let (mut limb, mut along) = (0, 0.0);
                let all = ptr::null();
                let hit = telperion_wind_pick_limb(
                    solver,
                    other.a.as_ptr(),
                    all,
                    0,
                    &mut limb,
                    &mut along,
                );
                assert_eq!(hit, TelperionStatus::Ok);
                assert!(half.wood.limb_ids.contains(&limb), "{limb}");
            }
            telperion_wind_free(solver);
        }
    }
}

/// The least distance between two segments.
fn between(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> f64 {
    let onto = |p: Vec3, a: Vec3, b: Vec3| {
        let way = b - a;
        let share = (p - a).dot(way) / way.dot(way).max(1e-18);
        p.distance(a + way * share.clamp(0.0, 1.0))
    };
    let ends = [onto(a, c, d), onto(b, c, d), onto(c, a, b), onto(d, a, b)];
    let (u, v, w) = (b - a, d - c, a - c);
    let (uu, uv, vv) = (u.dot(u), u.dot(v), v.dot(v));
    let det = uu * vv - uv * uv;
    let s = (uv * v.dot(w) - vv * u.dot(w)) / det;
    let t = (uu * v.dot(w) - uv * u.dot(w)) / det;
    let inside = det > 1e-18 && (0.0..=1.0).contains(&s) && (0.0..=1.0).contains(&t);
    let least = ends.into_iter().fold(f64::INFINITY, f64::min);
    if inside {
        least.min((w + u * s - v * t).length())
    } else {
        least
    }
}

/// What a run was parted into does not overlap itself: a body that starts
/// inside its stump would be pushed out of it.
#[test]
fn the_capsules_of_a_cut_run_stay_on_their_side() {
    let vec = |p: [f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    for (species, age) in [("silver-birch", 20), ("oregon-white-oak", 30)] {
        let grown = Grown::new(species, &[], age);
        let whole = grown.seasonal();
        for step in 0..12 {
            let y = 0.9 + 0.31 * step as f32;
            for lean in [0.0, 0.5] {
                let plane = saw([0., y, 0.], [lean, -1., 0.]);
                let halves = cut(&whole, &grown, &plane).unwrap();
                let trunk = |k: usize| halves[k].capsules.iter().filter(|c| c.run_id == 0);
                assert!(trunk(0).count() > 0 && trunk(1).count() > 0);
                let mut deepest = 0.0f64;
                for a in trunk(0) {
                    for b in trunk(1) {
                        // No engine makes a collider thinner than 1.5 cm.
                        let reach = f64::from(a.radius.max(0.015) + b.radius.max(0.015));
                        let apart = between(vec(a.a), vec(a.b), vec(b.a), vec(b.b));
                        deepest = deepest.max(reach - apart);
                    }
                }
                assert!(deepest < 1e-3, "{species} at {y}, {lean}: {deepest} m");
            }
        }
    }
}

/// A shoot sawn within the trunk's face shows no face of its own. Its colliders
/// stay on their sides, however rough that face is, and no wood is lost or
/// weighed twice.
#[test]
fn a_foot_hidden_in_the_stump_is_parted_like_any_limb() {
    let kinds = [
        TELPERION_CUT_TOOL_CHAINSAW,
        TELPERION_CUT_TOOL_AXE,
        TELPERION_CUT_TOOL_BREAK,
    ];
    for kind in kinds {
        let mut tool = unsafe { std::mem::zeroed() };
        let named = unsafe { telperion_cut_tool(kind, &mut tool) };
        assert_eq!(named, TelperionStatus::Ok);
        a_foot_is_parted(&tool);
    }
}

fn a_foot_is_parted(tool: &TelperionCutTool) {
    let vec = |p: [f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    let grown = Grown::seeded("oregon-white-oak", &[], 25, 1);
    let whole = grown.seasonal();
    let halves = cut_with(&whole, &grown, &saw([0., 0.77, 0.], [0., -1., 0.]), tool).unwrap();
    let [stump, piece] = [0, 1].map(|k| halves[k].cut.as_ref().unwrap());
    let fell = piece.fell.as_ref().unwrap();
    assert!(!fell.parting.feet.is_empty(), "no shoot is hidden there");
    for foot in &fell.parting.feet {
        for half in &halves {
            assert!(half.wood.runs.iter().any(|[run, _]| *run == foot.run));
        }
        // Too thin for a collider of its own, but for those of a fallen stem.
        let stump = stump.fine.iter().flatten().chain(&halves[0].capsules);
        let mut there = 0;
        for a in stump.filter(|c| c.run_id == foot.run) {
            for b in fell.fine.iter().filter(|c| c.run_id == foot.run) {
                let reach = f64::from(a.radius + b.radius);
                let apart = between(vec(a.a), vec(a.b), vec(b.a), vec(b.b));
                assert!(reach - apart < 1e-3, "{} m", reach - apart);
                there += 1;
            }
        }
        assert!(there > 0, "run {} has no colliders", foot.run);
    }
    let [all, stump, log] = [&whole, &halves[0], &halves[1]].map(|half| mass(half));
    assert!((stump.mass_kg + log.mass_kg - all.mass_kg).abs() < 1e-6 * all.mass_kg);
}

/// A bough of this oak bends back and crosses the plane of its cut once more,
/// 3 m from the trunk. Each half has the colliders along its own wood alone,
/// those of the limbs beyond the cut too, and so when the stump is cut again.
#[test]
fn a_bough_that_bends_back_is_parted_once() {
    let vec = |p: [f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    let grown = Grown::new("oregon-white-oak", &[], 60);
    let mut standing = grown.seasonal();
    // Capsules know no levels.
    standing.wood_levels = Vec::new();
    let (mut parted, mut borne) = (0, 0);
    for height in [4.9, 4.5] {
        let level = saw([0., height, 0.], [0., -1., 0.]);
        let [stump, piece] = cut(&standing, &grown, &level).unwrap();
        let fell = piece.cut.as_ref().unwrap().fell.as_ref();
        let kept = &fell.unwrap().parting.kept;
        // How far past the end of the wood that stands the middle of one is.
        let past = |c: &TelperionCapsule| {
            let middle = (vec(c.a) + vec(c.b)) * 0.5;
            stump.curve.seat(c.run_id, middle) - kept[c.run_id as usize]
        };
        for c in &stump.capsules {
            assert!(past(c) < 0.0, "{height}: {c:?} stays, {} m past", past(c));
        }
        for c in &piece.capsules {
            assert!(past(c) > 0.0, "{height}: {c:?} falls, {} m past", past(c));
            borne += usize::from(kept[c.run_id as usize] == f64::NEG_INFINITY);
            let own = stump.capsules.iter().filter(|o| o.run_id == c.run_id);
            for o in own {
                let reach = f64::from(c.radius + o.radius);
                let apart = between(vec(c.a), vec(c.b), vec(o.a), vec(o.b));
                assert!(reach - apart < 5e-3, "{height}: {c:?} is in {o:?}");
                parted += 1;
            }
        }
        standing = stump;
    }
    assert!(parted > 0 && borne > 0);
}

/// A limb of one ring has a ball for its collider, which has no way to be pulled
/// in along. It fits its half too, or is left out, and what grew on it then grows
/// on what it grew on.
#[test]
fn a_ball_at_the_cut_fits_its_half() {
    let grown = Grown::new("silver-birch", &[], 20);
    let mut whole = grown.seasonal();
    let plane = saw([0., 1.3, 0.], [0., -1., 0.]);
    let trunk = whole.capsules[0];
    let foot = cut(&whole, &grown, &plane).unwrap()[1].capsules[0].a;
    for (off, sides) in [(0.0f32, [0, 0]), (0.03, [0, 1]), (-0.03, [1, 0])] {
        let ball = whole.capsules.len() as u32;
        let at = [foot[0], 1.3 + off, foot[2]];
        whole.capsules.push(TelperionCapsule {
            a: at,
            b: at,
            radius: 0.05,
            parent_capsule: 0,
            ..trunk
        });
        let far = [foot[0], 0.2, foot[2]];
        whole.capsules.push(TelperionCapsule {
            a: far,
            b: far,
            radius: 0.05,
            parent_capsule: ball,
            ..trunk
        });
        let halves = cut(&whole, &grown, &plane).unwrap();
        for (half, kept) in halves.iter().zip(sides) {
            let balls: Vec<_> = half.capsules.iter().filter(|c| c.a == at).collect();
            assert_eq!(balls.len(), kept, "{off}");
            assert!(balls.iter().all(|c| c.radius <= off.abs() + 1e-6), "{off}");
        }
        let child = halves[0].capsules.last().unwrap();
        assert_eq!((child.a, child.radius), (far, 0.05));
        let on = halves[0].capsules[child.parent_capsule as usize];
        assert_eq!(on.a, if off < 0.0 { at } else { trunk.a });
        whole.capsules.truncate(ball as usize);
    }
}

/// Each half stands as the wind held the tree, the piece once it is put where
/// it is told to with its cut face on the stump's, and another tree's solver is
/// refused.
#[test]
fn the_halves_go_on_from_how_the_tree_stood() {
    let vec = |p: [f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    let made = |mesh: &TelperionMesh| unsafe {
        let mut solver = ptr::null_mut();
        let made = telperion_wind_create(mesh, &mut solver);
        assert_eq!(made, TelperionStatus::Ok);
        solver
    };
    let at = |solver, limb, rest: [f32; 3]| unsafe {
        let mut out = [0.0f32; 3];
        let (to, turn) = (out.as_mut_ptr(), ptr::null_mut());
        let read = telperion_wind_deform_twig_point(solver, limb, rest.as_ptr(), to, turn);
        assert_eq!(read, TelperionStatus::Ok);
        vec(out)
    };
    let grown = Grown::new("silver-birch", &[], 20);
    let whole = grown.seasonal();
    // Low, and half way up, where the wind turns the wood under the cut too.
    let cuts = [1.3f32, 4.195].map(|y| (y, saw([0., y, 0.], [0., -1., 0.])));
    let cuts = cuts.map(|(y, plane)| (y, cut(&whole, &grown, &plane).unwrap()));
    let tree = made(&whole);
    for frame in 0..120 {
        let seconds = 3.0 + frame as f32 / 60.0;
        let step = unsafe { telperion_wind_step(tree, seconds, 0.5, 30.0, 0.5) };
        assert_eq!(step, TelperionStatus::Ok);
    }
    let halves = cuts
        .iter()
        .flat_map(|(y, halves)| halves.iter().map(move |half| (*y, half)));
    for (height, half) in halves {
        let solver = made(half);
        let (mut shift, mut turn) = ([0.0f32; 3], [0.0f32; 4]);
        let (to, by) = (shift.as_mut_ptr(), turn.as_mut_ptr());
        let went = unsafe { telperion_wind_go_on_from(solver, tree, to, by) };
        assert_eq!(went, TelperionStatus::Ok);
        let [x, y, z, w] = turn.map(f64::from);
        let axis = Vec3::new(x, y, z);
        let placed = |limb, rest| {
            let own = at(solver, limb, rest);
            own + (axis.cross(own) * w + axis.cross(axis.cross(own))) * 2.0 + vec(shift)
        };
        let trunk = half.capsules.iter().filter(|c| c.run_id == 0);
        let off = |c: &&TelperionCapsule| (c.a[1] - height).abs();
        let foot = trunk.min_by(|a, b| off(a).total_cmp(&off(b))).unwrap();
        for (x, z) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
            let [across, along] = [x, z].map(|way: f32| way * foot.radius);
            let rim = [foot.a[0] + across, height, foot.a[2] + along];
            let slid = placed(foot.limb_id, rim).distance(at(tree, foot.limb_id, rim));
            assert!(slid < 0.002, "cut at {height}: the face is {slid} m off");
        }
        // The trunk places the piece, so it and what it bears start where the
        // wind held them. This birch has a second limb that leaves the trunk
        // below the saw at 1.3 m and is cut along with it. The wind had bent
        // that one otherwise at the cut, and one body cannot be placed by two
        // feet: 2 cm is what such a limb may start off its own.
        let (mut jump, mut beside, mut lean) = (0.0f64, 0.0f64, 0.0f64);
        let mut on_trunk = Vec::new();
        for capsule in &half.capsules {
            let held = at(tree, capsule.limb_id, capsule.a);
            let off = placed(capsule.limb_id, capsule.a).distance(held);
            let parent = on_trunk.get(capsule.parent_capsule as usize);
            on_trunk.push(capsule.run_id == 0 || parent == Some(&true));
            if on_trunk.last() == Some(&true) {
                jump = jump.max(off);
            } else {
                beside = beside.max(off);
            }
            lean = lean.max(held.distance(vec(capsule.a)));
        }
        assert!(jump <= 0.04 * lean, "{jump} m of {lean}");
        assert!(beside < 0.02, "a limb beside the trunk jumps {beside} m");
        unsafe { telperion_wind_free(solver) };
    }
    let other = Grown::new("oregon-white-oak", &[], 15).seasonal();
    let other = made(&other);
    let refused =
        unsafe { telperion_wind_go_on_from(other, tree, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(refused, TelperionStatus::ErrInvalidArg);
    unsafe {
        telperion_wind_free(other);
        telperion_wind_free(tree);
    }
}

/// The same cut of the same tree is the same to the last bit.
#[test]
fn a_cut_repeats() {
    let numbers = || {
        let grown = Grown::new("oregon-white-oak", &[], 15);
        let halves = cut(
            &grown.seasonal(),
            &grown,
            &saw([0., 0.7, 0.], [0., -1., 0.]),
        )
        .unwrap();
        halves.map(|half| {
            let view = faces(&half, 0);
            let of =
                |p: *const f32, n: u32| unsafe { slice::from_raw_parts(p, n as usize) }.to_vec();
            let face = [
                of(view.positions, 3 * view.vertex_count),
                of(view.table, view.table_count),
            ];
            (face, half.wood.positions.clone(), half.wood.indices.clone())
        })
    };
    assert!(numbers() == numbers());
}

#[test]
fn a_named_tool_is_its_eleven_numbers() {
    unsafe {
        let mut tool = std::mem::zeroed();
        assert_eq!(
            telperion_cut_tool(TELPERION_CUT_TOOL_AXE, &mut tool),
            TelperionStatus::Ok
        );
        assert_eq!((tool.chip, tool.roof, tool.stroke), (0.055, 0.75, 0.0));
        assert_eq!(
            telperion_cut_tool(4, &mut tool),
            TelperionStatus::ErrInvalidArg
        );
        let grown = Grown::new("silver-birch", &[], 12);
        tool.chip = f64::NAN;
        let region = saw([0., 0.5, 0.], [0., -1., 0.]);
        let cut = telperion_session_cut(grown.0, &region, &tool, ptr::null_mut());
        assert_ne!(cut, TelperionStatus::Ok);
        let mut out: TelperionCutOutcome = std::mem::zeroed();
        let cut = telperion_session_cut(grown.0, &region, ptr::null(), &mut out);
        assert_eq!(cut, TelperionStatus::Ok);
        assert!(out.removed_segments > 0);
    }
}

/// Limbs of this tree have steps of 8 and 19 mm in their outlines. The search
/// for points to follow one with never ended. An outline that folds has a stop
/// of its own, the deepest edge of a face's mesh, which this tree does not need.
#[test]
fn a_step_in_a_limbs_outline_ends() {
    let grown = Grown::seeded("telperion", &[], 60, 42);
    let mut whole = grown.seasonal();
    let at = 0.6;
    // Only the limbs the plane goes through, and only their finest wood: a cut
    // holds the mesh and both halves at once.
    let crossed = |run: u32| {
        let run = &whole.curve.runs[run as usize];
        let reaches = |way: f64| {
            let mut points = whole.curve.run_points(run).iter();
            points.any(|p| way * (p.centre.x - at) > -p.radius)
        };
        reaches(1.0) && reaches(-1.0)
    };
    let mut wood = std::mem::take(&mut whole.wood);
    let stops = wood.runs.iter().skip(1).map(|run| run[1]);
    let stops = stops.chain([wood.indices.len() as u32]);
    let (mut runs, mut indices) = (Vec::new(), Vec::new());
    for (&[run, first], stop) in wood.runs.iter().zip(stops) {
        if crossed(run) {
            runs.push([run, indices.len() as u32]);
            indices.extend(&wood.indices[first as usize..stop as usize]);
        }
    }
    (wood.runs, wood.indices) = (runs, indices);
    whole.wood_levels = Vec::new();
    whole.wood = sorted(&wood, |_| 0, 1).remove(0);
    drop(wood);
    let region = saw([at as f32, 0., 0.], [-1., 0., 0.]);
    for kind in [TELPERION_CUT_TOOL_CHAINSAW, TELPERION_CUT_TOOL_BREAK] {
        let mut tool = unsafe { std::mem::zeroed() };
        let named = unsafe { telperion_cut_tool(kind, &mut tool) };
        assert_eq!(named, TelperionStatus::Ok);
        let [standing, piece] = cut_with(&whole, &grown, &region, &tool).unwrap();
        let count = |mesh: &TelperionMesh| faces(mesh, 0).vertex_count;
        println!("{} points on the faces", count(&standing));
        assert_eq!(count(&standing), count(&piece));
        assert!(count(&standing) < 2_000_000);
    }
}

/// A tree of 20 years cut at 2 m by the plane that faces `normal`, and what its
/// bark leaves open before that: some oaks have no floor under their foot.
fn cut_young(id: &str, seed: u32, normal: [f32; 3], tool: u32) -> (Grown, [f64; 3]) {
    let mut grown = Grown::seed(id, &[], 22, seed);
    grown.grow(20);
    let (_, foot) = area(&wood_triangles(&grown.seasonal(), 0));
    let region = saw([0., 2.0, 0.], normal);
    let mut made = unsafe { std::mem::zeroed() };
    let named = unsafe { telperion_cut_tool(tool, &mut made) };
    assert_eq!(named, TelperionStatus::Ok);
    let cut_it = unsafe { telperion_session_cut(grown.0, &region, &made, ptr::null_mut()) };
    assert_eq!(cut_it, TelperionStatus::Ok);
    (grown, foot)
}

/// The first `count` seeds whose stem still lives two years after that cut:
/// one that dies back has no face to show. Only its wood is asked for.
fn stubs_that_live(id: &str, count: usize, normal: [f32; 3], tool: u32) -> Vec<u32> {
    let lives = |&seed: &u32| {
        let (mut grown, _) = cut_young(id, seed, normal, tool);
        let session = |grown: &Grown| unsafe { &(*grown.0).inner };
        let faces = session(&grown).drawn(20.0).unwrap().curve.faces;
        let stem = faces.iter().find(|face| face.at == 0).unwrap().wood;
        grown.grow(2);
        session(&grown).has_living(stem)
    };
    let seeds: Vec<u32> = (1..=24).filter(lives).take(count).collect();
    println!("{id}: seeds {seeds:?}");
    assert_eq!(seeds.len(), count, "{id}: too few of 24 stubs live on");
    seeds
}

/// A tree that was cut and grew on shows its cut wood in every mesh built of
/// it, closed to the bark, and is cut again like any other.
#[test]
fn a_tree_cut_before_is_built_with_its_faces() {
    let saws = [
        (
            "silver-birch",
            1,
            [0., -1., 0.],
            TELPERION_CUT_TOOL_CHAINSAW,
        ),
        (
            "oregon-white-oak",
            2,
            [0.5, -0.866, 0.],
            TELPERION_CUT_TOOL_AXE,
        ),
    ];
    let trees = saws.into_iter().flat_map(|(id, count, normal, tool)| {
        let seeds = stubs_that_live(id, count, normal, tool);
        seeds.into_iter().map(move |seed| (id, seed, normal, tool))
    });
    for (id, seed, normal, tool) in trees {
        let (mut grown, foot) = cut_young(id, seed, normal, tool);
        for later in 0..2 {
            if later > 0 {
                grown.grow(2);
            }
            let whole = grown.seasonal();
            for level in 0..=whole.wood_levels.len() as u32 {
                let bark = area(&wood_triangles(&whole, level));
                let view = faces(&whole, level);
                let face = unsafe { triangles(view.positions, view.indices, view.index_count) };
                let face = area(&face);
                let open = |c: usize| bark.1[c] + face.1[c] - foot[c];
                let left: f64 = (0..3).map(|c| open(c).powi(2)).sum();
                assert!(level > 0 || left < 1e-9, "{id} is open: {left}");
                assert!(face.0 > 0.002, "{id} has no face");
            }
            let low = saw([0., 1.0, 0.], [0., -1., 0.]);
            let [stump, log] = cut(&whole, &grown, &low).unwrap();
            assert!(faces(&log, 0).vertex_count > faces(&stump, 0).vertex_count);
        }
    }
}

/// Bark is meshed more coarsely than the wood a cut bares, the more so from
/// far off, and is furrowed. Where it ran inside the face's edge that stood out
/// over it, and what joins the two was turned over and gaped.
#[test]
fn no_wood_stands_out_over_the_bark() {
    let grown = Grown::new("scots-pine", &[], 30);
    let whole = grown.seasonal();
    let region = saw([0., 1.2, 0.], [0., -1., 0.]);
    let mut tool = unsafe { std::mem::zeroed() };
    let named = unsafe { telperion_cut_tool(TELPERION_CUT_TOOL_AXE, &mut tool) };
    assert_eq!(named, TelperionStatus::Ok);
    let [stump, _] = cut_with(&whole, &grown, &region, &tool).unwrap();
    for level in 0..=whole.wood_levels.len() as u32 {
        let view = faces(&stump, level);
        let (indices, places) = unsafe {
            (
                slice::from_raw_parts(view.indices, view.index_count as usize),
                slice::from_raw_parts(view.places, 4 * view.vertex_count as usize),
            )
        };
        let corners = unsafe { triangles(view.positions, view.indices, view.index_count) };
        let (mut joins, mut over) = (0.0, 0.0);
        for (t, [a, b, c]) in indices.as_chunks::<3>().0.iter().zip(&corners) {
            // The trunk's alone: a limb beside it is cut almost along its bark.
            let trunk = a[0].hypot(a[2]) < 0.15;
            if trunk && t.iter().any(|&v| places[4 * v as usize + 1] == 1.0) {
                let up = cross(sub(*b, *a), sub(*c, *a))[1];
                joins += up.abs();
                over += (-up).max(0.0);
            }
        }
        println!("level {level}: {:.2} % of {joins:.6}", 100.0 * over / joins);
        assert!(over < 0.01 * joins, "level {level}: {over} of {joins} m2");
    }
}

/// The bark ends where the tool went, not in straight lines from corner to
/// corner of its rings, which stand a hand apart on a trunk.
#[test]
fn the_bark_ends_where_the_tool_went() {
    let grown = Grown::new("scots-pine", &[], 40);
    let whole = grown.seasonal();
    let region = saw([0., 1.2, 0.], [0., -1., 0.]);
    let mut tool = unsafe { std::mem::zeroed() };
    let named = unsafe { telperion_cut_tool(TELPERION_CUT_TOOL_BREAK, &mut tool) };
    assert_eq!(named, TelperionStatus::Ok);
    let [stump, _] = cut_with(&whole, &grown, &region, &tool).unwrap();
    let place = |p: [f64; 3]| p.map(|c| (c * 1e6).round() as i64);
    // A side with one triangle only is where the bark ends.
    let mut sides = std::collections::HashMap::new();
    for corners in wood_triangles(&stump, 0) {
        for k in 0..3 {
            let [a, b] = [corners[k], corners[(k + 1) % 3]].map(place);
            *sides.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
        }
    }
    let high = |a: &[i64; 3]| a[1] > 900_000 && a[0].abs().max(a[2].abs()) < 200_000;
    let ends = sides.iter().filter(|(s, &n)| n == 1 && high(&s[0]));
    let long = ends.map(|([a, b], _)| (0..3).map(|c| (a[c] - b[c]).pow(2)).sum::<i64>());
    let longest = 1e-6 * (long.max().unwrap() as f64).sqrt();
    println!(
        "the longest side of the bark's end: {:.1} mm",
        1e3 * longest
    );
    assert!(longest < 0.01, "{longest} m");
}
