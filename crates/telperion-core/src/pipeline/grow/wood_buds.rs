//! Reproductive reading of the dormant bud stock. A side bud the shoot left
//! unspent keeps its key and its place on the wood when another is recruited
//! or lost, and has one fate: it flowers on young wood (`lateral`), or after
//! years under thick bark (`old`).
use super::arena::Arena;
use super::autumn::Autumn;
use crate::{
    math::{sort_by, Vec3},
    support::{
        contract::{child, draw},
        lineage_keys::WOOD_BUD,
    },
    tree::{Bloom, CutFace, NodeKind, Tree, WoodBloom},
    Result,
};
use std::f64::consts::{PI, TAU};

/// The wood radius at which a bud is as much a young shoot's as an old limb's.
const BARK: f64 = 0.03;

/// How readily an unspent side bud flowers, on young wood and on old.
#[derive(Clone, Copy, Default)]
pub(crate) struct Buds {
    pub(crate) lateral: f64,
    pub(crate) old: f64,
    /// For how many years a fruit stays.
    pub(crate) stay: f64,
}

impl Buds {
    pub(super) fn any(self) -> bool {
        self.lateral > 0. || self.old > 0.
    }

    /// One bud's share, `years` old on wood `r` thick. A young shoot forms
    /// flower buds by the light it has, `lit`; an old limb by the tree's.
    pub(super) fn share(self, r: f64, years: f64, lit: f64) -> f64 {
        let old = r.powi(2) / (r.powi(2) + BARK.powi(2));
        self.lateral * lit * (1. - old) + self.old * years / (years + 3.) * old
    }
}

/// The grower's bud stock on the drawn wood.
pub(super) struct Stock<'a> {
    pub(super) arena: &'a Arena,
    pub(super) first: &'a [u32],
    pub(super) tip: &'a [u32],
    /// The ground under each node.
    pub(super) lifts: &'a [f64],
    /// How readily the light on each node's shoot lets it flower.
    pub(super) lit: &'a [f64],
    /// The wood as it was last autumn, where it is that year's fruit it bears.
    pub(super) autumn: Option<&'a Autumn>,
    pub(super) age: u32,
    /// World metres from one bud to the next on a new shoot.
    pub(super) spacing: f64,
    /// The turn from one bud to the next.
    pub(super) turn: f64,
}

fn uniform(key: u64) -> f64 {
    draw(key) as f64 / (1u64 << 53) as f64
}

/// The bark `distance` along the edge into `node`, turned `angle` about it.
pub(crate) fn seat(tree: &Tree, node: usize, distance: f64, angle: f64) -> Option<WoodBloom> {
    let end = &tree.nodes[node];
    let start = &tree.nodes[end.parent? as usize];
    let step = tree.grown[node];
    let origin = tree.cane_foot(node).unwrap_or(start.position);
    let delta = end.position - origin;
    if step <= 0. || delta.length_squared() < 1e-20 {
        return None;
    }
    let axis = delta.normalized();
    let [_, _, _, x, y, z] = tree.frames[node];
    let side = Vec3::new(x.into(), y.into(), z.into());
    let transverse = side - axis * side.dot(axis);
    if transverse.length_squared() < 1e-20 {
        return None;
    }
    let outward = transverse.normalized().rotate(axis, angle);
    let f = (distance / step).clamp(0., 1.);
    let radius = end.start_radius + (end.radius - end.start_radius) * f;
    let origin = origin + delta * f;
    Some(WoodBloom {
        bloom: Bloom {
            node: node as u32,
            share: 0.,
        },
        key: 0,
        origin,
        seat: origin + outward * radius,
        outward,
        radius,
        heading: outward,
        opening: None,
        stay: None,
    })
}

/// Keep `bud` where its own draw passes `share`.
fn recruit(tree: &mut Tree, bud: WoodBloom, key: u64, share: f64) -> Result<()> {
    if !crate::pipeline::foliage::recruited(key, share) {
        return Ok(());
    }
    let buds = &mut tree.wood_blooms;
    buds.try_reserve(1).map_err(|_| crate::Error::Memory {
        store: "wood flower seats",
        needed: ((buds.len() + 1) * std::mem::size_of::<WoodBloom>()) as u64,
    })?;
    let node = bud.bloom.node;
    buds.push(WoodBloom {
        bloom: Bloom { node, share },
        key,
        ..bud
    });
    Ok(())
}

pub(super) fn place(tree: &mut Tree, stock: &Stock, buds: Buds) -> Result<()> {
    on_limbs(tree, stock, buds)?;
    if buds.lateral > 0. && stock.spacing.is_finite() {
        on_twigs(tree, stock, buds.lateral)?;
    }
    Ok(())
}

/// The buds that sit past a saw's face are gone with the bark there.
pub(crate) fn go_with_the_bark(tree: &mut Tree) {
    if tree.faces.is_empty() || tree.wood_blooms.is_empty() {
        return;
    }
    let mut buds = std::mem::take(&mut tree.wood_blooms);
    let left = left_by_the_saws(tree);
    buds.retain(|bud| left(bud.bloom.node, bud.seat));
    drop(left);
    tree.wood_blooms = buds;
}

