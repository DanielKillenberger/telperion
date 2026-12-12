// Keep a nearby shoot wide enough to hit the multisample pattern even
// between pixel centres. Ease the extra coverage out at the tip, as the
// camera pulls back, and when the real radius covers the samples itself.
// The CPU curve reference mirrors this footprint for perspective views.
fn ribbon_weight(radius: f32, pixels: f32, fine: bool) -> f32 {
    // Only Hero shoots get early coverage. Coarse work keeps its old cull.
    let near = select(smoothstep(45.0, 105.0, pixels), smoothstep(25.0, 65.0, pixels), fine);
    return near * smoothstep(0.02, 0.048, radius * pixels);
}

// A screen-space stroke has to get narrower in world space toward
// the edge of a wide lens. The projected line normal is the screen-plane
// component of side. Restore the physical section as it resolves.
fn ribbon_width(radius: f32, pixels: f32, side: vec3f, forward: vec3f, taper: f32, weight: f32) -> f32 {
    let projected = length(cross(side, forward));
    let resolved = smoothstep(0.46, 1.0, radius * pixels);
    let stroke = max(radius, 0.46 / max(pixels, 1e-6)) * mix(projected, 1.0, resolved);
    return mix(radius * taper, stroke, weight);
}
