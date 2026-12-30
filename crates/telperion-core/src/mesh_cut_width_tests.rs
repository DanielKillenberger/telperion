//! A cut leaves a limb as wide as it was.
use super::*;
use crate::math::Vec3;
use crate::over_seeds::{over_seeds, worst_of, UNDER_ONE};
use crate::pipeline::grow::arena::Segment;
use crate::pipeline::grow::rings::Sawn;
use crate::presets::{self, Family};
use crate::surface::{Curve, CurvePoint, Saw};
use crate::tree::node_key;
use std::collections::BTreeMap;

const TREES: [(&str, f64); 3] = [
    ("silver-birch", 20.0),
    ("scots-pine", 30.0),
    ("oregon-white-oak", 30.0),
];

fn standing(id: &str, age: f64) -> StandingTree {
    let mut family = presets::by_identity(id).unwrap();
    family.age = age;
    StandingTree::grow(family).unwrap()
}

/// All that lies above `y`.
fn above(y: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])])
}

fn drawn(session: &GrowthSession, age: f64) -> Curve {
    let detail = pipeline::Detail::FULL;
    session.mesh_with_detail(age, detail, None).unwrap().0.curve
}

/// The radius each sawn limb ends with, by the wood the saw went through. A
/// twig's face names the limb that bears it: the widest is the limb's, if that
/// is sawn.
fn widths(session: &GrowthSession, age: f64) -> BTreeMap<u32, f64> {
    let curve = drawn(session, age);
    let mut out = BTreeMap::<u32, f64>::new();
    for saw in curve.saws.iter().filter(|saw| saw.years > 0) {
        let face = curve.faces.iter().find(|face| face.at == saw.run);
        let widest = out.entry(face.unwrap().wood).or_default();
        *widest = widest.max(saw.radius);
    }
    let sawn = made(session);
    out.retain(|wood, _| sawn.contains_key(wood));
    out
}

#[test]
fn a_cut_where_one_was_changes_nothing() {
    for (id, age) in TREES {
        let mut session = standing(id, age).session;
        let tool = CutTool::CHAINSAW;
        session.cut_with(&above(4.0), &tool).unwrap();
        let (faces, once) = (drawn(&session, age).faces, widths(&session, age));
        let again = session.cut_with(&above(4.0), &tool).unwrap();
        assert_eq!(again.removed_segments, 0, "{id}");
        assert!(once.len() > 1, "{id}");
        assert_eq!(once, widths(&session, age), "{id}");
        let mut replayed = standing(id, age).session;
        replayed.cut_with(&above(4.0), &tool).unwrap();
        assert_eq!(drawn(&replayed, age).faces, faces, "{id}");
    }
}

/// How wide the rings of each sawn limb and of the wood below it make its end,
/// by the wood. A piece comes down from the width of the wood it carries on to
/// its own, and a short one is cut before it is there: a year widens its end by
/// the two rings, each by its share.
fn made(session: &GrowthSession) -> BTreeMap<u32, f64> {
    let arena = session.inner.arena();
    let radius = |i: u32| {
        (arena.segs[i as usize].section / std::f64::consts::PI)
            .sqrt()
            .max(0.0015)
    };
    let of = |face: &Sawn| {
        let (own, piece) = (radius(face.seg), &arena.segs[face.seg as usize]);
        let beside = |s: &Segment| s.alive() && s.parent == piece.parent;
        let leads = !arena
            .segs
            .iter()
            .any(|s| beside(s) && s.section > piece.section);
        let below = if leads && piece.parent != u32::MAX {
            radius(piece.parent).max(own)
        } else {
            own
        };
        let share = (1.0 - piece.length / face.taper.reach.max(piece.length)).max(0.0);
        let wide = share * below + (1.0 - share - face.taper.lost) * own;
        (node_key(piece.key, 0), wide * face.drawn.girth)
    };
    arena.sawn.iter().map(of).collect()
}

