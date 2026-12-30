// One input for the colour and depth of tessellated wood. Conventional
// corners are direct indices. A strip's base vertex names its stream
// in eleven-word units, leaving the bottom three bits for its corner.
@group(3) @binding(0) var<storage, read> wood_words: array<f32>;

struct WoodCorner {
    position: vec3f,
    normal: vec3f,
    chart: vec2f,
    radius: f32,
    tree: u32,
    limb: u32,
}

fn axis_at(b: u32) -> vec3f {
    return vec3f(wood_words[b], wood_words[b+1u], wood_words[b+2u]);
}

fn read_corner(id: u32, instance: u32) -> WoodCorner {
    if (id < 0x10000000u) {
        let b = id * 11u;
        return WoodCorner(axis_at(b), axis_at(b+3u), vec2f(wood_words[b+6u], wood_words[b+7u]),
            wood_words[b+8u], bitcast<u32>(wood_words[b+9u]), bitcast<u32>(wood_words[b+10u]));
    }
    let twig = id >= 0x40000000u;
    let start = (id - select(0x10000000u, 0x40000000u, twig)) >> 3u;
    let count = select(3u, 2u, twig);
    let end = (id & 7u) / count;
    let lane = (id & 7u) % count;
    let stride = select(18u, 16u, twig);
    let pair = start * 11u + 2u * stride * instance;
    let b = pair + stride * end;
    let centre = axis_at(b);
    let side = axis_at(b+3u);
    let facing = axis_at(b+6u);
    let edge = select(-1.0, 1.0, lane != 0u);
    let crest = !twig && lane == 1u;
    var position: vec3f;
    var chart: vec2f;
    var tree: u32;
    var limb: u32;
    var radius: f32;
    var codes: u32;
    var clear = true;
    if (twig) {
        position = centre + side * wood_words[b+9u+lane];
        chart = vec2f(f32(end) * wood_words[pair+31u], wood_words[b+11u+lane]);
        tree = bitcast<u32>(wood_words[pair+14u]);
        limb = bitcast<u32>(wood_words[pair+30u]);
        radius = wood_words[pair+15u];
        codes = bitcast<u32>(wood_words[b+13u]);
    } else {
        let drawn = wood_words[b+9u];
        position = centre + select(side * (edge * drawn), facing * (drawn * 0.85), crest);
        chart = vec2f(wood_words[b+11u], wood_words[b+14u+lane]);
        tree = bitcast<u32>(wood_words[b+12u]);
        limb = bitcast<u32>(wood_words[b+13u]);
        radius = wood_words[b+10u];
        codes = bitcast<u32>(wood_words[b+17u]);
        clear = (limb & 0x01000000u) != 0u;
    }
    let cut = trees[tree].fell.w;
    var y = select(position.y, 0.0, clear && position.y < 0.0);
    if ((limb & 0x02000000u) != 0u) { y = max(y, cut); }
    if ((limb & 0x04000000u) != 0u) { y = min(y, cut - 1e-4); }
    position.y = y;
    let held = select(0.0, 1.0 - smoothstep(0.005, 0.08, abs(y - cut)), cut > 0.0);
    strip_lane = extractBits(codes, lane * 8u, 8u);
    let n = select(normalize(facing * 0.25 + side * edge), facing, crest);
    let normal = vec3f(n.x, pack_section(n.yz, held, f32(codes >> 24u) / 127.0));
    return WoodCorner(position, normal, chart, radius, tree, limb & 0x80ffffffu);
}
