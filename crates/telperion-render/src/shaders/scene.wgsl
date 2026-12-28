// The Studio ground and the scale figure, under the same sky and the same sun
// the subject stands in. When `groundVariation > 0`, the floor adds subtle
// procedural root-collar soil mounding around the trunk base, band-limited
// meadow/forest-floor micro-detail (grass blades, soil grains, duff, micro-
// normal and roughness breakup), a mathematical fallen leaf/needle/twig litter
// ring tinted from the tree's own palette, and a soft atmospheric horizon.
// Clay mode and `groundVariation == 0` stay clean, flat, and exact.

struct Varying {
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    /// The vertex's own value, and in `w` how much of it is the floor: the
    /// ground disc is painted by the scene row, the figure by nothing.
    @location(1) colour: vec4<f32>,
    @location(2) world: vec3<f32>,
};

/// Half the breadth of the crown the ground lies under, or zero where no tree
/// is up. A stump keeps the ground of the crown that stood over it.
fn floor_crown() -> f32 {
    return max(max(u.crown_radii.x, u.crown_radii.z) * step(0.5, u.crown_centre.w), bitcast<f32>(u.atlas_layers.z));
}

/// Subtle organic root-collar soil mounding around the trunk base (`r < ~3.8 m`).
/// Strictly zero in Clay mode, when `groundVariation == 0`, or when no tree is up.
fn root_mound_height(xz: vec2<f32>) -> f32 {
    let crown_r = floor_crown();
    if (is_clay() || u.ground_dry.w <= 0.0 || crown_r <= 0.1) {
        return 0.0;
    }
    let span = clamp(crown_r * 0.45, 1.5, 3.6);
    let r = length(xz);
    if (r >= span * 1.2) {
        return 0.0;
    }
    let bell = exp(-(r * r) / (span * span * 0.28)) * (1.0 - smoothstep(span * 0.65, span * 1.18, r));
    let organic = 0.74 + 0.52 * value_noise(xz * 0.85 + vec2<f32>(4.3, -2.7));
    let amp = clamp(0.048 * (span / 2.6), 0.018, 0.062) * u.ground_dry.w;
    return amp * bell * organic;
}

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) colour: vec4<f32>,
) -> Varying {
    var pos = position;
    var nrm = normal;
    if (colour.a > 0.5 && !is_clay() && u.ground_dry.w > 0.0) {
        let h = root_mound_height(position.xz);
        if (h > 0.0) {
            pos.y += h;
            let eps = 0.18;
            let hx = root_mound_height(position.xz + vec2<f32>(eps, 0.0))
                - root_mound_height(position.xz - vec2<f32>(eps, 0.0));
            let hz = root_mound_height(position.xz + vec2<f32>(0.0, eps))
                - root_mound_height(position.xz - vec2<f32>(0.0, eps));
            nrm = normalize(vec3<f32>(-hx / (2.0 * eps), 1.0, -hz / (2.0 * eps)));
        }
    }
    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(pos, 1.0);
    out.normal = nrm;
    out.colour = colour;
    out.world = pos;
    return out;
}

@fragment
fn depth_only() {}

/// Band-limited world-space value noise at spatial period `scale` metres.
fn floor_band(place: vec2<f32>, scale: f32, texel: f32, offset: vec2<f32>) -> f32 {
    let kept = 1.0 - smoothstep(0.32, 0.95, texel / max(scale, 1e-4));
    if (kept <= 0.0) {
        return 0.5;
    }
    return 0.5 + (value_noise(place / scale + offset) - 0.5) * kept;
}

/// Procedural fallen leaf/needle/twig litter scattered mathematically around
/// the root flare and crown drip line. Zero bitmaps, zero species branches;
/// dormant when `u.crown_radii.w < 0.5` (bare/empty) and no crown was cut off,
/// in bare view, or when `groundVariation == 0`.
struct LitterSample {
    albedo: vec3<f32>,
    coverage: f32,
    tilt: vec2<f32>,
};

