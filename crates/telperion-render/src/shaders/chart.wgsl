// The cut face has negative radius. Positive words in this exponent band
// (>= 2^33 metres) carry two rational 12-bit radii and a five-bit share.
// Used by the forest caster too, where only the child radius is needed.
fn chart_radius(code: u32) -> f32 {
    return 0.3 * f32(code) / f32(4095u-code);
}

fn wood_radius(word: f32) -> f32 {
    if (word < 8589934592.0) { return word; }
    return chart_radius(bitcast<u32>(word) & 4095u);
}
