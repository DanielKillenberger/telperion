// One leaf in twelve bytes, read exactly as the core packed it. Every shader
// that binds the placement buffer prepends this file, so the three that do -
// the crown, the selection pass and the sun's own pass - decode one leaf one
// way and no reader can drift from the writer.
//
// Word 0 is the rotation as a smallest-three quaternion: the index of the
// dropped largest component in the top two bits, the other three below it, ten
// bits each, over plus or minus one over root two. Word 1 is x and y over the
// reference box. Word 2 is z in its low half and the scale as a half float in
// its high half, whose sign bit marks a withered leaf.

const LEAF_WORDS: u32 = 3u;
/// The top bit of word 2, the scale's sign: set on a withered leaf.
const LEAF_WITHERED: u32 = 0x80000000u;
/// The largest a dropped component leaves the other three.
const LEAF_RANGE: f32 = 0.7071067811865476;

/// The unit quaternion `(w, x, y, z)` stored in rotation word 0.
fn leaf_quat(word: u32) -> vec4<f32> {
    let codes = vec3<f32>(
        f32(word & 1023u),
        f32((word >> 10u) & 1023u),
        f32((word >> 20u) & 1023u),
    );
    let v = codes / 1023.0 * (2.0 * LEAF_RANGE) - vec3<f32>(LEAF_RANGE);
    var q = vec4<f32>(v, sqrt(max(0.0, 1.0 - dot(v, v))));
    let largest = word >> 30u;
    if (largest == 0u) {
        q = q.wxyz;
    } else if (largest == 1u) {
        q = q.xwyz;
    } else if (largest == 2u) {
        q = q.xywz;
    }
    return q;
}

/// Converts a unit quaternion `(w, x, y, z)` to its 3x3 column-major basis.
fn leaf_quat_mat(q: vec4<f32>) -> mat3x3<f32> {
    let w = q.x;
    let x = q.y;
    let y = q.z;
    let z = q.w;
    return mat3x3<f32>(
        vec3<f32>(1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)),
        vec3<f32>(2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)),
        vec3<f32>(2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)),
    );
}

/// The rotation word 0 carries, as the three columns of its matrix: side, the
/// leaf's own axis, face.
fn leaf_rotation(word: u32) -> mat3x3<f32> {
    return leaf_quat_mat(leaf_quat(word));
}

/// The uniform scale a leaf carries, out of the high half of word 2. A scale
/// is never negative, so the half float's sign bit is free, and it carries
/// whether the leaf is withered instead.
fn leaf_scale(words: vec3<u32>) -> f32 {
    return abs(unpack2x16float(words.z).y);
}

/// Whether a leaf is one of the dead a rosette keeps: word 2's top bit.
fn leaf_withered(words: vec3<u32>) -> bool {
    return (words.z & LEAF_WITHERED) != 0u;
}

/// Where a leaf stands: its three unsigned normals over the reference box.
fn leaf_position(words: vec3<u32>, box_min: vec3<f32>, box_extent: vec3<f32>) -> vec3<f32> {
    let xy = unpack2x16unorm(words.y);
    let z = unpack2x16unorm(words.z).x;
    return box_min + box_extent * vec3<f32>(xy.x, xy.y, z);
}

/// The size on screen, in pixels across its bounding sphere, below which a
/// leaf or a flower is thinned (fn-246). Fitted with `examples/crown_truth`:
/// the largest of 1, 2, 3, 4 and 6 px that keeps every species' thinned
/// whole and mid view at 1920x1080 within 3.0 mean code values of its
/// unthinned distance to the unthinned crown drawn at 4x and box-reduced
/// (Telperion's whole view is the binding one: +2.97 at 2 px, +9.5 at 3).
const THIN_PIXELS: f32 = 2.0;

/// The share of the organs `across` pixels wide that are drawn: all of them
/// at THIN_PIXELS and above, and below it the share whose kept organs, enlarged
/// by `1 / sqrt(share)`, cover the area all of them would. Continuous in
/// size, so nothing pops as the camera moves.
fn leaf_kept(across: f32) -> f32 {
    let r = clamp(across / THIN_PIXELS, 0.0, 1.0);
    return r * r;
}

