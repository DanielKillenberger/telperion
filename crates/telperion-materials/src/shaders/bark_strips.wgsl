// Bark of long fibres. The outer bark of a cypress or a redwood is sheet upon
// sheet of phloem fibre, each sheet one cell thick bundles run along the stem
// and parted from the next by thin-walled tissue that ruptures as the stem
// swells. It therefore tears along the grain and comes off in long flat strips
// that lift at a side or an end, over the fresher sheet beneath; a few long
// clefts open where the strain gathers. `fibre` is the share of such tissue:
// the more of it, the more strips hold together, the wider and longer.
//
// Follows `bark_bake.wgsl`, whose `site`, `band` and `laid` it reads; every term comes
// round at the map's edge.

// Sheets from the innermost out: strips around and along the map, the height
// of the sheet's face and the share of its strips still held.
const SHEETS = array<vec4f, 4>(
    vec4f(21.0, 3.4, -0.13, 0.86),
    vec4f(31.0, 6.1, -0.02, 0.62),
    vec4f(25.0, 4.7, 0.10, 0.46),
    vec4f(43.0, 10.3, 0.21, 0.32),
);

// So many across the map, and so many along the wood that a map drawn longer
// on it holds more strips and never longer ones.
fn along_grain(cells: vec2f, stretch: f32) -> vec2f {
    return vec2f(cells.x, max(round(cells.y * stretch), 1.0));
}

// Height, the fibres' own contrast, the strip's tone and single hairs.
fn torn_strips(uv: vec2f, pixel: vec2f, fibre: f32, stretch: f32) -> vec4f {
    let lean = 0.014 * band(uv, along_grain(vec2f(4.0, 1.6), stretch), pixel)
        + 0.005 * band(uv, along_grain(vec2f(13.0, 6.0), stretch), pixel);
    let q = vec2f(uv.x + lean, uv.y);
    let strand = band(q, along_grain(vec2f(151.0, 7.0), stretch), pixel);
    let hair = band(q, along_grain(vec2f(397.0, 19.0), stretch), pixel);
    let nick = 0.6 * band(q, along_grain(vec2f(61.0, 37.0), stretch), pixel)
        + 0.4 * band(q, along_grain(vec2f(139.0, 113.0), stretch), pixel);
    let bend = band(q, along_grain(vec2f(29.0, 11.0), stretch), pixel);
    let ragged = 0.55 * strand + 0.34 * hair + 0.40 * nick;

    // Where the strain parts the bark: the line a slow field crosses zero on,
    // wide in places and closed in others.
    let strain = band(q, along_grain(vec2f(9.0, 1.7), stretch), pixel)
        + 0.24 * band(q, along_grain(vec2f(17.0, 5.0), stretch), pixel) + 0.05 * ragged;
    let gape = 0.26 * smoothstep(-0.45, 0.65, band(uv, along_grain(vec2f(5.0, 2.3), stretch), pixel));
    let cleft = smoothstep(0.0, 0.05, gape) * (1.0 - smoothstep(0.25 * gape, gape + 0.02, abs(strain)));

    var height = -0.25 + 0.02 * strand;
    var tone = 0.0;
    var gap = 0.0;
    for (var k = 0; k < 4; k++) {
        let sheet = SHEETS[k];
        let cells = along_grain(sheet.xy, stretch);
        let p = laid(q, cells) + vec2f(0.37, 0.61) * f32(k);
        let base = floor(p);
        let under = height;
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let id = base + vec2f(f32(x), f32(y));
                let own = id + 7.0 * f32(k);
                let centre = id + 0.5 + 0.5 * vec2f(site(own + vec2f(3.0, 11.0), cells), site(own + vec2f(17.0, 5.0), cells));
                // Whole patches have shed a sheet that others still wear.
                let worn = band(unlaid(centre, cells) + vec2f(0.21, 0.47) * f32(k), along_grain(vec2f(4.0, 2.2), stretch), pixel);
                let held = fibre * (sheet.w + 0.55 * worn) - site01(own + vec2f(29.0, 2.0), cells);
                if (held <= 0.0) { continue; }
                let size = site01(own + vec2f(41.0, 23.0), cells);
                let wide = mix(0.20, 0.82, size * size) * smoothstep(0.0, 0.12, held);
                let long = mix(0.36, 0.98, site01(own + vec2f(13.0, 37.0), cells)) * mix(0.35, 1.0, fibre);
                let d = p - centre;
                let run = abs(d.y) / long;
                // The end tears fibre by fibre, the sides follow the grain.
                let blunt = mix(0.35, 0.86, site01(own + vec2f(5.0, 43.0), cells));
                let half_width = wide * (1.0 - smoothstep(blunt, 1.0, run + 0.34 * ragged + 0.18 * bend)) * (1.0 + 0.24 * nick + 0.12 * strand + 0.30 * bend);
                let depth = (half_width - abs(d.x)) / cells.x;
                let inside = smoothstep(0.0, 1.4 * pixel.x, depth);
                // Under the edge of a strip it is dark.
                if (inside <= 0.0) {
                    gap = max(gap, step(0.02, half_width) * smoothstep(-0.006, 0.0, depth));
                    continue;
                }
                // One side has let go, and often an end.
                let side = site(own + vec2f(19.0, 31.0), cells);
                let s = clamp(d.x / max(half_width, 1e-4) * sign(side), -1.0, 1.0);
                let loose_end = smoothstep(0.45, 1.0, run * step(0.0, d.y * site(own + vec2f(2.0, 53.0), cells)));
                let lift = 0.09 * abs(side) * smoothstep(-0.2, 1.0, s) + 0.07 * loose_end;
                let top = sheet.z + 0.035 * site(own + vec2f(47.0, 7.0), cells) + lift;
                let here = mix(under, top, inside);
                if (here > height) {
                    height = here;
                    tone = site(own + vec2f(59.0, 13.0), cells);
                    gap *= 1.0 - inside;
                }
            }
        }
    }
    let back = 0.13 * (smoothstep(0.0, 0.55, abs(strain)) - 0.6);
    height = mix(height + back, -0.46, 0.9 * cleft) + 0.007 * strand + 0.006 * hair;
    return vec4f(height - 0.05 * gap, 0.35 * strand + 0.55 * hair + 0.18 * nick - 0.75 * gap, tone, 0.45 * strand + 0.60 * hair);
}
