//! What a cut's record of the twigs it met does to the twigs that stand, at
//! once and over the years after it.
use super::arena::{compute_arena_stocks, Arena};
use super::convert::{summer_limbs, tree_from_parts, tree_with_owners, SeasonPose};
use super::cut_twig_tests::{depth, Specimen, TREES};
use super::damage::{borne_leaf, margin, released, thin};
use super::environment_tests::{above, beyond, height, sprouts};
use super::rng::{key_mix, norm, sub};
use super::trim::{thin_twigs, Trim};
use super::{GrowthSession, ModelConstants, Solid};
use crate::math::Vec3;
use crate::over_seeds::{over_seeds, worst_of, UNDER_ONE};
use crate::pipeline::GrowInput;
use crate::presets::{Family, Preset};
use crate::tree::{NodeIdentity, NodeKind, Tree};
use std::collections::{HashMap, HashSet};

/// `TAG_TWIG` (`twigs.rs`): a limb's `tw`th twig is keyed by it.
const TWIG: u64 = 0x5457_4947;

struct Grown {
    family: Family,
    session: GrowthSession,
}

fn grown((preset, age, seed): Specimen) -> Grown {
    let mut family = match preset {
        Preset::NorwaySpruce => crate::controls::rising_spruce(),
        _ => preset.parameters(),
    };
    family.skeleton.seed = seed;
    let traits = family.traits.to_traits();
    let mut session = GrowthSession::begin(traits, ModelConstants::default(), seed.into());
    session.grow_to(age as u32);
    Grown { family, session }
}

impl Grown {
    fn cut(&mut self, region: &Solid) -> super::CutOutcome {
        self.session.cut(region, &self.family.canopy).unwrap()
    }

    /// The summer tree `arena` is drawn as, in this session's pose and light.
    fn drawn(&self, arena: &Arena) -> Tree {
        self.drawn_down_to(arena, 0.)
    }

    /// `drawn`, with twigs thinner than `least` as straight chords.
    fn drawn_down_to(&self, arena: &Arena, least: f64) -> Tree {
        let s = &self.session;
        let pose = s.try_sag().unwrap();
        let mut input = GrowInput::of(&self.family).unwrap();
        input.min_wood_radius = least;
        let season = SeasonPose::summer();
        let age = s.committed();
        tree_from_parts(
            arena,
            s.last_light(),
            &pose,
            age,
            s.traits(),
            &input,
            season,
        )
        .unwrap()
    }
}

/// Each drawn twig node by its identity.
fn twigs(tree: &Tree) -> HashMap<NodeIdentity, usize> {
    let nodes = tree.nodes.iter().enumerate();
    let twig = nodes.filter(|(_, n)| n.kind == NodeKind::Twig);
    twig.map(|(i, n)| (n.identity, i)).collect()
}

/// `after` with no record of the cut, and every limb it trimmed given back
/// the shoots it had in `before`; those the cut shortened too, by their share.
fn untrimmed(before: &Arena, after: &Arena) -> Arena {
    let old = before.segs.iter().enumerate();
    let old: HashMap<u64, usize> = old.map(|(i, s)| (s.key, i)).collect();
    let mut whole = after.clone();
    whole.cohorts.clear();
    for (i, s) in after.segs.iter().enumerate() {
        let (share, was) = (after.trim_share(i), old[&s.key]);
        let mut all = after.seg_cohorts(i).to_vec();
        if share < 1. && s.length == before.segs[was].length {
            all = before.seg_cohorts(was).to_vec();
        } else if share > 0. && share < 1. && !all.is_empty() {
            let shoots = f64::from(after.seg_shoots(i));
            all[0].shoot_count += ((shoots / share).round() - shoots) as u32;
            all[0].leaf_area += after.seg_leaf_area(i) * (1. / share - 1.);
        }
        whole.segs[i].cohort_start = whole.cohorts.len() as u32;
        whole.segs[i].cohort_len = all.len() as u16;
        whole.cohorts.extend(all);
    }
    whole.trims.clear();
    whole.twig_ends.clear();
    whole
}

