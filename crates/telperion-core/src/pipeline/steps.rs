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
    surface::{Curve, CurveRun},
    Error, Result,
};

mod boxes;
mod cover;
mod crown;
mod solid;
mod spread;
mod twigs;

use cover::Cover;
use crown::{Crown, Pieces};

/// The finest groups wanted, in metres; zero for all the steps there are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepsRequest {
    pub finest: f64,
}

impl Default for StepsRequest {
    /// Groups of 0.2 m, twelve pixels wide some 25 m away in a usual view.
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
    /// Which vertex of the leaf's own mesh, or the flower's, each one is.
    pub sources: Vec<u32>,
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
    /// The radius the wood itself has at each vertex, in metres.
    pub radii: Vec<f32>,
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
/// radius: two pixels across where a group is twelve.
const THIN: f64 = 1.0 / 12.0;
/// How far thicker wood may stray, as a share of a group: half a pixel.
const STRAY: f64 = 1.0 / 24.0;

/// The steps of a grown tree, coarsest first.
pub(super) fn build(
    curve: &Curve,
    leaves: Option<(&crate::foliage::Element, &crate::foliage::Instances)>,
    organ: Option<&mesh::Foliage>,
    request: StepsRequest,
) -> Result<Vec<Step>> {
    if !request.finest.is_finite() || request.finest < 0.0 {
        return Err(Error::InvalidInput("steps finest size"));
    }
    let flowers = organ.map(|o| (&o.element, &o.instances));
    let crowns = [leaves, flowers].map(|c| c.and_then(|(e, i)| Crown::new(e, i)));
    let tree = Tree::new(curve, crowns)?;
    let mut size = SIZE;
    while size * 2.0 <= tree.across * COARSEST {
        size *= 2.0;
    }
    let mut steps = Vec::new();
    loop {
        let (step, fine) = tree.step(size)?;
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
    /// Its longest side in metres.
    across: f64,
    empty: Cover,
    /// The samples its wood alone covers, and all of it.
    bare: f64,
    whole: f64,
}

impl<'a> Tree<'a> {
    fn new(curve: &'a Curve, crowns: [Option<Crown<'a>>; 2]) -> Result<Self> {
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
        twigs::cover_wood(curve, &mut cover);
        let bare = cover.area();
        crowns.iter().flatten().for_each(|c| c.cover(&mut cover));
        Ok(Self {
            curve,
            crowns,
            across: sides.x.max(sides.y).max(sides.z),
            empty,
            bare,
            whole: cover.area(),
        })
    }

    /// The tree in groups of `size`, and whether a finer step would only draw
    /// it one by one.
    fn step(&self, size: f64) -> Result<(Step, bool)> {
        let thin = size * THIN;
        let coarse = self.curve.coarse_prefix(thin, size * STRAY)?.mesh;
        let sticks = twigs::sticks(self.curve, thin, size);
        let mut cover = self.empty.clone();
        let points: Vec<Vec3> = coarse
            .positions
            .as_chunks::<3>()
            .0
            .iter()
            .map(|p| Vec3::new(p[0].into(), p[1].into(), p[2].into()))
            .collect();
        cover.triangles(&points, &coarse.indices);
        let draw = |wide, cover: &mut Cover| twigs::cover_sticks(&sticks, wide, cover);
        let wide = solved(self.bare, &cover, draw);
        draw(wide, &mut cover);
        let mut wood = StepWood {
            normals: Vec::with_capacity(coarse.radii.len() * 4),
            positions: coarse.positions,
            indices: coarse.indices,
            radii: coarse.radii,
            sky_visibility: coarse.sky_visibility,
        };
        for n in coarse.normals.as_chunks::<3>().0 {
            let n = Vec3::new(n[0].into(), n[1].into(), n[2].into());
            push_normal(&mut wood.normals, n);
        }
        twigs::write(&sticks, wide, &mut wood);

        let crowns: [Option<(&Crown, Pieces)>; 2] = self
            .crowns
            .each_ref()
            .map(|c| c.as_ref().map(|c| (c, c.pieces(size))));
        let held = || crowns.iter().flatten();
        let wide = solved(self.whole, &cover, |wide, cover| {
            held().for_each(|(c, p)| c.cover_pieces(p, wide, cover));
        });
        let mut foliage = StepFoliage::default();
        for crown in &crowns {
            foliage.flowers = foliage.sources.len();
            if let Some((c, pieces)) = crown {
                c.write(pieces, wide, &mut foliage);
            }
        }
        let kept = |r: &&CurveRun| r.largest_radius >= thin;
        let runs = &self.curve.runs;
        let fine = match held().next() {
            None => runs.iter().filter(kept).count() * 2 >= runs.len(),
            Some(_) => held().all(|(c, p)| p.len() * 2 >= c.len()),
        };
        let step = Step {
            error: size,
            foliage,
            wood,
        };
        Ok((step, fine))
    }
}

/// The width at which `draw` over `under` covers `area` samples. Wider pieces
/// cover more, though ever less than in step, so each try leads to the next.
fn solved(area: f64, under: &Cover, draw: impl Fn(f64, &mut Cover)) -> f64 {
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
