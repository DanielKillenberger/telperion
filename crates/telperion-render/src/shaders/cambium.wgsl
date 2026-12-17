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
fn strand_term(axis: vec4<f32>, shape: vec4<f32>, along: f32, angle: f32, rate: f32) -> mat2x3<f32> {
    let h = along - axis.w;
    if (h >= shape.x) { return mat2x3<f32>(); }
    let v = max(h / shape.x, 0.0);
    let fade = 1.0 - v*v*(3.0-2.0*v);
    let df = -6.0*v*(1.0-v)/shape.x;
    let t = clamp(1.0 + h/shape.w, 0.0, 1.0);
    let z = t*(1.0-t);
    let weave = 0.88*sin(2.0*axis.x + 1.35*shape.w);
    let arc = axis.z - 0.2*shape.w*rate + weave*(1.0-2.0*t);
    let phase = axis.x + axis.y*t*t*(3.0-2.0*t) + 16.0*arc*z*z;
    let speed = z*(6.0*axis.y + 32.0*(arc*(1.0-2.0*t)-weave*z))/shape.w;
    let b = exp(0.25*shape.z*(1.0-cos(angle-phase)));
    let d = shape.z*sin(angle-phase)*fade;
    let bed = shape.y*b*vec3(fade, 0.25*d, df-0.25*d*speed);
    let crest = shape.y*b*b*b*b*vec3(fade, d, df-d*speed);
    return mat2x3<f32>(crest, bed);
}

fn strand_profile(q: mat2x3<f32>, wd: vec2<f32>, slope: f32, strength: f32, contact: Contact) -> vec3<f32> {
    let inv = 1.0/(0.32+q[1].x);
    let n = 1.36*(q[0]-0.46*q[1]);
    let value = n.x*inv;
    var g = vec3(value, (n.yz-value*q[1].yz)*inv);
    if (contact.share.x > 0.0) {
        let delta = contact.signal - g;
        g += delta * contact.share.x + vec3f(0.0,contact.share.yz) * delta.x;
    }
    return MAX_FLUTE_AMP * strength * (wd.x*g + vec3(0.0,0.0,wd.y*slope*g.x));
}

// The two healing lobes have fold = .06 + .04 * tissue. Shoulders,
// original scars and vascular strands never contribute to this field.
fn lip_maturity(axis: vec4f, shape: vec4f, along: f32) -> f32 {
    if (shape.w < 0.06 || shape.w > 0.10) { return 0.0; }
    let x = (along-axis.w)/shape.x;
    let q = max(0.0, 1.0-x*x);
    return saturate((shape.w-0.06)*25.0)*q*q;
}
