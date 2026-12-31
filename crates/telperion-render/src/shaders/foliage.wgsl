// The crown: the material row's two leaf faces, each leaf turned a little off
// the row's own colour by its seeded offset, darkened by how deep into the mass
// it stands, under the same sun and the same sky as the wood. The placement is
// not fed in per instance: this draw is one level of the element, and its
// instances are the leaves selection put in that level's list, so each one
// looks its own placement - and its own identity - up through the list.

/// The crown's placements, as the core packed them - three words a leaf,
/// decoded by `leaf.wgsl` against the box in the frame block - and every
/// level's list end to end, this draw's level from its start word, which is
/// bound at the level's own offset.
@group(1) @binding(0) var<storage, read> placements: array<u32>;
@group(1) @binding(1) var<storage, read> list: array<u32>;
/// How deep each cell of the crown stands in its own leaf mass, after a
/// header of the grid's corner, its cell's edge and its three counts
/// (mass.rs).
@group(1) @binding(2) var<storage, read> masses: array<f32>;
// Inspection uses padding after the compute-written start word. A single
// leaf has no selection and binds a zero slot, so keep the live eye there.
struct DrawSlot { start: u32, level: f32, eye: vec4f, forward: vec4f }
@group(1) @binding(3) var<uniform> draw_slot: DrawSlot;
@group(1) @binding(4) var<storage, read> foliage_limbs: array<u32>;
@group(1) @binding(5) var<storage, read> sky_vis_buf: array<u32>;
/// The element's vertices as `foliage.rs`'s `coordinates` lays them: the
/// surface coordinate, the sheet, the pivot and the face, thirteen floats a
/// vertex.
@group(1) @binding(6) var<storage, read> sheets: array<f32>;
const LIMBS = 3u;

fn leaf_sky_visibility(id: u32) -> f32 {
    let word_idx = id >> 2u;
    if (word_idx >= arrayLength(&sky_vis_buf)) {
        return 1.0;
    }
    let shift = (id & 3u) * 8u;
    return f32((sky_vis_buf[word_idx] >> shift) & 0xFFu) * (1.0 / 255.0);
}

override single_sample: bool = false;

/// What a vertex hands the fragments of its triangle. A crown at a distance
/// is tens of millions of triangles a pixel wide, and what each of their
/// corners carries is most of what the frame costs, so a unit travels as
/// its placement and one vertex of its own, and its fragments look the rest
/// up (`unit_of`) and find where they stand from the camera (`seen_at`).
struct Varying {
    // Invariant: the depth prepass and the lit pass compute the same position
    // in two pipelines, and the lit pass tests against the prepass's depth.
    // INSPECT @location(4) inspection: vec3f,
    @builtin(position) @invariant clip: vec4<f32>,
    // Read inside the leaf: at the centre of a pixel a thin leaf only touches,
    // it would point past its edge.
    @location(0) @interpolate(perspective, centroid) normal: vec3<f32>,
    // Undisplaced unscaled element-mesh position (metres) for exact physical
    // curl Jacobian slopes across every element size and instance scale.
    @location(1) mesh_pos: vec3<f32>,
    @location(2) coord: vec2<f32>,
    @location(3) @interpolate(flat) unit: vec2<u32>,
    /// Offset from the midrib, `leaf_lateral`.
    @location(5) lateral: f32,
};

/// The values one unit has over all its fragments.
struct Unit {
    seed_shape: vec2f,
    seed_col: vec2f,
    seed_edge: vec2f,
    // The colour its bough shares.
    cohort: vec2f,
    crown_depth: f32,
    // How much larger it is drawn than it grew.
    scale: f32,
    tint: f32,
    // How far up its spray it stands.
    along: f32,
    span: f32,
    // How deep the placement stands in its own mass; none without the row.
    mass: f32,
    // One where the placement is a withered leaf, drawn in the dead colour.
    withered: f32,
    // One on a flower's stalk, two on its cup and three on a prickle, each in
    // its own colour.
    // A triangle takes its first corner's, which stands on its lower ring.
    stalk: f32,
    // Minus one where the leaf is mirrored.
    chirality: f32,
    // How much its margin varies from the drawn outline.
    ragged: f32,
    // W of its sheet, which marks a closed shaft and a coarser level's flat part.
    sheet: f32,
};

/// The values of the unit of placement `id` that `vertex` belongs to.
fn unit_of(id: u32, vertex: u32) -> Unit {
    let row = vertex * 13u;
    let kind = sheets[row];
    let sheet = vec4f(sheets[row + 2u], sheets[row + 3u], sheets[row + 4u], sheets[row + 5u]);
    let pivot = vec4f(sheets[row + 6u], sheets[row + 7u], sheets[row + 8u], sheets[row + 9u]);
    let words = unit_words(id);
    let at = leaf_position(words, u.leaf_box_min.xyz, u.leaf_box_extent.xyz);
    let organ = u.stalk.x > 0.0;
    let is_leaf = leaf_tissue(kind);
    let formed = is_leaf && u.crown_centre.w > 0.5;
    let own = vary(id);
    var cohort = vec2f(0.0);
    if (formed) {
        let has_limb = arrayLength(&foliage_limbs) > 1u;
        // A leaf keeps its limb's colour while a contact bends its branch.
        let at_rest = ride_of(foliage_limbs[min(id, arrayLength(&foliage_limbs) - 1u)]).y;
        let var_span = abs(u.leaf_variation.y - u.leaf_variation.x) + abs(u.leaf_variation.w - u.leaf_variation.z);
        cohort = leaf_cohort_shift(select(0u, at_rest, has_limb), has_limb, at, var_span, u.lichen_detail.w);
    }
    var mass = 0.0;
    let thorn = thorn_up(kind) >= 0.0;
    if (u.crown_shade.y > 0.0 && !thorn) {
        mass = mass_depth(at);
    }
    return Unit(
        select(own, blade_seed(sheet, pivot, vary_ch(leaf_key(words), 0u), 0u), is_leaf),
        select(own, blade_seed(sheet, pivot, vary_ch(leaf_key(words), 3u), 3u), is_leaf),
        select(own, blade_seed(sheet, pivot, vary_ch(leaf_key(words), 4u), 4u), is_leaf),
        cohort, placement_depth(id, at), placement_scale(words, at), placement_tint(id, words),
        pivot.w, length(sheet.xyz), mass, select(0.0, 1.0, leaf_withered(words) && !organ),
        select(select(0.0, select(1.0, 2.0, sheets[row + 1u] >= 9.0 * f32(STALK_SIDES)), kind < -0.5), 3.0, thorn),
        placement_chirality(words, is_leaf),
        select(0.0, u.lichen_detail.z, formed && sheet.w < 1024.0), sheet.w);
}