/// A cut end widens by what its wood lays, no more and no less, however much
/// that is: a stub whose buds wake grows by a sixth in a year.
#[test]
fn a_cut_limb_grows_on_from_the_width_it_had() {
    const HAIR: f64 = 0.00005;
    let mut asked = 0;
    for (id, age) in TREES {
        let mut family = presets::by_identity(id).unwrap();
        family.age = age + 3.0;
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(age).unwrap();
        session.cut_with(&above(4.0), &CutTool::CHAINSAW).unwrap();
        let mut before = (widths(&session, age), made(&session));
        for year in 1..=3 {
            let age = age + f64::from(year);
            session.grow_to(age).unwrap();
            let after = (widths(&session, age), made(&session));
            for (wood, was) in &before.0 {
                // A stub without a leaf dies in a few years, face and all.
                let Some(is) = after.0.get(wood) else {
                    continue;
                };
                let (wider, laid) = (is - was, after.1[wood] - before.1[wood]);
                assert!(
                    (wider - laid).abs() < HAIR,
                    "{id}, year {year}: {was} m, {wider} m wider for {laid} m laid"
                );
                asked += 1;
            }
            before = after;
        }
    }
    assert!(asked > 50, "{asked} ends");
}

/// The radius from which a limb is a stem, held to 2 % of its width.
const STEM: f64 = 0.025;

/// The radius under which a shoot may not be found again where it was.
const TWIG: f64 = 0.003;

/// The sawn ends, each with the wood it is on.
fn sawn(curve: &Curve) -> impl Iterator<Item = (u32, Saw)> + '_ {
    let saws = curve.saws.iter().filter(|saw| saw.years > 0);
    saws.map(|saw| {
        let face = curve.faces.iter().find(|face| face.at == saw.run);
        (face.unwrap().wood, *saw)
    })
}

/// The widest sawn end on each wood, by the wood.
fn ends(curve: &Curve) -> BTreeMap<u32, Saw> {
    let mut out = BTreeMap::<u32, Saw>::new();
    for (wood, saw) in sawn(curve) {
        let widest = out.entry(wood).or_insert(saw);
        if saw.radius > widest.radius {
            *widest = saw;
        }
    }
    out
}

/// How far from its foot a limb was cut, and the radius of its bearer there.
fn from_foot(curve: &Curve, end: &LimbEnd) -> Option<(f64, f64)> {
    let run = &curve.runs[end.run as usize];
    let foot = curve.run_points(run)[0].along;
    let on = curve.run_points(curve.runs.get(run.parent as usize)?);
    let at = on.partition_point(|p| p.along < foot).min(on.len() - 1);
    Some((end.along - foot, on[at].radius))
}

/// The same as the tests asked it of the trees they name: an end is known by the
/// number of its wood and is the nearest of those, and nothing is left out but a
/// palm's leaf bases, which are no limbs.
fn by_number(family: &Family, height: f64) -> Vec<(Saw, Option<Saw>)> {
    let mut tree = StandingTree::grow(family.clone()).unwrap();
    let tool = CutTool::CHAINSAW;
    let cut = tree.cut(&above(height), &tool).unwrap().unwrap();
    tree.session.cut_with(&above(height), &tool).unwrap();
    let after = drawn(&tree.session, family.age);
    let after: Vec<_> = sawn(&after).collect();
    let before = ends(&cut.limbs).into_iter();
    let pair = |(wood, was): (u32, Saw)| {
        // Twigs that grew on one limb share its number: the nearest is meant.
        let apart = |is: &Saw| was.centre.distance(is.centre);
        let own = after
            .iter()
            .filter(|(on, _)| *on == wood)
            .map(|(_, is)| *is);
        let own = own.min_by(|a, b| apart(a).total_cmp(&apart(b)));
        let own = own.filter(|is| apart(is) < 2.0 * was.radius);
        // A thin limb leaves its bearer in the cut itself: the wood below then
        // shows its face.
        let below = || {
            let others = after.iter().filter(|(on, _)| *on != wood);
            let there = others.map(|(_, is)| *is);
            let there = there.filter(|is| apart(is) < was.radius + is.radius);
            there.max_by(|a, b| a.radius.total_cmp(&b.radius))
        };
        let is = own.or_else(below);
        assert!(is.is_some() || was.radius < TWIG, "{was:?} is gone");
        let is = is?;
        assert!(is.radius > 0.95 * was.radius, "{was:?}, {is:?}");
        // What another limb's face took in has no width left to compare.
        (own.is_some() || was.radius > STEM).then_some((was, Some(is)))
    };
    // One that begins over the cut, inside the wood that bears it, keeps a
    // hair of its length there and shows nothing.
    let shows = |(_, was): &(u32, Saw)| {
        let run = &tree.mesh.curve.runs[cut.parting.ends[was.run as usize].run as usize];
        was.centre.y < height + 1e-6 && !(run.dead && run.section.is_some())
    };
    before.filter(shows).filter_map(pair).collect()
}

