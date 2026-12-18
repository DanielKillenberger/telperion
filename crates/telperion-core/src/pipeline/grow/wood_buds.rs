//! Reproductive reading of the year's unspent dormant bud stock. A bud
//! keeps the same key and location when another is recruited or lost.
use super::arena::Arena;
use crate::{
    support::{
        contract::{child, draw},
        lineage_keys::WOOD_BUD,
    },
    tree::{Bloom, Tree, WoodBloom},
    Result,
};
use std::f64::consts::TAU;

fn uniform(key: u64) -> f64 {
    draw(key) as f64 / (1u64 << 53) as f64
}

pub(super) fn place(
    tree: &mut Tree,
    arena: &Arena,
    (first, tip): (&[u32], &[u32]),
    lifts: &[f64],
    age: u32,
    propensity: f64,
    turn: f64,
) -> Result<()> {
    for (i, s) in arena.segs.iter().enumerate() {
        let years = age.saturating_sub(u32::from(s.birth_year)) as f64;
        if !s.alive()
            || years == 0.0
            || s.dormant_buds <= 0.0
            || first[i] == u32::MAX
            || tip[i] == u32::MAX
        {
            continue;
        }
        let family = child(s.key, WOOD_BUD);
        let roll = TAU * uniform(family);
        let span = first[i] as usize..=tip[i] as usize;
        let length: f64 = tree.grown[span.clone()].iter().sum();
        for j in 0..s.dormant_buds.ceil() as u64 {
            let key = child(family, j);
            let mut distance = uniform(key) * length;
            for node in span.clone() {
                let step = tree.grown[node];
                if distance > step && node != tip[i] as usize {
                    distance -= step;
                    continue;
                }
                let end = &tree.nodes[node];
                let Some(parent) = end.parent else { break };
                let start = &tree.nodes[parent as usize];
                let origin = tree.cane_foot(node).unwrap_or(start.position);
                let delta = end.position - origin;
                if step <= 0. || delta.length_squared() < 1e-20 {
                    break;
                }
                let axis = delta.normalized();
                let [_, _, _, x, y, z] = tree.frames[node];
                let side = crate::math::Vec3::new(x.into(), y.into(), z.into());
                let transverse = side - axis * side.dot(axis);
                if transverse.length_squared() < 1e-20 {
                    break;
                }
                let outward = transverse.normalized().rotate(axis, roll + j as f64 * turn);
                let f = (distance / step).clamp(0., 1.);
                let r = end.start_radius + (end.radius - end.start_radius) * f;
                let seat = origin + delta * f + outward * r;
                if seat.y <= lifts.get(node).copied().unwrap_or_default() {
                    break;
                }
                let share = propensity * (s.dormant_buds - j as f64).min(1.) * years / (years + 3.)
                    * r.powi(2)
                    / (r.powi(2) + 0.03_f64.powi(2));
                if !crate::pipeline::foliage::recruited(key, share) {
                    break;
                }
                let buds = &mut tree.wood_blooms;
                buds.try_reserve(1).map_err(|_| crate::Error::Memory {
                    store: "old wood flower seats",
                    needed: ((buds.len() + 1) * std::mem::size_of::<WoodBloom>()) as u64,
                })?;
                buds.push(WoodBloom {
                    bloom: Bloom {
                        node: node as u32,
                        share,
                    },
                    key,
                    origin: origin + delta * f,
                    seat,
                    outward,
                    radius: r,
                });
                break;
            }
        }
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
