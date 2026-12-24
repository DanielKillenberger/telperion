//! The whole tree as plain meshes from coarse to fine, for a consumer that
//! draws thousands of them (docs/pipeline.md, "Steps").
//!
//! A step draws leaves, flowers and thin twigs in groups of one size. Each
//! group is this tree's own: one leaf stands in the group's place with its
//! directions and spread, and one of its twigs with the width of them all.
//! What a step covers is then solved to what the tree itself covers, so a far
//! crown is neither thinner nor lower than a near one.
use crate::{
    math::{Transcendental, Vec3},
    mesh,
    surface::{BarkAges, Curve},
    Error, Result,
};

mod boxes;
mod cover;
mod crown;
mod solid;
mod spread;
mod wood;

use cover::Cover;
use crown::{Crown, Pieces};
use wood::Wood;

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
    pub foliage: StepFoliage,
    pub wood: StepWood,
}

/// The leaves of a step, then its flowers.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct StepFoliage {
    pub positions: Vec<f32>,
    /// Four snorm8 a vertex, the last unused.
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
    /// Four snorm8 a vertex, the last unused.
    pub normals: Vec<i8>,
    pub indices: Vec<u32>,
    /// Two unorm8 a vertex, its shares of mature bark and of young shoot,
    /// read at the radius the tree's own wood has there (`BarkAges::codes`).
    pub bark_ages: Vec<u8>,
    pub sky_visibility: Vec<u8>,
}

fn push(out: &mut Vec<f32>, p: Vec3) {
    out.extend([p.x as f32, p.y as f32, p.z as f32]);
}

fn push_normal(out: &mut Vec<i8>, n: Vec3) {
    let code = |v: f64| (v * 127.0).round() as i8;
    out.extend([code(n.x), code(n.y), code(n.z), 0]);
}

/// Sizes are this many metres halved or doubled.
const SIZE: f64 = 0.1;
/// The coarsest group is at most this share of the tree across, so the
/// smallest tree in view still has a shape.
const COARSEST: f64 = 1.0 / 8.0;
/// Wood joins the groups where it is thinner than this share of a group in
/// radius: one pixel across where a group is six.
const THIN: f64 = 1.0 / 12.0;
/// How far thicker wood may stray, as a share of a group: a quarter of
/// such a pixel.
const STRAY: f64 = 1.0 / 24.0;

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
    let mut size = SIZE;
    while size * 2.0 <= tree.across * COARSEST {
        size *= 2.0;
    }
    let mut steps = Vec::new();
    loop {
        let (step, fine) = tree.step(size);
        steps.push(step);
        size /= 2.0;
        if fine || size < request.finest {
            return Ok(steps);
        }
    }
}

/// The grown tree and what it covers, which every step is held to.
struct Tree<'a> {
    curve: &'a Curve,
    crowns: [Option<Crown<'a>>; 2],
    ages: BarkAges,
    /// Its longest side in metres.
    across: f64,
    empty: Cover,
    /// The samples its wood alone covers, and all of it.
    bare: f64,
    whole: f64,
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
        let empty = Cover::new(middle, 0.55 * round.max(sides.y), 0.25);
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
        })
    }

    /// The tree in groups of `size`, and whether a finer step would only draw
    /// it one by one.
    fn step(&self, size: f64) -> (Step, bool) {
        let wood = Wood::new(self.curve, size * THIN, size * STRAY, size);
        let mut cover = self.empty.clone();
        wood.cover_tubes(&mut cover);
        let twigs = solved(self.bare, &cover, &|wide, c| wood.cover_sticks(wide, c));
        wood.cover_sticks(twigs, &mut cover);

        let crowns: [Option<(&Crown, Pieces)>; 2] = self
            .crowns
            .each_ref()
            .map(|c| c.as_ref().map(|c| (c, c.pieces(size))));
        let held = || crowns.iter().flatten();
        let wide = solved(self.whole, &cover, &|wide, cover| {
            held().for_each(|(c, p)| c.cover_pieces(p, wide, cover));
        });
        let mut foliage = StepFoliage::default();
        for crown in &crowns {
            foliage.flowers = foliage.placements.len();
            if let Some((c, pieces)) = crown {
                c.write(pieces, wide, &mut foliage);
            }
        }
        let fine = match held().next() {
            None => wood.kept() * 2 >= self.curve.runs.len(),
            Some(_) => held().all(|(c, p)| p.len() * 2 >= c.len()),
        };
        let step = Step {
            error: size,
            foliage,
            wood: wood.mesh(twigs, self.ages),
        };
        (step, fine)
    }
}

/// The width at which `draw` over `under` covers `area` samples. Wider pieces
/// cover more, though ever less than in step, so each try leads to the next.
fn solved(area: f64, under: &Cover, draw: &dyn Fn(f64, &mut Cover)) -> f64 {
    let held = under.area();
    let wanted = (area - held).max(1.0).ln_fixed();
    let (mut wide, mut gain) = (0.0f64, 0.7);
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

#[cfg(test)]
mod tests;