/// Whether the saws left the bark at a place on the edge into a node: one that
/// meets a limb at a slant takes more of it on one side.
pub(crate) fn left_by_the_saws(tree: &Tree) -> impl Fn(u32, Vec3) -> bool + '_ {
    let nodes = &tree.nodes;
    let end = |face: &CutFace| {
        let [x, y, z] = face.drawn.aside;
        let (middle, normal) = (Vec3::new(x, y, z), face.plane.normal);
        let middle = nodes[face.at as usize].position + middle;
        // The saw met the piece that ends in the face, though it start in a fork
        // the plane goes under. Farther down it met no wood that stands clear of
        // its plane, nor any that comes back from past it.
        let behind = |n: u32| (middle - nodes[n as usize].position).dot(normal);
        let mut met = nodes[face.at as usize].parent.unwrap_or(face.at);
        while behind(met) > 0.0 {
            if behind(met) > 2.0 * nodes[met as usize].radius {
                break;
            }
            let below = nodes[met as usize].parent.filter(|&n| behind(n) > 0.0);
            let Some(below) = below else { break };
            met = below;
        }
        (nodes[face.at as usize].branch, met..face.at, middle, normal)
    };
    let mut ends: Vec<_> = tree.faces.iter().map(end).collect();
    sort_by(&mut ends, |a, b| a.0.cmp(&b.0));
    move |on: u32, seat: Vec3| {
        let run = nodes[on as usize].branch;
        let Ok(k) = ends.binary_search_by_key(&run, |end| end.0) else {
            return true;
        };
        let (_, met, middle, normal) = &ends[k];
        on <= met.start || on > met.end || (seat - *middle).dot(*normal) <= 0.
    }
}

/// The buds the grower still counts on each year's wood.
fn on_limbs(tree: &mut Tree, stock: &Stock, buds: Buds) -> Result<()> {
    for (i, s) in stock.arena.segs.iter().enumerate() {
        let mut years = stock.age.saturating_sub(u32::from(s.birth_year)) as f64;
        let (mut stood, mut thinner) = (s.dormant_buds, 1.);
        if let Some(then) = stock.autumn {
            // A bud that has gone to grow since had flowered or not by then.
            let Some(then) = then.flowered(s.key) else {
                continue;
            };
            (years, stood) = (years - 1., then.buds.into());
            thinner = f64::from(then.radius) / (s.section / PI).sqrt();
        }
        let (first, tip) = (stock.first[i], stock.tip[i]);
        if !s.alive() || years == 0.0 || stood <= 0.0 || first == u32::MAX || tip == u32::MAX {
            continue;
        }
        let family = child(s.key, WOOD_BUD);
        let roll = TAU * uniform(family);
        let span = first as usize..=tip as usize;
        let length: f64 = tree.grown[span.clone()].iter().sum();
        for j in 0..stood.ceil() as u64 {
            let key = child(family, j);
            let mut distance = uniform(key) * length;
            let mut node = first as usize;
            while node < tip as usize && distance > tree.grown[node] {
                distance -= tree.grown[node];
                node += 1;
            }
            let Some(bud) = seat(tree, node, distance, roll + j as f64 * stock.turn) else {
                continue;
            };
            if bud.seat.y <= stock.lifts.get(node).copied().unwrap_or_default() {
                continue;
            }
            let kept = (stood - j as f64).min(1.);
            let lit = stock.lit.get(node).copied().unwrap_or(1.);
            let share = kept * buds.share(bud.radius * thinner, years, lit);
            recruit(tree, bud, key, share)?;
        }
    }
    Ok(())
}

/// The buds of last summer's shoots, one at every node in the shoot's own
/// spiral. The bearer's wood covers those at its foot.
fn on_twigs(tree: &mut Tree, stock: &Stock, lateral: f64) -> Result<()> {
    let buds = Buds {
        lateral,
        ..Buds::default()
    };
    let (mut family, mut roll, mut along, mut next) = (0, 0., 0., 0u64);
    for node in tree.crossover..tree.nodes.len() {
        let n = &tree.nodes[node];
        if n.kind != NodeKind::Twig {
            continue;
        }
        if n.branch as usize == node {
            family = child(n.identity.birth_order(), WOOD_BUD);
            roll = TAU * uniform(family);
            let bearer = n.parent.map_or(0., |p| tree.nodes[p as usize].radius);
            along = 0.;
            next = (bearer / stock.spacing).ceil() as u64;
        }
        let step = tree.grown[node];
        while (next as f64 + 0.5) * stock.spacing < along + step {
            let at = (next as f64 + 0.5) * stock.spacing - along;
            let key = child(family, next);
            if let Some(bud) = seat(tree, node, at, roll + next as f64 * stock.turn) {
                if bud.seat.y > stock.lifts.get(node).copied().unwrap_or_default() {
                    recruit(tree, bud, key, buds.share(bud.radius, 1., stock.lit[node]))?;
                }
            }
            next += 1;
        }
        along += step;
    }
    Ok(())
}

