//! Whether two seeds of one recipe are two trees: how differently they are
//! built, read as the solver reads any other measure.
use super::aims::{read, Aim, OUTLINE};
use crate::measure::Flat;

/// The measure's name, and the least two seeds of one species differ by; the
/// solver aims for more, since two trees of like outline still differ in limbs.
pub const APART: &str = "seeds_apart";
pub const ALIKE: f64 = 0.02;
const WANTED: f64 = 0.03;
/// Two seeds farther apart than this are hardly of one kind.
const STRANGE: f64 = 0.4;
/// A band narrower than this in both trees, a palm's bare trunk, tells nothing.
const BARE: f64 = 0.03;
/// The lean that counts as a whole difference, in degrees.
const LEANS: f64 = 45.0;

/// How differently two trees are built: the mean difference of their crown's
/// width in the heights it stands at, of their height and of their lean.
pub fn apart(a: &Flat, b: &Flat) -> f64 {
    let both = |name: &str| read(a, name).zip(read(b, name));
    let mut off: Vec<f64> = (OUTLINE.iter())
        .filter_map(|band| both(band).filter(|(x, y)| x.max(*y) > BARE))
        .map(|(x, y)| (x - y).abs())
        .collect();
    off.extend(both("height_m").map(|(x, y)| (x / y.max(1e-6)).ln().abs()));
    off.extend(both("equal_stems.lean_deg").map(|(x, y)| (x - y).abs() / LEANS));
    off.iter().sum::<f64>() / off.len().max(1) as f64
}

/// How far apart the two likest of `trees` are; none of a single one.
pub fn likest(trees: &[Flat]) -> Option<f64> {
    let pairs = (trees.iter().enumerate())
        .flat_map(|(i, a)| trees[i + 1..].iter().map(move |b| apart(a, b)));
    pairs.min_by(f64::total_cmp)
}

/// What every recipe is held to: its seeds are trees of one kind, not copies.
pub fn aim() -> Aim {
    Aim {
        name: APART.into(),
        low: WANTED,
        high: STRANGE,
        weight: 1.0,
        from: "two seeds side by side".into(),
        estimate: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_cost_and_two_palms_are_told_by_crown_height_and_lean() {
        let palm = |height: f64, lean: f64| {
            let mut tree = Flat::from(
                [("height_m", height), ("equal_stems.lean_deg", lean)]
                    .map(|(name, v)| (name.to_string(), Some(v))),
            );
            for band in 0..10 {
                let wide = if band > 7 { 0.6 } else { 0.0 };
                tree.insert(format!("crown_profile.{band}"), Some(wide));
            }
            tree
        };
        let copies = likest(&[palm(12.0, 3.0), palm(12.1, 3.0)]).unwrap();
        let told = likest(&[palm(12.0, 3.0), palm(13.5, 12.0)]).unwrap();
        assert!(copies < ALIKE && told > ALIKE, "{copies} {told}");
        let cost = |is: f64| aim().cost(Some(aim().stand(is)));
        assert!(cost(copies) > 0.5 && cost(told) < 0.01);
        assert_eq!(likest(&[palm(12.0, 3.0)]), None);
    }
}
