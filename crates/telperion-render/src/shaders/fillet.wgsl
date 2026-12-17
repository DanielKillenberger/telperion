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
}

fn contact_at(base: u32, along: f32, angle: f32) -> Contact {
    var result: Contact;
    let r = fillet_word(base);
    let cap = fillet_word(base+3u);
    result.shrink = fillet_word(base+5u)*(1.0-smoothstep(0.0,0.45*r,along-cap));
    if (along <= cap || along < fillet_word(base+1u) || along > fillet_word(base+2u)) { return result; }
    let index = angle * (32.0 / TAU);
    let k = select(index, round(index), abs(index - round(index)) < 1e-5);
    let a = base + 7u + (u32(k) % 32u) * 12u;
    let b = base + 7u + ((u32(k)+1u) % 32u) * 12u;
    let x = fract(k);
    let sa = vec3f(fillet_word(a), fillet_word(a+1u), fillet_word(a+11u));
    let sb = vec3f(fillet_word(b), fillet_word(b+1u), fillet_word(b+11u));
    let m = mix(sa, sb, x);
    let ds = along - m.x;
    if (m.y <= 0.0 || ds >= 2.25*r || ds <= -0.45*r) { return result; }
    let d = (sb-sa) * (32.0 / TAU);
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
        result.position = q-u*(0.6*max(ds,0.0));
        result.normal = n;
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
