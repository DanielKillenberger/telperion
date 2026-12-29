//! Which part of a plant a row belongs to, read from the catalogue's own
//! words, so a tree may start with the habit of one known tree, the bark of
//! another and the leaves of a third.
use telperion_core::{catalogue::Entry, Family};

use crate::reply::Stop;
use crate::rows::{self, Change};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Bark,
    Leaves,
    /// Flowers and fruit, with their stalks.
    Flowers,
}

const BARK: [&str; 14] = [
    "bark",
    "furrow",
    "fissure",
    "plate",
    "ridge",
    "crest",
    "lichen",
    "moss",
    "lenticel",
    "peel",
    "exfoliat",
    "periderm",
    "weathering",
    "mature",
];
const LEAVES: [&str; 9] = [
    "leaf",
    "blade",
    "vein",
    "cuticle",
    "margin",
    "transmission",
    "leaves",
    "brightness",
    "hue",
];
const FLOWERS: [&str; 5] = ["bloom", "fruit", "stalk", "cup", "eye"];
/// The rows beside the flowers' that tell a leaf's year: when it comes out, when
/// and how fast it turns, and how red.
const YEAR: [&str; 3] = ["budburst", "senescence", "anthocyanin"];
/// The rows that say which day is shown: no part's own.
const SHOWN: [&str; 2] = ["displayphase", "seasonadvance"];
/// The rows in the canopy's group that shape one leaf as it is seen: those of a
/// compound one, and the small leaves at the foot of a plain one.
const COMPOUND: [&str; 4] = ["leaflet", "rachis", "pinna", "axillaryflush"];

/// A leaf's own economy, among the wood's rows: how long it lives, what it weighs
/// dry and wet, and what it breathes. They belong together, for a leaf of one
/// summer at an evergreen's price pays for itself nowhere, and one that lives two
/// years turns no colour in autumn.
const ECONOMY: [&str; 4] = ["leafyears", "lmac", "leafwetkgm2", "leafdarkresprate"];

/// The part `entry` shapes; none where it is habit, flower or both.
pub fn of(entry: &Entry) -> Option<Part> {
    let path = entry.path().to_lowercase();
    let (_, name) = path.rsplit_once('/')?;
    let has = |text: &str, words: &[&str]| words.iter().filter(|w| text.contains(**w)).count();
    let starts = |words: &[&str]| words.iter().any(|w| name.starts_with(w));
    if path.starts_with("/bloom/") && starts(&YEAR) {
        return Some(Part::Leaves);
    }
    if path.starts_with("/bloom/") && starts(&SHOWN) {
        return None;
    }
    let flower = starts(&FLOWERS);
    if path.starts_with("/bloom/") || (path.starts_with("/material/") && flower) {
        return Some(Part::Flowers);
    }
    let priced = || path.starts_with("/traits/wood/") && ECONOMY.contains(&name);
    if path.starts_with("/element/") || priced() {
        return Some(Part::Leaves);
    }
    if path.starts_with("/canopy/") {
        return (has(name, &COMPOUND) > 0).then_some(Part::Leaves);
    }
    if !path.starts_with("/material/") {
        return None;
    }
    let meaning = entry.info().meaning.to_lowercase();
    let told = |words: &[&str]| 4 * has(name, words) + has(&meaning, words);
    match (told(&BARK), told(&LEAVES)) {
        (bark, leaves) if bark > leaves => Some(Part::Bark),
        (bark, leaves) if leaves > bark => Some(Part::Leaves),
        _ => None,
    }
}

/// `family` with every row of `part` as `other` holds it.
pub fn taken(family: &Family, other: &Family, part: Part) -> Result<Family, Stop> {
    let rows = rows::live().filter(|e| of(e) == Some(part));
    let changes: Vec<Change> = rows
        .map(|e| (e, e.get(other)))
        .filter(|(e, held)| e.get(family).number() != held.number())
        .map(|(e, held)| Change {
            path: e.path().to_string(),
            kind: held.kind(),
            value: held.number(),
        })
        .collect();
    Ok(rows::lay(family, &changes)?)
}

