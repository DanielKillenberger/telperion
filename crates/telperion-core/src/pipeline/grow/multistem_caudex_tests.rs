//! Stems forked from the trunk (`stemFork`, `stemForkHeightM`,
//! `stemForkSpreadM`) and swollen
//! boles (`trunkSwell`, `trunkSwellAt`): dormant on every shipped preset,
//! sound through the wood, the roots and the wind, and without a jump along
//! either walk. The grower's arena is in metres with +Z up, the tree with +Y.
use super::arena::{Segment, FLAG_SEVERED};
use super::crown_tests::{digest, pinned};
use super::environment_tests::{above, height, session, traits_of};
use super::swell::{bell, FOOT};
use super::{GrowthSession, ModelConstants, Solid, Traits};
use crate::presets::{Family, Preset, CATALOGUE};
use crate::tree::Tree;
use crate::wind::WindSolver;
use crate::{capability, mesh, pipeline};

const SEED: u32 = 42;
/// A fork gathered about its height, where the tests read where it stands.
const NARROW: f64 = 0.45;

fn grown(t: Traits, age: u32) -> GrowthSession {
    let mut g = GrowthSession::begin(t, ModelConstants::default(), u64::from(SEED));
    g.grow_to(age);
    g
}

/// The silver birch at `age` with its rows set: the fork's strength and
/// height over a narrow spread, the swelling and its peak.
fn birch(age: f64, fork: f64, height: f64, swell: f64, at: f64) -> Family {
    let mut f = Preset::SilverBirch.parameters();
    f.age = age;
    f.skeleton.seed = SEED;
    let form = &mut f.traits.form;
    form.stem_fork = fork;
    form.stem_fork_height_m = height;
    form.stem_fork_spread_m = NARROW;
    form.trunk_swell = swell;
    form.trunk_swell_at = at;
    f
}

fn tree(f: &Family) -> Tree {
    let wood = pipeline::Request {
        wood: true,
        ..pipeline::Request::default()
    };
    pipeline::build(f, wood).expect("a tree").skeleton.tree
}

/// A stem's nodes from the root up, with how far along the stem each is.
fn stem_nodes(t: &Tree, first: usize) -> Vec<(usize, f64)> {
    let mut out = vec![(first, t.nodes[first].position.distance(t.nodes[0].position))];
    loop {
        let (at, along) = *out.last().unwrap();
        let on = (at + 1..t.crossover)
            .find(|&j| t.nodes[j].parent == Some(at as u32) && t.nodes[j].stem);
        let Some(on) = on else {
            return out;
        };
        let step = t.nodes[on].position.distance(t.nodes[at].position);
        out.push((on, along + step));
    }
}

/// The wood, the roots and the wind of `f` are sound: every position,
/// normal and pose finite, every normal a unit, and no triangle dropped.
fn sound(f: &Family, what: &str) -> mesh::TreeMesh {
    let built = mesh::build(f).unwrap_or_else(|e| panic!("{what}: {e}"));
    let surface = built.wood.as_ref().expect("wood");
    let wood = surface.flattened();
    assert!(wood.positions.iter().all(|v| v.is_finite()), "{what}");
    assert!(wood.coords.iter().all(|v| v.is_finite()), "{what}");
    for n in wood.normals.chunks_exact(3) {
        let length = n.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((length - 1.0).abs() < 1e-3, "{what}: a normal of {length}");
    }
    assert!(wood.indices.len() >= 3 && surface.dropped == 0, "{what}");
    let mut solver = WindSolver::default();
    solver.set_tree(&built.curve, built.motion, built.bounds, None, None);
    assert!(solver.limb_count() > 0, "{what}");
    for step in 1..=90 {
        solver.advance(step as f32 / 60.0, 0.8, 0.4, 0.6);
    }
    let poses = solver.poses().iter();
    let finite = poses
        .flat_map(|p| [p.base_rest, p.base_world, p.base_quat, p.dir, p.bend])
        .flatten()
        .all(f32::is_finite);
    assert!(finite, "{what}: a pose is not finite");
    built
}

/// The bell stands at its foot's share at the collar and below, is one at
/// its peak and zero from the crown's base, and has no jump in its value,
/// slope or curvature anywhere, the ends and the peak included.
#[test]
fn the_bell_is_twice_continuously_differentiable() {
    for at in [0.1, 0.45, 0.85] {
        assert_eq!(
            (bell(0.0, at), bell(1.0, at), bell(at, at)),
            (FOOT, 0.0, 1.0)
        );
        assert_eq!((bell(-0.5, at), bell(1.5, at)), (FOOT, 0.0));
        let h = 1e-4;
        let slope = |x: f64| (bell(x + h, at) - bell(x - h, at)) / (2.0 * h);
        let curve = |x: f64| (bell(x + h, at) - 2.0 * bell(x, at) + bell(x - h, at)) / (h * h);
        let mut x = -0.05;
        while x < 1.05 {
            let step = 1e-3;
            // The quintic's third derivative is under 60 / span³.
            let span = at.min(1.0 - at);
            let bound = 60.0 / span.powi(3) * (step + 2.0 * h);
            assert!((curve(x + step) - curve(x)).abs() < bound, "{at} {x}");
            assert!((slope(x + step) - slope(x)).abs() < 12.0 / span.powi(2) * step + 1e-6);
            let rises = bell(x + step, at) >= bell(x, at);
            assert!(x + step > at || rises, "rises to its peak at {x}");
            assert!(
                x < at || bell(x + step, at) <= bell(x, at),
                "falls from it at {x}"
            );
            x += step;
        }
    }
}

/// The least swelling there is: the tree a swollen one is compared with node
/// for node, its bole drawn with the swollen tree's rings.
const EASED: f64 = 1e-9;

