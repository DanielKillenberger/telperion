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
mod raster;
mod shoots;
mod solid;
mod solve;
mod spread;
mod twigs;
mod wood;

use cover::Cover;
pub use crown::cuts_steps;
use crown::{balance, Choice, Crown, Pieces};
pub use facing::blade_normals;
pub use levels::{crown_levels, CrownLevel, CrownLevels, CrownPiece, CrownRequest, CrownWidths};
use solve::{solved, Widths};
pub use twigs::{leaf_area, twig_levels, TwigLevel, TwigStick, TwigWidths, LEVELS as TWIG_LEVELS};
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
    /// Whether it is one of those `Tree::far` adds past an eighth of the tree.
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
    /// What each vertex is varied by: the key of the leaf it stands for
    /// (`foliage::key`), or its flower's place in the list. Leaves share keys,
    /// so none finds a leaf again.
    pub keys: Vec<u32>,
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
    let (mut widths, mut up, mut first) = ([1.0; 2], 1.0, None);
    // What its faces show the sky is learned from the step before: the first
    // has none, and is the cheapest to draw twice.
    if tree.crowns.iter().any(Option::is_some) {
        tree.step(size(rung), &mut widths, &mut up);
    }
    while !fine && (steps.is_empty() || size(rung) >= request.finest) {
        let step;
        (step, fine) = tree.step(size(rung), &mut widths, &mut up);
        first.get_or_insert(widths);
        steps.push(step);
        rung -= 1;
    }
    let mut all = tree.far(coarsest, first.unwrap_or(widths));
    all.retain(|step| step.error >= request.finest);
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
    /// Its longest side in metres, and how tall it is.
    across: f64,
    tall: f64,
    empty: Cover,
    /// The samples its wood alone covers, all of it covers, and those at
    /// which its wood is seen between the leaves.
    bare: f64,
    whole: f64,
    seen: f64,
    /// The share of the tree its leaves make up, each as large as its mesh:
    /// how much wider than a group of leaves one of twigs is.
    leafy: f64,
    /// Of the leaves seen, the share the sun reaches from across it, and the
    /// empty views it was found in.
    lone: f64,
    sunny: Cover,
    /// The samples all of it covers from overhead, of `Cover::above`; of a
    /// bare tree, which is not held to them, none.
    above: f64,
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
        let mut covers = [empty.clone(), empty.above(cover::CLOSE)];
        wood::cover_whole(curve, &mut covers[0]);
        if crowns.iter().any(Option::is_some) {
            wood::cover_whole(curve, &mut covers[1]);
        }
        let bare = covers[0].area();
        crowns.iter().flatten().for_each(|c| c.cover(&mut covers));
        let [cover, above] = covers;
        let whole = cover.area();
        // A share needs fewer samples than an area.
        let sunny = empty.halved();
        let mut lone = sunny.clone();
        wood::cover_whole(curve, &mut lone);
        let mut lone = [lone.deep()];
        crowns.iter().flatten().for_each(|c| c.cover(&mut lone));
        let leafy = |bare: f64, whole: f64| 1.0 - bare / whole.max(bare).max(1.0);
        let leafy = match crowns.iter().flatten().any(|c| c.cut.is_some()) {
            true => {
                let mut meshes = empty.quick();
                wood::cover_whole(curve, &mut meshes);
                let bare = meshes.area();
                crowns
                    .iter()
                    .flatten()
                    .for_each(|c| c.cover_meshes(&mut meshes));
                leafy(bare, meshes.area())
            }
            false => leafy(bare, whole),
        };
        Ok(Self {
            curve,
            crowns,
            ages,
            across: sides.x.max(sides.y).max(sides.z),
            tall: sides.y,
            empty,
            bare,
            whole,
            leafy,
            seen: cover.bare(),
            lone: lone[0].lone(),
            sunny,
            above: above.area(),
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
    /// step before, and become its own; `up` is how much more than their leaves
    /// do the pieces' faces are to show the sky, learned the same way: hanging
    /// leaves hide one another from above.
    fn step(&self, size: f64, widths: &mut [f64; 2], up: &mut f64) -> (Step, bool) {
        let mut groups = self.groups(size, [1.0; 2], true);
        groups.face(&groups.choices(), *up);
        let mut tried = Widths::new(*widths, [4e-3, 2e-2]);
        self.solve(&groups, &mut tried);
        *widths = tried.at;
        if groups.leafy().next().is_some() {
            let mut cover = self.empty.above(cover::CLOSE);
            groups.wood.cover_tubes(&mut cover);
            groups.cover(*widths, &mut cover);
            *up = (*up * self.above.max(1.0) / cover.area().max(1.0)).clamp(0.2, 5.0);
        }
        let fine = match groups.leafy().next() {
            None => groups.wood.kept() * 2 >= self.curve.runs.len(),
            Some(_) => groups.leafy().all(|(c, p)| p.len() * 2 >= c.len()),
        };
        (self.drawn(size, &groups, *widths), fine)
    }

    /// The tree in groups of `size`, its leaves `by` as wide.
    fn groups(&self, size: f64, by: [f64; 2], parted: bool) -> Groups<'_> {
        // Twigs are gathered wider the more of the tree its leaves make up,
        // which hide them: `by` as much wider, and no wider on a bare one.
        let leafy = self.leafy;
        let gather = Gather {
            size: size * (1.0 + leafy * by[1]),
            parted,
            tips: parted || self.crowns.iter().all(Option::is_none),
        };
        let (wood, tubes) = self.wood(size * (1.0 + leafy), gather);
        let crowns = self.crowns.each_ref();
        // A tree of so few pieces has none to spare for less than a pixel.
        let least = if parted { 0.0 } else { (size / 6.0).powi(2) };
        Groups {
            wood,
            tubes,
            crowns: crowns.map(|c| c.as_ref().map(|c| (c, c.pieces(size * by[0], least)))),
        }
    }

    /// Solves the `widths` of its twigs and its leaves, at which `groups` show
    /// what the tree does.
    fn solve(&self, groups: &Groups, widths: &mut Widths) {
        if groups.leafy().next().is_none() {
            widths.at = [self.twigs(&groups.wood, &groups.tubes), 1.0];
            return;
        }
        widths.solve([self.whole, self.seen], &|widths| {
            let mut cover = groups.tubes.clone();
            groups.cover(widths, &mut cover);
            [cover.area(), cover.bare()]
        });
    }

    /// How the share of the sun its own leaves would take from a piece becomes
    /// what that piece is to take: as much, all together, as the leaves of the
    /// tree take from one another and the pieces do not.
    fn lit(&self, groups: &Groups, widths: [f64; 2]) -> impl Fn(f64) -> f64 {
        let (mut taken, mut all) = (0.0, 0.0);
        let mut cover = self.sunny.clone();
        groups.wood.cover_tubes(&mut cover);
        let mut cover = cover.deep();
        groups.cover(widths, &mut cover);
        for (area, lit) in groups.leafy().flat_map(|(c, p)| c.lit(p, widths[1])) {
            taken += area * (1.0 - lit);
            all += area;
        }
        let short = 1.0 - self.lone / cover.lone().max(1e-9);
        let by = (short * all / f64::max(taken, 1e-9)).max(0.0);
        move |lit| (1.0 - by * (1.0 - lit)).max(0.0)
    }

    fn drawn(&self, size: f64, groups: &Groups, [twigs, wide]: [f64; 2]) -> Step {
        let lit = self.lit(groups, [twigs, wide]);
        let mut foliage = StepFoliage::default();
        for crown in &groups.crowns {
            foliage.flowers = foliage.keys.len();
            if let Some((c, pieces)) = crown {
                c.write(pieces, wide, &lit, &mut foliage);
            }
        }
        Step {
            error: size,
            far: false,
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
    crowns: [Option<(&'a Crown<'a>, Pieces)>; 2],
}

impl<'a> Groups<'a> {
    fn leafy(&self) -> impl Iterator<Item = &(&'a Crown<'a>, Pieces)> {
        self.crowns.iter().flatten()
    }

    /// What `face` chooses from.
    fn choices(&self) -> Vec<Vec<Choice>> {
        self.leafy().map(|(c, pieces)| c.choices(pieces)).collect()
    }

    /// Gives every piece the face, of its `choices`, with which all together
    /// show the sky `up` times what their leaves do.
    fn face(&mut self, choices: &[Vec<Choice>], up: f64) {
        for ((_, pieces), choices) in self.crowns.iter_mut().flatten().zip(choices) {
            balance(pieces, choices, up);
        }
    }

    /// Covers all but the thicker wood, its twigs and its leaves this wide.
    fn cover(&self, [twigs, wide]: [f64; 2], cover: &mut Cover) {
        self.wood.cover_sticks(twigs, cover);
        for (crown, pieces) in self.leafy() {
            crown.cover_pieces(pieces, wide, cover);
        }
    }
}

#[cfg(test)]
mod tests;
