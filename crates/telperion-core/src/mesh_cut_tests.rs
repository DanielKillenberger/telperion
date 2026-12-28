use super::*;
use crate::math::Vec3;
use crate::presets;
use crate::surface::{FaceMesh, SurfaceChunk};
use std::collections::{BTreeMap, BTreeSet};

fn family(id: &str) -> crate::presets::Family {
    let mut family = presets::by_identity(id).unwrap();
    family.age = family.age.min(25.0);
    family
}

fn standing(id: &str) -> StandingTree {
    StandingTree::grow(family(id)).unwrap()
}

/// All that lies above `y`.
fn above(y: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])])
}

fn area_of(corners: [Vec3; 3]) -> f64 {
    let [a, b, c] = corners;
    0.5 * (b - a).cross(c - a).length()
}

fn at(chunk: &SurfaceChunk, v: u16) -> Vec3 {
    let [x, y, z] = chunk.positions.as_chunks::<3>().0[usize::from(v)];
    Vec3::new(x.into(), y.into(), z.into())
}

fn area(chunk: &SurfaceChunk, indices: &[u16]) -> f64 {
    let corners = indices.as_chunks::<3>().0.iter();
    corners.map(|t| area_of(t.map(|v| at(chunk, v)))).sum()
}

fn wood(tree: &StandingTree) -> f64 {
    let chunks = tree.mesh.wood.as_ref().unwrap().chunks.iter();
    chunks.map(|c| area(c, &c.indices)).sum()
}

#[test]
fn what_stays_and_what_falls_add_up_to_the_tree() {
    for tool in [CutTool::CHAINSAW, CutTool::BREAK] {
        let mut tree = standing("silver-birch");
        let old = tree.mesh.wood.clone().unwrap();
        let (before, leaves) = (wood(&tree), tree.leaves.len());
        let cut = tree.cut(&above(1.0), &tool).unwrap().unwrap();
        let mut fallen = 0.0;
        for (chunk, parts) in old.chunks.iter().zip(&cut.wood) {
            fallen += area(chunk, &parts.indices[1]);
            let point = |p: &crate::surface::Between| {
                let [a, b] = [p.from, p.to].map(|v| at(chunk, v));
                a + (b - a) * f64::from(p.share)
            };
            let corners = parts.divided[1].as_chunks::<3>().0;
            fallen += corners
                .iter()
                .map(|t| area_of([0, 1, 2].map(|k| point(&t[k]))))
                .sum::<f64>();
        }
        let stays = wood(&tree);
        assert!(stays < 0.2 * before, "a stump is little of a tree");
        assert!((stays + fallen - before).abs() < 1e-4 * before);
        assert!(
            cut.leaves.len() > leaves * 99 / 100,
            "few leaves hang on a stump"
        );
    }
}

/// A limb that leaves the trunk just over a cut is drawn from some way under
/// it, in the trunk's wood: it stood out of the fallen piece's face as a knob.
#[test]
fn no_limb_stands_out_of_a_trunks_face() {
    for (height, seed) in [(1.3, 7), (3.464, 7), (2.0, 16)] {
        let mut family = presets::by_identity("silver-birch").unwrap();
        (family.age, family.skeleton.seed) = (20.0, seed);
        let mut tree = StandingTree::grow(family).unwrap();
        let old = tree.mesh.wood.clone().unwrap();
        let cut = tree.cut(&above(height), &CutTool::CHAINSAW).unwrap();
        let cut = cut.unwrap();
        let girth = |end: &crate::surface::CutEnd| end.saw.radius;
        let ends = cut.ends.iter();
        let trunk = ends.max_by(|a, b| girth(a).total_cmp(&girth(b))).unwrap();
        // How far wood stands across the face, within the trunk.
        let across = |p: Vec3, side: f64| {
            let off = p - trunk.saw.centre;
            let within = off.x.hypot(off.z) < 0.9 * trunk.saw.radius;
            if within {
                trunk.shape.above(p) * side
            } else {
                0.0
            }
        };
        // Of the limbs that leave it whole: their triangles' corners.
        let whole = |mesh: &crate::surface::SurfaceMesh| {
            let mut corners = vec![BTreeSet::new(); mesh.chunks.len()];
            for piece in &mesh.run_table {
                if cut.ends.iter().all(|end| end.run != piece.run) {
                    let all = &mesh.chunks[piece.chunk as usize].indices;
                    let own = &all[piece.span.first_index as usize..];
                    let own = &own[..piece.span.index_count as usize];
                    corners[piece.chunk as usize].extend(own.iter().copied());
                }
            }
            corners
        };
        let mut fallen: f64 = 0.0;
        for ((chunk, parts), own) in old.chunks.iter().zip(&cut.wood).zip(whole(&old)) {
            let uncut = parts.indices[1].iter().filter(|v| own.contains(v));
            let divided = parts.divided[1].iter().filter(|p| own.contains(&p.from));
            let divided = divided.map(|p| {
                let [a, b] = [p.from, p.to].map(|v| at(chunk, v));
                a + (b - a) * f64::from(p.share)
            });
            let drawn = uncut.map(|&v| at(chunk, v)).chain(divided);
            fallen = drawn.map(|p| across(p, -1.0)).fold(fallen, f64::max);
        }
        let mut stands: f64 = 0.0;
        let stump = tree.mesh.wood.as_ref().unwrap();
        for (chunk, own) in stump.chunks.iter().zip(whole(stump)) {
            let drawn = own.iter().map(|&v| across(at(chunk, v), 1.0));
            stands = drawn.fold(stands, f64::max);
        }
        assert!(
            fallen < 0.001,
            "{height} m, seed {seed}: {fallen} m under the piece"
        );
        assert!(
            stands < 0.001,
            "{height} m, seed {seed}: {stands} m over the stump"
        );
    }
}

