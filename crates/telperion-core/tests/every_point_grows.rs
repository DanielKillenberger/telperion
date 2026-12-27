//! A point of the tree space a hair from another grows as that one does: no
//! row on its way to nothing leaves a piece of wood too short for the mesh.
mod limits;
mod over_seeds;
use over_seeds::over_seeds;
use telperion_core::{
    blend::families,
    catalogue::{entries, entry, Entry, Kind, Stage},
    pipeline::{self, Request},
    presets::{by_identity, Family},
};

fn at(id: &str, seed: u32) -> Family {
    let mut family = by_identity(id).expect("a shipped preset");
    family.skeleton.seed = seed;
    family
}

/// The triangles of the tree's wood that span no area; a tree refused for
/// them, or for anything else, is as bad as can be.
fn collapsed(family: &Family) -> f64 {
    match pipeline::build(family, Request::mesh()) {
        Ok(built) => built.outputs.wood.expect("wood was asked for").dropped as f64,
        Err(refused) => {
            println!("seed {}: {refused}", family.skeleton.seed);
            f64::INFINITY
        }
    }
}

/// At three years of needles a pine's shoots stop crooking. Just under it
/// they crook by next to nothing.
#[test]
fn a_pine_whose_needles_live_a_hair_under_three_years_grows() {
    over_seeds("a pine a hair under three years", 12, 0.0, |seed| {
        let mut pine = at("scots-pine", seed);
        pine.traits.wood.leaf_years -= 1e-7 * f64::from(1 + seed % 4 * 13);
        collapsed(&pine)
    })
    .holds(12, 0.0);
}

/// A spruce of six years passes three on its way to a tree that sheds.
#[test]
fn a_spruce_walks_past_three_years_to_a_broadleaf() {
    let broadleaves = [
        "european-beech",
        "silver-birch",
        "oregon-white-oak",
        "japanese-maple",
    ];
    over_seeds("a spruce passing three years", 12, 0.0, |seed| {
        let to = at(broadleaves[seed as usize % 4], seed);
        let from = at("norway-spruce", seed);
        let years = |f: &Family| f.traits.wood.leaf_years;
        let three = (years(&from) - 3.0) / (years(&from) - years(&to));
        let near = families(&from, &to, three + 1e-7).unwrap();
        assert!((-1e-5..0.0).contains(&(years(&near) - 3.0)));
        collapsed(&near)
    })
    .holds(12, 0.0);
}

/// Where the tree's nodes stand, and the pieces of its wood that are what is
/// left of a length on its way to nothing: those under a fiftieth of a
/// millimetre long, and the triangles that span no area. A refused tree is as
/// bad as can be. A leaf base may start on the stem's own joint, which the mesh
/// knows. The triangles of a tree over 512 m are left out, where the mesh's
/// 32-bit places stand 0.06 mm apart and the finest of any wood falls between.
fn slivers(family: &Family) -> (f64, f64) {
    let wood = Request {
        wood: true,
        ..Request::default()
    };
    let built = match pipeline::build(family, wood) {
        Ok(built) => built,
        Err(refused) => {
            println!("seed {}: {refused}", family.skeleton.seed);
            return (0.0, f64::INFINITY);
        }
    };
    let tree = &built.skeleton.tree;
    let nodes = &tree.nodes;
    let short = nodes.iter().enumerate().skip(1).filter(|(i, node)| {
        let from = node.parent.unwrap() as usize;
        let on_the_joint = tree.in_clothing(*i) && !tree.in_clothing(from);
        !on_the_joint && node.position.distance(nodes[from].position) < 2e-5
    });
    let wood = built.outputs.wood.expect("wood was asked for");
    let at = nodes.iter().map(|n| n.position.length() + n.radius);
    let told_apart = nodes.iter().all(|n| n.position.length() < 512.0);
    let flat = if told_apart { wood.dropped } else { 0 };
    (at.sum(), (short.count() + flat) as f64)
}

/// `id` grows whole with `row` at each of `values`, whatever its seed.
fn grows_with(id: &str, row: &str, values: &[f64]) {
    over_seeds(&format!("{id} with {row} by a hair"), 12, 0.0, |seed| {
        let mut family = at(id, seed);
        let value = values[seed as usize % values.len()];
        entry(row).expect("a row").set(&mut family).put(value);
        slivers(&family).1
    })
    .holds(12, 0.0);
}

