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
    let q = place / 1100.0;
    let warp = vec2<f32>(
        valley_fbm(q * 0.7 + vec2<f32>(4.1, 9.3), 3, 1.0),
        valley_fbm(q * 0.7 + vec2<f32>(-6.2, 1.4), 3, 1.0),
    ) - 0.5;
    let raw = valley_fbm(q + 1.5 * warp, 5, fine);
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
    let lit = exp(-2.6 * max(ahead - 0.3 * density, 0.0)) * (1.0 - 0.4 * density);
    let crest = u.sun.rgb * vec3<f32>(0.22, 0.21, 0.19) + u.sky_horizon.rgb * 0.25;
    let slate = mix(u.sky_horizon.rgb, u.sky_zenith.rgb, 0.45) * vec3<f32>(0.78, 0.80, 0.98)
        + u.sun.rgb * 0.025;
    let edge = smoothstep(0.0, 0.3, density) * (1.0 - density);
    let silver = u.sun.rgb * (0.018 * valley_phase(facing, 0.72) * edge);
    let colour = mix(slate, crest, lit) + silver;
    return vec4<f32>(colour, density * rise * 0.96);
}

/// The cirrus veil: fine filaments stretched along the high wind, catching
/// the low sun's gold long before the bank does.
fn valley_veil(direction: vec3<f32>, facing: f32, rise: f32, drift: vec2<f32>) -> vec4<f32> {
    let high = valley_layer(direction, CIRRUS_HEIGHT) + drift * 1.6;
    let along = vec2<f32>(dot(high, vec2<f32>(0.94, 0.34)), dot(high, vec2<f32>(-0.34, 0.94)));
    let fine = 1.0 - smoothstep(12000.0, 40000.0, length(high));
    let streak = valley_fbm(along / vec2<f32>(5200.0, 700.0), 3, fine);
    let cover = smoothstep(0.56, 0.82, streak) * 0.42 * rise;
    let gold = u.sun.rgb * vec3<f32>(0.24, 0.21, 0.16);
    let glow = u.sun.rgb * (0.01 * valley_phase(facing, 0.6));
    return vec4<f32>(mix(u.sky_horizon.rgb, gold, 0.55) + glow, cover);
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
    // Softly deepen the mist slightly below y = 0 behind any deep valley gap.
    let below = smoothstep(0.0, -0.10, direction.y);
    colour = mix(colour, u.sky_horizon.rgb * vec3<f32>(0.88, 0.88, 0.86), below * 0.45);
    // A slow gradient stair-steps into bands at eight bits, so each pixel
    // is moved by its own hash, about one step from lowest to highest.
    let pixel = vec2<u32>(in.clip.xy);
    let offset = vary(pixel.y * 65536u + pixel.x).x - 0.5;
    return vec4<f32>(tone(colour) + vec3<f32>(offset / 255.0), 1.0);
}
