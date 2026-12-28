// What the grower wrote down for each cut face and what made it
// (`curve/faces.rs`), read into `timber.wgsl`'s wood and `cut_tool.wgsl`'s tool.

@group(3) @binding(0) var<storage, read> cuts: array<u32>;

// `Look` in words, the count, then a row a face, then their years.
const CUT_COUNT: u32 = 20u;
const CUT_ROWS: u32 = 24u;
const CUT_ROW_WORDS: u32 = 36u;

fn timber_edge(k: u32) -> f32 { return bitcast<f32>(cuts[k]); }

fn cut_vec(at: u32) -> vec4f {
    return bitcast<vec4f>(vec4u(cuts[at], cuts[at + 1u], cuts[at + 2u], cuts[at + 3u]));
}

// The row of the run whose first point is `run`, counted from one: zero where
// the table has none.
fn cut_row(run: u32) -> u32 {
    var lo = 0u;
    var hi = cuts[CUT_COUNT];
    while (lo < hi) {
        let mid = (lo + hi) >> 1u;
        if (cuts[CUT_ROWS + CUT_ROW_WORDS * mid] < run) { lo = mid + 1u; } else { hi = mid; }
    }
    let found = lo < cuts[CUT_COUNT] && cuts[CUT_ROWS + CUT_ROW_WORDS * lo] == run;
    return select(0u, lo + 1u, found);
}

fn cut_plane(row: u32) -> vec4f { return cut_vec(CUT_ROWS + CUT_ROW_WORDS * (row - 1u) + 8u); }

// The years of a face as they count against another's on its plane: a young
// limb's for more than one each (`curve/faces.rs`, `apart`).
fn cut_years(row: u32) -> f32 {
    let b = CUT_ROWS + CUT_ROW_WORDS * (row - 1u);
    return min(f32(cuts[b + 6u]) * timber_edge(b + 7u), 131000.0);
}

fn cut_timber(row: u32) -> Timber {
    let b = CUT_ROWS + CUT_ROW_WORDS * (row - 1u);
    let place = cut_vec(b + 16u);
    return Timber(place.xyz, place.w, cut_vec(b + 12u).xyz, timber_edge(b + 4u),
        cuts[b + 1u], cuts[b + 2u], cuts[b + 6u], timber_edge(b + 3u), cuts[b + 5u],
        cut_vec(0u), cut_vec(4u), cut_vec(8u), cut_vec(12u));
}

fn cut_tool(row: u32) -> CutTool {
    let b = CUT_ROWS + CUT_ROW_WORDS * (row - 1u) + 20u;
    let start = cut_vec(b);
    let stroke = cut_vec(b + 4u);
    let lies = cut_vec(b + 8u);
    return CutTool(start.xyz, start.w, stroke.xyz, stroke.w, lies.xy, lies.z, lies.w, timber_edge(b + 12u), cuts[b + 13u]);
}
