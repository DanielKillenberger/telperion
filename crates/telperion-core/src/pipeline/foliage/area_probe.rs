use super::{build_element, margin, Element, ElementParams};
use crate::{pipeline::{self, Request}, presets::{Preset, CATALOGUE}};
/// (mesh, inside the outline, peg), square metres of surface.
fn surface(e: &Element) -> (f64, f64, f64) {
    let a = e.anatomy.as_ref().unwrap();
    let mut leaf = [e.section_roundness as f32; 9];
    leaf[1..].copy_from_slice(&a.outline);
    let cut = margin::cuts(&leaf)[3] != 0.;
    let on = e.coords.as_chunks::<2>().0;
    let (mut mesh, mut within, mut peg) = (0., 0., 0.);
    const N: u32 = 24;
    for (k, t) in e.indices.as_chunks::<3>().0.iter().enumerate() {
        let [p, q, r] = t.map(|i| e.positions[i as usize]);
        let area = 0.5 * (q - p).cross(r - p).length();
        if !a.indices.contains(&(3 * k)) { peg += area; continue; }
        mesh += area;
        if !cut { within += area; continue; }
        let on = t.map(|i| on[i as usize]);
        let (mut all, mut held) = (0, 0);
        for i in 0..N { for j in 0..N - i {
            let (u, v) = ((f64::from(i) + 1. / 3.) / f64::from(N), (f64::from(j) + 1. / 3.) / f64::from(N));
            let [s, side] = margin::between(&on, [1. - u - v, u, v]).map(|v| v as f32);
            all += 1;
            held += i32::from(margin::margin(s, side, margin::ray_frame(s, side), &leaf)[1] >= 0.);
        } }
        within += area * f64::from(held) / f64::from(all);
    }
    (mesh, within, peg)
}
fn rounded(p: &ElementParams) -> f64 { 1. + (std::f64::consts::PI - 1.) * p.section_roundness }
fn built(f: &crate::Family, factor: f64) -> usize {
    pipeline::grow::spray::PROBE.store(factor.to_bits(), std::sync::atomic::Ordering::SeqCst);
    let request = Request { leaves: true, ..Request::default() };
    let n = pipeline::build(f, request).unwrap().outputs.leaves.map_or(0, |l| l.retained);
    pipeline::grow::spray::PROBE.store(1f64.to_bits(), std::sync::atomic::Ordering::SeqCst);
    n
}
#[test]
#[ignore]
fn area_table() {
    let only = std::env::var("ONLY").ok();
    println!("name,axial,cross,counted_mm2,drawn_mm2,true_owncols,true_cols64,peg,leaves,with_true_owncols,with_true_cols64");
    for &(_, name, _, _) in CATALOGUE {
        if only.as_deref().is_some_and(|o| o != name) { continue; }
        let f = Preset::from_id(name).unwrap().parameters();
        let p = f.element;
        let own = build_element(p).unwrap();
        let (_, drawn, peg) = surface(&own);
        let r = rounded(&p);
        let counted = pipeline::grow::spray::element_optical_area(&own) * r;
        let fine = |cross| surface(&build_element(ElementParams { axial_segments: 64, cross_segments: cross, ..p }).unwrap()).1;
        let (a, b) = (fine(p.cross_segments), fine(64));
        let mm = |v: f64| 1e6 * v / r;
        let leaves = [counted, a + peg, b + peg].map(|v| built(&f, v / counted));
        println!("{name},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{}", p.axial_segments, p.cross_segments,
            mm(counted), mm(drawn + peg), mm(a + peg), mm(b + peg), mm(peg), leaves[0], leaves[1], leaves[2]);
    }
}
