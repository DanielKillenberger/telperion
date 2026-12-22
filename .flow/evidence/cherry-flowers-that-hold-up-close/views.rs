//! Cherry stills at 30 cm, 1.5 m and 14 m, and the numbers beside them: the
//! opened flower's width, flowers a cluster, and the share of petals that cut
//! through a petal of a neighbouring flower in their own cluster.
//! Run as a temporary telperion-render example (copy to
//! `crates/telperion-render/examples/`):
//!   cherry_views <family.json | preset:id> <seed> <out dir> <label> [shots]
//! `shots` is a comma list of whole,mid,close (the default) and face, three
//! flowers seen from 10 cm down their own axes; `none` measures only.
//! CLUSTER=<n> takes the nth cluster in place of the first.
use std::{collections::HashMap, path::Path};
use telperion_core::{
    foliage::{withered, Element, Instances},
    math::Vec3,
    mesh, params,
    presets::{Family, Preset},
};
use telperion_render::{render, write_png, Camera, Gpu, Renderer, SceneRow, View, STILL_FORMAT};

const SIZE: (u32, u32) = (1600, 900);

fn family(arg: &str, seed: u32) -> Family {
    let mut f = match arg.strip_prefix("preset:") {
        Some(id) => Preset::from_id(id).unwrap().parameters(),
        None => {
            let text = std::fs::read_to_string(arg).unwrap();
            let rows = serde_json::from_str(&text).unwrap();
            params::overlay(&Preset::YoshinoCherry.parameters(), &rows).unwrap()
        }
    };
    f.skeleton.seed = seed;
    f
}

/// Each petal's triangles in the element: the pieces whose blade runs to the tip.
fn petals(e: &Element) -> Vec<Vec<[Vec3; 3]>> {
    let mut root: Vec<usize> = (0..e.positions.len()).collect();
    fn find(r: &mut [usize], mut i: usize) -> usize {
        while r[i] != i {
            r[i] = r[r[i]];
            i = r[i];
        }
        i
    }
    for t in e.indices.chunks_exact(3) {
        let a = find(&mut root, t[0] as usize);
        for k in &t[1..] {
            let b = find(&mut root, *k as usize);
            root[b] = a;
        }
    }
    let mut parts: HashMap<usize, Vec<[Vec3; 3]>> = HashMap::new();
    let mut tip: HashMap<usize, f32> = HashMap::new();
    for t in e.indices.chunks_exact(3) {
        let r = find(&mut root, t[0] as usize);
        parts
            .entry(r)
            .or_default()
            .push([0, 1, 2].map(|k| e.positions[t[k] as usize]));
        for k in t {
            let v = tip.entry(r).or_insert(f32::MIN);
            *v = v.max(e.coords[2 * *k as usize]);
        }
    }
    let mut out: Vec<_> = parts.into_iter().filter(|(r, _)| tip[r] > 0.9).collect();
    out.sort_by_key(|(r, _)| *r);
    out.into_iter().map(|(_, t)| t).collect()
}

/// Whether the segment `a`-`b` passes through triangle `t`.
fn pierces(a: Vec3, b: Vec3, t: &[Vec3; 3]) -> bool {
    let (d, e1, e2) = (b - a, t[1] - t[0], t[2] - t[0]);
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-18 {
        return false;
    }
    let s = a - t[0];
    let u = s.dot(p) / det;
    let q = s.cross(e1);
    let v = d.dot(q) / det;
    let w = e2.dot(q) / det;
    u >= 0. && v >= 0. && u + v <= 1. && (0. ..=1.).contains(&w)
}