/// How often each edge of `mesh` is one of a triangle's.
fn edges(mesh: &FaceMesh) -> BTreeMap<[u32; 2], usize> {
    let mut count = BTreeMap::new();
    for t in mesh.indices.as_chunks::<3>().0 {
        for k in 0..3 {
            let [a, b] = [t[k], t[(k + 1) % 3]];
            *count.entry([a.min(b), a.max(b)]).or_insert(0) += 1;
        }
    }
    count
}

#[test]
fn a_face_reaches_the_bark_all_the_way_round() {
    let slant = Solid::from_world([0.0; 3], 0.0, &[([0.0, 2.0, 0.0], [0.5, -1.0, 0.0])]);
    for (region, tool) in [
        (above(1.0), CutTool::CHAINSAW),
        (above(1.0), CutTool::BREAK),
        (slant, CutTool::AXE),
    ] {
        let mut tree = standing("scots-pine");
        let cut = tree.cut(&region, &tool).unwrap().unwrap();
        for (end, edge) in cut.ends.iter().zip(&cut.edges) {
            let made = |level| {
                let mut maker = end.shape.maker(level)?;
                maker.advance(&mut usize::MAX.clone())
            };
            let face = end.shape.coarsest().and_then(made).unwrap_or_default();
            let whole = end.shape.joined(&face, &edge.pieces);
            let place = |v: u32| {
                let [x, y, z] = whole.vertices[v as usize].position.map(f64::from);
                Vec3::new(x, y, z)
            };
            let open: Vec<_> = edges(&whole).into_iter().filter(|e| e.1 != 2).collect();
            assert!(open
                .iter()
                .all(|e| e.1 == 1 && e.0[0] as usize >= face.vertices.len().max(1)));
            let round: f64 = open
                .iter()
                .map(|([a, b], _)| place(*a).distance(place(*b)))
                .sum();
            let bark: f64 = edge.pieces.iter().map(|[a, b]| a.distance(*b)).sum();
            assert!(
                (round / bark - 1.0).abs() < 0.02,
                "{round} m of {bark} m of bark: {} points, radius {}, {tool:?}",
                edge.pieces.len(),
                end.saw.radius
            );
        }
    }
}

/// Also where the drawn tree is scaled or is a palm: both cuts end the same
/// stem, a hand's breadth apart at most.
#[test]
fn a_standing_tree_shows_the_years_a_cut_one_does() {
    for id in ["oregon-white-oak", "laurelin", "date-palm"] {
        let mut tree = standing(id);
        let cut = tree.cut(&above(1.0), &CutTool::AXE).unwrap().unwrap();
        let family = family(id);
        let age = family.age;
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(age).unwrap();
        session.cut_with(&above(1.0), &CutTool::AXE).unwrap();
        let real = session
            .mesh_with_detail(age, pipeline::Detail::FULL, None)
            .unwrap()
            .0;
        let widest = |curve: &Curve| {
            let sawn = curve.saws.iter().filter(|saw| saw.years > 0);
            let saw = *sawn.max_by(|a, b| a.radius.total_cmp(&b.radius)).unwrap();
            let face = curve.faces.iter().find(|face| face.at == saw.run);
            (face.unwrap().clone(), saw)
        };
        let [(mine, at), (theirs, there)] = [&cut.limbs, &real.curve].map(widest);
        assert_eq!(mine.rings, theirs.rings, "{id}");
        assert_eq!(
            (mine.sawn, mine.wood, mine.heartwood),
            (theirs.sawn, theirs.wood, theirs.heartwood)
        );
        assert!((at.centre.y - 1.0).abs() < 0.05, "{id}: {at:?}");
        assert!(at.centre.distance(there.centre) < 0.1, "{id}: {there:?}");
    }
}

