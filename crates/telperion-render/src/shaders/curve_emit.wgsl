// One ring's vertices and indices from its record (fn-208, host decision
// 18): four lanes a ring, so a close view pays a ring's work, not the longest
// cluster's walk. Concatenated after curve.wgsl and curve_walk.wgsl.

fn put_pair(at: u32, value: vec2f) {
    if (at < (cfg.vertex_slice / 2u)) {
        vertices0[at] = value;
    } else {
        vertices1[at - (cfg.vertex_slice / 2u)] = value;
    }
}

fn put_index(at: u32, value: u32) {
    if (at < cfg.index_slice) {
        indices0[at] = value;
    } else {
        indices1[at - cfg.index_slice] = value;
    }
}

// Surface clearance (fn-301): a vertex of wood other than a trunk's that
// would stand below the ground is set onto it, its normal as it was.
var<private> clear: bool;
var<private> ring_maturity: f32; // BURL
var<private> ring_valley: f32;
var<private> ring_hold: f32; // the relief left to the ray
var<private> ring_run: u32;

fn put(at: u32, position: vec3<f32>, normal: vec3<f32>, along: f32, angle: f32, radius: f32) {
    let b = at * (VERTEX_FLOATS / 2u);
    let y = select(position.y, 0.0, clear && position.y < 0.0);
    var nx = normal.x;
    nx = pack_maturity(normal.x, ring_maturity); // BURL
    let ny = pack_low(normal.y, ring_hold);
    let nz = pack_low(normal.z, ring_valley);
    put_pair(b, vec2f(position.x, y));
    put_pair(b + 1u, vec2f(position.z, nx));
    put_pair(b + 2u, vec2f(ny, nz));
    put_pair(b + 3u, vec2f(along, angle));
    put_pair(b + 4u, vec2f(radius, bitcast<f32>(ring_run)));
}

fn section_ring(s: u32, k: u32, samples: u32) -> vec3<f32> {
    let r = s * SECTION_FLOATS + 17u + 3u * (k + 3u - clamp(samples, 2u, 3u));
    return vec3(sections[r], sections[r + 1u], sections[r + 2u]); // reach, rise, scale
}

fn section_vec(s: u32, at: u32) -> vec3<f32> {
    let b = s * SECTION_FLOATS + at;
    return vec3(sections[b], sections[b + 1u], sections[b + 2u]);
}

// A shaped run's ring point, and its normal out from the ring's centre.
fn cell_vertex(s: u32, k: u32, samples: u32, angle: f32) -> array<vec3<f32>, 2> {
    let ring = section_ring(s, k, samples);
    let origin = section_vec(s, 0u);
    let axis = section_vec(s, 3u);
    let radial = section_vec(s, 6u);
    let across = section_vec(s, 9u);
    let b = s * SECTION_FLOATS;
    let corners = vec4(sections[b + 12u], sections[b + 13u], sections[b + 14u], sections[b + 15u]);
    let flatness = sections[b + 16u];
    let c = cos(angle);
    let sn = sin(angle);
    let diamond = 1.0 / (abs(c) + abs(sn));
    let blend = 1.0 + flatness * (diamond - 1.0);
    let u = c * blend * ring.z;
    let v = sn * blend * ring.z;
    let turn = corners.x * u + corners.z * v;
    let up = corners.y * u + corners.w * v;
    let p = origin + axis * (ring.y + up) + (radial * cos(turn) + across * sin(turn)) * ring.x;
    let centre = origin + axis * ring.y + radial * ring.x;
    return array(p, normalize(p - centre));
}

fn eval_cfg_buttress(y: f32, radial: vec3<f32>, around: vec3<f32>) -> vec3<f32> {
    if (cfg.collar_count == 0u) { return vec3<f32>(0.0); }
    let h_len = length(radial.xz);
    if (h_len <= 1e-6) { return vec3<f32>(0.0); }
    let inv_h = 1.0 / h_len;
    let hx = radial.x * inv_h;
    let hz = radial.z * inv_h;
    let ha = hx * around.x + hz * around.z;
    var acc = vec3<f32>(0.0);
    let n = min(cfg.collar_count, 16u);
    for (var k = 0u; k < n; k++) {
        acc = buttress_accum(acc, cfg.collars[k], cfg.collar_rise[k].x, y, hx, hz, ha, inv_h, around.xz);
    }
    return buttress_finish(acc);
}