/// A tree's cut ends, each as the standing tree was drawn there and as the
/// tree without the rest is drawn, or None where it is gone.
fn both_ways(family: &Family, height: f64) -> Vec<(Saw, Option<Saw>)> {
    let tree = StandingTree::grow(family.clone()).unwrap();
    as_left(tree, family.age, height)
}

/// The same of `tree`, which stands at `age`.
fn as_left(mut tree: StandingTree, age: f64, height: f64) -> Vec<(Saw, Option<Saw>)> {
    let tool = CutTool::CHAINSAW;
    let cut = tree.cut(&above(height), &tool).unwrap().unwrap();
    tree.session.cut_with(&above(height), &tool).unwrap();
    let curve = &tree.mesh.curve;
    let again = drawn(&tree.session, age);
    let after: Vec<_> = sawn(&again).collect();
    let foot = |curve: &Curve, run: u32| curve.run_points(&curve.runs[run as usize])[0].centre;
    let pair = |(wood, was): (u32, Saw)| {
        // Twigs that grew on one limb share its number: the nearest is meant.
        let apart = |is: &Saw| was.centre.distance(is.centre);
        let end = &cut.parting.ends[was.run as usize];
        let from = foot(curve, end.run);
        // Cut within the wood that bears it, it is told from that wood's own end
        // by where it begins.
        let within = from_foot(curve, end).is_some_and(|(way, bearer)| way < bearer);
        let same = |is: &Saw| !within || from.distance(foot(&again, is.run)) < was.radius;
        // A millimetre on may be past a joint, where the wood has the next number.
        let own = after
            .iter()
            .filter(|(on, is)| *on == wood || apart(is) < 1e-3);
        let own = own.map(|(_, is)| *is).filter(same);
        let wider = |is: &Saw| (is.radius - was.radius).abs();
        let unlike = |is: &Saw| apart(is) + wider(is);
        let own = own.min_by(|a, b| unlike(a).total_cmp(&unlike(b)));
        // A limb that lies almost level meets the saw farther along for a
        // millimetre it hangs higher.
        let on = 1e-3 / was.axis.normalized().y.abs();
        let aside = |is: &Saw| (is.centre - was.centre).cross(was.axis.normalized());
        let on_it = |is: &Saw| aside(is).length() < 0.05 * was.radius;
        let own = own.filter(|is| {
            apart(is) < 2.0 * was.radius || (apart(is) < 2.0 * was.radius + on && on_it(is))
        });
        // A thin limb leaves its bearer in the cut itself: the wood below then
        // shows its face.
        let below = || {
            let others = after.iter().filter(|(on, _)| within || *on != wood);
            let there = others.map(|(_, is)| *is);
            let there = there.filter(|is| apart(is) < was.radius + is.radius);
            there.max_by(|a, b| a.radius.total_cmp(&b.radius))
        };
        // The saw may take no more than a sliver of a tip, or leave it.
        let line = curve.run_points(&curve.runs[end.run as usize]);
        let past = line[line.len() - 1].along - end.along;
        let tip = was.radius < STEM && past < 2.0 * pipeline::SLIVER_M;
        match (own, own.or_else(below)) {
            (None, None) if was.radius < TWIG || tip => None,
            // What another limb's face took in has no width left to compare.
            (None, Some(is)) if was.radius < STEM && is.radius > 0.95 * was.radius => None,
            (_, is) => Some((was, is)),
        }
    };
    let shows = |(_, was): &(u32, Saw)| {
        let end = &cut.parting.ends[was.run as usize];
        let run = &curve.runs[end.run as usize];
        // One that begins over the cut, or is cut before it is out of the wood
        // that bears it, shows nothing. A palm's leaf base is no limb.
        let deep = from_foot(curve, end).is_some_and(|(way, bearer)| way + was.radius < bearer);
        was.centre.y < height + 1e-6 && !deep && !(run.dead && run.section.is_some())
    };
    // The shortest stub is drawn past where the saw came in, and wider.
    let met = |(wood, was): (u32, Saw)| {
        let end = &cut.parting.ends[was.run as usize];
        let line = curve.run_points(&curve.runs[end.run as usize]);
        let above = line.partition_point(|p| p.along < end.met);
        let [a, b] = [
            &line[above.clamp(1, line.len() - 1) - 1],
            &line[above.clamp(1, line.len() - 1)],
        ];
        let share = (end.met - a.along) / (b.along - a.along);
        let radius = a.radius + (b.radius - a.radius) * share;
        let radius = if end.met < end.along {
            radius
        } else {
            was.radius
        };
        (wood, Saw { radius, ..was })
    };
    let before = ends(&cut.limbs).into_iter();
    before.filter(shows).map(met).filter_map(pair).collect()
}

