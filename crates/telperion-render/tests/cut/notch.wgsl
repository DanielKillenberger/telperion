// A piece of a real stem with any wood taken out of it, traced: the test scene
// that asks `timber.wgsl` on surfaces the renderer does not cut yet. Every
// piece taken lies inside two planes, each as uneven as its tool left it.

struct Scene {
    eye: vec4f, // and how wide the view is
    aim: vec4f, // and how high the stem stands
    sun: vec4f,
    size: vec4f, // pixels, pieces taken, the stem's row
    planes: array<vec4f, 8>, // normal into the piece, offset
};
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var<storage, read_write> picture: array<u32>;

struct Piece { in_wood: f32, plane: i32 };

fn blade(k: u32) -> CutTool {
    var tool = cut_tool(1u);
    tool.seed += f32(k) * 17.0;
    tool.roof = 0.0;
    tool.torn = 0.0;
    tool.breadth = tool.breadth * 0.8;
    return tool;
}

fn off_plane(k: u32, at: vec3f, fine: bool) -> f32 {
    let plane = scene.planes[k];
    var d = dot(plane.xyz, at) - plane.w;
    if (fine) { d -= tool_height(blade(k), (at - scene.aim.xyz) * tool_axes(plane.xyz), 0.0, 0.0005); }
    return d;
}

// How far inside the wood a point is, and the plane nearest it: none is bark.
fn piece(at: vec3f, fine: bool) -> Piece {
    let wood = cut_timber(1u);
    let reach = at - wood.centre;
    let along = dot(reach, wood.axis);
    var out = Piece(wood.radius + 0.004 * bark_noise2(vec2f(atan2(reach.z, reach.x) * 9.0, along * 14.0))
        - length(reach - wood.axis * along), -1);
    for (var k = 0u; k < u32(scene.size.z); k++) {
        let a = off_plane(2u * k, at, fine);
        let b = off_plane(2u * k + 1u, at, fine);
        let inside = min(a, b); // in the piece taken where both are over zero
        if (-inside < out.in_wood) { out = Piece(-inside, i32(2u * k + select(0u, 1u, b < a))); }
    }
    return out;
}

// The first wood along a ray, or a negative length.
fn trace(eye: vec3f, way: vec3f, far: f32) -> f32 {
    var last = 0.0;
    for (var t = 0.0; t < far;) {
        let here = piece(eye + way * t, true).in_wood;
        if (here > 0.0) {
            var lo = last;
            var hi = t;
            for (var k = 0; k < 9; k++) {
                let mid = 0.5 * (lo + hi);
                if (piece(eye + way * mid, true).in_wood > 0.0) { hi = mid; } else { lo = mid; }
            }
            return hi;
        }
        last = t;
        t += max(0.45 * -here, 0.0015);
    }
    return -1.0;
}

fn seen(x: vec2f) -> vec4f {
    let eye = scene.eye.xyz;
    let ahead = normalize(scene.aim.xyz - eye);
    let right = normalize(cross(ahead, vec3f(0.0, 1.0, 0.0)));
    let up = cross(right, ahead);
    let wide = scene.eye.w;
    let ndc = (x - 0.5 * scene.size.xy) / scene.size.x * vec2f(1.0, -1.0) * wide;
    let way = normalize(ahead + right * ndc.x + up * ndc.y);
    let t = trace(eye, way, 2.0 * distance(eye, scene.aim.xyz));
    if (t < 0.0) { return vec4f(mix(vec3f(0.17, 0.21, 0.12), vec3f(0.30, 0.34, 0.24), x.y / scene.size.y), 1.0); }
    let at = eye + way * t;
    let on = piece(at, true).plane;
    let wood = cut_timber(1u);
    let reach = at - wood.centre;
    let along = dot(reach, wood.axis);
    let radial = reach - wood.axis * along;
    let e = 0.0006;
    let slope = vec3f(piece(at + vec3f(e, 0.0, 0.0), true).in_wood - piece(at - vec3f(e, 0.0, 0.0), true).in_wood,
        piece(at + vec3f(0.0, e, 0.0), true).in_wood - piece(at - vec3f(0.0, e, 0.0), true).in_wood,
        piece(at + vec3f(0.0, 0.0, e), true).in_wood - piece(at - vec3f(0.0, 0.0, e), true).in_wood);
    let normal = normalize(-slope);
    let bark = vec3f(0.16, 0.14, 0.12) * (0.6 + 0.8 * (0.6 * bark_noise2(vec2f(atan2(radial.z, radial.x) * 24.0, along * 60.0)) + 0.4 * bark_noise2(vec2f(atan2(radial.z, radial.x) * 90.0, along * 300.0))));
    var colour = bark;
    if (on >= 0) {
        // What a pixel spans on the surface it falls on.
        let pixel = wide / scene.size.x * t;
        let dx = (right - way * (dot(right, normal) / min(dot(way, normal), -0.15))) * pixel;
        let dy = (up - way * (dot(up, normal) / min(dot(way, normal), -0.15))) * pixel;
        colour = timber(wood, at, normal, dx, dy, wood.radius, 0.0, bark);
    }
    let lit = max(dot(normal, scene.sun.xyz), 0.0);
    var sun = 0.0;
    if (lit > 0.0 && trace(at + normal * 0.002, scene.sun.xyz, 1.2) < 0.0) { sun = lit; }
    let sky = 0.55 + 0.45 * normal.y;
    return vec4f(colour * (1.15 * sun * vec3f(1.0, 0.96, 0.90) + sky * vec3f(0.27, 0.30, 0.34)), 1.0);
}

@compute @workgroup_size(8, 8)
fn draw(@builtin(global_invocation_id) id: vec3u) {
    if (f32(id.x) >= scene.size.x || f32(id.y) >= scene.size.y) { return; }
    var sum = vec3f(0.0);
    for (var k = 0; k < 4; k++) {
        sum += seen(vec2f(id.xy) + vec2f(0.25 + 0.5 * f32(k & 1), 0.25 + 0.5 * f32(k >> 1)))
            .rgb;
    }
    let c = sum / 4.0;
    let s = pow(clamp(c / (1.0 + 0.25 * c), vec3f(0.0), vec3f(1.0)), vec3f(1.0 / 2.2));
    picture[id.y * u32(scene.size.x) + id.x] = pack4x8unorm(vec4f(s, 1.0));
}

// The wood alone on a flat sheet through the stem, for the counts.
@compute @workgroup_size(8, 8)
fn sheet(@builtin(global_invocation_id) id: vec3u) {
    let wood = cut_timber(1u);
    let across = scene.planes[0].xyz;
    let down = scene.planes[1].xyz;
    let span = 2.0 * wood.radius / scene.size.x;
    let at = wood.centre + across * ((f32(id.x) + 0.5) * span - wood.radius)
        + down * ((f32(id.y) + 0.5) * span - 0.5 * scene.size.y * span);
    let c = timber(wood, at, normalize(cross(across, down)), across * span, down * span, wood.radius, 0.0, vec3f(0.02));
    picture[id.y * u32(scene.size.x) + id.x] = pack4x8unorm(vec4f(c, 1.0));
}
