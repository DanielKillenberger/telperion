//! A native entry with no browser, harness or engine dependency takes
//! parameters and a seed, never a species name, and returns the tree's
//! data at any age through `mesh::GrowthSession`.
use std::fmt::Write;
use telperion_core::mesh::GrowthSession;
use telperion_core::{params, presets::Preset};

const SEED: u32 = 7;

/// FNV-1a over the `Debug` text of a value.
fn digest(value: &dyn std::fmt::Debug) -> u64 {
    struct Fnv(u64);
    impl Write for Fnv {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            for b in s.bytes() {
                self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            }
            Ok(())
        }
    }
    let mut fnv = Fnv(0xcbf2_9ce4_8422_2325);
    let _ = write!(fnv, "{value:?}");
    fnv.0
}

fn read(session: &mut GrowthSession, age: f64) -> (f64, u64) {
    session.grow_to(age).expect("grows to age");
    let mesh = session.drawn(age).expect("the tree is dressed");
    assert!(!mesh.curve.points.is_empty(), "the wood's curve at {age}");
    assert!(mesh.foliage_instances() > 0, "leaf instances at {age}");
    let b = mesh.bounds;
    for (i, p) in mesh.curve.points.iter().enumerate() {
        let pos = p.centre;
        let inside = (b.min.x..=b.max.x).contains(&pos.x)
            && (b.min.y..=b.max.y).contains(&pos.y)
            && (b.min.z..=b.max.z).contains(&pos.z);
        assert!(
            inside,
            "curve point {i} at {age} lies outside {b:?}: {pos:?}"
        );
    }
    let height = b.max.y;
    (height, digest(&(&mesh.curve, &mesh.foliage)))
}

#[test]
fn a_native_entry_takes_parameters_and_a_seed_and_returns_the_trees_data_at_any_age() {
    let text = params::metadata(&Preset::OregonWhiteOak.parameters()).to_string();
    let wire: serde_json::Value = serde_json::from_str(&text).expect("parameter text");
    let mut family = params::parse(&wire).expect("the oak's parameters");
    family.skeleton.seed = SEED;
    family.age = 40.0;

    let mut on = GrowthSession::begin(family.clone()).expect("begun for 40");
    let (at_20, way) = read(&mut on, 20.0);
    let (at_40, _) = read(&mut on, 40.0);
    assert!(at_40 > at_20, "taller at 40 ({at_40}) than at 20 ({at_20})");

    let mut alone_family = family;
    alone_family.age = 20.0;
    let mut alone = GrowthSession::begin(alone_family).expect("begun for 20");
    let (_, single) = read(&mut alone, 20.0);
    assert_eq!(
        way, single,
        "the tree at 20 on the way to 40 is the tree at 20 alone"
    );
}

#[test]
fn different_seeds_grow_different_trees() {
    let with_seed = |seed| {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.skeleton.seed = seed;
        family.age = 20.0;
        let mut session = GrowthSession::begin(family).expect("begun");
        session.grow_to(20.0).expect("grow");
        let mesh = session.drawn(20.0).expect("mesh");
        (digest(&mesh.curve), digest(&(&mesh.foliage, &mesh.organ)))
    };
    let a = with_seed(7);
    let b = with_seed(8);
    assert_ne!(a.0, b.0, "wood differs by seed");
    assert_ne!(a.1, b.1, "leaves differ by seed");
}

#[cfg(feature = "cuts")]
#[test]
fn a_session_hands_out_the_tree_it_draws_with_its_cuts() {
    use telperion_core::{mesh, Solid};
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = SEED;
    family.age = 20.0;
    let mut session = GrowthSession::begin(family.clone()).expect("begun");
    session.grow_to(20.0).expect("grown");
    let whole = session.tree(20.0).expect("the tree");
    let (alone, _) = mesh::drawn_with_tree(&family).expect("the same tree at once");
    assert!(whole == alone, "the tree a build of the family draws");

    let top = |tree: &telperion_core::tree::Tree| {
        let heights = tree.nodes.iter().map(|n| n.position.y);
        heights.fold(0.0, f64::max)
    };
    let half = 0.5 * top(&whole);
    let above = [([0.0, half, 0.0], [0.0, -1.0, 0.0])];
    let above = Solid::from_world([0.0; 3], 0.0, &above);
    session.cut(&above).expect("cut");
    let left = session.tree(20.0).expect("what is left");
    assert!(!left.faces.is_empty(), "the saw's faces");
    let over = top(&left) - half;
    assert!(over < 0.05, "wood {over} m past the cut");
}