/// The trees these bars were measured on, of wood as stiff and as light as may
/// be. On an old oak's own wood a limb that runs almost level is drawn a little
/// off where it grew, and a level saw then meets it 0.4 m further along.
fn stiff(id: &str, age: Option<f64>, seed: u32) -> Family {
    let mut family = if id == "english-oak" {
        let values = include_str!("../tests/bark_folds/english-oak.json");
        crate::params::overlay(&Family::default(), &serde_json::from_str(values).unwrap()).unwrap()
    } else {
        presets::by_identity(id).unwrap()
    };
    family.age = age.unwrap_or(family.age);
    family.skeleton.seed = seed;
    (family.traits.wood.moe_gpa, family.traits.wood.rho_green) = (40.0, 100.0);
    family
}

/// How near the worst end of a cut tree comes to its bar, which is 1: every
/// stem within 2 % of its width and every thinner limb within 5 %, and the
/// stoutest where they stood.
fn off(pairs: Vec<(Saw, Option<Saw>)>, height: f64) -> f64 {
    let widest = pairs.iter().map(|(was, _)| was.radius).fold(0.0, f64::max);
    let each = pairs.iter().map(|(was, is)| {
        let Some(is) = is else {
            println!("{height} m, gone: {was:?}");
            return f64::INFINITY;
        };
        let r = was.radius;
        let most = if r > STEM { 0.02 } else { 0.05 };
        let wide = (is.radius / r - 1.0).abs() / most;
        // Its last piece still runs the way the whole limb ran there.
        let runs = was.axis.dot(is.axis);
        let turns = if runs > 0.0 {
            0.7 / runs
        } else {
            f64::INFINITY
        };
        let across = (is.centre - was.centre).cross(was.axis.normalized());
        let aside = across.length() / r / 0.05;
        let aside = if r < 0.5 * widest { 0.0 } else { aside };
        let worst = worst_of([wide, turns, aside]);
        if worst >= 1.0 {
            println!("{height} m, off {worst}: {was:?}, {is:?}");
        }
        worst
    });
    worst_of(each)
}

/// Cuts the tree of each of 24 seeds at each height.
fn on_every_seed<const N: usize>(id: &str, age: Option<f64>, heights: [f64; N]) {
    for height in heights {
        let of = |seed| off(both_ways(&stiff(id, age, seed), height), height);
        let name = format!("{id} cut at {height} m");
        over_seeds(&name, 24, UNDER_ONE, of).holds(24, UNDER_ONE);
    }
}

/// The trees these bars were first asked of.
#[test]
fn each_tree_named_ends_as_wide_as_it_was_drawn() {
    for (id, age, seed, heights) in [
        ("silver-birch", Some(20.0), 1, [2.0, 4.0]),
        ("scots-pine", Some(30.0), 1, [0.3, 4.0]),
        ("oregon-white-oak", Some(30.0), 1, [2.0, 6.0]),
        ("oregon-white-oak", Some(60.0), 3, [4.0, 8.0]),
        ("laurelin", None, 3, [4.0, 12.0]),
        ("telperion", None, 7, [2.0, 12.1]),
        ("oregon-white-oak", None, 3, [2.0, 3.0]),
        ("scots-pine", None, 3, [2.0, 4.0]),
        ("yoshino-cherry", None, 1, [1.0, 2.5]),
        ("date-palm", None, 1, [2.0, 4.0]),
    ] {
        for height in heights {
            let worst = off(by_number(&stiff(id, age, seed), height), height);
            assert!(worst < 1.0, "{id} of seed {seed} at {height} m: {worst}");
        }
    }
}

