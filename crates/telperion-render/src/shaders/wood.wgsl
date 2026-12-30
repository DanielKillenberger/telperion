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
    @location(12) strip: vec2f,
    @location(6) parent: vec4f,
    @location(2) surface: vec3<f32>,
    @location(3) radius_height_sky: vec4<f32>,
    // The rest position in the tree's frame, where a trunk carving is read.
    @location(8) rest: vec4f,
    // The valley depth or signed ribbon excess, how far the bark's relief has moved the mesh
    // in metres, and how much of it the mesh leaves to the ray.
    @location(10) relief: vec3f, // WHOLE
    // And what a face's own form leaves it of the sky. // CUT
    @location(10) relief: vec4f, // CUT
    @location(4) face: f32, // CUT
    @location(5) @interpolate(flat) row: u32, // CUT
    @location(9) @interpolate(flat) swung: vec4f, // CUT
};

const LIMBS = 1u;

// The mesh's relief at a chart (along, angle, radius) of the wood.
fn mesh_lift(chart: vec3f, height: f32, spacing: f32, skirt: f32) -> f32 {
    let ridge = u.bark_detail.x;
    let flow = bark_relief(chart.z, ridge) * bark_flow(ridge, u.moss.w) * papery_gate();
    let furrow = bark_furrow(bark_age(chart.z, max(height, 0.0)));
    let share = mesh_share(chart.z, furrow);
    return bark_mesh_lift(chart, ridge, u.plate.y, share * relief_metres(chart.z, furrow, share), flow,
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
    let charts = bark_placed(bark_charts(raw_coord, raw_radius, u.shoot.w), u.moss.yz); // WHOLE
    let charts = bark_placed(bark_charts(cut_coord(raw_coord), raw_radius, u.shoot.w), u.moss.yz); // CUT
    let coord = charts.child.xy;
    let radius = charts.child.z;
    var out: Varying;
    var pos = position;
    var nrm = normal;
    var swung = vec4f(0.0, 0.0, 0.0, 1.0); // CUT
    let limb_id = limb & 0x00FFFFFFu;
    let wood_sky = f32((limb >> 24u) & 0xFFu) * (1.0 / 255.0);
    if (wind_domain.z > 0.0 || u.wind.z > 0.0 || u.contact.x > 0.0) {
        let idx = limb_of(limb_id);
        let xform = studio_wind(blend_far_wind(position, eval_limb(position, limbs[idx]), u.motion_gust.yzw, u.plate_profile.z), u.motion_trunk.x);
        pos = xform.pos;
        nrm = qrot(xform.rot, normal);
        swung = xform.rot; // CUT
    }
    nrm = normalize(nrm);
    out.swung = swung; // CUT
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
        let carried = 1.0 - unpack_low(normal.y); // WHOLE
        let carried = 1.0 - select(unpack_low(normal.y), 0.0, raw_coord.y >= CUT_MIDDLE); // CUT
        lift *= carried;
        held = 1.0 - carried * bark_mesh_follow(spacing, u.bark_detail.x);
        pos += nrm * lift;
    }
    let middle = raw_coord.y >= CUT_MIDDLE; // CUT
    if (middle) { pos -= nrm * lift; lift = 0.0; } // CUT
    let slot = select(CARVING_NONE, 0u, carvings.count.x > 0u);
    var offset = 0.0;
    if (slot != CARVING_NONE && !is_clay()) {
        offset = carved_offset(slot, position, radius);
        pos += nrm * offset;
    }
    out.clip = u.view_projection * vec4<f32>(pos, 1.0);
    let lane = section_lane(normal.yz);
    // The larger radius of old bark on dead wood cannot resolve a shoot.
    out.strip = vec2f(section_across(lane), wood_radius(raw_radius));
    out.normal = nrm;
    out.world = pos;
    out.radius_height_sky = vec4<f32>(radius, position.y, wood_sky, charts.share);
    out.maturity = f32((bitcast<u32>(normal.x)) & 127u) / 127.0; // BURL
    out.parent = parent_varying(charts);
    out.surface = vec3<f32>(coord.x, cos(coord.y), sin(coord.y));
    if (middle) { mark_cut(&out, raw_coord); } // CUT
    // Bark is none of the wood's years, nor is its height at the rim: it lies // CUT
    // as far behind as its limb is old, or a knot's would show through. // CUT
    var years = -cut_rim(raw_coord.y) * (1.0 + lift / max(radius, 1e-4)); // CUT
    if (middle && out.row > 0u) { years = out.face * cut_years(out.row); } // CUT
    if (years != 0.0) { out.clip.z = cut_first(years, pos, out.clip); } // CUT
    out.rest = vec4f(position, offset);
    out.relief = section_relief(normal.z, lift, held, lane); // WHOLE
    out.relief = vec4f(select(section_relief(normal.z, lift, held, lane), vec3f(unpack_low(normal.z), lift, held), middle), select(1.0, unpack_low(normal.y), middle)); // CUT
    return out;
}

