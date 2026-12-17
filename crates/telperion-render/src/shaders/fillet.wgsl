// Contact with a profiled bearer in transported child azimuth.
// Header address is one-based so the first Hero section can hold a fillet.
struct Contact {
    position: vec3f,
    normal: vec3f,
    blend: f32,
    shrink: f32,
    return_at: f32,
    support: f32,
    signal: vec3f,
    share: vec3f,
    parent: vec3f,
}

// Signed chord sag on the concave side, matching Fillet::sample.
fn gap(a: u32, b: u32) -> f32 {
    return min(dot(fillet_vec(a+5u)-fillet_vec(b+5u), fillet_vec(a+2u)-fillet_vec(b+2u)), 0.0);
}

fn contact_at(base: u32, along: f32, angle: f32) -> Contact {
    var result: Contact;
    let r = fillet_word(base);
    let cap = fillet_word(base+3u);
    result.shrink = fillet_word(base+5u)*(1.0-smoothstep(0.0,0.45*r,along-cap));
    if (along <= cap || along < fillet_word(base+1u) || along > fillet_word(base+2u)) { return result; }
    let k = angle * (32.0 / TAU);
    let a = base + 7u + (u32(k) % 32u) * 16u;
    let b = base + 7u + ((u32(k)+1u) % 32u) * 16u;
    let x = fract(k);
    let sa = vec3f(fillet_word(a), fillet_word(a+1u), fillet_word(a+11u));
    let sb = vec3f(fillet_word(b), fillet_word(b+1u), fillet_word(b+11u));
    let l = fillet_vec(a+12u);
    let h1 = fillet_vec(b+12u);
    let delta = sb-sa;
    let c = 3.0*delta-2.0*l-h1;
    let cubic = l+h1-2.0*delta;
    let m = sa+x*(l+x*(c+x*cubic));
    let ds = along - m.x;
    if (m.y <= 0.0 || ds >= 2.25*r || ds <= -0.45*r) { return result; }
    let d = (l+x*(2.0*c+x*3.0*cubic)) * (32.0 / TAU);
    let t = saturate((ds - 0.45*r)/(1.8*r));
    let h = 1.0-t*t*(3.0-2.0*t);
    let slope = -6.0*m.y*t*(1.0-t)/(1.8*r);
    result.share = vec3f(m.y*h, d.y*h-slope*d.x, slope);
    result.signal = vec3f(m.z, d.z, 0.0);
    let width = select(min(m.x-cap,0.45*r),0.9*r,ds>=0.0);
    if (abs(ds) < width) {
        let q = mix(fillet_vec(a+2u),fillet_vec(b+2u),x);
        let n = normalize(mix(fillet_vec(a+5u),fillet_vec(b+5u),x));
        let tu = mix(fillet_vec(a+8u),fillet_vec(b+8u),x);
        let u = normalize(tu - n*dot(tu,n));
        let dive = select(0.0, ds*smoothstep(0.0, 0.12*r, -ds), ds<0.0);
        let sag = gap(a, b);
        let lo = gap(base+7u+((u32(k)+31u)%32u)*16u, a);
        let hi = gap(b, base+7u+((u32(k)+2u)%32u)*16u);
        let bend = 0.5*(sag+mix(lo, hi, x));
        let inset = dive + x*(1.0-x)*sag*0.8 + 0.35*bend*smoothstep(0.0, 0.10*r, ds);
        result.position = q - u*(0.6*max(ds, 0.0)) + n*inset;
        result.normal = n;
        let ref_r = fillet_word(base+6u);
        let ca = bearer_chart(a, cap, ref_r);
        let cb = bearer_chart(b, cap, ref_r);
        let delta_turn = fract((cb.y-ca.y)/TAU+0.5)-0.5;
        let radius = mix(ca.z, cb.z, x);
        // Rotate the boundary chord through 90 degrees in the parent's
        // unrolled chart to continue its grain inward over the skirt.
        let chord = vec2f(cb.x-ca.x, delta_turn*TAU*radius);
        let step = 0.6*max(ds, 0.0)/max(length(chord), 1e-6);
        result.parent = vec3f(mix(ca.x, cb.x, x)+step*chord.y,
            ca.y+delta_turn*TAU*x-step*chord.x/max(radius, 1e-6), radius);
        result.return_at = ds/r;
        result.support = m.y;
        result.blend = m.y*(1.0-smoothstep(0.0,width,abs(ds)));
    }
    return result;
}

fn fillet_vec(i: u32) -> vec3f {
    return vec3f(fillet_word(i),fillet_word(i+1u),fillet_word(i+2u));
}

fn weld(pos: vec3f, centre: vec3f, n: vec3f, c: Contact) -> array<vec3f,2> {
    let p = mix(pos, centre, c.shrink);
    if (c.blend > 0.0) {
        let acute = smoothstep(0.3,0.85,-dot(n,c.normal));
        let fast = c.support*(1.0-smoothstep(0.0,0.9-0.3*acute,c.return_at));
        let normal_blend = select(c.blend,fast,c.return_at>0.0);
        return array(mix(p,c.position,c.blend),normalize(mix(n,c.normal,normal_blend)));
    }
    return array(p,n);
}

fn bearer_chart(at: u32, cap: f32, r: f32) -> vec3f {
    let bits = bitcast<u32>(fillet_word(at+15u))-0x00800000u;
    let s = f32((bits>>11u)&1023u)-512.0;
    let width = f32(bits>>21u);
    return vec3f(cap+r*s/max(512.0-abs(s), 1.0), f32(bits&2047u)*(TAU/2048.0),
        r*width/max(511.0-width, 1.0));
}

// Distance + 1 m (4 exponent, 15 mantissa) and 11-bit periodic
// angle. Adding one exponent unit maps all 30-bit payloads to normals.
fn pack_coord(v: vec2f) -> f32 {
    // 0.49 mm spacing at 20 m, 31 microns at the foot.
    let biased = bitcast<u32>(1.0 + max(v.x, 0.0)) - 0x3f800000u;
    let along = min((biased + 128u) >> 8u, 0x7ffffu);
    let turn = u32(round(fract(v.y/TAU)*2048.0))&2047u;
    return bitcast<f32>(0x00800000u+((along<<11u)|turn));
}

fn radius_code(r: f32) -> u32 {
    return clamp(u32(round(4095.0*r/(0.3+r))), 1u, 4094u);
}

fn contact_charts(child: vec3f, c: Contact) -> vec3f {
    if (c.blend <= 0.0) { return child; }
    let share = u32(round(31.0*c.support*(1.0-smoothstep(0.04, 0.78, c.return_at))));
    if (share == 0u) { return child; }
    let code = radius_code(child.z) | (radius_code(c.parent.z)<<12u) | (share<<24u);
    return vec3f(pack_coord(child.xy), pack_coord(c.parent.xy), bitcast<f32>(0x50000000u+code));
}