/// A fan gathers its leaflets' stations into one point.
#[test]
fn a_palm_a_hair_from_a_fan_grows() {
    let gathered = [0.9999, 0.99999, 0.999999, 0.9999999];
    grows_with("date-palm", "/canopy/leafletFanSpread", &gathered);
}

/// A dead frond as good as gone still has every station of its rachis.
#[test]
fn a_palm_whose_dead_fronds_are_a_hair_long_grows() {
    let short = [1e-7, 1e-6, 1e-5, 1e-4];
    grows_with("date-palm", "/canopy/skirtLength", &short);
}

#[test]
fn a_palm_whose_rachis_is_a_hair_long_grows() {
    let short = [1e-7, 1e-5, 1e-4, 1e-3];
    grows_with("date-palm", "/canopy/rachisLength", &short);
}

/// A boot of the trunk's lattice as good as without width.
#[test]
fn a_palm_whose_boots_are_a_hair_wide_grows() {
    let narrow = [1e-8, 1e-7, 1e-6];
    grows_with("date-palm", "/canopy/leafBaseWidth", &narrow);
}

/// A boot that stands as good as nowhere out of the bark.
#[test]
fn a_palm_whose_boots_are_a_hair_long_grows() {
    let short = [1e-8, 1e-7, 1e-6];
    grows_with("date-palm", "/canopy/leafBaseLength", &short);
}

/// A joint a hair from forking to both sides ends its shoot a hair on.
#[test]
fn a_beech_a_hair_from_forking_in_pairs_grows() {
    let paired = [0.9999, 0.99999, 0.999999, 0.9999999];
    grows_with("european-beech", "/traits/form/oppositeBranching", &paired);
}

/// A stem that bears fronds is pressed to the soil while its crown
/// establishes, its years' wood ever shorter toward the foot.
#[test]
fn a_stem_pressed_to_the_soil_as_it_establishes_grows() {
    over_seeds("a stem of slow establishment", 12, 0.0, |seed| {
        let mut maple = young("japanese-maple", 8.0);
        maple.skeleton.seed = seed;
        maple.canopy.rosette_fronds = 12.0;
        maple.canopy.frond_establishment = 45.0 * f64::from(1 + seed % 2);
        slivers(&maple).1
    })
    .holds(12, 0.0);
}

/// These trees bear a side shoot of no length at all at these seeds. It stands a
/// tenth of a millimetre from its bearer, times the tree's own scale.
#[test]
fn a_side_shoot_of_no_length_has_a_least_length() {
    let bare = [
        ("japanese-maple", 2),
        ("scots-pine", 1),
        ("scots-pine", 2),
        ("laurelin", 1),
        ("laurelin", 2),
        ("telperion", 2),
    ];
    over_seeds("side shoots of no length", 6, 0.0, |i| {
        let (id, seed) = bare[i as usize % bare.len()];
        slivers(&at(id, seed)).1
    })
    .holds(6, 0.0);
    // And it is there: leaving it out would leave no fault either.
    for (id, seed) in &bare[..3] {
        let tree = at(id, *seed);
        let built = pipeline::build(&tree, Request::default()).unwrap();
        let nodes = &built.skeleton.tree.nodes;
        let laid = nodes.iter().skip(1).any(|node| {
            let from = nodes[node.parent.unwrap() as usize].position;
            (node.position.distance(from) - 1e-4).abs() < 1e-9
        });
        assert!(laid, "{id} at seed {seed}: no shoot of least length");
    }
}

/// A tree drawn at random (`random_points`, number 1604) and shrunk to the rows
/// that matter. The leaves on a side shoot of no length had no wood to sit on,
/// so it was refused.
#[test]
fn a_random_tree_with_a_side_shoot_of_no_length_grows() {
    let mut tree = Family::default();
    tree.skeleton.seed = 1605;
    for line in include_str!("refused_points/side_shoot_of_no_length.values").lines() {
        let (path, value) = line.split_once(" = ").unwrap();
        let row = entry(path).expect("a row");
        row.set(&mut tree).put(value.parse().unwrap());
    }
    assert_eq!(collapsed(&tree), 0.0);
    assert_eq!(slivers(&tree).1, 0.0);
}