/// `eased` is `plain` with more rings on its boles: every node of `plain` in
/// its order, the crown's bit for bit, and between them only stem nodes on
/// the line and between the radii of the two they stand between. Each of
/// `plain`'s nodes keeps its identity.
fn only_more_rings(plain: &Tree, eased: &Tree) {
    let mut p = 1;
    for b in &eased.nodes[1..] {
        let same = |a: &crate::tree::Node| {
            a.position.distance(b.position) < 1e-6 && (a.radius - b.radius).abs() < 1e-6
        };
        match plain.nodes.get(p) {
            Some(a) if same(a) => {
                assert!(b.stem || (a.position, a.radius) == (b.position, b.radius));
                assert_eq!(a.identity, b.identity);
                p += 1;
            }
            next => {
                let (below, above) = (&eased.nodes[b.parent.unwrap() as usize], next.unwrap());
                assert!(b.stem && above.stem, "a ring off the stem");
                let (span, to) = (above.position - below.position, b.position - below.position);
                // A ring stands on the line the wood was drawn along, from
                // the node below it to the next the tree had.
                let off = span.cross(to).length() / span.length();
                assert!(off < 1e-6, "a ring {off} m off the line");
                assert!(below.radius + 1e-6 >= b.radius && b.radius + 1e-6 >= above.radius);
            }
        }
    }
    assert_eq!(p, plain.nodes.len());
    assert!(eased.nodes.len() > plain.nodes.len(), "a bole with no ring");
}

/// Every scaffold of `t`, a bough at least two fifths as thick as the stem
/// it leaves, is seated on wood of the girth it grew: the bell is over
/// below the lowest. Returns how many there are.
fn scaffolds_on_grown_wood(t: &Tree) -> usize {
    let mut scaffolds = 0;
    for (i, n) in t.nodes.iter().enumerate().take(t.crossover).skip(1) {
        let on = n.parent.unwrap() as usize;
        let bearer = t.nodes[on].radius / t.swelling(on);
        if n.stem || !t.nodes[on].stem || n.start_radius < 0.4 * bearer {
            continue;
        }
        assert_eq!(t.swelling(on), 1.0, "node {i} leaves swollen wood");
        scaffolds += 1;
    }
    scaffolds
}

