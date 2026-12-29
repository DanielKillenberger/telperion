//! A stroke across a tree bends the branches it crosses, not only their twigs
//! (`pushing-moves-branches-not-only-twigs`), on the shipped presets as the
//! Studio opens them.
use super::{Contact, WindSolver};
use crate::{
    math::Vec3,
    mesh::{self, GrowthSession, TreeMesh},
    over_seeds::{over_seeds, worst_of, UNDER_ONE},
    presets::Preset,
    surface::Bounds,
    Solid,
};
use rayon::prelude::*;

/// A stroke lasts a third of a second at 60 frames a second.
const STROKE: usize = 20;
/// The Studio's push and its brush, as a share of the tree's extent.
const PUSH: f32 = 8.0;
const BRUSH: f64 = 0.17;
/// Branches read in each class of girth.
const EACH: usize = 24;

pub(super) struct Tree {
    pub(super) built: TreeMesh,
    pub(super) radius: f32,
}

/// A branch as a person sees one: the runs its wood is swept in, each from
/// the end of the one before it, and the run that bears the first.
pub(super) struct Branch {
    pub(super) first: usize,
    pub(super) last: usize,
    pub(super) bearer: usize,
    pub(super) base: Vec3,
    pub(super) tip: Vec3,
}

impl Tree {
    fn new(preset: Preset) -> Self {
        Self::of(mesh::drawn(&preset.parameters()).expect("a drawn preset"))
    }

    /// `preset` in the year everything above `share` of its height was cut.
    pub(super) fn cut(preset: Preset, share: f64, seed: u32) -> Self {
        Self::sawn(preset, seed, |grown| {
            vec![([0., share * grown.max.y, 0.], [0., -1., 0.])]
        })
    }

    /// `preset` in the year its crown was cut back to a pole: at 0.6 of its
    /// height, and on four sides at 0.15 of its reach.
    pub(super) fn pole(preset: Preset, seed: u32) -> Self {
        Self::sawn(preset, seed, |grown| {
            let size = grown.max - grown.min;
            let near = 0.15 * 0.5 * size.x.max(size.z);
            vec![
                ([0., 0.6 * grown.max.y, 0.], [0., -1., 0.]),
                ([near, 0., 0.], [-1., 0., 0.]),
                ([-near, 0., 0.], [1., 0., 0.]),
                ([0., 0., near], [0., 0., -1.]),
                ([0., 0., -near], [0., 0., 1.]),
            ]
        })
    }

    /// `preset` after a cut at each plane `at` gives for its bounds, a point
    /// and the way to the wood that stays.
    fn sawn(preset: Preset, seed: u32, at: impl Fn(Bounds) -> Vec<([f64; 3], [f64; 3])>) -> Self {
        let mut family = match preset {
            Preset::NorwaySpruce => crate::controls::rising_spruce(),
            _ => preset.parameters(),
        };
        family.skeleton.seed = seed;
        let age = family.age;
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(age).unwrap();
        for plane in at(session.drawn_growth(age).unwrap().bounds) {
            let beyond = Solid::from_world([0.; 3], 0., &[plane]);
            session.cut(&beyond).unwrap();
        }
        Self::of(session.drawn_growth(age).unwrap())
    }

    fn of(built: TreeMesh) -> Self {
        let size = built.bounds.max - built.bounds.min;
        let radius = (BRUSH * size.x.max(size.y).max(size.z)) as f32;
        Self { built, radius }
    }

    fn solver(&self) -> WindSolver {
        let mut s = WindSolver::waking();
        let b = &self.built;
        s.set_tree(&b.curve, b.motion, b.bounds, None, None);
        s
    }

