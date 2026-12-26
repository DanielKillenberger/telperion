//! The whole tree as plain meshes from coarse to fine, for a consumer that
//! draws thousands of them (docs/pipeline.md, "Steps").
//!
//! A step draws leaves, flowers and thin twigs in groups of one size. Each
//! group is this tree's own: one leaf stands in the group's place with its
//! directions and spread, and one of its twigs with the width of them all.
//! What a step covers, and how much of that is wood no leaf hides, are then
//! solved to what the tree itself shows, so a far crown is neither thinner nor
//! lower nor darker than a near one.
use crate::{
    math::{Transcendental, Vec3},
    mesh,
    surface::{BarkAges, Curve},
    Error, Result,
};
use std::f64::consts::SQRT_2;

mod boxes;
mod cover;
mod crown;
mod facing;
mod far;
mod fit;
mod levels;
mod parts;
mod solid;
mod spread;
mod wood;

use cover::Cover;
use crown::{Crown, Pieces};
pub use levels::{crown_levels, CrownLevel, CrownLevels, CrownPiece, CrownRequest};
use wood::{Gather, Wood};

/// The finest groups wanted, in metres; zero for all the steps there are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepsRequest {
    pub finest: f64,
}

impl Default for StepsRequest {
    /// Groups of 0.2 m, six pixels wide some 50 m away in a usual view.
    fn default() -> Self {
        Self { finest: 0.2 }
    }
}

/// One whole tree at one step of detail.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Step {
    /// The size of its groups in metres: nothing it draws lies farther than
    /// this from where the tree has it.
    pub error: f64,
    /// Whether its groups are wider than an eighth of the tree.
    pub far: bool,
    pub foliage: StepFoliage,
    pub wood: StepWood,
}

/// The leaves of a step, then its flowers.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StepFoliage {
    pub positions: Vec<f32>,
    /// Four snorm8 a vertex. The last is the share of the sun that comes
    /// through the group its piece stands for, met from behind.
    pub normals: Vec<i8>,
    pub indices: Vec<u32>,
    /// Two floats a vertex, its place on the leaf or the flower
    /// (`Element::coords`).
    pub coords: Vec<f32>,
    /// The leaf, or the flower, each vertex stands for.
    pub placements: Vec<u32>,
    pub sky_visibility: Vec<u8>,
    /// The first vertex that is a flower's.
    pub flowers: usize,
}

/// The wood of a step, its thinnest twigs gathered into fewer.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StepWood {
    pub positions: Vec<f32>,
    /// Four snorm8 a vertex, the last always 1.
    pub normals: Vec<i8>,
    pub indices: Vec<u32>,
    /// Two unorm8 a vertex, its shares of mature bark and of young shoot,
    /// read at the radius the tree's own wood has there (`BarkAges::codes`).
    pub bark_ages: Vec<u8>,
    pub sky_visibility: Vec<u8>,
}

/// The wood of a tree so near that its leaves are drawn one by one, but for
/// its limbs: those are drawn from its own surface, which wears the bark.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Twigs {
    /// The size of its groups in metres.
    pub error: f64,
    /// The radius in metres below which wood is a twig's.
    pub under: f64,
    pub wood: StepWood,
}

fn push(out: &mut Vec<f32>, p: Vec3) {
    out.extend([p.x as f32, p.y as f32, p.z as f32]);
}

fn push_normal(out: &mut Vec<i8>, n: Vec3, lit: f64) {
    let code = |v: f64| (v * 127.0).round() as i8;
    out.extend([code(n.x), code(n.y), code(n.z), code(lit)]);
}

