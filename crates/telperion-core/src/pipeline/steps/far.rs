//! The steps of a tree a few pixels tall, past those `build` makes: a hundred
//! or two triangles each, still one leaf and one twig a group of this tree's
//! own. So few are drawn plainer and chosen with more care than a finer step's.
use super::{crown::balance, *};

/// The coarsest group is at most this share of the tree across, which is then
/// some 15 pixels tall and more, and still has a shape.
const COARSEST: f64 = 0.4;
/// How wide the boxes of leaves are, as a share of a finer step's, and how much
/// wider leaves make those of the twigs they hide, against once in a finer step.
/// Each species needs its own triangles: with smaller boxes of leaves a spruce
/// keeps its outline, with larger ones of twigs the birch and the oak have
/// triangles left for leaves. Fitted on spruces of 12, 30 and 60 years and a
/// birch, an oak and a pine of 40, for at most 200 triangles at 15 to 20 pixels.
/// Two trees they were not fitted on, a Japanese maple and a weeping willow of
/// 40, keep their shape with them but take 216 and 268.
const BOXES: [f64; 2] = [0.84, 2.7];
/// How often the faces and then the widths are found, how often the faces are
/// chosen anew each time for what the step shows the sky, and how much more is
/// asked of them than what was short.
const TURNS: usize = 2;
const TRIES: usize = 3;
const EAGER: f64 = 1.5;
/// How close what it covers and the wood seen in it come to the tree's: these
/// samples tell no less.
const CLOSE: [f64; 2] = [0.01, 0.04];

impl Tree<'_> {
    /// The steps coarser than that of size `rung`, coarsest first. `widths` are
    /// that one's.
    pub(super) fn far(mut self, mut rung: i32, widths: [f64; 2]) -> Vec<Step> {
        self.crowns.iter_mut().flatten().for_each(Crown::plain);
        // A quarter of the samples are enough for a tree so small.
        self.empty = self.empty.halved();
        [self.bare, self.whole, self.seen] = [self.bare, self.whole, self.seen].map(|v| v / 4.0);
        let mut widths = Widths::new(widths, CLOSE);
        let mut steps = Vec::new();
        while size(rung + 1) <= self.across * COARSEST {
            rung += 1;
            steps.push(Step {
                far: true,
                ..self.plainest(size(rung), &mut widths)
            });
        }
        steps.reverse();
        steps
    }

    /// The tree in groups of `size`.
    fn plainest(&self, size: f64, widths: &mut Widths) -> Step {
        let mut groups = self.groups(size, BOXES, false);
        if groups.leafy().next().is_none() {
            // So few sticks are held to what their own triangles cover.
            widths.at[0] = solved(self.bare, &self.empty, widths.at[0], &|wide, cover| {
                let wood = groups.wood.mesh(wide, self.ages, f64::INFINITY);
                let corner = |p: &[f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
                let points: Vec<_> = wood.positions.as_chunks().0.iter().map(corner).collect();
                cover.triangles(&points, &wood.indices, None);
            });
            return self.drawn(size, &groups, widths.at);
        }
        let choices = groups.leafy().map(|(crown, pieces)| crown.choices(pieces));
        let choices: Vec<_> = choices.collect();
        let faced = |groups: &mut Groups, up| {
            for ((_, pieces), choices) in groups.crowns.iter_mut().flatten().zip(&choices) {
                balance(pieces, choices, up);
            }
        };
        let mut up = 1.0f64;
        faced(&mut groups, up);
        self.solve(&groups, widths);
        let mut tubes = self.empty.above(cover::QUICK);
        groups.wood.cover_tubes(&mut tubes);
        // The widths answer for the sides alone and change what the sky sees.
        for _ in 0..TURNS {
            let mut best = (f64::MAX, up);
            for _ in 0..TRIES {
                let mut cover = tubes.clone();
                groups.cover(widths.at, &mut cover);
                let short = (self.above.max(1.0) / cover.area().max(1.0)).ln_fixed();
                if short.abs() < best.0 {
                    best = (short.abs(), up);
                }
                up = (up * (EAGER * short).exp_fixed()).clamp(0.2, 5.0);
                faced(&mut groups, up);
            }
            up = best.1;
            faced(&mut groups, up);
            self.solve(&groups, widths);
        }
        self.drawn(size, &groups, widths.at)
    }
}
