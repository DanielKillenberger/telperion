//! A stump is what stood below the cut: it ends where the saw went, and its
//! foot and its coat stay those of the tree that stood on it.
use crate::math::Vec3;
use crate::mesh::GrowthSession;
use crate::over_seeds::over_seeds;
use crate::pipeline::surface::{AttachmentSurface, Curve};
use crate::pipeline::{self, Detail, Request};
use crate::presets::{Family, Preset, CATALOGUE};
use crate::tree::Tree;
use crate::Solid;

fn grown(preset: Preset, age: f64) -> GrowthSession {
    session(preset.parameters(), age)
}

fn session(family: Family, age: f64) -> GrowthSession {
    seeded(family, age, 7)
}

fn seeded(mut family: Family, age: f64, seed: u32) -> GrowthSession {
    (family.age, family.skeleton.seed) = (age, seed);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(age).unwrap();
    session
}

fn level(height: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])])
}

/// The clothed summer tree and its curve.
fn drawn(session: &GrowthSession) -> (Tree, Curve) {
    let season = session.season_pose(f64::from(session.committed())).unwrap();
    let (family, mut tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
    let request = Request {
        curve: true,
        ..Request::default()
    };
    let built = pipeline::from_tree(&family, &mut tree, request, 0.0).unwrap();
    (tree, built.curve.unwrap())
}

#[test]
fn every_species_is_sawn_where_it_is_drawn() {
    for (_, id, ..) in CATALOGUE {
        let preset = Preset::from_id(id).unwrap();
        let mut cuts = vec![(12.0, 0.5), (30.0, 1.5)];
        cuts.extend((preset == Preset::DatePalm).then_some((30.0, 3.0)));
        for (age, height) in cuts {
            let mut session = grown(preset, age);
            session.cut(&level(height)).unwrap();
            let curve = session.drawn(age).unwrap().curve;
            let ended = curve.saws.iter().filter(|saw| saw.years > 0);
            let stem = ended.max_by(|a, b| a.radius.total_cmp(&b.radius));
            let y = stem.expect("the stem was sawn").centre.y;
            assert!((y - height).abs() < 2e-3, "{preset:?}: {y} m of {height}");
        }
    }
}

#[test]
fn a_twig_on_an_establishing_stem_is_cut_where_it_is_drawn() {
    let mut family = Preset::SilverBirch.parameters();
    let canopy = &mut family.canopy;
    (canopy.rosette_fronds, canopy.frond_establishment) = (12.0, 4.0);
    let mut session = session(family, 8.0);
    let (whole, _) = drawn(&session);
    // A twig stands on the wood of a stem and is none itself.
    let on_stem = |tree: &Tree, n: usize| {
        let node = &tree.nodes[n];
        !node.stem && node.parent.is_some_and(|p| tree.nodes[p as usize].stem)
    };
    let twigs = (0..whole.nodes.len()).filter(|&n| on_stem(&whole, n));
    let high = twigs.map(|n| whole.nodes[n].position.y).fold(0.0, f64::max);
    let height = 0.8 * high;
    session.cut(&level(height)).unwrap();
    let (stump, _) = drawn(&session);
    let twigs = &stump.nodes[stump.crossover..];
    let ends: Vec<_> = twigs.iter().filter(|n| n.cut).collect();
    assert!(!ends.is_empty(), "the cut met no twig");
    for end in ends {
        let off = (end.position.y - height).abs();
        assert!(off < 2e-3, "a twig ends {off} m from the cut");
    }
    let top = stump.nodes.iter().map(|n| n.position.y).fold(0.0, f64::max);
    assert!(top < height + 2e-3, "wood stands to {top} m of {height}");
}

#[test]
fn a_stump_keeps_the_foot_of_its_tree() {
    for (preset, age, height) in [
        (Preset::SilverBirch, 30.0, 1.5),
        (Preset::NorwaySpruce, 20.0, 1.2),
        (Preset::DatePalm, 12.0, 1.0),
        (Preset::Telperion, 20.0, 2.0),
    ] {
        let mut session = grown(preset, age);
        let (whole, before) = drawn(&session);
        // The second cut finds a stump, and is made on it.
        for height in [1.3 * height, height] {
            session.cut(&level(height)).unwrap();
        }
        let (stump, after) = drawn(&session);
        assert_eq!(whole.roots, stump.roots, "{preset:?}: other roots");
        assert_eq!(before.height, after.height, "{preset:?}");
        // A leaf low on the stem finds the bark where it is drawn.
        let params = preset.parameters().surface;
        let own = pipeline::grown_envelope(&stump).height;
        let low = (1..stump.crossover).find(|&n| {
            let node = &stump.nodes[n];
            node.stem && node.position.y > 0.05
        });
        let low = low.expect("a stem");
        let seat = |height| {
            let bark = AttachmentSurface::new(&stump, height, &params).unwrap();
            let (at, out) = (stump.nodes[low].position, Vec3::new(1.0, 0.0, 0.0));
            bark.point(low, at, out, stump.nodes[low].radius)
        };
        assert_eq!(seat(own), seat(after.height), "{preset:?}: a leaf's seat");
        let foot = |curve: &Curve| -> Vec<_> {
            let trunk = curve.run_points(&curve.runs[0]).iter();
            let low = trunk.take_while(|p| p.centre.y < 0.5 * height);
            low.map(|p| (p.centre, p.radius)).collect()
        };
        let (was, is) = (foot(&before), foot(&after));
        assert!(was.len() > 2 && was.len() == is.len(), "{preset:?}");
        for ((a, r), (b, s)) in was.iter().zip(&is) {
            let off = a.distance(*b).max(f64::from((r - s).abs()));
            assert!(off < 1e-4, "{preset:?}: the foot moved {off} m");
        }
    }
}

#[test]
fn a_sawn_palm_keeps_its_leaf_bases_and_its_fibre() {
    let height = 3.0;
    let mut family = Preset::DatePalm.parameters();
    let canopy = &mut family.canopy;
    (canopy.stem_fibre, canopy.stem_fibre_length) = (0.5, 0.3);
    let mut session = session(family, 30.0);
    let (whole, _) = drawn(&session);
    session.cut(&level(height)).unwrap();
    let (stump, _) = drawn(&session);
    // A boot the saw met went with the wood above.
    for boot in &stump.sections {
        for k in 0..32 {
            let (sin, cos) = (f64::from(k) * std::f64::consts::TAU / 32.).sin_cos();
            let top = boot.vertex(&boot.rings[2], cos, sin).y;
            assert!(top < height + 0.08, "a boot stands to {top} m");
        }
    }
    // Nor does a strand's own rise inside the wood come out of the face.
    let rooted = stump.fibre.clone().step_by(2);
    for y in rooted.map(|k| stump.nodes[k as usize].position.y) {
        assert!(y < height - 0.03, "a strand is rooted at {y} m");
    }
    let boots = |tree: &Tree| tree.sections.iter().map(|s| s.origin).collect::<Vec<_>>();
    let strands = |tree: &Tree| {
        let nodes = tree.fibre.start as usize..tree.fibre.end as usize;
        tree.nodes[nodes]
            .iter()
            .map(|n| n.position)
            .collect::<Vec<_>>()
    };
    for (what, was, is) in [
        ("boots", boots(&whole), boots(&stump)),
        ("fibre", strands(&whole), strands(&stump)),
    ] {
        let below = was.iter().filter(|p| p.y < height).count();
        assert!(below > 20, "{what}: the whole palm bears {below} there");
        assert!(4 * is.len() >= 3 * below, "{what}: {} of {below}", is.len());
        // Near the cut the stem's own middle is taken over less of it.
        for at in is.iter().filter(|p| p.y < height - 0.7) {
            let off = was.iter().map(|p| p.distance(*at)).fold(f64::MAX, f64::min);
            assert!(off < 5e-3, "{what}: one stands {off} m from any before");
        }
    }
}

#[test]
fn no_fibre_stands_past_the_face_of_a_leaning_palm() {
    let height = 3.0;
    for seed in 1..=24 {
        let mut family = Preset::DatePalm.parameters();
        let canopy = &mut family.canopy;
        (canopy.stem_fibre, canopy.stem_fibre_length) = (0.5, 0.3);
        let mut session = seeded(family, 30.0, seed);
        session.cut(&level(height)).unwrap();
        let (stump, curve) = drawn(&session);
        let stem = stump.nodes.iter().filter(|n| n.stem);
        let tip = stem.max_by(|a, b| a.position.y.total_cmp(&b.position.y));
        let tip = tip.unwrap();
        for run in &curve.runs {
            let points = curve.run_points(run);
            if points.iter().any(|p| p.radius > 0.02) {
                continue;
            }
            for pair in points.windows(2) {
                for k in 0..=20 {
                    let p = Curve::hermite_point(&pair[0], &pair[1], f64::from(k) / 20.);
                    let off = p.centre - tip.position;
                    let past = p.centre.y + p.radius - height;
                    let over = off.x.hypot(off.z) < tip.radius;
                    assert!(!over || past < 0., "seed {seed}: {past} m past the saw");
                }
            }
        }
    }
}

#[test]
fn a_slanted_cut_leaves_no_fibre_over_its_face() {
    let mut family = Preset::DatePalm.parameters();
    let canopy = &mut family.canopy;
    (canopy.stem_fibre, canopy.stem_fibre_length) = (0.5, 0.3);
    let mut session = session(family, 30.0);
    let (at, down) = ([0.0, 2.0, 0.0], [0.6, -0.8, 0.0]);
    session
        .cut(&Solid::from_world([0.0; 3], 0.0, &[(at, down)]))
        .unwrap();
    let (stump, curve) = drawn(&session);
    let stem = curve.saws.iter().find(|saw| saw.years > 0).unwrap();
    let rooted = stump.fibre.clone().step_by(2);
    let roots: Vec<_> = rooted.map(|k| stump.nodes[k as usize].position).collect();
    assert!(roots.len() > 20, "{} strands", roots.len());
    for root in roots {
        let under = stem.plane.offset - stem.plane.normal.dot(root);
        assert!(under > 0.03, "a strand is rooted {under} m under the face");
    }
}

/// Half the breadth from above of what stands at `places`, the wider way.
fn breadth(places: impl Iterator<Item = Vec3>) -> f64 {
    let (mut min, mut max) = ([f64::MAX; 2], [f64::MIN; 2]);
    for at in places {
        for (k, v) in [at.x, at.z].into_iter().enumerate() {
            (min[k], max[k]) = (min[k].min(v), max[k].max(v));
        }
    }
    0.5 * (max[0] - min[0]).max(max[1] - min[1])
}

#[test]
fn a_stump_knows_the_crown_that_stood_over_it() {
    for (preset, age) in [
        (Preset::SilverBirch, 30.0),
        (Preset::DatePalm, 30.0),
        (Preset::Telperion, 20.0),
    ] {
        let mut session = grown(preset, age);
        let whole = session.drawn(age).unwrap();
        assert_eq!(whole.curve.stood_crown, 0.0);
        let leaves = &whole.foliage.instances;
        let crown = breadth((0..leaves.len()).map(|k| leaves.position(k)));
        for height in [0.5, 0.3] {
            session.cut(&level(height)).unwrap();
            let kept = session.drawn(age).unwrap().curve.stood_crown;
            assert!(
                (kept / crown - 1.0).abs() < 0.15,
                "{preset:?}: {kept} m of {crown}"
            );
        }
    }
}

#[test]
fn nothing_grows_out_of_a_face() {
    let mut family = Preset::SilverBirch.parameters();
    (family.age, family.skeleton.seed) = (40.0, 1);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(40.0).unwrap();
    session.cut(&level(1.5)).unwrap();
    let stump = session.drawn(40.0).unwrap();
    let trunk = stump.curve.saws[0];
    let leaves = &stump.foliage.instances;
    let places = (0..leaves.len()).map(|k| leaves.position(k));
    let inside =
        |p: &Vec3| p.y > 1.3 && (p.x - trunk.centre.x).hypot(p.z - trunk.centre.z) < trunk.radius;
    assert_eq!(places.filter(inside).count(), 0);
    // The box says how tall the stump is.
    let top = stump.bounds.max.y;
    assert!(
        (1.5..1.55).contains(&top),
        "a stump of 1.5 m is {top} m tall"
    );
}

#[test]
fn a_root_keeps_under_all_of_a_lobed_face() {
    let mut session = grown(Preset::Laurelin, 60.0);
    session.cut(&level(0.8)).unwrap();
    let curve = session.drawn(60.0).unwrap().curve;
    let trunk = *curve.saws.iter().find(|saw| saw.years > 0).unwrap();
    let ring = curve.end_ring(trunk.run, 64);
    let edge = |p: &Vec3| p.distance(trunk.centre);
    let widest = ring.iter().map(edge).fold(0.0, f64::max);
    let under = curve.saws.iter().filter(|saw| saw.years == 0);
    let reaches: Vec<f64> = under.map(|saw| saw.radius).collect();
    assert!(widest > 1.2 * trunk.radius && !reaches.is_empty());
    let most = reaches.iter().copied().fold(0.0, f64::max);
    assert!(most > 0.95 * widest, "{most} m of {widest}");
}

#[test]
fn a_stump_is_as_tall_as_it_was_cut() {
    for (preset, age, height) in [
        (Preset::Laurelin, 60.0, 1.0),
        (Preset::Laurelin, 60.0, 0.6),
        (Preset::Telperion, 40.0, 1.0),
        (Preset::SilverBirch, 40.0, 0.3),
        (Preset::OregonWhiteOak, 60.0, 0.3),
    ] {
        let mut session = grown(preset, age);
        session.cut(&level(height)).unwrap();
        let stump = session.drawn(age).unwrap();
        assert!(
            (stump.height() - height).abs() < 0.001,
            "{preset:?}: {} m",
            stump.height()
        );
        let tall = stump.curve.bounds().unwrap().max.y;
        assert!(
            (height - 0.01..height + 0.05).contains(&tall),
            "{preset:?}: a stump of {height} m is {tall} m tall"
        );
    }
}

/// Three years after its cut, how many leaves stand in or over the face of a
/// stump, where wood of the tree's own grew through it. A stem that did not pay
/// has lost its face by then, and has a closed end instead.
fn grown_through(preset: Preset, age: f64, height: f64, seed: u32) -> usize {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (age + 3.0, seed);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(age).unwrap();
    session.cut(&level(height)).unwrap();
    let before = drawn(&session).1;
    // The stem is told by its wood: another may be the first to be drawn later.
    let wood = before.faces.iter().find(|face| face.at == 0).unwrap().wood;
    session.grow_to(age + 3.0).unwrap();
    let mesh = session.drawn(age + 3.0).unwrap();
    let curve = &mesh.curve;
    let of = format!("{preset:?} of seed {seed}");
    assert!(
        curve.points.len() > before.points.len(),
        "{of}: nothing grew"
    );
    let Some(face) = curve.faces.iter().find(|face| face.wood == wood) else {
        assert!(!session.has_living(wood), "{of}: a stem without its face");
        let coarse = curve.coarse_prefix(0.09, 0.001).unwrap();
        assert_eq!(open_edges(&coarse.mesh.indices), 0, "{of}: an open end");
        return 0;
    };
    let stump = *curve.saws.iter().find(|saw| saw.run == face.at).unwrap();
    assert!((stump.centre.y - height).abs() < 0.05, "{of}");
    // How far past the face a place is along the stem, and how far beside it.
    let from = |p: Vec3| {
        let up = (p - stump.centre).dot(stump.axis);
        (up, (p - stump.centre - stump.axis * up).length())
    };
    // What is new leaves the limb from its side, under the face.
    for run in curve.runs.iter().filter(|run| run.parent == face.at) {
        let foot = curve.points[run.first as usize].centre;
        assert!(from(foot).0 < 0.0, "{of}: a shoot at {foot:?}");
    }
    let stem = curve.run_points(&curve.runs[face.at as usize]);
    let within = |p: Vec3| {
        stem.windows(2).any(|pair| {
            let way = pair[1].centre - pair[0].centre;
            let share = (p - pair[0].centre).dot(way) / way.dot(way);
            let on = pair[0].centre + way * share;
            (0.0..=1.0).contains(&share) && on.distance(p) < 0.9 * pair[1].radius
        })
    };
    let leaves = &mesh.foliage.instances;
    let places = (0..leaves.len()).map(|k| leaves.position(k));
    let inside = places.filter(|&p| {
        let (up, aside) = from(p);
        let over = (0.0..0.1).contains(&up) && aside < 0.9 * stump.radius;
        over || (p.y > height - 0.2 && within(p))
    });
    inside.count()
}

/// Over the stump of the one birch a twig from beside it hangs. Through that of
/// the oak a limb grew that broke low in the stem: the grower still lets one
/// limb grow through another (`a-shoot-does-not-grow-through-its-tree-s-older-wood`).
/// One of them that no longer does is taken off the list.
#[test]
fn a_stump_grows_on_from_below_its_face() {
    for (preset, age, height, known) in [
        (Preset::SilverBirch, 6.0, 1.0, 1),
        (Preset::OregonWhiteOak, 20.0, 3.0, 22),
    ] {
        let stump = |seed| {
            let leaves = grown_through(preset, age, height, seed);
            assert!(
                seed != known || leaves > 0,
                "{preset:?}: seed {seed} holds now"
            );
            if seed == known {
                0.0
            } else {
                leaves as f64
            }
        };
        over_seeds(&format!("{preset:?} stump"), 24, 0.0, stump).holds(24, 0.0);
    }
}

/// This oak stood on two stems at the cut. The thinner one's tip is left the
/// tree's highest, by millimetres, so the thicker is no longer its main stem and
/// owes for its wood as any limb does. Its top seven decimetres do not pay and
/// fall within two years, and the stem ends blunt at the joint below, over a
/// living shoot. The other stem keeps its face.
#[test]
fn a_stem_that_does_not_pay_falls_back_to_a_closed_end() {
    let mut family = Preset::OregonWhiteOak.parameters();
    (family.age, family.skeleton.seed) = (24.0, 120);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(20.0).unwrap();
    session.cut(&level(3.0)).unwrap();
    // The two stems by the number their wood is drawn from.
    let faces = |curve: &Curve| curve.faces.iter().map(|f| f.wood).collect::<Vec<_>>();
    let curve = drawn(&session).1;
    let stem_of = |run: u32| {
        let face = curve.faces.iter().find(|f| f.at == run).unwrap();
        let saw = curve.saws.iter().find(|s| s.run == run).unwrap();
        (face.wood, saw.centre, saw.radius)
    };
    let [(thick, sawn, wide), (thin, _, narrow)] = [0, 1].map(stem_of);
    assert!(wide > 2.0 * narrow && narrow > 0.03);
    session.grow_to(21.0).unwrap();
    let stand = faces(&drawn(&session).1);
    assert!(stand.contains(&thick) && stand.contains(&thin));
    for age in [22.0, 23.0, 24.0] {
        session.grow_to(age).unwrap();
        let curve = drawn(&session).1;
        let stand = faces(&curve);
        assert!(!stand.contains(&thick) && stand.contains(&thin), "{age}");

        // The thick stem ends seven decimetres under where it was sawn.
        let line = curve.run_points(&curve.runs[0]);
        let [.., below, end] = line else {
            unreachable!("a stem has two points")
        };
        let aside = (end.centre.x - sawn.x).hypot(end.centre.z - sawn.z);
        assert!(curve.runs[0].cut && aside < 0.2, "{aside} m aside");
        assert!((2.2..2.4).contains(&end.centre.y), "{} m", end.centre.y);
        let way = (end.centre - below.centre).normalized();
        let under = |run: &crate::surface::CurveRun| {
            let down = (end.centre - curve.run_points(run)[0].centre).dot(way);
            run.parent == 0 && !run.dead && !run.cut && (0.1..0.4).contains(&down)
        };
        assert!(curve.runs.iter().any(under), "no shoot below the end");

        // Its own triangles reach past the end and leave no edge open.
        let wood = curve.coarse_prefix(0.09, 0.001).unwrap();
        let of_stem = |i: &&u32| wood.vertex_runs[**i as usize] == 0;
        let drawn = wood.mesh.indices.iter().filter(of_stem);
        let top = drawn.map(|&i| wood.mesh.positions[3 * i as usize + 1]);
        let top = f64::from(top.fold(f32::MIN, f32::max)) - end.centre.y;
        assert!((0.0..end.radius).contains(&top), "{top} m past the end");
        assert_eq!(open_edges(&wood.mesh.indices), 0);
    }
}

/// The edges of a mesh that are not between two triangles.
fn open_edges(indices: &[u32]) -> usize {
    let mut sides = std::collections::HashMap::new();
    for t in indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    sides.values().filter(|&&n| n != 2).count()
}

/// Limbs clipped by the plane, and their leaves, make a stump no taller; what
/// grows over it does.
#[test]
fn a_cut_tree_says_how_tall_it_stands() {
    let mut session = grown(Preset::JapaneseMaple, 48.0);
    let whole = session.drawn(48.0).unwrap();
    assert_eq!(whole.height(), whole.bounds.max.y);
    session.cut(&level(2.4)).unwrap();
    let cut = session.drawn(48.0).unwrap();
    assert!(cut.curve.saws.len() > 5 && cut.bounds.max.y > 2.45);
    assert!((cut.height() - 2.4).abs() < 0.001, "{} m", cut.height());

    let mut family = Preset::SilverBirch.parameters();
    // A seed whose stump sprouts again.
    (family.age, family.skeleton.seed) = (9.0, 3);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(6.0).unwrap();
    session.cut(&level(1.0)).unwrap();
    session.grow_to(9.0).unwrap();
    let grown = session.drawn(9.0).unwrap();
    assert!(grown.height() > 2.0, "{} m", grown.height());
    assert_eq!(grown.height(), grown.bounds.max.y);
}

/// A limb's foot follows its bearer, over the plane too. The face holds it
/// down as it is drawn, so the stump stands no taller for it, cut level or
/// steeply.
#[test]
fn a_foot_held_under_the_face_does_not_raise_the_stump() {
    let (sin, cos) = 80f64.to_radians().sin_cos();
    let steep = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.5, 0.0], [sin, -cos, 0.0])]);
    for (preset, seed, age, cut, stands) in [
        (Preset::Laurelin, 42, 60.0, level(0.8), 0.8),
        (Preset::SilverBirch, 7, 40.0, steep, 1.46),
    ] {
        let mut family = preset.parameters();
        (family.age, family.skeleton.seed) = (age, seed);
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(age).unwrap();
        session.cut(&cut).unwrap();
        let mut mesh = session.drawn(age).unwrap();
        let tall = mesh.height();
        assert!((tall - stands).abs() < 0.01, "{preset:?}: {tall} m");
        let held = mesh.curve.saws.iter().find(|saw| saw.years == 0);
        let saw = *held.expect("a root held under the face");
        let foot = mesh.curve.runs[saw.run as usize].first as usize;
        mesh.curve.points[foot].centre = saw.centre + saw.plane.normal * 0.007;
        assert_eq!(mesh.height(), tall, "{preset:?}");
    }
}