/// Sizes are this many metres, and each half as wide as the second before it:
/// halving each would draw a third more on average.
fn size(rung: i32) -> f64 {
    let odd = [1.0, SQRT_2][rung.rem_euclid(2) as usize];
    0.1 * odd * 2.0f64.powi(rung.div_euclid(2))
}
/// Up to this share of the tree across thousands of groups draw it, each with
/// the face of its largest leaf; the steps past it are `Tree::far`'s.
const COARSEST: f64 = 1.0 / 8.0;
/// Wood joins the groups where it is thinner than this share of a group in
/// radius: one pixel across where a group is six.
const THIN: f64 = 1.0 / 12.0;
/// How far thicker wood may stray, as a share of a group: a quarter of
/// such a pixel.
const STRAY: f64 = 1.0 / 24.0;
/// The groups of twigs beside a tree's own leaves, in metres.
const NEAR: f64 = 0.025;
/// The radius in metres below which the bark's relief is too small to miss.
const LIMB: f64 = 0.01;

type Placed<'a> = (&'a crate::foliage::Element, &'a crate::foliage::Instances);

fn crowns<'a>(leaves: Option<Placed<'a>>, flowers: Option<Placed<'a>>) -> [Option<Crown<'a>>; 2] {
    let leaves = leaves.and_then(|(e, i)| Crown::new(e, i, 0));
    let flowers = flowers.and_then(|(e, i)| Crown::new(e, i, super::foliage::RACHIS));
    [leaves, flowers]
}

/// The steps of a grown tree, coarsest first.
pub(super) fn build(
    curve: &Curve,
    leaves: Option<Placed>,
    organ: Option<&mesh::Foliage>,
    ages: BarkAges,
    request: StepsRequest,
) -> Result<Vec<Step>> {
    if !request.finest.is_finite() || request.finest < 0.0 {
        return Err(Error::InvalidInput("steps finest size"));
    }
    let flowers = organ.map(|o| (&o.element, &o.instances));
    let crowns = crowns(leaves, flowers);
    let tree = Tree::new(curve, crowns, ages)?;
    let mut rung = 0;
    while size(rung + 1) <= tree.across * COARSEST {
        rung += 1;
    }
    let coarsest = rung;
    let mut steps = Vec::new();
    let mut fine = false;
    let (mut widths, mut first) = ([1.0; 2], None);
    while !fine && (steps.is_empty() || size(rung) >= request.finest) {
        let step;
        (step, fine) = tree.step(size(rung), &mut widths);
        first.get_or_insert(widths);
        steps.push(step);
        rung -= 1;
    }
    let mut all = tree.far(coarsest, first.unwrap_or(widths));
    all.extend(steps);
    Ok(all)
}

/// The twigs of a grown tree for a view from close by.
pub(super) fn twigs(curve: &Curve, ages: BarkAges) -> Result<Twigs> {
    let tree = Tree::new(curve, [None, None], ages)?;
    let (wood, tubes) = tree.wood(
        NEAR,
        Gather {
            size: NEAR,
            parted: true,
            tips: true,
        },
    );
    let wide = tree.twigs(&wood, &tubes);
    Ok(Twigs {
        error: NEAR,
        under: LIMB,
        wood: wood.mesh(wide, ages, LIMB),
    })
}

/// The grown tree and what it covers, which every step is held to.
struct Tree<'a> {
    curve: &'a Curve,
    crowns: [Option<Crown<'a>>; 2],
    ages: BarkAges,
    /// Its longest side in metres.
    across: f64,
    empty: Cover,
    /// The samples its wood alone covers, all of it covers, and those at
    /// which its wood is seen between the leaves.
    bare: f64,
    whole: f64,
    seen: f64,
}

