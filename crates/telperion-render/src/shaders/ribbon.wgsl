// Keep a nearby shoot wide enough to hit the multisample pattern even
// between pixel centres. Ease the extra coverage out at the tip, as the
// camera pulls back, and when the real radius covers the samples itself.
// The CPU curve reference mirrors this footprint for perspective views.
fn ribbon_coverage(radius: f32, pixels: f32) -> f32 {
    let near = smoothstep(45.0, 105.0, pixels);
    return 0.38 * near * smoothstep(0.02, 0.048, radius * pixels) / max(pixels, 1e-6);
}
