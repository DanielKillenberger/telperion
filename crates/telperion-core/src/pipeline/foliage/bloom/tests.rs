//! Flowers by degree (fn-216): each floret keyed by its node's lineage, and
//! every count, share and time of year moving a flower without a pop.
use super::*;
use crate::tree::{Node, NodeIdentity};

/// A floret's transform before packing.
type Matrix = [f32; 16];
/// The vertices of the element's stalks (`stalk.rs`): the pedicel seen from
/// far off and the plain one, whose calyx has three rings, the one with four
/// and the whole one with all six, the rachis's three ribbons (three rings, five and nine) and its tube.
const STALKS: usize = PEDICELS + (2 * (3 + 5 + RINGS) + SIDES / 2 * RINGS) as usize;
const PEDICELS: usize = (SIDES / 2 * (4 + 4 + 5) + SIDES * 7) as usize;

/// A stem of `count` nodes a metre apart, each a tip bloom of `share`.
pub(super) fn stem(count: u32, share: f64) -> Tree {
    let mut nodes = vec![Node::root()];
    let mut blooms = Vec::new();
    for i in 1..=count {
        let mut node = Node::root();
        node.position = Vec3::new(0.0, f64::from(i), 0.0);
        node.parent = Some(i - 1);
        node.identity = NodeIdentity::lineage(child(7, u64::from(i)));
        nodes.push(node);
        blooms.push(Bloom { node: i, share });
    }
    Tree {
        nodes,
        blooms,
        ..Tree::default()
    }
}

/// A hanging raceme of four florets, open at the window's middle.
fn raceme() -> BloomParams {
    BloomParams {
        florets: 4.0,
        rachis: 0.1,
        droop: 1.0,
        spread: 70.0,
        taper: 0.3,
        ..BloomParams::default()
    }
}

/// Each bloom's instances, before packing: its florets, then its rachis.
fn instances(tree: &Tree, p: &BloomParams, season: Option<f64>) -> Vec<Vec<([f32; 16], bool)>> {
    let now = now(p, season);
    tree.blooms
        .iter()
        .map(|b| {
            let mut out = Vec::new();
            inflorescence(tree, b, p, now, None, &mut out, None, &mut Vec::new()).unwrap();
            out
        })
        .collect()
}

/// Each bloom's florets as transforms, before packing.
fn florets(tree: &Tree, p: &BloomParams, season: Option<f64>) -> Vec<Vec<Matrix>> {
    (instances(tree, p, season).into_iter())
        .map(|b| b.into_iter().filter(|(_, r)| !r).map(|(m, _)| m).collect())
        .collect()
}

