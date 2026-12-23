// The bark: the material row's colour and roughness over the plaited surface,
// under the sun it stands in and the sky it stands beneath. In the clay room it
// is the one flat value it has always been, so form can still be judged with no
// material over it.

struct Varying {
    // Invariant: the depth prepass and the lit pass compute the same position
    // in two pipelines, and the lit pass tests against the prepass's depth.
    // INSPECT @location(11) inspection: vec3f,
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    // A circle survives the shared wrap triangle; a scalar angle does not.
    @location(7) maturity: f32, // BURL
    @location(6) parent: vec4f,
    @location(2) surface: vec3<f32>,
    @location(3) radius_height_sky: vec4<f32>,
    // The rest position in the tree's frame, where a trunk carving is read.
    @location(8) rest: vec4f,
    // The root valley's depth, how far the bark's relief has moved the mesh
    // in metres, and how much of it the mesh leaves to the ray.
    @location(10) relief: vec3f,
};

@group(1) @binding(0) var<storage, read> limbs: array<LimbPose>;

fn papery_gate() -> f32 {
    let lenticels = u.lenticel.z * smoothstep(0.0, 0.001, u.lenticel.y)
        * smoothstep(0.0, 1.0, u.lenticel.x);
    return 1.0 - smoothstep(0.08, 0.35, saturate(lenticels + u.peel.w));
}

// How much deeper the ray cuts smooth bark under its plates' lift.
fn plate_proud() -> f32 {
    return 0.2 * smoothstep(0.0, 0.01, u.plate.x) * (u.plate.z + u.plate.w);
}

// The share of the relief the mesh takes; papery bark leaves it to the ray.
fn mesh_share(radius: f32, furrow: f32) -> f32 {
    return bark_mesh_share(radius, u.bark_detail.x, furrow * papery_gate());
}

// Metres of relief for one unit of height, the same for the mesh and the ray.
fn relief_metres(radius: f32, furrow: f32, share: f32) -> f32 {
    return bark_relief_metres(radius, u.bark_detail.x, furrow,
        u.bark_structure.z * (1.0 + plate_proud() * (1.0 - share)));
}

// The mesh's relief at a chart (along, angle, radius) of the wood.
fn mesh_lift(chart: vec3f, height: f32, spacing: f32, skirt: f32) -> f32 {
    let ridge = u.bark_detail.x;
    let flow = bark_relief(chart.z, ridge) * smoothstep(0.012, 0.032, ridge) * papery_gate();
    let furrow = bark_furrow(bark_age(chart.z, max(height, 0.0)));
    let share = mesh_share(chart.z, furrow);
    return bark_mesh_lift(chart, ridge, share * relief_metres(chart.z, furrow, share), flow,
        i32(u.atlas_layers.x), spacing, skirt);
}