/// Every row but the materials', the leaf blade's and the field's own ages, at
/// every value a rule may change at (`limits`) and a hair either side of it:
/// the tree is whole there, as the host is. A row whose ends and middle all
/// leave the host as it is sleeps there and is let be.
fn a_hair_off_every_limit(mut host: Family) -> Vec<String> {
    let beside = limits::beside_fields();
    let (own, whole) = slivers(&host);
    assert_eq!(whole, 0.0, "the host itself is whole");
    let mut torn = Vec::new();
    let rows: Vec<_> = entries().filter(|e| shapes_wood(e, &host)).collect();
    for row in rows {
        let bounds = row.info().bounds;
        let before = row.get(&host).number().unwrap();
        let mut with = |value: f64| {
            row.set(&mut host).put(value);
            slivers(&host)
        };
        let ends = [bounds.low, bounds.high].map(|v| v.clamp(-1e3, 1e3));
        let spread = [ends[0], 0.5 * (ends[0] + ends[1]), ends[1]];
        if spread.iter().any(|v| with(*v).0 != own) {
            let field = snake(row.path().rsplit('/').next().unwrap());
            let stated = beside.get(&field).map_or(&[][..], Vec::as_slice);
            for limit in limits::limits(stated, [bounds.low, bounds.high]) {
                for hair in [-1e-6, 0.0, 1e-6] {
                    let near = limit + hair * limit.abs().max(1.0);
                    let within = (bounds.low..=bounds.high).contains(&near);
                    let left = if within { with(near).1 } else { 0.0 };
                    if left > 0.0 {
                        torn.push(format!("{} at {near}: {left}", row.path()));
                    }
                }
            }
        }
        row.set(&mut host).put(before);
    }
    torn
}

fn shapes_wood(row: &Entry, host: &Family) -> bool {
    let (path, info) = (row.path(), row.info());
    let elsewhere = ["/element", "/material", "/supernatural", "/age"];
    row.get(host).kind() == Kind::Real
        && info.reads.iter().any(|s| *s != Stage::Draw)
        && !elsewhere.iter().any(|group| path.starts_with(group))
}

/// A row's field, as the rules name it.
fn snake(key: &str) -> String {
    let word = |c: char| match c.is_ascii_uppercase() {
        true => format!("_{}", c.to_ascii_lowercase()),
        false => c.into(),
    };
    key.chars().map(word).collect()
}

fn young(id: &str, age: f64) -> Family {
    Family { age, ..at(id, 1) }
}

#[test]
fn a_broadleaf_is_whole_a_hair_off_every_limit() {
    let torn = a_hair_off_every_limit(young("japanese-maple", 7.0));
    assert!(torn.is_empty(), "{torn:#?}");
}

#[test]
fn a_conifer_is_whole_a_hair_off_every_limit() {
    let torn = a_hair_off_every_limit(young("scots-pine", 8.0));
    assert!(torn.is_empty(), "{torn:#?}");
}

#[test]
fn a_palm_is_whole_a_hair_off_every_limit() {
    let torn = a_hair_off_every_limit(young("date-palm", 8.0));
    assert!(torn.is_empty(), "{torn:#?}");
}

#[test]
fn a_flowering_tree_is_whole_a_hair_off_every_limit() {
    let torn = a_hair_off_every_limit(young("yoshino-cherry", 7.0));
    assert!(torn.is_empty(), "{torn:#?}");
}

/// Half a palm and half a maple bears a crown of fronds, boots and a skirt on
/// a tree that branches, so the rows of both are awake at once.
#[test]
fn a_tree_between_palm_and_maple_is_whole_a_hair_off_every_limit() {
    let (palm, maple) = (young("date-palm", 8.0), young("japanese-maple", 8.0));
    let mut between = families(&palm, &maple, 0.5).unwrap();
    between.canopy.branch_rosette = 0.5;
    let torn = a_hair_off_every_limit(between);
    assert!(torn.is_empty(), "{torn:#?}");
}