/// `family` with its bark's lengths `by` times as long: ridges keep their number
/// round a thinner trunk. The bark of a great tree lies flat on a thin one,
/// because wood no thicker than a ridge shows none.
pub fn girthed(family: &Family, by: f64) -> Result<Family, Stop> {
    let rows = rows::live().filter(|e| of(e) == Some(Part::Bark) && e.info().unit == "m");
    let changes: Vec<Change> = rows
        .filter_map(|e| {
            let to = e.get(family).number()? * by;
            Some(Change {
                path: e.path().to_string(),
                kind: e.get(family).kind(),
                value: Some(to.clamp(e.info().bounds.low, e.info().bounds.high)),
            })
        })
        .collect();
    Ok(rows::lay(family, &changes)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{catalogue::entry, params};

    #[test]
    fn a_leaf_brings_its_own_economy_to_another_trees_timber() {
        let [palm, maple] =
            ["date-palm", "japanese-maple"].map(|id| params::by_identity(id).unwrap());
        let [timber, leaf] = [palm.traits.wood, maple.traits.wood];
        let mut wood = timber;
        (wood.leaf_years, wood.lma_c) = (leaf.leaf_years, leaf.lma_c);
        wood.leaf_wet_kg_m2 = leaf.leaf_wet_kg_m2;
        wood.leaf_dark_resp_rate = leaf.leaf_dark_resp_rate;
        assert!(timber.leaf_years >= 2. && leaf.leaf_years == 1.);
        assert!(timber.lma_c != leaf.lma_c);
        let both = taken(&palm, &maple, Part::Leaves).unwrap();
        assert_eq!(format!("{:?}", both.traits.wood), format!("{wood:?}"));
    }

    #[test]
    fn a_row_falls_to_its_part_by_its_own_words() {
        let part = |path: &str| of(&entry(path).unwrap());
        for bark in [
            "barkRed",
            "plateScale",
            "lenticelDensity",
            "matureRadius",
            "peelCurl",
        ] {
            assert_eq!(
                part(&format!("/material/{bark}")),
                Some(Part::Bark),
                "{bark}"
            );
        }
        for leaf in [
            "leafFrontRed",
            "veinContrast",
            "cuticleGloss",
            "bladeMottleScale",
        ] {
            assert_eq!(
                part(&format!("/material/{leaf}")),
                Some(Part::Leaves),
                "{leaf}"
            );
        }
        assert_eq!(part("/element/width"), Some(Part::Leaves));
        assert_eq!(part("/canopy/leafletCount"), Some(Part::Leaves));
        assert_eq!(part("/canopy/axillaryFlush"), Some(Part::Leaves));
        for flower in [
            "/material/bloomFrontRed",
            "/material/cupRed",
            "/bloom/rachis",
        ] {
            assert_eq!(part(flower), Some(Part::Flowers), "{flower}");
        }
        for none in ["/canopy/spacing", "/traits/form/twigReachM"] {
            assert_eq!(part(none), None, "{none}");
        }
    }

    #[test]
    fn a_leaf_brings_its_year_and_a_flower_does_not() {
        let mut maple = params::by_identity("japanese-maple").unwrap();
        maple.bloom.budburst = 0.2;
        maple.bloom.senescence = 0.7;
        maple.bloom.senescence_duration = 0.1;
        maple.bloom.anthocyanin = 0.9;
        maple.bloom.season_advance = 0.4;
        maple.bloom.display_phase = 0.8;
        let beech = params::by_identity("european-beech").unwrap();
        let year = |f: &Family| {
            let b = &f.bloom;
            [
                b.budburst,
                b.senescence,
                b.senescence_duration,
                b.anthocyanin,
            ]
        };
        let day = |f: &Family| [f.bloom.season_advance, f.bloom.display_phase];
        let leaves = taken(&beech, &maple, Part::Leaves).unwrap();
        assert_eq!(year(&leaves), year(&maple));
        let flowers = taken(&beech, &maple, Part::Flowers).unwrap();
        assert_eq!(year(&flowers), year(&beech));
        assert_eq!(flowers.bloom.petals, maple.bloom.petals);
        for made in [leaves, flowers] {
            assert_eq!(day(&made), day(&beech));
        }
    }

    #[test]
    fn a_part_is_taken_whole_and_nothing_else() {
        let [beech, pine] =
            ["european-beech", "scots-pine"].map(|id| params::by_identity(id).unwrap());
        let taken = taken(&beech, &pine, Part::Bark).unwrap();
        for e in rows::live() {
            let from = if of(&e) == Some(Part::Bark) {
                &pine
            } else {
                &beech
            };
            assert_eq!(e.get(&taken).number(), e.get(from).number(), "{}", e.path());
        }
    }
    #[test]
    fn a_bark_keeps_its_ridges_in_number_on_a_thinner_trunk() {
        let oak = params::by_identity("oregon-white-oak").unwrap();
        let thin = girthed(&oak, 0.1).unwrap();
        let (was, is) = (&oak.material, &thin.material);
        assert!((is.ridge_scale - 0.1 * was.ridge_scale).abs() < 1e-12);
        assert_eq!(is.furrow_strength, was.furrow_strength);
        assert_eq!(is.vein_scale, was.vein_scale);
        assert_eq!(thin.element.length, oak.element.length);
    }
}