fn eval_cambial_profile(centre: vec3<f32>, radius: f32, along: f32, slope: f32, angle: f32, is_trunk: bool, is_root: bool, relief_eligible: bool) -> vec3<f32> {
    var profile = 1.0;
    var d_theta = 0.0;
    var d_s = 0.0;
    let furrow_depth = cfg.flute_extra.x;
    if (furrow_depth != 0.0 && cfg.cambial_fluting < 1.0) {
        var f_scale = max(1.0 - cfg.cambial_fluting, 0.0);
        // Where the bark's own relief stands on the mesh, the sine furrow gives way to it.
        if (relief_eligible && abs(furrow_depth) > 0.008 && radius > 0.10) {
            f_scale *= 1.0 - smoothstep(0.10, 0.20, radius)
                * smoothstep(0.008, 0.024, abs(furrow_depth))
                * local_relief_gate(radius, centre.y);
        }
        let fwd = select(
            vec2<f32>(furrow_weight(radius), 0.0),
            furrow_weight_and_deriv(radius),
            cfg.cambial_fluting > 0.0 || cfg.spiral_grain != 0.0,
        );
        let depth = furrow_depth * f_scale * fwd.x;
        let dd_ds = furrow_depth * f_scale * fwd.y * slope;
        if (depth != 0.0 || dd_ds != 0.0) {
            let d_psi_ds = select(0.0, TAU * MAX_SPIRAL_TURNS * cfg.spiral_grain / cfg.height, cfg.height > 0.0);
            let psi = d_psi_ds * along;
            let a = FURROW_LOBES * (angle + psi);
            let c_a = cos(a);
            let d_th = -depth * FURROW_LOBES * sin(a);
            profile += depth * c_a;
            d_theta += d_th;
            d_s += dd_ds * c_a + d_th * d_psi_ds;
        }
    }
    return vec3<f32>(profile, d_theta, d_s);
}

// Rows sorted by their lower endpoint carry the prefix maximum upper
// endpoint. Restrict the inner angular loop once for the whole ring.
fn site_window(tag: u32, along: f32) -> vec2<u32> {
    if (tag == 0xFFFFFFFFu || (tag & 0x80000000u) == 0u) { return vec2(0u); }
    let base = (tag & 0x7FFFFFFFu) * SECTION_FLOATS;
    let count = bitcast<u32>(sections[base+8u]);
    var lo=0u;
    var hi=count;
    while (lo<hi) {
        let mid=(lo+hi)>>1u;
        if (sections[base+mid*SECTION_FLOATS+9u] <= along) { lo=mid+1u; }
        else { hi=mid; }
    }
    while (hi<count && sections[base+hi*SECTION_FLOATS+10u] < along) { hi++; }
    return vec2(base+lo*SECTION_FLOATS,hi-lo);
}

fn fillet_word(i: u32) -> f32 { return sections[i]; }

