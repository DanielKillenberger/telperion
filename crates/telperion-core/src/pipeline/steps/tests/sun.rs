//! The sun on a step's leaves beside the sun on the tree's: both are looked at
//! in depth, from the eye and from the sun, as a game's shadow map does.
use super::*;
use crate::over_seeds::{over_seeds, worst_of};
use crate::pipeline::foliage::margin::between;

const EDGE: usize = 1024;
/// The bias of the shadow map, in metres.
const BIAS: f64 = 0.05;

/// A triangle, and where its corners lie on the leaf if it is one.
type Shown = ([Vec3; 3], Option<[[f32; 2]; 3]>);

/// What calls back with every triangle there is. A tree has too many to hold
/// them all.
type Told<'a> = &'a dyn Fn(&mut dyn FnMut(&Shown));

/// What stands nearest along one direction, in metres, over an even grid.
struct Depth {
    axes: [Vec3; 3],
    scale: f64,
    middle: Vec3,
    /// How near it is, and the way it faces if it is a leaf.
    near: Vec<(f64, Option<Vec3>)>,
}

impl Depth {
    fn of(shown: Told, cut: Option<&Cut>, to: Vec3, (low, high): (Vec3, Vec3)) -> Self {
        let to = to.normalized();
        let side = if to.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
        let across = side.cross(to).normalized();
        let mut depth = Self {
            axes: [across, to.cross(across), to],
            scale: EDGE as f64 / (1.1 * (high - low).length()),
            middle: low.lerp(high, 0.5),
            near: vec![(f64::MIN, None); EDGE * EDGE],
        };
        shown(&mut |t| depth.draw(t, cut));
        depth
    }

    fn at(&self, p: Vec3) -> [f64; 3] {
        let p = p - self.middle;
        let [x, y, near] = self.axes.map(|a| p.dot(a));
        let [x, y] = [x, y].map(|v| v * self.scale + EDGE as f64 / 2.0);
        [x, y, near]
    }

    fn draw(&mut self, (t, on): &Shown, cut: Option<&Cut>) {
        let c = t.map(|p| self.at(p));
        let across = |p: [f64; 3], q: [f64; 3], x: f64, y: f64| {
            (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])
        };
        let area = across(c[0], c[1], c[2][0], c[2][1]);
        let ends = |k: usize| {
            let low = c.iter().map(|c| c[k]).fold(f64::MAX, f64::min) - 0.5;
            let high = c.iter().map(|c| c[k]).fold(f64::MIN, f64::max) + 0.5;
            low.ceil().max(0.0) as usize..high.floor().clamp(0.0, EDGE as f64) as usize
        };
        if area.abs() < 1e-12 {
            return;
        }
        let face = (t[1] - t[0]).cross(t[2] - t[0]).normalized();
        for (x, y) in ends(1).flat_map(|y| ends(0).map(move |x| (x, y))) {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let by = [1, 2, 0].map(|k| across(c[k], c[(k + 1) % 3], px, py) / area);
            let near = (0..3).map(|k| by[k] * c[k][2]).sum();
            let held = &mut self.near[y * EDGE + x];
            let inside = by.iter().all(|b| *b >= 0.0) && near > held.0;
            let holds = |on: &[[f32; 2]; 3]| cut.is_none_or(|cut| cut.holds(between(on, by)));
            if inside && on.as_ref().is_none_or(holds) {
                *held = (near, on.map(|_| face));
            }
        }
    }

    /// Of the leaves seen here, the share that `sun` sees too, each asked from
    /// off its own face as a shadow map's bias along the normal does.
    fn reached(&self, sun: &Depth) -> f64 {
        let leaves = self.near.iter().enumerate();
        let leaves = leaves.filter_map(|(i, (near, face))| Some((i, *near, (*face)?)));
        let lit = |(i, near, face): (usize, f64, Vec3)| {
            let at = |v: usize| (v as f64 + 0.5 - EDGE as f64 / 2.0) / self.scale;
            let place = [at(i % EDGE), at(i / EDGE), near];
            let p = (0..3).fold(self.middle, |p, k| p + self.axes[k] * place[k]);
            let [x, y, own] = sun.at(p + face * (BIAS * face.dot(sun.axes[2]).signum()));
            u32::from(sun.near[y as usize * EDGE + x as usize].0 < own + 1e-3)
        };
        let (all, lit) = leaves.fold((0, 0), |(all, sum), leaf| (all + 1, sum + lit(leaf)));
        f64::from(lit) / f64::from(all.max(1))
    }
}

fn triangles(points: &[Vec3], indices: &[u32], on: Option<&[f32]>) -> Vec<Shown> {
    let place = |on: &[f32], v: u32| on.as_chunks::<2>().0[v as usize];
    let shown = |t: &[u32; 3]| {
        let on = on.map(|on| t.map(|v| place(on, v)));
        (t.map(|v| points[v as usize]), on)
    };
    indices.as_chunks::<3>().0.iter().map(shown).collect()
}

// One test a tree, so that each has a process and its memory to itself.
#[test]
fn the_sun_reaches_a_spruces_steps_as_the_spruce() {
    as_much_sun_as(Preset::NorwaySpruce, 9.0);
}