/// Where limbs grew into each other the outline can step or fold: the search for
/// points to follow it never ended.
#[test]
fn a_cut_across_an_uneven_outline_ends() {
    let mut grown = family("laurelin");
    grown.age = 60.0;
    grown.skeleton.seed = 42;
    let side = Solid::from_world([0.0; 3], 0.0, &[([0.3, 0.0, 0.0], [-1.0, 0.0, 0.0])]);
    for tool in [CutTool::CHAINSAW, CutTool::BREAK] {
        let mut tree = StandingTree::grow(grown.clone()).unwrap();
        let cut = tree.cut(&side, &tool).unwrap().unwrap();
        for mut maker in cut.ends.iter().filter_map(|end| end.shape.maker(0)) {
            let mut looks = 40_000_000;
            assert!(maker.advance(&mut looks).is_some(), "{tool:?}");
        }
    }
}

/// A palm's old leaf bases lie almost along a level cut. Their faces stood out
/// of the stem like spikes.
#[test]
fn a_face_stays_within_its_bark() {
    for id in ["date-palm", "silver-birch"] {
        let mut tree = standing(id);
        let cut = tree.cut(&above(1.2), &CutTool::CHAINSAW).unwrap().unwrap();
        for (end, edge) in cut.ends.iter().zip(&cut.edges) {
            let far = |at: Vec3| at.distance(end.saw.centre);
            let bark = edge.pieces.iter().map(|p| far(p[0])).fold(0.0, f64::max);
            let maker = end.shape.maker(0);
            let face = maker.and_then(|mut maker| maker.advance(&mut usize::MAX.clone()));
            for (k, vertex) in face.iter().flat_map(|f| f.vertices.iter().enumerate()) {
                let [x, y, z] = vertex.position.map(f64::from);
                let at = Vec3::new(x, y, z);
                assert!(far(at) < 1.02 * bark, "{id}: {bark}");
                // The rim stands where the tool left the bark.
                if k < face.as_ref().unwrap().ring {
                    let off = end.shape.above(at).abs();
                    assert!(off < 0.002, "{id}: {off}");
                }
            }
        }
    }
}

/// The faces a cut left go with the limbs they end, and are named once.
#[test]
fn a_cut_names_the_ends_of_earlier_ones_it_takes() {
    let mut tree = standing("silver-birch");
    let mut cut = |y| {
        let cut = tree.cut(&above(y), &CutTool::CHAINSAW).unwrap().unwrap();
        let ends: Vec<u32> = cut.ends.iter().map(|end| end.run).collect();
        (ends, cut.bared)
    };
    let (high, none) = cut(4.0);
    assert!(high.len() > 1 && none.is_empty());
    let (middle, bared) = cut(2.0);
    assert_eq!(bared, high);
    let (_, bared) = cut(1.0);
    assert_eq!(bared, middle);
}

#[test]
fn a_second_cut_takes_what_the_first_one_left() {
    let mut tree = standing("silver-birch");
    let top = tree.mesh.bounds.max.y;
    let leaves = tree.leaves.len();
    let first = tree
        .cut(&above(0.7 * top), &CutTool::default())
        .unwrap()
        .unwrap();
    let between = wood(&tree);
    assert!(!first.leaves.is_empty() && first.leaves.len() < leaves);
    assert!(tree
        .cut(&above(0.8 * top), &CutTool::default())
        .unwrap()
        .is_none());
    assert_eq!(wood(&tree), between, "there is nothing up there any more");
    let second = tree.cut(&above(0.2), &CutTool::default()).unwrap().unwrap();
    assert_eq!(second.ends.len(), 1, "below its lowest limb");
    assert_eq!(first.leaves.len() + second.leaves.len(), leaves);
    let chunks = &tree.mesh.wood.as_ref().unwrap().chunks;
    let highest = |c: &SurfaceChunk| {
        let drawn = c.indices.iter().map(|&v| at(c, v).y);
        drawn.fold(0.0, f64::max)
    };
    assert!(chunks.iter().map(highest).fold(0.0, f64::max) < 0.21);
}

/// A limb that begins where the cut goes has nothing left to say which way it
/// ran.
#[test]
fn a_limb_cut_off_where_it_begins_still_has_a_face() {
    let mut tree = standing("silver-birch");
    let curve = &tree.mesh.curve;
    let array = |v: Vec3| [v.x, v.y, v.z];
    let here = (0..curve.runs.len()).filter(|&run| curve.runs[run].parent != u32::MAX);
    let here = here.filter_map(|run| {
        let points = &curve.points[curve.runs[run].first as usize..];
        let away = (points[0].centre - points[1].centre).normalized();
        let start = array(points[0].centre + away * 1e-6);
        let here = Solid::from_world([0.0; 3], 0.0, &[(start, array(away))]);
        // Its bearer stands: it is cut off itself.
        let ends = curve.parting(&here, &[]).ends;
        ends.iter()
            .any(|end| end.run as usize == run)
            .then_some(here)
    });
    let here = here.into_iter().next().unwrap();
    let cut = tree.cut(&here, &CutTool::CHAINSAW).unwrap().unwrap();
    for end in &cut.ends {
        let whole = end.saw.centre.length() + end.saw.axis.length();
        assert!(
            whole.is_finite() && end.saw.axis.length() > 0.9,
            "{:?}",
            end.saw
        );
    }
}