fn tube_vertex(p: Point, angle: f32, slope: f32, is_trunk: bool, is_root: bool, aerial: bool, relief_eligible: bool, site: vec2<u32>, fillet: u32, chart: ptr<function, vec3f>) -> array<vec3<f32>, 2> {
    let c = cos(angle);
    let s = sin(angle);
    let radial = p.normal * c + p.binormal * s;
    if (p.radius<=0.01 && !is_root && !is_trunk && site.y==0u && fillet==0u) {
        return array(p.centre+radial*p.radius,normalize(radial-tangent(p)*slope));
    }
    let around = p.binormal * c - p.normal * s;
    let rate = TAU * MAX_SPIRAL_TURNS * cfg.spiral_grain / max(cfg.height, 1e-6);
    let wd = cambial_weight_and_deriv(p.radius, is_root);
    var q = mat2x3<f32>();
    var relief = vec3(0.0);
    if (CAMBIAL_SITES && site.y != 0u) {
        let base = site.x;
        let count = site.y;
        for (var i=0u; i<count; i++) {
            let b = base+i*SECTION_FLOATS;
            let axis = vec4(sections[b], sections[b+1u], sections[b+2u], sections[b+3u]);
            let shape = vec4(sections[b+4u],sections[b+5u],sections[b+6u],sections[b+7u]);
            if (shape.z < 0.0) {
                if (wd.x > 0.0) { q += strand_term(axis, shape, p.along, angle, rate); }
            } else {
                relief += cambial_site(axis, shape, p.along, radial, around);
            }
        }
    }
    var contact: Contact;
    if (CAMBIAL_SITES && fillet != 0u) { contact = contact_at(fillet,p.along,angle); }
    let fp = eval_cambial_profile(p.centre, p.radius, p.along, slope, angle, is_trunk, is_root, relief_eligible) + strand_profile(q, wd, slope, cfg.cambial_fluting, contact);
    var profile = fp.x;
    let flute_turn = fp.y;
    let d_flute_ds = fp.z;
    var turn = flute_turn;
    var oval_scale = 1.0;
    // Gravity / root-buttress ellipse and angular derivative, as in section::oval.
    let load_factor = select(select(oval_load(p.radius), root_oval_load(p.radius, p.centre.y), is_root), 0.0, aerial);
    if (load_factor > 0.0) {
        oval_scale = inverseSqrt(1.0 + load_factor * around.y * around.y);
        let derivative = load_factor * around.y * radial.y * oval_scale * oval_scale * oval_scale;
        turn = turn * oval_scale + profile * derivative;
        profile *= oval_scale;
    }
    var buttress = vec3<f32>(0.0);
    if (is_trunk && cfg.collar_count > 0u) {
        buttress = eval_cfg_buttress(p.centre.y, radial, around);
        let b_r_eff = p.radius + buttress.x;
        (*chart).z = b_r_eff;
        (*chart).y += buttress_azimuth_fan(buttress.x, buttress.y, b_r_eff);
        ring_valley = buttress_valley_concavity(cfg_buttress_amp_bend(p.centre.y, p.radius).x, buttress.x);
    } else if (is_root && !aerial && load_factor > 1e-4) {
        let eu = ellipse_arc_uv(angle, load_factor, p.normal.y, p.binormal.y);
        (*chart).y = eu.x;
        (*chart).z = p.radius * eu.y;
    }
    let r_eff = p.radius + buttress.x + relief.x;
    let width = r_eff * profile;
    let d_width_dtheta = (buttress.y + relief.y) * profile + r_eff * turn;
    let tg = tangent(p);
    let d_prof_ds = d_flute_ds * oval_scale;
    let d_width_ds = (slope + buttress.z * tg.y + relief.z) * profile + r_eff * d_prof_ds;
    let normal = radial * width - around * d_width_dtheta - tg * (width * d_width_ds);
    let pos = p.centre + radial * width;
    if (CAMBIAL_SITES && fillet != 0u) {
        ring_maturity = max(ring_maturity, sections[fillet+519u]*contact.share.x); // BURL
        *chart = contact_charts(*chart, contact);
        return weld(pos, p.centre, normalize(normal), contact);
    }
    return array(pos, normalize(normal));
}

// A vertex of a limb a saw met. The end's own ring comes onto the plane along // CUT
// the limb, and bark past the plane goes back to it too. Their normals turn // CUT
// into the plane, so that relief along them stays there. // CUT
fn sawn(at: array<vec3f, 2>, saw: u32, rim: bool, mesh: f32) -> array<vec3f, 2> { // CUT
    let b = (saw - 1u) * SECTION_FLOATS; // CUT
    let n = section_vec(saw - 1u, 0u); // CUT
    let axis = section_vec(saw - 1u, 4u); // CUT
    let tool = section_tool(saw - 1u); // CUT
    let place = tool_place(tool, n, axis, at[0]); // CUT
    let up = select(0.0, dot(axis, n) * tool_height(tool, place, 1.0, mesh), sections[b + 7u] > 0.0); // CUT
    let past = dot(n, at[0]) - sections[b + 3u] - up; // CUT
    let along = axis / dot(axis, n); // CUT
    if (sections[b + 7u] == 0.0) { // CUT
        // A limb that leaves the sawn one below keeps under its face, relief // CUT
        // and all, and comes out at the outline as it grew. // CUT
        let radius = sections[b + 11u]; // CUT
        let out = length(cross(at[0] - section_vec(saw - 1u, 8u), axis)) / radius; // CUT
        let under = 1.0 - smoothstep(0.75, 1.0, out); // CUT
        ring_hold = max(ring_hold, under); // CUT
        return array(at[0] - n * max(past + 0.1 * radius, 0.0) * under, at[1]); // CUT
    } // CUT
    // What faces up under the plane leaves room for the ridges relief lifts. // CUT
    let room = select(0.35 * sections[b + 11u] * max(1.5 * dot(n, at[1]) - 0.5, 0.0), 0.0, rim); // CUT
    if (!rim && past + room <= 0.0) { return at; } // CUT
    let level = at[0] - along * (past + room); // CUT
    let on = tool_spun(tool, axis, level, (dot(n, level) - sections[b + 3u]) / dot(axis, n)); // CUT
    return array(on, normalize(at[1] - along * dot(at[1], n) * f32(past > 0.0 || rim))); // CUT
} // CUT