/// Whether a surface of this coordinate is a leaf's, which varies in form:
/// not clay's, a flower's, its stalk's or a fruit's.
fn leaf_tissue(kind: f32) -> bool {
    if (kind == 2.0) { return false; } // FRUIT
    return !is_clay() && u.stalk.x <= 0.0 && u.crown_shade.z <= 0.0 && kind >= -0.5;
}

/// Where selection measures a placement from.
fn lod_eye() -> vec4f {
    // INSPECT if (draw_slot.eye.w > 0.0) { return draw_slot.eye; }
    return u.eye;
}

fn lod_forward() -> vec3f {
    // INSPECT if (draw_slot.eye.w > 0.0) { return draw_slot.forward.xyz; }
    return u.ray_forward.xyz;
}

/// The share of the placements as large as this one, `reach` about `centre`,
/// that are drawn.
fn placement_kept(centre: vec3f, reach: f32) -> f32 {
    let depth = max(dot(centre - lod_eye().xyz, lod_forward()), 1e-4);
    return leaf_kept(2.0 * reach * lod_eye().w / depth);
}

/// How much larger a leaf is drawn than it grew, by its size on screen from
/// the frame's pixels a metre (eye.w) and the element's characteristic
/// thinning radius (leaf_box_min.w).
fn placement_scale(words: vec3<u32>, at: vec3f) -> f32 {
    if (u.stalk.x > 0.0) { return 1.0; }
    let kept = placement_kept(at, u.leaf_box_min.w * leaf_scale(words));
    return leaf_emerge_ratio_scale(clamp(u.leaf_box_extent.w, 1e-4, 1.0), kept,
        leaf_draw_rank(words), u.plate_profile.y, u.shadow_filter.w);
}

fn placement_tint(id: u32, words: vec3<u32>) -> f32 {
    let phase = u.phenology;
    if (u.crown_shade.z > 0.0 || (phase.x <= 0.0 && phase.y <= 0.0) || leaf_withered(words)) {
        return 0.0;
    }
    return leaf_tint(phase, leaf_sky_visibility(id), leaf_rotation(words.x)[0].x);
}

fn placement_depth(id: u32, at: vec3f) -> f32 {
    if (u.crown_shade.w > 0.5) {
        var sky = leaf_sky_visibility(id);
        sky = unpack4x8unorm(sky_vis_buf[id * 2u + 1u]).x; // FRUIT
        return 1.0 - sky;
    }
    return depth_in_crown(at);
}

fn placement_chirality(words: vec3<u32>, is_leaf: bool) -> f32 {
    return select(1.0, leaf_chirality(vary_ch(leaf_key(words), 5u).x, u.lichen_detail.z), is_leaf && u.crown_centre.w > 0.5);
}

/// The half width a flower's stalk of half width `thick` is drawn at from
/// `at`, along `axis`: the least a twig as thin gets (`ribbon.wgsl`), so
/// neither breaks into beads while it still covers a share of its pixel.
fn stalk_stroke(at: vec3f, axis: vec3f, thick: f32, eye: vec4f, forward: vec3f) -> f32 {
    let view = at - eye.xyz;
    let pixels = eye.w / max(dot(view, forward), 1e-4);
    let side = stalk_or(cross(axis, view), axis);
    return ribbon_width(thick, pixels, side, forward, 1.0, ribbon_weight(thick, pixels, true));
}

/// The depth in its own mass of the cell a placement stands in. A grid of no
/// cells, as the leaf view binds, reads none.
fn mass_depth(at: vec3<f32>) -> f32 {
    let n = vec3<i32>(i32(masses[4]), i32(masses[5]), i32(masses[6]));
    if (n.x <= 0) {
        return 0.0;
    }
    let corner = vec3<f32>(masses[0], masses[1], masses[2]);
    let cell = vec3<i32>(floor((at - corner) / masses[3]));
    let c = clamp(cell, vec3<i32>(0), n - vec3<i32>(1));
    return masses[8 + c.x + n.x * (c.y + n.y * c.z)];
}

fn foliage_moving() -> bool {
    return wind_domain.z > 0.0 || u.wind.z > 0.0 || u.contact.x > 0.0;
}

fn foliage_pose(id: u32, seat: vec3f) -> LimbTransform {
    let f_idx = min(id, arrayLength(&foliage_limbs) - 1u);
    let l_idx = limb_of(foliage_limbs[f_idx]);
    if (u.contact.w > 0.0) {
        return forest_wind(seat, u.wind_frame, u.motion_trunk.x, u.motion_gust.yzw,
            vec3f(u.contact.zw, u.plate_profile.z), l_idx, DETAIL_OWNER, true);
    }
    return studio_wind(blend_far_wind(seat, eval_bearer(seat, limbs[l_idx]),
        u.motion_gust.yzw, u.plate_profile.z), u.motion_trunk.x);
}

