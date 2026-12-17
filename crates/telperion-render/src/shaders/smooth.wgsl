// The groove a dash cuts into the relief, in metres, so the cavity and the
// shaded normal the field already carries darken it with no term of its own.
fn lenticel_groove(circle: vec2<f32>, along: f32, radius: f32, footprint: vec2<f32>) -> f32 {
    let bowl = lenticel_dash(circle, along, radius, footprint, u.lenticel, LENTICEL_GROOVE_CELLS).y;
    return LENTICEL_DEPTH * LENTICEL_THIN * u.lenticel.y * u.lenticel.z * bowl;
}

// Smooth bark's colour for this fragment's wood, before the relief tints it:
// the inner bark a peeled strip shows, the lenticel's tint, and lichen over
// both. Each is a mix at a weight the height never enters, so the colour map
// stays affine in the filtered height and the relief's tints ride on top.
fn smooth_colour(albedo: vec3<f32>, cover: vec3<f32>) -> vec3<f32> {
    let peeled = mix(albedo, u.peel.rgb, cover.z);
    let marked = peeled * (1.0 + u.lenticel.w * cover.y);
    return mix(marked, u.lichen.rgb, cover.x);
}
