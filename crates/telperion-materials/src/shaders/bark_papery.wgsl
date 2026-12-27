// How far a bark is a thin papery skin: one with peeling curls or lenticels all
// over it, zero on ridged bark. Such a skin has no fibrous layer under it, so the
// map and the surface let go of the long fibres by this one measure. `peel` and
// `pores` are the bake's own inputs (`inputs.rs`).
fn bark_papery(peel: f32, pores: f32) -> f32 {
    return 1.0 - (1.0 - smoothstep(0.0, 0.08, peel)) * (1.0 - smoothstep(0.0, 0.35, pores));
}