/// A bole swollen twofold at 0.45 is three times as wide at its peak, stands
/// on a foot and a root 2.4 times as wide, eases to its own girth at the
/// crown's base, and leaves the crown above it exactly where and as it was. The unswollen tree is the same tree
/// with fewer rings on its bole.
#[test]
fn a_swollen_bole_is_three_times_as_wide_and_seats_its_crown() {
    let unswollen = tree(&birch(25.0, 0.0, 0.0, 0.0, 0.45));
    let (plain, swollen) = (
        tree(&birch(25.0, 0.0, 0.0, EASED, 0.45)),
        tree(&birch(25.0, 0.0, 0.0, 2.0, 0.45)),
    );
    swollen.validate().unwrap();
    only_more_rings(&unswollen, &plain);
    assert_eq!(plain.nodes.len(), swollen.nodes.len());
    let stem = stem_nodes(&plain, 1);
    let ratio = |i: usize| swollen.nodes[i].radius / plain.nodes[i].radius;
    // The bole: the stem's nodes the swelling widened.
    let bole: Vec<(usize, f64)> = stem
        .iter()
        .copied()
        .filter(|&(i, _)| ratio(i) > 1.0)
        .collect();
    let top = bole.last().unwrap().1;
    assert!(bole.len() >= 20 && top > 1.0, "a bole of {top} m");
    let (peak_at, peak) = bole
        .iter()
        .map(|&(i, s)| (s, ratio(i)))
        .fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    assert!(peak > 2.7 && peak <= 3.0, "widest by {peak}");
    assert!(
        (peak_at / top - 0.45).abs() < 0.2,
        "peaks at {}",
        peak_at / top
    );
    // One rise and one fall, by no step a ring could pinch at.
    let widths: Vec<f64> = bole.iter().map(|&(i, _)| ratio(i)).collect();
    let rising = widths.windows(2).take_while(|w| w[1] >= w[0]).count();
    assert!(
        widths[rising..].windows(2).all(|w| w[1] <= w[0]),
        "{widths:?}"
    );
    // The bole stands on a broad foot, and the root is as wide as the foot.
    let foot = 1.0 + 2.0 * FOOT;
    assert!(widths[0] >= foot && widths[0] < foot * 1.01, "{widths:?}");
    let (was, now) = (&plain.nodes[0], &swollen.nodes[0]);
    assert_eq!(was.position, now.position);
    assert!((now.radius / was.radius - foot).abs() < 1e-6);
    let first = bole[0].0;
    let seat = swollen.nodes[first].start_radius / plain.nodes[first].start_radius;
    assert!(
        seat >= foot - 1e-6 && seat < foot * 1.01,
        "the bole starts {seat} times as wide"
    );
    // Everything from the crown's base up is as it was: every bough's own
    // wood, and the stem that bears the crown.
    let in_bole = |i: usize| bole.iter().any(|&(b, _)| b == i);
    for i in (1..plain.nodes.len()).filter(|&i| !in_bole(i)) {
        let (was, now) = (&plain.nodes[i], &swollen.nodes[i]);
        assert_eq!(
            (was.position, was.radius),
            (now.position, now.radius),
            "node {i}"
        );
        // A bough is seated on wood at least as wide as it was.
        let on = now.parent.unwrap() as usize;
        assert!(swollen.nodes[on].radius >= plain.nodes[on].radius);
    }
    scaffolds_on_grown_wood(&swollen);
    // The roots' budget is taken on the wood that grew: the swollen tree's
    // shoot volume is the plain tree's, less the wander its bole lost.
    let volume = crate::pipeline::roots::shoot_volume;
    let (grew, kept) = (volume(&plain), volume(&swollen));
    assert!(kept <= grew && kept > 0.995 * grew, "{kept} of {grew} m³");
    // So it is on a tree its scale enlarges after the swelling, and on a
    // palm in its establishment, which narrows a stem by its height: each
    // swollen ring's grown radii are the unswollen tree's. A palm's leaf
    // bases stand out of the bark as drawn, so its stem's wood is compared.
    let mut scaled = birch(25.0, 0.0, 0.0, 0.0, 0.45);
    (scaled.supernatural.enabled, scaled.supernatural.scale) = (true, 2.0);
    // A tree twice the size grew twice the radii, at each ring's start too.
    let twice = |scale: f64| {
        let mut f = scaled.clone();
        f.supernatural.enabled = true;
        (f.supernatural.scale, f.traits.form.trunk_swell) = (scale, 2.0);
        tree(&f)
    };
    let (one, two) = (twice(1.0), twice(2.0));
    assert!(!one.swollen.is_empty() && one.swollen == two.swollen);
    for &(i, ..) in &one.swollen {
        let (was, now) = (one.as_grown(i as usize), two.as_grown(i as usize));
        let off = (now.0 / was.0 - 2.0).abs().max((now.1 / was.1 - 2.0).abs());
        assert!(off < 1e-12, "node {i}: {now:?} of {was:?}");
    }
    let mut palm = Preset::DatePalm.parameters();
    (palm.age, palm.skeleton.seed) = (6.0, SEED);
    for (preset, family, near) in [("scaled", scaled, 1e-9), ("palm", palm, 1e-4)] {
        let grow = |swell: f64| {
            let mut f = family.clone();
            f.traits.form.trunk_swell = swell;
            tree(&f)
        };
        let (plain, swollen) = (grow(EASED), grow(2.0));
        let widest = swollen.swollen.iter().map(|s| s.1).fold(0.0, f64::max);
        assert!(widest > 2.9, "{preset} swollen {widest}");
        for &(i, ..) in &swollen.swollen {
            let (was, now) = (plain.as_grown(i as usize), swollen.as_grown(i as usize));
            let off = ((now.0 / was.0 - 1.0).abs()).max((now.1 / was.1 - 1.0).abs());
            assert!(off < near, "{preset} node {i}: {now:?} of {was:?}");
        }
        let wood = |t: &Tree| -> f64 {
            let stem = (1..t.nodes.len()).filter(|&i| t.nodes[i].stem);
            let cone = |i: usize| {
                let on = t.nodes[i].parent.unwrap() as usize;
                let (a, b) = t.as_grown(i);
                t.nodes[on].position.distance(t.nodes[i].position) * (a * a + a * b + b * b)
            };
            stem.map(cone).sum()
        };
        let (grew, kept) = (wood(&plain), wood(&swollen));
        assert!(
            kept <= grew * (1.0 + near) && kept > 0.99 * grew,
            "{preset}: {kept} of {grew}"
        );
    }
    // A seedling's one segment is all bole, and its bell is sampled whole.
    let seedling = tree(&birch(1.0, 0.0, 0.0, 2.0, 0.45));
    let widest = seedling.swollen.iter().map(|s| s.1).fold(0.0, f64::max);
    assert!(widest > 2.9 && widest <= 3.0, "a seedling swollen {widest}");
    // A decurrent crown's scaffolds, which a birch has none of.
    let mut oak = Preset::OregonWhiteOak.parameters();
    (oak.age, oak.skeleton.seed) = (40.0, SEED);
    (
        oak.traits.form.trunk_swell,
        oak.traits.form.crown_clear_frac,
    ) = (2.0, 0.5);
    assert!(
        scaffolds_on_grown_wood(&tree(&oak)) > 0,
        "an oak of no scaffold"
    );
    // The swollen axis stays within its girth of where the stem stood.
    for &(i, _) in &bole {
        let moved = swollen.nodes[i].position.distance(plain.nodes[i].position);
        assert!(moved < swollen.nodes[i].radius, "node {i} moved {moved}");
    }
    // The wood above the ground: roots are sized by the root's girth.
    let rootless = |swell: f64| {
        let mut f = birch(25.0, 0.0, 0.0, swell, 0.45);
        f.traits.roots.count = 0.0;
        f
    };
    let (drawn, was) = (
        sound(&rootless(2.0), "swollen"),
        sound(&rootless(EASED), "plain"),
    );
    // Bark is laid in metres along and the angle round, which no girth
    // stretches: the swollen trunk keeps every ring and its ring's coords.
    // The trunk is the widest run and so the first swept; a twig seated on
    // the bole is socketed to the girth it finds, and may be cut finer.
    let (a, b) = (
        drawn.wood.unwrap().flattened(),
        was.wood.unwrap().flattened(),
    );
    let ring = a.indices[2] as usize;
    let rings = drawn.curve.runs[0].count as usize;
    assert_eq!(rings, was.curve.runs[0].count as usize);
    let swept = 6 * ring * (rings - 1);
    assert_eq!(a.indices[..swept], b.indices[..swept]);
    let corners = 1 + *a.indices[..swept].iter().max().unwrap() as usize;
    assert!(corners >= ring * rings);
    let turn = |c: &[f32]| {
        c[..2 * corners]
            .chunks_exact(2)
            .map(|c| c[1])
            .collect::<Vec<_>>()
    };
    assert_eq!(turn(&a.coords), turn(&b.coords));
    // The drawn girth is the bell too: the surface eases a fall of the grown
    // wood, not the swelling's own, so the crown's base is drawn at its girth.
    let trunk = |curve: &crate::surface::Curve| {
        let run = curve.runs[0];
        curve.points[run.first as usize..][..run.count as usize].to_vec()
    };
    let (fat, thin) = (trunk(&drawn.curve), trunk(&was.curve));
    let widths = fat.iter().zip(&thin).map(|(a, b)| a.radius / b.radius);
    assert!(widths.clone().fold(0.0, f64::max) > 2.7);
    // A fall of the grown wood stays eased inside the bole: the drawn trunk
    // is the unswollen trunk's ring for ring, times one rise and one fall
    // from the foot's girth.
    let drawn_widths: Vec<f64> = widths.clone().collect();
    assert!((drawn_widths[0] - foot).abs() < 1e-6, "{}", drawn_widths[0]);
    let up = drawn_widths
        .windows(2)
        .take_while(|w| w[1] >= w[0] - 1e-9)
        .count();
    assert!(
        drawn_widths[up..].windows(2).all(|w| w[1] <= w[0] + 1e-9),
        "{drawn_widths:?}"
    );
    // The root plate is laid out for the swollen root: its widest root is
    // as much wider as the root is, and no root is lost.
    let rooted = |swell: f64| sound(&birch(25.0, 0.0, 0.0, swell, 0.45), "rooted").curve;
    let roots = |c: crate::surface::Curve| {
        let runs = c.runs.iter().filter(|r| r.root);
        runs.map(|r| r.largest_radius).collect::<Vec<_>>()
    };
    let (wide, narrow) = (roots(rooted(2.0)), roots(rooted(EASED)));
    assert!(!narrow.is_empty() && wide.len() >= narrow.len());
    let widest = wide[0] / narrow[0];
    assert!(
        (widest - foot).abs() < 0.02 * foot,
        "a root {widest} times as wide"
    );
}

