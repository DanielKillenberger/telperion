//! What a tree's leaves were laid by before it was cut. They unfolded in spring
//! on the whole tree, so for the rest of that year what stays of them stands
//! where it stood, as large as it was. The next year's leaves unfold on what is
//! left, and this is forgotten.
use super::arena::Arena;
use super::convert::{LimbWood, BEHIND_FACE};
use super::light::LightField;
use super::pass2::collect_sagged_light_deposits;
use super::rng::{norm, sub, V3};
use super::sag::{hung, SaggedPose};
use super::traits::{ModelConstants, Traits};
use super::trim::TwigEnd;
use super::twigs::{bearing, crown_reach, Limb, SegSpan};
use crate::math::Vec3;
use crate::pipeline::surface::Paths;
use crate::tree::{Node, Tree};
use crate::Result;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct Unfolded {
    /// Where the leaf hung that shaded the rest, in m² at each place.
    pub leaf: Vec<(V3, f64)>,
    /// Half the crown's width, in metres, which its twigs' lengths go by.
    pub reach: f64,
    /// By how much the limbs that bear twigs bear more than their own leaf, for
    /// those too thick and shaded to bear any, as `Bearers` has it; and whether
    /// all are such.
    pub spread: f64,
    pub spread_whole: f64,
    pub all: bool,
    /// The limbs a cut met, by key.
    pub limbs: Vec<Uncut>,
    /// What the leaf each limb of the tree held up bends it by, by key.
    pub hung: Vec<Hung>,
}

/// What the leaf a limb held up, with all it bore, bends it by: the arm it hung
/// on, in kilogram metres, and the limb's length. Out of full leaf wood stands
/// higher by the leaf that is not there, and it keeps so until the next year,
/// whatever a cut took. And the limb's order: one that is given the lead keeps
/// the twigs it has until then.
#[derive(Debug, Clone, Copy)]
pub struct Hung {
    pub key: u64,
    pub lever: [f32; 3],
    pub length: f32,
    pub order: u8,
}

/// A limb before a cut of this year met it or what it bore.
#[derive(Debug, Clone)]
pub struct Uncut {
    pub limb: Limb,
    /// The leaf it had, less than the limb's where an earlier year took some.
    pub leaf: f64,
    /// Its drawn chord, way and side, where its level flank stood at birth and
    /// had turned to since, and its joints from the one it stands on.
    pub span: SegSpan,
    pub heading: V3,
    pub side: V3,
    pub flank: (f64, f64),
    pub joints: Vec<V3>,
    /// The joints its shoot went on through past its tip.
    pub onward: Vec<V3>,
    /// Its radius at the last, and whether that was a cut face already.
    pub radius: f64,
    pub sawn: bool,
    /// Where cuts of earlier years had ended its twigs.
    pub held: Vec<TwigEnd>,
}

fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

fn to_zup(p: Vec3) -> V3 {
    [p.x, -p.z, p.y]
}

impl Uncut {
    /// How far from its foot each of its joints stands, in metres.
    pub(super) fn stations(&self) -> impl Iterator<Item = f64> + '_ {
        let along = |&joint: &V3| norm(sub(joint, self.span.p0));
        self.joints[1..].iter().map(along)
    }

    /// How far from its foot the joint stands that is nearest to the `share` of
    /// its length, in metres, or on a limb with a face the next one down that is
    /// clear of it.
    pub(super) fn joint(&self, share: f64) -> f64 {
        let (at, _) = self.span.sample(share, self.heading);
        let to = |a: V3, b: V3| norm(sub(a, b));
        let near = |a: &&V3, b: &&V3| to(**a, at).total_cmp(&to(**b, at));
        let joint =
            (1..self.joints.len()).min_by(|&a, &b| near(&&self.joints[a], &&self.joints[b]));
        let clear = |&at: &usize| {
            !self.sawn
                || to(self.joints[at], self.span.p1) >= BEHIND_FACE * self.radius * (1.0 - 1e-9)
        };
        let joint = joint.and_then(|joint| (1..=joint).rev().find(clear));
        joint.map_or(0.0, |joint| to(self.joints[joint], self.span.p0))
    }

    /// The limb as a tree of its own, and its last node.
    pub(super) fn tree(&self) -> (Tree, u32) {
        let mut tree = Tree::default();
        for (at, &p) in self.joints.iter().enumerate() {
            let mut node = Node::root();
            node.position = to_yup(p);
            node.parent = at.checked_sub(1).map(|on| on as u32);
            node.radius = self.radius;
            tree.nodes.push(node);
        }
        let last = tree.nodes.len() as u32 - 1;
        (tree, last)
    }
}

