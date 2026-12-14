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

// Distance to the bisector of the two closest cell centres, and its
// oriented slope. Jitter stays inside each cell, independent of bake size.
fn areole(q: vec2f) -> vec3f {
    var first = vec2f(4);
    var second = vec2f(4);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let offset = vec2f(f32(x), f32(y));
            let cell = floor(q) + offset;
            let jitter = vec2f(lattice(cell), lattice(cell + 173.0));
            let d = offset + 0.5 + 0.36*jitter - fract(q);
            if (dot(d,d) < dot(first,first)) {
                second = first;
                first = d;
            } else if (dot(d,d) < dot(second,second)) {
                second = d;
            }
        }
    }
    let axis = normalize(first-second);
    let wall = ridge(-dot(first+second,axis)/0.17);
    return vec3f(wall.x, wall.y*axis);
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
    let rib = ridge(side / mix(0.044,0.009,s));
    let phase = s*p.x.x - r*(0.60 + 0.55*r) + 0.16*warp + 0.13*side;
    let branch = fract(phase + 0.5) - 0.5;
    let lateral = ridge(branch / mix(0.073,0.022,r)) *
        (1.0 - smoothstep(0.82,1.0,r)) * smoothstep(0.0,1.0,p.x.x);
    let web = areole(vec2f(46.0*s, 14.0*side - 4.0*s) + 24.0 + 0.85*warp)
        * smoothstep(0.0,0.065,r) * smoothstep(0.0,1.0,p.x.x);
    let strand = ridge((fract(side*2.5 + 0.035*warp + 0.5)-0.5)/0.23);
    let veins = (1.0-roundness)*p.x.y;
    let branch_strength = veins*(1.0-axial);
    let relief = max(veins*rib.x, branch_strength*(0.88*lateral.x + 0.22*web.x))
        + 0.18*axial*strand.x;

    let cells = tissue(uv*p.y.x + 31.0) * p.y.y * smoothstep(0.0,1.0,p.y.x);
    let grain = cells*resolve;
    let mottle = tissue(uv*p.y.w + 7.0).x * smoothstep(0.0,1.0,p.y.w);
    let slopes = 1.65 * (vec2f(0.0, veins*rib.y + axial*strand.y*0.34)
        + branch_strength*(lateral.y*vec2f(1.0, -sign(side)*(0.18+0.35*r)) + 0.28*web.yz));
    let cup = vec2f(0.18*(s-0.5), side*(0.09 + 0.45*camber + 0.53*roundness));
    let normal = normalize(vec3f(cup + slopes + cells.yz*0.36, 1.0));
    let resolved = normalize(vec3f(cup + slopes + grain.yz*0.36, 1.0));

    let edge = max(s,r);
    let margin = smoothstep(-0.001,0.001,edge-1.0+p.y.z) * smoothstep(0.0,0.002,p.y.z);
    // A coloured band may cover half the leaf. Only its outer lip is papery.
    let thin = smoothstep(0.96-0.35*p.y.z,1.0,edge)*(1.0-roundness);
    let bundle = max(veins*rib.x, branch_strength*lateral.x);
    let blade = 1.04 - 0.34*thin + 0.29*warp + 0.35*grain.x;
    let needle = 0.56 + 0.65*sqrt(max(0.0,1.0-r*r)) - 0.22*s*s;
    let depth = p.x.z * (mix(blade,needle,axial) + 3.95*bundle + 0.84*branch_strength*web.x);
    // The signed roughness variation also drives pigment. Keep the two
    // independent spatial fields separate through the mip integration.
    return TissueSample(vec4f(resolved.xy, relief, depth), vec3f(grain.x, 0.83*mottle + 0.47*warp*smoothstep(0.0,1.0,p.y.w), margin), normal);
}

fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    // Stratified quadrature of the SAME continuous field at every level.
    // Resolve the fine cell walls at roughly two samples per 0.004 UV.
    // Even a texel smaller than one stratum gets its centre sampled.
    let count = clamp(u32(round(footprint.x/0.002)), 1u, 32u);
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