/// A fixed-seed walk of `trunkSwell` from nothing to two: the first swelling
/// only adds rings to the bole where it stood, and from there the tree keeps
/// its every node and ring, and no step moves a node or a vertex of the wood
/// by more than the step's share of the widest bole. The wood read is the
/// wood above the ground: the roots are sized by the root's girth, as they
/// are at every age, and cut into rings by their own length.
#[test]
fn a_walk_of_the_swelling_has_no_pop() {
    let at = |swell: f64| {
        let mut f = birch(14.0, 0.0, 0.0, swell, 0.45);
        f.traits.roots.count = 0.0;
        f
    };
    let wood = |f: &Family| mesh::build(f).unwrap().wood.unwrap().flattened();
    let plain = tree(&at(EASED));
    only_more_rings(&tree(&at(0.0)), &plain);
    let girth = plain.nodes[0].radius;
    let (mut before, mut drawn) = (plain.clone(), wood(&at(EASED)));
    let step = 0.05;
    for k in 1..=40 {
        let f = at(f64::from(k) * step);
        let now = tree(&f);
        now.validate().unwrap();
        assert_eq!(now.nodes.len(), before.nodes.len());
        for (a, b) in before.nodes.iter().zip(&now.nodes) {
            assert_eq!((a.parent, a.branch, a.stem), (b.parent, b.branch, b.stem));
            assert!((b.radius - a.radius).abs() <= step * girth * 1.001);
            assert!(b.radius >= a.radius, "the swelling only widens");
            assert!(b.position.distance(a.position) <= 2.0 * step * girth);
        }
        let next = wood(&f);
        assert_eq!(next.indices, drawn.indices, "the same rings at {k}");
        let moved = next
            .positions
            .iter()
            .zip(&drawn.positions)
            .map(|(a, b)| f64::from((a - b).abs()))
            .fold(0.0, f64::max);
        // A ring's vertex moves with its radius and its flare at the root.
        assert!(
            moved <= 4.0 * step * girth,
            "step {k} moved a vertex {moved} m"
        );
        (before, drawn) = (now, next);
    }
    let swollen = before.nodes.iter().zip(&plain.nodes);
    let widest = swollen
        .map(|(b, a)| b.radius / a.radius)
        .fold(0.0, f64::max);
    // Three times at the peak itself; the widest ring stands beside it.
    assert!(
        widest > 2.5 && widest <= 3.0,
        "the walk ends {widest} times as wide"
    );
}

/// A branch reiterated as a stem: its share, the height it leaves its parent
/// at, the height its highest shoot reaches and its section where it leaves.
struct Stem {
    share: f64,
    seat: f64,
    top: f64,
    section: f64,
}

/// The tree's height, and every living branch born on the first stem with a
/// share of a stem, strongest wood first.
fn stems(g: &GrowthSession) -> (f64, Vec<Stem>) {
    let a = g.arena();
    let n = a.segs.len();
    let mut top = vec![0.0_f64; n];
    for i in (0..n).rev() {
        let s = &a.segs[i];
        if !s.alive() {
            continue;
        }
        top[i] = top[i].max(f64::from(s.tip[2]));
        if s.parent != u32::MAX {
            let p = s.parent as usize;
            top[p] = top[p].max(top[i]);
        }
    }
    let born_on_first = |s: &Segment| {
        s.alive() && s.order == 1 && a.segs[s.parent as usize].order == 0 && s.stem_share > 0.0
    };
    let mut out: Vec<Stem> = (0..n)
        .filter(|&i| born_on_first(&a.segs[i]))
        .map(|i| Stem {
            share: a.segs[i].reiterated(),
            seat: f64::from(a.segs[i].base[2]),
            top: top[i],
            section: a.segs[i].section,
        })
        .collect();
    out.sort_by(|x, y| y.section.total_cmp(&x.section));
    (top[0], out)
}

/// The three strongest stems of a fork: their summed section, their mean
/// height as a share of the tree's, and their mean seat by their wood.
fn leaders(g: &GrowthSession) -> (f64, f64, f64) {
    let (height, stems) = stems(g);
    let lead = &stems[..stems.len().min(3)];
    let girth: f64 = lead.iter().map(|s| s.section).sum();
    let reach = lead.iter().map(|s| s.top).sum::<f64>() / (3.0 * height);
    let seat = lead.iter().map(|s| s.seat * s.section).sum::<f64>() / girth.max(1e-12);
    (girth, reach, seat)
}

fn wood(g: &GrowthSession) -> f64 {
    let live = g.arena().segs.iter().filter(|s| s.alive());
    live.map(|s| s.section * s.length).sum()
}

fn forked(age: u32, fork: f64, height: f64) -> GrowthSession {
    grown(
        birch(f64::from(age), fork, height, 0.0, 0.45)
            .traits
            .to_traits(),
        age,
    )
}