/// The sky a flower sees, how large its cone's scales are, how far they stand
/// open, and one where it has any.
fn cone_state(id: u32) -> vec4f { return unpack4x8unorm(sky_vis_buf[id * 2u + 1u]); } // CONE
struct FruitSun { projection: mat4x4f, at_rest: f32 } // FRUIT
@group(2) @binding(0) var<uniform> fruit_sun: FruitSun; // FRUIT
@vertex // FRUIT
fn fruit_shadow(@builtin(instance_index) id: u32, @location(0) position: vec3f) -> @builtin(position) vec4f { // FRUIT
    let words = unit_words(id); // FRUIT
    let size = unpack4x8unorm(sky_vis_buf[id * 2u]).y; // FRUIT
    if (size == 0.0 || leaf_withered(words)) { return vec4f(2,2,2,1); } // FRUIT
    let placement = leaf_transform(words, u.leaf_box_min.xyz, u.leaf_box_extent.xyz); // FRUIT
    var world = (placement * vec4f(position * size, 1)).xyz; // FRUIT
    if (fruit_sun.at_rest == 0.0 && foliage_moving()) { // FRUIT
        let seat = unit_seat(unit_rachis(id), u.leaf_box_min.xyz, u.leaf_box_extent.xyz); // FRUIT
        let pose = foliage_pose(id, seat); // FRUIT
        world = pose.pos + qrot(pose.rot, world - seat); // FRUIT
    } // FRUIT
    return fruit_sun.projection * vec4f(world, 1); // FRUIT
} // FRUIT
@vertex
fn vertex(
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) corner: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) template_uv: vec2<f32>,
    @location(3) sheet: vec4f,
    @location(4) pivot: vec4f,
    @location(5) face: vec3f,
) -> Varying {
    let id = list[draw_slot.start + instance];
    let base = id * LEAF_WORDS;
    let words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
    let placement = leaf_transform(words, u.leaf_box_min.xyz, u.leaf_box_extent.xyz);
    // What selection kept from a thinned share is drawn enlarged by the
    // inverse root of that share, so the share covers what all of it would
    // (fn-246): a leaf by itself (`placement_scale`), an organ's
    // inflorescence as one, about its seat (fn-253).
    let at = placement[3].xyz;
    let organ = u.stalk.x > 0.0;
    var centre = at;
    var kept = 1.0;
    let flower = u.crown_shade.z > 0.0;
    // Flowers of a forest tree grow in as the groups far off shrink away.
    let grown = select(1.0, 1.0 - u.phenology.w, flower);
    if (organ) {
        // The seat is a walk along the run to its rachis, for every corner
        // of every floret, and nothing asks for it while the whole
        // inflorescence is drawn at rest: it stands no farther than this.
        let reach = u.stalk.x + u.stalk.w + u.leaf_box_min.w;
        kept = placement_kept(at + lod_forward() * (u.stalk.x + u.stalk.w), reach);
        if (kept < 1.0 || grown < 1.0 || foliage_moving()) {
            centre = unit_seat(unit_rachis(id), u.leaf_box_min.xyz, u.leaf_box_extent.xyz);
            kept = placement_kept(centre, reach);
        }
        kept = sqrt(max(kept, 1e-4));
    }
    let leaf_draw_scale = placement_scale(words, at) * select(grown, 1.0, organ);
    let offsets = vary(id);
    let tint = placement_tint(id, words);
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let coord = sheet_coord(template_uv, sheet, select(u.lichen_detail.z, 0.0, organ || flower));
    let kind = coord.x;
    let thorn = thorn_up(kind) >= 0.0;
    let stalk = kind < -0.5 && !thorn;
    let skin = template_uv.x == 2.0; // FRUIT
    let is_leaf = leaf_tissue(template_uv.x);
    let frame = leaf_rotation(words.x);
    let sky = 1.0 - placement_depth(id, at);
    let chir = placement_chirality(words, is_leaf);
    let seed_shape = select(offsets, blade_seed(sheet, pivot, vary_ch(leaf_key(words), 0u), 0u), is_leaf);
    var expanded = position;
    var leaf_pos = position;
    var leaf_nrm = normal;
    if (is_leaf && coord.x > 0.0) {
        let delta = leaf_offset(sheet, leaf_nrm, coord.x, seed_shape, u.lichen_detail.z);
        expanded += delta;
        leaf_pos = expanded;
        let curl = leaf_surface_curl(coord, seed_shape, u.leaf_detail.w, u.lichen_detail.z, length(sheet.xyz), fold,
            vec2f(leaf_half_width(sheet, coord.y), 0.0));
        leaf_pos += sheet_face(face, leaf_nrm) * curl.x;
        if (u.crown_centre.w > 0.5 && sheet.w < 1024.0) {
            let spray_up = vec3f(frame[0].y, frame[1].y, frame[2].y);
            let q = leaf_blade_pose(
                sheet,
                blade_seed(sheet, pivot, vary_ch(leaf_key(words), 1u), 1u),
                blade_seed(sheet, pivot, vary_ch(leaf_key(words), 2u), 2u),
                sky,
                u.leaf_detail.w,
                u.lichen_detail.z,
                u.leaf_pose.x,
                u.leaf_pose.y,
                spray_up,
                chir,
            );
            leaf_pos = pivot.xyz + leaf_qrot(q, leaf_pos - pivot.xyz);
            expanded = pivot.xyz + leaf_qrot(q, expanded - pivot.xyz);
            leaf_nrm = leaf_qrot(q, leaf_nrm);
        }
    }
    leaf_pos.x *= chir;
    expanded.x *= chir;
    leaf_nrm.x *= chir;
    let organ_state = unpack4x8unorm(sky_vis_buf[id * 2u]); // FRUIT
    let cone = cone_state(id); // CONE
    let angle = select(0.0, length(face), cone.w > 0.0 && !stalk); // CONE
    if (angle > 0.0) { // CONE
        // A scale's hinge: `pivot` is its foot and `face` turns it shut.
        let turn = 0.5 * angle * (1.0 - cone.z); // CONE
        let q = vec4f(face * (sin(turn) / angle), cos(turn)); // CONE
        leaf_pos = (pivot.xyz + qrot(q, leaf_pos - pivot.xyz)) * cone.y; // CONE
        leaf_nrm = qrot(q, leaf_nrm); // CONE
    } else // CONE
    if (!stalk) { // FRUIT
        leaf_pos *= select(organ_state.x,organ_state.y,skin); // FRUIT
    } // FRUIT
    var world = placement * vec4<f32>(leaf_pos * leaf_draw_scale, 1.0);
    var facing = (placement * vec4<f32>(leaf_nrm, 0.0)).xyz;
    let rachis = u.stalk.x > 0.0 && leaf_withered(words);
    let folded = !thorn && rachis != (kind < -1.5);
    var share = 1.0;
    share = organ_state.w; // FRUIT
    if (stalk) {
        var fruit = 0.0;
        fruit = organ_state.y; // FRUIT
        let s = stalk_vertex(coord, placement[3].xyz, frame, leaf_scale(words), share, fruit, u.leaf_back.w);
        world = vec4<f32>(s.at, 1.0);
        facing = s.normal;
        if (cone.w > 0.0 && kind > -1.5) { // CONE
            let code = u32(max(coord.y, 0.0) + 0.5); // CONE
            let woody = 1.0 - saturate(organ_state.x / max(cone.y, 1e-3)); // CONE
            world += vec4f(cone_stalk(frame, code / STALK_SIDES, code % STALK_SIDES, share) * woody, 0.0); // CONE
        } // CONE
    }
    if (stalk) { // FRUIT
        expanded = world.xyz - placement[3].xyz; // FRUIT
        world.y = max(world.y, 0.0); // FRUIT
    } // FRUIT
    if (organ || (stalk && grown < 1.0)) {
        world = vec4<f32>(centre + (world.xyz - centre) * (grown / kept), 1.0);
    }
    if (stalk && kind > -1.5) {
        let thick = pedicel_radius(share) / select(1.0, kept, organ);
        let stroke = stalk_stroke(world.xyz, frame[1], thick, lod_eye(), lod_forward());
        world += vec4f(facing * ((stroke - thick) * grown), 0.0);
    }
    if (thorn) {
        let pixels = lod_eye().w / max(dot(at - lod_eye().xyz, lod_forward()), 1e-4);
        let size = thorn_length(words) * thorn_shown(words, pixels) * grown;
        let across = vec3f(thorn_across(words), 1.0, 1.0);
        world = vec4f(at + frame * (position * across * size), 1.0);
        facing = frame * normalize(normal / across);
        expanded = position;
    }
    // INSPECT let rest = world.xyz;
    if (foliage_moving()) {
        // Rigidly follow the supporting limb's hierarchical cantilever transform
        // and add base-hinged flutter (pure rotation, zero mesh stretch).
        let seat = select(placement[3].xyz, centre, organ && !thorn);
        let xform = foliage_pose(id, seat);
        if (!organ && !stalk && !thorn
            && !skin // FRUIT
        ) {
            let q_hinge = leaf_hinge_quat(seat, id, u.wind.w, xform.gust, u.motion_branch.z);
            let local_pos = qrot(q_hinge, leaf_pos * leaf_draw_scale);
            let local_nrm = qrot(q_hinge, leaf_nrm);
            world = placement * vec4<f32>(local_pos, 1.0);
            facing = (placement * vec4<f32>(local_nrm, 0.0)).xyz;
        }
        world = vec4<f32>(xform.pos + qrot(xform.rot, world.xyz - seat), 1.0);
        facing = qrot(xform.rot, facing);
    }
    var out: Varying;
    out.clip = u.view_projection * world;
    if (folded) {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    }
    out.normal = facing;
    out.mesh_pos = expanded;
    out.lateral = leaf_lateral(sheet, coord.y);
    // The signed side travels with the leaf in a rotated spray.
    // Shared coarse triangles can cross the midrib without erasing it.
    out.coord = coord;
    if (skin) { // FRUIT
        let y = template_uv.y; // FRUIT
        let ring = position.xz * sqrt(max(0.0,1.0-y*y) / max(dot(position.xz,position.xz),1e-24)); // FRUIT
        out.mesh_pos = vec3f(ring.x, y, ring.y); // FRUIT
        let inward = select(saturate(-dot(normal.xz,ring) / max(length(ring),1e-6)), 1.0, abs(y) == 1.0); // FRUIT
        out.coord = vec2f(2.0 + inward, organ_state.z); // FRUIT
    } // FRUIT
    out.unit = vec2<u32>(id, corner);
    // INSPECT out.inspection = inspect_leaf(0u, u32(draw_slot.level), 0u, distance(rest, world.xyz));
    return out;
}