// One more than the section row of the saw a ring's flags name. // CUT
fn saw_of(flags: u32) -> u32 { // CUT
    let pair = flags >> SAW_SHIFT; // CUT
    return select(0u, 2u * pair - 1u, pair != 0u); // CUT
} // CUT

fn saw_tall(flags: u32) -> bool { // CUT
    let b = (saw_of(flags) - 1u) * SECTION_FLOATS; // CUT
    return sections[b + 24u] + sections[b + 25u] > 0.0; // CUT
} // CUT

fn section_tool(s: u32) -> CutTool { // CUT
    let b = s * SECTION_FLOATS + 12u; // CUT
    let own = tool_whole(sections[b + 4u], sections[b + 41u]); // CUT
    let wood = tool_whole(sections[b + 42u], sections[b + 43u]); // CUT
    return CutTool(section_vec(s, 12u), sections[b + 3u], own, section_vec(s, 17u), sections[b + 8u], // CUT
        sections[b + 9u], vec2f(sections[b + 10u], sections[b + 11u]), sections[b + 12u], // CUT
        vec2f(sections[b + 13u], sections[b + 14u]), sections[b + 15u], // CUT
        section_vec(s + 1u, 1u), wood, b + 20u, u32(sections[b + 16u])); // CUT
} // CUT

fn tool_weak(at: u32) -> f32 { return sections[at]; } // CUT

// A face between its rim and its middle: rings of its own, close together at // CUT
// the edge, each vertex as high as the tool left it. The share of the way out // CUT
// stands in the fraction of its run's name (`cut_face.wgsl`, `mark_cut`). // CUT
fn face_share(k: u32, levels: u32) -> f32 { // CUT
    if (k >= levels) { return 0.0; } // CUT
    if (levels > 4u && k < 3u) { return array(1.0, 0.96875, 0.921875)[k]; } // CUT
    let start = select(vec2f(0.0, 1.0), vec2f(2.0, 0.921875), levels > 4u); // CUT
    return floor(64.0 * start.y * (1.0 - (f32(k) - start.x) / (f32(levels) - start.x)) + 0.5) / 64.0; // CUT
} // CUT

// The column of a face below one vertex of its rim, `flat` where that would // CUT
// stand on the plane itself. // CUT
fn put_face(at: u32, k: u32, sides: u32, flat_rim: vec3f, middle: vec3f, name: u32, saw: u32, tall: bool, radius: f32) { // CUT
    let levels = face_levels(sides, tall); // CUT
    let mesh = TAU * radius / f32(sides); // CUT
    let n = section_vec(saw - 1u, 0u); // CUT
    let axis = section_vec(saw - 1u, 4u); // CUT
    let tool = section_tool(saw - 1u); // CUT
    for (var i = 1u; i <= levels; i++) { // CUT
        if (i == levels && k > 0u) { return; } // CUT
        let share = face_share(i, levels); // CUT
        let on = mix(middle, flat_rim, share); // CUT
        let up = tool_height(tool, tool_place(tool, n, axis, on), share, mesh); // CUT
        let to = select(at + 1u + (i - 1u) * sides + k, at, i == levels); // CUT
        put(to, tool_spun(tool, axis, on + axis * up, up), n, f32(name >> 12u) + share, 1048576.0 + f32(name & 4095u), radius); // CUT
    } // CUT
} // CUT

