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

/// FNV-1a, the pattern the identity pins already hash with.
fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(14695981039346656037, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(1099511628211)
    })
}

/// What each level but the sparse one draws: its deviation, then every
/// corner's position and blade coordinates. With `whole`, every store as it
/// stands too, so not even an index may move.
fn drawn(e: &Element, whole: bool) -> u64 {
    let point = |i: usize| {
        let p = e.positions[i];
        let place = [p.x, p.y, p.z].into_iter().flat_map(f64::to_le_bytes);
        let coords = e.coords.get(2 * i..2 * i + 2).unwrap_or_default();
        place.chain(coords.iter().flat_map(|c| c.to_le_bytes()))
    };
    let kept = (0..e.levels.len()).filter(|l| Some(*l) != sparse(e));
    let levels = kept.flat_map(|l| {
        let deviation = e.levels[l].deviation.to_le_bytes();
        deviation.into_iter().chain(corners(e, l).flat_map(point))
    });
    let stores = whole.then(|| {
        let ranges = e.levels.iter().map(|l| &l.indices);
        let ranges = ranges.flat_map(|r| [r.start, r.end]);
        let indices = e.indices.iter().chain(&e.level_indices).copied();
        let words = indices.chain(ranges).flat_map(u32::to_le_bytes);
        (0..e.positions.len()).flat_map(point).chain(words)
    });
    fnv(levels.chain(stores.into_iter().flatten()))
}

/// Recorded before the sparse level, on `a61969447`: the other levels of the
/// two shoots that gain it, and the whole element of every broadleaf, of two
/// shoots refused it and of four flat blades drawn as shoots, are the bytes
/// they were. A change meant to move a leaf records its row again: the two
/// pines' are of the needle that stays open at two columns, and the five of
/// two-leaf shoots are of both leaves at full size. The half-round
/// spruce, sparse level and all, was recorded on the commit before that one.
/// Every shoot was recorded again when the pose rows came to bend a shoot of
/// needles and a broad shoot became one leaf placed several times, and the three
/// spruces' again when the accepted rows gave a shoot less leaf. The fuller
/// spruce of 27 Dec 2026 has a shorter shoot: its row and the six shoots made
/// of it here were recorded again.
const BEFORE: [(&str, u64); 19] = [
    ("ordinary", 0xd8f8_abb9_7fcd_defe),
    ("oregon-white-oak", 0xbbed_a792_6b32_cdc4),
    ("norway-spruce", 0x191e_4211_3977_b537),
    ("scots-pine", 0x9d6fdc3ebfa41ce3),
    ("japanese-maple", 0x9dee_f0d3_eb18_fa6b),
    ("european-beech", 0x79fe_1cfc_6312_7ce6),
    ("silver-birch", 0x083a_3111_e2d0_1103),
    ("weeping-willow", 0xc6fd_375d_e87a_a88f),
    ("date-palm", 0x95fd_eb82_4348_fec0),
    ("yoshino-cherry", 0x0e0e_cb22_a385_285e),
    ("telperion", 0x2b36_7231_63be_7a76),
    ("laurelin", 0x8f6c_551e_9624_1229),
    ("spruce of pressed scales", 0x205a_ba0f_2a1d_d269),
    ("pine flattened to a comb", 0xd4f1df6f982d4cca),
    ("half-round spruce of four columns", 0x7b55_56b9_297a_6b4d),
    ("card", 0xa238_2235_3d9b_f2e0),
    ("compound card", 0x2180_f712_2c22_2699),
    ("blade", 0x2e65_2e7c_96c8_4292),
    ("compound leaf", 0x4088_9379_8dd0_c40d),
];

#[test]
fn the_sparse_level_moves_nothing_else_a_tree_draws() {
    let refused = [
        (
            "spruce of pressed scales",
            shaped(Preset::NorwaySpruce, 1.0, 0.0),
        ),
        (
            "pine flattened to a comb",
            shaped(Preset::ScotsPine, 0.0, 1.0),
        ),
        ("half-round spruce of four columns", half_round()),
        ("card", broad(true, 1.0)),
        ("compound card", broad(true, 7.0)),
        ("blade", broad(false, 1.0)),
        ("compound leaf", broad(false, 7.0)),
    ];
    let gains = |id| ["norway-spruce", "scots-pine"].contains(&id);
    let now: Vec<_> = shipped()
        .chain(refused)
        .map(|(id, e)| (id, drawn(&e, !gains(id))))
        .collect();
    assert_eq!(now, BEFORE);
}
