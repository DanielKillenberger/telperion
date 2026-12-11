// The sky over a sculpted valley (fn-393): one triangle over the whole frame,
// drawn behind everything and writing no depth. Under it lies the row's
// horizon opening into a clear cerulean; on it a golden sun disc in a soft
// forward halo, and two layers of
// sunlit cloud on a dome bent down to the horizon: a cumulus bank about
// 1.8 km up that drifts with the wind, and a high veil of cirrus about 6 km up.
// Every colour is the row's sun or sky; the clouds only decide how much of
// each a pixel sees. The creek's mirror draws the same sky from below.

struct ValleySky {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vertex(@builtin(vertex_index) index: u32) -> ValleySky {
    // One triangle that covers the frame: (-1,-1), (3,-1), (-1,3).
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u)) * 2.0 - 1.0;
    var out: ValleySky;
    out.clip = vec4<f32>(corner, 1.0, 1.0);
    out.ndc = corner;
    return out;
}

const CUMULUS_HEIGHT = 1800.0;
const CIRRUS_HEIGHT = 6000.0;

/// Henyey and Greenstein's phase without its constant: how much light the
/// droplets throw on along the way it came, peaked toward the sun.
fn valley_phase(cosine: f32, g: f32) -> f32 {
    let g2 = g * g;
    let d = max(1.0 + g2 - 2.0 * g * cosine, 1e-4);
    return (1.0 - g2) / (d * sqrt(d));
}

/// Where a ray from the eye meets a layer `height` metres up, on a dome bent
/// down toward the horizon so the far layer closes in rather than running
/// out to infinity: metres across the ground from under the eye.
fn valley_layer(direction: vec3<f32>, height: f32) -> vec2<f32> {
    return direction.xz * (height / (direction.y + 0.16));
}

/// The valley's clear sky: the row's horizon at the skyline, so the haze
/// below it draws no seam, held only through a thin luminous apricot
/// ribbon (y 0 to 0.045) and opening fast into a clean alpine cerulean by
/// y 0.14 (about 8 degrees), deepening to the zenith overhead. The blend
/// runs in log space, so gold and blue meet as a soft blue rather than a
/// muddy grey; an aerial view looking down still sees blue over the ridges.
fn valley_gradient(direction: vec3<f32>) -> vec3<f32> {
    let y = clamp(direction.y, 0.0, 1.0);
    let horizon = max(u.sky_horizon.rgb, vec3<f32>(1e-4));
    let cerulean = max(valley_cerulean(), vec3<f32>(1e-4));
    let up = smoothstep(0.03, 0.14, y);
    let open = exp(mix(log(horizon), log(cerulean), up));
    let high = mix(open, u.sky_zenith.rgb, 0.85 * smoothstep(0.32, 1.0, y));
    let band = smoothstep(0.0, 0.012, y) * (1.0 - smoothstep(0.025, 0.045, y));
    let apricot = horizon * vec3<f32>(1.08, 0.88, 0.64);
    return mix(high, apricot, 0.6 * band) + sun_glow_radiance(direction);
}

/// Value noise over octaves about one half, each turned off the last one's
/// grid; octaves past the second keep `fine` of themselves, so a far layer
/// whose pixels span many cells settles to its broad shapes.
fn valley_fbm(p: vec2<f32>, octaves: i32, fine: f32) -> f32 {
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    var q = p;
    var sum = 0.0;
    var weight = 0.5;
    var total = 0.0;
    for (var i = 0; i < octaves; i++) {
        let keep = select(1.0, fine, i >= 2);
        sum += weight * keep * (value_noise(q) - 0.5);
        total += weight;
        q = turn * q * 2.02 + vec2<f32>(3.1, 1.7);
        weight *= 0.5;
    }
    return 0.5 + sum / total;
}

/// The cumulus bank's density at a place on its layer, in 0..1: warped fBm
/// over cells about 1.1 km across, thresholded into banks whose cover
/// itself drifts over tens of kilometres.
fn valley_cumulus(place: vec2<f32>, fine: f32) -> f32 {
    let q = place / 805.0;
    let warp = vec2<f32>(
        valley_fbm(q * 0.7 + vec2<f32>(4.1, 9.3), 3, 1.0),
        valley_fbm(q * 0.7 + vec2<f32>(-6.2, 1.4), 3, 1.0),
    ) - 0.5;
    let raw = valley_fbm(q + 0.86 * warp, 5, fine);
    let cover = value_noise(place / 9000.0 + vec2<f32>(2.7, -1.9));
    return smoothstep(0.43 + 0.08 * cover, 0.70, raw);
}