fn floor_litter(place: vec2<f32>, texel: f32, base_humus: vec3<f32>) -> LitterSample {
    let stood = bitcast<f32>(u.atlas_layers.w);
    let crown_r = max(max(u.crown_radii.x, u.crown_radii.z), stood);
    if ((u.crown_radii.w < 0.5 && stood <= 0.0) || crown_r < 0.4 || u.ground_dry.w <= 0.0) {
        return LitterSample(vec3<f32>(0.0), 0.0, vec2<f32>(0.0));
    }
    let dist = length(place);
    let reach = clamp(crown_r * 0.85, 1.3, 6.2);
    if (dist > reach * 1.35) {
        return LitterSample(vec3<f32>(0.0), 0.0, vec2<f32>(0.0));
    }
    let patch_n = value_noise(place * 0.72 + vec2<f32>(13.4, -8.2));
    let clump_n = value_noise(place * 2.4 + vec2<f32>(-5.7, 19.3));
    let fine_n = value_noise(place * 7.5 + vec2<f32>(2.9, -11.4));
    let radial = 1.0 - smoothstep(reach * 0.16, reach * (0.78 + 0.40 * patch_n), dist);
    let ring_density = radial * smoothstep(0.22, 0.76, patch_n * 0.55 + clump_n * 0.45)
        * u.ground_dry.w;
    if (ring_density <= 0.01) {
        return LitterSample(vec3<f32>(0.0), 0.0, vec2<f32>(0.0));
    }

    // Weathered earthy fallen-duff palette derived from the tree's own dead leaf,
    // living leaf, and bark — desaturated & darkened toward damp woodland umber
    // so fallen litter never reads as bright confetti ovals.
    let umber = vec3<f32>(0.085, 0.066, 0.044);
    let raw_dead = select(
        mix(u.leaf_front.rgb * vec3<f32>(0.55, 0.44, 0.24), u.bark.rgb, 0.50),
        u.leaf_dead.rgb,
        dot(u.leaf_dead.rgb, vec3<f32>(1.0)) > 0.01,
    );
    let dead_luma = dot(raw_dead, vec3<f32>(0.2126, 0.7152, 0.0722));
    let desat_dead = mix(vec3<f32>(dead_luma), raw_dead, 0.42);
    let weathered_leaf = mix(umber, desat_dead * vec3<f32>(0.56, 0.48, 0.36), 0.58);
    let damp_leaf = mix(umber * 0.75, weathered_leaf * 0.72, 0.65);
    let twig_col = mix(u.bark.rgb * 0.58, umber, 0.45);

    // Continuous macro duff bed under the root flare (survives cleanly at distance).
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
            let aspect = mix(0.20, 0.46, clamp(u.leaf_detail.z, 0.0, 1.0));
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

/// Natural meadow / forest-floor shading parameters at `place`.
struct GroundSurface {
    albedo: vec3<f32>,
    normal: vec3<f32>,
    roughness: f32,
    grassiness: f32,
};

fn ground_surface(place: vec2<f32>, n_geo: vec3<f32>, texel: f32) -> GroundSurface {
    let var_amt = u.ground_dry.w;
    if (var_amt <= 0.0) {
        return GroundSurface(u.ground_colour.rgb, n_geo, 0.92, 0.0);
    }
    let rot1 = mat2x2<f32>(0.6, 0.8, -0.8, 0.6);
    let rot2 = mat2x2<f32>(-0.37, 0.93, -0.93, -0.37);
    let r1 = rot1 * place;
    let r2 = rot2 * place;

    // Multi-angle isotropic organic meadow turf, soil crumbs, and dry grass tufts
    // (no axis-aligned stretched sine waves).
    let share = smoothstep(0.24, 0.76, ground_field(place));
    let broad2 = floor_band(r1, 4.2, texel, vec2<f32>(-7.4, 11.2));
    let tuft = floor_band(r2, 0.78, texel, vec2<f32>(9.2, -4.6));
    let clump = floor_band(place, 0.22, texel, vec2<f32>(-21.4, 13.8));
    let blade = floor_band(r1, 0.068, texel, vec2<f32>(4.1, -17.3));
    let grit = floor_band(r2, 0.026, texel, vec2<f32>(15.8, 6.4));

    // Calm earthy meadow & rich woodland loam/humus around the root collar.
    var albedo = mix(u.ground_colour.rgb, u.ground_dry.rgb, var_amt * share);
    let dark_loam = mix(
        u.ground_colour.rgb * vec3<f32>(0.42, 0.34, 0.24),
        u.ground_dry.rgb * vec3<f32>(0.36, 0.29, 0.20),
        0.5,
    );
    let humus = dark_loam * vec3<f32>(0.82, 0.76, 0.68);

    // Zero-mean fine multi-scale organic breakup (grass blades + turf + soil crumbs).
    let grain = 0.24 * (tuft - 0.5) + 0.30 * (clump - 0.5) + 0.28 * (blade - 0.5) + 0.18 * (grit - 0.5);
    albedo *= 1.0 + 0.76 * var_amt * grain;

    // Rich dark moist earth & woodland moss apron around the root collar.
    let crown_r = floor_crown();
    let has_tree = select(0.0, 1.0, crown_r > 0.2);
    let collar_r = clamp(crown_r * 0.44, 1.1, 3.3);
    let dist = length(place);
    let root_collar = has_tree
        * (1.0 - smoothstep(collar_r * 0.25, collar_r * (0.88 + 0.38 * broad2), dist))
        * var_amt;
    let soil_break = clamp(
        root_collar * (0.68 + 0.32 * smoothstep(0.30, 0.72, clump))
        + var_amt * smoothstep(0.70, 0.92, broad2 * 0.55 + clump * 0.45) * 0.24,
        0.0,
        0.86,
    );
    let moss_patch = root_collar * smoothstep(0.48, 0.80, tuft * 0.55 + broad2 * 0.45) * 0.36;
    let moss_col = u.ground_colour.rgb * vec3<f32>(0.46, 0.62, 0.35);
    albedo = mix(albedo, humus * (0.76 + 0.48 * grit), soil_break);
    albedo = mix(albedo, moss_col * (0.80 + 0.38 * blade), moss_patch);

    // Procedural fallen leaf/needle/twig litter bed.
    let litter = floor_litter(place, texel, humus);
    albedo = mix(albedo, litter.albedo, litter.coverage);

    // Subtle damp humus darkening right against the root collar (`r < 0.5 * collar_r`)
    // so roots seat naturally into dark earth.
    let collar_seat = has_tree * (1.0 - smoothstep(0.18, collar_r * 0.55, dist)) * var_amt;
    albedo *= 1.0 - 0.22 * collar_seat;

    // Band-limited crisp analytic micro-normal breakup (soil crumbs + grass blades + litter tilt),
    // attenuated cleanly at extreme grazing angles so low-elevation macro backgrounds never ripple.
    let near_n = 1.0 - smoothstep(0.012, 0.12, texel);
    let view_n = smoothstep(0.06, 0.30, abs(dot(n_geo, normalize(u.eye.xyz - vec3<f32>(place.x, 0.0, place.y)))));
    var n = n_geo;
    if (near_n * view_n > 0.0) {
        let eps = max(texel * 0.75, 0.009);
        let h0 = 0.25 * clump + 0.42 * blade + 0.33 * grit;
        let hx = 0.25 * floor_band(place + vec2<f32>(eps, 0.0), 0.22, texel, vec2<f32>(-21.4, 13.8))
            + 0.42 * floor_band(rot1 * (place + vec2<f32>(eps, 0.0)), 0.068, texel, vec2<f32>(4.1, -17.3))
            + 0.33 * floor_band(rot2 * (place + vec2<f32>(eps, 0.0)), 0.026, texel, vec2<f32>(15.8, 6.4));
        let hz = 0.25 * floor_band(place + vec2<f32>(0.0, eps), 0.22, texel, vec2<f32>(-21.4, 13.8))
            + 0.42 * floor_band(rot1 * (place + vec2<f32>(0.0, eps)), 0.068, texel, vec2<f32>(4.1, -17.3))
            + 0.33 * floor_band(rot2 * (place + vec2<f32>(0.0, eps)), 0.026, texel, vec2<f32>(15.8, 6.4));
        let slope = clamp(vec2<f32>(hx - h0, hz - h0) / eps * 0.024, vec2<f32>(-0.34), vec2<f32>(0.34));
        let tilt = (slope + litter.tilt * 0.42) * (near_n * view_n * var_amt);
        n = normalize(vec3<f32>(n_geo.x - tilt.x, n_geo.y, n_geo.z - tilt.y));
    }

    let grassiness = (1.0 - soil_break) * (1.0 - 0.75 * litter.coverage) * var_amt;
    let rough = clamp(mix(0.95, 0.78, grassiness) + 0.06 * (grit - 0.5) - 0.14 * root_collar * (1.0 - litter.coverage), 0.62, 0.97);
    return GroundSurface(max(albedo, vec3<f32>(0.0)), n, rough, grassiness);
}

const CROWN_SHADE = 0.58;

/// The share of the sky the subject's crown hides from a place on the ground.
fn crown_shade(world: vec3<f32>) -> f32 {
    let radii = u.crown_radii.xyz;
    if (min(radii.x, min(radii.y, radii.z)) <= 0.0) {
        return 0.0;
    }
    let to = (u.crown_centre.xyz - world) / radii;
    let far = max(dot(to, to), 1.0);
    return CROWN_SHADE * u.crown_radii.w * max(to.y, 0.0) / (far * sqrt(far));
}

/// Soft natural atmospheric horizon & aerial perspective: blends far ground
/// smoothly into the hazy daylight horizon without touching the foreground
/// around the tree. Zero when `hazeDistance == 0`.
fn floor_haze(world: vec3<f32>) -> f32 {
    let distance = u.atmosphere.y;
    if (distance <= 0.0) {
        return 0.0;
    }
    let beyond = max(length(world.xz - u.eye.xz) - length(u.eye.xz), 0.0);
    let aerial = 1.0 - exp(-beyond / max(distance * 0.92, 1e-3));
    let rim = smoothstep(0.42, 0.96, length(world.xz) / max(u.atmosphere.z, 1.0));
    return clamp(max(aerial, rim * rim * (3.0 - 2.0 * rim)), 0.0, 1.0);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    let n_geo = normalize(in.normal);
    if (is_clay()) {
        return vec4<f32>(in.colour.rgb * clay_light(n_geo), 1.0);
    }
    let texel = max(length(dpdx(in.world.xz)), length(dpdy(in.world.xz)));
    let floor_s = ground_surface(in.world.xz, n_geo, texel);
    let albedo = mix(in.colour.rgb, floor_s.albedo, in.colour.a);
    let n = normalize(mix(n_geo, floor_s.normal, in.colour.a));

    let ss = screen_occlusion(in.clip.xy, in.world);
    let open = 1.0 - crown_shade(in.world) * in.colour.a;
    let sun_dir = u.sun_direction.xyz;
    let sun_vis = min(sunlight_at(in.world, n_geo, in.clip.xy), ss.y);
    let direct = u.sun.rgb * max(dot(n, sun_dir), 0.0) * sun_vis;
    let indirect = ambient(n) * (open * ss.x);

    // Subtle grazing sky IBL reflection and backlit grass sheen on natural ground.
    var spec_glow = vec3<f32>(0.0);
    if (in.colour.a > 0.5 && u.ground_dry.w > 0.0) {
        let to_eye = normalize(u.eye.xyz - in.world);
        let smooth_g = 1.0 - floor_s.roughness;
        let f_grazing = sheen(n, to_eye, 0.02) * (smooth_g * smooth_g);
        spec_glow += ibl_specular(reflect(-to_eye, n), floor_s.roughness) * (f_grazing * open * ss.x * 0.55);
        let back = max(dot(-to_eye, sun_dir), 0.0);
        spec_glow += albedo * u.sun.rgb * (back * back * back * 0.10 * floor_s.grassiness * sun_vis);
    }

    let lit = albedo * (indirect + direct) + spec_glow;
    let across = vec3<f32>(in.world.x - u.eye.x, 0.0, in.world.z - u.eye.z);
    let across_dir = across / max(length(across), 1e-6);
    // Soft luminous atmospheric horizon slightly above 0 elevation so the rim dissolves smoothly.
    let skyline = sky_radiance(normalize(vec3<f32>(across_dir.x, 0.015, across_dir.z)));
    let haze = floor_haze(in.world) * in.colour.a;
    if (u.sources[0].sphere.w + u.sources[1].sphere.w > 0.0) {
        let diffuse = albedo * bloom_light(in.world, n);
        return vec4f(tone(mix(lit + diffuse, skyline, haze) + veil(in.world)), 1.0);
    }
    return vec4<f32>(tone(mix(lit, skyline, haze)), 1.0);
}
