fn tangent(p: Point) -> vec3<f32> {
    return cross(p.normal, p.binormal);
}

fn hermite(a: Point, b: Point, t: f32) -> Point {
    if (t == 0.0) { return a; }
    let length = distance(a.centre, b.centre);
    let ta = tangent(a) * length;
    let tb = tangent(b) * length;
    let t2 = t * t;
    let t3 = t2 * t;
    var p: Point;
    p.centre = a.centre * (2.0 * t3 - 3.0 * t2 + 1.0) + ta * (t3 - 2.0 * t2 + t)
        + b.centre * (3.0 * t2 - 2.0 * t3) + tb * (t3 - t2);
    let along = a.centre * (6.0 * t2 - 6.0 * t) + ta * (3.0 * t2 - 4.0 * t + 1.0)
        + b.centre * (6.0 * t - 6.0 * t2) + tb * (3.0 * t2 - 2.0 * t);
    let direction = normalize(along);
    let mixed = mix(a.normal, b.normal, t);
    p.normal = normalize(mixed - direction * dot(mixed, direction));
    p.binormal = cross(direction, p.normal);
    p.radius = a.radius + (b.radius - a.radius) * t;
    p.along = a.along + (b.along - a.along) * t;
    p.sky_vis = a.sky_vis + (b.sky_vis - a.sky_vis) * t;
    return p;
}

// A common derivative at both copies of an interior station.
fn node_slope(a:Point,p:Point,b:Point) -> f32 {
    let x=(p.radius-a.radius)/max(p.along-a.along,1e-9);
    let y=(b.radius-p.radius)/max(b.along-p.along,1e-9);
    if (x*y<=0.0) {return 0.0;}
    return 2.0*x*y/(x+y);
}

// Monotone Hermite interpolant in units of the secant. The end slopes
// in [0,2] cannot create an extremum between consecutive bud stations.
fn taper(a:Point, b:Point, sa:f32, sb:f32, t:f32) -> vec2f {
    let dr=b.radius-a.radius;
    if (abs(dr)<1e-9) {return vec2f(a.radius,0.0);}
    let d=dr/max(b.along-a.along,1e-9);
    let x=clamp(sa/d,0.0,2.0);
    let y=clamp(sb/d,0.0,2.0);
    let c=3.0-2.0*x-y;
    let h=x+y-2.0;
    return vec2f(a.radius+dr*t*(x+t*(c+t*h)),d*(x+t*(2.0*c+t*3.0*h)));
}

struct Socket {
    parent:Point,
    weight:f32,
    station:f32,
    step:f32,
}

fn socket_at(a:Point,b:Point,lo:Point,hi:Point,rho:f32) -> Socket {
    var result:Socket;
    let t=saturate((a.along-lo.along)/max(hi.along-lo.along,1e-9));
    var parent=hi;
    if (t<1.0) {parent=hermite(lo,hi,t);}
    let axis=tangent(parent);
    let dir=tangent(a)-axis*dot(tangent(a),axis);
    let sine=max(length(dir),1e-6);
    let d=a.centre-parent.centre;
    let delta=d-axis*dot(d,axis);
    let f=dot(delta,dir/sine);
    let x=(sqrt(max(parent.radius*parent.radius-dot(delta,delta)+f*f,0.0))-f)/sine;
    let len=max(distance(a.centre,b.centre),1e-8);
    let step_r=max(a.radius,1e-9)/sine;
    result.parent=parent;
    result.weight=smoothstep(2.0,5.0,rho)*smoothstep(0.16,0.48,sine)
        *(1.0-smoothstep(0.018,0.025,a.radius))*smoothstep(0.0,step_r,x)
        *smoothstep(step_r,2.0*step_r,len-x);
    result.station=x/len;
    result.step=step_r/len;
    return result;
}

// Merge the support landmarks into the existing chord-error grid.
fn next_mark(s:Socket, start:u32, n:u32) -> vec2f {
    if (s.weight>0.0) {
        for (var k=start;k<6u;k++) {
            let t=s.station+(f32(k)-2.0)*0.4*s.step;
            if (t<=0.0 || t>=1.0 || abs(t*f32(n)-round(t*f32(n)))<=1e-4) {continue;}
            return vec2f(t,f32(k+1u));
        }
    }
    return vec2f(1.0,6.0);
}

fn socket_weld(s:Socket, p:Point, pos:vec3f, n:vec3f, grain_rate:f32, depth:f32, fluting:f32,
               chart:ptr<function,vec3f>) -> array<vec3f,2> {
    let b=s.parent;
    let axis=tangent(b);
    let d=pos-b.centre;
    let v=d-axis*dot(d,axis);
    let len=length(v);
    if (len<1e-8) {return array(pos,n);}
    let radial=v/len;
    let around=cross(axis,radial);
    let load=0.20*smoothstep(0.014,0.075,b.radius)
        +0.36*smoothstep(0.0,0.04,depth)*smoothstep(0.01,0.04,b.radius);
    let oval=inverseSqrt(1.0+load*around.y*around.y);
    let along=b.along+dot(d,axis);
    let theta=atan2(dot(radial,b.binormal),dot(radial,b.normal));
    // Match the non-site component of eval_cambial_profile on the bearer.
    let amp=depth*(1.0-fluting)*smoothstep(0.028,0.115,b.radius);
    let phase=5.0*(theta+along*grain_rate);
    let profile=1.0+amp*cos(phase);
    let angular=-5.0*amp*sin(phase);
    let h=(len-b.radius*oval*profile)/max(p.radius,1e-9);
    let w=s.weight*(1.0-smoothstep(0.0,1.0,abs(h)));
    if (w<=0.0) {return array(pos,n);}
    let turn=load*around.y*radial.y*oval*oval+angular/profile;
    let wall=normalize(radial-around*turn-axis*(b.radius*oval*angular*grain_rate));
    let shoulder=n-wall*dot(n,wall);
    var z:Contact;
    z.parent=vec3f(along,theta+along*grain_rate,b.radius*oval*profile);
    z.support=s.weight;
    z.blend=w;
    z.return_at=abs(h);
    *chart=contact_charts(*chart,z);
    return array(pos+shoulder*(0.20*p.radius*w)-wall*(0.7*h*p.radius*w),normalize(mix(n,wall,w)));
}

fn tip_length(p:Point, prev:Point, rho:f32) -> f32 {
    return min(3.0*p.radius,0.6*distance(p.centre,prev.centre))*smoothstep(2.0,4.0,rho);
}

fn tip_bands(rho:f32) -> u32 {
    return min(32u,u32(ceil(1.5*sqrt(rho))));
}

// A tapered bud. Cubic in cos(a), with a small round pole and a
// horizontal radius derivative where the last internode meets the bud.
fn tip_profile(r:f32, len:f32, k:u32, bands:u32) -> vec3f {
    let a=0.25*TAU*f32(k)/f32(bands);
    let s = sin(a);
    let c = cos(a);
    let taper = 0.72 * c * c;
    return vec3f(len * (1.0 - s), r * c * (0.28 + taper),
        -r * s * (0.28 + 3.0 * taper) / (len * c));
}