/// The largest difference between two lists of transforms of one length.
fn moved(a: &[Matrix], b: &[Matrix]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_floret_is_keyed_by_its_node_and_moves_with_no_other() {
    let p = raceme();
    let three = florets(&stem(3, 1.0), &p, None);
    let two = florets(&stem(2, 1.0), &p, None);
    assert_eq!(three[..2], two[..], "a bloom added moved another");
    assert_ne!(three[0], three[1], "two nodes drew the same flowers");
}

#[test]
fn a_raceme_hangs_and_tapers() {
    let tree = stem(1, 1.0);
    let racemes = florets(&tree, &raceme(), None);
    let all = &racemes[0];
    assert_eq!(all.len(), 4);
    let y = |m: &Matrix| m[13];
    assert!(
        all.windows(2).all(|w| y(&w[1]) < y(&w[0])),
        "it does not hang"
    );
    let size = |m: &Matrix| (m[4] * m[4] + m[5] * m[5] + m[6] * m[6]).sqrt();
    assert!(size(&all[3]) < size(&all[0]), "the tip is not smaller");
}

/// A walk across the floret count grows the next floret from nothing.
#[test]
fn a_walk_across_the_floret_count_has_no_pop() {
    let tree = stem(1, 1.0);
    let at = |florets| {
        let p = BloomParams {
            florets,
            ..raceme()
        };
        florets_of(&tree, &p)
    };
    let (before, after) = (at(4.0), at(4.01));
    assert_eq!(after.len(), before.len() + 1, "the fifth floret grew in");
    let size = |m: &Matrix| (m[4] * m[4] + m[5] * m[5] + m[6] * m[6]).sqrt();
    assert!(size(after.last().unwrap()) < 2e-2 * size(&after[0]));
    let jumped = moved(&before, &after[..4]);
    assert!(jumped < 2e-3, "the others jumped {jumped}");
}

fn florets_of(tree: &Tree, p: &BloomParams) -> Vec<Matrix> {
    let mut all = florets(tree, p, None);
    all.remove(0)
}

/// A walk across the flowering share grows each bloom in past its draw.
#[test]
fn a_walk_across_the_share_has_no_pop() {
    let p = raceme();
    let mut last: Vec<Vec<Matrix>> = florets(&stem(40, 0.0), &p, None);
    assert!(last.iter().all(Vec::is_empty), "flowers at no share");
    for step in 1..=200 {
        let share = f64::from(step) / 200.0;
        let now = florets(&stem(40, share), &p, None);
        for (a, b) in last.iter().zip(&now) {
            if a.len() == b.len() {
                assert!(moved(a, b) < 0.06, "a bloom jumped at {share}");
            } else {
                // A bloom that appears is barely grown.
                let size = |m: &Matrix| (m[4] * m[4] + m[5] * m[5] + m[6] * m[6]).sqrt();
                assert!(b.iter().all(|m| size(m) < 0.1), "a bloom popped at {share}");
            }
        }
        last = now;
    }
    assert!(
        last.iter().all(|b| b.len() == 4),
        "a whole share flowers every node"
    );
}

/// A walk across the petal count turns the petals by degree and grows the
/// next one from nothing (host decision 4).
#[test]
fn a_walk_across_the_petal_count_has_no_pop() {
    let at = |petals| element(&BloomParams { petals, ..raceme() }).unwrap();
    let five = at(5.0);
    let more = at(5.001);
    let petals = |e: &Element, l: &crate::pipeline::foliage::Level| -> Vec<Vec3> {
        let drawn = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
        let petal = drawn.iter().filter(|i| e.coords[2 * **i as usize] >= 0.);
        petal.map(|i| e.positions[*i as usize]).collect()
    };
    for (was, is) in five.levels.iter().zip(&more.levels).skip(RACHIS_LEVELS) {
        let (was, is) = (petals(&five, was), petals(&more, is));
        assert_eq!(was.len() / 5, is.len() / 6);
        let far = was.iter().zip(&is).map(|(p, q)| p.distance(*q));
        assert!(far.fold(0., f64::max) < 2e-4);
        let sixth = &is[was.len()..];
        assert!(
            sixth.iter().all(|p| p.length() < 1e-4),
            "the sixth petal popped"
        );
    }
    five.validate().unwrap();
    at(1.0).validate().unwrap();
}

/// Out of season nothing flowers; through the window each floret grows in
/// and out by degree.
#[test]
fn the_season_scales_florets_in_and_out() {
    let tree = stem(1, 1.0);
    let p = raceme();
    let out = florets(&tree, &p, Some(p.opens + 0.5)).remove(0);
    assert!(out.is_empty(), "flowers out of season");
    let size = |m: &Matrix| (m[4] * m[4] + m[5] * m[5] + m[6] * m[6]).sqrt();
    let total = |t: f64| -> f32 { florets(&tree, &p, Some(t)).remove(0).iter().map(size).sum() };
    let mut last = 0.0;
    for step in 0..=400 {
        let t = p.opens - 0.01 + f64::from(step) * (p.lasts + 0.02) / 400.0;
        let now = total(t);
        assert!((now - last).abs() < 0.15, "a jump of {} at {t}", now - last);
        last = now;
    }
    assert!(
        total(p.opens + 0.5 * p.lasts) > 0.0,
        "no flowers at the window's middle"
    );
}

#[test]
fn every_floret_packs_inside_its_box() {
    let tree = stem(5, 1.0);
    let packed = place(&tree, &raceme(), None).unwrap();
    assert_eq!(packed.len(), 25, "four florets and a rachis a bloom");
    let all = instances(&tree, &raceme(), None).concat();
    for (i, (m, rachis)) in all.iter().enumerate() {
        assert_eq!(packed.leaves[i][2] & RACHIS != 0, *rachis, "instance {i}");
        let at = packed.position(i);
        let d = Vec3::new(m[12] as f64, m[13] as f64, m[14] as f64).distance(at);
        assert!(d < 1e-3, "instance {i} moved {d} in packing");
    }
}

/// A positive petal curl flares the tips away from the floret's axis, the
/// way a horn's mouth opens (DESIGN.md 9.1); zero is today's petal.
#[test]
fn a_positive_curl_flares_the_petal_tips_away_from_the_axis() {
    let at = |petal_curl| {
        let p = BloomParams {
            open: 20.0,
            petal_curl,
            ..raceme()
        };
        element(&p).unwrap()
    };
    let flat = at(0.0);
    assert_eq!(
        format!("{flat:?}"),
        format!("{:?}", element(&raceme_open(20.0)).unwrap())
    );
    // The first petal's tip: of its vertices, the farthest from the base.
    let n = flat.positions.len() / 5;
    let tip = (0..n)
        .max_by(|&a, &b| {
            flat.positions[a]
                .length()
                .total_cmp(&flat.positions[b].length())
        })
        .unwrap();
    // The first petal opens toward +X, so its tip's x is how far out it is.
    let reach = |e: &Element| e.positions[tip].x;
    let (out, flat_out) = (reach(&at(0.8)), reach(&flat));
    assert!(out > 1.5 * flat_out, "flared {out}, flat {flat_out}");
    assert!(reach(&at(-0.8)) < reach(&flat));
}

fn raceme_open(open: f64) -> BloomParams {
    BloomParams { open, ..raceme() }
}

/// Stamens (fn-217 F2): a ring of filaments, each one quad from the
/// floret's centre, coloured as the eye by their coordinates; none at zero,
/// the last grown in by the count's fraction.
#[test]
fn stamens_stand_in_a_ring_by_degree() {
    let at = |stamens| {
        let p = BloomParams {
            stamens,
            stamen_length: 0.006,
            stamen_width: 0.0004,
            ..raceme()
        };
        element(&p).unwrap()
    };
    let none = at(0.0);
    assert_eq!(
        format!("{none:?}"),
        format!("{:?}", element(&raceme()).unwrap())
    );
    let five = at(5.0);
    let petals = none.positions.len() - STALKS;
    let ring = &five.positions[petals..petals + 20];
    let reach = ring.iter().map(|v| v.length()).fold(0.0, f64::max);
    assert!((reach - 0.006).abs() < 1e-4, "reach {reach}");
    let stamens = 2 * petals..2 * (petals + 20);
    assert!(five.coords[stamens].chunks(2).all(|c| c[0] == 0.0));
    // A sixth grows in from nothing.
    let more = at(5.001);
    let sixth = &more.positions[petals + 20..petals + 24];
    assert!(
        sixth.iter().all(|v| v.length() < 1e-4),
        "the sixth stamen popped"
    );
    five.validate().unwrap();
}

/// A coarser level draws fewer stamens, as wide together as all, and no
/// wider than its error says: left out, they would lighten the flower.
#[test]
fn every_level_keeps_the_stamens_surface() {
    // The last of a broken count is that fraction of the others' size.
    for (stamens, whole) in [
        (21., 21.),
        (1., 1.),
        (1.001, 1.),
        (2.5, 2.25),
        (20.3, 20.09),
    ] {
        let shape = BloomParams {
            stamens,
            stamen_length: 0.006,
            stamen_width: 0.0004,
            ..raceme()
        };
        let e = element(&shape).unwrap();
        let whole = whole * 0.006 * 0.0004;
        let bare = element(&raceme()).unwrap();
        for (l, base) in e.levels.iter().zip(&bare.levels).skip(RACHIS_LEVELS) {
            assert_eq!(l.deviation, base.deviation);
            let drawn = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
            let added = (l.indices.len() - base.indices.len()) / 6;
            let ring = drawn.as_chunks::<3>().0.iter().filter(|t| {
                t.iter()
                    .all(|i| e.coords[2 * *i as usize..][..2] == [0., 0.])
            });
            let area = |t: &[u32; 3]| {
                let [a, b, c] = t.map(|i| e.positions[i as usize]);
                0.5 * (b - a).cross(c - a).length()
            };
            let surface: f64 = ring.map(area).sum();
            assert!(
                (surface / whole - 1.).abs() < 1e-3,
                "{stamens}: {surface} at {l:?}"
            );
            let wide = 0.0004 * stamens / added as f64;
            assert!(0.5 * (wide - 0.0004) <= l.deviation + 1e-9);
        }
    }
}

/// fn-253: a terminal raceme leaves its tip along the shoot, and its droop
/// then bends it. On a stem growing up, unbent, the florets stand on the
/// shoot's own line above the tip; hanging, the raceme ends below it.
#[test]
fn a_raceme_continues_its_shoot_from_the_tip() {
    let tree = stem(1, 1.0);
    let tip = tree.nodes[1].position;
    let at = |droop| {
        let p = BloomParams {
            droop,
            spread: 0.0,
            ..raceme()
        };
        florets(&tree, &p, None).remove(0)
    };
    let y = |m: &Matrix| f64::from(m[13]) - tip.y;
    let off = |m: &Matrix| f64::from(m[12]).hypot(f64::from(m[14]));
    let straight = at(0.0);
    assert!(straight.iter().all(|m| y(m) > 0.0 && off(m) < 1e-6));
    let hanging = at(1.0);
    assert!(y(hanging.last().unwrap()) < 0.0, "the raceme hangs");
}

/// fn-253: each inflorescence that keeps a floret carries one rachis
/// instance at its tip, along the shoot, its scale the seat's radius; none
/// where the rachis is zero or no floret is kept.
#[test]
fn a_rachis_stands_at_each_flowering_tip() {
    let mut tree = stem(3, 1.0);
    for (i, n) in tree.nodes.iter_mut().enumerate() {
        n.radius = 0.001 * i as f64;
    }
    let p = raceme();
    let blooms = instances(&tree, &p, None);
    for (b, out) in tree.blooms.iter().zip(&blooms) {
        let rachises: Vec<_> = out.iter().filter(|(_, r)| *r).collect();
        assert_eq!((rachises.len(), out.last().unwrap().1), (1, true));
        let (m, _) = rachises[0];
        let node = &tree.nodes[b.node as usize];
        let at = Vec3::new(m[12].into(), m[13].into(), m[14].into());
        assert!(at.distance(node.position) < 1e-6);
        let axis = Vec3::new(m[4].into(), m[5].into(), m[6].into());
        assert!((axis.length() - node.radius).abs() < 1e-9);
        assert!(
            axis.normalized().dot(Vec3::Y) > 1.0 - 1e-9,
            "along the shoot"
        );
    }
    let none =
        |p: &BloomParams, season| instances(&tree, p, season).concat().iter().all(|(_, r)| !r);
    assert!(none(&BloomParams { rachis: 0.0, ..p }, None), "no rachis");
    assert!(none(&p, Some(p.opens + 0.5)), "no floret, no rachis");
}

/// fn-253: the element's stalks stand within ten micrometres of its origin,
/// named by their coordinate, so no bound of the floret reads them; every
/// floret level draws the pedicel, and the rachis's ribbons and tube are
/// levels of their own in front of them, coarsest first.
#[test]
fn the_stalks_stand_at_the_origin_in_their_levels() {
    let e = element(&raceme()).unwrap();
    let first = e.positions.len() - STALKS;
    assert!(e.positions[first..].iter().all(|v| v.length() < 1e-5));
    let kinds: Vec<f32> = e.coords[2 * first..].iter().step_by(2).copied().collect();
    let pedicel = PEDICELS;
    assert!(kinds[..pedicel].iter().all(|k| *k == PEDICEL));
    let ribbon = 2 * (3 + 5 + RINGS as usize);
    assert!(kinds[pedicel..pedicel + ribbon]
        .iter()
        .all(|k| *k == RIBBON));
    assert!(kinds[pedicel + ribbon..]
        .iter()
        .all(|k| *k == RACHIS_VERTEX));
    // The coarse ribbons skip rings, the fine ribbon and the tube run
    // through every one, where the pedicels sit.
    let rings = |l: &crate::pipeline::foliage::Level| {
        let at = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
        let mut r: Vec<u32> = at
            .iter()
            .map(|&i| e.coords[2 * i as usize + 1] as u32 / SIDES)
            .collect();
        r.sort_unstable();
        r.dedup();
        r
    };
    let every: Vec<u32> = (0..RINGS).collect();
    let rings_of = [vec![0, 4, 8], vec![0, 2, 4, 6, 8], every.clone(), every];
    let rachis = first + pedicel;
    let level = |l: &crate::pipeline::foliage::Level| {
        e.level_indices[l.indices.start as usize..l.indices.end as usize].to_vec()
    };
    let (front, florets) = e.levels.split_at(RACHIS_LEVELS);
    let triangles: Vec<usize> = front.iter().map(|l| level(l).len() / 3).collect();
    let segments = RINGS as usize - 1;
    assert_eq!(triangles, [4, 8, 2 * segments, SIDES as usize * segments]);
    assert_eq!(front[0].deviation, RACHIS_LEVEL);
    for (l, expected) in front.iter().zip(&rings_of) {
        assert!(level(l).iter().all(|&i| i as usize >= rachis));
        assert_eq!(&rings(l), expected);
    }
    let pedicels = |v: &[u32]| {
        v.iter()
            .filter(|&&i| (first..rachis).contains(&(i as usize)))
            .count()
    };
    // Three sides that widen straight to the petals, three with the calyx's
    // waist, then six with all of its rings. A quad is two triangles, and the
    // last ring, a point, leaves one of them.
    let mut round: Vec<_> = florets.iter().map(|l| pedicels(&level(l))).collect();
    round.dedup();
    assert_eq!(round, [3 * 5, 3 * 7, 6 * 11].map(|triangles| 3 * triangles));
    let stalk = |i: &u32| !(rachis..first + STALKS).contains(&(*i as usize));
    assert!(florets.iter().all(|l| level(l).iter().all(stalk)));
    assert!(e.indices.iter().all(|&i| (i as usize) < rachis));
    e.validate().unwrap();
}

/// Each stalk triangle faces out of its tube, or a ribbon's the eye, once
/// `stalk.wgsl` has laid it: a surface wound inward is lit from behind.
#[test]
fn every_stalk_triangle_is_wound_to_face_out() {
    let e = element(&raceme()).unwrap();
    let mut seen = [0; 3];
    for tri in e.level_indices.as_chunks::<3>().0 {
        let kind = e.coords[2 * tri[0] as usize];
        if kind > PEDICEL {
            continue;
        }
        // The section's outward direction in a frame whose stalk runs up.
        let laid = tri.map(|v| {
            let code = e.coords[2 * v as usize + 1] as u32;
            let (sin, cos) = (TAU * f64::from(code % SIDES) / f64::from(SIDES)).sin_cos();
            let out = match kind {
                PEDICEL => Vec3::new(cos, 0., sin),
                // Across is the tangent on the binormal, a mirrored frame.
                RACHIS_VERTEX => Vec3::new(cos, 0., -sin),
                // The eye stands on z, the first side on the right of it.
                _ => Vec3::new(if code % SIDES == 0 { 1. } else { -1. }, 0., 0.),
            };
            (out + Vec3::Y * f64::from(code / SIDES), out)
        });
        let [a, b, c] = laid.map(|v| v.0);
        let out = if kind == RIBBON {
            Vec3::new(0., 0., 1.)
        } else {
            laid.iter().fold(Vec3::default(), |sum, v| sum + v.1)
        };
        assert!((b - a).cross(c - a).dot(out) > 0., "kind {kind}: {tri:?}");
        // The first corner names the triangle's colour, stalk or cup.
        let rings = tri.map(|v| e.coords[2 * v as usize + 1] as u32 / SIDES);
        assert_eq!(rings[0], *rings.iter().min().unwrap());
        seen[(-kind) as usize - 1] += 1;
    }
    assert!(seen.iter().all(|count| *count > 0), "{seen:?}");
}

pub(super) fn assert_closed_skin(e: &Element, first: u32) {
    let mut volume = 0.;
    let mut edges = std::collections::BTreeMap::new();
    for tri in e.indices.as_chunks::<3>().0 {
        if tri[0] < first {
            continue;
        }
        let [a, b, c] = tri.map(|v| e.positions[v as usize]);
        assert!((b - a).cross(c - a).length() > 0.);
        volume += a.dot(b.cross(c));
        for k in 0..3 {
            let (i, j) = (tri[k], tri[(k + 1) % 3]);
            assert!(edges.insert((i, j), ()).is_none());
        }
    }
    assert!(volume > 0. && edges.keys().all(|&(i, j)| edges.contains_key(&(j, i))));
}

#[test]
fn fruit_skin_closes_at_expansion_and_whorl_extremes() {
    for petals in [1., 12.] {
        for axial_expansion in [0.25, 4.] {
            for ovary_expansion in [0., 1e-5, 12.] {
                let p = BloomParams {
                    petals,
                    axial_expansion,
                    ovary_expansion,
                    fruit_set: 1.,
                    ..Default::default()
                };
                let e = element(&p).unwrap();
                let first = e.coords.chunks_exact(2).position(|c| c[0] == 2.);
                if ovary_expansion == 0. {
                    assert_eq!(p.fruit_load(), 0.);
                    assert!(first.is_none());
                } else {
                    assert!(p.fruit_load() > 0.);
                    assert_closed_skin(&e, first.unwrap() as u32);
                }
            }
        }
    }
}

#[test]
fn fruit_follows_the_floret_through_set_ripening_and_shedding() {
    let tree = stem(1, 1.);
    let mut p = BloomParams {
        fruit_set: 1.,
        axial_expansion: 1.6,
        ovary_expansion: 3.,
        scatter: 0.,
        stagger: 0.,
        display_phase: 0.9,
        opens: 0.85,
        lasts: 0.1,
        ..Default::default()
    };
    let e = element(&p).unwrap();
    let skin: Vec<_> = e
        .coords
        .chunks_exact(2)
        .enumerate()
        .filter(|(i, c)| c[0] == 2. && e.indices.contains(&(*i as u32)))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(skin.len(), 266);
    assert_closed_skin(&e, skin[0] as u32);
    let at = |advance: f64| place(&tree, &p, Some((0.9 + advance).rem_euclid(1.))).unwrap();
    let flower = at(0.);
    assert_eq!(flower.development, [[255, 0, 0, 255]]);
    let mixed = at(0.045);
    assert!(mixed.development[0][0] > 0 && mixed.development[0][1] > 0);
    let green = at(0.23);
    let ripe = at(0.53);
    let shed = at(0.73);
    assert_eq!(green.development, [[0, 255, 0, 255]]);
    assert_eq!(ripe.development, [[0, 255, 255, 255]]);
    let length = |inst: &Instances| {
        (inst.organ_vertex(&e, 0, *skin.last().unwrap()) - inst.position(0)).length()
    };
    assert!((length(&ripe) - e.positions[*skin.last().unwrap()].y).abs() < 1e-4);
    assert!(length(&ripe) > length(&green) && length(&ripe) > length(&shed));
    assert!(ripe.position(0).y < green.position(0).y);
    assert!(at(0.85).is_empty());
    p.season_advance = 0.53;
    assert_eq!(place(&tree, &p, None).unwrap(), ripe);
    assert_eq!(place(&tree, &p, Some(0.9)).unwrap(), flower);
    p.fruit_set = 0.;
    assert!(place(&tree, &p, None).unwrap().is_empty());
    assert!(place(&tree, &p, Some(0.9)).unwrap().development.is_empty());
}

#[test]
fn fruit_load_bends_a_cluster_and_its_pedicels_by_degree() {
    let mut tree = stem(1, 1.);
    tree.nodes[1].position = Vec3::new(1., 2., 0.);
    tree.nodes[1].radius = 0.003;
    let mut p = BloomParams {
        fruit_set: 1.,
        season_advance: 0.55,
        droop: 0.,
        stagger: 0.,
        ..raceme()
    };
    let mut previous = f32::INFINITY;
    for amount in [0.1, 0.5, 1., 2., 4.] {
        p.ovary_expansion = amount;
        let a = place(&tree, &p, None).unwrap();
        assert_eq!(a.len(), 5);
        let m = a.matrix(4);
        let tilt = m[5] / m[4];
        assert!(tilt <= previous);
        previous = tilt;
    }
    assert!(previous < 1.5);
}

/// The size and colour of every fruit of `p` on each day of a year.
fn year_of(p: &BloomParams) -> Vec<(f64, f64)> {
    let day = |d: u32| {
        fruit::develop(
            p,
            (7, unit(7, OPENING)),
            (p.opens + f64::from(d) / 365., None),
            1.,
        )
    };
    (0..365).map(day).map(|o| (o.scale, o.ripe)).collect()
}

#[test]
fn a_fruit_takes_its_own_time_to_ripen_and_to_go() {
    let mut p = BloomParams {
        fruit_set: 1.,
        ovary_expansion: 3.,
        stagger: 0.,
        lasts: 0.06,
        ..Default::default()
    };
    // As every fruit ripened before the two rows.
    let u = |d: usize| (d as f64 / 365. - 0.045) / 0.955;
    for (d, (size, colour)) in year_of(&p).into_iter().enumerate() {
        let was = smooth(u(d) / 0.45) * (1. - smooth((u(d) - 0.65) / 0.15));
        assert!((size - was).abs() < 1e-12, "day {d}");
        assert!((colour - smooth((u(d) - 0.25) / 0.25)).abs() < 1e-12);
    }
    let middle = 0.5 * p.lasts;
    for (months, stays, opens) in [
        (2., 1., 0.3),
        (5., 2., 0.3),
        (5., 6., 0.95),
        (10., 1.5, 0.8),
    ] {
        let (ripe, gone) = (months / 12., (months + stays) / 12.);
        p.opens = opens;
        p.ripen(ripe, Some(gone));
        assert!((p.ripens() - ripe - middle).abs() < 1e-9, "{months}: {p:?}");
        let year = year_of(&p);
        let at = |t: f64| year[((t + middle) * 365.) as usize];
        assert!(
            at(ripe).0 > 0.99 && at(ripe).1 > 0.99,
            "{months}: {:?}",
            at(ripe)
        );
        assert!(at(0.4 * ripe).0 < 0.9 && at(0.4 * ripe).1 < 0.5);
        assert!(at((gone + 0.01).min(1. - middle - 0.003)).0 < 1e-3);
        let days = year.iter().zip(year.iter().cycle().skip(1));
        let step = days.map(|(a, b)| (a.0 - b.0).abs()).fold(0., f64::max);
        assert!(step < 0.25, "{months}: {step} in a day");
        assert!((p.falls() - gone - middle).abs() < 1e-9 && p.hangs_ripe(ripe));
        assert!(!p.hangs_ripe(0.5 * ripe) && !p.hangs_ripe(gone));
    }
    // With flowers that open one after the other the last fruit falls in time.
    let mut q = p;
    (q.lasts, q.stagger) = (0.1, 0.5);
    q.ripen(0.4, Some(0.45));
    assert!((q.falls() - 0.45 - 0.05).abs() < 1e-9 && q.hangs_ripe(0.4));
    // A month after its flower a fruit is ripe, however long it hangs.
    q.fruit_hang = 0.3;
    q.ripen(0.09, None);
    assert!(q.fruit_ripening >= 0.05 && q.hangs_ripe(0.09), "{q:?}");
    // Told to hang on for ever, it goes before the next flower.
    (p.fruit_ripening, p.fruit_hang) = (0.6, 0.95);
    assert!(year_of(&p)[364].0 < 1e-3 && year_of(&p)[0].0 == 0.);
}

#[test]
fn sessile_fruit_meets_the_flare_chord_while_green_and_ripe() {
    let mut tree = stem(1, 1.);
    let radius = 0.15;
    let seat = Vec3::new(radius, 1., 0.);
    tree.wood_blooms.push(crate::tree::WoodBloom {
        bloom: tree.blooms.pop().unwrap(),
        key: 7,
        origin: Vec3::Y,
        seat,
        outward: Vec3::new(1., 0., 0.),
        radius,
        heading: Vec3::X,
        opening: None,
        stay: None,
    });
    let mut p = BloomParams {
        fruit_set: 1.,
        pedicel: 0.,
        spread: 0.,
        petal_length: 0.02,
        stagger: 0.,
        scatter: 0.,
        ..Default::default()
    };
    // Halfway between vertices the visible facet lies inside the swept ring.
    let chord = radius * (PI / 12.).cos_fixed();
    let e = element(&p).unwrap();
    let mut skin = e
        .coords
        .chunks_exact(2)
        .enumerate()
        .filter(|(_, c)| c[0] == 2.);
    let pole = skin.next().unwrap().0;
    let tip = skin.next_back().unwrap().0;
    for (advance, ripe) in [(0.14, 0), (0.25, 0), (0.55, 255)] {
        p.season_advance = advance;
        let organs = place(&tree, &p, None).unwrap();
        assert_eq!(organs.development[0], [0, 255, ripe, 255]);
        let x = organs.organ_vertex(&e, 0, pole).x;
        assert!(
            x <= chord,
            "advance {advance}: pole {x} outside chord {chord}"
        );
        assert!(organs.organ_vertex(&e, 0, tip).x > chord);
    }
    // Beyond the ovary, a stalk retains its original attachment.
    p.pedicel = 0.04;
    let long = place(&tree, &p, None).unwrap();
    let depth = 0.30 * 0.02 * 0.02 / (0.02 + p.pedicel);
    let base = seat - tree.wood_blooms[0].outward * depth;
    assert!((long.position(0).distance(base) - p.pedicel).abs() < 1e-5);
}

#[test]
fn fruit_shoulders_neck_and_ribs_follow_differential_growth() {
    let sample = |expansion, aspect, petals| {
        let e = element(&BloomParams {
            fruit_set: 1.,
            petal_length: 0.012,
            ovary_expansion: expansion,
            axial_expansion: aspect,
            petals,
            ..Default::default()
        })
        .unwrap();
        let skin = e.coords.chunks_exact(2).position(|c| c[0] == 2.).unwrap();
        let skin = &e.positions[skin..skin + 266];
        assert_eq!(skin[0], Vec3::ZERO);
        assert!(skin[1..25].iter().all(|v| v.y < 0.));
        assert!(skin[241..265].iter().any(|v| v.y > skin[265].y));
        let ring = |i: usize| {
            skin[1 + (i - 1) * 24..1 + i * 24]
                .iter()
                .map(|v| v.x.hypot(v.z) / (0.012 * expansion))
        };
        (
            ring(3).fold(0., f64::max),
            ring(6).fold(0., f64::max) - ring(6).fold(1., f64::min),
        )
    };
    let round = sample(2.8, 0.9, 5.);
    let neck = sample(1., 1.75, 5.);
    let pod = sample(3., 2.35, 5.);
    assert!(neck.0 < round.0 * 0.4);
    assert!(pod.1 > 0.25 && round.1 < 0.1);
    for petals in [4.99999, 5.00001] {
        assert!((sample(3., 2.35, petals).1 - pod.1).abs() < 1e-5);
    }
}

#[test]
fn fruit_load_buckles_upright_stalks_in_their_own_plane() {
    assert_eq!(fruit::sag(Vec3::Y, 0., 5), Vec3::Y);
    let light = fruit::sag(Vec3::Y, 0.01, 5);
    let heavy = fruit::sag(Vec3::Y, 0.2, 5);
    assert!(light.y > 0. && light.y < 1. && heavy.y < -0.9);
    assert_ne!(heavy, fruit::sag(Vec3::Y, 0.2, 7));
}

#[test]
fn fruit_on_short_wood_stalks_hangs_clear_of_the_limb() {
    let mut tree = stem(1, 1.);
    let radius = 0.15;
    tree.wood_blooms.push(crate::tree::WoodBloom {
        bloom: tree.blooms.pop().unwrap(),
        key: 7,
        origin: Vec3::Y,
        seat: Vec3::new(radius, 1., 0.),
        outward: Vec3::new(1., 0., 0.),
        radius,
        heading: Vec3::X,
        opening: None,
        stay: None,
    });
    let p = BloomParams {
        fruit_set: 1.,
        pedicel: 0.023,
        spread: 9.,
        petal_length: 0.0126,
        ovary_expansion: 3.65,
        axial_expansion: 2.35,
        season_advance: 0.55,
        scatter: 0.,
        ..Default::default()
    };
    let placed = place(&tree, &p, None).unwrap();
    let m = placed.matrix(0);
    assert!(m[5] < -0.7 && m[4] > 0.4);
    let e = element(&p).unwrap();
    let skin = |v: &usize| e.coords[2 * v] == 2.;
    for v in e.indices.iter().map(|v| *v as usize).filter(skin) {
        assert!(placed.organ_vertex(&e, 0, v).x >= radius);
    }
}

#[test]
fn maturing_fruit_keeps_a_closed_skin_inside_the_fused_floret() {
    for corolla_fusion in [0.05, 0.5, 0.9999, 1.] {
        let p = BloomParams {
            corolla_fusion,
            bilateral_symmetry: 1.,
            lower_lip_scale: 0.75,
            petal_notch: 0.1,
            fruit_set: 1.,
            stamens: 2.,
            ..Default::default()
        };
        let e = element(&p).unwrap();
        let skin = e.coords.chunks_exact(2).position(|c| c[0] == 2.).unwrap();
        assert_closed_skin(&e, skin as u32);
        assert!(e.coords[..skin * 2]
            .chunks_exact(2)
            .any(|c| c[0] == corolla_fusion as f32));
        e.validate().unwrap();
    }
}

/// Every level draws the calyx, closed under the petals: it is darker than
/// they are, and a level without it stood 8 % too bright in a cherry's crown.
#[test]
fn every_level_closes_its_calyx_under_the_petals() {
    let cherry = crate::presets::Preset::YoshinoCherry.parameters().bloom;
    let fused = BloomParams {
        corolla_fusion: 0.7,
        ..cherry
    };
    for shape in [cherry, fused] {
        let e = element(&shape).unwrap();
        for l in &e.levels[RACHIS_LEVELS..] {
            let drawn = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
            let ring = |i: &u32| {
                let at = &e.coords[2 * *i as usize..][..2];
                (at[0] == PEDICEL).then(|| at[1] as u32 / SIDES)
            };
            let has = |wanted| drawn.iter().filter_map(ring).any(|r| r == wanted);
            // Its foot, its brim and the point that closes it.
            assert!(
                [RINGS, RINGS + 3, RINGS + 5].map(has).iter().all(|h| *h),
                "{l:?}"
            );
        }
    }
}

/// A flower with no stalk has no calyx, which would lie flat under it.
#[test]
fn a_sessile_flower_draws_no_calyx() {
    let calyx = |pedicel| {
        let p = BloomParams {
            pedicel,
            ..Default::default()
        };
        let e = element(&p).unwrap();
        let past = |i: &u32| {
            let at = &e.coords[2 * *i as usize..][..2];
            at[0] == PEDICEL && at[1] >= (RINGS * SIDES) as f32
        };
        e.level_indices.iter().any(past)
    };
    assert!(!calyx(0.) && calyx(0.01));
}