fn face_quads(lane: u32, t: u32, at: u32, rim: u32, sides: u32, tall: bool) { // CUT
    let levels = face_levels(sides, tall); // CUT
    for (var i = lane; i < sides * levels; i += LANES) { // CUT
        let k = i % sides; // CUT
        let next = (k + 1u) % sides; // CUT
        let level = i / sides; // CUT
        let outer = select(at + 1u + (level - 1u) * sides, rim, level == 0u); // CUT
        let inner = at + 1u + level * sides; // CUT
        if (level + 1u == levels) { triangle(t + 6u * sides * level + 3u * k, at, outer + k, outer + next); continue; } // CUT
        triangle(t + 6u * i, inner + k, outer + k, outer + next); // CUT
        triangle(t + 6u * i + 3u, inner + k, outer + next, inner + next); // CUT
    } // CUT
} // CUT

// The rim's angle says its limb's years too: `cut_face.wgsl`, `cut_rim`. They // CUT
// only settle which of two merged limbs lies on top, so a hundred thousand do. // CUT
fn rim_angle(angle: f32, saw: u32) -> f32 { // CUT
    return 64.0 + angle - TAU * floor(angle / TAU) + 8.0 * min(sections[(saw - 1u) * SECTION_FLOATS + 7u], 131000.0); // CUT
} // CUT

fn triangle(at: u32, a: u32, b: u32, c: u32) {
    put_index(at, a);
    put_index(at + 1u, b);
    put_index(at + 2u, c);
}

// The strip between two rings of any side counts, walked by angle: one
// triangle a side of either ring. Returns the indices written.
fn zipper(lane:u32,at: u32, a: u32, na: u32, b: u32, nb: u32) -> u32 {
    // Equal polygons pair their edges directly, in the same tie order.
    if (na==nb) {
        for(var k=lane;k<na;k+=LANES){
            let dst=at+6u*k;
            let next=select(k+1u,0u,k+1u==na);
            triangle(dst,a+k,a+next,b+k);
            triangle(dst+3u,a+next,b+next,b+k);
        }
        return 6u*na;
    }
    // Rank each angular edge in the merge, breaking ties in favour
    // of a. This preserves the CPU strip order without a serial walk.
    for(var i=lane;i<na;i+=LANES){
        let j=((i+1u)*nb-1u)/na;
        triangle(at+3u*(i+j),a+i,a+(i+1u)%na,b+j);
    }
    for(var j=lane;j<nb;j+=LANES){
        let i=(j+1u)*na/nb;
        triangle(at+3u*(i+j),a+i%na,b+(j+1u)%nb,b+j);
    }
    return 3u*(na+nb);
}

fn cap(lane:u32,at: u32, centre: u32, p: Point, start: u32, n: u32, away: f32) {
    if (lane==0u){put(centre, p.centre, tangent(p) * away, p.along, 0.0, p.radius);}
    for (var k = lane; k < n; k+=LANES) {
        triangle(at + 3u * k, centre, start + k, start + (k + 1u) % n);
    }
}

fn read_point(d: RingRecord) -> Point {
    return Point(d.centre_radius.xyz, d.centre_radius.w, d.along_normal.x,
        d.along_normal.yzw, d.binormal_slope.xyz, bitcast<f32>(d.tail.w));
}

