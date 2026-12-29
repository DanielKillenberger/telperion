//! What `the-end-of-a-living-limb-grows-on-as-a-shoot` promises: where a limb
//! ends alive, a shoot stands on its last node, goes on the limb's way, starts
//! at the limb's own thickness and only thins from there. The trunk's top is
//! told apart.

use telperion_core::{
    mesh,
    presets::Preset,
    tree::{Node, NodeKind},
};

/// The trees asked: conifers with wide shoots and with narrow ones, and
/// broadleaves.
const ASKED: [Preset; 5] = [
    Preset::NorwaySpruce,
    Preset::ScotsPine,
    Preset::EuropeanBeech,
    Preset::SilverBirch,
    Preset::OregonWhiteOak,
];
const AGE: u32 = 20;
/// How far a shoot may leave the limb's way, in degrees.
const ALONG: f64 = 15.;
/// The least share of living ends a shoot goes on from.
const FEWEST: f64 = 0.9;

/// How many living ends there are, and from how many a shoot goes on.
#[derive(Default)]
struct Ends {
    living: usize,
    go_on: usize,
}

impl Ends {
    fn share(&self) -> f64 {
        self.go_on as f64 / self.living.max(1) as f64
    }
}

/// The twigs that stand on each node, and whether other wood does.
struct Standing {
    twigs: Vec<Vec<usize>>,
    wood: Vec<bool>,
}

fn standing(nodes: &[Node]) -> Standing {
    let (mut twigs, mut wood) = (vec![Vec::new(); nodes.len()], vec![false; nodes.len()]);
    for (i, node) in nodes.iter().enumerate() {
        let Some(on) = node.parent.map(|p| p as usize) else {
            continue;
        };
        if node.kind == NodeKind::Twig {
            twigs[on].push(i);
        } else {
            wood[on] = true;
        }
    }
    Standing { twigs, wood }
}

/// Whether the shoot that starts with `first` goes on from the end `end`: along
/// its way as far as its second joint, from its own thickness, never thicker.
fn goes_on(nodes: &[Node], on: &Standing, end: usize, first: usize) -> bool {
    let limb = &nodes[end];
    let way = limb.position - nodes[limb.parent.unwrap() as usize].position;
    let same = |of: usize| {
        let next = on.twigs[of].iter();
        next.copied().find(|&n| nodes[n].branch == nodes[first].branch)
    };
    let mut run = vec![first];
    while let Some(next) = same(*run.last().unwrap()) {
        run.push(next);
    }
    let out = nodes[run[run.len().min(3) - 1]].position - limb.position;
    let turn = way.dot(out) / (way.length() * out.length());
    let starts = nodes[first].start_radius / limb.radius;
    let thins = run
        .windows(2)
        .all(|two| nodes[two[1]].radius <= nodes[two[0]].radius);
    turn >= ALONG.to_radians().cos() && (0.98..=1.02).contains(&starts) && thins
}

/// The living ends of the limbs, and the trunk's top. An end lives that bears a
/// shoot on its last internode.
fn ends(preset: Preset) -> [Ends; 2] {
    let mut family = preset.parameters();
    family.age = AGE.into();
    let (tree, _) = mesh::drawn_with_tree(&family).unwrap();
    let nodes = &tree.nodes;
    let on = standing(nodes);
    let mut out = [Ends::default(), Ends::default()];
    for (i, node) in nodes.iter().enumerate().skip(1) {
        if node.kind == NodeKind::Twig || on.wood[i] || node.cut {
            continue;
        }
        let from = node.parent.unwrap() as usize;
        if on.twigs[i].is_empty() && on.twigs[from].is_empty() {
            continue;
        }
        let of = &mut out[usize::from(node.stem)];
        of.living += 1;
        of.go_on += usize::from(on.twigs[i].iter().any(|&k| goes_on(nodes, &on, i, k)));
    }
    out
}

#[test]
fn a_shoot_goes_on_from_the_living_ends() {
    let mut short = Vec::new();
    for preset in ASKED {
        let [limbs, top] = ends(preset);
        let told = format!(
            "{preset:?}: {} of {} limb ends, {} of {} tops",
            limbs.go_on, limbs.living, top.go_on, top.living
        );
        println!("{told}");
        assert!(limbs.living > 20, "{told}");
        if limbs.share() < FEWEST || top.go_on < top.living {
            short.push(told);
        }
    }
    assert!(short.is_empty(), "no shoot goes on: {short:#?}");
}
