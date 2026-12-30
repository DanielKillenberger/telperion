//! Dead limbs drawn on the living wood that bears them.
use super::{worn, DeadPiece, Turned, JOINT_M, UNCUT};
use crate::math::{sort_by, Vec3};
use crate::pipeline::grow::arena::Arena;
use crate::pipeline::grow::convert::{codominance, seg_steps, to_yup, to_zup, LimbWood};
use crate::pipeline::grow::rings::Outline;
use crate::pipeline::grow::rng::{add, norm, scale, sub, V3};
use crate::pipeline::grow::sag::SaggedPose;
use crate::pipeline::grow::setting::Placed;
use crate::pipeline::grow::solid::Solid;
use crate::pipeline::grow::traits::Traits;
use crate::pipeline::grow::twigs::SegSpan;
use crate::pipeline::SLIVER_M;
use crate::tree::{Before, BudFate, CutPlace, Drawn, Node, NodeIdentity, NodeKind, Seen, Tree};
use crate::{Error, Result};
use std::collections::BTreeMap;

/// Where a cut ends a piece: the share of it, the plane it goes along, and how
/// the limb was drawn there.
pub(in crate::pipeline::grow) type Met = (f64, (V3, f64), Drawn);

/// Where the living limbs were drawn: by segment, its chord and its nodes.
pub(in crate::pipeline::grow) struct Living<'a> {
    pub pose: &'a SaggedPose,
    pub spans: &'a [Option<SegSpan>],
    pub first: &'a [u32],
    pub tip: &'a [u32],
}

/// A dead limb's piece where it stands.
#[derive(Clone, Copy)]
pub(in crate::pipeline::grow) struct Standing {
    /// The living segment its limb hangs on.
    pub root: u32,
    /// Its foot and its whole way, and how much of that is left.
    pub foot: V3,
    pub way: V3,
    pub share: f64,
    turned: Turned,
}

impl Living<'_> {
    /// Where the arena's dead limbs stand once wood of the radius `gone` has
    /// worn from each: nothing for a piece that fell.
    pub fn standing(
        &self,
        dead: &[DeadPiece],
        gone: impl Fn(&DeadPiece) -> f64,
    ) -> Result<Vec<Option<Standing>>> {
        let mut out: Vec<Option<Standing>> = Vec::new();
        out.try_reserve_exact(dead.len())
            .map_err(|_| Error::Memory {
                store: "dead limbs",
                needed: size_of_val(dead) as u64,
            })?;
        for p in dead {
            let bearer = match p.on_dead {
                true => out[p.on as usize]
                    .filter(|b| f64::from(p.at) <= b.share)
                    .map(|b| (b.root, add(b.foot, scale(b.way, p.at.into())))),
                false => self.spans[p.on as usize].as_ref().map(|s| {
                    let at = (f64::from(p.at) / s.end).min(1.0);
                    (p.on, add(s.p0, scale(sub(s.p1, s.p0), at)))
                }),
            };
            let share = p.standing(gone(p));
            out.push(bearer.and_then(|(root, on)| {
                let i = root as usize;
                let turned = Turned::of(self.pose.headings[i], self.pose.sides[i]);
                let way = turned.out(p.way);
                let left = share * p.length();
                (left >= SLIVER_M).then(|| Standing {
                    root,
                    foot: add(on, turned.out(p.off)),
                    way,
                    share,
                    turned,
                })
            }));
        }
        Ok(out)
    }

    /// The node of living segment `i` nearest to `p`.
    fn joint(&self, tree: &Tree, i: usize, p: Vec3) -> u32 {
        nearest(tree, self.first[i]..self.tip[i] + 1, p)
    }
}