/// What a leaf's edge draws its samples by: its key, and which of its shoot's
/// leaves it is.
fn leaf_of(in: Varying) -> u32 { return leaf_key(unit_words(in.unit.x)) * 31u + in.unit.y; }

/// Where a pixel's four samples lie, from its middle.
const SAMPLES_AT = array<vec2f, 4>(
    vec2f(-0.125, -0.375), vec2f(0.375, -0.125), vec2f(-0.375, 0.125), vec2f(0.125, 0.375));

/// Which of a pixel's four samples the leaf is drawn at. On its edge each asks
/// for its own place on it: one share for the whole pixel says how much of it
/// the leaf covers and not where, and a leaf 10 to 25 pixels wide would lose its
/// points. A leaf of three pixels or fewer has none to lose.
fn cut_samples(in: Varying, alpha: f32) -> u32 {
    let unit = unit_of(in.unit.x, in.unit.y);
    let coord = leaf_sdf_warp_coord(in.coord, unit.seed_edge, unit.ragged);
    let across = array<vec2f, 2>(dpdx(coord), dpdy(coord));
    let width = 0.5 * (abs(across[0]) + abs(across[1]));
    // A pixel's share of the leaf's length and breadth, a third at three pixels.
    let pixel = fwidth(in.coord) * vec2f(1.0, 0.5);
    if (alpha < 0.02 || alpha > 0.98 || max(pixel.x, pixel.y) > 0.333) {
        return leaf_samples(alpha, leaf_of(in));
    }
    let own = leaf_of(in) * 2654435769u;
    let rest = f32((own >> 14u) & 0xFFFFu) / 65536.0;
    let half = vec2f(0.5, 0.25);
    var held = 0u;
    for (var k = 0u; k < 4u; k++) {
        let to = SAMPLES_AT[k];
        let at = coord + to.x * across[0] + to.y * across[1];
        let raw = textureSampleGrad(leaf_atlas_b, leaf_clamp, vec2f(at.x, 0.5 + 0.5 * at.y),
            i32(u.atlas_layers.y), across[0] * half, across[1] * half).z;
        let field = leaf_edge_cut(at, raw, unit.seed_edge, unit.ragged, u.phenology.x);
        let share = leaf_alpha_eval(field, 0.0, at, vec2f(0.0), false);
        let bar = 0.25 * (f32((k + (own >> 30u)) & 3u) + rest);
        held |= select(0u, 1u << k, share > bar);
    }
    return held;
}