/// The cumulus as a pixel sees it: colour in `rgb`, cover in `a`. A second
/// density read a little toward the sun along the layer is the cloud's own
/// shadow, so a crest facing the sun takes warm golden cream and the body
/// behind it falls to a cool slate lavender; thin edges near the sun glow
/// with the droplets' forward scatter.
fn valley_bank(direction: vec3<f32>, facing: f32, rise: f32, drift: vec2<f32>) -> vec4<f32> {
    let place = valley_layer(direction, CUMULUS_HEIGHT) + drift;
    let fine = 1.0 - smoothstep(3500.0, 12000.0, length(place - drift));
    let density = valley_cumulus(place, fine);
    if (density <= 0.0) {
        return vec4<f32>(0.0);
    }
    let across = u.sun_direction.xz;
    let toward = across / max(length(across), 1e-3);
    let ahead = valley_cumulus(place + toward * 260.0, fine);
    // Grazing sunlight crosses a longer section of the cloud. Let an
    // exposed crest catch the sun while the optically thick base stays cool.
    let path = mix(3.25, 1.75, clamp(u.sun_direction.y, 0.0, 1.0));
    let optical_depth = path * (0.82 * ahead + 0.28 * density);
    let rim = max(density - ahead, 0.0);
    let lit = clamp(exp(-optical_depth) + 0.52 * rim, 0.0, 1.0);
    let crest = u.sun.rgb * vec3<f32>(0.22, 0.21, 0.19) + u.sky_horizon.rgb * 0.25;
    let slate = mix(u.sky_horizon.rgb, u.sky_zenith.rgb, 0.45) * vec3<f32>(0.78, 0.80, 0.98)
        + u.sun.rgb * 0.025;
    let edge = smoothstep(0.0, 0.3, density) * (1.0 - density) + 0.24 * rim;
    let silver = u.sun.rgb * (0.018 * valley_phase(facing, 0.72) * edge);
    let colour = mix(slate, crest, lit) + silver;
    return vec4<f32>(colour, (1.0 - exp(-2.75 * density)) * rise);
}

/// The cirrus veil: softly warped high filaments catching the low sun's gold.
fn valley_veil(direction: vec3<f32>, facing: f32, rise: f32, drift: vec2<f32>) -> vec4<f32> {
    let high = valley_layer(direction, CIRRUS_HEIGHT) + drift * 1.4;
    let along = vec2<f32>(dot(high, vec2<f32>(0.90, 0.44)), dot(high, vec2<f32>(-0.44, 0.90)));
    let fine = 1.0 - smoothstep(12000.0, 40000.0, length(high));
    let q = along / vec2<f32>(3400.0, 1550.0);
    let warp = vec2<f32>(
        valley_fbm(q * 0.65 + vec2<f32>(2.3, -5.1), 3, 1.0),
        valley_fbm(q * 0.65 + vec2<f32>(-4.7, 3.8), 3, 1.0),
    ) - 0.5;
    let streak = valley_fbm(q + 1.15 * warp, 4, fine);
    let cover = smoothstep(0.54, 0.84, streak) * 0.28 * rise;
    let gold = u.sun.rgb * vec3<f32>(0.24, 0.21, 0.16);
    let glow = u.sun.rgb * (0.01 * valley_phase(facing, 0.6));
    return vec4<f32>(mix(u.sky_horizon.rgb, gold, 0.55) + glow, cover);
}

