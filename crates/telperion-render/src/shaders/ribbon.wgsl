// Keep a nearby shoot wide enough to hit the multisample pattern even
// between pixel centres. Ease the extra coverage out at the tip, as the
// camera pulls back, and when the real radius covers the samples itself.
// The CPU curve reference mirrors this footprint for perspective views.
fn ribbon_weight(radius: f32, pixels: f32, fine: bool) -> f32 {
    // Only Hero shoots get early coverage. Coarse work keeps its old cull.
    let near = select(smoothstep(45.0, 105.0, pixels), smoothstep(25.0, 65.0, pixels), fine);
    return near * smoothstep(0.02, 0.048, radius * pixels);
}

// A stroke's least half-width in pixels. A far view's only has to reach
// the multisample pattern. A near view's fills two of a pixel's four
// samples all the way along, so a shoot does not break into beads
// against the sky, and stays two pixels wide at most. It widens between
// the two view scales in pixels a metre. The CPU reference holds the
// same four numbers (STROKE).
const STROKE: vec4f = vec4f(0.46, 0.54, 65.0, 160.0);

// A screen-space stroke has to get narrower in world space toward
// the edge of a wide lens. The projected line normal is the screen-plane
// component of side. Restore the physical section as it resolves.
fn ribbon_width(radius: f32, pixels: f32, side: vec3f, forward: vec3f, taper: f32, weight: f32) -> f32 {
    let projected = length(cross(side, forward));
    let seen = radius * pixels;
    let resolved = smoothstep(STROKE.x, 1.0, seen);
    let least = mix(STROKE.x, STROKE.y, smoothstep(STROKE.z, STROKE.w, pixels));
    let stroke = max(radius, least / max(pixels, 1e-6)) * mix(projected, 1.0, resolved);
    return mix(radius * taper, stroke, weight);
}