#[test]
fn the_forked_oak_named_ends_as_wide_as_it_was_drawn() {
    let oak = stiff("english-oak", None, 4);
    assert!(off(by_number(&oak, 3.0), 3.0) < 1.0);
}

#[test]
fn a_cut_limb_ends_as_wide_as_it_was_drawn() {
    on_every_seed("silver-birch", Some(20.0), [2.0, 4.0]);
    on_every_seed("yoshino-cherry", None, [1.0, 2.5]);
    on_every_seed("date-palm", None, [2.0, 4.0]);
}

#[test]
fn a_cut_pine_s_limbs_end_as_wide_as_they_were_drawn() {
    on_every_seed("scots-pine", None, [2.0, 4.0]);
}

#[test]
fn a_pine_of_30_years_ends_as_wide_as_it_was_drawn() {
    on_every_seed("scots-pine", Some(30.0), [0.3, 4.0]);
}

#[test]
fn a_cut_oak_s_limbs_end_as_wide_as_they_were_drawn() {
    on_every_seed("oregon-white-oak", Some(30.0), [2.0, 6.0]);
    on_every_seed("oregon-white-oak", None, [2.0, 3.0]);
}

#[test]
fn an_old_oak_s_limbs_end_as_wide_as_they_were_drawn() {
    on_every_seed("oregon-white-oak", Some(60.0), [4.0, 8.0]);
}

#[test]
fn a_golden_tree_s_limbs_end_as_wide_as_they_were_drawn() {
    on_every_seed("laurelin", None, [4.0]);
}

#[test]
fn a_golden_tree_cut_high_ends_as_wide_as_it_was_drawn() {
    on_every_seed("laurelin", None, [12.0]);
}

#[test]
fn a_silver_tree_s_limbs_end_as_wide_as_they_were_drawn() {
    on_every_seed("telperion", None, [2.0]);
}

#[test]
fn a_silver_tree_cut_high_ends_as_wide_as_it_was_drawn() {
    on_every_seed("telperion", None, [12.1]);
}

#[test]
fn a_cut_limb_that_stores_water_ends_as_wide_as_it_was_drawn() {
    for height in [0.7, 1.5] {
        let store = |seed| {
            let mut family = stiff("yoshino-cherry", None, seed);
            family.traits.wood.storage_parenchyma = 1.2;
            let wide = off(both_ways(&family, height), height);
            if seed == 1 {
                return wide.max(off(by_number(&family, height), height));
            }
            wide
        };
        let name = format!("a store cut at {height} m");
        over_seeds(&name, 24, UNDER_ONE, store).holds(24, UNDER_ONE);
    }
}

/// A side twig over 2 cm thick, sawn by its foot, where it still swells.
#[test]
fn a_thick_twig_ends_as_wide_as_it_was_drawn() {
    for (id, seed, height) in [("laurelin", 6, 11.0), ("telperion", 3, 13.0)] {
        let worst = off(both_ways(&stiff(id, None, seed), height), height);
        assert!(worst < 1.0, "{id} of seed {seed} at {height} m: {worst}");
    }
}

/// The same of a twig that is sawn a second time, a little shorter.
#[test]
fn a_thick_twig_sawn_again_ends_as_wide_as_it_was_drawn() {
    for (id, seed, height) in [("laurelin", 6, 11.0), ("telperion", 3, 13.0)] {
        let family = stiff(id, None, seed);
        let mut session = StandingTree::grow(family.clone()).unwrap().session;
        session
            .cut_with(&above(height), &CutTool::CHAINSAW)
            .unwrap();
        for lower in [0.002, 0.005, 0.01] {
            let height = height - lower;
            let tree = StandingTree::of(session.clone(), family.age).unwrap();
            let worst = off(as_left(tree, family.age, height), height);
            assert!(worst < 1.0, "{id} of seed {seed}, {lower} m lower: {worst}");
        }
    }
}

/// Its trunk parts into several stems near the ground. Three of its 24 seeds:
/// more at a time take over a gigabyte, and all of them minutes.
fn forked_oaks(three: u32) {
    let oak = |seed| {
        let seed = seed + 3 * three;
        off(both_ways(&stiff("english-oak", None, seed), 3.0), 3.0)
    };
    over_seeds("a forked oak", 3, UNDER_ONE, oak).holds(3, UNDER_ONE);
}

