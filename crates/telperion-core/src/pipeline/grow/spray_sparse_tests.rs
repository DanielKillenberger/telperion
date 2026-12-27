//! The sparse level of a conifer shoot, between its needle clusters and its
//! far card: every shipped shoot that gets one keeps the bands the levels
//! beside it are held to, and nothing else a tree draws has moved.

use super::spray::{build_composite_spray, element_optical_area, SHOOTLET_TARGET_AREA};
use super::spray_lod::closed_over_open;
use super::spray_lod_tests::{
    conifer_element, fine_aabb, grown, level_optical_area, projected_silhouette_and_twig_cover,
    VIEWS,
};
use crate::pipeline::foliage::CanopyParams;
use crate::pipeline::foliage::{build_element, Element};
use crate::presets::{Preset, CATALOGUE};

const CARD: usize = 6;
const MOST: usize = 64;

fn triangles(e: &Element, level: usize) -> usize {
    e.levels[level].indices.len() / 3
}

fn corners(e: &Element, level: usize) -> impl Iterator<Item = usize> + '_ {
    let drawn = &e.levels[level].indices;
    e.level_indices[drawn.start as usize..drawn.end as usize]
        .iter()
        .map(|&i| i as usize)
}

/// Whether `e` is a composite shoot: its coarsest level is the far card.
fn shoot(e: &Element) -> bool {
    e.levels.len() >= 4 && triangles(e, 0) == CARD
}

/// The level after a shoot's card, where it is small enough to be the sparse
/// one.
fn sparse(e: &Element) -> Option<usize> {
    (shoot(e) && triangles(e, 1) <= MOST).then_some(1)
}

/// The share of the fine needles' area `level` keeps. Its spikes are closed,
/// so an open needle is measured as if it were.
fn kept_area(e: &Element, level: usize) -> f64 {
    let fine = level_optical_area(e, e.levels.len() - 1) * closed_over_open(e);
    level_optical_area(e, level) / fine
}

fn shipped() -> impl Iterator<Item = (&'static str, Element)> {
    CATALOGUE
        .iter()
        .map(|&(_, id, ..)| (id, conifer_element(Preset::from_id(id).unwrap())))
}

#[test]
fn every_shipped_conifer_gains_a_level_that_keeps_its_area_and_outline() {
    let mut gained = Vec::new();
    for (id, e) in shipped().filter(|(_, e)| shoot(e)) {
        let level = sparse(&e).unwrap_or_else(|| {
            let sizes: Vec<_> = (0..e.levels.len()).map(|l| triangles(&e, l)).collect();
            panic!("{id}: no level between the card and the clusters, {sizes:?} triangles")
        });
        gained.push(id);
        let count = triangles(&e, level);
        assert!((36..=MOST).contains(&count), "{id}: {count} triangles");
        let steps: Vec<_> = e.levels.iter().map(|l| l.deviation).collect();
        assert!(
            steps.windows(2).all(|w| w[0] > w[1]),
            "{id}: deviations {steps:?} do not fall"
        );
        let (lo, hi) = fine_aabb(&e);
        for p in corners(&e, level).map(|i| e.positions[i]) {
            let inside = p.x >= lo.x && p.y >= lo.y && p.z >= lo.z;
            let inside = inside && p.x <= hi.x && p.y <= hi.y && p.z <= hi.z;
            assert!(inside, "{id}: {p:?} is outside the shoot's own box");
        }
        let fine = e.levels.len() - 1;
        let area = kept_area(&e, level);
        println!("{id}: {count} triangles, area {area:.3}");
        assert!((0.85..=1.25).contains(&area), "{id}: area {area:.3}");
        for (view, axis) in VIEWS {
            let [card, own, whole] =
                [0, level, fine].map(|l| projected_silhouette_and_twig_cover(&e, l, axis, 0.0015));
            let (outline, step) = (own.0 / whole.0, card.0 / own.0);
            println!(
                "  {view}: outline {outline:.3}, card over it {step:.3}, twig {:.3} of {:.3}",
                own.1, whole.1
            );
            assert!(
                (0.80..=1.25).contains(&outline),
                "{id} {view}: outline {outline:.3}"
            );
            assert!(
                (0.80..=1.35).contains(&step),
                "{id} {view}: the card is {step:.3} of it"
            );
            assert!(
                own.1 >= 0.9 * whole.1,
                "{id} {view}: bare twig {:.3}",
                own.1
            );
        }
    }
    assert_eq!(gained, ["norway-spruce", "scots-pine"]);
}