/// The living limbs a cut finds, and what sets them where they are drawn.
pub(in crate::pipeline::grow) type Found<'a> =
    (&'a SaggedPose, &'a LimbWood, &'a Placed<'a>, &'a Before);

/// Where pieces of dead wood go into `region`, by the key of each, as the tree
/// is drawn in summer.
pub(in crate::pipeline::grow) fn meets(
    arena: &Arena,
    (pose, limbs, placed, stood): Found,
    (region, outline): (&Solid, &dyn Outline),
    (age, traits): (u32, &Traits),
) -> Result<BTreeMap<u64, Met>> {
    let living = Living {
        pose,
        spans: &limbs.spans,
        first: &limbs.first,
        tip: &limbs.tip,
    };
    let years_per_cm = traits.dead_wood_years_per_cm;
    let gone = |p: &DeadPiece| worn(f64::from(age - p.year) + 1.0, years_per_cm);
    let stand = living.standing(&arena.dead, gone)?;
    let place = |at: &Standing, share: f64| {
        let on = add(at.foot, scale(at.way, share));
        placed.place(at.root as usize, on)
    };
    // A drawn limb is rounded between its joints, by less than it is long.
    let near = |at: &Option<Standing>| {
        at.as_ref().is_some_and(|at| {
            let reach = norm(at.way) * placed.scale() + placed.slack();
            !region.clears(&[place(at, 0.0), place(at, at.share)], reach)
        })
    };
    let near: Vec<bool> = stand.iter().map(near).collect();
    if !near.contains(&true) {
        return Ok(BTreeMap::new());
    }
    let (mut drawn, mut owners) = (limbs.clone(), Vec::new());
    let when = (age, 1.0);
    lay(
        &mut drawn.tree,
        arena,
        &living,
        when,
        years_per_cm,
        Some(&mut owners),
    )?;
    let tree = drawn.settled(arena, (age, traits), placed.setting(), stood)?;
    let piece = |node: usize| (owners[node].0 as usize).checked_sub(arena.segs.len());
    let on = |&node: &u32| piece(node as usize).is_some_and(|k| near.get(k) == Some(&true));
    let nodes: Vec<u32> = (0..owners.len() as u32).filter(on).collect();
    // At a joint too it ends its piece a sliver short: what stands there is gone.
    let ended = |k: usize, share: f64| {
        let short = 1.0 - 1.01 * SLIVER_M / arena.dead[k].length();
        let share = share.clamp(0.0, if short > 0.5 { short } else { 1.0 });
        let on = place(stand[k].as_ref()?, share);
        Some((k, share, on, region.nearest_face(on)))
    };
    let Some(into) = outline.entered(&tree, &nodes)? else {
        // Undrawn wood is as straight as its pieces.
        let straight = |(k, at): (usize, &Option<Standing>)| {
            let at = at.as_ref()?;
            let ends = [place(at, 0.0), place(at, at.share)];
            let spare = SLIVER_M * placed.scale();
            let share = region.first_entered(ends[0], ends[1], spare)?;
            let (k, share, _, plane) = ended(k, share * at.share)?;
            Some((arena.dead[k].key, (share, plane, Drawn::default())))
        };
        return Ok(stand.iter().enumerate().filter_map(straight).collect());
    };
    let along = |(node, on_way): (u32, f64)| {
        let at = node as usize;
        let k = piece(at).filter(|&k| k < arena.dead.len())?;
        let below = owners[at - 1];
        let from = if below.0 == owners[at].0 {
            below.1
        } else {
            0.0
        };
        let end = ended(k, from + (owners[at].1 - from) * on_way)?;
        let place = CutPlace {
            node,
            share: on_way,
            wood: to_yup(end.2),
            normal: to_yup(end.3 .0),
        };
        Some((end, place))
    };
    let (ends, places): (Vec<_>, Vec<_>) = into.into_iter().filter_map(along).unzip();
    let shown = outline.seen(&tree, &places)?;
    let met = |(((k, share, _, plane), place), seen): ((_, &CutPlace), Seen)| {
        let p: &DeadPiece = &arena.dead[k];
        let own = f64::from(p.radius) + f64::from(p.tip - p.radius) * share;
        let aside = seen.middle - place.wood;
        let drawn = Drawn {
            girth: seen.radius / (own * placed.scale()),
            aside: [aside.x, aside.y, aside.z],
        };
        let plane = seen.plane.map_or(plane, |p| (to_zup(p.normal), p.offset));
        (p.key, (share, plane, drawn))
    };
    Ok(ends.into_iter().zip(&places).zip(shown).map(met).collect())
}

fn nearest(tree: &Tree, nodes: std::ops::Range<u32>, p: Vec3) -> u32 {
    let far = |&n: &u32| {
        let away = tree.nodes[n as usize].position - p;
        away.dot(away)
    };
    nodes
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .expect("a piece has nodes")
}

/// The pieces of the dead limbs that go on from the end of the piece before
/// them, as the widest of those that stand there.
pub(super) fn goes_on(dead: &[DeadPiece]) -> Vec<bool> {
    let ends = |p: &DeadPiece| {
        let on = &dead[p.on as usize];
        f64::from(1.0 - p.at) * on.length() <= JOINT_M && on.saw == UNCUT
    };
    let mut widest = vec![u32::MAX; dead.len()];
    for (k, p) in dead
        .iter()
        .enumerate()
        .filter(|(_, p)| p.on_dead && ends(p))
    {
        let best = &mut widest[p.on as usize];
        if *best == u32::MAX || p.radius > dead[*best as usize].radius {
            *best = k as u32;
        }
    }
    let on = |(k, p): (usize, &DeadPiece)| p.on_dead && widest[p.on as usize] == k as u32;
    dead.iter().enumerate().map(on).collect()
}

/// Draws one piece, node by node.
struct Pen<'a> {
    tree: &'a mut Tree,
    /// The last node drawn.
    on: u32,
    key: u64,
    frame: [f32; 6],
    /// Its own run's first node and girth.
    run: (u32, f64),
    /// How far its first node parts a fork, where it opens a run on dead wood.
    parts: Option<f64>,
    opens: bool,
    owners: Option<&'a mut Vec<(u32, f64)>>,
    /// What wood it is, to `owners`.
    wood: u32,
}