// The depth prepass: the wood's depth alone, so the bark below runs once a
// pixel rather than once for every surface the pixel's ray crosses.
@fragment
fn depth_only(in: Varying) {
    if (uncovered_strip(in.clip.xy, in.relief.x)) { discard; }
}

@fragment
fn depth_fade(in: Varying) {
    let clip = in.clip;
    if (uncovered_strip(clip.xy, in.relief.x)) { discard; }
    if (u.plate_profile.w > 0.0 && fade_threshold(clip.xy) >= u.plate_profile.w) {
        discard;
    }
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
    let sx = dpdx(in.rest.xyz); // CUT
    let sy = dpdy(in.rest.xyz); // CUT
    let nx = dpdx(base_normal);
    let ny = dpdy(base_normal);
    // A shoot under a pixel is lit as the whole of its round, not at one point.
    let to_eye = normalize(u.eye.xyz - in.world);
    let course = round_course(dx, dy, in.surface.yz, dpdx(in.surface.yz), dpdy(in.surface.yz));
    let opacity = select(wood_alpha(in.relief.x, in.strip.x), 1.0, u.sky.w < 0.0);
    let whole = round_mean(course, to_eye, u.sun_direction.xyz);
    let resolved = round_resolved(in.strip.y * in.clip.w * u.eye.w); // WHOLE
    // A face has a side of its own however thin its limb. // CUT
    let resolved = select(round_resolved(in.strip.y * in.clip.w * u.eye.w), 1.0, in.face > 0.0); // CUT
    let lenticels = u.lenticel.z * smoothstep(0.0, 0.001, u.lenticel.y)
        * smoothstep(0.0, 1.0, u.lenticel.x);
    let skin = saturate(lenticels + u.peel.w);
    let flow = bark_flow(u.bark_detail.x, u.moss.w)
        * (1.0 - smoothstep(0.08, 0.35, skin));
    let frame = bark_frame_collar(in.world, in.surface, radius, u.bark_detail.x, u.plate.y,
        bark_relief(radius, u.bark_detail.x)*flow);
    let w = in.radius_height_sky.w;
    let parent = parent_frame(in.world, in.parent, w, u.bark_detail.x, u.plate.y,
        bark_relief(in.parent.w/max(w, 0.001), u.bark_detail.x)*flow);
    let relief = cambial_skin(in.surface, radius, parent, w, in.maturity, u.bark_detail.x, base_normal, in.world, max(length(nx),length(ny)), frame); // BURL
    let contact = socket_contact(in.surface.x, parent.surface.x, radius, parent.radius, w);
    LIMB_AND_BEARER;
    mat = apply_cambium(mat, relief, in.world, frame); // BURL
    // The one tree a renderer holds takes the table's first carving.
    if (carvings.count.x > 0u) {
        let carve = carve_at(0u, in.rest.xyz, radius, max(footprint.x, footprint.y), base_normal, in.world, in.rest.w);
        if (carve.amount > 0.0) { mat = carve_skin(mat, carve, base_normal); }
    }
    let sample = mat.sample; // WHOLE
    var sample = mat.sample; // CUT
    let groove = mat.groove;
    let recess = max(-sample.height, 0.0); // WHOLE
    var recess = max(-sample.height, 0.0); // CUT
    let slope = bark_groove_slope(groove, dx, dy);
    var n = sample.normal;
    if (SMOOTH_BARK && (u.lenticel.z > 0.0 || u.peel.w > 0.0)) {
        n = relief_normal(n, in.world, dx, dy, slope.x, slope.y);
    }
    var ss = screen_occlusion(in.clip.xy, in.world);
    // The sun's map holds the smooth wood; the bark shades itself.
    let map_shadow = sunlight_at(in.world - base_normal * in.relief.y, mix(whole.xyz, base_normal, resolved), in.clip.xy); // WHOLE
    let sawn = in.face > 0.0 && in.row > 0u; // CUT
    var facing = mix(whole.xyz, base_normal, resolved); // CUT
    var cut: CutLook; // CUT
    if (sawn) { // CUT
        let still = qrot(vec4f(-in.swung.xyz, in.swung.w), base_normal); // CUT
        cut = cut_surface(in.row, in.rest.xyz, sx, sy, 1.0 - in.face, still, saturate(in.relief.x)); // CUT
        facing = qrot(in.swung, cut.normal); // CUT
    } // CUT
    // The sun sees a face in rings of its own number: room for the difference. // CUT
    let room = 0.003 + 1.5 * max(length(dx), length(dy)); // CUT
    let map_shadow = sunlight_at(in.world - base_normal * select(in.relief.y, -min(room, 0.05), sawn), facing, in.clip.xy); // CUT
    var crown_occ = 0.0;
    if (u.crown_shade.w > 0.5) {
        crown_occ = wood_occlusion(in.radius_height_sky.z, u.bark_colour_detail.w);
    } else {
        crown_occ = u.bark_colour_detail.w * depth_in_crown(in.world);
    }
    var mean = vec3f(0.0);
    if (resolved < 1.0) {
        let old = mix(u.bark.rgb, u.mature.rgb, bark_age(radius, max(in.radius_height_sky.y, 0.0)));
        let pigment = mix(old, u.shoot.rgb, bark_youth(radius, u.shoot.w));
        mean = wood_thin(whole, pigment, crown_occ, u.leaf_front.rgb, min(map_shadow, ss.y), ss.x, ibl_diffuse(whole.xyz))
            + pigment * bloom_light(in.world, whole.xyz);
        if (resolved <= 0.0) { return vec4f(tone(mean + veil(in.world)), opacity); }
    }
    let carried = mesh_share(radius, bark_furrow(bark_age(radius, max(in.radius_height_sky.y, 0.0)))) * (1.0 - in.relief.z); // WHOLE
    var carried = mesh_share(radius, bark_furrow(bark_age(radius, max(in.radius_height_sky.y, 0.0)))) * (1.0 - in.relief.z); // CUT
    ss = vec2f(bark_probe(ss.x, mat.visibility, carried), bark_probe(ss.y, mat.shade, carried));
    let shadow = min(map_shadow, ss.y); // WHOLE
    var shadow = min(map_shadow, ss.y); // CUT
    let finish = bark_light(n, in.world, mat.colour, sample, // WHOLE
    var finish = bark_light(n, in.world, mat.colour, sample, // CUT
        mat.rough, u.reflectance.x, shadow, mat.cover,
        mat.ridge, mat.uv, mat.blend, mat.footprint,
        u.inner_bark, u.weathering.w, mat.moss,
        bark_tile_size(u.bark_detail.x, u.plate.y), arc, in.surface.x);
    n = finish.normal;
    // A face is flat whatever the bark round it does, and nothing stands // CUT
    // before it: the screen's own occlusion would read its rim's pleats. // CUT
    if (sawn) { // CUT
        // Cut through, the outer bark is dark cork: what weathers and grows // CUT
        // on it is seen from outside alone. // CUT
        let outside = finish.pigment * step(1.0 - CUT_STRIP, 1.0 - in.face); // CUT
        let wood = cut_wood(in.row, cut, sx, sy, in.relief.y, outside); // CUT
        finish = BarkLight(wood, wood, CUT_ROUGH, 0.04, vec3f(0.0), facing); // CUT
        n = facing; // CUT
        shadow = map_shadow; // CUT
        ss = vec2f(in.relief.w); // CUT
        recess = 0.0; // CUT
        carried = 0.0; // CUT
        sample.cavity = 1.0; // CUT
        mat.shade = 1.0; // CUT
        mat.visibility = 1.0; // CUT
    } // CUT
    let cosine = max(dot(n, u.sun_direction.xyz), 0.0);
    let occlusion = bark_recess_loss(recess, cosine);
    let sun = u.sun.rgb * cosine * shadow * (1.0 - u.bark_structure.y * occlusion);
    let direct = sun * mat.shade * finish.direct;
    let lit = max(dot(base_normal, u.sun_direction.xyz), 0.0) * map_shadow;
    let amb = wood_ambient_ibl(n, crown_occ, u.leaf_front.rgb, cosine * map_shadow, ibl_diffuse(n))
        + bark_bounce(finish.pigment, n, base_normal, mat.visibility, lit, carried);
    let reflected = ibl_specular(reflect(-to_eye, n), finish.rough);
    let ibl_w = bark_ibl_ggx_weights(dot(n, to_eye), finish.rough, finish.specular);
    let spec_vis = sample.cavity * (1.0 - crown_occ);
    let indirect = (finish.pigment * amb * ibl_w.x + reflected * (ibl_w.y * spec_vis) + finish.velvet * amb) * ss.x;
    let radiance = (direct + indirect + finish.pigment * bloom_light(in.world, n)) * mat.visibility;
    return vec4f(tone(mix(mean, radiance, resolved) + veil(in.world)), opacity);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    return shade_wood(in);
}

@fragment
fn fragment_fade(in: Varying) -> @location(0) vec4<f32> {
    let out = shade_wood(in);
    if (u.plate_profile.w > 0.0 && fade_threshold(in.clip.xy) >= u.plate_profile.w) {
        discard;
    }
    return out;
}
