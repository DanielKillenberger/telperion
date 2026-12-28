// The faces a cut left under Three.js (`packages/three/cutface.ts`): what the
// core wrote down of each, read from one texture into the shared shaders.

// Numbers in the order of `telperion-wasm`'s `cut.rs`: the wood's look, then a
// row a face with its years behind it.
@group(0) @binding(0) var cut_rows: texture_2d<f32>;
const CUT_WIDE: u32 = 256u;

fn cut_vec(at: u32) -> vec4f {
    let k = at / 4u;
    return textureLoad(cut_rows, vec2u(k % CUT_WIDE, k / CUT_WIDE), 0);
}
fn timber_edge(k: u32) -> f32 { return cut_vec(k)[k % 4u]; }

fn cut_plane(row: u32) -> vec4f { return cut_vec(row); }

fn cut_seed(low: f32, high: f32) -> u32 { return u32(low) | (u32(high) << 16u); }

fn cut_timber(row: u32) -> Timber {
    let axis = cut_vec(row + 4u);
    let middle = cut_vec(row + 8u);
    let seeds = cut_vec(row + 24u);
    let years = cut_vec(row + 28u);
    let grown = cut_vec(row + 32u);
    return Timber(middle.xyz, middle.w, axis.xyz, years.y, u32(years.z), u32(years.w), u32(grown.x), grown.y,
        cut_seed(seeds.w, years.x), cut_vec(0u), cut_vec(4u), cut_vec(8u), cut_vec(12u));
}

fn cut_tool(row: u32) -> CutTool {
    let start = cut_vec(row + 12u);
    let stroke = cut_vec(row + 16u);
    let lies = cut_vec(row + 20u);
    let last = cut_vec(row + 24u);
    return CutTool(start.xyz, start.w, stroke.xyz, stroke.w, lies.xy, lies.z, lies.w, last.x, cut_seed(last.y, last.z));
}

// The colour of the wood at `rest` and the way its surface looks, in the tree's
// own space. `place` is what the core gave its vertex: its row, the share of
// the way out and the side the cut came from; `form` the way the stump's mesh
// looks there and `bark` the colour of the bark round it.
fn tree_cut(place: vec3f, rest: vec3f, form: vec3f, dx: vec3f, dy: vec3f, bark: vec3f) -> mat4x4f {
    let row = u32(place.x + 0.5);
    let cut = cut_surface(row, rest, dx, dy, place.y, normalize(form), saturate(place.z));
    let wood = cut_wood(row, cut, dx, dy, 0.0, bark * step(1.0 - CUT_STRIP, place.y));
    return mat4x4f(vec4f(wood, CUT_ROUGH), vec4f(cut.normal, 0.0), vec4f(0.0), vec4f(0.0));
}
