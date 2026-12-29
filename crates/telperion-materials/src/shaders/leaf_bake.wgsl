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

// A place on the blade seen from its nearest main vein: `Ray` in the core's
// margin.rs, which says what each of these is.
struct Ray {
    along: f32, across: f32, axis: vec2f, grown: f32, inner: vec2f,
    out: f32, turn: f32, place: f32, apart: f32, vein: f32,
}

fn stalk(p: BakeInputs) -> f32 {
    return 0.085 + below(p);
}

fn below(p: BakeInputs) -> f32 {
    return mix(0.15*(1.0-p.margin.x),p.veins.z-0.085,min(1.0,10.0*p.veins.z));
}

// How far a palmate base has turned from the knob at the stalk into lobes
// behind it.
fn turned(p: BakeInputs) -> f32 {
    return min(1.0,p.veins.z/0.03);
}

fn reach(i: f32, p: BakeInputs) -> f32 {
    return (0.91 - 0.038*abs(i) - 0.033*i*i + 0.008*i) * ((0.915-below(p))/0.915);
}

// Along and across a vein that runs along `axis` and reaches `end`.
fn from_vein(q: vec2f, axis: vec2f, end: f32) -> vec2f {
    return vec2f(dot(q,axis)/end,q.y*axis.x-q.x*axis.y);
}

// Axis, signed transverse distance and the rotation keep the vein bevel and
// teeth aligned on each of the rays.
fn ray_frame(s: f32, side: f32, p: BakeInputs) -> Ray {
    let x = s-stalk(p);
    let sway = mix(x,max(x,0.0),turned(p));
    let held = (0.915-below(p))/(0.915-0.15*(1.0-p.margin.x));
    let y = side*0.61*held+0.011*sin(7.5*sway)+0.004*sin(17.0*sway+side);
    let pairs = 0.5*(p.veins.x-1.0);
    let last = ceil(pairs);
    let spread = min(3.0/max(pairs,0.01),1.67);
    let apart = 0.47*spread;
    let turn = atan2(y,x);
    let index = clamp(round(turn/apart),-last,last);
    let grown = select(1.0,pairs-(last-1.0),abs(index)==last && last>0.0);
    let angle = index*apart;
    let axis = vec2f(cos(angle),sin(angle));
    let near = from_vein(vec2f(x,y),axis,reach(index*spread,p));
    let next = index-select(1.0,-1.0,index<0.0);
    let inner = from_vein(vec2f(x,y),vec2f(cos(next*apart),sin(next*apart)),reach(next*spread,p));
    return Ray(near.x, near.y, axis, grown, inner,
        sqrt(x*x+y*y), turn, abs(turn)/apart, apart, abs(index));
}

// How far inside its edge a place lies on the blade that stands whole between
// the main veins.
fn web(side: f32, ray: Ray, teeth: f32, p: BakeInputs) -> f32 {
    let turn = abs(ray.turn);
    let end = reach(min(turn/0.47,3.0)*sign(ray.turn),p);
    let foot = stalk(p);
    let lobes = turned(p);
    let rest = mix(foot,max(foot,0.31),lobes);
    let rim = mix(rest,end,exp(-0.42*max(turn-1.41,0.0)/max(end-rest,0.05)));
    let behind = lobes*smoothstep(1.41,1.61,turn);
    let whole = 1.0-p.margin.x;
    let near = clamp(2.0*abs(ray.place-ray.vein)/clamp(4.0*whole,0.001,1.0),0.0,1.0);
    let x = mix(1.0,near,ray.grown);
    let point = pow(1.0-x,0.8);
    let rounded = sqrt(max(1.0-pow(x,2.6),0.0));
    let lobe = max(mix(point,rounded,p.veins.y),0.6*behind);
    let q = fract((0.57*ray.apart*p.margin.w+0.15*side)*(x-1.0)+0.7);
    let saw = min(q/0.7,(1.0-q)/0.3)*smoothstep(0.1,0.6,x);
    let edge = rim*mix(whole,1.0,lobe)*(1.0-0.13*teeth*saw);
    let bottom = 1.15*foot/max(-cos(turn),0.05);
    let low = edge*bottom/sqrt(edge*edge+bottom*bottom);
    let gap = sqrt(smoothstep(0.0,0.75,3.14159265-turn));
    return mix(edge,mix(foot-p.veins.z,low,gap),behind)-ray.out;
}