macro_rules! forked_oaks {
    ($($name:ident: $three:literal),*) => {$(
        #[test]
        fn $name() {
            forked_oaks($three);
        }
    )*};
}

forked_oaks! {
    every_stem_of_a_forked_oak_ends_as_wide_as_it_was_drawn: 0,
    forked_oaks_of_seeds_4_to_6: 1,
    forked_oaks_of_seeds_7_to_9: 2,
    forked_oaks_of_seeds_10_to_12: 3,
    forked_oaks_of_seeds_13_to_15: 4,
    forked_oaks_of_seeds_16_to_18: 5,
    forked_oaks_of_seeds_19_to_21: 6,
    forked_oaks_of_seeds_22_to_24: 7
}

/// Over a fork a limb is drawn beside its wood, so a corner that lies between
/// the two is met by the one through one face and by the other through the other.
#[test]
fn a_face_lies_in_the_plane_the_drawn_limb_met() {
    let family = stiff("oregon-white-oak", Some(20.0), 3);
    let on = |line: &[CurvePoint]| {
        let stout = line.len() > 4 && line[2].radius > 0.01;
        stout.then(|| (line[2].centre, line[3].centre - line[2].centre))
    };
    let met = faces_by_a_corner(&family, on);
    assert!(met > 20, "{met} faces");
}

/// The same of thick twigs, by their feet: they are drawn a millimetre or two
/// off their wood there.
#[test]
fn a_face_lies_in_the_plane_the_drawn_twig_met() {
    let on = |line: &[CurvePoint]| {
        let stout = line.len() > 1 && (0.006..0.012).contains(&line[1].radius);
        let [a, b] = [line[0].centre, line.get(1)?.centre];
        stout.then(|| (a.lerp(b, 0.6), b - a))
    };
    let met = faces_by_a_corner(&stiff("laurelin", None, 6), on);
    assert!(met > 20, "{met} faces");
}

/// Cuts twelve limbs of a tree, each by an edge of two sides just beside its
/// drawn middle at the place and the way `on` gives, and tells how many show
/// the same side once the tree is grown again: none may show the other.
fn faces_by_a_corner(family: &Family, on: impl Fn(&[CurvePoint]) -> Option<(Vec3, Vec3)>) -> usize {
    let grown = StandingTree::grow(family.clone()).unwrap();
    let whole = drawn(&grown.session, family.age);
    let lines = whole.runs.iter().filter(|run| !run.root && !run.trunk);
    let places = lines.filter_map(|run| on(whole.run_points(run)));
    let mut met = 0;
    for (at, way) in places.take(12) {
        let along = way.normalized();
        let side = along.cross(Vec3::new(0.3, 0.5, 0.8)).normalized();
        for side in [
            side,
            side * -1.0,
            along.cross(side),
            along.cross(side) * -1.0,
        ] {
            let corner = at + side * 2e-4;
            let faces = [side, side * -1.0].map(|side| {
                let out = side - along;
                ([corner.x, corner.y, corner.z], [out.x, out.y, out.z])
            });
            let region = Solid::from_world([0.0; 3], 0.0, &faces);
            let (mut session, tool) = (grown.session.clone(), CutTool::CHAINSAW);
            let cut = session.cut_drawn(&whole, &[], &region, &tool);
            let cut = cut.unwrap().unwrap();
            session.cut_with(&region, &tool).unwrap();
            let near = |curve: &Curve| {
                let apart = |saw: &Saw| saw.centre.distance(at);
                let there = sawn(curve).map(|(_, saw)| saw);
                let there = there.filter(|saw| apart(saw) < 3e-3);
                there.min_by(|a, b| apart(a).total_cmp(&apart(b)))
            };
            let after = drawn(&session, family.age);
            if let (Some(was), Some(is)) = (near(&cut.limbs), near(&after)) {
                let turned = is.plane.normal.dot(was.plane.normal);
                assert!(turned > 0.9, "{was:?}, {is:?}");
                met += 1;
            }
        }
    }
    met
}