/// A limb a cut left without a leaf keeps the stubs of the twigs it met for the
/// rest of the year, and draws no other twig, and a twig it left without one
/// ends inside the wood of its limb.
fn assert_no_bare_stub(arena: &Arena, tree: &Tree) {
    let drawn = twigs(tree);
    let stripped = arena.trims.iter().filter(|t| t.share <= 0.);
    for limb in stripped.map(|t| &arena.segs[t.seg as usize]) {
        let first = |tw| key_mix(key_mix(limb.key, TWIG, tw, 0), 1, 0x7477, 0);
        let bears = (0..64).filter_map(|tw| drawn.get(&NodeIdentity::lineage(first(tw))));
        let grew_on = |&&at: &&usize| {
            let run = tree.nodes[at].branch;
            let run = tree.nodes[at..].iter().take_while(|n| n.branch == run);
            !run.last().unwrap().cut
        };
        let of_year = arena.unfolded.is_some();
        assert_eq!(
            bears.clone().filter(grew_on).count(),
            0,
            "a leafless limb's twig"
        );
        assert!(of_year || bears.count() == 0, "a leafless limb's stub");
    }
    let bearers = tree.carried.iter().flat_map(|c| &c.bearers);
    let leafy: HashSet<u32> = bearers.flat_map(|b| &b.spans).map(|s| s.node).collect();
    // By its first node, each twig with all that stands on it: the way its
    // farthest node lies from its foot, and whether it bears a leaf.
    let mut whole: HashMap<u32, (f64, bool)> = HashMap::new();
    let mut first = vec![0; tree.nodes.len()];
    for (i, n) in tree.nodes.iter().enumerate() {
        if n.kind != NodeKind::Twig {
            continue;
        }
        let on = n.parent.unwrap() as usize;
        let fork = tree.nodes[on].kind == NodeKind::Twig;
        first[i] = if fork { first[on] } else { i as u32 };
        let foot = tree.nodes[first[i] as usize].parent.unwrap() as usize;
        let foot = &tree.nodes[foot];
        let twig = whole.entry(first[i]).or_insert((0., false));
        twig.0 = twig.0.max(n.position.distance(foot.position) / foot.radius);
        twig.1 |= leafy.contains(&(i as u32));
    }
    let bare = whole.values().filter(|t| !t.1).map(|t| t.0);
    let reach = worst_of(bare);
    println!("a bare twig reaches {reach:.2} radii of its limb");
    assert!(reach < 2.9, "a bare stub stands {reach} radii out");
}

/// How far the worst twig outside a cut of `tree` stands from where its limb
/// would put it whole, over the bar of a micrometre.
fn misplaced(tree: Specimen) -> f64 {
    let mut cut = grown(tree);
    let before = cut.session.arena().clone();
    cut.cut(&above(0.6 * height(&cut.session)));
    let after = cut.session.arena();
    let ends = after.twig_ends.iter().filter(|e| e.length > 0.);
    let mut worst = 0f64;
    let (left, whole) = (cut.drawn(after), cut.drawn(&untrimmed(&before, after)));
    assert_no_bare_stub(after, &left);
    let mut next = cut.session.arena().clone();
    next.unfolded = None;
    assert_no_bare_stub(&next, &cut.drawn(&next));
    let stood = twigs(&whole);
    let bearing: HashSet<u32> = left.nodes.iter().filter_map(|n| n.parent).collect();
    let (mut same, mut faces, mut wider) = (0, 0, 0f64);
    for (i, n) in left.nodes.iter().enumerate() {
        if n.kind != NodeKind::Twig {
            continue;
        }
        let was = &whole.nodes[stood[&n.identity]];
        let off = (n.position - was.position).length();
        if off < 1e-6 {
            same += usize::from(off == 0.);
            wider = worst_of([wider, (n.radius - was.radius).abs() / was.radius]);
            continue;
        }
        // Only a cut face stands elsewhere: part-way to where the node was.
        let from = whole.nodes[was.parent.unwrap() as usize].position;
        let way = was.position - from;
        let on = n.position - from;
        let aside = (on - way * (on.dot(way) / way.dot(way))).length();
        let face = n.cut && !bearing.contains(&(i as u32));
        worst = worst_of([worst, if face { aside } else { off } / 1e-6]);
        faces += usize::from(face);
    }
    let (count, all) = (ends.count(), stood.len());
    println!("{tree:?}: {all} nodes whole, {same} to the byte, {faces} faces of {count}, radius {wider:.1e}");
    assert!(faces > 0 && faces <= count);
    worst.max(wider / 1e-5)
}

