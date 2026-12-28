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
/// A compound leaf's own rows in the canopy's group.
const COMPOUND: [&str; 3] = ["leaflet", "rachis", "pinna"];

/// The part `entry` shapes; none where it is habit, flower or both.
pub fn of(entry: &Entry) -> Option<Part> {
    let path = entry.path().to_lowercase();
    let (_, name) = path.rsplit_once('/')?;
    let has = |text: &str, words: &[&str]| words.iter().filter(|w| text.contains(**w)).count();
    let flower = FLOWERS.iter().any(|w| name.starts_with(w));
    if path.starts_with("/bloom/") || (path.starts_with("/material/") && flower) {
        return Some(Part::Flowers);
    }
    if path.starts_with("/element/") {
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
