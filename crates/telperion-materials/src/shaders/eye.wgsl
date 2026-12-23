// The share of a petal's eye at `at`, its coordinate over [0, 1] from the
// base: the band as far as `reach`, its edge filtered over the pixel's
// `footprint` and, on a petal (1, else 0), feathered over the eye's own
// length. Where the footprint spans the whole petal it is the band's share of
// the coordinate (fn-217 DESIGN.md 8.2). A coordinate that stands still, as a
// stamen's does, is wholly in or out. `three.rs` writes it as TypeScript too,
// so it stays one function of numbers.
fn eye_share(at: f32, reach: f32, petal: f32, footprint: f32) -> f32 {
    let half = 0.5 * max(max(footprint, petal * min(0.21, reach)), 1e-6);
    let start = max(at - half, 0.0);
    let end = min(at + half, 1.0);
    return max(min(end, reach) - start, 0.0) / max(end - start, 1e-12);
}
