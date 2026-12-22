//! What Studio's brush moves, by branch radius (`pushing-moves-branches-not-only-twigs`
//! R1): a preset at its own seed and age, seen from the pose Studio opens on,
//! with a stroke dragged across one branch at a time the way
//! `packages/render/limb-poke.ts` sends it. For each band of radius it prints
//! how far the branch turned about its own base and how far its tip went past
//! what bears it, a third of a second, one and three seconds into the push.
//!
//!   cargo run --profile ci -p telperion-core --example push_reach -- norway-spruce
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
    wind::{Contact, WindSolver},
};

/// Studio's canvas at 1280x900, and what `limb-poke.ts` lays along the ray.
const CANVAS: (f64, f64) = (914.0, 705.0);
const FOV: f64 = 38.0;
const PUSH: f64 = 8.0;
/// A drag of 80 px in a third of a second, then held.
const DRAG_PX: f64 = 80.0;
const DRAG_STEPS: usize = 20;
/// The frames the branches are measured at.
const AT: [usize; 3] = [20, 60, 180];
/// Branches measured in each band of radius, in millimetres.
const BANDS: [(f64, f64); 7] = [
    (80.0, 1e9),
    (40.0, 80.0),
    (20.0, 40.0),
    (10.0, 20.0),
    (5.0, 10.0),
    (2.5, 5.0),
    (0.0, 2.5),
];
const EACH: usize = 60;

struct View {
    eye: Vec3,
    forward: Vec3,
    right: Vec3,
    up: Vec3,
    /// Pixels a metre covers at a metre's depth.
    focal: f64,
}

impl View {
    /// `hero_pose` at Studio's canvas.
    fn hero(built: &TreeMesh) -> Self {
        let (lo, hi) = (built.bounds.min, built.bounds.max);
        let (half, centre) = ((hi - lo) * 0.5, (lo + hi) * 0.5);
        let (rise, run) = 13.415_f64.to_radians().sin_cos();
        let (across, along) = 115.0_f64.to_radians().sin_cos();
        let back = Vec3::new(run * across, rise, run * along);
        let right = Vec3::Y.cross(back).normalized();
        let up = back.cross(right);
        let t = (FOV.to_radians() / 2.0).tan();
        let aspect = CANVAS.0 / CANVAS.1;
        let reach = [
            up * (1.15 / t),
            up * (-1.15 / t),
            right * (1.15 / (t * aspect)),
            right * (-1.15 / (t * aspect)),
        ]
        .into_iter()
        .map(|e| {
            let d = back + e;
            Vec3::new(half.x * d.x, half.y * d.y, half.z * d.z).length()
        })
        .fold(0.0, f64::max);
        Self {
            eye: centre + back * reach,
            forward: back * -1.0,
            right,
            up,
            focal: CANVAS.1 / (2.0 * t),
        }
    }

    fn pixel(&self, p: Vec3) -> (f64, f64) {
        let d = p - self.eye;
        let z = d.dot(self.forward);
        (
            d.dot(self.right) * self.focal / z,
            d.dot(self.up) * self.focal / z,
        )
    }