/// Out of full leaf a limb stands higher by the leaf that is not there. A cut
/// takes some of it, and what stands keeps still until the next year bends it.
#[test]
fn no_wood_stirs_in_the_year_of_a_cut_whatever_leaf_hangs() {
    for tree in [
        (Preset::YoshinoCherry, 20., 3),
        // Here the branch that is given the lead bears its share of leaf.
        (Preset::YoshinoCherry, 20., 57),
        (Preset::SilverBirch, 20., 7),
    ] {
        let mut cut = grown(tree);
        let whole = cut.session.arena().clone();
        let hangs = |cut: &Grown| [0., 0.4, 1.].map(|load| cut.session.try_sag_at(load).unwrap());
        let before = hangs(&cut);
        let was: HashMap<u64, usize> = (whole.segs.iter().enumerate())
            .map(|(i, s)| (s.key, i))
            .collect();
        // Across the crown, and down through the leafy ends of its side.
        let reach = before[2].tips.iter().map(|tip| tip[0]).fold(0., f64::max);
        cut.cut(&above(0.6 * height(&cut.session)));
        for side in [0.8, 0.6, 0.4] {
            cut.cut(&beyond(side * reach));
        }
        let arena = cut.session.arena();
        let (mut robbed, mut most) = (0, 0f64);
        for (before, now) in before.iter().zip(&hangs(&cut)) {
            for (i, s) in arena.segs.iter().enumerate() {
                let k = was[&s.key];
                robbed += usize::from(arena.seg_leaf_area(i) < 0.9 * whole.seg_leaf_area(k));
                let left = s.length / whole.segs[k].length;
                let tip: [f64; 3] = std::array::from_fn(|a| {
                    before.bases[k][a] + left * (before.tips[k][a] - before.bases[k][a])
                });
                let off = |a: [f64; 3], b: [f64; 3]| norm(sub(a, b));
                most = most.max(off(before.bases[k], now.bases[i]));
                most = most.max(off(tip, now.tips[i]));
            }
        }
        println!("{tree:?}: {most:.1e} m at most, {robbed} limbs lost leaf");
        assert!(robbed > 0 && most < 1e-6, "{tree:?}: {most} m");
    }
}

/// Cuts of one year may take every leaf of a tree. The stubs of its twigs stand
/// on, and a limb that has no shoot left has none to thin.
#[test]
fn a_leafless_tree_keeps_its_stubs_for_the_year() {
    let mut cut = grown((Preset::SilverBirch, 20., 7));
    cut.cut(&above(0.5 * height(&cut.session)));
    let mut arena = cut.session.arena().clone();
    let stubs = |arena: &Arena| {
        let tree = cut.drawn(arena);
        let twigs = tree.nodes.iter().filter(|n| n.kind == NodeKind::Twig);
        twigs.filter(|n| n.cut).count()
    };
    let had = stubs(&arena);
    for i in 0..arena.segs.len() {
        thin(&mut arena, i, 0.);
        thin_twigs(&mut arena, i, 0.5);
        assert_eq!(arena.seg_shoots(i), 0);
    }
    assert!(had > 10);
    assert_eq!(stubs(&arena), had);
}

/// A tree saved before a limb's share was that of its foliage says that a limb
/// left with one shoot of one keeps all, and gives it a whole shoot's leaf.
#[test]
fn a_stub_of_a_tree_saved_before_hangs_what_it_has_room_for() {
    let mut cut = grown((Preset::SilverBirch, 6., 102));
    cut.cut(&above(1.));
    let mut next = cut.session.arena().clone();
    next.unfolded = None;
    next.trims.iter_mut().for_each(|trim| trim.share = 1.);
    let shoot = cut.session.traits().fine_shoot_leaf_m2;
    for cohort in &mut next.cohorts {
        cohort.leaf_area = shoot * f64::from(cohort.shoot_count);
    }
    let tree = cut.drawn(&next);
    let stubs = tree.carried.iter().flat_map(|c| &c.bearers).filter(|b| {
        let long = b.spans.iter().map(|span| {
            let [from, to] = span.endpoints(&tree);
            from.distance(to)
        });
        !b.spans.is_empty() && long.sum::<f64>() < 0.005
    });
    let leaf: Vec<_> = stubs.map(|b| b.eff_leaf).collect();
    println!("the leaf of the stubs under 5 mm: {leaf:?} m2");
    assert!(!leaf.is_empty() && worst_of(leaf) < 0.01 * shoot);
}

/// A crown of fronds at a limb's apex is no twig's: two cuts that take all its
/// twigs leave as much of the limb as one that does.
#[test]
fn two_cuts_leave_a_limb_the_fronds_that_one_does() {
    let mut arena = grown((Preset::SilverBirch, 6., 1)).session.arena().clone();
    for (fronds, left) in [(0.5, 0.5), (0.2, 0.9), (0., 0.3)] {
        let once = arena.kept(0, fronds, 0.);
        let first = arena.kept(0, fronds, left);
        arena.trims = vec![Trim {
            seg: 0,
            share: first as f32,
        }];
        let twice = first * arena.kept(0, fronds, 0.);
        assert!((once - twice).abs() < 1e-6, "{once} and {twice}");
        arena.trims.clear();
    }
}