fn emit_ring(r: u32,lane:u32) {
    ring_maturity = 0.0; // BURL
    ring_valley = 0.0;
    let d = record(r);
    let flags = d.shape.y;
    if (flags == 0u) { return; }
    let is_trunk = (flags & TRUNK) != 0u;
    let is_root = (flags & ROOT) != 0u;
    clear = (flags & (TRUNK | ROOT | GROUNDED)) == 0u;
    var p = read_point(d);
    let sky_u8 = u32(round(clamp(p.sky_vis, 0.0, 1.0) * 255.0)) & 0xFFu;
    ring_run = (d.tail.z & 0x00FFFFFFu) | (sky_u8 << 24u);
    let slope = d.binormal_slope.w;
    let sides = d.shape.x;
    let tag = d.shape.z;
    let section = select(tag, 0xFFFFFFFFu, (tag & 0x80000000u) != 0u);
    let index = d.shape.w & 0xFFFFu;
    let samples = d.shape.w >> 16u;
    var v = d.starts.x;
    var t = d.starts.y;
    let q = d.starts.z;
    let previous = vec3u(d.starts.w, d.tail.xy);
    var socket:Socket;
    var pole=0.0;
    var form=vec2f(0.0);
    if (section==0xffffffffu) {
        let extra=d.shape.w;
        if ((extra&0x80000000u)!=0u) {
            let ref_id=extra&0x7fffffffu;
            let bearer=record(ref_id);
            socket.parent=read_point(bearer);
            socket.weight=bearer.binormal_slope.w;
        } else if ((extra&0x40000000u)!=0u) {
            form=unpack2x16float(extra&0x3fffffffu).yx*vec2f(0.03125,1.0);
        } else { pole=bitcast<f32>(extra); }
    }
    let polygon = v;
    if ((flags & POLYGON) != 0u) {
        let grain_shift = select(
            0.0,
            TAU * MAX_SPIRAL_TURNS * cfg.spiral_grain * (p.along / cfg.height),
            section == 0xFFFFFFFFu && !is_root && cfg.spiral_grain != 0.0 && cfg.height > 0.0,
        );
        var sites = vec2(0u);
        var fillet = 0u;
        if (CAMBIAL_SITES) {
            var site_tag = tag;
            if (tag != 0xffffffffu && (tag & 0xc0000000u) == 0xc0000000u) {
                fillet = (tag & 0x00ffffffu) * SECTION_FLOATS + 1u;
                site_tag = bitcast<u32>(sections[fillet+4u]);
            }
            sites = site_window(site_tag, p.along);
        }
        let stored = ring_storage(sites,p.along); // BURL
        for (var k = lane; k < sides; k+=LANES) {
            let angle = TAU * f32(k) / f32(sides);
            ring_maturity = stored; // BURL
            ring_valley = 0.0;
            // A shaped run's rings are its cell's, and a view far past its
            // budget is cut its coarsest: both are too few for the relief.
            ring_hold = f32(section != 0xFFFFFFFFu || atomicLoad(&totals[CHOSEN]) > 2u);
            var at: array<vec3<f32>, 2>;
            var chart = vec3f(p.along, angle+grain_shift, p.radius);
            if (section != 0xFFFFFFFFu) {
                at = cell_vertex(section, index, samples, angle);
            } else if(form.x>0.0) {
                let f=shoot_section(p.radius,p.along,slope,angle,form);
                let rad=p.normal*cos(angle)+p.binormal*sin(angle);
                let around=p.binormal*cos(angle)-p.normal*sin(angle);
                let load=oval_load(p.radius);
                let oval=inverseSqrt(1.0+load*around.y*around.y);
                let turn=load*around.y*rad.y*oval*oval+f.y;
                at=array(p.centre+rad*(oval*f.x),normalize(rad-around*turn-tangent(p)*(f.z*oval)));
            } else {
                at = tube_vertex(p, angle, slope, is_trunk, is_root, (flags & 256u) != 0u, (flags & RELIEF_ELIGIBLE) != 0u, sites, fillet, &chart);
            }
            if (socket.weight>0.0) {
                let rate=TAU*MAX_SPIRAL_TURNS*cfg.spiral_grain/max(cfg.height,1e-6);
                at=socket_weld(socket,p,at[0],at[1],rate,cfg.flute_extra.x,cfg.cambial_fluting,&chart);
            }
            let rim = (flags & (FACE | CAP_END)) == (FACE | CAP_END); // CUT
            let saw = saw_of(flags); // CUT
            if (saw != 0u) { // CUT
                if (rim) { // CUT
                    // The face's own vertices follow the cap's middle one. // CUT
                    let b = (saw - 1u) * SECTION_FLOATS; // CUT
                    let n = section_vec(saw - 1u, 0u); // CUT
                    let axis = section_vec(saw - 1u, 4u); // CUT
                    let on = array(at[0], p.centre); // CUT
                    var flat = on; // CUT
                    for (var j = 0; j < 2; j++) { flat[j] = on[j] - axis * ((dot(n, on[j]) - sections[b + 3u]) / dot(axis, n)); } // CUT
                    let cap_at = v + sides + select(0u, 3u, (flags & RIBBON) != 0u) + select(0u, 1u, (flags & CAP_START) != 0u); // CUT
                    put_face(cap_at, k, sides, flat[0], flat[1], q, saw, saw_tall(flags), p.radius); // CUT
                } // CUT
                let whole = at[0]; // CUT
                at = sawn(at, saw, rim, TAU * p.radius / f32(sides)); // CUT
                // The bark keeps its place on the limb: what slides along it // CUT
                // says so, unless a contact has packed its chart. // CUT
                if (chart.z < 8589934592.0) { // CUT
                    chart.x += dot(at[0] - whole, section_vec(saw - 1u, 4u)); // CUT
                    if (rim) { chart.y = rim_angle(chart.y, saw); } // CUT
                } // CUT
            } // CUT
            put(v + k, at[0], at[1], chart.x, chart.y, chart.z);
        }
        v += sides;
        if ((flags & STRIP) != 0u) { t += zipper(lane,t, previous.x, previous.y, polygon, sides); }
    }
    ring_maturity = 0.0; // BURL
    ring_valley = 0.0;
    if ((flags & RIBBON) != 0u) {
        var view = cfg.forward.xyz;
        if (cfg.orthographic == 0u && dot(p.centre - cfg.eye.xyz, p.centre - cfg.eye.xyz) > 0.0) {
            view = normalize(p.centre - cfg.eye.xyz);
        }
        let tg = tangent(p);
        let across = cross(tg, view);
        var side = p.binormal;
        if (dot(across, across) > 1e-12) { side = normalize(across); }
        var facing = -view - tg * dot(-view, tg);
        if (dot(facing, facing) > 1e-12) { facing = normalize(facing); } else { facing = p.normal; }
        let pixels = pixels_at(p.centre);
        let width = select(ribbon_width(p.radius, pixels, side, cfg.forward.xyz, 1.0,
            ribbon_weight(p.radius, pixels, true)), p.radius, cfg.orthographic != 0u);
        let normals = array<vec3<f32>, 3>(-side, facing, side);
        for (var k = lane; k < 3u; k+=LANES) {
            let n = normals[k];
            let angle = atan2(dot(n, p.binormal), dot(n, p.normal));
            put(v + k, p.centre + side * (width * (f32(k) - 1.0)), n, p.along, angle, p.radius);
        }
        if ((flags & QUAD) != 0u) {
            let a = previous.z;
            let c = v;
            let order = array<u32, 12>(a, a + 1u, c, c, a + 1u, c + 1u,
                a + 1u, a + 2u, c + 1u, c + 1u, a + 2u, c + 2u);
            for (var k = lane; k < 12u; k+=LANES) { put_index(q + k, order[k]); }
        }
        v += 3u;
    }
    if ((flags & CAP_START) != 0u) {
        cap(lane,t, v, p, polygon, sides, -1.0);
        v += 1u;
        t += 3u * sides;
    }
    if ((flags & CAP_END) != 0u) {
        p.centre+=tangent(p)*pole;
        p.along+=pole;
        if ((flags & FACE) != 0u && (flags >> SAW_SHIFT) != 0u) { face_quads(lane, t, v, polygon, sides, saw_tall(flags)); return; } // CUT
        cap(lane,t, v, p, polygon, sides, 1.0);
        if ((flags & FACE) != 0u && lane == 0u) {
            // A cut face's middle names its run by its first point, split so
            // that floats hold it, and says so by an angle past any turn.
            put(v, p.centre, tangent(p), f32(q >> 12u), 1048576.0 + f32(q & 4095u), p.radius);
        }
    }
}

fn ring_storage(sites: vec2u, along: f32) -> f32 {
    var m = 0.0;
    for (var i = 0u; i < sites.y; i++) {
        let b = sites.x + i*SECTION_FLOATS;
        if (sections[b+6u] > 0.0) {
            m = max(m, lip_maturity(sections[b+3u],sections[b+4u],sections[b+7u],along));
        }
    }
    return m;
}

// Keep seven bits across storage and vertex fetch, even with FTZ.
// The smallest magnitude is 2^-10. Preserve the sign for tiny negatives.
fn pack_maturity(x: f32, m: f32) -> f32 {
    let safe = select(max(x, 0.0009765625), min(x, -0.0009765625), x < 0.0);
    return bitcast<f32>((bitcast<u32>(safe) & ~127u) | u32(round(127.0*saturate(m))));
}
