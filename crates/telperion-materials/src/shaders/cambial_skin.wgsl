// Compact bosses in rest-space metres. The support fits inside the
// jittered cell, so the neighbouring hash cannot introduce a step.
fn bark_boss(p: vec3f, pixel: f32, fine: bool) -> f32 {
    if (pixel >= 0.30) { return 0.0; }
    var h = fract(floor(p) * vec3f(0.1031, 0.1030, 0.0973));
    h += dot(h, h.yzx + 33.33);
    let random = fract((h.xxyz + h.yzzx) * h.zyxy);
    let offset = fract(p) - (0.36 + 0.28 * random.xyz);
    let keep = select(1.0,smoothstep(0.36,0.62,fract(random.x*17.1+random.z*9.2)),fine);
    let width = 0.13 + 0.22 * random.w;
    let q = max(0.0, 1.0 - dot(offset,offset)/(width*width));
    return keep * q*q*q * (0.35 + 0.65*random.w) * (1.0-smoothstep(0.10,0.30,pixel));
}

fn bark_bosses(p: vec3f, pixel: f32) -> f32 {
    if (pixel >= 0.0285) { return 0.0; }
    let variation = bark_noise2((p.xy + p.z*vec2f(0.47,0.81))*3.1);
    // Rotate the cell grid off the grain so axial rows cannot line up.
    let drift = bark_noise2((p.yz - p.x*vec2f(0.68,0.34))*4.5);
    let v = p*vec3f(0.70,0.70,1.0) + 0.035*vec3f(drift,variation,drift-variation);
    let q = v - (2.0/14.0)*dot(v,vec3f(1,2,3))*vec3f(1,2,3);
    return (0.50+variation) * (0.014*bark_boss(q/0.095,pixel/0.095,false)
        + 0.0035*bark_boss(q.yzx/0.036,pixel/0.036,true));
}

// Return valley depth as a fraction of limb radius. The interpolated
// parent share traces the fillet, independent of tessellation curvature.
fn bark_compression(p: vec3f, w: f32, cycles: f32, ridge: f32, up: f32) -> f32 {
    if (w <= 0.0 || w >= 1.0 || cycles >= 0.5) { return 0.0; }
    let curve = bark_noise2((p.xy + p.z*vec2f(0.73,0.41))/0.13);
    let groove = 0.5 + 0.5*cos(6.2831853*(5.5*w + 0.40*curve));
    let envelope = 4.0*w*(1.0-w);
    return groove*groove*groove*envelope*envelope * (1.0-smoothstep(0.2,0.5,cycles))
        * (0.55+0.45*smoothstep(0.004,0.032,ridge)) * (0.65+0.35*max(0.0,-up));
}