@vertex
fn vertex(
    // INSPECT @builtin(vertex_index) vertex_id: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) raw_coord: vec2<f32>,
    @location(3) raw_radius: f32,
    @location(4) limb: u32,
) -> Varying {
    let charts = bark_charts(raw_coord, raw_radius);
    let coord = charts.child.xy;
    let radius = charts.child.z;
    var out: Varying;
    var pos = position;
    var nrm = normal;
    let limb_id = limb & 0x00FFFFFFu;
    let wood_sky = f32((limb >> 24u) & 0xFFu) * (1.0 / 255.0);
    if (wind_domain.z > 0.0 || u.wind.z > 0.0 || u.contact.x > 0.0) {
        let idx = min(limb_id, arrayLength(&limbs) - 1u);
        let xform = studio_wind(blend_far_wind(position, eval_limb(position, limbs[idx]), u.motion_gust.yzw, u.plate_profile.z), u.motion_trunk.x);
        pos = xform.pos;
        nrm = qrot(xform.rot, normal);
    }
    nrm = normalize(nrm);
    var lift = 0.0;
    var held = 1.0;
    // INSPECT out.inspection = inspect_wood(0u, vertex_id, coord.x, distance(pos, position));
    if (!is_clay()) {
        let spacing = bark_mesh_spacing(bark_pixel(pos));
        lift = mesh_lift(charts.child, position.y, spacing, 0.0);
        if (charts.share > 0.0) {
            let bearer = mesh_lift(charts.parent, position.y, spacing, charts.share);
            lift = bark_skirt_lift(lift, bearer, charts.share);
        }
        let carried = 1.0 - unpack_low(normal.y);
        lift *= carried;
        held = 1.0 - carried * bark_mesh_follow(spacing, u.bark_detail.x);
        pos += nrm * lift;
    }
    let slot = select(CARVING_NONE, 0u, carvings.count.x > 0u);
    var offset = 0.0;
    if (slot != CARVING_NONE && !is_clay()) {
        offset = carved_offset(slot, position, radius);
        pos += nrm * offset;
    }
    out.clip = u.view_projection * vec4<f32>(pos, 1.0);
    out.normal = nrm;
    out.world = pos;
    out.radius_height_sky = vec4<f32>(radius, position.y, wood_sky, charts.share);
    out.maturity = f32((bitcast<u32>(normal.x)) & 127u) / 127.0; // BURL
    out.parent = parent_varying(charts);
    out.surface = vec3<f32>(coord.x, cos(coord.y), sin(coord.y));
    out.rest = vec4f(position, offset);
    out.relief = vec3f(unpack_low(normal.z), lift, held);
    return out;
}

// The depth prepass: the wood's depth alone, so the bark below runs once a
// pixel rather than once for every surface the pixel's ray crosses.
@fragment
fn depth_only() {}

@fragment
fn depth_fade(@builtin(position) clip: vec4<f32>) {
    if (u.plate_profile.w > 0.0 && bayer4x4(clip.xy) >= u.plate_profile.w) {
        discard;
    }
}


// Explicit LOD for the dependent reads along the view ray. The final
// shading sample still uses the two full anisotropic footprints.
fn bark_groove(circle: vec2f, along: f32, radius: f32, footprint: vec2f) -> f32 {
    if (!SMOOTH_BARK || u.lenticel.z <= 0.0 || u.lenticel.y <= 0.0) { return 0.0; }
    return lenticel_groove(circle, along, radius, footprint);
}

fn bark_height(circle: vec2f, along: f32, radius: f32, furrow: f32, footprint: vec2f,
    groove: f32) -> f32 {
    let tile = bark_tile_size(u.bark_detail.x);
    let uv = bark_coords(circle, along, radius, u.bark_detail.x);
    let depth = parallax_scale(radius, furrow);
    let width = max(footprint.x / tile.x, footprint.y / tile.y) * f32(textureDimensions(bark_atlas_a, 0).x);
    let lod = log2(max(max(1.0, depth / 0.006), width));
    let h = bark_ray_height(uv, bark_blend(circle),
        i32(u.atlas_layers.x), lod);
    return depth * h - groove;
}

fn parallax_scale(radius: f32, furrow: f32) -> f32 {
    return bark_depth(radius, u.bark_detail.x, furrow) * (1.0 + plate_proud());
}

// How old the bark is at a radius and height above the tree's foot:
// - When `mature_radius.x > 0`, wood ages from 0 to 1 over `[x, x + y]`.
// - When `mature_radius.z > 0` (`upperBarkHeight`), mature lower-bole bark
//   yields smoothly from 1 to 0 over `[z, z + w]`.
// - When both are active, both must hold (`r_age * h_age`).
// - When `mature_radius.z == 0`, this reduces bit-for-bit to radius-only aging.
fn bark_age(radius: f32, height: f32) -> f32 {
    return bark_age_eval(
        radius,
        height,
        u.mature_radius.x,
        u.mature_radius.y,
        u.mature_radius.z,
        u.mature_radius.w,
    );
}

