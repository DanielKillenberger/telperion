//! The rings on a cut face against the years the wood under it lived through,
//! on every shipped preset. The sections are followed from outside, year by
//! year, so nothing here reads the record it checks.
use super::convert::{tree_from_parts, SeasonPose};
use super::environment_tests::{above, height};
use super::rings::{radius, Taper};
use super::{GrowthSession, ModelConstants};
use crate::pipeline::GrowInput;
use crate::presets::{Family, Preset};
use crate::tree::{CutFace, Tree};
use std::collections::HashMap;

const AGE: u32 = 24;

struct Watched {
    family: Family,
    session: GrowthSession,
    /// Each segment's radius at the end of every year it lived through.
    radii: HashMap<u64, Vec<f64>>,
}

impl Watched {
    fn grown(preset: Preset, age: u32) -> Self {
        let mut family = preset.parameters();
        family.skeleton.seed = 7;
        let traits = family.traits.to_traits();
        let session = GrowthSession::begin(traits, ModelConstants::default(), 7);
        let mut watched = Self {
            family,
            session,
            radii: HashMap::new(),
        };
        watched.grow_to(age);
        watched
    }

    fn grow_to(&mut self, age: u32) {
        for year in self.session.committed() + 1..=age {
            self.session.grow_to(year);
            for s in &self.session.arena().segs {
                self.radii.entry(s.key).or_default().push(radius(s.section));
            }
        }
    }

    fn drawn(&self) -> Tree {
        let s = &self.session;
        let input = GrowInput::of(&self.family).unwrap();
        let (pose, season) = (s.try_sag().unwrap(), SeasonPose::summer());
        tree_from_parts(
            s.arena(),
            s.last_light(),
            &pose,
            s.committed(),
            s.traits(),
            &input,
            season,
        )
        .unwrap()
    }

    /// Each standing face with the radii its own segment had.
    fn faces(&self) -> Vec<(CutFace, &Vec<f64>)> {
        let arena = self.session.arena();
        let tip: Vec<u32> = (0..arena.segs.len() as u32).collect();
        let of = |face: CutFace| {
            let radii = &self.radii[&arena.segs[face.at as usize].key];
            (face, radii)
        };
        super::rings::faces(arena, &tip)
            .into_iter()
            .map(of)
            .collect()
    }
}

/// R2: as many rings as years lived, each as wide as the year's gain to the
/// rounding of its byte, and the outermost at the limb's own radius.
#[test]
fn a_face_shows_a_ring_for_every_year_its_limb_lived() {
    for &(_, id, ..) in crate::presets::CATALOGUE {
        let preset = Preset::from_id(id).unwrap();
        let mut tree = Watched::grown(preset, AGE);
        let cut = above(0.4 * height(&tree.session));
        tree.session.cut(&cut, &tree.family.canopy).unwrap();
        let faces = tree.faces();
        assert!(!faces.is_empty(), "{preset:?}: nothing was cut");
        let mut stem = 0;
        for (face, radii) in &faces {
            assert_eq!(face.rings.len(), radii.len(), "{preset:?}");
            assert_eq!(face.sawn, radii.len(), "{preset:?}");
            stem = stem.max(face.sawn);
            let last = *radii.last().unwrap();
            let mut inner = (0.0, 0.0);
            for (&drawn, &grown) in face.rings.iter().zip(*radii) {
                let drawn = f64::from(drawn);
                let (kept, gained) = (drawn - inner.0, grown - inner.1);
                // Two roundings: the byte's and the sum's fit to the radius.
                let slack = 0.065 * gained + 2e-5;
                assert!(
                    (kept - gained).abs() < slack,
                    "{preset:?}: {kept} for {gained}"
                );
                inner = (drawn, grown);
            }
            assert!((inner.0 - last).abs() < 1e-6, "{preset:?}: {inner:?}");
            assert!(f64::from(face.heartwood) < last, "{preset:?}");
        }
        eprintln!("{preset:?}: {} faces, up to {stem} rings", faces.len());
    }
}

/// What grows after a cut lies outside the rings the saw went through.
#[test]
fn a_later_year_adds_no_ring_to_the_face() {
    let mut tree = Watched::grown(Preset::SilverBirch, AGE);
    let cut = above(0.4 * height(&tree.session));
    tree.session.cut(&cut, &tree.family.canopy).unwrap();
    let at_cut: usize = tree
        .faces()
        .iter()
        .map(|(face, _)| face.sawn)
        .max()
        .unwrap();
    for later in 1..=6 {
        tree.grow_to(AGE + later);
        let drawn = tree.drawn();
        let faces = tree.faces();
        eprintln!(
            "{later} years on: {} faces kept, {} drawn as ends",
            faces.len(),
            drawn
                .faces
                .iter()
                .filter(|f| drawn.nodes[f.at as usize].cut)
                .count()
        );
        for (face, radii) in faces {
            assert!(face.sawn <= at_cut);
            assert_eq!(face.rings.len(), radii.len());
            assert_eq!(face.rings.len(), face.sawn + later as usize);
        }
    }
}

/// What the record costs beside the wood it is about, at each preset's own
/// age.
#[test]
#[ignore = "a measurement"]
fn what_the_rings_weigh() {
    for &(_, id, ..) in crate::presets::CATALOGUE {
        let family = Preset::from_id(id).unwrap().parameters();
        let age = family.age as u32;
        let traits = family.traits.to_traits();
        let mut session = GrowthSession::begin(traits, ModelConstants::default(), 1);
        session.grow_to(age);
        let arena = session.arena();
        let wood = std::mem::size_of_val(&arena.segs[..]);
        eprintln!(
            "{id} at {age}: {} segments, {:.1} KB of rings, {:.1} KB of segments, {:.1} %",
            arena.segs.len(),
            arena.rings.bytes() as f64 / 1e3,
            wood as f64 / 1e3,
            100.0 * arena.rings.bytes() as f64 / wood as f64,
        );
    }
}

/// The season has drawn the shoot out to 0.3 of its length and it is thin.
#[test]
fn a_shoot_cut_beyond_its_spring_tip_narrows_as_the_whole_one() {
    let (own, foot) = (0.0009225, 0.002);
    let cut = Taper {
        reach: 0.,
        lost: 0.2,
    };
    // A tip is a millimetre thick, or as thick as its foot.
    let (taper, out, _) = cut.opening(own, 0.3, 0.6);
    assert_eq!((out, taper.radius(own, foot, 0.1, 1.)), (0.5, own));
    // Of a thicker one a cut within reach takes the end alone.
    let (taper, out, lost) = cut.opening(0.004, 0.3, 0.15);
    let half = 0.004 * (1. - 0.28 / 2.);
    assert_eq!(out, 1.);
    assert!((lost - 0.28).abs() < 1e-12);
    assert!((taper.radius(0.004, foot, 0.1, 1.) - half).abs() < 1e-12);
    // One that another shoot went on from had narrowed nowhere.
    let (taper, out, _) = Taper::default().opening(0.004, 0.3, 0.2);
    assert_eq!((out, taper.radius(0.004, foot, 0.1, 1.)), (1., 0.004));
}