#[test]
fn the_sun_reaches_a_pines_steps_as_the_pine() {
    // With the sun behind the eye a pine's steps are 8 % too bright, of the tenth
    // allowed, so about seven of ten pines keep the bar: 68 of 96 before shoots
    // differed in strength and 69 since, and of the 24 asked here 19 and 16.
    let (kind, age) = (Preset::ScotsPine, Some(12.0));
    let pine = |f: Family| off(&in_the_sun(&aged(kind, age, f.skeleton.seed)));
    let pine = each_seed((kind, age), 24, pine);
    over_seeds("a pine's steps in the sun", 24, 1.0, pine).holds(15, 2.1);
}

#[test]
fn the_sun_reaches_a_maples_steps_as_the_maple() {
    // Owner, 30 Dec 2026. The mean of 24 takes .93 of its sun with the sun beyond
    // the tree and 1.07 with it behind the eye.
    as_much_sun_over_24(Preset::JapaneseMaple, 15.0);
}

/// The mean of 24 trees has the trees' own sun within a tenth, for each of the
/// two suns, and none goes past 2.1 times the bar of a single tree. How many
/// keep that bar is told, and fails nothing.
fn as_much_sun_over_24(preset: Preset, age: f64) {
    let told = |seed: u32| {
        let mut family = aged(preset, Some(age), 0);
        family.skeleton.seed = seed;
        in_the_sun(&family)
    };
    let trees: Vec<_> = (1..=24).into_par_iter().map(told).collect();
    let one = |seed: u32| off(&trees[seed as usize - 1]);
    let name = format!("{preset:?}: a tree's steps in the sun");
    let survey = over_seeds(&name, 24, 1.0, one);
    let suns = [0, 1].map(|sun| {
        let steps = trees.iter().map(|said| &said[sun].1);
        let means = steps.map(|of| of.iter().sum::<f64>() / of.len() as f64);
        means.sum::<f64>() / 24.0
    });
    println!("{preset:?}: beyond and behind {suns:.4?} of the trees' own sun");
    let held = suns.iter().all(|sun| (sun - 1.0).abs() <= 0.1);
    assert!(held, "{preset:?}: {suns:.4?}");
    survey.holds(0, 2.1);
}

/// Asked of the sun beyond the tree, where a step takes all of its share, and
/// of the sun behind the eye. One step of a few hundred triangles from one side
/// strays by chance, so a tree is held by the mean of its steps.
fn as_much_sun_as(preset: Preset, age: f64) {
    let said = in_the_sun(&aged(preset, Some(age), 0));
    assert!(off(&said) <= 1.0, "{said:.2?}");
}

/// How far the sun on the steps is off that on the tree, 1 at the bar: a tenth
/// for the mean of the steps, a fifth for each.
fn off(said: &[(String, Vec<f64>)]) -> f64 {
    worst_of(said.iter().flat_map(|(name, shares)| {
        println!("{name}: {shares:.2?}");
        let mean = shares.iter().sum::<f64>() / shares.len() as f64;
        let each = shares.iter().map(|share| (share - 1.0).abs() / 0.2);
        each.chain([(mean - 1.0).abs() / 0.1]).collect::<Vec<_>>()
    }))
}

/// What the sun reaches of each step's leaves, over what it does of the tree's.
fn in_the_sun(family: &Family) -> [(String, Vec<f64>); 2] {
    let g = grown(family);
    let (element, leaves) = g.leaves.as_ref().unwrap();
    let cut = Cut::of(element);
    let wood = |s: &Step| triangles(&points(&s.wood.positions), &s.wood.indices, None);
    let limbs = wood(g.steps.last().unwrap());
    let leaf = |i: usize| {
        let m = leaves.matrix(i);
        let place = |p: &Vec3| crate::foliage::transform_point(&m, *p);
        let on: Vec<_> = element.positions.iter().map(place).collect();
        triangles(&on, &element.indices, Some(&element.coords))
    };
    let tree = |to: &mut dyn FnMut(&Shown)| {
        limbs.iter().for_each(&mut *to);
        (0..leaves.len()).for_each(|i| leaf(i).iter().for_each(&mut *to));
    };
    let corners = limbs.iter().flat_map(|t| t.0);
    let held = boxes::extent(corners.chain((0..leaves.len()).flat_map(&leaf).flat_map(|t| t.0)));
    // From two sides, a quarter of a turn apart.
    let eyes = [Vec3::new(0.8, 0.0, 0.6), Vec3::new(-0.6, 0.0, 0.8)];
    [("beyond", -1.0), ("behind", 1.0)].map(|(name, toward)| {
        let sun = |eye: Vec3| (eye * toward + Vec3::Y * 0.8).normalized();
        let reached = |shown: Told| {
            let depth = |to| Depth::of(shown, cut.as_ref(), to, held);
            let from = |&eye: &Vec3| depth(eye).reached(&depth(sun(eye)));
            eyes.iter().map(from).sum::<f64>()
        };
        let whole = reached(&tree);
        // `tree_within` of `crown_light.wgsl`.
        let aside = 0.5 * (eyes[0] - sun(eyes[0])).length();
        let share = |s: &Step| {
            let f = &s.foliage;
            let mut shown = wood(s);
            shown.extend(triangles(
                &points(&f.positions),
                &f.indices,
                Some(&f.coords),
            ));
            let lit = f.normals.as_chunks::<4>().0.iter().map(|n| f64::from(n[3]));
            let lit = lit.sum::<f64>() / 127.0 / f.keys.len() as f64;
            reached(&|to| shown.iter().for_each(to)) * (1.0 - aside * (1.0 - lit)) / whole
        };
        (
            format!("the sun {name}"),
            g.steps.iter().map(share).collect(),
        )
    })
}