#[test]
fn a_twig_outside_a_cut_stands_where_its_limb_would_put_it_whole() {
    assert!(misplaced(TREES[2]) < 1.);
    // On some trees a twig is placed a few micrometres off: 61 of 96 cherries
    // and 20 of 24 oaks have none. It was 78 cherries while a rule kept their
    // trunks bare: with more than twice the twigs below the cut, more trees
    // have one.
    let cherry = |seed| misplaced((Preset::YoshinoCherry, 26., seed));
    let cherries: Vec<f64> = (1..=96).map(cherry).collect();
    let cherry = |seed: u32| cherries[seed as usize - 1];
    // Three of 96 cherries have a twig over 23 micrometres off, the worst 57.
    // Six may, a false red in 32, and none more than twice as far.
    over_seeds("a cut cherry's twigs", 24, UNDER_ONE, cherry).holds(11, 115.);
    over_seeds("a cut cherry's worst twigs", 96, 23., cherry).holds(90, 115.);
    let oak = |seed| misplaced((Preset::OregonWhiteOak, 40., seed));
    over_seeds("a cut oak's twigs", 24, UNDER_ONE, oak).holds(15, 5.5);
}

/// Every primary twig drawn, by its limb's key and its number: the share of
/// the limb's drawn length it leaves at, its way out in the limb's own frame
/// (the limb itself sinks with the years), its length, and which way is up in
/// that frame, longer the higher the twig leaves.
type Seats = HashMap<(u64, u64), (f64, Vec3, f64, Vec3)>;

fn seats(g: &Grown) -> Seats {
    let (s, arena) = (&g.session, g.session.arena());
    let pose = s.try_sag().unwrap();
    let input = GrowInput::of(&g.family).unwrap();
    let (tree, _) = tree_with_owners(
        arena,
        s.last_light(),
        &pose,
        s.committed(),
        s.traits(),
        &input,
    )
    .unwrap();
    let limbs = summer_limbs(arena, &pose, s.committed(), s.traits(), &input.canopy);
    let spans = limbs.unwrap().spans;
    let first = twigs(&tree);
    let mut out = HashMap::new();
    for (i, limb) in arena.segs.iter().enumerate() {
        let Some(span) = &spans[i] else { continue };
        let yup = |p: [f64; 3]| Vec3::new(p[0], p[2], -p[1]);
        let (foot, way) = (yup(span.p0), yup(span.p1) - yup(span.p0));
        for tw in 0..64 {
            let run = key_mix(limb.key, TWIG, tw, 0);
            let id = NodeIdentity::lineage(key_mix(run, 1, 0x7477, 0));
            let Some(&n) = first.get(&id) else { continue };
            let mut at = tree.nodes[tree.nodes[n].parent.unwrap() as usize].position;
            let along = (at - foot).dot(way) / way.dot(way);
            let out_way = (tree.nodes[n].position - at).normalized();
            let (ahead, side) = (yup(pose.headings[i]), yup(pose.sides[i]));
            let framed = |v: Vec3| {
                let [x, y, z] = [ahead, side, ahead.cross(side)].map(|axis| v.dot(axis));
                Vec3::new(x, y, z)
            };
            let (out_way, up) = (framed(out_way), framed(Vec3::Y) * at.y);
            let branch = tree.nodes[n].branch;
            let mut length = 0.;
            for node in tree.nodes[n..].iter().take_while(|m| m.branch == branch) {
                length += (node.position - at).length();
                at = node.position;
            }
            out.insert((limb.key, tw), (along, out_way, length, up));
        }
    }
    out
}

fn quantiles(mut v: Vec<f64>) -> [f64; 3] {
    v.sort_by(f64::total_cmp);
    [0.5, 0.9, 1.].map(|q| v[(q * (v.len() - 1) as f64) as usize])
}

fn degrees_between(a: Vec3, b: Vec3) -> f64 {
    let cos = a.normalized().dot(b.normalized());
    cos.clamp(-1., 1.).acos().to_degrees()
}

/// How far the twigs of `ids` slid along their limbs and turned since `was`.
fn drift(was: &Seats, now: &Seats, ids: &HashMap<(u64, u64), f64>) -> (usize, [f64; 3], [f64; 3]) {
    let both = ids
        .keys()
        .filter_map(|id| Some((was.get(id)?, now.get(id)?)));
    let (slid, turned): (Vec<f64>, Vec<f64>) = both
        .map(|(a, b)| ((a.0 - b.0).abs(), degrees_between(a.1, b.1)))
        .unzip();
    (slid.len(), quantiles(slid), quantiles(turned))
}

