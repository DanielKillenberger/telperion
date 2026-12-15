//! Clumps of stems on one collar (`basalStems`, `basalSpreadRad`) and swollen
//! boles (`trunkSwell`, `trunkSwellAt`): dormant on every shipped preset,
//! sound through the wood, the roots and the wind, and without a jump along
//! either walk. The grower's arena is in metres with +Z up, the tree with +Y.
use super::arena::{mark_main_stem, Arena};
use super::basal::stem_share;
use super::crown_tests::{digest, pinned};
use super::swell::{bell, FOOT};
use super::{GrowthSession, ModelConstants, Solid, Traits};
use crate::presets::{Family, Preset, CATALOGUE};
use crate::tree::Tree;
use crate::wind::WindSolver;
use crate::{capability, mesh, pipeline};

const SEED: u32 = 42;

fn grown(t: Traits, age: u32) -> GrowthSession {
    let mut g = GrowthSession::begin(t, ModelConstants::default(), u64::from(SEED));
    g.grow_to(age);
    g
}

/// The silver birch at `age` with its four rows set.
fn birch(age: f64, stems: f64, spread: f64, swell: f64, at: f64) -> Family {
    let mut f = Preset::SilverBirch.parameters();
    f.age = age;
    f.skeleton.seed = SEED;
    let form = &mut f.traits.form;
    form.basal_stems = stems;
    form.basal_spread_rad = spread;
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

/// The collar segments of an arena: the stems' first.
fn collars(a: &Arena) -> Vec<usize> {
    let collar = |i: &usize| a.segs[*i].parent == u32::MAX && a.segs[*i].alive();
    (0..a.segs.len()).filter(collar).collect()
}

/// Each stem's wood volume, leaf area and apex, by the collar it stands on.
fn stems(g: &GrowthSession) -> Vec<(f64, f64, [f64; 3])> {
    let a = g.arena();
    let main = mark_main_stem(&a.segs);
    let mut of = vec![0usize; a.segs.len()];
    let mut out = vec![(0.0, 0.0, [0.0, 0.0, f64::NEG_INFINITY]); a.segs.len()];
    for (i, s) in a.segs.iter().enumerate() {
        of[i] = if s.parent == u32::MAX {
            i
        } else {
            of[s.parent as usize]
        };
        if !s.alive() {
            continue;
        }
        let stem = &mut out[of[i]];
        stem.0 += s.section * s.length;
        stem.1 += a.seg_leaf_area(i);
        if main[i] && f64::from(s.tip[2]) > stem.2[2] {
            stem.2 = s.tip_v3();
        }
    }
    collars(a).into_iter().map(|c| out[c]).collect()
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

/// The stems' first nodes: the root's children on a stem.
fn stem_roots(t: &Tree) -> Vec<usize> {
    let stem = |i: &usize| t.nodes[*i].parent == Some(0) && t.nodes[*i].stem;
    (1..t.crossover).filter(stem).collect()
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

/// Every shipped preset keeps the four rows where they draw nothing, stands
/// on one stem, and grows the arena its pin measured before the rows existed
/// (`crown_tests`; the oak's tree is held by `suite::species`' digests).
#[test]
fn every_shipped_preset_is_dormant_and_grows_the_tree_it_grew() {
    for &(_, id, _, _) in CATALOGUE {
        let form = Preset::from_id(id).unwrap().parameters().traits.form;
        let rows = (
            form.basal_stems,
            form.basal_spread_rad,
            form.trunk_swell,
            form.trunk_swell_at,
        );
        assert_eq!(rows, (1.0, 0.0, 0.0, 0.45), "{id}");
    }
    let mut seen = 0;
    for (preset, age, was) in pinned() {
        let g = grown(preset.parameters().traits.to_traits(), age);
        assert_eq!(collars(g.arena()), [0], "{preset:?}");
        assert_eq!(digest(&g), was, "{preset:?} at {age}");
        seen += 1;
    }
    assert_eq!(seen, 11);
}

/// The two rows another row wakes draw nothing while it sleeps: a spread on
/// one stem, and a peak on an unswollen bole, leave the tree bit for bit.
#[test]
fn spread_and_peak_are_dormant_on_one_unswollen_stem() {
    for preset in [Preset::SilverBirch, Preset::NorwaySpruce, Preset::DatePalm] {
        let mut plain = preset.parameters();
        plain.age = 9.0;
        plain.skeleton.seed = SEED;
        let was = tree(&plain);
        for (spread, at) in [(1.0, 0.45), (0.0, 0.1), (0.6, 0.85)] {
            let mut f = plain.clone();
            f.traits.form.basal_spread_rad = spread;
            f.traits.form.trunk_swell_at = at;
            let now = tree(&f);
            assert!(now.nodes == was.nodes, "{preset:?} {spread} {at}");
            assert_eq!(now.roots.len(), was.roots.len());
        }
    }
}

#[test]
fn the_vocabulary_names_the_clump_and_the_swollen_bole() {
    for name in ["multistem-clump", "caudex-swell"] {
        assert!(capability::EXPRESSED.iter().any(|c| c.name == name));
        assert_eq!(capability::support(name), capability::Support::Expressed);
    }
}

/// Five stems on one collar: five major stems, each smaller than the lone
/// tree's because they share its light and carbon, fanned apart, with the
/// year's carbon closed.
#[test]
fn five_stems_share_one_collar_and_compete_for_its_light() {
    let lone = grown(birch(20.0, 1.0, 0.0, 0.0, 0.45).traits.to_traits(), 20);
    let clump = grown(birch(20.0, 5.0, 0.28, 0.0, 0.45).traits.to_traits(), 20);
    assert!(clump.snapshot().max_eps_flow < 1e-11 && clump.snapshot().max_eps_stock < 1e-11);
    let (one, five) = (stems(&lone), stems(&clump));
    assert_eq!((one.len(), five.len()), (1, 5));
    let (wood, leaf, top) = one[0];
    let total_leaf: f64 = five.iter().map(|s| s.1).sum();
    assert!(total_leaf > leaf && total_leaf < 5.0 * leaf, "{total_leaf}");
    for (k, &(w, l, apex)) in five.iter().enumerate() {
        // A major stem, not a sprout: over half the lone tree's height and
        // a tenth of its wood; and a competitor: under all of either.
        assert!(apex[2] > 0.5 * top[2] && apex[2] < top[2], "stem {k}");
        assert!(w > 0.1 * wood && w < wood && l < leaf, "stem {k}: {w} {l}");
        // The stems stand apart at their apices by over a metre each.
        for other in &five[..k] {
            let apart = (apex[0] - other.2[0]).hypot(apex[1] - other.2[1]);
            assert!(apart > 1.0, "stems {k} apart by {apart}");
        }
        // Each beside the first holds its lean away from the collar.
        assert!(k == 0 || apex[0].hypot(apex[1]) > 1.0, "stem {k}");
    }

    let f = birch(20.0, 5.0, 0.28, 0.0, 0.45);
    let t = tree(&f);
    t.validate().unwrap();
    let roots = stem_roots(&t);
    assert_eq!((roots.len(), t.stem_apices().len()), (5, 5));
    // One connected tree: every node's parent is before it, back to node 0,
    // which carries every stem's pipe together.
    let pipes: f64 = roots.iter().map(|&i| t.nodes[i].radius.powi(2)).sum();
    assert!(t.nodes[0].radius >= pipes.sqrt() * 0.999, "{pipes}");
    assert!(t.nodes[0].radius < 1.3 * pipes.sqrt());
    assert!(!t.roots.is_empty(), "a clump keeps its root flare");
    for (i, r) in t.roots.iter().enumerate() {
        assert!(r.is_valid(i), "root {i}");
    }
    sound(&f, "five stems");
}

/// Every count of stems, whole and part, and a clump of palms, builds wood,
/// roots and a wind rig with nothing degenerate.
#[test]
fn every_stem_count_builds_sound_wood_roots_and_wind() {
    for stems in [1.0001, 1.5, 2.0, 3.0, 4.7, 6.0, 9.0, 12.0] {
        for spread in [0.0, 0.28, 1.0] {
            let f = birch(7.0, stems, spread, 0.0, 0.45);
            let t = tree(&f);
            t.validate().unwrap();
            assert_eq!(
                stem_roots(&t).len(),
                stems.ceil() as usize,
                "{stems} {spread}"
            );
            sound(&f, &format!("{stems} stems spread {spread}"));
        }
    }
    let mut palms = Preset::DatePalm.parameters();
    palms.age = 25.0;
    palms.traits.form.basal_stems = 3.0;
    palms.traits.form.basal_spread_rad = 0.3;
    assert_eq!(tree(&palms).stem_apices().len(), 3);
    sound(&palms, "three palms");
    let both = birch(12.0, 3.0, 0.3, 1.5, 0.45);
    tree(&both).validate().unwrap();
    sound(&both, "three swollen stems");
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
    let unswollen = tree(&birch(25.0, 1.0, 0.0, 0.0, 0.45));
    let (plain, swollen) = (
        tree(&birch(25.0, 1.0, 0.0, EASED, 0.45)),
        tree(&birch(25.0, 1.0, 0.0, 2.0, 0.45)),
    );
    swollen.validate().unwrap();
    only_more_rings(&unswollen, &plain);
    assert_eq!(plain.nodes.len(), swollen.nodes.len());
    let stem = stem_nodes(&plain, stem_roots(&plain)[0]);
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
    let mut scaled = birch(25.0, 1.0, 0.0, 0.0, 0.45);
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
    let seedling = tree(&birch(1.0, 1.0, 0.0, 2.0, 0.45));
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
        let mut f = birch(25.0, 1.0, 0.0, swell, 0.45);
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
    let rooted = |swell: f64| sound(&birch(25.0, 1.0, 0.0, swell, 0.45), "rooted").curve;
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

/// The seedling a walk starts from moves with `basalStems` by no jump: a
/// stem is born with nothing, and every stem's place and share moves by no
/// more than the step allows. Its leaves come in whole shoots, as every
/// axis's do, so its wood moves by under one seed shoot's third of a
/// seedling stem's.
#[test]
fn a_stem_is_born_from_nothing() {
    let seedling = |stems: f64| {
        let mut t = birch(1.0, stems, 0.28, 0.0, 0.45).traits.to_traits();
        t.basal_stems = stems;
        GrowthSession::begin(t, ModelConstants::default(), u64::from(SEED))
    };
    let shoot = Preset::SilverBirch.parameters().traits.form.shoot_max_m;
    let step = 1e-3;
    let mut before = seedling(1.0);
    for k in 1..=4000 {
        let stems = 1.0 + f64::from(k) * step;
        let now = seedling(stems);
        let (a, b) = (before.arena(), now.arena());
        assert_eq!(collars(b).len(), stems.ceil() as usize, "{stems}");
        for (i, s) in b.segs.iter().enumerate() {
            let share = stem_share(stems, i as u32);
            assert!(i == 0 || (f64::from(s.recruitment) - share).abs() < 1e-6);
            // A stem not there a step ago is compared with nothing at all.
            let (was_tip, was_wood) = a
                .segs
                .get(i)
                .map_or(([0.0; 3], 0.0), |p| (p.tip_v3(), p.section * p.length));
            let tip = s.tip_v3();
            let moved = (0..3)
                .map(|c| (tip[c] - was_tip[c]).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!(
                moved <= 2.0 * shoot * step + 1e-6,
                "{stems} stem {i}: {moved}"
            );
            let wood = (s.section * s.length - was_wood).abs();
            let whole = b.segs[0].section * b.segs[0].length;
            assert!(
                wood < whole / 3.0,
                "{stems} stem {i}: {wood} of {whole} m³ in a step"
            );
        }
        before = now;
    }
}

/// A fixed-seed walk from one stem to three: the stems counted are the
/// walk's, and no step moves the grown tree's wood or height by more than a
/// twelfth, across the two steps a stem is born on as across every other.
#[test]
fn a_walk_from_one_stem_to_three_has_no_pop() {
    let measure = |stems: f64| {
        let g = grown(birch(15.0, stems, 0.28, 0.0, 0.45).traits.to_traits(), 15);
        let each = self::stems(&g);
        let wood: f64 = each.iter().map(|s| s.0).sum();
        let height = each.iter().map(|s| s.2[2]).fold(0.0, f64::max);
        (each, wood, height)
    };
    let (_, mut wood, mut height) = measure(1.0);
    for k in 1..=200 {
        let stems = 1.0 + f64::from(k) * 0.01;
        let (each, w, h) = measure(stems);
        assert_eq!(each.len(), stems.ceil() as usize);
        assert!(
            (w - wood).abs() < wood / 12.0,
            "{stems}: wood {wood} to {w}"
        );
        assert!(
            (h - height).abs() < height / 12.0,
            "{stems}: {height} to {h}"
        );
        // The stem growing in is as much of a stem as its share, and no
        // more than a sprout while its share is a twentieth.
        let frac = stems - stems.floor();
        if frac > 0.0 && frac <= 0.05 {
            let newest = each.last().unwrap();
            assert!(
                newest.0 < 0.01 * w,
                "{stems}: a stem born with {}",
                newest.0
            );
        }
        (wood, height) = (w, h);
    }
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
        let mut f = birch(14.0, 1.0, 0.0, swell, 0.45);
        f.traits.roots.count = 0.0;
        f
    };
    let wood = |f: &Family| mesh::build(f).unwrap().wood.unwrap().flattened();
    let plain = tree(&at(EASED));
    only_more_rings(&tree(&at(0.0)), &plain);
    // A clump's stems stand off the collar, and their rings on the same wood.
    let clump = |swell: f64| tree(&birch(14.0, 3.0, 1.0, swell, 0.45));
    only_more_rings(&clump(0.0), &clump(EASED));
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

/// A stem that has just begun is drawn inside the collar it stands on: its
/// run, a hair long, is no wider than the root's own ring and reaches no
/// further than its own length, so no wood appears where the tree had none,
/// swollen or not, on a seedling or a tree, and on a seedling so thin that
/// the sprout's least radius is three quarters of its collar's.
#[test]
fn a_stem_just_begun_is_drawn_inside_its_collar() {
    let cases = [
        (1.0, 1, 0.0, false),
        (1.0, 1, 2.0, false),
        (1.0, 1, 3.0, true),
        (14.0, 1, 2.0, false),
        (14.0, 2, 0.0, false),
    ];
    for (age, whole, swell, thin) in cases {
        let mut f = birch(age, f64::from(whole) + 1e-4, 0.28, swell, 0.5);
        if thin {
            let form = &mut f.traits.form;
            form.primary_radius_m = 0.002;
            form.secondary_growth = 0.0;
            form.shoot_max_m = 0.05;
            form.fine_shoot_leaf_m2 = 0.001;
        }
        let t = tree(&f);
        let root = t.nodes[0].clone();
        let stems = stem_roots(&t).len();
        assert!(
            age > 1.0 || stems == whole as usize + 1,
            "a seedling of {stems}"
        );
        let curve = sound(&f, "a stem just begun").curve;
        let trunks: Vec<_> = curve.runs.iter().filter(|r| r.trunk).collect();
        let collar = curve.points[trunks[0].first as usize].radius;
        let born = trunks.iter().filter(|r| {
            let tip = curve.points[(r.first + r.count - 1) as usize];
            tip.centre.distance(root.position) < 0.01
        });
        assert_eq!(
            born.clone().count(),
            stems - whole as usize,
            "{age} {whole}"
        );
        for run in born {
            for p in &curve.points[run.first as usize..][..run.count as usize] {
                assert!(
                    p.radius <= collar * (1.0 + 1e-9),
                    "{} past {collar}",
                    p.radius
                );
                assert!(p.centre.y < root.position.y + 0.01, "{age} {whole}");
            }
        }
    }
}

/// A cut that takes one stem of a clump at its collar leaves the others
/// standing, and the clump grows on with its carbon closed.
#[test]
fn a_stem_cut_at_its_collar_leaves_the_clump_standing() {
    let mut g = grown(birch(6.0, 3.0, 1.0, 0.0, 0.45).traits.to_traits(), 6);
    let seats = collars(g.arena());
    assert_eq!(seats.len(), 3);
    let base = g.arena().segs[seats[1]].base_v3();
    let at = [base[0], base[2], -base[1]];
    let cut = g.cut(&Solid::cuboid([0.; 3], 0., at, [0.05; 3], 0.));
    assert!(cut.unwrap().removed_segments > 0);
    assert_eq!(collars(g.arena()).len(), 2);
    g.grow_to(8);
    assert!(g.snapshot().max_eps_flow < 1e-11 && g.snapshot().max_eps_stock < 1e-11);
}