/// A slanting cut ends far above its middle, and the tree with it. It goes in
/// below the lowest bough, which would else stay and stand over it.
#[test]
fn a_slanting_cut_is_as_tall_as_its_high_edge() {
    let mut session = grown(Preset::SilverBirch, 40.0);
    let (sin, cos) = 60f64.to_radians().sin_cos();
    let slant = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.5, 0.0], [sin, -cos, 0.0])]);
    session.cut(&slant).unwrap();
    let mesh = session.drawn(40.0).unwrap();
    let mut tallest = f64::MIN;
    let ended = mesh.curve.saws.iter().filter(|saw| saw.years > 0);
    for saw in ended.clone() {
        let top = mesh.curve.cut_top(saw);
        tallest = tallest.max(top);
        let Some(mut maker) = mesh.curve.cut_shape(saw).unwrap().maker(0) else {
            continue;
        };
        let face = maker.advance(&mut usize::MAX.clone()).unwrap();
        let high = face.vertices.iter().map(|v| f64::from(v.position[1]));
        let high = high.fold(f64::MIN, f64::max);
        // The tool bites a little into the thin high edge.
        assert!((top - high).abs() < 0.02, "{top} m of {high}");
    }
    let stem = ended.max_by(|a, b| a.radius.total_cmp(&b.radius)).unwrap();
    assert!(mesh.curve.cut_top(stem) > stem.centre.y + 1.5 * stem.radius);
    assert!(
        (mesh.height() - tallest).abs() < 1e-9,
        "{} m of {tallest}, box {}",
        mesh.height(),
        mesh.bounds.max.y
    );
}

