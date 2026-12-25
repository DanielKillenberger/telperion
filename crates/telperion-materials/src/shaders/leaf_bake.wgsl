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

// A lobe-local frame. Axis, signed transverse distance and the rotation
// keep the vein bevel and teeth aligned on each of the seven rays.
fn ray_frame(s: f32, side: f32) -> vec4f {
    let x = s-0.085;
    let q = vec2f(x, side*0.61+0.011*sin(7.5*x)+0.004*sin(17.0*x+side));
    let index = clamp(round(atan2(q.y, max(0.00001,q.x))/0.47),-3.0,3.0);
    let angle = index*0.47;
    let axis = vec2f(cos(angle),sin(angle));
    let reach = 0.91 - 0.038*abs(index) - 0.033*index*index + 0.008*index;
    return vec4f(dot(q,axis)/reach, dot(q,vec2f(-axis.y,axis.x)), axis);
}

fn tooth(along: f32, across: f32, count: f32) -> f32 {
    let phase = fract(along*count - 1.9*across + 0.21*sin(19.0*along+across)+0.09*sin(45.0*along));
    return min(phase/0.86,(1.0-phase)/0.14) * smoothstep(0.0,1.0,count);
}

// How far the margin is cut, zero for a whole blade.
fn cut_blade(p: BakeInputs) -> f32 {
    let lobes = p.margin.x * min(1.0,p.profile.w);
    let teeth = p.margin.z * min(1.0,p.margin.w);
    return min(1.0,10.0*max(p.margin.y,max(lobes,teeth)))*max(0.0,1.0-2.0*p.z.w);
}

// The blade's width at `s` before lobes and teeth, one at its widest.
fn blade_envelope(s: f32, p: BakeInputs) -> f32 {
    let widest = clamp(p.profile.x,0.05,0.95);
    let t = min(s/widest,(1.0-s)/(1.0-widest));
    return pow(max(0.0,sin(1.5707963*t)),select(p.profile.z,p.profile.y,s<widest));
}

// How far out the mesh under a cut blade reaches: `half_width` in the
// core's outline.rs. A whole blade's coordinate is one at its own edge.
fn mesh_reach(s: f32, p: BakeInputs) -> f32 {
    let axial = min(1.0,1.07*blade_envelope(s,p) + 0.025);
    return mix(1.0,mix(axial,min(1.0,4.6*(1.0-s)),p.margin.y),cut_blade(p));
}

// Signed margin distance in blade coordinates, positive on the lamina.
// The rounded lobes meet a continuous axial spine. A smooth minimum
// rounds their sinuses, including where the petiole meets the blade.
fn boundary(s: f32, side: f32, ray: vec4f, p: BakeInputs) -> f32 {
    let n = p.profile.w;
    let lobes = p.margin.x * min(1.0,n);
    let fan = p.margin.y;
    let teeth = p.margin.z * min(1.0,p.margin.w);
    let carrier = cut_blade(p);
    let r = abs(side);
    if (carrier == 0.0) { return 1.0-max(s,r); }
    let envelope = blade_envelope(s,p);
    let phase = n*(s - 0.04*r + 0.015*sin(10.0*s+side) + 0.014*side) - 0.5;
    let wave = 0.5 + 0.5*cos(6.2831853*phase);
    // A circular flank around each crest, with a narrow fillet at the sinus.
    let rounded = sqrt(1.0 - pow(1.0-wave,1.42)+0.006)-0.077;
    let tip = 1.0-smoothstep(0.80,0.98,s);
    let bulb = sqrt(max(0.0,1.0-pow(abs(2.0*s-1.0),2.0)));
    let contour = mix(envelope,bulb,0.72*lobes);
    let width = contour*(1.0 - lobes*mix(0.15,0.84-0.88*rounded,tip));
    let axial = width*(1.0-0.115*teeth*tooth(s,r,p.margin.w)) - r;
    let a = clamp(ray.x,0.0,1.0);
    let breadth = (0.047 + 0.106*sin(3.14159265*pow(a,0.85)))*(1.0-0.57*a);
    let taper = min(1.0,3.3*(1.0-ray.x));
    let saw = tooth(a,abs(ray.y)*3.0,p.margin.w);
    let finger = breadth*taper*(1.0-0.35*teeth*saw) - abs(ray.y);
    let base = 0.102-length(vec2f(s-0.102,0.55*side));
    let palm = max(base,min(finger,min(ray.x*0.25,s-0.055+0.012*sin(side*6.0))));
    return mix(1.0-max(s,r),mix(axial, 3.0*palm,fan),carrier);
}

// Signed distance around 0.5. Companding retains sub-texel
// precision at the edge and the authored margin width further in.
fn margin_field(edge: f32, roundness: f32) -> f32 {
    let distance = 1.0-edge + 0.1*smoothstep(0.0,0.5,roundness);
    return 0.5 + 0.5*distance/(abs(distance)+0.025);
}

