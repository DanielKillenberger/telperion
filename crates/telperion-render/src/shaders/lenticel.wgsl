// Lichen lives in the shared atlas. Hero adds pores and peeling.
const SMOOTH_RIM = 0.15;

// Lenticels are short dashes across the wood. A dash's site stands anywhere
// across the arc of its cell - a site held near its cell's middle would thin
// the dashes wherever the trunk's circle runs along a cell edge - so the nine
// cells about this point across the arc are read. Along the wood a dash stays
// inside its own row of cells, so one row is enough: nine hashes, where a
// full search reads twenty-seven, while the groove also informs the view ray.
const LENTICEL_REACH = 0.8; // the longest dash's half-length, in cells across
const LENTICEL_ROW = 0.3; // a dash's half-height, at most, in cells along
const LENTICEL_JITTER = 0.15; // how far a site wanders along its row
const LENTICEL_THIN = 0.06; // a dash's half-height against its whole length
const LENTICEL_SMALL = 0.4; // the shortest dash against the longest
const LENTICEL_SHARE = 0.8; // the share of cells holding a dash
// How deep the groove a dash cuts, against the dash's own half-height. The
// groove is a bowl across the whole dash rather than the dash's rim, so its
// walls lean no steeper than the relief's own and the shading integrates.
const LENTICEL_DEPTH = 0.5;

// The most cells a dash's box reaches each side of the point, across the
// arc and along the rows, for the colour a fragment reads once; the groove
// the relief reads a dozen times a pixel keeps to the cells about the point
// in its own row, and past a cell of box its few microns of depth leave
// with the box.
const LENTICEL_REACH_CELLS = vec2<i32>(5, 5);
const LENTICEL_GROOVE_CELLS = vec2<i32>(1, 0);

