//! Which rows a measure may move. The rest say what kind of tree it is, and
//! are set by the start and by hand.
use std::sync::LazyLock;

use telperion_core::{catalogue::Entry, Family};

use super::aims::read;
use super::numbers::NEEDLE;
use super::sweep::{Known, Row, Sweep};
use crate::rows::{self, Change};

/// The most a first step from zero changes the trunk or the number of leaves
/// of a tree that stays of its kind.
const KIND: f64 = 1.6;

/// Whether the row stands at a zero that says the tree lacks what it moves, as
/// a rosette or a leaf's lobes. Whether it has one is said by hand; opened by
/// a measure, it makes another kind of tree, often with hundreds of times the
/// leaves. A growth row whose first step leaves the tree of its kind is no
/// such row: its zero is only little. But a chance of a second leader or stem
/// is one, though no reading shows it: a few years in a tree's life decide it,
/// so most seeds stay as they were and one stands with half a trunk beside it.
pub fn absent(row: &Row, family: &Family, known: &Known) -> bool {
    let path = row.entry.path();
    let zero = row.entry.get(family).number() == Some(0.0);
    if row.entry.info().bounds.low != 0.0 || !zero {
        return false;
    }
    let turned = |(_, sweep): &(f64, &Sweep)| {
        let ends = sweep.effects.get(path).into_iter().flatten().flatten();
        let mut all = ends.flat_map(|(_, metrics)| {
            ["trunk_m", "pre_cull_instances"].map(|name| {
                let by = read(metrics, name)? / read(&sweep.base, name)?.max(1e-9);
                Some(by.max(1e-9).ln().abs() > KIND.ln())
            })
        });
        all.any(|turned| turned == Some(true))
    };
    let leads = path == *FORKS || path == *STEMS;
    !path.starts_with("/traits/form/") || leads || known.iter().any(turned)
}

/// The chance that a leader ends in two, and that the foot sends up stems.
static FORKS: LazyLock<&str> = LazyLock::new(|| row_of(|f| f.traits.form.sympodial_abort += 0.1));
static STEMS: LazyLock<&str> = LazyLock::new(|| row_of(|f| f.traits.form.basitony += 0.1));

/// A blade's length; its width goes with it, or a blade of the length asked for
/// would be made a thread, and a crown of threads holds a billion of them.
pub static LENGTH: LazyLock<&str> = LazyLock::new(|| row_of(|f| f.element.length *= 2.0));
pub static WIDTH: LazyLock<&str> = LazyLock::new(|| row_of(|f| f.element.width *= 2.0));

/// What the catalogue calls today the row that `moved` moves, so a new name is
/// met without a change here; empty where no row is that field's any more.
pub fn row_of(moved: fn(&mut Family)) -> &'static str {
    let was = Family::default();
    let mut is = was.clone();
    moved(&mut is);
    let differs = |e: &Entry| e.get(&was).number() != e.get(&is).number();
    rows::live().find(differs).map_or("", Entry::path)
}

/// Whether a measure may move the row: growth and form, the length of a blade
/// that is a whole leaf, and the fronds of a palm, for they are its crown. A leaf's shape, bark, twigs
/// and roots are seen, not measured.
pub fn measured(path: &str, family: &Family) -> bool {
    let fronds = family.canopy.rosette_fronds > 0.0;
    let alone = family.canopy.leaflet_count <= 1.0;
    path.starts_with("/traits/form/")
        || (path == *LENGTH && (alone || fronds))
        || (fronds && path.starts_with("/canopy/"))
}

/// Whether a target's leaf length is a blade's: a frond's is the whole frond's.
pub fn bladed(family: &Family) -> bool {
    family.canopy.rosette_fronds <= 0.0
}

/// `family` with its blades scaled by `by`.
pub fn sized(family: &Family, by: f64) -> Option<Family> {
    let row = rows::live().find(|e| e.path() == *LENGTH)?;
    let b = row.info().bounds;
    let change = Change {
        path: LENGTH.to_string(),
        kind: row.get(family).kind(),
        value: Some((row.get(family).number()? * by).clamp(b.low, b.high)),
    };
    rows::lay(family, &whole_blades(vec![change], family)).ok()
}

/// Whether the row says how twigs carry the leaves, or how long one leafy shoot
/// is and how much leaf it bears. That is the crown's texture: a photograph
/// shows it and hardly any measure does. Leaves spread metres from their wood to
/// close a crown are a haze, and a cypress's fans drawn out for it are strings.
pub fn texture(path: &str) -> bool {
    path.starts_with("/traits/form/twig") || [*SHOOT, *LEAFED].contains(&path)
}

/// Whether the row stays where a start's twigs are kept: its texture, and the
/// shoot its twigs are a share of.
pub fn twigs(path: &str) -> bool {
    texture(path) || path == *YEARS
}

/// The longest shoot of one year, which a twig's reach is a share of.
static YEARS: LazyLock<&str> = LazyLock::new(|| row_of(|f| f.traits.form.shoot_max_m *= 2.0));
/// One leafy shoot's length, and the leaf on it.
static SHOOT: LazyLock<&str> = LazyLock::new(|| row_of(|f| f.traits.form.fine_shoot_len_m *= 2.0));
static LEAFED: LazyLock<&str> =
    LazyLock::new(|| row_of(|f| f.traits.form.fine_shoot_leaf_m2 *= 2.0));