    pub(super) fn ends(&self, run: usize) -> (Vec3, Vec3, f64) {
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

    /// Every branch, from its first run to the one it ends in.
    fn whole(&self) -> Vec<Branch> {
        let runs = &self.built.curve.runs;
        let mut ended = vec![true; runs.len()];
        for i in (0..runs.len()).filter(|&i| self.plain(i) && self.goes_on(i)) {
            ended[runs[i].parent as usize] = false;
        }
        (0..runs.len())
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
            .collect()
    }

    fn thick(&self, branch: &Branch) -> f64 {
        1e3 * self.built.curve.runs[branch.first].largest_radius
    }

    /// Up to `EACH` branches of `low` to `high` millimetres in radius and a
    /// foot or more in length, spread through the tree.
    fn branches(&self, low: f64, high: f64) -> Vec<Branch> {
        let mut all = self.whole();
        all.retain(|b| (low..high).contains(&self.thick(b)) && (b.tip - b.base).length() > 0.3);
        spread(all)
    }

    /// Every branch of `low` to `high` millimetres in radius that a cut ended,
    /// ten radii or more long as a beam is.
    pub(super) fn stubs(&self, low: f64, high: f64) -> Vec<Branch> {
        let mut all = self.whole();
        all.retain(|b| {
            let thick = self.thick(b);
            self.built.curve.runs[b.last].cut
                && (low..high).contains(&thick)
                && 1e3 * (b.tip - b.base).length() > 10.0 * thick
        });
        all
    }

    /// The most any run's first point stands outside the wood that bears it,
    /// in millimetres, on the tree at rest.
    fn loosest(&self) -> f64 {
        let curve = &self.built.curve;
        let off = |i: usize| {
            let foot = self.ends(i).0;
            let bearer = curve.run_points(&curve.runs[curve.runs[i].parent as usize]);
            let spans = bearer.windows(2).map(|w| {
                let (a, d) = (w[0].centre, w[1].centre - w[0].centre);
                let t = ((foot - a).dot(d) / d.dot(d).max(1e-18)).clamp(0.0, 1.0);
                (foot - a - d * t).length() - w[0].radius.max(w[1].radius)
            });
            1e3 * spans.fold(f64::MAX, f64::min)
        };
        let runs = (0..curve.runs.len()).filter(|&i| self.plain(i));
        runs.map(off).fold(f64::MIN, f64::max)
    }

    /// Up to `EACH` branches past the tree's own limbs that bear no shoot, of
    /// more than `radius` millimetres and a foot or more in length, the
    /// thickest first.
    fn bare(&self, radius: f64) -> Vec<Branch> {
        let runs = &self.built.curve.runs;
        let s = self.solver();
        let mut bears = vec![false; runs.len()];
        for run in runs.iter().filter(|r| !r.root && r.parent != u32::MAX) {
            bears[run.parent as usize] = true;
        }
        let own = |i: usize| s.limbs[s.limb_of(i) as usize].branch == s.run_to_branch()[i];
        let long = |i: usize| (self.ends(i).1 - self.ends(i).0).length() > 0.3;
        let mut all: Vec<usize> = (0..runs.len())
            .filter(|&i| self.plain(i) && !bears[i] && !own(i) && long(i))
            .filter(|&i| 1e3 * runs[i].largest_radius > radius)
            .collect();
        all.sort_by(|&a, &b| runs[b].largest_radius.total_cmp(&runs[a].largest_radius));
        all.truncate(EACH);
        let alone = |i: usize| Branch {
            first: i,
            last: i,
            bearer: runs[i].parent as usize,
            base: self.ends(i).0,
            tip: self.ends(i).1,
        };
        all.into_iter().map(alone).collect()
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

fn spread(all: Vec<Branch>) -> Vec<Branch> {
    let step = all.len().div_ceil(EACH).max(1);
    all.into_iter().step_by(step).collect()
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
    let (at, turn) = s.deform(s.limb_of(run), f3(p)).unwrap();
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

/// The widest any joint stands open, in millimetres: how far the limb that
/// draws a run puts its first point from where the limb that draws the run
/// bearing it does, and how many joints two limbs share.
fn joints(tree: &Tree, s: &WindSolver) -> (f64, usize) {
    let runs = &tree.built.curve.runs;
    let shared = (0..runs.len()).filter(|&i| {
        let parent = runs[i].parent;
        !runs[i].root && parent != u32::MAX && s.limb_of(i) != s.limb_of(parent as usize)
    });
    shared.fold((0.0, 0), |(widest, count), i| {
        let foot = tree.ends(i).0;
        let gap = drawn(s, i, foot).0 - drawn(s, runs[i].parent as usize, foot).0;
        (f64::max(widest, 1e3 * gap.length()), count + 1)
    })
}

/// The tree after a stroke across `branch`, still pressed, with every joint
/// shut, and how far `branch` has turned.
pub(super) fn stroke(tree: &Tree, branch: &Branch) -> (WindSolver, f64) {
    let mut s = tree.solver();
    s.set_contacts(&tree.brush(branch));
    (1..=STROKE).for_each(|k| s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0));
    let (open, _) = joints(tree, &s);
    assert!(open < 1.0, "a joint stands {open:.2} mm open");
    let turn = bent(&s, branch);
    (s, turn)
}

/// The median turn of the branches of each girth after a stroke, and after
/// the brush has then been held for three seconds.
/// Each branch has a solver of its own, so they run side by side.
fn strokes(tree: &Tree, girths: &[(f64, f64)]) -> Vec<[f64; 2]> {
    let one = |branch: &Branch| {
        let (mut s, struck) = stroke(tree, branch);
        let held = STROKE + 1..=STROKE + 180;
        held.for_each(|k| s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0));
        [struck, bent(&s, branch)]
    };
    let of = |&(low, high): &(f64, f64)| {
        let all: Vec<[f64; 2]> = tree.branches(low, high).par_iter().map(one).collect();
        [0, 1].map(|k| median(all.iter().map(|m| m[k]).collect()))
    };
    girths.iter().map(of).collect()
}

/// A stroke bends branches of every girth a person can aim at, at once, and
/// the thicker the wood the less it gives, at the mean of the trees of `seeds`.
fn a_stroke_bends_the_branches_it_crosses(preset: Preset, seeds: &[u32]) {
    let mut held = [0.0; 3];
    for &seed in seeds {
        let mut family = preset.parameters();
        family.skeleton.seed = seed;
        let tree = Tree::of(mesh::drawn(&family).expect("a drawn preset"));
        let turns = strokes(&tree, &[(40.0, 120.0), (15.0, 40.0), (5.0, 15.0)]);
        println!("{preset:?} {seed}: {turns:.1?}");
        for (at, least) in turns.iter().zip([2.0, 5.0, 8.0]) {
            assert!(
                at[0] >= least,
                "{preset:?} {seed}: a stroke turns them {turns:.1?}"
            );
        }
        for (sum, at) in held.iter_mut().zip(&turns) {
            *sum += at[1] / seeds.len() as f64;
        }
    }
    // Boughs and twigs both go as far as the brush pushes them, some 15 degrees.
    assert!(
        held[0] < held[1] && held[1] < 1.05 * held[2],
        "{preset:?}: thicker wood gives less, held {held:.1?}"
    );
}

/// A branch that bears no shoot, a dead stub on the trunk for one, bends from
/// its own base too: each of the thickest, not their median.
#[test]
fn a_stroke_bends_a_bare_branch() {
    for preset in [
        Preset::NorwaySpruce,
        Preset::ScotsPine,
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
    ] {
        let tree = Tree::new(preset);
        let bare = tree.bare(2.5);
        let turns: Vec<f64> = bare.iter().map(|b| stroke(&tree, b).1).collect();
        println!("{preset:?}: {turns:.1?}");
        let least = turns.iter().fold(f64::MAX, |a, &b| a.min(b));
        assert!(!turns.is_empty() && least > 3.0, "{preset:?}: {turns:.1?}");
    }
}

#[test]
fn a_stroke_bends_the_branches_of_the_pine() {
    a_stroke_bends_the_branches_it_crosses(Preset::ScotsPine, &[42]);
}

#[test]
fn a_stroke_bends_the_branches_of_the_oak() {
    a_stroke_bends_the_branches_it_crosses(Preset::OregonWhiteOak, &[42]);
}

#[test]
fn a_stroke_bends_the_branches_of_the_birch() {
    // A birch's twigs give no more than its thinner boughs do, 14.6 degrees
    // each at the mean of four trees since its shoots hang (28 Dec 2026).
    a_stroke_bends_the_branches_it_crosses(Preset::SilverBirch, &[1, 2, 3, 4]);
}

/// What a cut leaves bends as wood does: a bough or a twig it ended turns from
/// its own base under a stroke, and none comes off its bearer, at rest, under
/// the hand (`stroke`) or in a strong wind.
///
/// A few stubs ride stiffly on their bearer. The solver gives a hinge to a
/// single run ten radii long, and a stub that forks close to its foot is
/// several shorter ones: 14 of 1,018 stubs over 24 spruces.
/// They are counted, and every other stub turns.
#[test]
fn what_a_cut_leaves_bends_and_stays_on() {
    for preset in [Preset::YoshinoCherry, Preset::OregonWhiteOak] {
        let mut stubs = 0;
        assert!(stiffest_stub(preset, 42, &mut stubs) < 1.0 && stubs > 0);
    }
    // On 1 of 24 spruces the median twig turns by 2.4 degrees and not by three;
    // it was 1, by 1.9, before trees bent by their load.
    // One cut in eight leaves a spruce no stub at all, so they are asked for
    // of the eight together. The first six left 45, and 18 since twigs differ
    // in strength, by chance: 24 spruces leave 472 stubs, and left 503.
    let mut stubs = 0;
    let spruce = |seed| stiffest_stub(Preset::NorwaySpruce, seed, &mut stubs);
    over_seeds("a cut spruce's stubs", 8, UNDER_ONE, spruce).holds(7, 3.1);
    assert!(stubs > 32, "the eight cuts left {stubs} stubs");
}

/// How little the stubs of `preset`, cut, give way to the hand, 1 at the bar:
/// a twentieth of a degree for each and three for the median.
fn stiffest_stub(preset: Preset, seed: u32, judged: &mut usize) -> f64 {
    let tree = Tree::cut(preset, 0.6, seed);
    let loosest = tree.loosest();
    assert!(
        loosest < 0.0,
        "{preset:?} {seed}: a foot stands {loosest:.2} mm off"
    );
    // The median turn, for boughs and for twigs, was measured at 5 to 11
    // degrees.
    let stiff = [(5.0, 120.0), (0.0, 5.0)].map(|(low, high)| {
        let stubs = spread(tree.stubs(low, high));
        let hinged = |s: &WindSolver, b: &Branch| s.limb_of(b.last) != s.limb_of(b.bearer);
        let struck = stubs.iter().map(|b| (b, stroke(&tree, b)));
        let (turns, rides): (Vec<_>, Vec<_>) = struck
            .map(|(b, (s, turn))| (turn, turn < 0.05 && !hinged(&s, b)))
            .unzip();
        let riding = rides.iter().filter(|&&r| r).count();
        println!("{preset:?} {seed}, {low} to {high} mm, {riding} ride: {turns:.2?}");
        assert!(
            riding <= 4,
            "{preset:?} {seed}: {riding} stubs without a hinge"
        );
        let own = turns.iter().zip(&rides).filter(|(_, &rides)| !rides);
        let each = own.map(|(t, _)| 0.05 / t);
        *judged += turns.len();
        // A cut may leave no stub of one of the two girths.
        let middle = (!turns.is_empty()).then(|| 3.0 / median(turns.clone()));
        worst_of(each.chain(middle))
    });
    let mut s = tree.solver();
    (1..=180).for_each(|k| s.advance(k as f32 / 60.0, 0.8, 0.6, 0.6));
    let (open, shared) = joints(&tree, &s);
    assert!(shared > 0 && open < 1.0, "a joint stands {open:.2} mm open");
    worst_of(stiff).max(0.)
}

/// A branch wakes where it hangs: exactly there on a tree at rest, and in a
/// strong wind about two centimetres off at the mean, for its bearer's frame
/// draws it a little too long or short asleep. It holds its joints while it is
/// pushed in that wind, and once wind and hand are gone every limb is back
/// exactly at rest and every branch asleep.
#[test]
fn a_branch_wakes_where_it_hangs_and_goes_back_to_rest() {
    // How far off a tree's tips wake in wind is chance: 16 to 32 mm by the
    // branch over eight birches, and 22 at the mean.
    let birches = [1, 2, 3, 4].map(|seed| {
        let mut birch = Preset::SilverBirch.parameters();
        birch.skeleton.seed = seed;
        wakes_and_rests(&Tree::of(mesh::drawn(&birch).expect("a drawn birch")))
    });
    let count: usize = birches.iter().map(|b| b.1).sum();
    assert!(
        count > 4000,
        "the brushes wake the branches of {count} runs"
    );
    let blown = birches.iter().map(|b| b.0).sum::<f64>() / 4.0;
    assert!(blown < 30.0, "waking in wind moves a tip {blown:.1} mm");
}

/// How far waking in wind moves the tips of `tree` it hands another limb, in
/// millimetres at the mean, and how many those are.
fn wakes_and_rests(tree: &Tree) -> (f64, usize) {
    let brush = tree.brush(&tree.branches(15.0, 40.0)[3]);
    let tips = |s: &WindSolver| -> Vec<Vec3> {
        let runs = 0..tree.built.curve.runs.len();
        runs.map(|i| drawn(s, i, tree.ends(i).1).0).collect()
    };
    // The millimetres waking moves the tips it hands another limb, at the
    // mean, and how many those are.
    let woken = |s: &mut WindSolver| {
        let runs = 0..tree.built.curve.runs.len();
        let was: Vec<u32> = runs.clone().map(|i| s.limb_of(i)).collect();
        let before = tips(s);
        s.set_contacts(&brush);
        s.wake();
        let after = tips(s);
        let handed: Vec<f64> = runs
            .filter(|&i| s.limb_of(i) != was[i])
            .map(|i| 1e3 * (after[i] - before[i]).length())
            .collect();
        (
            handed.iter().sum::<f64>() / handed.len() as f64,
            handed.len(),
        )
    };
    let (still, count) = woken(&mut tree.solver());
    assert!(count > 0, "the brush wakes a branch");
    assert!(still < 1e-3, "waking at rest moves a tip {still:.4} mm");

    let mut s = tree.solver();
    let (rest, own) = (s.poses().to_vec(), s.limb_count());
    let mut step = 0;
    let mut advance = |s: &mut WindSolver, strength| {
        step += 1;
        s.advance(step as f32 / 60.0, strength, 0.6, 0.6);
    };
    (0..180).for_each(|_| advance(&mut s, 0.8));
    let (blown, count) = woken(&mut s);
    println!("in wind {count} tips wake {blown:.1} mm off");
    (0..60).for_each(|_| advance(&mut s, 0.8));
    let (open, shared) = joints(tree, &s);
    println!("{shared} joints, the widest {open:.3} mm open");
    assert!(open < 1.0, "a joint stands {open:.2} mm open");

    s.set_contacts(&[]);
    for _ in 0..60 * 60 {
        if !s.touched() {
            break;
        }
        advance(&mut s, 0.0);
    }
    assert!(!s.touched(), "the tree comes to rest within a minute");
    assert_eq!(s.limb_count(), own);
    assert_eq!(s.poses(), rest);
    (blown, count)
}
