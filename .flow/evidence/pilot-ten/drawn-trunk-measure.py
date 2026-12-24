# Run in the repository root, build species_measure, then restore the example. Adds `drawn_m`, the tape thickness (girth over pi)
# of every piece of drawn wood at 1.3 m, and `profile_m`, the thickest one at ten heights.
f='crates/telperion-core/examples/species_measure.rs'; s=open(f).read()
a='    metrics["leaf_expansion"]'
assert s.count(a)==1
s=s.replace(a,'''    let flat = wood.flattened();
    metrics["drawn_m"] = json!(sections(&flat.positions, &flat.indices, 1.3));
    metrics["profile_m"] = json!([0.1, 0.3, 0.6, 1.0, 1.3, 2.0, 3.0, 4.0, 5.0, 6.0]
        .iter()
        .map(|h| sections(&flat.positions, &flat.indices, *h).first().copied().unwrap_or(0.))
        .collect::<Vec<_>>());
'''+a,1)
s+='''
/// Tape diameters (hull girth over pi) of every piece of wood cut at height `y`, thickest first.
fn sections(p: &[f32], ix: &[u32], y: f64) -> Vec<f64> {
    let v = |i: u32| {
        let k = i as usize * 3;
        [f64::from(p[k]), f64::from(p[k + 1]) - y, f64::from(p[k + 2])]
    };
    let mut ids = std::collections::HashMap::<(u32, u32), usize>::new();
    let mut pts: Vec<[f64; 2]> = vec![];
    let mut up: Vec<usize> = vec![];
    fn find(up: &mut [usize], mut a: usize) -> usize {
        while up[a] != a {
            up[a] = up[up[a]];
            a = up[a];
        }
        a
    }
    for t in ix.chunks_exact(3) {
        let mut hit = vec![];
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (pa, pb) = (v(a), v(b));
            if (pa[1] < 0.) != (pb[1] < 0.) {
                let n = pts.len();
                let id = *ids.entry((a.min(b), a.max(b))).or_insert(n);
                if id == n {
                    let q = pa[1] / (pa[1] - pb[1]);
                    pts.push([pa[0] + q * (pb[0] - pa[0]), pa[2] + q * (pb[2] - pa[2])]);
                    up.push(n);
                }
                hit.push(id);
            }
        }
        if hit.len() == 2 {
            let (a, b) = (find(&mut up, hit[0]), find(&mut up, hit[1]));
            up[a] = b;
        }
    }
    let mut groups = std::collections::HashMap::<usize, Vec<[f64; 2]>>::new();
    for i in 0..pts.len() {
        let r = find(&mut up, i);
        groups.entry(r).or_default().push(pts[i]);
    }
    let mut out: Vec<f64> = groups.into_values().map(|g| girth(g) / std::f64::consts::PI).collect();
    out.sort_by(|a, b| b.total_cmp(a));
    out.truncate(40);
    out
}

fn girth(mut g: Vec<[f64; 2]>) -> f64 {
    g.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let half = |it: &mut dyn Iterator<Item = [f64; 2]>| {
        let mut h: Vec<[f64; 2]> = vec![];
        for q in it {
            while h.len() > 1 {
                let (a, b) = (h[h.len() - 2], h[h.len() - 1]);
                if (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) > 0. {
                    break;
                }
                h.pop();
            }
            h.push(q);
        }
        h.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>()
    };
    half(&mut g.iter().copied()) + half(&mut g.iter().rev().copied())
}
'''
open(f,'w').write(s)