/// `changes`, and the blade's width in proportion where they change its length.
/// A needle shortened to a scale keeps its width, up to half its length.
pub fn whole_blades(mut changes: Vec<Change>, family: &Family) -> Vec<Change> {
    let of = |path: &str| rows::live().find(|e| e.path() == path);
    let to = changes
        .iter()
        .find(|c| c.path == *LENGTH)
        .and_then(|c| c.value);
    let rows = of(*LENGTH).zip(of(*WIDTH));
    if let Some((to, (length, width))) = to.zip(rows) {
        let was = |e: &Entry| e.get(family).number();
        if let Some((l, w)) = was(&length).filter(|l| *l > 0.0).zip(was(&width)) {
            let b = width.info().bounds;
            let needle = family.element.section_roundness >= NEEDLE;
            let least = if needle { w.min(to / 2.0) } else { 0.0 };
            changes.push(Change {
                path: WIDTH.to_string(),
                kind: width.get(family).kind(),
                value: Some((w * to / l).max(least).clamp(b.low, b.high)),
            });
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use telperion_core::{catalogue::Kind, params};

    use super::super::sweep::rows_of;
    use super::*;
    use crate::measure::Flat;

    #[test]
    fn a_row_is_found_by_the_field_it_moves() {
        assert_eq!((*LENGTH, *WIDTH), ("/element/length", "/element/width"));
    }

    #[test]
    fn the_leafy_shoot_is_texture_and_the_limbs_are_not() {
        assert_eq!(*SHOOT, "/traits/form/fineShootLenM");
        assert_eq!(*LEAFED, "/traits/form/fineShootLeafM2");
        assert!(texture(*SHOOT) && texture(*LEAFED) && texture("/traits/form/twigReachM"));
        assert!(!texture("/traits/form/branchReadiness") && !texture(*YEARS));
        assert!(twigs(*YEARS) && twigs(*SHOOT) && !twigs("/traits/form/branchReadiness"));
    }

    #[test]
    fn a_needle_is_never_made_a_thread_and_a_leaf_keeps_its_proportion() {
        let mut tree = params::by_identity("oregon-white-oak").unwrap();
        let width = |tree: &Family, to: f64| {
            let length = Change {
                path: LENGTH.to_string(),
                kind: Kind::Real,
                value: Some(to),
            };
            whole_blades(vec![length], tree)[1].value.unwrap()
        };
        // A slender leaf shortened in one round and lengthened in the next.
        (tree.element.length, tree.element.width) = (0.11, 0.025);
        tree.element.width = width(&tree, 0.06);
        tree.element.length = 0.06;
        assert!((width(&tree, 0.11) - 0.025).abs() < 1e-6);

        (tree.element.length, tree.element.width) = (0.02, 0.002);
        tree.element.section_roundness = 1.0;
        assert!((width(&tree, 0.2) - 0.02).abs() < 1e-6);
        assert!((width(&tree, 0.005) - 0.002).abs() < 1e-6);
        assert!((width(&tree, 0.002) - 0.001).abs() < 1e-6);
    }

    #[test]
    fn a_palm_is_shaped_by_its_fronds() {
        let mut tree = params::by_identity("oregon-white-oak").unwrap();
        assert!(!measured("/canopy/size", &tree) && !measured("/material/ridgeScale", &tree));
        assert!(measured(*LENGTH, &tree));
        tree.canopy.leaflet_count = 9.0;
        assert!(!measured(*LENGTH, &tree));
        tree.canopy.rosette_fronds = 20.0;
        assert!(measured("/canopy/size", &tree) && !measured("/element/tipSharpness", &tree));
    }

    #[test]
    fn a_row_at_zero_moves_unless_its_first_step_makes_another_kind_of_tree() {
        let tree = params::by_identity("oregon-white-oak").unwrap();
        let mut family = tree.clone();
        family.traits.form.neighbour_closeness = 0.0;
        let rows = rows_of(&[tree, family.clone()]);
        let row = |path: &str| rows.iter().find(|r| r.entry.path() == path).unwrap();
        let measured = |leaves: f64| {
            let all = [("dbh_m", 0.5), ("pre_cull_instances", leaves)];
            Flat::from(all.map(|(name, v)| (name.to_string(), Some(v))))
        };
        let [near, rosette] = [
            "/traits/form/neighbourCloseness",
            "/traits/form/rosetteLeafCap",
        ];
        let opened = |leaves| [None, Some((0.15, measured(leaves)))];
        let sweep = Sweep {
            base: measured(1e4),
            heavy: false,
            effects: [(near, 1.1e4), (rosette, 4e6)]
                .map(|(path, leaves)| (path.to_string(), opened(leaves)))
                .into(),
        };
        let known = [(1.0, &sweep)];
        assert!(!absent(row(near), &family, &known));
        assert!(absent(row(rosette), &family, &known));
        assert!(absent(row("/element/palmate"), &family, &known));

        // A second leader comes by chance: these readings show none.
        for lead in ["/traits/form/sympodialAbort", "/traits/form/basitony"] {
            let mut one = family.clone();
            one.traits.form.sympodial_abort = 0.0;
            one.traits.form.basitony = 0.0;
            assert!(absent(row(lead), &one, &known), "{lead}");
            one.traits.form.sympodial_abort = 0.1;
            one.traits.form.basitony = 0.1;
            assert!(!absent(row(lead), &one, &known), "{lead}");
        }
    }
}
