// Analytic relief and derivatives, matching CambialSite::eval.
fn cambial_site(axis: vec4<f32>, shape: vec4<f32>, along: f32, radial: vec3<f32>, around: vec3<f32>) -> vec3<f32> {
    let x = (along - axis.w) / shape.x;
    if (abs(x) >= 1.0) { return vec3(0.0); }
    let q = 1.0 - x*x;
    let u = (x + 0.78) * 4.6;
    let f = max(0.0, 1.0 - u*u);
    let a = q*q*q - shape.w*f*f*f;
    let da = (-6.0*x*q*q + 27.6*shape.w*u*f*f) / shape.x;
    let w = shape.y * exp(shape.z * (dot(axis.xyz, radial) - 1.0));
    return w * vec3(a, a * shape.z * dot(axis.xyz, around), da);
}
