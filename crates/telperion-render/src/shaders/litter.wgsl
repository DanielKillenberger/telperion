struct LitterSample {
    albedo: vec3<f32>,
    coverage: f32,
    tilt: vec2<f32>,
};

// The same litter on the valley floor and beneath one crown. Coordinates
// and footprint scale together so the leaf edges fade at the same distance
// in pixels. The site supplies the amount of litter and its weathering.
fn fallen_litter(place: vec2f, texel: f32, ring_density: f32, fine_n: f32, clump_n: f32,
                 damp_leaf: vec3f, weathered_leaf: vec3f, twig_col: vec3f, aspect: f32) -> LitterSample {
    // Continuous duff bed under the fragments, kept at distance.
    let macro_duff = clamp(ring_density * (0.42 + 0.22 * fine_n), 0.0, 0.64);
    var col = mix(damp_leaf, weathered_leaf, 0.35 + 0.45 * clump_n);
    var cov = macro_duff;
    var tilt = vec2<f32>(0.0);

    // Two overlapping small irregular fragmented leaf/needle duff layers (~4.5 cm & ~7 cm).
    let leaf_keep = 1.0 - smoothstep(0.010, 0.036, texel);
    if (leaf_keep > 0.0) {
        let warp = (vec2<f32>(fine_n, value_noise(place * 9.3 + vec2<f32>(-14.2, 6.8))) - 0.5) * 0.022;
        let wp = place + warp;
        for (var layer = 0u; layer < 2u; layer++) {
            let cell_sz = select(0.074, 0.048, layer == 0u);
            let seed_off = select(vec2<f32>(17.3, -23.9), vec2<f32>(0.0, 0.0), layer == 0u);
            let g = wp / cell_sz + seed_off;
            let cid = floor(g);
            let f = fract(g) - 0.5;
            let h0 = bark_hash(cid);
            let h1 = bark_hash(cid + vec2<f32>(19.3, 47.1));
            let h2 = bark_hash(cid + vec2<f32>(83.7, 11.9));
            let center = (vec2<f32>(h0, h1) - 0.5) * 0.44;
            let d = f - center;
            let ang = h2 * 6.2831853;
            let ca = cos(ang);
            let sa = sin(ang);
            let rot = vec2<f32>(d.x * ca - d.y * sa, d.x * sa + d.y * ca);
            // Irregular organic leaf/needle fragment (narrower & jagged, never clean geometric oval).
            let sz = 0.22 + 0.14 * h0;
            let jag = 1.0 + 0.22 * sin(atan2(rot.y, rot.x) * 3.0 + h1 * 6.28)
                + 0.14 * cos(atan2(rot.y, rot.x) * 5.0 - h0 * 6.28);
            let shape = length(vec2<f32>(rot.x / sz, rot.y / max(sz * aspect, 0.035))) / jag;
            let present = smoothstep(0.18, 0.72, ring_density * 1.45 + 0.22 - h1 * 0.62);
            let aa = max(texel / cell_sz * 2.4, 0.12);
            let mask = (1.0 - smoothstep(1.0 - aa, 1.0 + aa, shape)) * present * leaf_keep;
            // Subtle dark micro-AO rim underneath each fragment.
            let shadow_rim = (1.0 - smoothstep(1.0, 1.38, shape)) * (1.0 - mask) * present * leaf_keep * 0.26;
            if (shadow_rim > 0.01) {
                col *= 1.0 - shadow_rim;
            }
            if (mask > 0.01) {
                let tone_v = 0.74 + 0.46 * h0;
                let piece_col = mix(damp_leaf, weathered_leaf, h2) * tone_v;
                col = mix(col, piece_col, clamp(mask * 0.78, 0.0, 0.85));
                cov = max(cov, mask * 0.82);
                tilt += vec2<f32>(ca, sa) * ((h0 - 0.5) * 0.65 * mask);
            }
        }
    }

    // Scattered fine weathered fallen twigs (~18 cm cells).
    let twig_keep = 1.0 - smoothstep(0.010, 0.034, texel);
    if (twig_keep > 0.0) {
        let cell_sz = 0.18;
        let g = place / cell_sz + vec2<f32>(3.7, -9.1);
        let cid = floor(g);
        let f = fract(g) - 0.5;
        let h0 = bark_hash(cid + vec2<f32>(5.1, 29.7));
        let h1 = bark_hash(cid + vec2<f32>(41.3, 67.9));
        let ang = h0 * 6.2831853;
        let ca = cos(ang);
        let sa = sin(ang);
        let d = f - (vec2<f32>(h0, h1) - 0.5) * 0.42;
        let rot = vec2<f32>(d.x * ca - d.y * sa, d.x * sa + d.y * ca);
        let along = abs(rot.x) / (0.26 + 0.14 * h1);
        let across = abs(rot.y + 0.015 * sin(rot.x * 16.0)) / 0.018;
        let present = smoothstep(0.48, 0.88, ring_density + 0.20 - h1 * 0.72);
        let twig_m = (1.0 - smoothstep(0.85, 1.15, along))
            * (1.0 - smoothstep(0.7, 1.35, across))
            * present * twig_keep;
        if (twig_m > 0.01) {
            col = mix(col, twig_col * (0.75 + 0.35 * h0), twig_m * 0.82);
            cov = max(cov, twig_m * 0.78);
            tilt += vec2<f32>(-sa, ca) * (0.50 * twig_m);
        }
    }

    return LitterSample(col, cov, tilt);
}
