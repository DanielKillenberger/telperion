//! A stump is what stood below the cut: it ends where the saw went, and its
//! foot and its coat stay those of the tree that stood on it.
use crate::math::Vec3;
use crate::mesh::GrowthSession;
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
