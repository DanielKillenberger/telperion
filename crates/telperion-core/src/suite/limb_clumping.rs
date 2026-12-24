//! Limb systems clump their leaves: the row thins every source of leaves
//! toward the walls between limb systems, keeps what it keeps where the
//! stations put it, and refuses a value off its rail by name.
use telperion_core::{
    foliage::{self, CanopyParams, Instances, TwigPlacement},
    pipeline::{self, executor},
    presets::{Family, Preset},
    tree::Tree,
    Error,
};

fn family(seed: u32) -> Family {
    let mut f = Preset::Ordinary.parameters();
    f.age = 20.0;
    f.skeleton.seed = seed;
    f.canopy = CanopyParams {
        limb_clumping: 0.0,
        ..f.canopy
    };
    f
}

fn grow_tree(f: &Family) -> Tree {
    executor::grow(f)
        .unwrap()
        .expansion()
        .unwrap()
        .tree()
        .clone()
}

fn placed(f: &Family, tree: &Tree, clumping: f64) -> Result<Instances, Error> {
    let t = f.skeleton.twigs.resolved().unwrap().twig;
    let twig = Some(TwigPlacement {
        internode_length: t.internode_length,
        stations_per_internode: t.stations_per_internode,
        ..TwigPlacement::default()
    });
    let canopy = CanopyParams {
        limb_clumping: clumping,
        ..f.canopy
    };
    let envelope = pipeline::grown_envelope(tree);
    foliage::place(
        tree,
        envelope,
        f.skeleton.seed,
        canopy,
        twig,
        foliage::Reference::grown(tree, foliage::Reach::of(f).unwrap()),
    )
}

#[test]
fn a_clumped_crown_is_the_whole_crown_thinned_in_order() {
    for seed in [1, 2] {
        let f = family(seed);
        let tree = grow_tree(&f);
        let whole = placed(&f, &tree, 0.0).unwrap();
        let clumped = placed(&f, &tree, 0.5).unwrap();
        assert_eq!(clumped, placed(&f, &tree, 0.5).unwrap(), "seed {seed}");
        let (n, m) = (whole.len(), clumped.len());
        assert!(m < n * 9 / 10, "seed {seed}: {m} of {n} leaves stayed");
        assert!(m > n / 4, "seed {seed}: only {m} of {n} leaves stayed");
        let mut rest = whole.leaves.iter();
        for leaf in &clumped.leaves {
            assert!(rest.any(|w| w == leaf), "seed {seed}: a leaf moved");
        }
        assert!(placed(&f, &tree, 1.0).unwrap().len() < m);
    }
}

#[test]
fn a_value_off_the_rail_is_refused_by_name() {
    let f = family(1);
    let tree = grow_tree(&f);
    for bad in [-0.1, 1.5, f64::NAN, f64::INFINITY] {
        assert_eq!(
            placed(&f, &tree, bad).err(),
            Some(Error::InvalidInput("limb clumping")),
            "{bad} was accepted"
        );
    }
}
