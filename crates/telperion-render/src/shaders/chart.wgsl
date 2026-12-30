// The cut face has negative radius. Positive words in this exponent band
// (>= 2^33 metres) carry two rational 12-bit radii and a five-bit share.
// Used by the forest caster too, where only the child radius is needed.
fn chart_radius(code: u32) -> f32 {
    return 0.3 * f32(code) / f32(4095u-code);
}

// Dead wood (`Tree::dead`) carries its radius times 2^24 (`dead_wood` in
// `collar.wgsl`), past any living one and short of that band.
fn wood_radius(word: f32) -> f32 {
    if (word < 1024.0) { return word; }
    if (word < 8589934592.0) { return word / 16777216.0; }
    return chart_radius(bitcast<u32>(word) & 4095u);
}

fn unpack_coord(word: f32) -> vec2f {
    let code = bitcast<u32>(word) - 0x00800000u;
    return vec2f(bitcast<f32>(0x3f800000u + ((code >> 11u) << 8u)) - 1.0, f32(code & 2047u) * (6.28318530718 / 2048.0));
}

fn wood_chart_coord(coord: vec2f, word: f32) -> vec2f {
    if (word < 8589934592.0) { return coord; }
    return unpack_coord(coord.x);
}

struct BarkCharts { child: vec3f, parent: vec3f, share: f32 }

// Bark is as old as its wood is thick, and young up to twice `shoot_radius`
// (`bark_youth`). Dead wood's is never that young, however slender it is.
fn bark_charts(coord: vec2f, word: f32, shoot_radius: f32) -> BarkCharts {
    if (word < 8589934592.0) {
        let radius = wood_radius(word);
        // Past the edge, not on it: a device may round the quotient below one.
        let old = max(radius, 2.001 * shoot_radius);
        return BarkCharts(vec3f(coord, select(radius, old, word >= 1024.0)), vec3f(0.0), 0.0);
    }
    let code = bitcast<u32>(word) - 0x50000000u;
    return BarkCharts(
        vec3f(unpack_coord(coord.x), wood_radius(word)),
        vec3f(unpack_coord(coord.y), chart_radius((code >> 12u) & 4095u)),
        f32(code >> 24u) / 31.0,
    );
}

// The turn and the metres one lane of a forest tree's row carries
// (`FarWindState::new`).
fn bark_place(word: f32) -> vec2f {
    let turn = floor(word / 4096.0);
    return vec2f(turn / 4096.0, (word - 4096.0 * turn) / 512.0);
}

// A tree's own place on its species' bark (`inputs::bark_place`): the turn
// round the wood and the metres along it that its seed adds.
fn bark_placed(charts: BarkCharts, place: vec2f) -> BarkCharts {
    let own = vec3f(place.y, 6.28318530718 * place.x, 0.0);
    return BarkCharts(charts.child + own, charts.parent + own, charts.share);
}

// The share of 127 by which `forest_curve.wgsl` tells the rim and the face of a
// sawn end from any other vertex whose bark is held on the mesh.
const SAWN_FLUSH: f32 = 126.0 / 127.0;
fn sawn_flush(word: f32) -> bool { return abs(unpack_low(word) - SAWN_FLUSH) < 1e-3; }
// How far bark is held on the mesh.
fn held_low(word: f32) -> f32 { return select(unpack_low(word), 1.0, sawn_flush(word)); }

// The share a normal's component carries (`pack_low`).
fn unpack_low(word: f32) -> f32 {
    return f32(bitcast<u32>(word) & 127u) * (1.0 / 127.0);
}

// Premultiplication keeps ordinary vertices out of the parent chart
// on mixed triangles. Both azimuths cross the rasterizer as circles.
fn parent_varying(charts: BarkCharts) -> vec4f {
    if (charts.share == 0.0) { return vec4f(0.0); }
    let p = charts.parent;
    return vec4f(p.x, cos(p.y), sin(p.y), p.z)*charts.share;
}
