// Analytic relief and derivatives, matching CambialSite::eval.
fn cambial_site(axis: vec4<f32>, shape: vec4<f32>, along: f32, radial: vec3<f32>, around: vec3<f32>) -> vec3<f32> {
    let x = (along - axis.w) / shape.x;
    if (abs(x) >= 1.0) { return vec3(0.0); }
    let q = 1.0 - x*x;
    let u = (x + 0.68) * 3.125;
    let f = max(0.0, 1.0 - u*u);
    let q4 = q*q*q*q;
    let a = select(q*q*q, q4*q, shape.w > 0.0) - shape.w*f*f*f;
    let da = (select(-6.0*x*q*q, -10.0*x*q4, shape.w > 0.0) + 18.75*shape.w*u*f*f) / shape.x;
    let w = shape.y * exp(shape.z * (dot(axis.xyz, radial) - 1.0));
    return w * vec3(a, a * shape.z * dot(axis.xyz, around), da);
}

// A strand's direction row holds basal azimuth, travel, bow and fork.
// The shape row holds fade span, area weight, negative concentration and length.
fn strand_term(axis: vec4<f32>, shape: vec4<f32>, along: f32, angle: f32, rate: f32) -> vec3<f32> {
    let h = along - axis.w;
    if (h >= shape.x) { return vec3(0.0); }
    let v = max(h / shape.x, 0.0);
    let fade = 1.0 - v*v*(3.0-2.0*v);
    let df = -6.0*v*(1.0-v)/shape.x;
    let t = clamp(1.0 + h/shape.w, 0.0, 1.0);
    let z = t*(1.0-t);
    let arc = axis.z - 0.2*shape.w*rate;
    let phase = axis.x + axis.y*t*t*(3.0-2.0*t) + 16.0*arc*z*z;
    let speed = z*(6.0*axis.y + 32.0*arc*(1.0-2.0*t))/shape.w;
    let a = shape.y*exp(shape.z*(1.0-cos(angle-phase)));
    let da = a*shape.z*sin(angle-phase)*fade;
    return vec3(a*fade, da, a*df-da*speed);
}

fn strand_profile(q: vec3<f32>, wd: vec2<f32>, slope: f32, strength: f32) -> vec3<f32> {
    let inv = 1.0/(1.0+q.x);
    let g = vec3(q.x*inv, q.yz*inv*inv);
    return MAX_FLUTE_AMP * strength * (wd.x*g + vec3(0.0,0.0,wd.y*slope*g.x));
}
