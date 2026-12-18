// A portrait carved into a trunk's lower bark (`carving.rs`). The map's R is
// the face's relief, G its wood-burned shading and B the oval it is cut in.
// The window stands in the tree's own frame: heights above its foot, the
// angle around the trunk's axis, which runs from `axis.xy` at the window's
// foot to `axis.zw` at its top, so a leaning or bent bole carries its face
// where it actually stands. With no carving the table is empty
// and nothing here is reached.

struct CarvingSlot { window: vec4f, style: vec4f, axis: vec4f, owner: vec4u }
struct CarvingTable { count: vec4u, slots: array<CarvingSlot, 16> }

@group(2) @binding(10) var carving_map: texture_2d_array<f32>;
@group(2) @binding(11) var<uniform> carvings: CarvingTable;

const CARVING_NONE: u32 = 0xFFFFFFFFu;
// How deep the deepest stroke cuts at full relief, in metres.
const CARVING_DEPTH: f32 = 0.028;
const CARVING_TEXELS: f32 = 512.0;

// The slot carved into tree `owner`, or none.
fn carving_slot(owner: u32) -> u32 {
    let count = min(carvings.count.x, 16u);
    for (var i = 0u; i < count; i += 1u) {
        if (carvings.slots[i].owner.x == owner) { return i; }
    }
    return CARVING_NONE;
}

struct Carve { amount: f32, burn: f32, cavity: f32, grain: f32, slope: vec2f }

// The carved surface's height (in units of the cut's depth) at `uv`: the
// face's relief inside its oval, a step down at the oval's rim.
fn carve_height(tap: vec4f) -> f32 {
    return tap.b * (0.75 * tap.r - 0.6);
}

// What slot `slot` carves at the trunk point `rest` (tree frame, before
// sway), where the bark's radius is `radius` and one pixel spans `pixel`
// metres. `slope` is the cut surface's rise per metre around the trunk
// toward the viewer's right, then up it.
fn carve_at(slot: u32, rest: vec3f, radius: f32, pixel: f32) -> Carve {
    var none: Carve;
    let s = carvings.slots[slot];
    let w = s.window;
    let span = w.y - w.x;
    // The bole alone: a limb beside the window stands off the trunk's axis.
    let r = max(radius, 0.02);
    let up = saturate((rest.y - w.x) / span);
    let axis = rest.xz - mix(s.axis.xy, s.axis.zw, up);
    let on_bole = 1.0 - smoothstep(0.45, 0.8, abs(length(axis) - r) / r);
    let angle = atan2(axis.y, axis.x) - w.z;
    let delta = atan2(sin(angle), cos(angle));
    let uv = vec2f(0.5 - 0.5 * delta / w.w, (w.y - rest.y) / span);
    if (on_bole <= 0.0 || any(uv < vec2f(0.0)) || any(uv > vec2f(1.0))) { return none; }
    let layer = i32(s.owner.y);
    let lod = clamp(log2(max(pixel * CARVING_TEXELS / span, 1.0)), 0.0, 9.0);
    let step = exp2(lod) / CARVING_TEXELS;
    let here = textureSampleLevel(carving_map, leaf_clamp, uv, layer, lod);
    let right = textureSampleLevel(carving_map, leaf_clamp, uv + vec2f(step, 0.0), layer, lod);
    let left = textureSampleLevel(carving_map, leaf_clamp, uv - vec2f(step, 0.0), layer, lod);
    let below = textureSampleLevel(carving_map, leaf_clamp, uv + vec2f(0.0, step), layer, lod);
    let above = textureSampleLevel(carving_map, leaf_clamp, uv - vec2f(0.0, step), layer, lod);
    let depth = CARVING_DEPTH * (0.25 + 0.75 * s.style.x);
    // Metres per unit of uv: around the trunk and up it.
    let metres = vec2f(2.0 * w.w * r, span);
    let du = (carve_height(right) - carve_height(left)) / (2.0 * step * metres.x);
    let dv = (carve_height(below) - carve_height(above)) / (2.0 * step * metres.y);
    let fade = smoothstep(0.0, 0.04, min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y)));
    let amount = here.b * on_bole * fade;
    let recess = max(-carve_height(here), 0.0);
    // The cut wood's grain runs up the bole, wavering; a pixel wider than
    // half its period sees the mean.
    let around = angle * r;
    let ring = sin(140.0 * around + 2.5 * sin(9.0 * rest.y + 31.0 * around));
    let grain = ring * (1.0 - smoothstep(0.0015, 0.0035, pixel));
    return Carve(
        amount,
        here.g * s.style.y,
        1.0 - (0.25 + 0.5 * s.style.x) * recess,
        grain,
        depth * vec2f(du, -dv) * on_bole * fade,
    );
}

// The pale wood the cut exposes, darkened where it is burned.
fn carved_colour(bark: vec3f, c: Carve) -> vec3f {
    let inner = mix(vec3f(0.74, 0.56, 0.36), bark, 0.18) * (1.0 + 0.07 * c.grain);
    let burned = vec3f(0.10, 0.055, 0.03);
    return mix(inner, burned, saturate(1.15 * c.burn));
}

// The skin with the carving cut into it: inner wood over the bark, its
// relief in the normal and its recesses in the occlusion.
fn carve_skin(skin: WoodSkin, c: Carve, geometric: vec3f) -> WoodSkin {
    var out = skin;
    let a = c.amount;
    // Toward the viewer's right as they face the bole, where the map's u grows.
    let flat = cross(vec3f(0.0, 1.0, 0.0), geometric);
    let around = flat / max(length(flat), 1e-4);
    let up = normalize(cross(geometric, around));
    let smooth_n = normalize(mix(skin.sample.normal, geometric, a));
    let cut = normalize(geometric - c.slope.x * around - c.slope.y * up);
    out.sample.normal = normalize(mix(smooth_n, cut, a));
    out.sample.height = mix(skin.sample.height, 0.0, a);
    out.sample.cavity = mix(skin.sample.cavity, c.cavity, a);
    out.colour = mix(skin.colour, carved_colour(skin.colour, c), a);
    out.rough = mix(skin.rough, 0.62, a);
    out.cover = mix(skin.cover, 0.0, a);
    out.visibility = skin.visibility * mix(1.0, c.cavity, a);
    out.groove = mix(skin.groove, 0.0, a);
    out.shade = mix(skin.shade, 1.0, a);
    out.ridge = mix(skin.ridge, 0.0, a);
    return out;
}