// The furrow strength for a bark age: the row's own, giving way to old bark's.
fn bark_furrow(age: f32) -> f32 {
    return select(u.bark_detail.w, mix(u.bark_detail.w, u.mature.w, age),
        u.mature_radius.x > 0.0 || u.mature_radius.z > 0.0);
}

// Resolve the impressed pore below the interpolated atlas hit. The
// lenticel is analytic and too narrow to encode in the repeating atlas.
fn bark_parallax(surface: vec3<f32>, sx: vec3<f32>, sy: vec3<f32>, n: vec3<f32>,
    dx: vec3<f32>, dy: vec3<f32>, world: vec3<f32>, here: f32,
    colour_range: vec2<f32>, radius: f32, furrow: f32, footprint: vec2<f32>) -> vec3<f32> {
    let view = normalize(u.eye.xyz - world);
    let facing = dot(n, view);
    let across = view - n * facing;
    let span = length(across);
    if (span < 1e-4 || facing <= 0.0) { return surface; }
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let inverse = sign(det) / max(abs(det), 1e-10);
    let toward = across / span;
    let steps = vec2(dot(toward, rx), dot(toward, ry)) * inverse;
    // How far below the field's crest this fragment stands, and how far the
    // eye travels across the surface to look down that far. The floor of a
    // grazing furrow would walk without bound, so the slope is held.
    let below = max(colour_range.x + colour_range.y - here, 0.0);
    var walk = u.bark_structure.z * below * span / max(facing, 0.3);
    for (var correction = 0u; correction < 2u; correction += 1u) {
        let offset = steps * walk;
        let coord = surface - offset.x * sx - offset.y * sy;
        let circle = normalize(coord.yz);
        let sampled = bark_height(circle, coord.x, radius, furrow, footprint,
            bark_groove(circle, coord.x, radius, footprint));
        let corrected_below = max(colour_range.x + colour_range.y - sampled, 0.0);
        walk = mix(walk, u.bark_structure.z * corrected_below * span / max(facing, 0.3), 0.5);
    }
    let offset = steps * walk;
    return surface - offset.x * sx - offset.y * sy;
}