fn tooth(along: f32, across: f32, count: f32) -> f32 {
    let phase = fract(along*count - 1.9*across + 0.21*sin(19.0*along+across)+0.09*sin(45.0*along));
    return min(phase/0.86,(1.0-phase)/0.14) * smoothstep(0.0,1.0,count);
}

// How far the margin is cut, zero for a whole blade.
fn cut_blade(p: BakeInputs) -> f32 {
    let lobes = p.margin.x * min(1.0,p.profile.w);
    let teeth = p.margin.z * min(1.0,p.margin.w);
    return min(1.0,10.0*max(max(p.margin.y,max(lobes,teeth)),10.0*max(p.veins.z,p.veins.w)))*max(0.0,1.0-2.0*p.z.w);
}

// The blade's width at `s` before lobes and teeth, one at its widest.
fn blade_envelope(s: f32, p: BakeInputs) -> f32 {
    let width = profile(s,p);
    if (s >= p.veins.z) { return width; }
    let basal = basal_lobes(s,p);
    let left = max(0.0,1.0-width/basal.z);
    return mix(basal.x,width+basal.x*left*left,basal.y);
}

// Behind the stalk's end: how far from the midrib the two lobes hang lowest,
// how far up their round at `s` is, and the blade's width at the stalk's end.
fn basal_lobes(s: f32, p: BakeInputs) -> vec3f {
    let down = 1.0-s/p.veins.z;
    let top = profile(p.veins.z,p);
    return vec3f(min(0.35,0.5*top),sqrt(max(0.0,1.0-down*down)),top);
}

// How far out the notch between them reaches, behind the stalk's end.
fn notch(s: f32, p: BakeInputs) -> f32 {
    let basal = basal_lobes(s,p);
    return basal.x*mix(1.0-s/p.veins.z,1.0-basal.y,0.5);
}

fn profile(s: f32, p: BakeInputs) -> f32 {
    let widest = clamp(p.profile.x,0.05,0.95);
    let rise = max(0.0,sin(1.5707963*min(s/widest,(1.0-s)/(1.0-widest))));
    if (s >= widest && p.veins.w > LEAST_TIP) { return drawn_out(s,widest,p); }
    let width = pow(rise,select(p.profile.z,p.profile.y,s<widest));
    if (s >= widest || p.veins.z == 0.0) { return width; }
    // A base that grows back past the stalk grows broad with it, later the more
    // its leaf gains by it.
    let mean = 1.0/sqrt(1.0+1.5707963*vec3f(p.profile.yz,min(p.profile.y,0.5)));
    let gain = widest*(mean.z-mean.x)/mix(mean.y,mean.x,widest);
    return mix(width,pow(rise,min(p.profile.y,0.5)),min(1.0,p.veins.z/max(0.06,0.14*gain)));
}

// A shorter drip tip than this is none, as in the core.
const LEAST_TIP: f32 = 1e-6;

// The upper blade's width where its tip runs out: `drawn_out` in the core.
fn drawn_out(s: f32, widest: f32, p: BakeInputs) -> f32 {
    let closes = drip(p);
    let long = 1.0-closes;
    let left = max(0.0,1.0-(s-widest)/(closes-widest));
    let hollow = min(0.2,1.5*long);
    let blade = pow(max(0.0,sin(1.5707963*left)),p.profile.z)*left*(1.0+hollow)/(left+hollow);
    let point = min(0.2,min(min(30.0*long,1.5),0.12/long)*(1.0-s));
    return sqrt(blade*blade+point*point*(1.0-blade*blade));
}

// Where along the blade a drip tip begins.
fn drip(p: BakeInputs) -> f32 {
    let widest = clamp(p.profile.x,0.05,0.95);
    return max(1.0-p.veins.w,widest+0.25*(1.0-widest));
}