/// The clusters of a shoot too short for many needles are small already, and
/// their shoot keeps its four levels.
#[test]
fn a_shoot_whose_clusters_are_small_gains_no_level() {
    let f = Preset::NorwaySpruce.parameters();
    let base = build_element(f.element).unwrap();
    let area = element_optical_area(&base);
    let mut met = [false; 2];
    for reach in [1.0, 0.3, 0.2, 0.15, 0.1, 0.05] {
        let mut traits = f.traits.to_traits();
        traits.twig_reach_m *= reach;
        let target = SHOOTLET_TARGET_AREA;
        let built = build_composite_spray(
            base.clone(),
            target,
            &traits,
            &f.element,
            &CanopyParams::default(),
            Some(area),
        );
        let e = built.unwrap().0;
        let clusters = triangles(&e, e.levels.len() - 3);
        println!(
            "reach {reach}: {} levels, clusters {clusters}",
            e.levels.len()
        );
        assert_eq!(
            e.levels.len(),
            if clusters > MOST { 5 } else { 4 },
            "reach {reach}: clusters of {clusters} triangles"
        );
        met[usize::from(clusters > MOST)] = true;
    }
    assert_eq!(met, [true; 2], "the walk met one side only");
}

/// A shoot of `preset`'s needles, its leaves pressed to the twig and its
/// spray flattened by the two shares.
fn shaped(preset: Preset, appress: f64, flatten: f64) -> Element {
    let mut f = preset.parameters();
    (f.element.scale_appress, f.canopy.spray_flatten) = (appress, flatten);
    grown(f)
}

/// The spruce's shoot with its four-columned needle rolled half way to closed.
fn half_round() -> Element {
    let mut f = Preset::NorwaySpruce.parameters();
    f.element.section_roundness = 0.75;
    grown(f)
}

/// Pressed and flattened shoots gain the level only where spikes keep their
/// surface; where they cannot, the ladder is the four levels it was.
#[test]
fn a_shoot_spikes_cannot_stand_for_gains_no_level() {
    let mut met = [false; 2];
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        for step in 0..25 {
            let (appress, flatten) = (f64::from(step / 5) / 4.0, f64::from(step % 5) / 4.0);
            let e = shaped(preset, appress, flatten);
            let case = format!("{preset:?} pressed {appress} flattened {flatten}");
            let level = sparse(&e);
            met[usize::from(level.is_some())] = true;
            assert_eq!(e.levels.len(), 4 + usize::from(level.is_some()), "{case}");
            if let Some(level) = level {
                let area = kept_area(&e, level);
                assert!((0.75..=1.34).contains(&area), "{case}: area {area:.3}");
            }
        }
    }
    assert_eq!(met, [true; 2], "the walk met one side only");
}

/// The spruce's shoot with a flat blade of 20 by 4 mm in place of its needle:
/// a card, or a leaf of `leaflets` such blades on a rachis of 35 mm.
fn broad(card: bool, leaflets: f64) -> Element {
    let mut f = Preset::NorwaySpruce.parameters();
    (f.element.section_roundness, f.element.card) = (0.0, card);
    (f.element.length, f.element.width) = (0.020, 0.004);
    f.element.connector_length = 0.010;
    (f.canopy.leaflet_count, f.canopy.rachis_length) = (leaflets, 0.035);
    grown(f)
}

/// The level stands for needles. A flat blade keeps its levels however its
/// leaf is put together, and a needle gains one however short its peg.
#[test]
fn needles_gain_the_level_and_flat_blades_do_not() {
    let mut short = Preset::ScotsPine.parameters();
    short.element.connector_length = 0.0008;
    let cases = [
        ("pine on a short peg", grown(short), true),
        ("card", broad(true, 1.0), false),
        ("compound card", broad(true, 7.0), false),
        ("blade", broad(false, 1.0), false),
        ("compound leaf", broad(false, 7.0), false),
    ];
    let wrong: Vec<_> = cases
        .iter()
        .filter(|(_, e, gains)| sparse(e).is_some() != *gains || triangles(e, 0) != CARD)
        .map(|(case, e, _)| {
            let sizes: Vec<_> = (0..e.levels.len()).map(|l| triangles(e, l)).collect();
            format!("{case}: {sizes:?}")
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}
