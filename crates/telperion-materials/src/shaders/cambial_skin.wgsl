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

// Smooth, non-repeating projections of the rest-space circle and distance.
// There is no lattice boundary or angular branch cut in either wave.
fn compression_phase(p: vec3f, w: f32) -> vec3f {
    let a = sin(dot(p,vec3f(8.3,5.1,2.7)));
    let b = sin(dot(p,vec3f(-4.2,7.6,4.9))+1.2*a);
    let c = sin(dot(p,vec3f(5.8,-10.3,3.1))+b);
    let t = w-0.5;
    return vec3f((4.35+1.52*b)*t+0.53*a+0.29*c,
                 (6.35-1.23*c)*t+0.54*b-0.38*a+0.36, c);
}

// Weights for two sets of partial folds. An individual groove can fade
// into its neighbour as the pressure and spacing change around the exit.
fn bark_compression(phase: vec3f, w: f32, cycles: f32, ridge: f32, up: f32) -> vec3f {
    let load = 1.0-0.83*smoothstep(-0.10,0.80,up);
    let envelope = 4.0*w*(1.0-w);
    let depth = load * envelope*envelope * (1.0-smoothstep(0.09,0.29,cycles))
        * (0.55+0.45*smoothstep(0.004,0.032,ridge));
    let split = smoothstep(-0.90,0.90,0.65*phase.z+0.93*sin(phase.x*2.65+phase.z));
    let weight = depth*vec2f(1.0-split, 0.92*split);
    let angle = 6.2831853*phase.xy;
    let groove = 0.5+0.5*cos(angle);
    // Negative phase derivatives and positive valley depth. Keep the
    // bandwidth and arc masks out of the derivative.
    return vec3f(9.424778*groove*groove*sin(angle)*weight, dot(weight,groove*groove*groove));
}