/// Every shipped preset keeps the five rows where they draw nothing, bears
/// no branch with a share of a stem, and grows the arena its pin measured
/// before the rows existed (`crown_tests`; the oak's tree is held by
/// `suite::species`' digests).
#[test]
fn every_shipped_preset_is_dormant_and_grows_the_tree_it_grew() {
    for &(_, id, _, _) in CATALOGUE {
        let form = Preset::from_id(id).unwrap().parameters().traits.form;
        let rows = (
            form.stem_fork,
            form.stem_fork_height_m,
            form.stem_fork_spread_m,
            form.trunk_swell,
            form.trunk_swell_at,
        );
        assert_eq!(rows, (0.0, 0.0, 2.0, 0.0, 0.45), "{id}");
    }
    let mut seen = 0;
    for (preset, age, was) in pinned() {
        let g = grown(preset.parameters().traits.to_traits(), age);
        let shares = g.arena().segs.iter().map(|s| (s.order, s.stem_share));
        for (order, share) in shares {
            assert_eq!(share, if order == 0 { 1.0 } else { 0.0 }, "{preset:?}");
        }
        assert_eq!(digest(&g), was, "{preset:?} at {age}");
        seen += 1;
    }
    assert_eq!(seen, 11);
}

/// The rows another row wakes draw nothing while it sleeps: a fork height
/// and spread with no fork, and a peak on an unswollen bole, leave the tree bit
/// for bit. A fork whose zone the tree never grows into leaves it so too.
#[test]
fn fork_height_and_peak_are_dormant_while_their_rows_sleep() {
    for preset in [Preset::SilverBirch, Preset::NorwaySpruce, Preset::DatePalm] {
        let mut plain = preset.parameters();
        plain.age = 9.0;
        plain.skeleton.seed = SEED;
        let was = tree(&plain);
        for (height, spread, at) in [(20.0, 0.3, 0.45), (0.0, 12.0, 0.1), (1.5, 3.5, 0.85)] {
            let mut f = plain.clone();
            f.traits.form.stem_fork_height_m = height;
            f.traits.form.stem_fork_spread_m = spread;
            f.traits.form.trunk_swell_at = at;
            let now = tree(&f);
            assert!(now.nodes == was.nodes, "{preset:?} {height} {spread} {at}");
            assert_eq!(now.roots.len(), was.roots.len());
        }
    }
    let (plain, above) = (forked(40, 0.0, 0.0), forked(40, 0.9, 20.0));
    assert!(stems(&plain).0 < 16.0, "the birch stands under the zone");
    assert_eq!(digest(&above), digest(&plain));
}

#[test]
fn the_vocabulary_names_the_stems_and_the_swollen_bole() {
    for name in ["multistem-clump", "codominant-stems", "caudex-swell"] {
        assert!(capability::EXPRESSED.iter().any(|c| c.name == name));
        assert_eq!(capability::support(name), capability::Support::Expressed);
    }
}

/// A walk of `stemFork` at a metre and a half: the stems the fork zone
/// bears grow thicker and taller with every step, from ordinary branches a
/// quarter of the tree's height to three stems that stand with the leader.
/// The first hair of fork moves nothing a shoot's grain cannot, and no fine
/// step along the walk moves the tree by more than that grain.
#[test]
fn a_stronger_fork_grows_thicker_and_taller_stems() {
    let walk = [0.0, 0.35, 0.70, 1.0].map(|fork| forked(40, fork, 1.5));
    assert!(stems(&walk[0]).1.is_empty(), "no fork, no stem");
    // A fork too slight to pass any bud's draw moves the tree by the buds
    // it releases and no more: the walk's first step.
    let slight = forked(40, 1e-6, 1.5);
    let (near, far) = (wood(&walk[0]), wood(&slight));
    assert!((far / near - 1.0).abs() < 0.002, "{near} to {far} m3");
    assert!((stems(&slight).0 - stems(&walk[0]).0).abs() < 0.03);
    // Each step passes more buds' draws: the stems' wood and reach only
    // rise, and by the last two steps they stand with the leader.
    let standing = |g: &GrowthSession| {
        let (height, stems) = stems(g);
        stems.iter().filter(|s| s.top > 0.7 * height).count()
    };
    let mut before = (0.0, 0.0, 0);
    for (k, g) in walk.iter().enumerate().skip(1) {
        let (girth, reach, _) = leaders(g);
        let now = (girth, reach, standing(g));
        assert!(now.0 >= before.0, "girth {} to {}", before.0, now.0);
        assert!(now.1 >= before.1, "reach {} to {}", before.1, now.1);
        assert!(now.2 >= before.2, "{} stems to {}", before.2, now.2);
        assert!(
            k < 2 || now.0 > 1.15 * before.0,
            "girth {} to {}",
            before.0,
            now.0
        );
        before = now;
    }
    assert!(before.1 > 0.85, "full stems reach {}", before.1);
    assert!(before.2 >= 3, "{} stems stand with the leader", before.2);
    // A fine walk: growth is discrete below a shoot, so a step moves the
    // wood by that grain and no more.
    let fine: Vec<_> = (0..=10)
        .map(|k| forked(40, 0.60 + 0.002 * f64::from(k), 1.5))
        .collect();
    for pair in fine.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!((wood(b) / wood(a) - 1.0).abs() < 0.03);
        assert!((leaders(b).0 / leaders(a).0 - 1.0).abs() < 0.10);
        assert!((stems(b).0 / stems(a).0 - 1.0).abs() < 0.015);
    }
}

/// A walk of `stemForkHeightM` under a strong fork: the stems leave the
/// trunk where the row says, by the collar for a clump, at a metre and a
/// half over one bole, at four metres over a tall one, with no strong stem
/// seated under the zone, and at least three of them stand with the leader.
#[test]
fn the_fork_height_is_where_the_stems_leave() {
    for (at, low, high) in [(0.0, 0.0, 0.4), (1.5, 1.1, 1.9), (4.0, 3.4, 4.6)] {
        let g = forked(40, 0.9, at);
        let (height, stems) = stems(&g);
        let (_, reach, seat) = leaders(&g);
        assert!(seat >= low && seat < high, "{at} m: seated at {seat} m");
        assert!(reach > 0.8, "{at} m: the stems reach {reach}");
        let tall = stems.iter().filter(|s| s.top > 0.7 * height).count();
        assert!(tall >= 3, "{at} m: {tall} stems stand with the leader");
        for s in stems.iter().filter(|s| s.share > 0.3) {
            assert!((s.seat - at).abs() < 1.5, "{at} m: a stem at {}", s.seat);
        }
        assert!(g.snapshot().max_eps_flow < 1e-11 && g.snapshot().max_eps_stock < 1e-11);
    }
}

