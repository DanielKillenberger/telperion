// One continuous field in (distance along, signed distance across). The
// lattice lives entirely in UV. Only its interpolant sees the row's scales.
fn lattice(cell: vec2f) -> f32 {
    var h = (u32(cell.x) * 1597334677u) ^ (u32(cell.y) * 3812015801u);
    h = (h ^ (h >> 16u)) * 2246822519u;
    return f32(h >> 8u) / 8388608.0 - 1.0;
}

// Value and its two smooth derivatives in cell units.
fn tissue(q: vec2f) -> vec3f {
    let c = floor(q);
    let t = fract(q);
    let f = t*t*(3.0 - 2.0*t);
    let d = 6.0*t*(1.0-t);
    let a = lattice(c);
    let b = lattice(c + vec2f(1,0));
    let e = lattice(c + vec2f(0,1));
    let g = lattice(c + 1.0);
    let lo = mix(a,b,f.x);
    let hi = mix(e,g,f.x);
    return vec3f(mix(lo,hi,f.y), d.x*mix(b-a,g-e,f.y), d.y*(hi-lo));
}

// A rounded, tapering vein and the slope of its flanks.
fn ridge(x: f32) -> vec2f {
    let h = max(1.0 - x*x, 0.0);
    return vec2f(h*h, x*h);
}

struct TissueSample {
    shape: vec4f,
    surface: vec3f,
    normal: vec3f,
}

fn tissue_sample(uv: vec2f, p: BakeInputs, resolve: f32) -> TissueSample {
    let s = uv.x;
    let side = 2.0*uv.y-1.0;
    let r = abs(side);
    let roundness = p.z.w;
    let aspect = p.z.y / max(p.z.x, 0.001);
    let slender = 1.0 - smoothstep(0.06, 0.38, aspect);
    let axial = mix(slender, 1.0, roundness);
    let camber = p.z.z / max(p.z.y + p.z.z, 0.001);
    let warp = tissue(uv * vec2f(5,3) + 12.0).x;
    let rib = ridge(side / (0.036 - 0.022*s));
    let phase = s*p.x.x - r*(0.43 + 0.41*r) + 0.13*warp + 0.09*side;
    let branch = fract(phase + 0.5) - 0.5;
    let lateral = ridge(branch / (0.060 - 0.032*r)) *
        (1.0 - smoothstep(0.75,1.0,r)) * smoothstep(0.0,1.0,p.x.x);
    let twig = fract(r*6.0 - 1.35*abs(branch) + 0.22*warp + 0.5) - 0.5;
    let network = ridge(twig / 0.072) * smoothstep(0.0,0.09,r)
        * (1.0 - smoothstep(0.12,0.48,abs(branch))) * smoothstep(0.0,1.0,p.x.x);
    let strand = ridge((fract(side*2.5 + 0.035*warp + 0.5)-0.5)/0.23);
    let veins = (1.0-roundness)*p.x.y;
    let branch_strength = veins*(1.0-axial);
    let relief = max(veins*rib.x, branch_strength*(0.94*lateral.x + 0.49*network.x))
        + 0.18*axial*strand.x;

    let cells = tissue(uv*p.y.x + 31.0) * p.y.y * smoothstep(0.0,1.0,p.y.x);
    let grain = cells*resolve;
    let mottle = tissue(uv*p.y.w + 7.0).x * smoothstep(0.0,1.0,p.y.w);
    let slopes = 1.54 * vec2f(branch_strength * lateral.y,
        veins*rib.y + branch_strength*network.y*0.45 + axial*strand.y*0.34);
    let cup = vec2f(0.18*(s-0.5), side*(0.09 + 0.45*camber + 0.53*roundness));
    let normal = normalize(vec3f(cup + slopes + cells.yz*0.36, 1.0));
    let resolved = normalize(vec3f(cup + slopes + grain.yz*0.36, 1.0));

    let edge = max(s,r);
    let margin = smoothstep(-0.001,0.001,edge-1.0+p.y.z) * min(1.0,p.y.z*512.0);
    // A coloured band may cover half the leaf. Only its outer lip is papery.
    let thin = smoothstep(0.96-0.35*p.y.z,1.0,edge)*(1.0-roundness);
    let depth = p.x.z * (1.0 - 0.24*thin + 1.80*relief + 0.23*warp + 0.06*grain.x);
    // The signed roughness variation also drives pigment. Keep the two
    // independent spatial fields separate through the mip integration.
    return TissueSample(vec4f(resolved.xy, relief, depth), vec3f(grain.x, 0.86*mottle + 0.42*warp*smoothstep(0.0,1.0,p.y.w), margin), normal);
}

fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    // Stratified quadrature of the SAME continuous field at every level.
    // Use all base texel centres through 32x32 footprints. Bound the cost of
    // larger footprints by spreading the strata over the whole texel.
    let count = min(32u, u32(512.0*footprint.x));
    var a = vec4f(0);
    var b = vec3f(0);
    var mean = vec3f(0);
    // A cell below Nyquist contributes variance, but no coherent tilt.
    let resolve = 1.0 - smoothstep(0.35,1.0,footprint.x*p.y.x);
    for (var y=0u; y<count; y++) {
        for (var x=0u; x<count; x++) {
            let offset = (vec2f(f32(x),f32(y)) + 0.5)/f32(count) - 0.5;
            let sample = tissue_sample(uv + offset*footprint, p, resolve);
            a += sample.shape;
            b += sample.surface;
            mean += sample.normal;
        }
    }
    a /= f32(count*count);
    b /= f32(count*count);
    mean /= f32(count*count);
    // E[|n|²] - |E[n]|² for unit normals. Store variance at 8x for
    // small cuticle slopes, and compress unbounded optical depth reversibly.
    let variance = max(0.0, 1.0 - dot(mean,mean));
    let centre = 128.0/255.0;
    return SurfacePair(vec4f(centre + 0.49*a.xy, a.z, a.w/(1.0+a.w)),
        vec4f(centre + 0.49*b.xy, b.z, 8.0*variance));
}