/// Under this height, in metres, the soil steers a twig, not its limb.
const OVER_SOIL: f64 = 1.0;

/// The most degrees one twig of `tree` turns on its limb, past what the limb
/// itself turned, in one of the next three years, whole or cut at 0.6 of its
/// height. A limb below a cut rights itself fast, and its twigs turn with it.
fn sharpest_turn(tree: Specimen, cut: bool) -> f64 {
    let mut grown = grown(tree);
    if cut {
        grown.cut(&above(0.6 * height(&grown.session)));
    }
    let mut was = seats(&grown);
    let years = (1..=3).map(|year| {
        grown.session.grow_to(tree.1 as u32 + year);
        let now = seats(&grown);
        let past_its_limb = now.iter().filter_map(|(id, b)| {
            let a = was.get(id)?;
            let free = a.3.length().min(b.3.length()) > OVER_SOIL;
            free.then(|| degrees_between(a.1, b.1) - degrees_between(a.3, b.3))
        });
        let sharpest = worst_of(past_its_limb);
        was = now;
        sharpest
    });
    worst_of(years)
}

/// A twig turns with the years and never leaps to another side of its limb.
/// Before a limb kept where its flank stood at birth, some 36 twigs of a
/// spruce leapt by 80 to 150 degrees each year, on every seed. The limbs below
/// a cut swing up by as much as 50 degrees in a year; one that passes near
/// plumb on its way finds its level flank there, and its twigs turn to it: far,
/// and not to the other side.
#[test]
fn no_twig_leaps_round_its_limb() {
    for (name, cut, bar, worst) in [
        ("a spruce's sharpest twig", false, 45., 69.),
        ("a topped spruce's sharpest twig", true, 90., 135.),
    ] {
        let spruce = |seed| sharpest_turn((Preset::NorwaySpruce, 30., seed), cut);
        over_seeds(name, 8, bar, spruce).holds(7, worst);
    }
}

#[test]
fn a_cut_twig_stays_the_same_stub_for_ten_years() {
    for tree in TREES {
        let (mut cut, mut control) = (grown(tree), grown(tree));
        cut.cut(&above(0.6 * height(&cut.session)));
        let (first, whole) = (seats(&cut), seats(&control));
        let arena = cut.session.arena();
        let mut ends = HashMap::new();
        for e in &arena.twig_ends {
            let key = arena.segs[e.seg as usize].key;
            let tw = (0..64).find(|&tw| key_mix(key, TWIG, tw, 0) == e.run);
            if let Some(tw) = tw {
                ends.insert((key, tw), f64::from(e.length));
            }
        }
        let all: HashMap<(u64, u64), f64> = whole.keys().map(|&id| (id, 0.)).collect();
        for year in 0..=10u32 {
            cut.session.grow_to(tree.1 as u32 + year);
            control.session.grow_to(tree.1 as u32 + year);
            let (now, uncut) = (seats(&cut), seats(&control));
            for (id, end) in &ends {
                let length = now.get(id).map_or(0., |n| n.2);
                assert!(length < end + 1e-6, "{length} {end}");
            }
            // The same twig, on the side it left on, within what growth turns
            // any twig by; it may slide to a station a sprout adds.
            let (kept, slid, turned) = drift(&first, &now, &ends);
            let (_, _, free) = drift(&whole, &uncut, &all);
            println!("{:?} +{year}: {kept} stubs, slid {slid:.2?}, turned {turned:.1?}, uncut {free:.1?}", tree.0);
            // Below a cut a spruce's limbs swing up, and its twigs turn with them.
            assert!(kept > 0 && slid[0] < 1e-3 && turned[1] < 45. && turned[2] < 90.);
        }
    }
}