/// Stems forked at the collar stand on the collar's own wood where each is
/// seated, a hand's breadth from the ground, and the collar thins past them
/// to the trunk it carries on.
#[test]
fn stems_at_the_collar_stand_on_its_wood() {
    let f = birch(40.0, 0.9, 0.0, 0.0, 0.45);
    let t = tree(&f);
    t.validate().unwrap();
    let collar: Vec<usize> = stem_nodes(&t, 1)
        .into_iter()
        .map(|(node, _)| node)
        .take_while(|&node| t.nodes[node].position.y < 1.2)
        .collect();
    let root = t.nodes[0].radius;
    let seated: Vec<&crate::tree::Node> = (1..t.crossover)
        .map(|i| &t.nodes[i])
        .filter(|n| !n.stem && n.radius > 0.2 * root)
        .filter(|n| n.parent == Some(0) || collar.contains(&(n.parent.unwrap() as usize)))
        .collect();
    assert!(seated.len() >= 3, "{} stems on the collar", seated.len());
    for n in &seated {
        let on = t.nodes[n.parent.unwrap() as usize].position.y;
        assert!(on < 0.3, "a stem stands {on} m up the collar");
    }
    let above = &t.nodes[*collar.last().unwrap()];
    assert!(
        above.radius < 0.8 * root,
        "the collar keeps {}",
        above.radius
    );
    let rings = collar.windows(2);
    for pair in rings {
        assert!(t.nodes[pair[1]].radius <= t.nodes[pair[0]].radius);
    }
    sound(&f, "a clump");
}

/// Every strength and height of fork, on a broadleaf, a conifer and a palm,
/// swollen and not, builds wood, roots and a wind rig with nothing
/// degenerate.
#[test]
fn every_fork_builds_sound_wood_roots_and_wind() {
    for fork in [1e-4, 0.35, 1.0] {
        for height in [0.0, 0.3, 1.5, 4.0, 20.0] {
            let f = birch(9.0, fork, height, 0.0, 0.45);
            tree(&f).validate().unwrap();
            sound(&f, &format!("fork {fork} at {height} m"));
        }
    }
    for preset in [
        Preset::NorwaySpruce,
        Preset::DatePalm,
        Preset::OregonWhiteOak,
    ] {
        for height in [0.0, 2.0] {
            let mut f = preset.parameters();
            (f.age, f.skeleton.seed) = (12.0, SEED);
            f.traits.form.stem_fork = 0.9;
            f.traits.form.stem_fork_height_m = height;
            f.traits.form.stem_fork_spread_m = NARROW;
            sound(&f, &format!("{preset:?} forked at {height} m"));
        }
    }
    for height in [0.0, 1.5, 4.0] {
        let both = birch(25.0, 0.9, height, 1.5, 0.45);
        let t = tree(&both);
        t.validate().unwrap();
        let widest = t.nodes.iter().map(|n| n.radius).fold(0.0, f64::max);
        assert!(widest.is_finite() && widest >= t.nodes[0].radius);
        sound(&both, &format!("swollen and forked at {height} m"));
    }
}

/// A cut through a reiterated stem, at the collar and above a bole, takes
/// that stem and leaves the tree standing: it grows on with its carbon
/// closed and the stems it kept.
#[test]
fn a_cut_through_a_reiterated_stem_leaves_the_tree_growing() {
    for at in [0.0, 1.5] {
        let mut g = forked(12, 0.9, at);
        let a = g.arena();
        let stem = |s: &&Segment| s.alive() && s.order == 1 && s.reiterated() > 0.5;
        let kept = a.segs.iter().filter(stem).count();
        // Clear of the trunk, so the cut takes the stem and not the collar.
        let clear = |s: &&Segment| s.midpoint_v3()[0].hypot(s.midpoint_v3()[1]) > 0.25;
        let out = a.segs.iter().filter(stem).filter(clear);
        let cut = out.max_by(|x, y| x.section.total_cmp(&y.section));
        let mid = cut.expect("a stem").midpoint_v3();
        let region = Solid::cuboid([0.; 3], 0., [mid[0], mid[2], -mid[1]], [0.06; 3], 0.);
        let outcome = g.cut(&region).unwrap();
        assert!(
            outcome.severed > 0 && outcome.removed_carbon > 0.0,
            "{at} m"
        );
        assert!(g.arena().segs.iter().filter(stem).count() < kept || outcome.removed_segments > 0);
        g.grow_to(16);
        let grown = g.snapshot();
        assert!(grown.alive && grown.max_eps_flow < 1e-11 && grown.max_eps_stock < 1e-11);
        let live = grown.arena.segs.iter().filter(|s| s.alive());
        assert!(live
            .clone()
            .all(|s| s.section.is_finite() && s.tip.iter().all(|v| v.is_finite())));
        assert!(live
            .clone()
            .any(|s| s.order == 0 && s.terminal_alive() || s.order > 0));
    }
}