/// How far the feet of the side limbs on cut limbs stand out of the wood they
/// are drawn on, in its radii, by the way each foot is from its bearer's end.
fn feet(curve: &Curve) -> Vec<f64> {
    let on_cut = |run: &&crate::surface::CurveRun| {
        !run.trunk && curve.runs.get(run.parent as usize).is_some_and(|on| on.cut)
    };
    let out = |run: &crate::surface::CurveRun| {
        let foot = curve.run_points(run)[0].centre;
        let bearer = curve.run_points(&curve.runs[run.parent as usize]);
        let from = bearer.windows(2).map(|pair| {
            let way = pair[1].centre - pair[0].centre;
            let share = (foot - pair[0].centre).dot(way) / way.dot(way);
            let share = share.clamp(0.0, 1.0);
            let radius = pair[0].radius + (pair[1].radius - pair[0].radius) * share;
            foot.distance(pair[0].centre + way * share) / radius
        });
        from.fold(f64::INFINITY, f64::min)
    };
    curve.runs.iter().filter(on_cut).map(out).collect()
}

/// Where a cut end stands beside its wood, the side limbs near it come along.
#[test]
fn a_side_limb_stands_on_its_cut_bearer_as_it_is_drawn() {
    for (id, age, seed, height) in [
        ("telperion", None, 7, 12.1),
        ("english-oak", None, 4, 1.0),
        ("english-oak", None, 4, 3.0),
        ("oregon-white-oak", Some(60.0), 3, 4.0),
        ("oregon-white-oak", Some(60.0), 3, 8.0),
        ("laurelin", None, 3, 12.0),
    ] {
        let family = stiff(id, age, seed);
        let mut session = StandingTree::grow(family.clone()).unwrap().session;
        session
            .cut_with(&above(height), &CutTool::CHAINSAW)
            .unwrap();
        let mut out = feet(&drawn(&session, family.age));
        out.sort_by(f64::total_cmp);
        let worst = out.last().copied().unwrap_or(0.0);
        println!("FEET {id} {height}: {} limbs, worst {worst:.3}", out.len());
        assert!(worst < 1.0, "{id} at {height} m: {worst} radii");
    }
}

/// Its canes stand on feet of their own, and it is drawn at twice its size.
fn spreading_stool() -> Family {
    let mut family = stiff("european-beech", Some(15.0), 7);
    let form = &mut family.traits.form;
    form.height_scale = 9.0;
    form.shoot_max_m = 0.55;
    form.apical_control = 0.34;
    form.branch_readiness = 3.2;
    form.sympodial_abort = 0.25;
    form.neighbour_closeness = 0.0;
    form.basitony = 1.0;
    form.basal_stool_spread = 1.0;
    family.supernatural.enabled = true;
    family.supernatural.scale = 2.0;
    family
}

/// A cane on ground of its own goes with its foot, as a trunk does, though the
/// saw is put round no more than that foot.
#[test]
fn a_cane_whose_foot_is_in_the_cut_goes() {
    let family = spreading_stool();
    let tree = StandingTree::grow(family.clone()).unwrap();
    let whole = drawn(&tree.session, family.age);
    let canes = whole.runs.iter().enumerate();
    let canes = canes.filter(|(_, run)| run.parent == u32::MAX && !run.trunk && !run.root);
    let mut gone = 0;
    for (cane, run) in canes {
        let line = whole.run_points(run);
        let (foot, wide) = (line[0].centre, line[0].radius);
        let way = (line[1].centre - foot).normalized();
        let region = around(foot, way, 0.3 * wide, 2.0 * wide);
        let mut tree = StandingTree::grow(family.clone()).unwrap();
        let cut = tree.cut(&region, &CutTool::CHAINSAW).unwrap().unwrap();
        assert!(cut.parting.kept[cane].is_finite(), "{cane} on screen");
        let done = tree.session.cut_with(&region, &CutTool::CHAINSAW);
        assert!(done.unwrap().severed > 0, "{cane} grown again");
        let tip = line[line.len() - 1].centre;
        let again = drawn(&tree.session, family.age);
        let left = again.points.iter().map(|p| p.centre.distance(tip));
        assert!(left.fold(f64::MAX, f64::min) > wide, "{cane} stands");
        gone += 1;
    }
    println!("{gone} canes");
    assert!(gone > 2);
}