// The dash over this point, as box-averaged values in 0..1: the dash as
// colour reads it, and the bowl its groove is cut to. `row` is the lenticel
// row: rows per metre, longest dash, strength and tint. Integrate each
// axis over the pixel. At close range the cross-section narrows toward
// both tips. Unresolved marks retain the same area in a rectangular box.
// Dashes that overlap cover as independent covers do.
fn lenticel_dash(circle: vec2<f32>, along: f32, radius: f32, footprint: vec2<f32>,
    row: vec4<f32>, cells: vec2<i32>) -> vec2<f32> {
    let half = 0.5 * row.y;
    let thin = LENTICEL_THIN * row.y;
    let across = half / LENTICEL_REACH;
    let pitch = max(1.0 / max(row.x, 1e-3), thin / LENTICEL_ROW);
    // The tangent rectangle at depth d has area 4 * (1 - d²) in
    // half-lengths. Integrating from -1 to 1 gives 16/3. Both profiles
    // have the same integral, regardless of the width of their rims.
    let sizes = (1.0 - pow(LENTICEL_SMALL, 4.0)) / (4.0 * (1.0 - LENTICEL_SMALL));
    let filled = smooth_share(LENTICEL_SHARE) * sizes * (16.0 / 3.0)
        * LENTICEL_REACH * LENTICEL_REACH * (thin / pitch);
    let mean = vec2f(1.0 - exp(-filled));
    let kept = bark_pass(max(footprint.x / min(0.5 * radius, row.y), footprint.y / pitch));
    if (kept <= 0.0) { return mean; }
    let p = vec3(circle * radius / across, along / pitch);
    let base = floor(p);
    let tangent = vec2(-circle.y, circle.x);
    // The cells the box reaches: across the arc in the plane the circle is
    // embedded in, where only the cells the circle passes near hold a dash
    // that reaches the surface, and along the wood row by row.
    // A dash reaches its length from its site across the arc, so that is
    // the margin the box's half-extent takes there, whole cells up; along
    // the wood a row's dashes lie within their site's wander and their own
    // half-height of the row's middle, so the rows read are exactly those
    // the box can touch, one row for a box under two thirds of a pitch.
    let reach = min(i32(ceil(0.5 * footprint.x / across + LENTICEL_REACH)), cells.x);
    let here = fract(p.z);
    let spread = 0.5 * footprint.y / pitch + LENTICEL_JITTER + 1.15 * thin / pitch;
    let rows = vec2<i32>(max(i32(ceil(here - spread - 0.5)), -cells.y),
        min(i32(floor(here + spread - 0.5)), cells.y));
    if (rows.x > rows.y) { return mean * (1.0 - kept); }
    let ring = radius / across;
    var clear = vec2(1.0);
    for (var y = -reach; y <= reach; y++) {
        for (var x = -reach; x <= reach; x++) {
            let cell = base.xy + vec2(f32(x), f32(y));
            if (abs(length(cell + vec2(0.5)) - ring) > 1.5) { continue; }
        for (var z = rows.x; z <= rows.y; z++) {
            let id = vec3(cell, base.z + f32(z));
            let a = bark_hash(id.xy + vec2(29.0, 13.0) * id.z + vec2(3.1, 47.9));
            let b = bark_hash(id.xy + vec2(17.0, 37.0) * id.z + vec2(71.3, 23.7));
            let present = smooth_presence(LENTICEL_SHARE, fract(a * 91.7 + b * 13.9));
            if (present <= 0.0) { continue; }
            let site = id + vec3(a, b, 0.5 + 2.0 * LENTICEL_JITTER * (fract(a * 43.7 + b * 71.3) - 0.5));
            let offset = (site - p) * vec3(across, across, pitch);
            let size = mix(LENTICEL_SMALL, 1.0, fract(a * 17.3 + b * 31.1));
            // A site standing off the surface is cut smaller by it.
            let depth = dot(offset.xy, circle) / (half * size);
            let cut = sqrt(max(1.0 - depth * depth, 0.0));
            if (cut <= 0.0) { continue; }
            let length = half * size * cut;
            let height = thin * size * cut;
            let u = dot(offset.xy, tangent) / length;
            let v = offset.z / height;
            // Narrow the last third of a resolved dash. As the pixel
            // widens restore its integrated rectangular coverage.
            let pixel = footprint.x / length;
            // The end profile averages 0.21 over each half-length.
            // Redistribute that area into the centre as the tips sharpen.
            let end = smoothstep(0.58, 1.0, abs(u));
            let taper = 1.0 + (0.21 - end) * 0.7 * (1.0 - smoothstep(0.1, 0.7, pixel));
            let dash = bark_span(u, pixel, 0.065)
                * bark_span(v / taper, footprint.y / (height * taper), SMOOTH_RIM);
            // The bowl is a ramp from the rim to the middle on each axis.
            let bowl = bark_span(u, pixel, 0.38)
                * bark_span(v, footprint.y / height, 1.0);
            clear *= vec2(1.0) - vec2(dash, bowl) * present;
        }
        }
    }
    return mix(mean, vec2(1.0) - clear, kept);
}

// Pigment and shallow periderm share the filtered atlas with mature bark.
// Below a pixel the normal returns to the cylinder and the dash integrates
// to its mean. No fissure ray, plate search or ground weathering on a bud.
fn shoot_skin(surface:vec3f, radius:f32, world:vec3f, n:vec3f, frame:BarkFrame,
              footprint:vec2f, base:vec3f, rough:f32, youth:f32,
              layer:i32, grain:vec2f, row:vec4f, contact:f32) -> WoodSkin {
    let circle=normalize(surface.yz);
    var dash=vec2f(0.0);
    if (row.z>0.0 && row.y>0.0) {
        dash=row.z*lenticel_dash(circle,surface.x,radius,footprint,row,LENTICEL_REACH_CELLS);
    }
    let sample=bark_surface(surface,BarkHit(surface,frame.uv,1.0),radius,frame,n,
        0.0,0.32,layer,grain,world,1.0);
    let resolved=1.0-smoothstep(0.24,0.85,max(length(frame.cx),length(frame.cy)));
    let shine=mix(1.0,0.75,youth*resolved);
    let colour=base*(1.0+sample.detail.z)*(1.0+row.w*dash.x);
    let groove=-LENTICEL_DEPTH*LENTICEL_THIN*row.y*dash.y;
    return WoodSkin(sample,colour,clamp(rough*shine,0.04,1.0),0.0,
        sample.cavity*(1.0-0.12*contact),groove,1.0,0.0,frame.uv,bark_blend(circle),abs(frame.ux)+abs(frame.uy));
}