impl<'a> Tree<'a> {
    fn new(curve: &'a Curve, crowns: [Option<Crown<'a>>; 2], ages: BarkAges) -> Result<Self> {
        let wood = curve.bounds().map(|b| [b.min, b.max]);
        let leaves = crowns.iter().flatten().flat_map(Crown::middles);
        let (low, high) = boxes::extent(wood.into_iter().flatten().chain(leaves));
        if !(high - low).is_finite() || high.y < low.y {
            return Err(Error::InvalidInput("steps of a tree with no wood or leaf"));
        }
        let (middle, sides) = (low.lerp(high, 0.5), high - low);
        // From any side, and a little over for the leaves at the edge.
        let round = (sides.x * sides.x + sides.z * sides.z).sqrt();
        // Off the axes, in case the tree stands in rows along them.
        let empty = Cover::new(middle, 0.55 * round.max(sides.y), 0.25, cover::CLOSE);
        let mut cover = empty.clone();
        wood::cover_whole(curve, &mut cover);
        let bare = cover.area();
        crowns.iter().flatten().for_each(|c| c.cover(&mut cover));
        Ok(Self {
            curve,
            crowns,
            ages,
            across: sides.x.max(sides.y).max(sides.z),
            empty,
            bare,
            whole: cover.area(),
            seen: cover.bare(),
        })
    }

    /// Its wood for groups of `size`, its twigs gathered as `gather` says, and
    /// what the tubes of it cover.
    fn wood(&self, size: f64, gather: Gather) -> (Wood<'_>, Cover) {
        let wood = Wood::new(self.curve, size * THIN, size * STRAY, gather);
        let mut cover = self.empty.clone();
        wood.cover_tubes(&mut cover);
        (wood, cover)
    }

    /// How much wider than their own the twigs of `wood` are to be, for it to
    /// cover beside its `tubes` what the tree's own wood does.
    fn twigs(&self, wood: &Wood, tubes: &Cover) -> f64 {
        solved(self.bare, tubes, 1.0, &|wide, cover| {
            wood.cover_sticks(wide, cover);
        })
    }

    /// The tree in groups of `size`, and whether a finer step would only draw
    /// it one by one. `widths` are those of the twigs and the leaves of the
    /// step before, and become its own.
    fn step(&self, size: f64, widths: &mut [f64; 2]) -> (Step, bool) {
        let groups = self.groups(size, [1.0; 2], true);
        *widths = self.widths(&groups, *widths);
        let fine = match groups.leafy().next() {
            None => groups.wood.kept() * 2 >= self.curve.runs.len(),
            Some(_) => groups.leafy().all(|(c, p)| p.len() * 2 >= c.len()),
        };
        (self.drawn(size, &groups, *widths), fine)
    }

    /// The tree in groups of `size`, its leaves and its twigs `by` as wide.
    fn groups(&self, size: f64, by: [f64; 2], parted: bool) -> Groups<'_> {
        // Twigs are gathered wider the more of the tree its leaves make up,
        // which hide them: up to twice as wide, and no wider on a bare one.
        let leafy = 1.0 - self.bare / self.whole.max(self.bare).max(1.0);
        let twigs = size * (1.0 + leafy);
        let gather = Gather {
            size: twigs * by[1],
            parted,
            tips: parted || self.crowns.iter().all(Option::is_none),
        };
        let (wood, tubes) = self.wood(twigs, gather);
        let crowns = self.crowns.each_ref();
        Groups {
            wood,
            tubes,
            crowns: crowns.map(|c| c.as_ref().map(|c| (c, c.pieces(size * by[0])))),
        }
    }

    /// The widths of its twigs and its leaves, tried first at `from`, at which
    /// `groups` show what the tree does.
    fn widths(&self, groups: &Groups, from: [f64; 2]) -> [f64; 2] {
        if groups.leafy().next().is_none() {
            return [self.twigs(&groups.wood, &groups.tubes), 1.0];
        }
        both([self.whole, self.seen], from, &mut |widths| {
            let mut cover = groups.tubes.clone();
            covered(&groups.wood, &groups.crowns, widths, &mut cover);
            [cover.area(), cover.bare()]
        })
    }

    fn drawn(&self, size: f64, groups: &Groups, [twigs, wide]: [f64; 2]) -> Step {
        let mut foliage = StepFoliage::default();
        for crown in &groups.crowns {
            foliage.flowers = foliage.placements.len();
            if let Some((c, pieces)) = crown {
                c.write(pieces, wide, &mut foliage);
            }
        }
        Step {
            error: size,
            far: size > self.across * COARSEST,
            foliage,
            wood: groups.wood.mesh(twigs, self.ages, f64::INFINITY),
        }
    }
}