/// What lies round `foot`: `up` along `way` and `aside` across it.
fn around(foot: Vec3, way: Vec3, up: f64, aside: f64) -> Solid {
    let side = way.cross(Vec3::new(0.3, 0.5, 0.8)).normalized();
    let other = way.cross(side);
    let faces = [way, way * -1.0, side, side * -1.0, other, other * -1.0].map(|out| {
        let at = foot + out * if out.dot(way) > 0.5 { up } else { aside };
        ([at.x, at.y, at.z], [out.x, out.y, out.z])
    });
    Solid::from_world([0.0; 3], 0.0, &faces)
}

#[test]
fn a_spreading_stool_s_canes_end_as_wide_as_they_were_drawn() {
    let family = spreading_stool();
    let mut canes = 0;
    for height in [0.1, 0.2] {
        assert!(off(by_number(&family, height), height) < 1.0);
        // Every cane stands where it did, the thin ones too.
        for (was, is) in by_number(&family, height) {
            let is = is.unwrap();
            let across = (is.centre - was.centre).cross(was.axis.normalized());
            let aside = across.length() / was.radius;
            assert!(was.radius < 0.01 || aside < 0.05, "{height} m: {aside}");
            canes += 1;
        }
    }
    assert!(canes > 5, "{canes} canes");
}

/// All beyond the middle of a short limb, and nothing of what stands beside it.
fn beyond_the_middle(line: &[crate::surface::CurvePoint]) -> (Vec3, Solid) {
    let [foot, tip] = [line[0].centre, line[line.len() - 1].centre];
    let (middle, along) = (foot.lerp(tip, 0.6), (tip - foot).normalized());
    let side = along.cross(Vec3::new(0.3, 0.5, 0.8)).normalized();
    let other = along.cross(side);
    let away = 4.0 * line[0].radius;
    let faces = [along * -1.0, side, side * -1.0, other, other * -1.0].map(|out| {
        let at = middle + out * if out.dot(along) < -0.5 { 0.0 } else { away };
        ([at.x, at.y, at.z], [out.x, out.y, out.z])
    });
    (middle, Solid::from_world([0.0; 3], 0.0, &faces))
}

#[test]
fn a_narrowing_side_shoot_cut_past_its_middle_keeps_its_width() {
    narrowing("yoshino-cherry", 1..=6);
}

/// At twelve the pine is drawn in spring, with its new shoots half out.
#[test]
fn a_shoot_cut_while_it_opens_keeps_its_width() {
    narrowing("scots-pine", 1..=3);
}

fn narrowing(id: &str, seeds: std::ops::RangeInclusive<u32>) {
    let mut asked = 0;
    for seed in seeds {
        let family = stiff(id, Some(12.0), seed);
        let grown = StandingTree::grow(family.clone()).unwrap();
        let whole = drawn(&grown.session, family.age);
        let lines = whole.runs.iter().filter(|run| !run.root && !run.trunk);
        let lines = lines.map(|run| whole.run_points(run));
        let short = lines.filter(|line| {
            let long = line[line.len() - 1].along - line[0].along;
            line.len() == 2
                && long < 0.25
                && line[1].radius < 0.9 * line[0].radius
                && line[0].radius < 0.004
        });
        for line in short.take(8) {
            let (middle, region) = beyond_the_middle(line);
            let mut tree = StandingTree::grow(family.clone()).unwrap();
            let tool = CutTool::CHAINSAW;
            let Some(cut) = tree.cut(&region, &tool).unwrap() else {
                continue;
            };
            tree.session.cut_with(&region, &tool).unwrap();
            let near = |curve: &Curve| {
                let apart = |saw: &Saw| saw.centre.distance(middle);
                let there = sawn(curve).map(|(_, saw)| saw);
                let nearest = there.min_by(|a, b| apart(a).total_cmp(&apart(b)))?;
                (apart(&nearest) < 1.5e-3).then_some(nearest.radius)
            };
            // A twig laid along its bearer is no limb of its own.
            let after = drawn(&tree.session, family.age);
            if let (Some(was), Some(is)) = (near(&cut.limbs), near(&after)) {
                assert!((is / was - 1.0).abs() < 0.05, "{id}: {was} m, {is} m");
                asked += 1;
            }
        }
    }
    assert!(asked > 5, "{asked} shoots");
}