/// What the pixel is given: a lone sample takes the whole of what is left
/// after the cut.
fn leaf_pixel(in: Varying, colour: vec4f) -> LeafPixel {
    return LeafPixel(colour, select(cut_samples(in, colour.a), 1u, single_sample));
}

@fragment
fn depth_only(in: Varying) -> LeafPixel { return depth_coverage(in); }

fn depth_coverage(in: Varying) -> LeafPixel {
    let unit = unit_of(in.unit.x, in.unit.y);
    let wcoord = leaf_sdf_warp_coord(in.coord, unit.seed_edge, unit.ragged);
    let uv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let raw_field = textureSample(leaf_atlas_b, leaf_clamp, uv, i32(u.atlas_layers.y)).z;
    let field = leaf_edge_cut(wcoord, raw_field, unit.seed_edge, unit.ragged, u.phenology.x);
    let alpha = leaf_alpha(field, wcoord, u.crown_shade.z > 0.0);
    if (single_sample && !leaf_takes(alpha, leaf_of(in))) { discard; }
    return leaf_pixel(in, vec4f(0,0,0,alpha));
}

@fragment
fn depth_fade(in: Varying) -> LeafPixel {
    let clip = in.clip;
    let out = depth_coverage(in);
    if (u.plate_profile.w > 0.0 && bayer4x4(clip.xy) >= u.plate_profile.w) {
        discard;
    }
    return out;
}

/// The share of the sky that reaches a leaf through the crown standing over it:
/// true 3D volumetric Beer-Lambert sky visibility when active (`u.crown_shade.w > 0.5`),
/// falling back to the analytic ellipsoid chord for synthetic test shells.
fn crown_sky(world: vec3<f32>, depth: f32) -> f32 {
    if (u.crown_shade.x <= 0.0 || u.crown_centre.w < 0.5) {
        return 1.0;
    }
    if (u.crown_shade.w > 0.5) {
        return crown_sky_occlusion(1.0 - depth, u.crown_shade.x);
    }
    let chord = crown_chord(world, vec3<f32>(0.0, 1.0, 0.0), u.crown_centre.xyz, u.crown_radii.xyz);
    return through_crown(chord, u.crown_shade.x);
}

