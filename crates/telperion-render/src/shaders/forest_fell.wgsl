// A felled tree's hinge (`forest-physical-felling`), shared by every pass
// that places a tree: `fell` is `ForestTreeGpu.fell`,
// `(axis.x, axis.z, tilt, cut)` in the tree's own frame. The wood and leaves
// above the cut turn by `tilt` radians about the horizontal unit `axis`
// through the pivot `(0, cut, 0)`; what stands below stays rooted. A zero
// `cut` is a standing tree and moves nothing. A negative `tilt` is a cleared
// log: everything above the cut closes onto the pivot and draws no area.

// Bit 31 of a tessellated vertex's limb word: wood that turns with the tree
// whatever its height (a bough drooping below the cut).
const FELL_HINGED: u32 = 0x80000000u;

fn fell_cut(fell: vec4<f32>) -> bool {
    return fell.w > 0.0;
}

fn fell_cleared(fell: vec4<f32>) -> bool {
    return fell.w > 0.0 && fell.z < 0.0;
}

// Whether wood at rest height `y` with limb word `limb` turns with the tree.
fn fell_turns(y: f32, limb: u32, fell: vec4<f32>) -> bool {
    return fell.w > 0.0 && ((limb & FELL_HINGED) != 0u || y >= fell.w);
}

fn fell_rotate(v: vec3<f32>, fell: vec4<f32>, angle: f32) -> vec3<f32> {
    let axis = vec3<f32>(fell.x, 0.0, fell.y);
    let c = cos(angle);
    return v * c + cross(axis, v) * sin(angle) + axis * (dot(axis, v) * (1.0 - c));
}

// A direction of the standing tree, as the fallen tree carries it.
fn fell_direction(v: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    return fell_rotate(v, fell, max(fell.z, 0.0));
}

// A point of the standing tree above the cut, where the fallen tree has it.
fn fell_point(p: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    let pivot = vec3<f32>(0.0, fell.w, 0.0);
    if (fell.z < 0.0) {
        return pivot;
    }
    return pivot + fell_rotate(p - pivot, fell, fell.z);
}

// The inverse of `fell_point` and `fell_direction`: a point or direction of
// the fallen tree's surroundings, in the standing tree's rest frame.
fn fell_rest_point(p: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    let pivot = vec3<f32>(0.0, fell.w, 0.0);
    return pivot + fell_rotate(p - pivot, fell, -max(fell.z, 0.0));
}

fn fell_rest_direction(v: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    return fell_rotate(v, fell, -max(fell.z, 0.0));
}