/// Leaf drawn, in squared scales of one leaf, to a square metre of leaf grown,
/// on `tree` in the year `region` is cut from it and ten years on.
fn cover(tree: Specimen, region: Option<&Solid>) -> [f64; 2] {
    let mut family = tree.0.parameters();
    family.age = tree.1 + 10.;
    family.skeleton.seed = tree.2;
    let mut drawn = crate::mesh::GrowthSession::begin(family).unwrap();
    let mut inner = grown(tree);
    drawn.grow_to(tree.1).unwrap();
    if let Some(region) = region {
        // The one cuts a limb by its drawn line, the other by its straight wood.
        let (shown, grown) = (drawn.cut(region).unwrap(), inner.cut(region));
        assert!((shown.removed_carbon / grown.removed_carbon - 1.0).abs() < 0.01);
    }
    [0., 10.].map(|years| {
        let at = tree.1 + years;
        drawn.grow_to(at).unwrap();
        inner.session.grow_to(at as u32);
        let leaves = drawn.drawn_growth(at).unwrap().foliage.instances;
        let scale = |&l| leaves.reference.scale(l).powi(2);
        let cohorts = inner.session.arena().cohorts.iter();
        leaves.leaves.iter().map(scale).sum::<f64>() / cohorts.map(|c| c.leaf_area).sum::<f64>()
    })
}

/// The leaf drawn is the leaf kept. In the year of the cut a little goes with
/// the twigs' ends, where the saw meets the leaves standing over them; ten
/// years on none that shows. Kept needles are not drawn by their area, cut or
/// whole, so no spruce stands here. 41 of 48 cherries keep the bar.
#[test]
fn a_cut_tree_is_drawn_with_the_leaf_it_grew() {
    assert!(lost_leaf(TREES[1]) <= 1.);
    let cherry = |seed| lost_leaf((Preset::YoshinoCherry, 26., seed));
    over_seeds("a cut cherry's leaf", 8, 1., cherry).holds(5, 3.2);
}

/// How far the leaf drawn on `tree`, cut, is off the leaf it grew, over the bar.
fn lost_leaf(tree: Specimen) -> f64 {
    let whole = cover(tree, None);
    let high = height(&grown(tree).session);
    let mut worst = 0f64;
    for share in [0.6, 0.8] {
        let cut = cover(tree, Some(&above(share * high)));
        for (year, least) in [0.93, 0.99].into_iter().enumerate() {
            let part = cut[year] / whole[year];
            println!("{tree:?} {share} +{}: {part:.3}", 10 * year);
            // The cut can take a tree's life: it then grows and draws no leaf.
            if cut[year].is_nan() {
                continue;
            }
            worst = worst_of([worst, (1. - part) / (1. - least), (part - 1.) / 0.01]);
        }
    }
    worst
}

/// A limb is wounded by the share of its foliage a cut took. One that lost it
/// all dies back, but where a bud it woke carries it on.
#[test]
fn a_stripped_limb_dies_back_or_sprouts() {
    for (preset, age, _) in TREES[..2].iter().copied() {
        // The first four trees whose cut takes all the leaf of a limb it leaves:
        // a lone limb may well sprout.
        let cuts = (1..).map(|seed| {
            let mut cut = grown((preset, age, seed));
            cut.cut(&above(0.8 * height(&cut.session)));
            cut
        });
        let bare = |cut: &Grown| cut.session.arena().trims.iter().any(|t| t.share == 0.);
        let fates = cuts.filter(bare).take(4).map(|cut| fate(cut, age as u32));
        let (bared, left) = fates.fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        println!("{preset:?}: {left} of {bared} stripped limbs live");
        assert!(left < bared);
    }
}

/// How many limbs a cut has stripped, and how many of them live ten years on,
/// each by a sprout.
fn fate(mut cut: Grown, age: u32) -> (usize, usize) {
    let arena = cut.session.arena();
    let limb = |t: &Trim| (&arena.segs[t.seg as usize], t.share);
    let (stripped, thinned): (Vec<_>, Vec<_>) = arena
        .trims
        .iter()
        .map(limb)
        .partition(|(_, share)| *share == 0.);
    assert!(thinned.iter().all(|(s, _)| s.wound > 0));
    let mut mild = thinned
        .iter()
        .filter(|(s, share)| s.wound < 128 && *share > 0.5);
    assert!(mild.next().is_some());
    let stripped: HashSet<u64> = stripped.iter().map(|(s, _)| s.key).collect();
    cut.session.grow_to(age + 10);
    let segs = &cut.session.arena().segs;
    let alive = segs.iter().filter(|s| s.alive());
    let bears: HashSet<u32> = alive.map(|s| s.parent).collect();
    let left = (0..segs.len()).filter(|&i| segs[i].alive() && stripped.contains(&segs[i].key));
    let left: Vec<usize> = left.collect();
    assert!(left.iter().all(|&i| bears.contains(&(i as u32))));
    (stripped.len(), left.len())
}