impl Pen<'_> {
    /// Draws a node the share `f` along the piece, `metres` past the one before.
    fn node(
        &mut self,
        position: Vec3,
        [radius, start]: [f64; 2],
        name: u64,
        (f, metres): (f64, f64),
    ) {
        let mut node = Node::root();
        let key = self.key.wrapping_add(name);
        node.identity = NodeIdentity::lineage(key);
        (node.position, node.parent) = (position, Some(self.on));
        (node.radius, node.start_radius) = (radius, start);
        (node.branch, node.base_radius) = self.run;
        node.dead = true;
        if radius < 0.05 * self.tree.nodes[0].radius {
            node.kind = NodeKind::Branch;
        }
        node.shoot.bud_fate = BudFate::Terminal;
        if self.opens {
            node.shoot.bud_fate = BudFate::Lateral;
            node.codominant = self.parts;
        }
        self.on = self.tree.nodes.len() as u32;
        self.tree.nodes.push(node);
        self.tree.frames.push(self.frame);
        self.tree.keys.push(key as u32);
        self.tree.grown.push(metres);
        if let Some(owners) = &mut self.owners {
            owners.push((self.wood, f));
        }
    }
}

/// The names of a piece's nodes that no other piece stands at.
const FOOT: u64 = 0;
const END: u64 = 1;
const MIDDLE: u64 = 2;

/// Where a piece stands on another: that one, how far along it, and the piece's
/// own key.
type Seat = (u32, f64, u64);

/// Where along a piece its nodes stand, each with a name it keeps while others
/// come and go: where others stand on it, `seats`, its middle if it is long, and
/// where it ends.
fn stations(seats: &[Seat], length: f64, share: f64) -> Vec<(f64, u64)> {
    let mut at: Vec<(f64, u64)> = seats.iter().map(|s| (s.1, s.2)).collect();
    let halfway = at.iter().any(|&(t, _)| (t - 0.5).abs() < 0.25);
    if seg_steps(length, false) == 2 && !halfway && share > 0.5 {
        at.push((0.5, MIDDLE));
    }
    sort_by(&mut at, |a, b| a.0.total_cmp(&b.0));
    let mut before = 0.0;
    at.retain(|&(t, _)| {
        let apart = (t - before) * length > JOINT_M && (share - t) * length > JOINT_M;
        if apart {
            before = t;
        }
        apart
    });
    at.push((share, END));
    at
}

