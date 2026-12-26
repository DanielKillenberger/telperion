//! The steps of a tree a few pixels tall, past those `build` makes: a hundred
//! or two triangles each, still one leaf and one twig a group of this tree's
//! own. So few are drawn plainer and chosen with more care than a finer step's.
use super::{crown::balance, *};

/// The coarsest group is at most this share of the tree across, which is then
/// some 15 pixels tall and more, and still has a shape.
const COARSEST: f64 = 0.4;
/// How wide the boxes of leaves and of twigs are, as shares of a finer step's.
/// Each species needs its own triangles: with smaller boxes of leaves a spruce
/// keeps its outline, with larger ones of twigs the birch and the oak have
/// triangles left for leaves. Fitted on spruces of 12, 30 and 60 years and a
/// birch, an oak and a pine of 40, for at most 200 triangles at 15 to 20 pixels.
/// Two trees they were not fitted on, a Japanese maple and a weeping willow of
/// 40, keep their shape with them but take 244 and 266.
const BOXES: [f64; 2] = [0.84, SQRT_2];
/// How often the faces are chosen anew for what the step shows the sky, and how
/// much more is asked of them each time than what was short.
const TRIES: usize = 3;
const EAGER: f64 = 1.5;

impl Tree<'_> {
    /// The steps coarser than that of size `rung`, coarsest first. `widths` are
    /// that one's.
    pub(super) fn far(mut self, mut rung: i32, mut widths: [f64; 2]) -> Vec<Step> {
        self.crowns.iter_mut().flatten().for_each(Crown::plain);
        // A quarter of the samples are enough for a tree so small.
        self.empty = self.empty.halved();
        [self.bare, self.whole, self.seen] = [self.bare, self.whole, self.seen].map(|v| v / 4.0);
        let mut above = self.empty.above();
        wood::cover_whole(self.curve, &mut above);
        for crown in self.crowns.iter().flatten() {
            crown.cover(&mut above);
        }
        let mut steps = Vec::new();
        while size(rung + 1) <= self.across * COARSEST {
            rung += 1;
            steps.push(self.plainest(size(rung), above.area(), &mut widths));
        }
        steps.reverse();
        steps
    }

    /// The tree in groups of `size`; it covers `above` samples from overhead.
    fn plainest(&self, size: f64, above: f64, widths: &mut [f64; 2]) -> Step {
        let mut groups = self.groups(size, BOXES, false);
        if groups.leafy().next().is_none() {
            // So few sticks are held to what their own triangles cover.
            widths[0] = solved(self.bare, &self.empty, widths[0], &|wide, cover| {
                let wood = groups.wood.mesh(wide, self.ages, f64::INFINITY);
                let corner = |p: &[f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
                let points: Vec<_> = wood.positions.as_chunks().0.iter().map(corner).collect();
                cover.triangles(&points, &wood.indices);
            });
            return self.drawn(size, &groups, *widths);
        }
        let mut from_above = self.empty.above();
        groups.wood.cover_tubes(&mut from_above);
        let choices = groups.leafy().map(|(crown, pieces)| crown.choices(pieces));
        let choices: Vec<_> = choices.collect();
        // The first tries at the widths also mend what they show the sky.
        let (mut up, mut tried, crowns) = (1.0f64, 0, &mut groups.crowns);
        let (wood, tubes) = (&groups.wood, &groups.tubes);
        *widths = both([self.whole, self.seen], *widths, &mut |widths| {
            if tried <= TRIES {
                for ((_, pieces), choices) in crowns.iter_mut().flatten().zip(&choices) {
                    balance(pieces, choices, up);
                }
            }
            if tried < TRIES {
                let mut top = from_above.clone();
                covered(wood, crowns, widths, &mut top);
                let short = (above.max(1.0) / top.area().max(1.0)).ln_fixed();
                up = (up * (EAGER * short).exp_fixed()).clamp(0.2, 5.0);
            }
            tried += 1;
            let mut sides = tubes.clone();
            covered(wood, crowns, widths, &mut sides);
            [sides.area(), sides.bare()]
        });
        self.drawn(size, &groups, *widths)
    }
}