/// A sprout woken on a stem is a stem only by the fork's law: above the
/// fork's bell it is a branch, whatever share the wood it stands on carries,
/// and one that replaces a cut axis keeps that axis's share.
#[test]
fn a_sprout_on_a_stem_is_a_branch_above_the_fork() {
    let mut traits = traits_of(Preset::Ordinary);
    (traits.stem_fork, traits.stem_fork_height_m) = (0.9, 0.0);
    traits.stem_fork_spread_m = 0.3;
    let (mut woken, mut replaced) = (0, 0);
    for seed in [42, 7, 13, 99] {
        let mut g = session(traits.clone(), seed);
        g.grow_to(25);
        g.cut(&above(0.6 * height(&g))).unwrap();
        g.grow_to(28);
        let segs = &g.arena().segs;
        // The bell ends six of the tree's spreads above its height.
        let (fork, spread) = traits.stem_fork_zone(segs[0].key);
        let end = fork + 6.0 * spread;
        for s in segs.iter().filter(|s| s.alive() && s.parent != u32::MAX) {
            let parent = &segs[s.parent as usize];
            let off: f32 = (0..3).map(|k| (s.base[k] - parent.tip[k]).abs()).sum();
            let aside = f64::from(off) > 0.25 * parent.length;
            if s.birth_year <= 25 || parent.birth_year > 25 || !aside || parent.order == 0 {
                continue;
            }
            if parent.flags & FLAG_SEVERED != 0 {
                assert_eq!((s.order, s.stem_share), (parent.order, parent.stem_share));
                replaced += usize::from(parent.reiterated() > 0.5);
            } else {
                let z = f64::from(s.base[2]);
                let law = traits.stem_share_born(z, parent, (segs[0].key, s.key), false);
                let share = f64::from(s.stem_share);
                assert!((share - law).abs() < 1e-3, "{share} of {law} at {z} m");
                assert!(z < end || share == 0.0, "{share} at {z} m");
                woken += usize::from(parent.reiterated() > 0.5 && z > end);
            }
        }
    }
    assert!(
        woken > 0 && replaced > 0,
        "{woken} woken, {replaced} replaced"
    );
}

/// Seeds of one species fork differently: the fork height is where the
/// species favours a fork, not where every tree has one. Each tree draws its
/// own zone and each bud its own lot, so the stems' number and the height
/// they leave at vary from seed to seed, while one seed grows the same tree
/// every time and moves without a jump as the height is dragged.
#[test]
fn seeds_of_one_species_fork_at_their_own_heights() {
    let tree = |seed: u64, at: f64| {
        let mut traits = birch(40.0, 0.85, at, 0.0, 0.45).traits.to_traits();
        traits.stem_fork_spread_m = crate::ranges::default_stem_fork_spread();
        let mut g = GrowthSession::begin(traits, ModelConstants::default(), seed);
        g.grow_to(40);
        g
    };
    // The stems that stand with the leader, the lowest of their seats and
    // the mean of them.
    let fork = |g: &GrowthSession| {
        let (height, stems) = stems(g);
        let standing = stems.iter().filter(|s| s.top > 0.7 * height);
        let seats: Vec<f64> = standing.map(|s| s.seat).collect();
        let low = seats.iter().copied().fold(f64::MAX, f64::min);
        (
            seats.len(),
            low,
            seats.iter().sum::<f64>() / seats.len() as f64,
        )
    };
    let seeds = [42, 7, 13, 99];
    let forks = seeds.map(|seed| fork(&tree(seed, 1.5)));
    for (seed, (count, low, _)) in seeds.iter().zip(forks) {
        assert!(count >= 2, "seed {seed}: {count} stems");
        assert!((0.5..2.6).contains(&low), "seed {seed}: forked at {low} m");
        assert_eq!(digest(&tree(*seed, 1.5)), digest(&tree(*seed, 1.5)));
    }
    let mut counts: Vec<usize> = forks.iter().map(|f| f.0).collect();
    counts.sort_unstable();
    counts.dedup();
    assert!(counts.len() >= 2, "stem counts {forks:?}");
    let means = forks.map(|f| f.2);
    let apart =
        means.iter().copied().fold(0.0, f64::max) - means.iter().copied().fold(9.0, f64::min);
    assert!(apart > 0.3, "fork heights {means:?}");
    // One seed, the height dragged: growth's own grain and no more.
    let drag: Vec<_> = (0..=8)
        .map(|k| tree(7, 1.5 + 0.002 * f64::from(k)))
        .collect();
    for pair in drag.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        assert!((wood(b) / wood(a) - 1.0).abs() < 0.05);
        assert!((leaders(b).0 / leaders(a).0 - 1.0).abs() < 0.03);
        assert!((stems(b).0 / stems(a).0 - 1.0).abs() < 0.015);
    }
}

/// A shoot born on the collar stands where it is born whether or not its lot
/// made it a stem: no branch of a weak clump hangs from the collar's tip to
/// a seat below it.
#[test]
fn a_branch_born_on_the_collar_stands_where_it_is_born() {
    for seed in [42, 7, 13, 99] {
        for fork in [0.3, 0.6] {
            let mut f = birch(40.0, fork, 0.0, 0.0, 0.45);
            f.skeleton.seed = seed;
            let t = tree(&f);
            for n in &t.nodes[1..t.crossover] {
                let on = t.nodes[n.parent.unwrap() as usize].position.y;
                let hangs = on - n.position.y;
                assert!(
                    n.position.y > 3.0 || hangs < 0.15,
                    "seed {seed}, fork {fork}: a shoot hangs {hangs} m from {on} m"
                );
            }
        }
    }
}

/// A fork whose zone the tree never reaches leaves its skeleton as it was:
/// the trunk carries its run on from the collar, which the years have bent,
/// and no node is added to it.
#[test]
fn a_fork_out_of_reach_leaves_the_skeleton_alone() {
    for seed in [42, 7, 13, 99] {
        let mut plain = birch(12.0, 0.0, 20.0, 0.0, 0.45);
        plain.skeleton.seed = seed;
        let mut forked = birch(12.0, 0.5, 20.0, 0.0, 0.45);
        forked.skeleton.seed = seed;
        let (plain, forked) = (tree(&plain), tree(&forked));
        assert_eq!(plain.nodes.len(), forked.nodes.len(), "seed {seed}");
        for (a, b) in plain.nodes.iter().zip(&forked.nodes) {
            assert_eq!(a.parent, b.parent, "seed {seed}");
            assert_eq!(a.position, b.position, "seed {seed}");
            assert_eq!(a.radius, b.radius, "seed {seed}");
        }
    }
}