/// Lays the dead limbs that stand onto `tree`, in grower metres, `passed` of
/// the year `age` being gone. `owners` hears whose each node is
/// (`tree_with_owners`).
pub(in crate::pipeline::grow) fn lay(
    tree: &mut Tree,
    arena: &Arena,
    living: &Living,
    (age, passed): (u32, f64),
    years_per_cm: f64,
    mut owners: Option<&mut Vec<(u32, f64)>>,
) -> Result<()> {
    let dead = &arena.dead;
    if dead.is_empty() || years_per_cm <= 0.0 {
        return Ok(());
    }
    if let Some(owners) = &mut owners {
        owners.resize(tree.nodes.len(), (u32::MAX, 0.0));
    }
    let gone = |p: &DeadPiece| worn(f64::from(age - p.year) + passed, years_per_cm);
    let stand = living.standing(dead, gone)?;
    let goes_on = goes_on(dead);
    let standing = dead.iter().zip(&stand).filter(|(_, at)| at.is_some());
    let mut seats: Vec<Seat> = standing
        .filter(|(p, _)| p.on_dead)
        .map(|(p, _)| (p.on, p.at.into(), p.key))
        .collect();
    sort_by(&mut seats, |a, b| a.0.cmp(&b.0));
    let mut laid = vec![0..0; dead.len()];
    for (k, (p, at)) in dead.iter().zip(&stand).enumerate() {
        let Some(at) = at else { continue };
        let (foot, way) = (to_yup(at.foot), to_yup(at.way));
        let on = match p.on_dead {
            true => nearest(tree, laid[p.on as usize].clone(), foot),
            false => living.joint(tree, p.on as usize, foot),
        };
        let [h, s] = [way.normalized(), to_yup(at.turned.out(p.side))];
        let r = f64::from(p.radius);
        let bearer = &tree.nodes[on as usize];
        let (bearer_r, first) = (bearer.radius, tree.nodes.len() as u32);
        let mut pen = Pen {
            on,
            key: p.key,
            frame: [h.x, h.y, h.z, s.x, s.y, s.z].map(|x| x as f32),
            run: match goes_on[k] {
                true => (bearer.branch, bearer.base_radius),
                false => (first, r),
            },
            parts: codominance(r, bearer_r).filter(|_| p.on_dead),
            opens: !goes_on[k],
            owners: owners.as_deref_mut(),
            wood: (arena.segs.len() + k) as u32,
            tree,
        };
        if !p.on_dead {
            // The living limb gets no ring for it: its joint is a foot on the
            // limb's own axis, as wide as the limb. A cane has its own.
            let cane = p.off != [0.0; 3];
            let wide = if cane { r } else { bearer_r.max(r) };
            pen.node(foot, [wide; 2], FOOT, (0.0, 0.0));
        }
        let from = seats.partition_point(|s| s.0 < k as u32);
        let to = seats.partition_point(|s| s.0 <= k as u32);
        let (length, mut before) = (way.length(), 0.0);
        let mut below = if goes_on[k] { bearer_r } else { r };
        for (f, name) in stations(&seats[from..to], length, at.share) {
            let radius = r + (f64::from(p.tip) - r) * f;
            let radii = [radius, below.max(radius)];
            pen.node(foot + way * f, radii, name, (f, (f - before) * length));
            pen.opens = false;
            (before, below) = (f, radius);
        }
        if p.saw != UNCUT && at.share == 1.0 {
            let end = tree.nodes.len() as u32 - 1;
            tree.nodes[end as usize].cut = true;
            let stroke = &arena.saws[p.saw as usize];
            tree.faces.push(arena.dead_face(k, stroke, end));
        }
        laid[k] = first + u32::from(!p.on_dead)..tree.nodes.len() as u32;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_keeps_its_name_when_the_limb_beside_it_falls() {
        let (low, high) = ((0, 0.3, 77), (0, 0.6, 99));
        let both = stations(&[low, high], 1.0, 1.0);
        assert_eq!(both, [(0.3, 77), (0.6, 99), (1.0, END)]);
        assert_eq!(stations(&[high], 1.0, 0.9), [(0.6, 99), (0.9, END)]);
        assert_eq!(stations(&[], 0.01, 0.4), [(0.4, END)]);
    }
}