/// Default relative width coefficient of the smooth leaf-emergence transition
/// band in rank space (`band = coeff * k * (1 - k)`), tapering smoothly to 0
/// at `k == 1` so full close-up crowns stay unattenuated at exact 1.0 scale.
const LEAF_EMERGE_BAND_COEFF: f32 = 0.45;
/// Exact integral of `t^2` over `[0, 1]` = 1 / 3 for a linear emergence ramp
/// `w(t) = t` (which minimizes peak single-frame scale velocity `dw/dt = 1`),
/// normalizing emerging-leaf scale so total projected canopy area stays invariant.
const LEAF_EMERGE_RAMP_AREA: f32 = 0.33333334;

/// Smooth emergence transition band width in rank space for `share in (0, 1]`.
fn leaf_emerge_band(share: f32, coeff: f32) -> f32 {
    let s = clamp(share, 1e-4, 1.0);
    return max(coeff, 0.0) * s * (1.0 - s);
}

/// Continuous area-preserving linear scale factor for a leaf with unified
/// midpoint stratified rank `rank = (idx + 0.5) / total` in `(0, 1)` at kept
/// share `kept in (0, 1]` over a finite crown of `total_count` leaves.
/// Normalizes against the exact O(1) closed-form discrete sum of squared ramp
/// weights across all emitted midpoint ranks, preserving exact 1.0x total
/// projected crown area for every crown size from 1 leaf to millions.
fn leaf_emerge_scale_n(kept: f32, rank: f32, total_count: f32) -> f32 {
    let n = max(total_count, 1.0);
    let min_k = clamp(1.0 / n, 1e-4, 1.0);
    let k = clamp(max(kept, min_k), 1e-4, 1.0);
    if (rank >= k) {
        return 0.0;
    }
    let kn = k * n;
    let m = clamp(ceil(kn - 0.5), 1.0, n);
    let band = leaf_emerge_band(k, LEAF_EMERGE_BAND_COEFF);
    let band_n = band * n;
    var w = 1.0;
    var sum_w2 = m;
    if (band_n > 1e-5) {
        w = clamp((k - rank) / band, 0.0, 1.0);
        let m_full = clamp(floor(kn - band_n - 0.5) + 1.0, 0.0, m);
        let p = max(m - m_full, 0.0);
        if (p > 0.0) {
            let a = kn - 0.5 - m_full;
            let inv_b = 1.0 / band_n;
            let u = (a - 0.5 * (p - 1.0)) * inv_b;
            let dp = p * inv_b;
            let ramp_sum = p * u * u + p * max(dp * dp - inv_b * inv_b, 0.0) / 12.0;
            sum_w2 = m_full + ramp_sum;
        } else {
            sum_w2 = m_full;
        }
    }
    let eff_kept = max(sum_w2 / n, 1e-4);
    return w / sqrt(eff_kept);
}

/// Continuous area-preserving linear scale factor for Hero crowns whose
/// resident buffer holds `prefix_keep` of the full crown and whose per-leaf
/// rank `rank in [0, 1)` (`leaf_draw_rank`) filters down to `min(prefix_keep,
/// raw_kept)`. Dormant (`band == 0`, exact `1 / sqrt(k)`) when `band_coeff == 0`.
fn leaf_emerge_ratio_scale(
    prefix_keep: f32,
    raw_kept: f32,
    rank: f32,
    band_coeff: f32,
) -> f32 {
    let pk = clamp(prefix_keep, 1e-4, 1.0);
    let raw_ratio = clamp(raw_kept / pk, 0.0, 1.0);
    if (raw_kept < pk && rank >= raw_ratio) {
        return 0.0;
    }
    let band = max(band_coeff, 0.0) * raw_ratio * (1.0 - raw_ratio);
    var w = 1.0;
    if (band > 1e-12) {
        w = clamp((raw_ratio - rank) / band, 0.0, 1.0);
    }
    let eff_ratio = max(raw_ratio - (1.0 - LEAF_EMERGE_RAMP_AREA) * band, 1e-4);
    let eff_kept = max(pk * eff_ratio, 1e-4);
    return w / sqrt(eff_kept);
}

