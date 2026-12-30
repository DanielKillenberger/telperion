//! A limb is drawn from within the wood that bears it: what a cut there does to
//! its foot.
use super::*;
use crate::presets;

/// An oak with a shoot that joins the trunk 78 cm along it, and starts there a
/// little lower than the trunk's own middle.
fn oak() -> StandingTree {
    let mut family = presets::by_identity("oregon-white-oak").unwrap();
    (family.age, family.skeleton.seed) = (25.0, 1);
    StandingTree::grow(family).unwrap()
}

/// All between `low` and `high`.
fn slab(low: f64, high: f64) -> Solid {
    let planes = [
        ([0.0, low, 0.0], [0.0, -1.0, 0.0]),
        ([0.0, high, 0.0], [0.0, 1.0, 0.0]),
    ];
    Solid::from_world([0.0; 3], 0.0, &planes)
}

const OVER: f64 = 0.77;

fn above(low: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, low, 0.0], [0.0, -1.0, 0.0])])
}

fn trunk(curve: &Curve) -> usize {
    curve.runs.iter().position(|run| run.trunk).unwrap()
}

/// The limbs of the trunk that join it past the cut and start under `y`.
fn under(curve: &Curve, parting: &Parting, y: f64) -> Vec<usize> {
    let trunk = trunk(curve);
    let starts = |run: usize| &curve.points[curve.runs[run].first as usize];
    (0..curve.runs.len())
        .filter(|&run| curve.runs[run].parent as usize == trunk)
        .filter(|&run| starts(run).along > parting.kept[trunk] && starts(run).centre.y < y)
        .collect()
}

#[test]
fn no_shoot_s_foot_stands_out_of_the_fallen_piece() {
    let mut tree = oak();
    let old = tree.mesh.wood.clone().unwrap();
    let cut = tree.cut(&above(OVER), &CutTool::CHAINSAW).unwrap().unwrap();
    let curve = &tree.mesh.curve;
    assert!(!under(curve, &cut.parting, OVER).is_empty());
    let trunk = trunk(curve);
    let face = cut.ends.iter().find(|end| end.run as usize == trunk);
    let face = face.unwrap();
    let (shape, face) = (&face.shape, face.saw);
    let mut lowest = 0.0f64;
    for (chunk, parts) in old.chunks.iter().zip(&cut.wood) {
        let place = |v: u16| {
            let [x, y, z] = chunk.positions.as_chunks::<3>().0[usize::from(v)];
            Vec3::new(x.into(), y.into(), z.into())
        };
        let whole = parts.indices[1].iter().map(|&v| place(v));
        let divided = parts.divided[1].iter().map(|p| p.place(place));
        for at in whole.chain(divided) {
            if (at - face.centre).length() < face.radius {
                lowest = lowest.max(-shape.within(at, face.axis).0.above(at));
            }
        }
    }
    assert!(lowest < 0.01, "wood stands {lowest} m out of the face");
    // The trunk's face hides the foot, which shows none beside it.
    for foot in &cut.parting.feet {
        assert!(cut.ends.iter().all(|end| end.run != foot.run));
        let from = cut.stems.of[foot.run as usize];
        assert_eq!(from, cut.stems.of[trunk], "it falls with the trunk");
        assert!(foot.centre.distance(face.centre) + foot.radius < face.radius);
    }
    assert!(!cut.parting.feet.is_empty());
}

/// Both halves of a foot end in the trunk's face, where neither shows.
#[test]
fn a_foot_ends_in_the_face_that_hides_it() {
    let mut tree = oak();
    let old = tree.mesh.wood.clone().unwrap();
    let cut = tree.cut(&above(OVER), &CutTool::CHAINSAW).unwrap().unwrap();
    let trunk = trunk(&tree.mesh.curve);
    let face = cut.ends.iter().find(|end| end.run as usize == trunk);
    let face = face.unwrap();
    let place = |chunk: &crate::surface::SurfaceChunk, v: u16| {
        let [x, y, z] = chunk.positions.as_chunks::<3>().0[usize::from(v)];
        Vec3::new(x.into(), y.into(), z.into())
    };
    let wood = tree.mesh.wood.as_ref().unwrap();
    for foot in &cut.parting.feet {
        let beyond = |at: Vec3| face.shape.within(at, face.saw.axis).0.above(at);
        let (mut stands, mut hangs) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for piece in wood.run_table.iter().filter(|piece| piece.run == foot.run) {
            let chunk = &wood.chunks[piece.chunk as usize];
            let first = piece.span.first_index as usize;
            for &v in &chunk.indices[first..][..piece.span.index_count as usize] {
                stands = stands.max(beyond(place(chunk, v)));
            }
        }
        for (chunk, parts) in old.chunks.iter().zip(&cut.wood) {
            let mut from = [0; 2];
            for &(run, to) in &parts.fell {
                if run == foot.run {
                    let whole = parts.indices[1][from[0]..to[0]].iter();
                    let whole = whole.map(|&v| place(chunk, v));
                    let divided = parts.divided[1][from[1]..to[1]].iter();
                    let divided = divided.map(|p| p.place(|v| place(chunk, v)));
                    for at in whole.chain(divided) {
                        hangs = hangs.max(-beyond(at));
                    }
                }
                from = to;
            }
        }
        let far = "out of the stump and out of the piece, in metres";
        assert!(stands.max(hangs) < 0.001, "{stands} and {hangs} {far}");
    }
}