fn covered(field: f32) -> f32 {
    return smoothstep(0.48,0.52,field);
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
    let ray = ray_frame(s,side);
    let fan = p.margin.y * max(0.0,1.0-2.0*roundness);
    let along = mix(s,ray.x,fan);
    let crosswise = mix(side + 0.009*sin(6.28*s),ray.y*4.0,fan);
    let rib = ridge(crosswise / (0.036 - 0.022*clamp(along,0.0,1.0)));
    let phase = along*p.x.x - abs(crosswise)*(0.85 + 0.36*abs(crosswise)) + 0.19*warp + 0.14*side;
    let branch = fract(phase + 0.5) - 0.5;
    let lateral = ridge(branch / (0.052 - 0.027*r)) *
        (1.0 - smoothstep(0.75,1.0,r)) * smoothstep(0.0,1.0,p.x.x);
    let twig = fract(abs(crosswise)*8.0 - 1.35*abs(branch) + 0.22*warp + 0.5) - 0.5;
    let network = ridge(twig / 0.072) * smoothstep(0.0,0.09,abs(crosswise))
        * (1.0 - smoothstep(0.12,0.48,abs(branch))) * smoothstep(0.0,1.0,p.x.x);
    let strand = ridge((fract(side*2.5 + 0.035*warp + 0.5)-0.5)/0.23);
    let veins = (1.0-roundness)*p.x.y;
    let branch_strength = veins*(1.0-axial);
    let relief = max(veins*rib.x, branch_strength*(0.72*lateral.x + 0.32*network.x))
        + 0.18*axial*strand.x;

    let cells = tissue(uv*p.y.x + 31.0) * p.y.y * smoothstep(0.0,1.0,p.y.x);
    let grain = cells*resolve;
    let mottle = tissue(uv*p.y.w + 7.0).x * smoothstep(0.0,1.0,p.y.w);
    // The broad pillow has zero slope at the vein and at the
    // centre of the cell, opposite slopes on the two flanks.
    let pillow = -0.25 * branch_strength * sin(6.2831853*branch)
        * (1.0+0.32*warp+0.16*cos(6.2831853*twig));
    let bevel = 1.18 * vec2f(branch_strength * lateral.y + pillow,
        veins*rib.y + branch_strength*network.y*0.45 + axial*strand.y*0.34);
    let axis = mix(vec2f(1,0),ray.zw,fan);
    let slopes = axis*bevel.x + vec2f(-axis.y,axis.x)*bevel.y;
    let cup = vec2f(0.18*(s-0.5), side*(0.09 + 0.45*camber + 0.53*roundness));
    let normal = normalize(vec3f(cup + slopes + cells.yz*0.19, 1.0));
    let resolved = normalize(vec3f(cup + slopes + grain.yz*0.19, 1.0));

    let edge = 1.0-boundary(s,side,ray,p);
    let margin = margin_field(edge,roundness);
    // A coloured band may cover half the leaf. Only its outer lip is papery.
    let thin = smoothstep(0.96-0.35*p.y.z,1.0,edge)*(1.0-roundness);
    let depth = p.x.z * (1.0 - 0.24*thin + 6.0 * relief + 0.23*warp + 0.06*cells.x);
    // The signed roughness variation also drives pigment. Keep the two
    // independent spatial fields separate through the mip integration.
    return TissueSample(vec4f(resolved.xy, relief, exp(-depth)), vec3f(grain.x, 0.94*mottle + (0.51*warp + 0.29*tissue(uv*p.y.w*4.1 + 19.0).x)*smoothstep(0.0,1.0,p.y.w), margin), normal);
}

fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    // Stratified quadrature of the SAME continuous field at every level.
    // Use all base texel centres through 32x32 footprints. Bound the cost of
    // larger footprints by spreading the strata over the whole texel.
    let count = clamp(u32(1024.0*footprint.x),1u,32u);
    var a = vec4f(0);
    var b = vec3f(0);
    var mean = vec3f(0);
    var meshed = vec2f(0);
    // A cell below Nyquist contributes variance, but no coherent tilt.
    let resolve = 1.0 - smoothstep(0.35,1.0,footprint.x*p.y.x);
    for (var y=0u; y<count; y++) {
        for (var x=0u; x<count; x++) {
            let offset = (vec2f(f32(x),f32(y)) + 0.5)/f32(count) - 0.5;
            let sample = tissue_sample(uv + offset*footprint, p, resolve);
            a += sample.shape;
            b += sample.surface;
            mean += sample.normal;
            let at = uv + offset*footprint;
            if (abs(2.0*at.y-1.0) <= mesh_reach(at.x,p)) {
                meshed += vec2f(covered(sample.surface.z),1.0);
            }
        }
    }
    a /= f32(count*count);
    b /= f32(count*count);
    mean /= f32(count*count);
    // Wide footprints integrate the covered fraction. Averaging signed
    // distances alone erases fine fingers in the crown. The mesh cuts the
    // leaf too, so the share is of what the mesh draws: past it, the nearest
    // point it does draw.
    var share = meshed.x/max(meshed.y,1.0);
    if (meshed.y == 0.0) {
        let side = clamp(2.0*uv.y-1.0,-mesh_reach(uv.x,p),mesh_reach(uv.x,p));
        share = covered(margin_field(1.0-boundary(uv.x,side,ray_frame(uv.x,side),p),p.z.w));
    }
    b.z = mix(b.z,share,smoothstep(0.01,0.04,footprint.x));
    // E[|n|²] - |E[n]|² for unit normals. Store variance at 8x for
    // small cuticle slopes, and compress unbounded optical depth reversibly.
    let variance = max(0.0, 1.0 - dot(mean,mean));
    let centre = 128.0/255.0;
    // Integrate transmitted energy, then encode the equivalent optical depth.
    let depth = -log(max(a.w,1.17549435e-38));
    return SurfacePair(vec4f(centre + 0.49*a.xy, a.z, depth/(1.0+depth)),
        vec4f(centre + 0.49*b.xy, b.z, 8.0*variance));
}