fn cross(a: &[[Vec3; 3]], b: &[[Vec3; 3]]) -> bool {
    let edges = |t: &[Vec3; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    let ball = |t: &[Vec3; 3]| {
        let c = (t[0] + t[1] + t[2]) * (1. / 3.);
        (c, t.iter().map(|v| (*v - c).length()).fold(0., f64::max))
    };
    let balls: Vec<_> = b.iter().map(ball).collect();
    a.iter().any(|x| {
        let (c, r) = ball(x);
        b.iter().zip(&balls).any(|(y, (d, q))| {
            (c - *d).length() <= r + q
                && (edges(x).iter().any(|(p, q)| pierces(*p, *q, y))
                    || edges(y).iter().any(|(p, q)| pierces(*p, *q, x)))
        })
    })
}

/// Runs of florets that share a seat, as the core lays an inflorescence.
fn clusters(o: &Instances, f: &Family) -> Vec<(Vec3, Vec<usize>)> {
    let mut out: Vec<(Vec3, Vec<usize>)> = Vec::new();
    let mut run = Vec::new();
    let seat = |i: usize| {
        let m = o.matrix(i).map(f64::from);
        let share = o.development.get(i).map_or(1., |d| f64::from(d[3]) / 255.);
        o.position(i) - Vec3::new(m[4], m[5], m[6]).normalized() * (f.bloom.pedicel * share)
    };
    for i in 0..o.len() {
        if withered(o.leaves[i]) {
            out.push((o.position(i), std::mem::take(&mut run)));
        } else if f.bloom.rachis > 0. {
            run.push(i);
        } else {
            match out.last_mut() {
                Some((s, r)) if (*s - seat(i)).length() < 5e-4 => r.push(i),
                _ => out.push((seat(i), vec![i])),
            }
        }
    }
    out
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let f = family(&args[1], args[2].parse().unwrap());
    let (root, label) = (Path::new(&args[3]), &args[4]);
    std::fs::create_dir_all(root).unwrap();
    let shots = args.get(5).map_or("whole,mid,close", String::as_str);
    let t = mesh::drawn(&f).unwrap();
    let o = t.organ.as_ref().expect("no flowers");
    let s = &o.instances;
    let blades = petals(&o.element);
    let point = |i: usize, v: Vec3, share: f64| {
        let m = s.matrix(i).map(f64::from);
        let v = v * share;
        Vec3::new(
            m[0] * v.x + m[4] * v.y + m[8] * v.z + m[12],
            m[1] * v.x + m[5] * v.y + m[9] * v.z + m[13],
            m[2] * v.x + m[6] * v.y + m[10] * v.z + m[14],
        )
    };
    let scale = |i: usize| {
        let m = s.matrix(i).map(f64::from);
        Vec3::new(m[4], m[5], m[6]).length()
            * s.development.get(i).map_or(1., |d| f64::from(d[0]) / 255.)
    };
    let groups = clusters(s, &f);
    // The flower's width: its petals' reach from the axis, twice.
    let reach = blades
        .iter()
        .flatten()
        .flatten()
        .map(|v| v.x.hypot(v.z))
        .fold(0., f64::max);
    let mut wide: Vec<f64> = (0..s.len())
        .filter(|&i| !withered(s.leaves[i]))
        .map(|i| 2000. * reach * scale(i))
        .collect();
    wide.sort_by(f64::total_cmp);
    let at = |q: f64| wide[((wide.len() - 1) as f64 * q) as usize];
    let area: f64 = wide
        .iter()
        .map(|w| (w / 2000.).powi(2) * std::f64::consts::PI)
        .sum();
    let group: HashMap<usize, usize> = groups
        .iter()
        .enumerate()
        .flat_map(|(g, (_, run))| run.iter().map(move |&i| (i, g)))
        .collect();
    let place = |i: usize| -> Vec<Vec<[Vec3; 3]>> {
        let share = s.development.get(i).map_or(1., |d| f64::from(d[0]) / 255.);
        let tri = |t: &[Vec3; 3]| t.map(|v| point(i, v, share));
        blades.iter().map(|b| b.iter().map(tri).collect()).collect()
    };
    // Every flower by the cell its base stands in, a flower's width wide.
    let cell = 2.2 * reach * wide[wide.len() - 1] / (2000. * reach);
    let key = |v: Vec3| [v.x, v.y, v.z].map(|c| (c / cell).floor() as i32);
    let mut grid: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for &i in group.keys() {
        grid.entry(key(s.position(i))).or_default().push(i);
    }
    // Petals counted, crossing one of their own cluster, crossing any.
    let (mut all, mut cut, mut any) = (0usize, 0usize, 0usize);
    let step = (groups.len() / 400).max(1);
    for (g, (_, run)) in groups.iter().enumerate().step_by(step) {
        for &i in run {
            let [x, y, z] = key(s.position(i));
            let near: Vec<(bool, Vec<Vec<[Vec3; 3]>>)> = (0..27)
                .filter_map(|k| grid.get(&[x + k % 3 - 1, y + k / 3 % 3 - 1, z + k / 9 - 1]))
                .flatten()
                .filter(|&&j| j != i && (s.position(j) - s.position(i)).length() < cell)
                .map(|&j| (group[&j] == g, place(j)))
                .collect();
            for petal in &place(i) {
                let own = |own: bool| {
                    let mut near = near.iter().filter(|(o, _)| *o == own);
                    near.any(|(_, f)| f.iter().any(|other| cross(petal, other)))
                };
                let (inside, outside) = (own(true), own(false));
                all += 1;
                cut += usize::from(inside);
                any += usize::from(inside || outside);
            }
        }
    }
    println!(
        "{label}: clusters {} florets {} a cluster {:.2}; width mm p5 {:.1} p50 {:.1} p95 {:.1} max {:.1}; \
         flower area {:.1} m2; petals crossing one of their own cluster {:.1}% ({cut}/{all}), any flower {:.1}%; triangles a flower {:?}",
        groups.len(),
        wide.len(),
        wide.len() as f64 / groups.len() as f64,
        at(0.05), at(0.5), at(0.95), at(1.),
        area,
        100. * cut as f64 / all as f64,
        100. * any as f64 / all as f64,
        o.element.levels.iter().map(|l| l.indices.len() / 3).collect::<Vec<_>>(),
    );
    if shots == "none" {
        return;
    }
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_figure(false);
    r.set_view(View::Whole);
    r.submit(&t).unwrap();
    r.set_family(&f);
    r.set_scene(SceneRow {
        sun_azimuth: 45.,
        sun_elevation: 35.,
        ..Default::default()
    });
    let mut save = |shot: &str, c: Camera| {
        let still = render(&mut r, &c, SIZE.0, SIZE.1).unwrap();
        write_png(&root.join(format!("{label}-{shot}.png")), &still).unwrap();
        println!("{label}-{shot} {:?}", still.stats);
        let xyz = |v: Vec3| [v.x, v.y, v.z];
        println!(
            "camera {shot} {:?} {:?} {}",
            xyz(c.position),
            xyz(c.target),
            c.field_of_view
        );
    };
    let cam = |target: Vec3, position: Vec3, field_of_view: f64| Camera {
        target,
        position,
        field_of_view,
        near: 0.005,
        far: 900.,
    };
    if shots.contains("face") {
        let sun = Vec3::new(1., 0.8, 1.).normalized();
        let axis = |i: usize| {
            let m = s.matrix(i).map(f64::from);
            Vec3::new(m[4], m[5], m[6]).normalized()
        };
        let mut lit: Vec<usize> = (0..s.len())
            .filter(|&i| !withered(s.leaves[i]) && scale(i) > 0.9)
            .collect();
        lit.sort_by(|a, b| {
            let rank = |i: usize| axis(i).dot(sun) + 0.1 * s.position(i).dot(sun);
            rank(*b).total_cmp(&rank(*a))
        });
        for k in 0..3 {
            let i = lit[k * 5];
            let c = s.position(i);
            save(&format!("face-{k}"), cam(c, c + axis(i) * 0.1, 30.));
        }
    }
    if shots.contains("whole") {
        let dir = Vec3::new(1., 0., 1.).normalized();
        save("14m", cam(Vec3::Y * 3.9, dir * 14. + Vec3::Y * 1.7, 56.));
    }
    // Full clusters on the lit side at eye level or a little over, whose
    // shoot stands across the view.
    let sight = Vec3::new(1., 0.12, 1.).normalized();
    let centre =
        |run: &[usize]| run.iter().fold(Vec3::ZERO, |a, &i| a + s.position(i)) / run.len() as f64;
    let full = groups.iter().map(|(_, r)| r.len()).max().unwrap();
    let mut best: Vec<_> = groups
        .iter()
        .filter(|(p, run)| {
            run.len() * 10 >= full * 9
                && (1.6..3.6).contains(&p.y)
                && run.iter().map(|&i| scale(i)).sum::<f64>() / run.len() as f64 > 0.5
        })
        .collect();
    best.sort_by(|a, b| b.0.dot(sight).total_cmp(&a.0.dot(sight)));
    let first: usize = std::env::var("CLUSTER").map_or(0, |n| n.parse().unwrap());
    for (k, (seat, run)) in best.iter().skip(first).step_by(7).take(3).enumerate() {
        let c = (centre(run) + *seat) * 0.5;
        if shots.contains("mid") && k == 0 {
            save("1m5", cam(c, c + sight * 1.5, 40.));
        }
        if shots.contains("close") {
            save(
                &format!("30cm-{}", ["a", "b", "c"][k]),
                cam(c, c + sight * 0.3, 30.),
            );
        }
    }
}
