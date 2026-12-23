/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * `crates/telperion-materials/src/shaders/eye.wgsl`: change that, never this. */
// The share of a petal's eye at `at`, its coordinate over [0, 1] from the
// base: the band as far as `reach`, its edge filtered over the pixel's
// `footprint` and, on a petal (1, else 0), feathered over the eye's own
// length. Where the footprint spans the whole petal it is the band's share of
// the coordinate (fn-217 DESIGN.md 8.2). A coordinate that stands still, as a
// stamen's does, is wholly in or out. `three.rs` writes it as TypeScript too,
// so it stays one function of numbers.
export function eyeShare(at: number, reach: number, petal: number, footprint: number): number {
    const half = 0.5 * Math.max(Math.max(footprint, petal * Math.min(0.21, reach)), 1e-6);
    const start = Math.max(at - half, 0.0);
    const end = Math.min(at + half, 1.0);
    return Math.max(Math.min(end, reach) - start, 0.0) / Math.max(end - start, 1e-12);
}