fn hero_skin(in: Varying, frame: BarkFrame, footprint: vec2f, socket: f32) -> WoodSkin {
    let base_normal = normalize(in.normal);
    let radius = in.radius_height_sky.x;
    let circle = normalize(in.surface.yz);
    let arc = circle * radius;
    let dx = frame.dx;
    let dy = frame.dy;
    let sx = frame.sx;
    let sy = frame.sy;
    // One low-frequency noise sample per fragment, shared by the whole pixel.
    let mottle_scale = max(u.bark_colour_detail.x, 0.0001);
    var mottle = 1.0;
    if (u.bark_colour_detail.x > 0.0 && u.bark_colour_detail.y > 0.0) {
        let noise = bark_noise2_filtered(vec2<f32>(dot(arc, vec2<f32>(0.8, 0.6)), in.surface.x)
            / mottle_scale, footprint / mottle_scale);
        mottle += u.bark_colour_detail.y * (2.0 * noise - 1.0);
    }
    // Ground contact and concave joined necks use geometry, independently
    // of relief height. Derivatives above stay outside material branches.
    // Bark height maturation uses tree-local rest height (`position.y`),
    // matching `forest_wood.wgsl` under wind sway.
    let age = bark_age(radius, max(in.radius_height_sky.y, 0.0));
    let furrow = bark_furrow(age);
    let old = mix(u.bark.rgb, u.mature.rgb, age);
    let youth = 1.0 - smoothstep(u.shoot.w, max(2.0 * u.shoot.w, 1e-6), radius);
    let base = select(old, mix(old, u.shoot.rgb, youth), u.shoot.w > 0.0);
    let grown =
        max(peel_maturity(radius, u.mature_radius.x, u.shedding), // PEEL
            wood_maturity(radius)
        ) // PEEL
        ;

    let strength = bark_macro_slope_strength(u.bark_detail.x, furrow);
    let scale = smoothstep(1.0, 2.5, radius / max(u.bark_detail.x, 0.0001));
    let furrowed = mesh_share(radius, furrow);
    let metres = grown * relief_metres(radius, furrow, furrowed);
    let above = max(in.world.y, 0.0);
    // Concave branch-socket proximity (for dark runoff & crevice AO) and smooth
    // C2 bark-flow swirl around healed knots/collars on mature ridged stems.
    let fork_socket = socket
        * (1.0 - smoothstep(0.0, 0.38, in.maturity)) // BURL
        * smoothstep(1.8, 3.5, above / max(radius, 1e-6));
    let lenticels = u.lenticel.z * smoothstep(0.0, 0.001, u.lenticel.y)
        * smoothstep(0.0, 1.0, u.lenticel.x);
    let skin = saturate(lenticels + u.peel.w);
    var hit = bark_trace(in.surface, radius, in.world, base_normal, footprint,
        metres, furrow * papery_gate(), in.relief.z, u.bark_detail.x, i32(u.atlas_layers.x), u.bark_structure.y, frame);
    // Ink-thin marks are attached to the outer skin. Moving them down
    // to the floor of a deep fissure makes them crawl between mips.
    var surface = mix(hit.coord, in.surface, skin * 0.90);
    let range = distance(u.eye.xyz, in.world);
    if (SMOOTH_BARK && grown>0.0 && lenticels > 0.0 && u.bark_structure.z > 0.0) {
        let facing = dot(base_normal, normalize(u.eye.xyz - in.world));
        let width = max(footprint.x, footprint.y);
        // Once the entire depression fits in the pixel, the box-averaged
        // groove supplies its normal without another search for its floor.
        let depression = LENTICEL_DEPTH * LENTICEL_THIN * u.lenticel.y
            * lenticels * u.bark_structure.z;
        let resolved = (1.0 - smoothstep(3.0, 8.0, range))
            * bark_pass(width / max(depression, 1e-8))
            * smoothstep(0.24, 0.65, facing) * scale;
        if (resolved > 0.0) {
            let c = normalize(surface.yz);
            let pore = bark_groove(c, surface.x, radius, footprint);
            if (pore > 0.0) {
                let top = bark_height(c, surface.x, radius, furrow, footprint, 0.0);
                let moved = bark_parallax(surface, sx, sy, base_normal, dx, dy, in.world,
                    top - pore, vec2f(top, 0.0), radius, furrow, footprint);
                surface = mix(surface, moved, resolved);
            }
        }
    }
    var sample = bark_surface(in.surface, hit, radius, frame, base_normal,
        grown*u.bark_detail.x, mix(0.32,strength,grown), i32(u.atlas_layers.x), u.grain.xy, in.world, mix(1.0,skin,grown),
        furrowed, metres);
    var shoot:WoodSkin;
    if (grown<1.0) {
        shoot=shoot_skin(in.surface,radius,sample,frame,footprint,
            base*mottle,u.bark.w,youth,u.lenticel,socket);
        if (grown<=0.0) {return shoot;}
    }
    let seen = normalize(surface.yz);
    // At arm’s length the rolled lip and pore share a finite penumbra.
    // Keep the original analytic profile for a macro view.
    let lip = 0.05 * u.lenticel.y * lenticels * smoothstep(0.55, 1.2, range);
    let plate_foot = max(footprint, vec2f(lip));
    var peel: PeelResponse; // PEEL
    if (u.shedding[1].w > 0.0) { // PEEL
        let rows = u.shedding; // PEEL
        peel = peel_response(arc, in.surface.x, radius, u.mature_radius.x, footprint, // PEEL
            base, rows[0], rows[1], rows[2], rows[3]); // PEEL
    } // PEEL
    // A fully replaced plate contributes only its optional identity tint. // PEEL
    var legacy = vec3f(0.5, 0.0, 0.0); // PEEL
    if (peel.amount < 1.0 || u.bark_structure.x != 0.0) { // PEEL
    let identity = bark_plate_identity(seen, surface.x, radius, u.bark_detail.x,
        plate_foot, u.plate, vec3(u.bark_structure.xw, u.peel.w));
        legacy = identity; // PEEL
    } // PEEL
    let identity = legacy; // PEEL
    var dash = vec2f(0.0);
    if (SMOOTH_BARK && u.lenticel.z > 0.0 && u.lenticel.y > 0.0) {
        dash = u.lenticel.z * lenticel_dash(seen, surface.x, radius, plate_foot,
            u.lenticel, LENTICEL_REACH_CELLS);
    }
    let cover = sample.detail.y * u.lichen.w;
    if (u.shedding[1].w > 0.0) { // PEEL
        let rows = u.shedding; // PEEL
        if (peel.amount > 0.0) { // PEEL
            let outer = peel_outer(peel.fresh); // PEEL
            sample.normal = normalize(mix(base_normal, sample.normal, outer)); // PEEL
            sample.normal = peel_normal(frame, arc, in.world, sample.normal, peel.slope); // PEEL
            sample.detail.z = peel_grain(sample.detail.z, outer, peel.amount * rows[0].w); // PEEL
            sample.height *= outer; // PEEL
            sample.cavity = mix(1.0, sample.cavity, outer); // PEEL
            hit.shade = mix(1.0, hit.shade, outer); // PEEL
            dash *= outer; // PEEL
        } // PEEL
    } // PEEL
    var bark = smooth_colour(base, vec3f(cover, dash.x, identity.y));
    if (peel.amount > 0.0) { // PEEL
        let exposed = smooth_colour(peel.pigment, vec3f(cover, dash.x, 0.0)); // PEEL
        bark = mix(bark, exposed, peel.amount); // PEEL
    } // PEEL
    let crest = max(sample.height, 0.0);
    let recess = max(-sample.height, 0.0);
    let grey = dot(bark, vec3f(0.2126, 0.7152, 0.0722));
    let weathered = vec3f(grey) - bark + u.weathering.rgb;
    let shade = smoothstep(-0.45, 0.65, -dot(base_normal, u.sun_direction.xyz));
    let away = saturate(0.5 - 0.5 * dot(base_normal, u.sun_direction.xyz));
    let orientation = away * mix(0.55, 1.0, 1.0 - smoothstep(0.0, 2.5, above));
    let albedo = bark + u.fissure.rgb * u.fissure.w * recess
        + (u.crest.rgb * u.crest.w + weathered * u.weathering.w) * crest
        + u.orientation.rgb * u.orientation.w * orientation;
    var own = u.bark_structure.x * (2.0 * identity.x - 1.0);
    own *= peel_outer(peel.fresh); // PEEL
    // Keep secondary plate identity subtle up close so directional stress-field
    // ridges and cross-broken plates lead cleanly without polygonal sticker smudges.
    let ridge_mask = smoothstep(-0.18, 0.14, sample.height);
    let near_plate = smoothstep(0.015, 0.003, max(footprint.x, footprint.y));
    var plate_lip = identity.z;
    plate_lip *= 1.0 - peel.amount; // PEEL
    let plate = vec3f(1.0 + 0.10 * scale * plate_lip)
        + own * mix(0.28, 0.62, ridge_mask) * mix(1.0, 0.45, near_plate) * vec3f(0.32, 0.27, 0.19);
    let foot = 1.0 - smoothstep(0.0, 0.22 + radius, above);
    let weather = bark_weathering(
        above, radius, base_normal, mottle, recess, sample.cavity,
        fork_socket, u.bark.w, cover, in.relief.x, arc, in.surface.x, footprint,
    );
    let damp = weather.damp;
    let grain = 1.0 + sample.detail.z
        + 0.6 * u.bark_colour_detail.y * smoothstep(0.0, 0.02, u.bark_colour_detail.x) * sample.detail.w;
    let bare_colour = saturate(albedo * plate * mottle * grain * weather.stain) * (1.0 - 0.28 * damp);
    let colour = mix(bare_colour, weather.moss_albedo, weather.moss_mask);
    if (weather.moss_mask > 0.001) {
        let tuft_up = normalize(base_normal + vec3f(0.0, 0.48, 0.0));
        sample.normal = normalize(mix(sample.normal, tuft_up, 0.52 * weather.moss_mask));
    }

    let contact = max(foot, fork_socket);
    var visibility = sample.cavity * (1.0 - u.bark_colour_detail.z * contact);
    // A curled rim stands proud of the peeled face. Clamp derivative spikes
    // relative to the pixel world footprint so thin peel lips stay crisp
    // without 1-pixel dotted Voronoi seams.
    let old_lip = 0.018 * u.plate.x * u.peel.w * plate_lip;
    let groove = scale * (-LENTICEL_DEPTH * LENTICEL_THIN * u.lenticel.y * dash.y + old_lip);
    var rough = bark_roughness(sample, u.bark.w, u.bark_detail.z,
        furrow, age, cover, damp);
    rough = mix(rough, 0.95, 0.85 * weather.moss_mask);
    if (peel.amount > 0.0) { // PEEL
        rough = saturate(rough - 0.19 * peel.fresh); // PEEL
        visibility *= 1.0 - peel.shadow; // PEEL
    } // PEEL
    let ridge_mature = bark_relief(radius, u.bark_detail.x)
        * smoothstep(0.015, 0.032, u.bark_detail.x)
        * (1.0 - smoothstep(0.08, 0.35, skin));
    let old_skin=WoodSkin(sample, colour, rough, cover, visibility, groove, hit.shade,
        ridge_mature, hit.uv, bark_blend(circle), abs(frame.ux)+abs(frame.uy), weather.moss_mask);
    if (grown<1.0) {return mix_skin(shoot,old_skin,grown);}
    return old_skin;
}