#[test]
fn a_cut_through_twigs_alone_is_told_by_its_carbon() {
    let mut cut = grown(TREES[0]);
    let region = above(height(&cut.session) + 0.05);
    let stocks = |g: &Grown| compute_arena_stocks(g.session.arena(), g.session.traits()).total;
    let before = stocks(&cut);
    let out = cut.cut(&region);
    assert_eq!((out.severed, out.removed_segments), (0, 0));
    let gone = before - stocks(&cut);
    assert!(out.removed_carbon > 0. && (out.removed_carbon - gone).abs() < 1e-9 * before);
    assert!(out.removed_reserve > 0.);
    assert_eq!(cut.cut(&region), super::CutOutcome::default());
}

#[test]
fn a_twig_drawn_as_a_straight_chord_ends_at_the_cut_too() {
    for tree in TREES {
        let whole = grown(tree);
        let high = height(&whole.session);
        let block = Solid::cuboid([0.; 3], 0., [0.4, 0.7 * high, 0.], [0.4; 3], 0.6);
        let mut regions = [0.3, 0.45, 0.6, 0.8]
            .map(|share| above(share * high))
            .to_vec();
        regions.push(block);
        for (k, region) in regions.iter().enumerate() {
            let mut cut = grown(tree);
            cut.cut(region);
            let left = cut.drawn_down_to(cut.session.arena(), 0.014);
            let deep = left
                .nodes
                .iter()
                .map(|n| depth(region, n.position) - n.radius);
            let deep = deep.fold(f64::MIN, f64::max);
            println!("{:?} cut {k}: {deep:.4} m", tree.0);
            assert!(deep < 1e-3, "{:?} cut {k}: {deep} m inside", tree.0);
        }
    }
}

#[test]
fn a_thin_slab_cuts_the_twigs_it_crosses_and_their_carbon_tells_it() {
    let whole = grown(TREES[0]);
    let tree = whole.drawn(whole.session.arena());
    let bearing: HashSet<u32> = tree.nodes.iter().filter_map(|n| n.parent).collect();
    let tips = (0..tree.nodes.len())
        .filter(|&i| tree.nodes[i].kind == NodeKind::Twig && !bearing.contains(&(i as u32)));
    // The highest twig, met on its last piece, a bend's end, and at its joint.
    let high = |i: usize| tree.nodes[i].position.y;
    let tip = tips.max_by(|&a, &b| high(a).total_cmp(&high(b))).unwrap();
    let from = tree.nodes[tip].parent.unwrap() as usize;
    let (from, end) = (&tree.nodes[from], &tree.nodes[tip]);
    for share in [0., 0.5, 0.9] {
        let at = from.position + (end.position - from.position) * share;
        let mut cut = grown(TREES[0]);
        let half = [0.02, 2.5e-5, 0.02];
        let out = cut.cut(&Solid::cuboid([0.; 3], 0., [at.x, at.y, at.z], half, 0.));
        assert_eq!((out.severed, out.removed_segments), (0, 0));
        assert!(out.removed_carbon > 0., "nothing at {share}");
        let left = cut.drawn(cut.session.arena());
        let name = if share > 0. {
            end.identity
        } else {
            from.identity
        };
        let face = left.nodes.iter().find(|n| n.identity == name).unwrap();
        assert!((face.position - at).length() < 1e-3 && face.cut);
        assert!(share > 0. || left.nodes.iter().all(|n| n.identity != end.identity));
    }
}

/// The shoots of at least half strength that a wound calls from two metres of
/// wood in `pieces`, `held` buds in all, over `years`: the mean of a fine grid
/// of draws, a bud's own and each year's.
fn called(rate: f64, held: f64, pieces: f64, years: i32) -> f64 {
    const N: u32 = 2000;
    let (length, stock) = (2. / pieces, held / pieces);
    let grid = || (0..N).map(|k| (f64::from(k) + 0.5) / f64::from(N));
    // While it is asleep the bud is the same one every year.
    let of_one = |there: bool| {
        let chance = released(rate, length, stock, there);
        let woke = grid().filter(|&u| u < chance && margin(chance, (chance, rate), u) > 0.1);
        let woke = woke.count() as f64 / f64::from(N);
        (0..years)
            .map(|y| (1. - chance.min(1.)).powi(y) * woke)
            .sum::<f64>()
    };
    let there = grid().filter(|&own| own < stock).count() as f64 / f64::from(N);
    pieces * (there * of_one(true) + (1. - there) * of_one(false))
}

