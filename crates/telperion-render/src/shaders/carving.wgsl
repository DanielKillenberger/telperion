// The interpolated vertex height is the origin of the view ray. Only
// resolve the residual below one mesh cell, avoiding double parallax.
struct Carve { amount: f32, burn: f32, cavity: f32, grain: f32, slope: vec2f, shade: f32, cut: f32 }

fn height_at(uv: vec2f, layer: i32, lod: f32) -> f32 {
    return carve_height(textureSampleLevel(carving_map, leaf_clamp, uv, layer, lod));
}

fn tool_hit(uv: vec2f, layer: i32, lod: f32, h: f32, ray: vec2f) -> vec2f {
    var last = 0.04;
    var gap = last + h - height_at(uv + ray * last, layer, lod);
    for (var i = 1; i <= 16; i++) {
        let z = 0.04 - f32(i) * 0.005;
        let next = z + h - height_at(uv + ray * z, layer, lod);
        if (next <= 0.0) {
            return uv + ray * mix(last, z, saturate(gap / max(gap-next, 1e-6)));
        }
        gap = next;
        last = z;
    }
    return uv;
}

// March towards the sun in the local tangent frame. The cylinder
// recedes quadratically under rays travelling around the bole.
fn tool_shadow(uv: vec2f, layer: i32, lod: f32, h: f32, sun: vec3f,
    metres: vec2f, depth: f32, radius: f32) -> f32 {
    if (sun.z <= 0.0 || depth <= 0.0) { return 0.0; }
    var horizon = 0.0;
    for (var i = 1; i <= 28; i++) {
        let t = f32(i) / 28.0;
        let dist = metres.y * t * (0.06 + 0.28*t);
        let offset = dist * sun.xy;
        let q = uv + offset / metres;
        if (any(q < vec2f(0.0)) || any(q > vec2f(1.0))) { break; }
        let rise = (height_at(q, layer, max(lod, t*2.0))-h-0.009)*depth;
        horizon = max(horizon, (rise - 0.5*offset.x*offset.x/radius)/dist - sun.z);
    }
    return 0.93*smoothstep(0.0, 0.23, horizon);
}

fn carve_at(slot: u32, rest: vec3f, radius: f32, pixel: f32,
    n: vec3f, world: vec3f, offset: f32) -> Carve {
    var none: Carve;
    let s = carvings.slots[slot];
    let chart = carving_chart(s, rest, radius);
    if (chart.z <= 0.0) { return none; }
    let layer = i32(s.owner.y);
    let span = s.window.y - s.window.x;
    let metres = vec2f(2.0*s.window.w*radius, span);
    let depth = carving_scale(s, radius);
    let lod = clamp(log2(max(pixel*512.0/span, 1.0)), 0.0, 9.0);
    let tangent = cross(vec3f(0,1,0), n);
    let right = tangent / max(length(tangent), 0.001);
    let down = cross(right, n);
    let view = normalize(u.eye.xyz-world);
    let ray = vec2f(dot(view,right),dot(view,down)) * depth / (max(dot(view,n),0.32)*metres);
    var uv = chart.xy;
    if (lod < 2.0 && depth > 0.0) {
        uv = tool_hit(uv,layer,lod,offset/depth,ray);
    }
    let here = textureSampleLevel(carving_map, leaf_clamp, uv, layer, lod);
    if (here.b <= 0.0) { return none; }
    let step = max(exp2(lod), 2.0)/512.0;
    let dx = vec2f(step,0);
    let dy = dx.yx;
    let east = height_at(uv+dx,layer,lod);
    let west = height_at(uv-dx,layer,lod);
    let north = height_at(uv-dy,layer,lod);
    let south = height_at(uv+dy,layer,lod);
    let slope = depth * vec2f(east-west,north-south) / (2.0*step*metres);
    let h = carve_height(here);
    let gouge = saturate((east+west+north+south-4.0*h)*5.0);
    let sun = u.sun_direction.xyz;
    let shade = tool_shadow(uv,layer,lod,h,vec3f(dot(sun,right),dot(sun,down),dot(sun,n)),
        metres,depth,radius);
    let x = chart.x*metres.x;
    let phase = 1200.0*x + 2.5*sin(120.0*x + 13.0*rest.y);
    let grain = (sin(phase)+0.5*sin(2.3*phase))*(1.0-smoothstep(0.001,0.004,pixel));
    let cut = saturate(0.42 + 0.3*gouge - h*0.32);
    return Carve(here.b*chart.z, here.g*(0.18+1.05*s.style.y),
        1.0-0.19*gouge-0.13*here.g, grain, slope, shade, cut);
}

fn carved_colour(bark: vec3f, c: Carve) -> vec3f {
    let inner = bark*vec3f(1.45,1.18,0.95) + vec3f(0.22,0.14,0.07);
    let wood = mix(bark, inner, c.cut)*(1.0+0.075*c.grain);
    return mix(wood, wood*vec3f(0.075,0.042,0.022), saturate(c.burn));
}

fn carve_skin(skin: WoodSkin, c: Carve, geometric: vec3f) -> WoodSkin {
    var out = skin;
    let a = saturate(c.amount - 1.8*c.amount*(1.0-c.amount)*(1.0-skin.sample.cavity));
    let flat = cross(vec3f(0,1,0),geometric);
    let around = flat / max(length(flat),1e-4);
    let up = cross(geometric,around);
    let cut = normalize(geometric - c.slope.x*around - c.slope.y*up
        + 0.22*(skin.sample.normal-geometric));
    out.sample.normal = normalize(mix(skin.sample.normal,cut,a));
    out.sample.cavity *= mix(1.0,c.cavity,a);
    out.colour = mix(skin.colour,carved_colour(skin.colour,c),a);
    out.rough = mix(skin.rough,0.56+0.06*c.grain+0.12*c.burn,0.65*a);
    out.cover *= 1.0-0.8*a;
    out.visibility *= mix(1.0,c.cavity,a);
    out.shade *= 1.0-a*c.shade;
    return out;
}