fn shade_wood(in: Varying) -> vec4<f32> {
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, 1.0); }
    let base_normal = normalize(in.normal);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(base_normal), 1.0);
    }
    let radius = in.radius_height_sky.x;
    let circle = normalize(in.surface.yz);
    let arc = circle * radius;
    let footprint = vec2(length(dpdx(arc)) + length(dpdy(arc)), fwidth(in.surface.x));
    // Evaluate geometry derivatives before any per-fragment shortcut. WGSL
    // derivatives require uniform control flow, including in Chromium.
    let dx = dpdx(in.world);
    let dy = dpdy(in.world);
    let nx = dpdx(base_normal);
    let ny = dpdy(base_normal);
    let lenticels = u.lenticel.z * smoothstep(0.0, 0.001, u.lenticel.y)
        * smoothstep(0.0, 1.0, u.lenticel.x);
    let skin = saturate(lenticels + u.peel.w);
    let flow = smoothstep(0.012, 0.032, u.bark_detail.x)
        * (1.0 - smoothstep(0.08, 0.35, skin));
    let frame = bark_frame_collar(in.world, in.surface, radius, u.bark_detail.x, bark_relief(radius, u.bark_detail.x)*flow);
    let w = in.radius_height_sky.w;
    let parent = parent_frame(in.world, in.parent, w, u.bark_detail.x, bark_relief(in.parent.w/max(w, 0.001), u.bark_detail.x)*flow);
    let relief = cambial_skin(in.surface, radius, parent, w, in.maturity, u.bark_detail.x, base_normal, in.world, max(length(nx),length(ny)), frame); // BURL
    let contact = socket_contact(in.surface.x, parent.surface.x, radius, parent.radius, w);
    var mat = hero_skin(in, frame, footprint, contact);
    if (w > 0.001) {
        var bearer = in;
        bearer.surface = parent.surface;
        bearer.radius_height_sky.x = parent.radius;
        mat = mix_skin(mat, hero_skin(bearer, parent.frame, parent.footprint, contact), w);
    }
    mat = apply_cambium(mat, relief, in.world, frame); // BURL
    // The one tree a renderer holds takes the table's first carving.
    if (carvings.count.x > 0u) {
        let carve = carve_at(0u, in.rest.xyz, radius, max(footprint.x, footprint.y), base_normal, in.world, in.rest.w);
        if (carve.amount > 0.0) { mat = carve_skin(mat, carve, base_normal); }
    }
    let sample = mat.sample;
    let groove = mat.groove;
    let recess = max(-sample.height, 0.0);
    let slope_lim = 0.22 * max(length(dx), length(dy));
    let slope = clamp(vec2f(dpdx(groove), dpdy(groove)), vec2f(-slope_lim), vec2f(slope_lim));
    var n = sample.normal;
    if (SMOOTH_BARK && (u.lenticel.z > 0.0 || u.peel.w > 0.0)) {
        n = relief_normal(n, in.world, dx, dy, slope.x, slope.y);
    }
    var ss = screen_occlusion(in.clip.xy, in.world);
    let carried = mesh_share(radius, bark_furrow(bark_age(radius, max(in.radius_height_sky.y, 0.0)))) * (1.0 - in.relief.z);
    ss = vec2f(bark_probe(ss.x, mat.visibility, carried), bark_probe(ss.y, mat.shade, carried));
    // The sun's map holds the smooth wood; the bark shades itself.
    let map_shadow = sunlight_at(in.world - base_normal * in.relief.y, base_normal, in.clip.xy);
    let shadow = min(map_shadow, ss.y);
    let finish = bark_light(n, in.world, mat.colour, sample,
        mat.rough, u.reflectance.x, shadow, mat.cover,
        mat.ridge, mat.uv, mat.blend, mat.footprint,
        u.inner_bark, u.weathering.w, mat.moss, u.bark_detail.x, arc, in.surface.x);
    n = finish.normal;
    let cosine = max(dot(n, u.sun_direction.xyz), 0.0);
    let occlusion = min(1.0, recess * (2.1 - 1.45 * cosine));
    let sun = u.sun.rgb * cosine * shadow * (1.0 - u.bark_structure.y * occlusion);
    let to_eye = normalize(u.eye.xyz - in.world);
    var crown_occ = 0.0;
    if (u.crown_shade.w > 0.5) {
        crown_occ = 1.0 - volumetric_sky_occlusion(in.radius_height_sky.z, u.bark_colour_detail.w, 1.72, 0.10);
    } else {
        crown_occ = u.bark_colour_detail.w * depth_in_crown(in.world);
    }
    let direct = sun * mat.shade * finish.direct;
    let lit = max(dot(base_normal, u.sun_direction.xyz), 0.0) * map_shadow;
    let amb = wood_ambient_ibl(n, crown_occ, u.leaf_front.rgb, cosine * map_shadow, ibl_diffuse(n))
        + bark_bounce(finish.pigment, n, base_normal, mat.visibility, lit, carried);
    let reflected = ibl_specular(reflect(-to_eye, n), finish.rough);
    let ibl_w = bark_ibl_ggx_weights(dot(n, to_eye), finish.rough, finish.specular);
    let spec_vis = sample.cavity * (1.0 - crown_occ);
    let indirect = (finish.pigment * amb * ibl_w.x + reflected * (ibl_w.y * spec_vis) + finish.velvet * amb) * ss.x;
    return vec4f(tone((direct + indirect + finish.pigment * bloom_light(in.world, n)) * mat.visibility + veil(in.world)), 1.0);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    return shade_wood(in);
}

@fragment
fn fragment_fade(in: Varying) -> @location(0) vec4<f32> {
    let out = shade_wood(in);
    if (u.plate_profile.w > 0.0 && bayer4x4(in.clip.xy) >= u.plate_profile.w) {
        discard;
    }
    return out;
}