/// The steepest cut the Studio makes lies flatter to the trunk than a face can,
/// and its high edge still tells how tall the stump is.
#[test]
fn a_steep_cut_through_the_trunk_counts_its_high_edge() {
    let mut session = grown(Preset::SilverBirch, 40.0);
    let (sin, cos) = 80f64.to_radians().sin_cos();
    let steep = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.5, 0.0], [sin, -cos, 0.0])]);
    session.cut(&steep).unwrap();
    let mesh = session.drawn(40.0).unwrap();
    let saws = mesh.curve.saws.iter();
    let trunk = saws.filter(|saw| mesh.curve.runs[saw.run as usize].trunk);
    let stem = trunk.max_by(|a, b| a.radius.total_cmp(&b.radius)).unwrap();
    let mut maker = mesh.curve.cut_shape(stem).unwrap().maker(0).unwrap();
    let face = maker.advance(&mut usize::MAX.clone()).unwrap();
    let high = face.vertices.iter().map(|v| f64::from(v.position[1]));
    let high = high.fold(f64::MIN, f64::max);
    assert!(high > stem.centre.y + 2.0 * stem.radius);
    let top = mesh.curve.cut_top(stem);
    let told = [mesh.height(), top];
    let right = told.iter().all(|tall| (tall - high).abs() < 0.05);
    assert!(right, "{told:?} m of {high}");
}

/// A saw tears no spikes out of a stem as thin as a thumb.
#[test]
fn a_thin_stem_tears_short() {
    let mut session = grown(Preset::SilverBirch, 6.0);
    session.cut(&level(1.0)).unwrap();
    let curve = session.drawn(6.0).unwrap().curve;
    let stem = curve.saws[0];
    assert!(stem.radius < 0.03, "{} m is no thin stem", stem.radius);
    let mut maker = curve.cut_shape(&stem).unwrap().maker(0).unwrap();
    let mesh = maker.advance(&mut usize::MAX.clone()).unwrap();
    let high = mesh.vertices.iter().map(|v| f64::from(v.position[1]) - 1.0);
    let high = high.fold(0.0, f64::max);
    assert!(
        high < 0.4 * stem.radius,
        "{high} m on a stem of {} m",
        stem.radius
    );
}