/// Sample a circle so the skyline closes at every azimuth. Fold each
/// octave into a sharp crest. A high parent carries broken shoulders
/// into the next octave while scree settles into the valleys.
fn ridge_height(ring: vec2<f32>, freq: f32, seed: vec2<f32>) -> f32 {
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    let p = ring * freq + seed;
    let mass = value_noise(p);
    var height = 0.25 + 0.47 * mass;
    var q = turn * p * 2.35 + vec2<f32>(7.3, -3.1);
    var weight = 0.29;
    var shoulder = 0.68 + 0.32 * mass;
    for (var i = 0; i < 5; i++) {
        let flank = value_noise(q);
        let crest = 1.0 - abs(2.0 * flank - 1.0);
        let ridge = crest * crest;
        // Keep some signed relief: a steep scarp above a gentler dip slope.
        height += weight * shoulder * (0.56 * (ridge - 0.46) + 0.54 * (flank - 0.5));
        shoulder = 0.53 + 0.47 * ridge;
        weight *= 0.55;
        q = turn * q * 2.27 + vec2<f32>(3.1, 1.7);
    }
    return height;
}

/// Four overlapping alpine ranges, from pale summits to wooded foothills.
fn valley_mountains(direction: vec3<f32>, clear: vec3<f32>, facing: f32) -> vec3<f32> {
    let horiz = length(direction.xz);
    let ring = select(vec2<f32>(1.0, 0.0), direction.xz / max(horiz, 1e-4), horiz > 1e-4);
    let sun_h = normalize(vec2<f32>(u.sun_direction.x, u.sun_direction.z) + vec2<f32>(1e-5, 0.0));
    let tang = vec2<f32>(-ring.y, ring.x);
    let sun_side = dot(tang, sun_h);
    let sun_glow = u.sun.rgb * vec3<f32>(1.0, 0.84, 0.60) * (0.010 * valley_phase(facing, 0.68));
    // Cool atmospheric perspective sky-haze blend (never a flat solid beige wall).
    let cool_haze = mix(u.sky_horizon.rgb, valley_cerulean(), 0.50) * vec3<f32>(0.88, 0.90, 0.96) + sun_glow;
    let warm_mist = u.sky_horizon.rgb * vec3<f32>(0.94, 0.90, 0.84) + sun_glow;
    let haze_d = max(u.atmosphere.y, 1.0);

    var out = clear;
    // Far-to-near painter's order: distant hazy alpine ridge -> closer forested hills.
    for (var layer = 3; layer >= 0; layer--) {
        let lf = f32(layer);
        let dist = select(
            select(select(780.0, 1450.0, layer == 1), 2450.0, layer == 2),
            4100.0,
            layer == 3,
        );
        let freq = 2.5 + 0.75 * lf;
        let seed = vec2<f32>(lf * 13.7 + 4.2, lf * -9.3 + 1.8);
        // Space the nearer foothills down into the valley. The camera's
        // height changes their apparent elevation, including in the mirror.
        let base_y = -0.078 + 0.021 * lf - u.eye.y / dist;
        let amp_y = 0.116 + 0.006 * lf;

        let h0 = ridge_height(ring, freq, seed);
        let ridge_y = base_y + amp_y * h0;

        let soft = 0.00085 + 0.00035 * lf;
        let mask = 1.0 - smoothstep(ridge_y - soft, ridge_y + soft, direction.y);
        if (mask <= 0.0) {
            continue;
        }
        // Slope lighting plus 2D hillside relief so flanks have subtle 3D form.
        let eps = 0.008;
        let ring_r = normalize(ring + tang * eps);
        let h1 = ridge_height(ring_r, freq, seed);
        let slope = clamp((h0 - h1) * amp_y / eps, -1.0, 1.0);
        let depth_below = max((ridge_y - direction.y) / amp_y, 0.0);
        let flank_tex = valley_fbm(
            ring * (18.5 + 2.0 * lf) + vec2<f32>(depth_below * 1.9, -depth_below * 1.3) + seed,
            3,
            1.0,
        );
        // Lose the crest's directional relief down in the misty troughs.
        let facet = slope * sun_side * (1.0 - smoothstep(0.0, 0.14 + 0.21 * flank_tex, depth_below));
        let lit = clamp(
            0.42 + 0.45 * facet - 0.14 * dot(ring, sun_h) + 0.22 * (flank_tex - 0.5),
            0.10,
            1.0,
        );

        // Cool misty evergreen-slate on nearer hills transitioning to pale alpine blue afar.
        let wood_near = vec3<f32>(0.034, 0.054, 0.042) * (0.84 + 0.32 * flank_tex);
        let wood_far = vec3<f32>(0.052, 0.072, 0.098) * (0.88 + 0.24 * flank_tex);
        let albedo = mix(wood_near, wood_far, lf / 3.0);
        let sun_tint = u.sun.rgb * vec3<f32>(0.22, 0.20, 0.16) * lit;
        let sky_fill = mix(u.sky_zenith.rgb, u.sky_horizon.rgb, 0.50) * vec3<f32>(0.34, 0.40, 0.52);
        let shaded = albedo * (sky_fill + sun_tint);

        // Match foreground aerial perspective seamlessly: nearest hills already sit
        // behind the 560 m valley in golden-cool atmospheric haze (no harsh dark bar).
        // Progressively lose contrast into the same mood as the valley.
        // Retain the near silhouette in mist and far relief at noon.
        let extinction = 1.0 - exp(-dist / (haze_d * 3.1));
        let fog = 0.29 + 0.53 * extinction + 0.029 * lf - (0.12 * lit + 0.09 * flank_tex - 0.09) * (1.0 - extinction);
        let trough_mist = smoothstep(0.22, 0.97, depth_below) * (0.24 + 0.12 * lf) * (1.3 - flank_tex);
        let atm = mix(cool_haze, warm_mist, 0.22 + 0.26 * max(facing, 0.0) + 0.33 * trough_mist);
        let mist = clamp(fog + trough_mist * (1.0 - fog) * 0.55, 0.0, 0.92);
        let layer_col = mix(shaded, atm * (1.0 + 0.052 * facet), mist);
        let far_fade = select(1.0, 0.68, layer == 3);
        out = mix(out, layer_col, mask * far_fade);
    }
    return out;
}

