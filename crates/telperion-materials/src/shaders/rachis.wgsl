// A rachis's axis (`bloom.rs`'s `Axis::laid`): its eight segments.
const AXIS_SEGMENTS: u32 = 8u;

// `Vec3::perpendicular`.
fn stalk_perpendicular(v: vec3<f32>) -> vec3<f32> {
    let a = abs(v);
    var reference = vec3<f32>(0.0, 0.0, 1.0);
    if a.x <= a.y && a.x <= a.z {
        reference = vec3<f32>(1.0, 0.0, 0.0);
    } else if a.y <= a.z {
        reference = vec3<f32>(0.0, 1.0, 0.0);
    }
    return normalize(cross(reference, v));
}

// A unit vector, or `fallback` where `v` has no length (`bloom.rs`'s `or`).
fn stalk_or(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    if dot(v, v) > 1e-24 {
        return normalize(v);
    }
    return fallback;
}

// Where the axis turns: toward hanging at a droop of zero or more, toward
// standing below it.
fn rachis_toward(droop: f32) -> vec3<f32> {
    if droop >= 0.0 {
        return vec3<f32>(0.0, -1.0, 0.0);
    }
    return vec3<f32>(0.0, 1.0, 0.0);
}

// The axis's tangent along segment `k`: the shoot's heading turned toward
// hanging or standing by the droop, most of it near the base.
fn rachis_tangent(heading: vec3<f32>, droop: f32, k: u32) -> vec3<f32> {
    let toward = rachis_toward(droop);
    let rest = 1.0 - (f32(k) + 0.5) / f32(AXIS_SEGMENTS);
    let turned = abs(droop) * (1.0 - rest * rest * rest);
    return stalk_or(heading + (toward - heading) * turned, toward);
}

// The axis's point at `ring` of a rachis `long` metres seated at `seat`.
fn rachis_point(seat: vec3<f32>, heading: vec3<f32>, long: f32, droop: f32, ring: u32) -> vec3<f32> {
    var at = seat;
    for (var k = 0u; k < ring; k++) {
        at += rachis_tangent(heading, droop, k) * (long / f32(AXIS_SEGMENTS));
    }
    return at;
}