#[cfg(all(test, feature = "geometry"))]
#[test]
fn fruit_on_living_wood_is_repeatable_without_terminal_flowers() {
    use crate::{
        pipeline::{build, FieldRequest, Request},
        presets::Preset,
    };

    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 17.;
    family.supernatural.enabled = false;
    family.bloom.lateral_flowering = 0.;
    family.bloom.florets = 1.;
    family.bloom.rachis = 0.;
    family.bloom.pedicel = 0.;
    family.bloom.fruit_set = 1.;
    family.bloom.season_advance = 0.55;
    let sample = |seed, strength| {
        let mut f = family.clone();
        f.skeleton.seed = seed;
        f.bloom.old_wood_flowering = strength;
        build(
            &f,
            Request {
                field: Some(FieldRequest {
                    n: 16,
                    limb_order: None,
                }),
                ..Request::drawn()
            },
        )
        .unwrap()
    };
    let base = sample(1, 0.);
    let full = sample(1, 1.);
    let a = &full.skeleton.tree;
    let seats = &a.wood_blooms;
    assert!(!seats.is_empty() && a.blooms.is_empty());
    assert!(base.skeleton.tree.wood_blooms.is_empty() && base.outputs.organ.is_none());
    assert_eq!(a.nodes.len(), base.skeleton.tree.nodes.len());
    for (x, y) in a.nodes.iter().zip(&base.skeleton.tree.nodes) {
        assert_eq!((x.position, x.radius), (y.position, y.radius));
    }
    let inputs = crate::pipeline::input::Inputs::grown(&family, a);
    let surface = &inputs.surface;
    let contacts = crate::pipeline::surface::AttachmentSurface::selected_with_extra(
        a,
        surface.height,
        &surface.params,
        surface.extra,
        None,
    )
    .unwrap();
    for bud in seats {
        let end = &a.nodes[bud.bloom.node as usize];
        let start = &a.nodes[end.parent.unwrap() as usize];
        let axis = (end.position - start.position).normalized();
        assert!(axis.dot(bud.outward).abs() < 1e-10);
        let seat = contacts
            .point(bud.bloom.node as usize, bud.origin, bud.outward, bud.radius)
            .unwrap();
        assert!(seat.distance(bud.seat) < 1e-9);
    }
    let organs = &full.outputs.organ.as_ref().unwrap().instances;
    assert!(!organs.is_empty());
    assert_eq!(organs.len(), organs.development.len());
    assert_eq!(
        organs.len() as f64,
        full.outputs
            .field
            .unwrap()
            .cells
            .iter()
            .map(|c| c.flowers)
            .sum::<f64>()
    );
    let half = sample(1, 0.5);
    for bud in half.skeleton.tree.wood_blooms {
        let whole = seats.iter().find(|b| b.key == bud.key).unwrap();
        assert_eq!(whole.seat, bud.seat);
        assert_eq!(whole.bloom.share, bud.bloom.share * 2.);
    }
    assert_eq!(seats, &sample(1, 1.).skeleton.tree.wood_blooms);
    assert_ne!(seats, &sample(7, 1.).skeleton.tree.wood_blooms);
}

/// Side buds open along young wood by degree, and move nothing they stand on.
#[cfg(all(test, feature = "geometry"))]
#[test]
fn side_buds_flower_along_young_wood_by_degree() {
    use crate::{
        pipeline::{build, Request},
        presets::Preset,
    };
    let tree = |share| {
        let mut f = Preset::YoshinoCherry.parameters();
        f.age = 12.;
        f.bloom.lateral_flowering = share;
        build(&f, Request::default()).unwrap().skeleton.tree
    };
    let (none, some, more) = (tree(0.), tree(0.1), tree(0.3));
    assert!(none.wood_blooms.is_empty());
    let keys = |t: &Tree| {
        let keys = t.wood_blooms.iter().map(|b| b.key);
        keys.collect::<std::collections::BTreeSet<_>>()
    };
    let (few, many) = (keys(&some), keys(&more));
    assert!(few.len() > 100 && few.is_subset(&many));
    let grown = many.len() as f64 / few.len() as f64;
    assert!((2.6..3.4).contains(&grown), "three times the buds: {grown}");
    // The trunk's old wood bears almost none of them.
    let thick = more.wood_blooms.iter().filter(|b| b.radius > BARK).count();
    assert!(thick * 20 < many.len(), "{thick} of {}", many.len());
    for (a, b) in none.nodes.iter().zip(&more.nodes) {
        assert_eq!((a.position, a.radius), (b.position, b.radius));
    }
    assert_eq!(more.wood_blooms, tree(0.3).wood_blooms);
}
