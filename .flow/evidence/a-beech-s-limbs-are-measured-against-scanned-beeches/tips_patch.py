"""Traces what happens to every living tip in the year's sharing, and what the growth pays for."""
G = "/var/tmp/beech-try/crates/telperion-core/src/pipeline/grow/"
def ed(f, *rs):
    t = open(G + f).read()
    for a, b in rs:
        assert t.count(a) == 1, (f, a, t.count(a)); t = t.replace(a, b)
    open(G + f, "w").write(t)
ed("solver.rs",
 ("    let mut best_s = 0.0f64;\n    let mut best_summary", "    let tracing = std::env::var(\"TRY_TIPS\").is_ok();\n    let t_base = if tracing { base_sections.t_final.clone() } else { Vec::new() };\n    let mut best_s = 0.0f64;\n    let mut best_summary"),
 ("    let solver_leftover_c = if saturated {", '''    if tracing {
        super::trace_seg::tips(
            segs, cands, &proposal, &t_base, &base_sections.t_final, best_s, saturated,
            [c_avail, best_cost, proposal_foliage(&proposal)], year, traits, mc,
        );
        // The same growth where wood is only pipes and holds nothing up.
        let mut calm = SectionScratch::default();
        let mut light = *traits;
        light.rho_green = 1e-9;
        light.leaf_wet_kg_m2 = 0.0;
        let c0 = solve_sections_into_scratch(snapshot, segs, base_leaf, base_fvol, &[], r_ls, 0.0, &light, &mut calm).c_wood;
        let (mut leaf, mut fvol) = (base_leaf.to_vec(), base_fvol.to_vec());
        for &(idx, n_add) in &proposal.bearer_add {
            leaf[idx] += f64::from(n_add) * a_f;
            fvol[idx] += f64::from(n_add) * v_f;
        }
        let c1 = solve_sections_into_scratch(snapshot, segs, &leaf, &fvol, &proposal.extras, r_ls, 0.0, &light, &mut calm).c_wood;
        super::trace_seg::put_tips(".pipes", format!("{year} {} {} {} {}\\n", c_wood_base, best_summary.c_wood, c0, c1).as_bytes());
    }
    let solver_leftover_c = if saturated {'''),
 ("/// Pass 4c: commit-only", "fn proposal_foliage(p: &Proposal) -> f64 {\n    p.c_fol_fine_new\n}\n\n/// Pass 4c: commit-only"))
t = open(G + "trace_seg.rs").read()
t += '''
pub fn put_tips(suffix: &str, bytes: &[u8]) {
    let Ok(file) = std::env::var("TRY_TIPS") else { return };
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(file + suffix).unwrap();
    f.write_all(bytes).unwrap();
}

/// One row a living tip: year, kind of end, order, height, light, age, vigour,
/// possible length, share at scale 1, scale, new length, cost, weight, new shoots.
#[allow(clippy::too_many_arguments)]
pub fn tips(
    segs: &[super::arena::Segment], cands: &[super::sinks::SinkCandidate], p: &super::propose::Proposal,
    before: &[f64], after: &[f64], s: f64, saturated: bool, c: [f64; 3], year: u32, t: &Traits, mc: &ModelConstants,
) {
    use super::sinks::SinkKind;
    let mut of = vec![None; segs.len()];
    let mut weight = [0f64; 3];
    for c in cands {
        match c.kind {
            SinkKind::Apex => { of[c.seg_idx] = Some(c); weight[0] += c.weight }
            SinkKind::Bearer => weight[1] += c.weight,
            SinkKind::Epicormic => weight[2] += c.weight,
        }
    }
    let mut out = Vec::new();
    for (i, g) in segs.iter().enumerate() {
        if !g.terminal_alive() { continue }
        let tip = g.tip_v3();
        let v = g.extension_with_reiter(0., t, mc);
        let row = match of[i] {
            None => [0., 0., 0., 0., 0., 0.],
            Some(c) => {
                let l = (s * c.ref_share * c.l_cap).min(c.l_cap);
                [if l < mc.min_flush_m { 1. } else { 2. }, c.l_cap, c.ref_share, l, c.c_est, c.weight]
            }
        };
        for x in [f64::from(year), f64::from(g.order), tip[2], tip[0].hypot(tip[1]), g.pa, f64::from(g.recruitment), v, f64::from(g.birth_year)].into_iter().chain(row) {
            out.extend((x as f32).to_le_bytes());
        }
    }
    put_tips(".tips", &out);
    let main = mark_main_stem(segs);
    let unit = t.c_wood_cr();
    let (mut stem, mut side, mut new) = (0., 0., 0.);
    for (i, g) in segs.iter().enumerate() {
        let d = (after[i] - before[i]).max(0.) * g.length * unit;
        if main[i] { stem += d } else { side += d }
    }
    for (j, e) in p.extras.iter().enumerate() { new += after[segs.len() + j] * e.length * unit }
    put_tips(".year", format!(
        "{year} {} {} {} {} {s} {} {stem} {side} {new} {} {} {} {} {}\\n",
        c[0], c[1], c[2], p.extras.len(), u8::from(saturated), weight[0], weight[1], weight[2],
        p.bearer_add.iter().map(|b| b.1).sum::<u32>(), p.extras.iter().map(|e| e.leaf_area).sum::<f64>(),
    ).as_bytes());
}
'''
open(G + "trace_seg.rs", "w").write(t)