#[test]
fn a_foot_left_in_the_stump_stays_there() {
    let tree = oak();
    let curve = &tree.mesh.curve;
    let once = curve.parting(&above(OVER), &[]);
    let feet = under(curve, &once, OVER);
    assert!(!feet.is_empty());
    // What such a shoot bears past the cut falls with it.
    for (run, limb) in curve.runs.iter().enumerate() {
        let first = curve.points[limb.first as usize].along;
        if feet.contains(&(limb.parent as usize)) && first > once.kept[limb.parent as usize] {
            assert_eq!(once.kept[run], f64::NEG_INFINITY, "{run}");
        }
    }
    // A cut into it alone finds it inside the stump, whose bark stands.
    let foot = once.feet[0];
    let start = &curve.points[curve.runs[foot.run as usize].first as usize];
    let (low, high) = (start.centre.y + 0.005, foot.centre.y - 0.005);
    let beside = foot.centre.x + 0.001;
    let planes = [
        ([0.0, low, 0.0], [0.0, -1.0, 0.0]),
        ([0.0, high, 0.0], [0.0, 1.0, 0.0]),
        ([beside, 0.0, 0.0], [-1.0, 0.0, 0.0]),
    ];
    let into = curve.parting(&Solid::from_world([0.0; 3], 0.0, &planes), &once.kept);
    assert!(into.ends.iter().all(|end| end.run != foot.run));
    assert_eq!(into.kept[foot.run as usize], once.kept[foot.run as usize]);
    let higher = curve.parting(&above(3.0), &once.kept);
    assert_eq!(higher.kept, once.kept);
    // Cut under where it starts, it falls with the trunk.
    let lower = curve.parting(&above(0.5), &once.kept);
    for run in feet {
        assert!(once.kept[run].is_finite(), "{run}");
        assert_eq!(lower.kept[run], f64::NEG_INFINITY, "{run}");
    }
}

/// The wood over a slab sawn out of a trunk stands outside the slab, and falls.
#[test]
fn what_stands_over_a_slab_sawn_out_falls() {
    let tree = oak();
    let curve = &tree.mesh.curve;
    for low in [0.60, 0.65, OVER, 0.80, 1.30] {
        let high = low + 0.05;
        let parting = curve.parting(&slab(low, high), &[]);
        let trunk = trunk(curve);
        let mut over = 0;
        for (run, limb) in curve.runs.iter().enumerate() {
            let start = &curve.points[limb.first as usize];
            let past = start.along > parting.kept[trunk];
            if limb.parent as usize == trunk && past && start.centre.y > low {
                assert_eq!(parting.kept[run], f64::NEG_INFINITY, "{run} over {low}");
                over += 1;
            }
        }
        assert!(over > 5, "{over} limbs over {low}");
    }
}

/// One that comes through the face so flat that it would reach past its edge
/// is not hidden there, and falls whole.
#[test]
fn a_shoot_too_flat_for_the_face_falls() {
    let mut tree = oak();
    let curve = &mut tree.mesh.curve;
    let once = curve.parting(&above(OVER), &[]);
    let (foot, trunk) = (once.feet[0], trunk(curve) as u32);
    let face = once.ends.iter().find(|end| end.run == trunk).unwrap();
    let out = |x: f64, y: f64| Vec3::new(face.centre.x + x, OVER + y, face.centre.z);
    let first = curve.runs[foot.run as usize].first as usize;
    for (rise, hidden) in [(0.05, true), (0.005, false)] {
        curve.points[first].centre = out(0.01, -rise);
        curve.points[first + 1].centre = out(0.11, rise);
        let parting = curve.parting(&above(OVER), &[]);
        assert_eq!(parting.is_foot(foot.run), hidden, "it rises {rise} m");
        assert_eq!(parting.kept[foot.run as usize].is_finite(), hidden);
    }
    // Nor is one in a trunk that lies along the cut, whose face stands askew.
    curve.points[first].centre = out(0.01, -0.05);
    curve.points[first + 1].centre = out(0.11, 0.05);
    let run = curve.runs[trunk as usize];
    for point in &mut curve.points[run.first as usize..][..run.count as usize] {
        let up = point.centre.y - OVER;
        point.centre = out(up, 0.1 * up);
    }
    assert!(!curve.parting(&above(OVER), &[]).is_foot(foot.run));
}