/// The standing stems of the birch at 40 with a strong fork at `height`
/// over `spread`, grown from `seed`: the seats of those that stand with
/// the leader, lowest first.
fn seats(seed: u64, height: f64, spread: f64) -> Vec<f64> {
    let mut traits = birch(40.0, 0.9, height, 0.0, 0.45).traits.to_traits();
    traits.stem_fork_spread_m = spread;
    let mut g = GrowthSession::begin(traits, ModelConstants::default(), seed);
    g.grow_to(40);
    let (top, stems) = stems(&g);
    let standing = stems.iter().filter(|s| s.top > 0.7 * top);
    let mut seats: Vec<f64> = standing.map(|s| s.seat).collect();
    seats.sort_by(f64::total_cmp);
    seats
}

/// `stemForkSpreadM` is how far up and down the trunk a species forks, not
/// how many stems it bears. At four metres a narrow spread gathers the
/// stems within a metre or two of one another, a broom; a wide one staggers
/// about as many up several metres of trunk, differently on every seed.
#[test]
fn a_wider_spread_staggers_the_fork_up_the_trunk() {
    let seeds = [42, 7, 13, 99];
    let run = |seats: &[f64]| seats.last().unwrap() - seats[0];
    let narrow = seeds.map(|seed| seats(seed, 4.0, 0.7));
    let wide = seeds.map(|seed| seats(seed, 4.0, 3.5));
    for (seed, (n, w)) in seeds.iter().zip(narrow.iter().zip(&wide)) {
        assert!(n.len() >= 2 && w.len() >= 2, "seed {seed}: {n:?}, {w:?}");
        assert!(run(n) < 2.5, "seed {seed}: a narrow fork over {n:?}");
        assert!(
            w.len() <= 8,
            "seed {seed}: {} stems of a wide fork",
            w.len()
        );
    }
    let count = |all: &[Vec<f64>; 4]| all.iter().map(Vec::len).sum::<usize>();
    let reach = |all: &[Vec<f64>; 4]| all.iter().map(|s| run(s)).sum::<f64>() / 4.0;
    assert!(
        count(&wide) <= count(&narrow) + 4,
        "{} stems wide, {} narrow",
        count(&wide),
        count(&narrow)
    );
    assert!(
        reach(&wide) > 2.0 * reach(&narrow) && reach(&wide) > 2.5,
        "forks over {} m wide, {} m narrow",
        reach(&wide),
        reach(&narrow)
    );
    // Seeds of the wide fork stand apart: their lowest stems leave over a
    // metre apart, and their runs differ.
    let lows = wide.clone().map(|s| s[0]);
    let apart =
        lows.iter().copied().fold(0.0, f64::max) - lows.iter().copied().fold(99.0, f64::min);
    assert!(apart > 1.0, "wide forks begin at {lows:?}");
}

/// At the ground a narrow spread is a clump on the collar and a wide one
/// keeps stems low on the trunk and staggers others above them.
#[test]
fn a_wide_fork_at_the_ground_stands_low_and_staggered() {
    for seed in [42, 7, 13, 99] {
        let clump = seats(seed, 0.0, 0.7);
        assert!(clump.len() >= 2, "seed {seed}: {clump:?}");
        assert!(
            *clump.last().unwrap() < 0.5,
            "seed {seed}: a clump at {clump:?}"
        );
        let wide = seats(seed, 0.0, 3.5);
        assert!((2..=8).contains(&wide.len()), "seed {seed}: {wide:?}");
        assert!(wide[0] < 1.5, "seed {seed}: the lowest stem at {wide:?}");
        assert!(
            *wide.last().unwrap() > 2.0,
            "seed {seed}: staggered to {wide:?}"
        );
    }
}

/// One seed with the spread walked from half a metre to four: every tree is
/// sound, and a step of two millimetres anywhere along the walk moves the
/// tree by growth's own grain and no more.
#[test]
fn a_walk_of_the_spread_has_no_pop() {
    let grown = |spread: f64| {
        let mut traits = birch(40.0, 0.9, 4.0, 0.0, 0.45).traits.to_traits();
        traits.stem_fork_spread_m = spread;
        let mut g = GrowthSession::begin(traits, ModelConstants::default(), 7);
        g.grow_to(40);
        g
    };
    for from in [0.5, 1.0, 2.0, 3.0, 4.0 - 0.016] {
        let drag: Vec<_> = (0..=8)
            .map(|k| grown(from + 0.002 * f64::from(k)))
            .collect();
        for pair in drag.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            assert!((wood(b) / wood(a) - 1.0).abs() < 0.05, "wood at {from}");
            assert!(
                (stems(b).0 / stems(a).0 - 1.0).abs() < 0.03,
                "height at {from}"
            );
            assert!(b.snapshot().max_eps_flow < 1e-11 && b.snapshot().max_eps_stock < 1e-11);
        }
    }
    for spread in [0.3, 0.5, 1.5, 4.0, 12.0] {
        let mut f = birch(12.0, 0.9, 4.0, 0.0, 0.45);
        f.traits.form.stem_fork_spread_m = spread;
        tree(&f).validate().unwrap();
        sound(&f, &format!("spread {spread}"));
    }
}

/// A stem the fork seats just past the collar's end stands on the flush
/// above it as every branch of the tree stands on its flush, joined at that
/// flush's tip: widening the spread across the collar's end leaves no
/// junction hanging further than an unforked tree's do.
#[test]
fn a_stem_seated_past_the_collar_stands_as_any_branch_does() {
    for seed in [13, 42, 7, 99] {
        for spread in [0.7, 2.0, 2.90, 2.92, 2.94, 2.96, 3.5, 12.0] {
            let mut f = birch(40.0, 1.0, 0.0, 0.0, 0.45);
            f.skeleton.seed = seed;
            f.traits.form.stem_fork_spread_m = spread;
            let t = tree(&f);
            for n in &t.nodes[1..t.crossover] {
                let on = t.nodes[n.parent.unwrap() as usize].position.y;
                let hangs = on - n.position.y;
                assert!(
                    n.position.y > 4.0 || hangs < 0.15,
                    "seed {seed}, spread {spread}: a shoot hangs {hangs} m from {on} m"
                );
            }
        }
    }
}