fn shade_foliage(in: Varying, front_raw: bool) -> vec4<f32> {
    let unit = unit_of(in.unit.x, in.unit.y);
    let world = seen_at(in.clip);
    let toward = front_raw != (unit.chirality < 0.0);
    let geometric = normalize(select(-in.normal, in.normal, toward));
    let eye = normalize(u.eye.xyz - world);
    let dpdx_w = dpdx(world);
    let dpdy_w = dpdy(world);
    let dpdx_c = dpdx(in.coord);
    let dpdy_c = dpdy(in.coord);
    let flower = u.crown_shade.z > 0.0;
    let front = leaf_front(unit.sheet, toward);

    // A leaf is paler underneath, and the eye is shown whichever face it is
    // looking at; the seeded offset is the leaf's own and applies to both. A
    // withered leaf has aged to one colour on either face.
    var face = leaf_face(u.leaf_front.rgb, u.leaf_back.rgb, u.leaf_dead, front, unit.withered);
    let sun = u.sun_direction.xyz;
    // A transmitting sheet receives sunlight on the sunward side, even
    // when the eye sees the other face. Bias into light, never into itself.
    let sun_dot = dot(geometric, sun);
    let receiver = select(-geometric, geometric, sun_dot >= 0.0) * max(abs(sun_dot), 0.35);
    let pixel = fwidth(in.coord);
    // A floret's eye (fn-217 F1): its petals turn toward the eye's colour
    // from their base up the row's share of their length, and the stamens,
    // which stand at the base, take it whole. None on a leaf.
    let petal = flower && unit.stalk < 0.5 && in.coord.x > 0.0;
    let cone = cone_state(in.unit.x); // CONE
    // How much of a petal is a cone's scale: all of one whose petals fell.
    var wooden = 0.0; // CONE
    // Its corner tells, for the coordinate of a triangle smaller than a pixel
    // runs on past either end.
    if (flower && unit.stalk < 0.5 && cone.w > 0.0) { // CONE
        let row = in.unit.y * 13u + 10u; // CONE
        if (any(vec3f(sheets[row], sheets[row + 1u], sheets[row + 2u]) != vec3f(0.0))) { // CONE
            let grown = unpack4x8unorm(sky_vis_buf[in.unit.x * 2u]); // CONE
            wooden = 1.0 - saturate(grown.x / max(cone.y, 1e-3)); // CONE
            face = scale_colour(face, u.leaf_dead.rgb, 1.0 - wooden, grown.z); // CONE
        } // CONE
    } // CONE
    if (u.bloom_eye.w > 0.0) {
        face = mix(face, u.bloom_eye.rgb, eye_share(in.coord.x, u.bloom_eye.w, select(0.0, 1.0, petal), pixel.x));
    }
    let wcoord = leaf_sdf_warp_coord(in.coord, unit.seed_edge, unit.ragged);
    let uv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let layer = i32(u.atlas_layers.y);
    let dx = dpdx(uv) * unit.scale;
    let dy = dpdy(uv) * unit.scale;
    var shape = textureSampleGrad(leaf_atlas_a, leaf_clamp, uv, layer, dx, dy);
    var surface = textureSample(leaf_atlas_b, leaf_clamp, uv, layer);
    var nap = 0.0;
    if (flower) {
        let radius = saturate(length(vec2f(in.coord.x,0.48*in.coord.y)));
        var thickness = u.leaf_detail.w*mix(1.08,0.52,smoothstep(0.0,1.0,radius));
        var tilt = vec2f(0.0);
        if (petal && !is_clay()) {
            let tissue = petal_surface(in.coord, pixel, unit.seed_shape, in.mesh_pos.xz);
            face *= tissue.tint;
            thickness *= tissue.thickness;
            tilt = tissue.slope;
            nap = tissue.nap;
        }
        shape = vec4f(vec2f(128.0/255.0) + 0.49*tilt, 0.0, thickness/(1.0+thickness));
        surface = vec4f(vec2f(128.0/255.0), 0.0, 0.0);
    }
    let cut_field = leaf_edge_cut(wcoord, surface.z, unit.seed_edge, unit.ragged, u.phenology.x);
    let alpha = leaf_alpha(cut_field, wcoord, flower);
    if (single_sample && !leaf_takes(alpha, leaf_of(in))) { discard; }
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, alpha); }
    if (u.clay.w < 0.0) { return vec4f(vec3f(0.5), alpha); }
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(geometric)
            * select(1.0 - 0.68 * saturate(in.coord.x - 2.0), 1.0, u.leaf_detail.y > 0.5) // FRUIT
            ,alpha);
    }
    let width = max(pixel.x,pixel.y);
    let subpixel = leaf_filter(width, surface.w);
    // The coordinates of a stalk and a fruit do not tell its size.
    let ss = leaf_occlusion(in.clip.xy, world, select(subpixel, 0.0, flower));
    let visible = min(sunlight_at(world, receiver, in.clip.xy), ss.y);
    let incident = u.sun.rgb * visible;
    let nv_geom = saturate(abs(dot(geometric, eye)));
    let atlas_blur = leaf_pleat_blur(subpixel, nv_geom);
    let dpdx_m = dpdx(in.mesh_pos);
    let dpdy_m = dpdy(in.mesh_pos);
    let d_lateral = vec2f(dpdx(in.lateral), dpdy(in.lateral));
    let progress = max(unit.tint, 0.0);
    let young = max(-unit.tint, 0.0);
    let dry = smoothstep(0.42, 0.92, progress);
    var curl_slope = vec2f(0.0);
    if (!flower && unit.stalk < 0.5 && in.coord.x > 0.0) {
        curl_slope = leaf_surface_curl_slopes(
            in.coord,
            unit.seed_shape,
            u.leaf_detail.w,
            u.lichen_detail.z,
            unit.span, young + smoothstep(0.62, 1.0, progress),
            dpdx_m,
            dpdy_m,
            dpdx_c,
            dpdy_c,
            d_lateral,
        ) * (1.0 - 0.5 * subpixel);
    }
    let n = leaf_surface_normal(
        geometric,
        dpdx_w,
        dpdy_w,
        dpdx_c,
        dpdy_c,
        shape.xy,
        curl_slope,
        select(-1.0, 1.0, toward),
        atlas_blur,
    );
    let margin = leaf_margin_seen(leaf_margin(cut_field, u.margin.w), select(u.leaf_colour_detail.w, 0.0, flower), width);
    let fields = leaf_detail_fields(surface);
    let modulation = leaf_modulation(shape.z, fields, u.leaf_colour_detail.y);
    let seed_col = unit.seed_col;
    let seed_flush = leaf_flush_seed(seed_col, unit.seed_edge);
    let age = leaf_age(seed_col.x, u.leaf_variation.zw);
    let chroma_active = select(u.lichen_detail.w, 0.0, flower || unit.stalk > 0.5 || u.crown_centre.w < 0.5);
    var pigment = select(leaf_pigment(front, face, shape.z, age, modulation - 1.0), face, flower);
    pigment = leaf_flush(pigment, in.coord, seed_flush, 1.0 - unit.crown_depth, chroma_active * (1.0 - unit.withered));
    pigment = leaf_season(pigment, u.leaf_dead.rgb, 1.0 - unit.crown_depth, u.phenology.z, progress, young);
    // Light through the tissue meets the same pigments; a flower has no season.
    let transmission = vec4f(leaf_season(u.transmission.rgb, u.leaf_dead.rgb, 1.0 - unit.crown_depth, u.phenology.z, progress, young), u.transmission.w);
    let var_active = smoothstep(0.0, 0.02, abs(u.leaf_variation.y - u.leaf_variation.x) + abs(u.leaf_variation.w - u.leaf_variation.z));
    let living_crown = select(1.0, 0.0, flower) * (1.0 - unit.withered) * var_active;
    if (living_crown > 0.01) {
        let cluster_wave = 0.5 + 0.5 * sin(dot(world, vec3<f32>(0.9, 0.6, -0.75)));
        let stress_roll = fract(seed_col.x * 13.7 + seed_col.y * 7.3 + 0.18 * cluster_wave);
        let stressed = smoothstep(0.945, 0.992, stress_roll) * living_crown;
        if (stressed > 0.001) {
            let bronze = pigment * vec3<f32>(1.26, 1.06, 0.58);
            pigment = mix(pigment, bronze, 0.52 * stressed);
        }
    }
    var tissue_rough = leaf_roughness(u.leaf_colour_detail.z, shape.z, fields.x, surface.w, subpixel);
    if (flower) { tissue_rough += nap * max(0.86 - tissue_rough, 0.0); }
    tissue_rough = mix(tissue_rough, 0.93, dry);
    let surf_var = leaf_surface_variation(
        tissue_rough,
        1.0 - unit.crown_depth,
        seed_flush,
        chroma_active * (1.0 - unit.withered),
    );
    tissue_rough = surf_var.x;
    var coat = leaf_cuticle(front, u.reflectance.y, tissue_rough, u.canopy.w, 0.0, 0.0);
    if (u.volumetric.w > 0.0 && !front && !flower && in.coord.x > 0.0) {
        pigment = leaf_felt(pigment, u.volumetric.w, nv_geom, fields.y, subpixel);
        coat = leaf_cuticle(false, u.reflectance.y, tissue_rough, u.canopy.w, u.volumetric.w, fields.y * (1.0 - subpixel));
    }
    let varied = leaf_blade_color(
        pigment,
        seed_col,
        u.leaf_variation.xy,
        u.leaf_variation.zw,
        unit.along,
        unit.cohort,
        chroma_active,
        unit.withered,
    );
    let recorded = u.crown_shade.w > 0.5 && u.crown_centre.w > 0.5;
    let strength = select(0.0, u.crown_shade.x, recorded);
    let fill = crown_fill(unit.crown_depth, select(strength, 0.0, flower || unit.stalk > 0.5),
        visible, chroma_active * (1.0 - unit.withered));
    let colour = leaf_colour(varied, modulation, margin * u.margin.rgb);
    let shade_colour = leaf_colour(varied * fill.pigment, modulation, margin * u.margin.rgb);
    let outward = crown_outward(world, u.crown_centre.xyz, u.crown_radii.xyz);
    var lit = n;
    if (u.canopy.x > 0.0 && u.crown_centre.w > 0.5) {
        lit = canopy_normal(
            n,
            outward,
            canopy_normal_weight(u.canopy.x, subpixel),
        );
    }
    // At the canopy surface, partial overhead cover admits oblique sky.
    // The full depth of the local mass applies the authored attenuation.
    let own = 1.0 - u.crown_shade.y * unit.mass * unit.mass;
    let overhead = crown_sky(world, unit.crown_depth);
    let opening = crown_opening(1.0 - unit.crown_depth, overhead, fill.shade, dot(outward, sun));
    let shade = leaf_shade(1.0 - unit.crown_depth, overhead * own,
        vec2f(u.bark_colour_detail.w, u.leaf_front.w), strength);
    let exposed = shade.exposed;
    let direct = incident * wrapped(dot(lit,sun), u.canopy.y);
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    let sky_mean = sky * shade.ambient;
    let sun_ground = u.sun.rgb * max(sun.y, 0.0);
    // A petal returns its own colour, not a leaf's green. A flower's stalk,
    // and its fruit, which starts at 2 on the coordinate, are not petals.
    let petal_tissue = flower && unit.stalk < 0.5 && in.coord.x < 1.5;
    let bounce_tint = leaf_bounce(u.leaf_front.rgb, u.canopy.y,
        select(LEAF_TISSUE, u.leaf_front.rgb, petal_tissue));
    let light = leaf_light(sky_mean, u.ground_colour.rgb, bounce_tint, shade.interior, exposed, sun_ground);
    let budget = leaf_sky(shade, overhead, bounce_tint, u.crown_shade.x, recorded && !flower,
        transmission.rgb, fill.neighbours, lit.y, sky_request(lit.y, u.canopy.y, shape.w));
    let access = budget.access;
    let open_ibl = leaf_diffuse(ibl_diffuse(lit), ground_radiance(), lit.y, access);
    let open_light = leaf_open_light(shade, light, open_ibl,
        u.sky_horizon.rgb * access, lit.y, u.canopy.y, shape.w);
    let ambient = leaf_ambient_fill(open_light, sky, budget, ss.x);
    let local = bloom_light(world,lit);
    let shaded = ambient + local;
    let behind = mix(light.above,light.below,0.5 + 0.5*lit.y);
    let transmittance = leaf_optical_transmittance(transmission, shape.w, in.coord.x, flower, unit.withered) * (1.0 - 0.72 * dry) * surf_var.y;
    let through = leaf_scatter(n,eye,sun,incident,behind * opening * fill.through,transmittance,u.canopy.z);

    let rough = coat.y;
    let polish = u.reflectance.w;
    let mirrors = LeafMirrors(u.leaf_reflection, coat.x, u.reflectance.z,
        sqrt(mix(polish*polish,1.0,subpixel)), coat.z);
    let mirror = reflect(-eye,n);
    // Waxy leaf cuticles reflect the real directional physical Sky IBL cubemap,
    // attenuated cleanly at grazing angles on rough surfaces to prevent blue sky striping.
    let env_g = 1.0 - saturate(abs(dot(n, eye)));
    let env_atten = 1.0 - 0.80 * rough * env_g * env_g;
    let environment = ibl_specular(mirror, rough) * (leaf_reflected_share(shade) * ss.x * env_atten);
    var underside = vec3f(0.0);
    if (!front && mirrors.back.w > 0.0) {
        underside = valley_env_radiance(mirror,mirrors.polish)*light.exposed;
    }
    let grazing_geom = 1.0 - nv_geom;
    let refl_filter = clamp(max(subpixel, 0.78 * rough * grazing_geom * grazing_geom), 0.0, 1.0);
    let diffuse = opening * crown_return(sky_mean, own * fill.open, sun_ground * fill.open,
        u.ground_colour.rgb, bounce_tint, exposed, shade_colour, coat.x, budget.share);
    var radiance = leaf_reflected(n,eye,sun,incident,direct,colour,shade_colour,ambient * opening,local,through,
        environment * opening,underside * opening,mirrors,front,margin,rough,refl_filter) + diffuse;
    // A flower's stalk and its cup: their colour under the light the face
    // reads, with nothing passed through or mirrored. The organ's block
    // carries both in the wood's rows (`frame.rs`).
    if (unit.stalk > 0.5) {
        let own = select(u.shoot.rgb, u.bark.rgb, unit.stalk > 1.5);
        radiance = own * (shaded + direct);
        // Young wood still catches diffuse sky between the fruit and its seat. // FRUIT
        let grain = fruit_noise(in.mesh_pos * 510.0, max(length(dpdx_m),length(dpdy_m)) * 510.0); // FRUIT
        let value = max(own.r, max(own.g, own.b)); // FRUIT
        let tint = mix(vec3f(0.14,0.082,0.04), own, max(smoothstep(0.06,0.14,value), u.shoot.w)); // FRUIT
        let wood = tint * (1.0 + 0.65 * grain); // FRUIT
        let bounce = sky_mean * 0.56 + sun_ground * (0.055 * shade.ambient); // FRUIT
        radiance = wood * (max(shaded, bounce) + direct); // FRUIT
    }
    // A prickle: cork, but for its foot, which is the bark it stands on. The
    // bark's own colours stand in rows no flower reads (`frame.rs`).
    if (unit.stalk > 2.5) {
        let limb = thorn_limb(unit_words(in.unit.x));
        let ages = u.mature_radius;
        let age = bark_age_eval(limb, max(world.y, 0.0), ages.x, ages.y, ages.z, ages.w);
        let old = mix(u.fissure.rgb, u.mature.rgb, age);
        let bark = mix(old, u.crest.rgb, bark_youth(limb, u.crest.w));
        radiance = mix(bark, THORN_CORK, smoothstep(0.0, 0.35, thorn_up(in.coord.x))) * (shaded + direct);
    }
    if (flower && unit.stalk < 0.5) {
        let silk = pow(1.0-saturate(abs(dot(n,eye))),3.0);
        radiance += (0.06 + 0.095*nap)*silk*light.above;
        let throat = u.sources[0].haze.z;
        let rim = smoothstep(0.02, 0.96, in.coord.x);
        radiance += u.emission.rgb * (1.0 - throat * (0.36 + 0.64 * rim) * (1.0 - 0.45 * abs(dot(geometric, eye))));
    } else if (!flower && u.sources[0].haze.y > 0.0) {
        // The coating flashes as its mirror direction sweeps across the crown.
        let coating = max(select(u.leaf_reflection.w, 0.0, front), margin * u.reflectance.z);
        let glint = smoothstep(0.15, 0.98, mirror.y);
        radiance += u.sources[0].colour.rgb * (u.sources[0].haze.y * coating * (0.25 + 0.75 * glint));
    }
    let fruit_width = max(length(dpdx_m), length(dpdy_m)); // FRUIT
    if (wooden > 0.0) { // CONE
        // Wood has no petal's sheen and lets no light through.
        let tone = scale_shade(in.coord, pixel.x, cone.z, toward); // CONE
        let grain = fruit_noise(in.mesh_pos * 900.0, fruit_width * 900.0); // CONE
        let bounce = sky_mean * 0.56 + sun_ground * (0.055 * shade.ambient); // CONE
        let wood = face * (1.0 + 0.5 * grain) * tone; // CONE
        radiance = mix(radiance, wood * (max(shaded, bounce) + direct), wooden); // CONE
    } else // CONE
    if (in.coord.x > 1.5) { // FRUIT
        let to_light = 0.65 * sun_dot + 0.35 * geometric.y; // FRUIT
        let p = normalize(in.mesh_pos); // FRUIT
        let glands = fruit_glands(p, fruit_width, unit.seed_shape); // FRUIT
        let rind = fruit_skin(p, fruit_width, unit.seed_shape, to_light, in.coord.y, u.leaf_dead, glands.w); // FRUIT
        let n = fruit_normal(glands.xyz, u.leaf_dead.w, geometric, nv_geom, dpdx_m, dpdy_m, dpdx_w, dpdy_w); // FRUIT
        let cavity = 1.0 - 0.82 * saturate(in.coord.x - 2.0); // FRUIT
        let contact = mix(0.52, 1.0, ss.x); // FRUIT
        let cosine = dot(n, sun); // FRUIT
        let lit_skin = saturate(cosine); // FRUIT
        let wrap = 0.5 * (sqrt(cosine * cosine + 0.04) - abs(cosine)); // FRUIT
        let flesh = vec3f(1.0, 0.52, 0.29) * wrap; // FRUIT
        // A broad normalized Blinn reflection with an effective cuticle F0 of 0.02. // FRUIT
        let h = sun + eye; // FRUIT
        let nh = saturate(dot(n,h) * inverseSqrt(max(dot(h,h), 1e-6))); // FRUIT
        let power = 2.0 / pow(rind.w, 4.0); // FRUIT
        let spec = 0.0025 * (power + 8.0) * pow(nh,power) * lit_skin; // FRUIT
        let sky = ibl_specular(reflect(-eye,n),rind.w) * exposed; // FRUIT
        let bloom = grazing_geom * grazing_geom * (0.012 + 0.026 * rind.w); // FRUIT
        let body = rind.rgb * (shaded + incident * (lit_skin + flesh)); // FRUIT
        radiance = cavity * contact * (body + spec * incident + 0.014 * sky + bloom * shaded); // FRUIT
    } // FRUIT
    return vec4<f32>(tone(radiance + veil(world)), alpha);
}