#[test]
fn a_wound_wakes_as_many_buds_whatever_pieces_the_wood_is_in() {
    // Two metres of wood, poor and rich in buds, in pieces of 40 cm to 2 cm. At
    // 7.5 the longest hold one and a half each.
    for held in [0.4, 3., 7.5, 20.] {
        let ask = f64::min(held, 2. * 2.25);
        let woke = [5., 10., 100.].map(|pieces| called(2.25, held, pieces, 1));
        for some in woke {
            assert!((some / woke[2] - 1.).abs() < 0.05, "{held}: {woke:?}");
            assert!(some > 0.85 * ask && some <= ask, "{held}: {woke:?}");
        }
        // What is not there does not come in a later year.
        if held < 5. {
            let later = called(2.25, held, 100., 8);
            assert!(later <= held, "{held}: {later} in eight years");
        }
    }
    assert_eq!(released(0., 2., 20., true), 0.);
    // No wound, no change to how strongly a bud wakes.
    assert_eq!(margin(0.3, (0., 0.), 0.1), 0.3 - 0.1);
}

/// Wood that grew in the year of the cut has met no summer, and still knows how
/// much leaf the cut took from it.
#[test]
fn a_cut_leaves_the_year_s_own_wood_its_leaf_to_remember() {
    let mut tree = grown((Preset::SilverBirch, 6., 1));
    let arena = tree.session.arena();
    let bore: HashMap<u64, f64> = arena
        .segs
        .iter()
        .map(|s| s.key)
        .zip(borne_leaf(arena))
        .collect();
    tree.cut(&above(0.7 * height(&tree.session)));
    let arena = tree.session.arena();
    let lost = arena.segs.iter().zip(borne_leaf(arena));
    let lost: Vec<_> = lost.filter(|(s, left)| *left < bore[&s.key]).collect();
    assert!(lost.iter().all(|(s, _)| s.peak_distal_leaf >= bore[&s.key]));
    let young = lost.iter().filter(|(s, _)| s.birth_year == 6).count();
    assert!(young > 0 && young < lost.len(), "{young} of {}", lost.len());
}

/// A young trunk grown in short pieces has less than one bud on each, and its
/// stump sprouts all the same.
#[test]
fn a_tree_cut_young_sprouts_again() {
    for (preset, at) in [(Preset::SilverBirch, 1.), (Preset::OregonWhiteOak, 0.5)] {
        let never = (1..=24).filter(|&seed| {
            let mut stump = grown((preset, 6., seed));
            assert!(stump.cut(&above(at)).severed > 0);
            stump.session.grow_to(14);
            sprouts(&stump.session, 6) == 0
        });
        let never: Vec<u32> = never.collect();
        assert!(never.is_empty(), "{preset:?} {never:?} never sprout");
    }
}

/// As its buds open, an evergreen limb still bears the leaf the saw left it:
/// by the metre where its wood was shortened, and where its twigs were.
#[test]
fn a_cut_limb_remembers_the_leaf_that_was_left_it() {
    let (mut shortened, mut trimmed) = (0, 0);
    for seed in 1..=8 {
        let mut tree = grown((Preset::ScotsPine, 13., seed));
        let whole: HashMap<_, _> = tree
            .session
            .arena()
            .segs
            .iter()
            .map(|s| (s.key, s.length))
            .collect();
        let top = 0.6 * height(&tree.session);
        for region in [above(top), beyond(0.4)] {
            tree.cut(&region);
        }
        let arena = tree.session.arena();
        let has = |i: usize| {
            let share = (
                arena.segs[i].length / whole[&arena.segs[i].key],
                arena.trim_share(i),
            );
            (arena.segs[i].key, (share, arena.seg_leaf_area(i)))
        };
        let left: HashMap<_, _> = (0..arena.segs.len()).map(has).collect();
        tree.session
            .grow_on(14, super::budburst::remember(&tree.family))
            .unwrap();
        let arena = tree.session.arena();
        let last = arena.autumn.as_ref().unwrap();
        let kept = last
            .bore
            .iter()
            .map(|b| (b, left[&arena.segs[b.seg as usize].key]));
        // The limbs too shaded to bear twigs leave the others that much more.
        let whole = kept.clone().find(|(_, (share, _))| *share == (1., 1.));
        let spread = whole
            .map(|(b, (_, leaf))| f64::from(b.leaf) / leaf)
            .unwrap();
        for (b, ((length, share), leaf)) in kept {
            let off = f64::from(b.leaf) - spread * leaf;
            assert!(off.abs() <= 1e-5 * spread * leaf, "{} of {leaf}", b.leaf);
            shortened += usize::from(length < 0.8 && share == 1.);
            trimmed += usize::from(share < 0.8);
        }
    }
    println!("{shortened} shortened, {trimmed} with shorter twigs");
    assert!(shortened > 2 && trimmed > 10, "{shortened}, {trimmed}");
}