/// The leaves of a tree a cut has begun on: how they hung before it, and how
/// they hang now.
pub(super) struct Leaves<'a> {
    pub first: Arc<Unfolded>,
    pub pose: &'a SaggedPose,
    pub light: &'a LightField,
    pub traits: &'a Traits,
}

impl Arena {
    /// How the leaves hung before this year's cuts, where there were any.
    pub(super) fn uncut(&self) -> Option<&Unfolded> {
        self.unfolded.as_deref().filter(|_| super::CUTS)
    }
}

impl Unfolded {
    /// The leaves of `arena` as they hang, drawn on `limbs`.
    pub(super) fn on(
        arena: &Arena,
        limbs: &LimbWood,
        pose: &SaggedPose,
        light: &LightField,
        traits: &Traits,
    ) -> Result<Self> {
        let mut leaf = Vec::new();
        let span = |i: usize| limbs.spans[i].as_ref().map(|s| (s.p0, s.p1));
        let laws = ModelConstants::default();
        collect_sagged_light_deposits(arena, &span, traits, &laws, 1.0, &mut leaf);
        let bearers = bearing(arena, light, traits)?;
        Ok(Self {
            leaf,
            reach: crown_reach(&arena.segs, pose),
            spread: bearers.spread,
            spread_whole: bearers.spread_whole,
            all: bearers.all,
            limbs: Vec::new(),
            hung: hung(arena, traits)?,
        })
    }

    pub(super) fn limb(&self, key: u64) -> Option<&Uncut> {
        let at = self.limbs.binary_search_by_key(&key, |l| l.limb.key);
        at.ok().map(|at| &self.limbs[at])
    }

    pub(super) fn hung(&self, key: u64) -> Option<&Hung> {
        let at = self.hung.binary_search_by_key(&key, |h| h.key);
        at.ok().map(|at| &self.hung[at])
    }

    /// The bytes it holds beyond its own.
    pub(super) fn held(&self) -> usize {
        let limb =
            |l: &Uncut| size_of_val(&*l.joints) + size_of_val(&*l.onward) + size_of_val(&*l.held);
        let limbs = self.limbs.iter().map(limb).sum::<usize>();
        let whole = size_of_val(&*self.leaf) + size_of_val(&*self.hung);
        whole + size_of_val(&*self.limbs) + limbs
    }
}

impl Leaves<'_> {
    /// `first` with the limbs of `arena`, drawn as `limbs`, that a cut has
    /// `met` now for the first time.
    pub fn noted(
        &self,
        arena: &Arena,
        limbs: &LimbWood,
        met: &dyn Fn(usize) -> bool,
    ) -> Result<Arc<Unfolded>> {
        let mut first = self.first.clone();
        let mut paths = None;
        for bearer in bearing(arena, self.light, self.traits)?.limbs {
            let (i, limb) = (bearer.seg, bearer.limb);
            let Some(span) = limbs.spans[i].filter(|_| met(i)) else {
                continue;
            };
            let at = first.limbs.binary_search_by_key(&limb.key, |l| l.limb.key);
            let Err(at) = at else { continue };
            let nodes = &limbs.tree.nodes;
            let (from, last) = (limbs.first[i] as usize, limbs.tip[i] as usize);
            let foot = nodes[from].parent.map_or(from, |foot| foot as usize);
            let joints = std::iter::once(foot).chain(from..=last);
            if paths.is_none() {
                paths = Some(Paths::of(&limbs.tree)?);
            }
            let paths = paths.as_ref().unwrap();
            let run = paths.path(paths.run_of(last));
            let past = run
                .iter()
                .rposition(|&n| n == last)
                .map_or(run.len(), |k| k + 1);
            let onward = run[past..].iter().map(|&n| to_zup(nodes[n].position));
            let s = &arena.segs[i];
            let uncut = Uncut {
                limb,
                leaf: bearer.leaf,
                span,
                heading: self.pose.headings[i],
                side: self.pose.sides[i],
                flank: (s.flank_at_birth(), s.flank_turned()),
                joints: joints.map(|n| to_zup(nodes[n].position)).collect(),
                onward: onward.collect(),
                radius: nodes[last].radius,
                sawn: limbs.faces.contains(&(last as u32)),
                held: arena.seg_twig_ends(i).to_vec(),
            };
            Arc::make_mut(&mut first).limbs.insert(at, uncut);
        }
        Ok(first)
    }
}
