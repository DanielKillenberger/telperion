//! A stroke across a tree bends the branches it crosses, not only their twigs
//! (`pushing-moves-branches-not-only-twigs`), on the shipped presets as the
//! Studio opens them.
use super::{Contact, WindSolver};
use crate::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
};

/// A stroke lasts a third of a second at 60 frames a second.
const STROKE: usize = 20;
/// The Studio's push and its brush, as a share of the tree's extent.
const PUSH: f32 = 8.0;
const BRUSH: f64 = 0.17;
/// Branches read in each class of girth.
const EACH: usize = 24;

struct Tree {
    built: TreeMesh,
    radius: f32,
}

/// A branch as a person sees one: the runs its wood is swept in, each from
/// the end of the one before it, and the run that bears the first.
struct Branch {
    first: usize,
    last: usize,
    bearer: usize,
    base: Vec3,
    tip: Vec3,
}

impl Tree {
    fn new(preset: Preset) -> Self {
        let built = mesh::drawn(&preset.parameters()).expect("a drawn preset");
        let size = built.bounds.max - built.bounds.min;
        let radius = (BRUSH * size.x.max(size.y).max(size.z)) as f32;
        Self { built, radius }
    }

    fn solver(&self) -> WindSolver {
        let mut s = WindSolver::default();
        let b = &self.built;
        s.set_tree(&b.curve, b.motion, b.bounds, None, None);
        s
    }

    fn ends(&self, run: usize) -> (Vec3, Vec3, f64) {
        let points = self.built.curve.run_points(&self.built.curve.runs[run]);
        let end = points.last().unwrap();
        (points[0].centre, end.centre, end.radius)
    }

    fn plain(&self, run: usize) -> bool {
        let run = &self.built.curve.runs[run];
        !run.trunk && !run.root && run.parent != u32::MAX
    }

    /// Whether a run goes on from its parent: it starts where that one ends.
    fn goes_on(&self, run: usize) -> bool {
        let parent = self.built.curve.runs[run].parent as usize;
        let (_, end, radius) = self.ends(parent);
        self.plain(parent) && (self.ends(run).0 - end).length() <= radius
    }

    /// Up to `EACH` branches of `low` to `high` millimetres in radius and a
    /// foot or more in length, spread through the tree.
    fn branches(&self, low: f64, high: f64) -> Vec<Branch> {
        let runs = &self.built.curve.runs;
        let mut ended = vec![true; runs.len()];
        for i in (0..runs.len()).filter(|&i| self.plain(i) && self.goes_on(i)) {
            ended[runs[i].parent as usize] = false;
        }
        let all: Vec<Branch> = (0..runs.len())
            .filter(|&i| self.plain(i) && ended[i])
            .map(|last| {
                let mut first = last;
                while self.goes_on(first) {
                    first = runs[first].parent as usize;
                }
                Branch {
                    first,
                    last,
                    bearer: runs[first].parent as usize,
                    base: self.ends(first).0,
                    tip: self.ends(last).1,
                }
            })
            .filter(|b| {
                (low..high).contains(&(1e3 * runs[b.first].largest_radius))
                    && (b.tip - b.base).length() > 0.3
            })
            .collect();
        let step = all.len().div_ceil(EACH).max(1);
        all.into_iter().step_by(step).collect()
    }

    /// The Studio's brush through the middle of `branch`, level and square to
    /// it: a row of overlapping spheres along the line of sight.
    fn brush(&self, branch: &Branch) -> Vec<Contact> {
        let along = (branch.tip - branch.base).normalized();
        let across = along.cross(Vec3::Y).normalized();
        let sight = across.cross(along);
        let middle = branch.base + (branch.tip - branch.base) * 0.6;
        let push = f3(across).map(|v| v * PUSH);
        let at = |k: i32| f3(middle + sight * (0.75 * f64::from(self.radius) * f64::from(k)));
        (-3..=3)
            .map(|k| Contact::new(at(k), self.radius, push).unwrap())
            .collect()
    }
}

fn f3(v: Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}
fn v3(a: [f32; 3]) -> Vec3 {
    Vec3::new(a[0].into(), a[1].into(), a[2].into())
}
fn turned(q: [f32; 4], v: Vec3) -> Vec3 {
    let (u, w) = (v3([q[0], q[1], q[2]]), f64::from(q[3]));
    let t = u.cross(v) * 2.0;
    v + t * w + u.cross(t)
}
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Where the tree draws the rest point `p` of `run`, and the turn there.
fn drawn(s: &WindSolver, run: usize, p: Vec3) -> (Vec3, [f32; 4]) {
    let (at, turn) = s.deform(s.run_to_limb()[run], f3(p)).unwrap();
    (v3(at), turn)
}

/// Degrees `branch` has turned about its own base, past what bears it.
fn bent(s: &WindSolver, branch: &Branch) -> f64 {
    let (_, bearer) = drawn(s, branch.bearer, branch.base);
    let was = turned(bearer, branch.tip - branch.base);
    let now = drawn(s, branch.last, branch.tip).0 - drawn(s, branch.first, branch.base).0;
    let cos = was.dot(now) / (was.length() * now.length());
    cos.clamp(-1.0, 1.0).acos().to_degrees()
}

/// The median turn of the branches of each girth after a stroke, and after
/// the brush has then been held for three seconds.
fn strokes(tree: &Tree, girths: &[(f64, f64)]) -> Vec<[f64; 2]> {
    let one = |branch: &Branch| {
        let mut s = tree.solver();
        s.set_contacts(&tree.brush(branch));
        let mut at = [0.0; 2];
        for k in 1..=STROKE + 180 {
            s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0);
            if k == STROKE {
                at[0] = bent(&s, branch);
            }
        }
        at[1] = bent(&s, branch);
        at
    };
    let of = |&(low, high): &(f64, f64)| {
        let all: Vec<[f64; 2]> = tree.branches(low, high).iter().map(one).collect();
        [0, 1].map(|k| median(all.iter().map(|m| m[k]).collect()))
    };
    girths.iter().map(of).collect()
}

/// A stroke bends branches of every girth a person can aim at, at once, and
/// the thicker the wood the less it gives.
fn a_stroke_bends_the_branches_it_crosses(preset: Preset) {
    let tree = Tree::new(preset);
    let turns = strokes(&tree, &[(40.0, 120.0), (15.0, 40.0), (5.0, 15.0)]);
    println!("{preset:?}: {turns:.1?}");
    for (at, least) in turns.iter().zip([2.0, 5.0, 8.0]) {
        assert!(
            at[0] >= least,
            "{preset:?}: a stroke turns them {turns:.1?}"
        );
    }
    for pair in turns.windows(2) {
        assert!(
            pair[0][1] < pair[1][1],
            "{preset:?}: thicker wood gives less, held {turns:.1?}"
        );
    }
}

#[test]
fn a_stroke_bends_the_branches_of_the_spruce() {
    a_stroke_bends_the_branches_it_crosses(Preset::NorwaySpruce);
}

#[test]
fn a_stroke_bends_the_branches_of_the_pine() {
    a_stroke_bends_the_branches_it_crosses(Preset::ScotsPine);
}

#[test]
fn a_stroke_bends_the_branches_of_the_oak() {
    a_stroke_bends_the_branches_it_crosses(Preset::OregonWhiteOak);
}

#[test]
fn a_stroke_bends_the_branches_of_the_beech() {
    a_stroke_bends_the_branches_it_crosses(Preset::EuropeanBeech);
}

#[test]
fn a_stroke_bends_the_branches_of_the_birch() {
    a_stroke_bends_the_branches_it_crosses(Preset::SilverBirch);
}