    /// `brush` of a pointer at `(x, y)` pixels from the middle, dragged along
    /// the screen direction `drag`.
    fn brush(&self, built: &TreeMesh, (x, y): (f64, f64), drag: (f64, f64)) -> Vec<Contact> {
        let (lo, hi) = (built.bounds.min, built.bounds.max);
        let size = hi - lo;
        let radius = 0.17 * size.x.max(size.y).max(size.z);
        let ray = self.forward + self.right * (x / self.focal) + self.up * (y / self.focal);
        let depth = ((lo + hi) * 0.5 - self.eye).dot(self.forward);
        let centre = self.eye + ray * depth;
        let ray = ray.normalized();
        let mid = ((lo - centre).dot(ray) + (hi - centre).dot(ray)) / 2.0;
        let span = (ray.x * size.x).abs() + (ray.y * size.y).abs() + (ray.z * size.z).abs();
        let steps = (span / (0.75 * radius)).ceil().max(1.0) as usize;
        let push = (self.right * drag.0 + self.up * drag.1) * PUSH;
        (0..=steps)
            .map(|i| {
                let at = centre + ray * (mid + span * (i as f64 / steps as f64 - 0.5));
                Contact::new(f3(at), radius as f32, f3(push)).unwrap()
            })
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
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

/// One branch at one time: degrees it turned about its own base, past what
/// bears it, how far its tip went past there, and how far all told, in metres.
#[derive(Clone, Copy)]
struct Moved {
    turned: f64,
    own: f64,
    all: f64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let preset = Preset::from_id(&args[1]).expect("a preset id");
    let mut family = preset.parameters();
    if let Some(age) = args.get(2) {
        family.age = age.parse().expect("an age in years");
    }
    let built = mesh::drawn(&family).expect("a drawn tree");
    let curve = &built.curve;
    let mut rest = WindSolver::default();
    rest.set_tree(curve, built.motion, built.bounds, None, None);
    let view = View::hero(&built);
    let size = built.bounds.max - built.bounds.min;
    println!(
        "{} seed {} age {}: {} runs, {} limbs, {:.1} m tall, brush radius {:.2} m",
        args[1],
        family.skeleton.seed,
        family.age,
        curve.runs.len(),
        rest.limb_count(),
        size.y,
        0.17 * size.x.max(size.y).max(size.z)
    );
    let branches = branches(&built);
    println!("radius mm      | count | own limb | length m | turned deg at 0.33 1 3 s | tip past bearer cm      | tip all told cm");
    for (low, high) in BANDS {
        let band: Vec<&Branch> = branches
            .iter()
            .filter(|b| {
                let r = 1000.0 * curve.runs[b.first].largest_radius;
                r >= low && r < high && (b.tip - b.base).length() > 0.1
            })
            .collect();
        if band.is_empty() {
            continue;
        }
        let step = (band.len() as f64 / EACH as f64).max(1.0);
        let picked: Vec<&Branch> = (0..EACH.min(band.len()))
            .map(|k| band[(k as f64 * step) as usize])
            .collect();
        let limb = |i: usize| rest.run_to_limb()[i];
        let own = band
            .iter()
            .filter(|b| limb(b.last) != limb(b.bearer))
            .count();
        let out: Vec<[Moved; AT.len()]> = picked.iter().map(|b| stroke(&built, &view, b)).collect();
        let of = |f: &dyn Fn(&Moved) -> f64| {
            let at = |t: usize| median(out.iter().map(|m| f(&m[t])).collect());
            [at(0), at(1), at(2)]
        };
        let (turn, past, all) = (of(&|m| m.turned), of(&|m| m.own), of(&|m| m.all));
        println!(
            "{low:>5} to {:<5} | {:>5} | {:>7}% | {:>8.2} | {:6.2} {:6.2} {:6.2}    | {:6.1} {:6.1} {:6.1}    | {:6.1} {:6.1} {:6.1}",
            if high > 1e6 { "up".into() } else { high.to_string() },
            band.len(),
            100 * own / band.len(),
            median(picked.iter().map(|b| (b.tip - b.base).length()).collect()),
            turn[0], turn[1], turn[2],
            100.0 * past[0], 100.0 * past[1], 100.0 * past[2],
            100.0 * all[0], 100.0 * all[1], 100.0 * all[2],
        );
    }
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

fn branches(built: &TreeMesh) -> Vec<Branch> {
    let curve = &built.curve;
    let points = |i: usize| curve.run_points(&curve.runs[i]);
    let plain = |i: usize| {
        let run = &curve.runs[i];
        !run.trunk && !run.root && run.parent != u32::MAX
    };
    // A run goes on from its parent when it starts where that one ends.
    let goes_on = |i: usize| {
        let parent = curve.runs[i].parent as usize;
        let end = points(parent).last().unwrap();
        plain(parent) && (points(i)[0].centre - end.centre).length() <= end.radius
    };
    let mut ended = vec![true; curve.runs.len()];
    for i in (0..ended.len()).filter(|&i| plain(i) && goes_on(i)) {
        ended[curve.runs[i].parent as usize] = false;
    }
    (0..ended.len())
        .filter(|&i| plain(i) && ended[i])
        .map(|last| {
            let mut first = last;
            while goes_on(first) {
                first = curve.runs[first].parent as usize;
            }
            Branch {
                first,
                last,
                bearer: curve.runs[first].parent as usize,
                base: points(first)[0].centre,
                tip: points(last).last().unwrap().centre,
            }
        })
        .collect()
}

/// Drags the brush across `branch`, square to it on the canvas, and reads
/// the branch at each time of `AT`.
fn stroke(built: &TreeMesh, view: &View, branch: &Branch) -> [Moved; AT.len()] {
    let curve = &built.curve;
    let (a, b) = (branch.base, branch.tip);
    let aim = view.pixel(a + (b - a) * 0.6);
    let (pa, pb) = (view.pixel(a), view.pixel(b));
    let on = (pb.0 - pa.0).hypot(pb.1 - pa.1).max(1e-6);
    let drag = (-(pb.1 - pa.1) / on, (pb.0 - pa.0) / on);
    let mut s = WindSolver::default();
    s.set_tree(curve, built.motion, built.bounds, None, None);
    let mut out = [Moved {
        turned: 0.0,
        own: 0.0,
        all: 0.0,
    }; AT.len()];
    for k in 1..=AT[AT.len() - 1] {
        let share = (k as f64 / DRAG_STEPS as f64).min(1.0) - 0.5;
        let at = (
            aim.0 + drag.0 * DRAG_PX * share,
            aim.1 + drag.1 * DRAG_PX * share,
        );
        s.set_contacts(&view.brush(built, at, drag));
        s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0);
        let Some(n) = AT.iter().position(|&f| f == k) else {
            continue;
        };
        let at = |run: usize, p: Vec3| deform(&s, s.run_to_limb()[run], f3(p));
        let (_, q) = at(branch.bearer, a);
        let (base, tip) = (v3(at(branch.first, a).0), v3(at(branch.last, b).0));
        let (was, now) = (turned(q, b - a), tip - base);
        let cos = was.dot(now) / (was.length() * now.length());
        out[n] = Moved {
            turned: cos.clamp(-1.0, 1.0).acos().to_degrees(),
            own: (now - was).length(),
            all: (tip - b).length(),
        };
    }
    out
}

/// What the shaders draw of the rest point `p`.
fn deform(s: &WindSolver, limb: u32, p: [f32; 3]) -> ([f32; 3], [f32; 4]) {
    s.deform(limb, p).expect("a limb of the tree")
}
