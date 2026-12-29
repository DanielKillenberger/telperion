use super::*;
use crate::math::Vec3;
use crate::presets;
use crate::surface::{FaceMesh, SurfaceChunk};
use std::collections::BTreeMap;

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

#[test]
fn prickles_fall_with_the_wood_they_stand_on() {
    let mut family = family("european-beech");
    family.traits.form.prickle_density = 200.0;
    family.traits.form.prickle_life = 40.0;
    let mut tree = StandingTree::grow(family).unwrap();
    let all = tree.prickles.len();
    // Askew, so that the bark is cut half a metre higher on one side.
    let slant = Solid::from_world([0.0; 3], 0.0, &[([0.0, 1.0, 0.0], [-1.0, -1.0, 0.0])]);
    let cut = tree.cut(&slant, &CutTool::CHAINSAW).unwrap().unwrap();
    let stood = &tree.mesh.thorns.as_ref().unwrap().foliage.instances;
    let fell: Vec<usize> = cut.prickles.iter().map(|p| p[0] as usize).collect();
    assert!(!fell.is_empty() && fell.len() < all);
    for k in 0..all {
        let at = stood.position(k);
        let over = (at.y + at.x - 1.0) * 0.5f64.sqrt();
        // Limbs that cross the cut's plane elsewhere stay or go with the trunk.
        if at.y < 2.0 && at.x.hypot(at.z) < 0.3 && over.abs() > 1e-3 {
            assert_eq!(fell.contains(&k), over > 0.0, "{over} m over the cut");
        }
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

/// A twig's foot is drawn within its bearer, a hair into a cut the bearer
/// stands clear of. The rebuilt tree kept the twig and the parted one lost it.
#[test]
fn a_trunk_whose_foot_is_in_the_cut_goes() {
    let tree = standing("silver-birch");
    let curve = &tree.mesh.curve;
    let foot = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.02, 0.0], [0.0, 1.0, 0.0])]);
    let trunk = curve.runs.iter().position(|run| run.trunk).unwrap();
    let points = &curve.points[curve.runs[trunk].first as usize..];
    assert!(points[0].centre.y < 0.02 && points[0].radius > 0.05);
    let kept = curve.parting(&foot, &[]).kept;
    assert!(kept[trunk] < points[0].along + 0.002, "{}", kept[trunk]);
}

#[test]
fn a_twig_that_leaves_the_cut_at_its_foot_stays() {
    let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, 3.3, 0.0], [0.0, -1.0, 0.0])]);
    let past = |heights: [f64; 3], reach| {
        let line = heights.into_iter().zip([4.0, 4.01, 4.3]);
        above.past_foot(line.map(|(y, d)| (Vec3::new(0.5, y, 1.7), d)), reach)
    };
    // It is out before its second point, and what goes in later is a cut.
    assert_eq!(past([3.3005, 3.296, 3.15], 0.002), 4.01);
    assert_eq!(past([3.3005, 3.296, 3.4], 0.002), 4.01);
    for (heights, reach) in [
        ([3.3005, 3.296, 3.15], 0.001),
        ([3.3005, 3.31, 3.4], 0.002),
        ([3.3005, 3.31, 3.15], 0.002),
        ([3.29, 3.31, 3.4], 0.002),
    ] {
        assert_eq!(past(heights, reach), 4.0, "{heights:?}");
    }
}