@fragment
fn fragment(in: ValleySky) -> @location(0) vec4<f32> {
    let direction = normalize(
        u.ray_forward.xyz + in.ndc.x * u.ray_right.xyz + in.ndc.y * u.ray_up.xyz,
    );
    let facing = dot(direction, u.sun_direction.xyz);
    let clear = valley_gradient(direction)
        + u.sun.rgb * vec3<f32>(1.0, 0.86, 0.62) * (0.008 * valley_phase(facing, 0.78));
    var colour = clear;
    var bank = vec4<f32>(0.0);
    var veil = vec4<f32>(0.0);
    // The layers rise out of the ribbon just over the skyline, so sunlit
    // billows sit right above the far ridges even from the air, and the bank
    // thins past y 0.28 so the high sky stays clear.
    let rise = smoothstep(0.008, 0.03, direction.y);
    if (rise > 0.0) {
        let drift = u.wind.xy * (u.wind.w * (5.0 + 9.0 * u.wind.z));
        let deck = rise * (1.0 - 0.7 * smoothstep(0.28, 0.7, direction.y));
        veil = valley_veil(direction, facing, rise, drift);
        bank = valley_bank(direction, facing, deck, drift);
        let low = 0.4 * (1.0 - smoothstep(0.015, 0.07, direction.y));
        bank = vec4<f32>(mix(bank.rgb, clear, low), bank.a);
        colour = mix(colour, veil.rgb, veil.a);
        colour = mix(colour, bank.rgb, bank.a);
    }
    // The disc, about a degree across, hidden by the bank and dimmed by the veil.
    let disc = smoothstep(0.99990, 0.99996, facing);
    colour += u.sun.rgb * vec3<f32>(1.0, 0.9, 0.7) * (24.0 * disc * (1.0 - bank.a) * (1.0 - 0.6 * veil.a));
    // Distant forested mountain ranges rise behind the sculpted valley so no view
    // ever drops into an abrupt horizon void.
    if (direction.y < 0.14 + max(-u.eye.y, 0.0) / 780.0) {
        colour = valley_mountains(direction, colour, facing);
    }
    // A slow gradient stair-steps into bands at eight bits, so each pixel
    // is moved by its own hash, about one step from lowest to highest.
    let pixel = vec2<u32>(in.clip.xy);
    let offset = vary(pixel.y * 65536u + pixel.x).x - 0.5;
    return vec4<f32>(tone(colour) + vec3<f32>(offset / 255.0), 1.0);
}
