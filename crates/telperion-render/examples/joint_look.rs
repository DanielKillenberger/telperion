//! Scratch: how a tree's shoots are spread in length and width, and close
//! stills of one twig. `twig_look <preset> <seed> <out> <tag> [cameras.json]`
//! FAMILY lays a saved tree; STILLS=0 only measures; TIMES=n builds n times.
use std::{collections::HashMap, path::PathBuf, time::Instant};
use telperion_core::{math::Vec3, mesh, presets::Preset, tree::NodeKind};
use telperion_render::{render, write_png, Camera, Gpu, Renderer, SceneRow, View, STILL_FORMAT};
#[path = "headless/family.rs"]
mod saved;

struct Shoot { limb: usize, order: usize, len: f64, wide: f64, tip: f64, foot: u32 }

fn quant(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    if v.is_empty() { 0. } else { v[((v.len() - 1) as f64 * q) as usize] }
}
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }
fn spread(v: &[f64]) -> (f64, f64, f64) {
    let m = mean(v);
    let s = mean(&v.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt();
    let k = mean(&v.iter().map(|x| ((x - m) / s).powi(3)).collect::<Vec<_>>());
    (m, s / m, k)
}
fn fit(l: &[f64], r: &[f64]) -> (f64, f64) {
    let (a, b): (Vec<_>, Vec<_>) = l.iter().zip(r).map(|(l, r)| (l.ln(), r.ln())).unzip();
    let (ma, mb) = (mean(&a), mean(&b));
    let c = mean(&a.iter().zip(&b).map(|(x, y)| (x - ma) * (y - mb)).collect::<Vec<_>>());
    let va = mean(&a.iter().map(|x| (x - ma).powi(2)).collect::<Vec<_>>());
    let vb = mean(&b.iter().map(|x| (x - mb).powi(2)).collect::<Vec<_>>());
    (c / va, c / (va * vb).sqrt())
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let preset = Preset::from_id(&a[0]).expect("preset");
    let mut family = preset.parameters();
    if let Ok(p) = std::env::var("FAMILY") { family = saved::laid(family, Some(p.as_ref()), "FAMILY").unwrap(); }
    family.skeleton.seed = a[1].parse().unwrap();
    if let Ok(v) = std::env::var("AGE") { family.age = v.parse().unwrap(); }
    let out = PathBuf::from(&a[2]);
    std::fs::create_dir_all(&out).unwrap();
    let tag = &a[3];
    let n: usize = std::env::var("TIMES").map_or(1, |n| n.parse().unwrap());
    let mut times = Vec::new();
    let mut made = None;
    for _ in 0..n {
        drop(made.take());
        let t = Instant::now();
        made = Some(mesh::drawn_with_tree(&family).unwrap());
        times.push(t.elapsed().as_secs_f64());
    }
    let (tree, m) = made.unwrap();
    let nodes = &tree.nodes;
    // The first-order limb each node is on.
    let mut limb = vec![usize::MAX; nodes.len()];
    let mut order = vec![0usize; nodes.len()];
    let mut runs: HashMap<u32, Vec<usize>> = HashMap::new();
    for i in 1..nodes.len() {
        let p = nodes[i].parent.unwrap() as usize;
        limb[i] = if limb[p] != usize::MAX { limb[p] } else if nodes[i].stem { usize::MAX } else { i };
        if nodes[i].kind == NodeKind::Twig {
            order[i] = if nodes[p].kind != NodeKind::Twig { 1 } else { order[p] + usize::from(nodes[p].branch != nodes[i].branch) };
            runs.entry(nodes[i].branch).or_default().push(i);
        }
    }
    let mut shoots = Vec::new();
    for (_, run) in &runs {
        let foot = nodes[run[0]].parent.unwrap();
        let hidden = if order[run[0]] == 1 { nodes[foot as usize].radius } else { 0. };
        let (mut at, mut from, mut r0) = (0., nodes[foot as usize].position, nodes[run[0]].start_radius);
        let want = hidden + 0.02;
        let mut wide = None;
        for &i in run {
            let step = (nodes[i].position - from).length();
            if at + step >= want && wide.is_none() && step > 0. {
                wide = Some(r0 + (nodes[i].radius - r0) * (want - at) / step);
            }
            at += step;
            from = nodes[i].position;
            r0 = nodes[i].radius;
        }
        shoots.push(Shoot { limb: limb[run[0]], order: order[run[0]], len: (at - hidden).max(0.001), wide: wide.unwrap_or(r0), tip: r0, foot });
    }
    let (mut lo, mut hi, mut wide2) = (f64::MAX, 0f64, 0f64);
    for p in &m.curve.points { lo = lo.min(p.centre.y); hi = hi.max(p.centre.y); wide2 = wide2.max(p.centre.x.hypot(p.centre.z)); }
    let mut reach: Vec<f64> = m.curve.points.iter().filter(|p| p.centre.y > 0.5).map(|p| p.centre.x.hypot(p.centre.z)).collect();
    let r99 = quant(&mut reach, 0.99);
    let leaf: f64 = m.foliage.instances.matrices().map(|m| f64::from(m[0] * m[0] + m[1] * m[1] + m[2] * m[2])).sum();
    let total: f64 = shoots.iter().map(|s| s.len).sum();
    println!("{} seed {} {tag}: height {hi:.2} crown half-width max {wide2:.2} p99 {r99:.2}; leaves {} area-ish {leaf:.1}; nodes {} points {} runs {} clusters {}; shoots {} total {total:.0} m; build s {:.2}",
        a[0], a[1], m.foliage.instances.len(), nodes.len(), m.curve.points.len(), m.curve.runs.len(), m.curve.clusters.len(), shoots.len(), quant(&mut times, 0.5));
    println!("  short (<5 cm) {:.2} a metre; <2 cm {:.2}; tips {:.2} a metre", shoots.iter().filter(|s| s.len < 0.05).count() as f64 / total, shoots.iter().filter(|s| s.len < 0.02).count() as f64 / total, shoots.len() as f64 / total);
    if std::env::var("TOP").is_ok() {
        let mut t: Vec<usize> = (0..nodes.len()).collect();
        t.sort_by(|a, b| nodes[*b].position.y.total_cmp(&nodes[*a].position.y));
        let mut seen = std::collections::HashSet::new();
        for i in t {
            if !seen.insert(nodes[i].branch) { continue; }
            let mut p = i; let mut len = 0.;
            while nodes[p].branch == nodes[i].branch && nodes[p].parent.is_some() { let q = nodes[p].parent.unwrap() as usize; len += (nodes[p].position - nodes[q].position).length(); p = q; }
            println!("  top y {:.2} order {} len {len:.2} foot y {:.2} footkind {:?} stem {} r {:.4}", nodes[i].position.y, order[i], nodes[p].position.y, nodes[p].kind, nodes[p].stem, nodes[p].radius);
            if seen.len() > 5 { break; }
        }
    }
    for ord in [0, 1, 2, 3] {
        let of: Vec<&Shoot> = shoots.iter().filter(|s| ord == 0 || s.order == ord).collect();
        if of.len() < 40 { continue; }
        let mut by: HashMap<usize, Vec<&Shoot>> = HashMap::new();
        for s in &of { by.entry(s.limb).or_default().push(s); }
        let (mut cl, mut sk, mut cw, mut ct, mut ex, mut co, mut wl) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        let mut hist = [0f64; 12];
        for v in by.values().filter(|v| v.len() >= 40) {
            let l: Vec<f64> = v.iter().map(|s| s.len).collect();
            let w: Vec<f64> = v.iter().map(|s| s.wide).collect();
            let t: Vec<f64> = v.iter().map(|s| s.tip).collect();
            let (_, c, k) = spread(&l);
            cl.push(c); sk.push(k); cw.push(spread(&w).1); ct.push(spread(&t).1);
            let (e, r) = fit(&l, &w); ex.push(e); co.push(r);
            let most = l.iter().copied().fold(0., f64::max);
            for x in &l { hist[((x / most * 12.) as usize).min(11)] += 1. / l.len() as f64; }
            wl.push(1.);
        }
        let q = |mut v: Vec<f64>| quant(&mut v, 0.5);
        let mut l: Vec<f64> = of.iter().map(|s| s.len * 100.).collect();
        let mut w: Vec<f64> = of.iter().map(|s| s.wide * 2000.).collect();
        let mut t: Vec<f64> = of.iter().map(|s| s.tip * 2000.).collect();
        println!("  order {} n {} limbs {}: length cm p10 {:.1} p50 {:.1} p90 {:.1} max {:.1} | CV {:.2} skew {:.2} | wide mm p10 {:.2} p50 {:.2} p90 {:.2} CV {:.2} | tip mm p10 {:.2} p50 {:.2} p90 {:.2} CV {:.2} | width~length^{:.2} r {:.2}",
            if ord == 0 { "all".into() } else { ord.to_string() }, of.len(), wl.len(),
            quant(&mut l, 0.1), quant(&mut l, 0.5), quant(&mut l, 0.9), quant(&mut l, 1.), q(cl), q(sk),
            quant(&mut w, 0.1), quant(&mut w, 0.5), quant(&mut w, 0.9), q(cw), quant(&mut t, 0.1), quant(&mut t, 0.5), quant(&mut t, 0.9), q(ct), q(ex), q(co));
        println!("    classes % of a limb's shoots, by twelfths of its longest: {}", hist.map(|h| format!("{:.0}", 100. * h / wl.len().max(1) as f64)).join(" "));
    }
    if std::env::var("STILLS").is_ok_and(|s| s == "0") { return; }
    let poses: Vec<(String, Vec3, Vec3)> = if let Some(p) = a.get(4).filter(|p| std::path::Path::new(p).exists()) {
        let v: Vec<(String, [f64; 3], [f64; 3])> = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        v.into_iter().map(|(n, a, b)| (n, Vec3::new(a[0], a[1], a[2]), Vec3::new(b[0], b[1], b[2]))).collect()
    } else {
        // The outermost place on the lit side that bears three shoots or more.
        let sun = SceneRow::default().sun_azimuth.to_radians();
        let mut feet: HashMap<u32, usize> = HashMap::new();
        for s in shoots.iter().filter(|s| s.order == 1) { *feet.entry(nodes[s.foot as usize].branch).or_default() += 1; }
        let mut v = Vec::new();
        for (k, off) in [("a", 25f64), ("b", -40.)] {
            let az = sun + off.to_radians();
            let way = Vec3::new(az.sin(), 0., az.cos());
            let best = shoots.iter().filter(|s| s.order == 1 && feet[&nodes[s.foot as usize].branch] >= 2)
                .map(|s| nodes[s.foot as usize].position)
                .filter(|p| p.y > 0.3 * hi && p.y < 0.6 * hi)
                .max_by(|p, q| { let f = |p: &Vec3| p.dot(way) - 0.7 * (*p - way * p.dot(way) - Vec3::Y * p.y).length(); f(p).total_cmp(&f(q)) }).expect("a twig");
            // From the side and a little below, the branch's end against the sky.
            let side = Vec3::new(way.z, 0., -way.x);
            let at = best + way * 0.10;
            for d in [0.4, 1.0] {
                let eye = at + (way + side * 0.35 + Vec3::Y * 0.15).normalized() * d;
                v.push((format!("{k}{:.0}cm", d * 100.), eye, at));
            }
        }
        if let Some(p) = a.get(4) {
            let w: Vec<_> = v.iter().map(|(n, a, b)| (n, [a.x, a.y, a.z], [b.x, b.y, b.z])).collect();
            std::fs::write(p, serde_json::to_string(&w).unwrap()).unwrap();
        }
        v
    };
    let card = std::fs::OpenOptions::new().read(true).open("/tmp/landing-card.lock").unwrap();
    card.lock().unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.submit(&m).unwrap();
    r.set_family(&family);
    r.set_scene(SceneRow::default());
    r.set_figure(false);
    println!("  wood on the card {} bytes", r.curve_bytes().unwrap_or(0));
    for view in ["leaf", "bare"] {
        r.set_view(if view == "bare" { View::Bare } else { View::Whole });
        for (name, eye, at) in &poses {
            let camera = Camera { position: *eye, target: *at, field_of_view: 38., near: 0.05, far: 500. };
            render(&mut r, &camera, 1200, 900).unwrap();
            let still = render(&mut r, &camera, 1200, 900).unwrap();
            write_png(&out.join(format!("{}-{view}-{name}-{tag}.png", a[0])), &still).unwrap();
        }
    }
}