/// A tree parted into the groups of one step, its thicker wood apart.
struct Groups<'a> {
    wood: Wood<'a>,
    /// What that thicker wood covers.
    tubes: Cover,
    crowns: Crowns<'a>,
}

type Crowns<'a> = [Option<(&'a Crown<'a>, Pieces)>; 2];

impl<'a> Groups<'a> {
    fn leafy(&self) -> impl Iterator<Item = &(&'a Crown<'a>, Pieces)> {
        self.crowns.iter().flatten()
    }
}

/// Covers the twigs of `wood` and the leaves of `crowns`, this wide.
fn covered(wood: &Wood, crowns: &Crowns, [twigs, wide]: [f64; 2], cover: &mut Cover) {
    wood.cover_sticks(twigs, cover);
    for (crown, pieces) in crowns.iter().flatten() {
        crown.cover_pieces(pieces, wide, cover);
    }
}

/// The width at which `draw` over `under` covers `area` samples. Wider pieces
/// cover more, though ever less than in step, so each try leads to the next,
/// the first of them at `from`.
fn solved(area: f64, under: &Cover, from: f64, draw: &dyn Fn(f64, &mut Cover)) -> f64 {
    let held = under.area();
    let wanted = (area - held).max(1.0).ln_fixed();
    let (mut wide, mut gain) = (from.ln_fixed(), 0.7);
    let mut last: Option<(f64, f64)> = None;
    for _ in 0..8 {
        let mut cover = under.clone();
        draw(wide.exp_fixed(), &mut cover);
        let added = (cover.area() - held).max(1.0).ln_fixed();
        if let Some((w, a)) = last.filter(|(w, _)| (wide - w).abs() > 1e-6) {
            gain = ((added - a) / (wide - w)).clamp(0.3, 1.5);
        }
        last = Some((wide, added));
        if (wanted - added).abs() < 2e-3 {
            break;
        }
        // Where nothing is missing the pieces shrink, but never to nothing.
        wide = (wide + (wanted - added) / gain).clamp(-3.0, 3.0);
    }
    wide.exp_fixed()
}

/// The widths of the twigs and of the leaves, tried first at `widths`, at which
/// `shown` is `wanted`: the area covered, and the wood seen in it.
fn both(
    wanted: [f64; 2],
    widths: [f64; 2],
    shown: &mut dyn FnMut([f64; 2]) -> [f64; 2],
) -> [f64; 2] {
    let mut at = widths.map(f64::ln_fixed);
    // How each width answers what is short of each, first as most trees do.
    let mut by = [[1.0, 1.4], [2.3, 0.0]];
    let mut last: Option<[[f64; 2]; 2]> = None;
    for _ in 0..8 {
        let got = shown(at.map(f64::exp_fixed));
        let short = [0, 1].map(|k| (wanted[k].max(1.0) / got[k].max(1.0)).ln_fixed());
        if short[0].abs() < 4e-3 && short[1].abs() < 2e-2 {
            break;
        }
        if let Some([moved, before]) = last {
            // Broyden's step: the least change of `by` that fits the last try.
            let gone = [before[0] - short[0], before[1] - short[1]];
            let said = by.map(|b| b[0] * gone[0] + b[1] * gone[1]);
            let back = [0, 1].map(|k| moved[0] * by[0][k] + moved[1] * by[1][k]);
            let scale = moved[0] * said[0] + moved[1] * said[1];
            if scale.abs() > 1e-9 {
                for i in 0..2 {
                    for k in 0..2 {
                        by[i][k] += (moved[i] - said[i]) * back[k] / scale;
                    }
                }
            }
        }
        let to = [0, 1].map(|i| {
            let step: f64 = by[i][0] * short[0] + by[i][1] * short[1];
            (at[i] + step.clamp(-1.0, 1.0)).clamp(-3.0, 3.0)
        });
        last = Some([[to[0] - at[0], to[1] - at[1]], short]);
        at = to;
    }
    at.map(f64::exp_fixed)
}

#[cfg(test)]
mod tests;