// How far out the mesh under a cut blade reaches: `half_width` in the
// core's outline.rs. A whole blade's coordinate is one at its own edge.
fn mesh_reach(s: f32, p: BakeInputs) -> f32 {
    let axial = min(1.0,1.07*blade_envelope(s,p) + 0.025);
    return mix(1.0,mix(axial,min(1.0,(4.6+5.4*p.veins.y)*(1.0-s)),p.margin.y),cut_blade(p));
}

// How far inside a ray's own edge a place along and across it lies.
fn ray_edge(at: vec2f, teeth: f32, p: BakeInputs) -> f32 {
    let a = clamp(at.x,0.0,1.0);
    let breadth = (0.047 + 0.106*sin(3.14159265*pow(a,0.85)))*(1.0-0.57*a);
    let bend = max(0.0,(at.x-0.75)/0.25);
    let taper = mix(min(1.0,3.3*(1.0-at.x)),sqrt(max(0.0,1.0-bend*bend)),p.veins.y);
    let saw = tooth(a,abs(at.y)*3.0,p.margin.w);
    return min(breadth*taper*(1.0-0.35*teeth*saw) - abs(at.y),at.x*0.25);
}

// Signed margin distance in blade coordinates, positive on the lamina.
// The rounded lobes meet a continuous axial spine. A smooth minimum
// rounds their sinuses, including where the petiole meets the blade.
fn boundary(s: f32, side: f32, ray: Ray, p: BakeInputs) -> f32 {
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
    // A crest may round to just past one, and a power of less than nought is none.
    let rounded = sqrt(1.0 - pow(max(1.0-wave,0.0),1.42)+0.006)-0.077;
    // A pointed lobe leans to the tip and runs straight to its point.
    let q = fract(n*(s-0.2*r+0.01*side));
    let pointed = pow(min(q/0.68,(1.0-q)/0.32),1.25);
    let crest = mix(rounded,pointed,1.0-p.veins.y);
    let tip = 1.0-smoothstep(0.80,0.98,s);
    let bulb = sqrt(max(0.0,1.0-pow(abs(2.0*s-1.0),2.0)));
    let contour = mix(envelope,bulb,0.72*lobes*p.veins.y);
    let width = contour*(1.0 - lobes*mix(0.15,0.84-0.88*crest,tip));
    // A drip tip has no teeth.
    var toothed = teeth;
    if (p.veins.w > LEAST_TIP) {
        let begins = drip(p);
        toothed *= 1.0-smoothstep(1.5*begins-0.5,begins,s);
    }
    var axial = width*(1.0-0.115*toothed*tooth(s,r,p.margin.w)) - r;
    if (s < p.veins.z) { axial = min(axial,r-notch(s,p)); }
    let whole = 1.0-p.margin.x;
    let own = teeth*max(0.0,1.0-5.0*whole);
    var finger = ray_edge(vec2f(ray.along,ray.across),own,p);
    if (ray.grown < 1.0) { finger = mix(ray_edge(ray.inner,own,p),finger,ray.grown); }
    finger -= 0.02*whole;
    let base = 0.102*(1.0-turned(p))-length(vec2f(s-0.102,0.55*side));
    var fingers = max(base,min(finger,s-0.055+0.012*sin(side*6.0)));
    // A neck no wider than a vein holds them on the stalk, whatever is cut.
    if (p.veins.z > 0.0) {
        let neck = min(s-p.veins.z,0.047)-0.61*r;
        fingers = max(fingers,min(neck,stalk(p)+0.047-s));
    }
    let palm = fingers + max(web(side,ray,teeth,p)-fingers,0.0)*min(1.0,50.0*whole);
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
    let ray = ray_frame(s,side,p);
    let fan = p.margin.y * max(0.0,1.0-2.0*roundness);
    let along = mix(s,ray.along,fan);
    let crosswise = mix(side + 0.009*sin(6.28*s),ray.across*4.0,fan);
    // The last pair of veins grows by degree.
    let rib = ridge(crosswise / (0.036 - 0.022*clamp(along,0.0,1.0))) * mix(1.0,ray.grown,fan);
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
    let axis = mix(vec2f(1,0),ray.axis,fan);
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
        share = covered(margin_field(1.0-boundary(uv.x,side,ray_frame(uv.x,side,p),p),p.z.w));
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