/// A number in [0, 1) that is the organ's own: a hash of its stored words,
/// so the same organs stay drawn from frame to frame and a smaller share is
/// always a subset of a larger one.
fn leaf_draw_rank(words: vec3<u32>) -> f32 {
    var h = words.x * 747796405u + 2891336453u;
    h = (h ^ words.y) * 747796405u + 2891336453u;
    h = (h ^ words.z) * 277803737u;
    h = h ^ (h >> 16u);
    h = h * 2246822519u;
    h = h ^ (h >> 13u);
    return f32(h >> 8u) / 16777216.0;
}

/// The whole transform three words stand for, column-major, as the sixteen
/// floats the core used to write were.
fn leaf_transform(words: vec3<u32>, box_min: vec3<f32>, box_extent: vec3<f32>) -> mat4x4<f32> {
    let rotation = leaf_rotation(words.x);
    let scale = leaf_scale(words);
    let at = leaf_position(words, box_min, box_extent);
    return mat4x4<f32>(
        vec4<f32>(rotation[0] * scale, 0.0),
        vec4<f32>(rotation[1] * scale, 0.0),
        vec4<f32>(rotation[2] * scale, 0.0),
        vec4<f32>(at, 1.0),
    );
}

// Resolve the two axes of signed leaf coordinates on the actual triangle,
// including reflected UVs. A degenerate mapping contributes no tilt.
fn leaf_normal(n: vec3f, world: vec3f, coord: vec2f, encoded: vec2f, face_sign: f32, blur: f32) -> vec3f {
    let dx = dpdx(world);
    let dy = dpdy(world);
    let cx = dpdx(coord);
    let cy = dpdy(coord);
    // No preferred tilt survives a full footprint. Take derivatives
    // before the early return so every quad sees the same neighbours.
    if (blur >= 1.0) {
        return n;
    }
    let along = dx*cy.y - dy*cx.y;
    let across = dy*cx.x - dx*cy.x;
    let orientation = sign(cx.x*cy.y - cy.x*cx.y) * face_sign;
    let tilt = (encoded - 128.0/255.0) * (orientation*(1.0-blur)/0.49);
    let t = along * inverseSqrt(max(dot(along,along),1e-24));
    let b = across * inverseSqrt(max(dot(across,across),1e-24));
    let offset = tilt.x*t + tilt.y*b;
    return normalize(n + (offset - n*dot(n,offset)));
}

// Signed roughness variation and mottling. The former already includes
// the grain strength used for the same cells' normal and thickness.
fn leaf_detail_fields(surface: vec4f) -> vec2f {
    return (surface.xy - 128.0/255.0)/0.49;
}

// Fade to the broad lobe as a pixel covers a blade. Unresolved normal
// variance advances the transition, but leaves resolved detail alone.
fn leaf_filter(width: f32, variance: f32) -> f32 {
    return smoothstep(0.06, 0.6, width * (1.0 + variance));
}

// The signed distance is companded about 0.5. Differentiate before
// clipping, so the transition stays a pixel wide under foreshortening.
fn blade_alpha(field: f32, coord: vec2f, organ: bool) -> f32 {
    let aa = max(fwidth(field),0.008);
    let footprint = fwidth(coord);
    if (organ || coord.x <= 0.0) { return 1.0; }
    return mix(saturate(0.5+(field-0.5)/aa),saturate(1.30*field),smoothstep(0.012,0.05,max(footprint.x,0.5*footprint.y)));
}

fn blade_margin(field: f32, width: f32) -> f32 {
    let edge = 0.5+0.5*width/(width+0.025);
    let aa = max(fwidth(field),0.002);
    return (1.0-smoothstep(edge-aa,edge+aa,field))*min(1.0,1024.0*width);
}

// Pigment thins over raised vascular bundles. A leaf's stable variation
// also shifts the ratio of carotenoid to green as its surface matures.
fn blade_pigment(face: vec3f, relief: f32, age: f32, mottle: f32) -> vec3f {
    let warm = vec3f(1.0,0.78,0.32);
    let pigment = face*(1.0 + vec3f(0.75,0.12,-0.36)*(age+0.45*mottle));
    return mix(pigment, warm*(0.08+max(face.g,face.r)),0.52*relief);
}