@fragment
fn fragment(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    return leaf_pixel(in, shade_foliage(in, front));
}

/// A leaf whose cut depth stands already: the depth says which samples it
/// holds, and asking for the cut again would cost a frame 5 % more. Where two
/// leaves are exactly as near, the later one colours the samples of both.
@fragment
fn fragment_seen(in: Varying, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    return shade_foliage(in, front);
}

@fragment
fn fragment_fade(in: Varying, @builtin(front_facing) front: bool) -> @location(0) vec4f {
    let out = shade_foliage(in, front);
    if (u.plate_profile.w > 0.0 && bayer4x4(in.clip.xy) >= u.plate_profile.w) {
        discard;
    }
    return out;
}

// A drop keeps its floret and fall phase as the light waxes and wanes.
// Fractional last instances fade in. Rachises never shed a drop.
struct Drop {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) weight: f32,
};

@vertex
fn dew_vertex(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Drop {
    let uv = array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(-1,1),
                            vec2f(-1,1),vec2f(1,-1),vec2f(1,1))[v];
    let random = vary(i);
    let count = u32(u.emission.w);
    let words = unit_words(min(u32(random.x * f32(count)),count-1u));
    let seat = leaf_position(words,u.leaf_box_min.xyz,u.leaf_box_extent.xyz);
    if ((words.z & LEAF_WITHERED) != 0u || is_thorn(words) || seat.y <= 0.0) {
        return Drop(vec4f(0,0,-1,1),uv,0.0);
    }
    let phase = fract(random.y + u.dew.x * u.dew.y / seat.y);
    let centre = vec3f(seat.x,seat.y * (1.0-phase),seat.z);
    let px = max(dot(centre-u.eye.xyz,u.ray_forward.xyz),0.0) / u.eye.w;
    let radius = u.dew.z * (0.45 + 0.95 * vary(i+31u).x);
    let size = max(radius,0.85*px);
    let world = centre + size * (uv.x * normalize(u.ray_right.xyz)
                               + uv.y * vec3f(0,2.6,0));
    let fade = smoothstep(0.0,0.03,min(phase,1.0-phase));
    let weight = saturate(u.dew.w-f32(i)) * fade * radius*radius/(size*size);
    return Drop(u.view_projection * vec4f(world,1),uv,weight);
}

@fragment
fn dew_fragment(d: Drop) -> @location(0) vec4f {
    let r2 = dot(d.uv,d.uv);
    let glow = exp(-8.0*r2) + 0.13*exp(-3.0*r2);
    return vec4f(u.emission.rgb * (d.weight * glow),0.0);
}
