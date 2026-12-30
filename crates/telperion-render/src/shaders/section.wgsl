// Pack a share in seven low bits of a normal's component (survives FTZ and
// vertex fetch): in normal.y how much of the bark's relief the mesh leaves to
// the ray, in normal.z the root valley's depth.
fn pack_low(z: f32, v: f32) -> f32 {
    let safe = select(max(z, 0.0009765625), min(z, -0.0009765625), z < 0.0);
    return bitcast<f32>((bitcast<u32>(safe) & ~127u) | u32(round(127.0 * clamp(v, 0.0, 1.0))));
}

// A ribbon needs an across coordinate even at an end with zero excess.
// Code zero belongs to tubes. Split the other eight bits across the
// normal so that each component loses at most four more mantissa bits.
var<private> strip_lane: u32;

fn strip_code(across: f32) -> u32 {
    return u32(128.0 + round(127.0 * clamp(across, -1.0, 1.0)));
}

fn pack_section(yz: vec2f, held: f32, share: f32) -> vec2f {
    let words = bitcast<vec2u>(vec2f(pack_low(yz.x, held), pack_low(yz.y, abs(share))));
    let parts = vec2u(strip_lane & 15u, strip_lane >> 4u);
    return bitcast<vec2f>((words & vec2u(~1920u)) | (parts << vec2u(7u)));
}
