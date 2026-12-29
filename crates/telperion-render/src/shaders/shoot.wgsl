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
        *smoothstep(3.2*step_r,4.2*step_r,len-x);
    result.station=x/len;
    result.step=step_r/len;
    return result;
}

// Merge the support landmarks into the existing chord-error grid.
fn next_mark(s:Socket, start:u32, n:u32, end:f32) -> vec2f {
    if (s.weight>0.0) {
        for (var k=start;k<11u;k++) {
            let t=s.station+(f32(k)-2.0)*0.4*s.step;
            if (t<=0.0 || t>=end || abs(t*f32(n)/end-round(t*f32(n)/end))<=1e-4) {continue;}
            return vec2f(t,f32(k+1u));
        }
    }
    return vec2f(1.0,11.0);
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
    let w=s.weight*(1.0-smoothstep(0.0,1.8,abs(h)));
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
    return array(pos+shoulder*(0.40*p.radius*w)-wall*(0.7*h*p.radius*w),normalize(mix(n,wall,w)));
}

fn contact_end(s:Socket) -> f32 {
    return select(0.0,s.station+3.2*s.step,s.weight>0.0);
}

// Free buds and forward continuations end at the seat. The sign chooses the profile,
// so changing the error budget cannot compress the neck into a disc.
// Both high bits mark an end that a cut left: a flat face.
fn tip_length(a:Point,b:Point,link:u32,start:f32) -> f32 {
    if ((link>>30u)==3u) {return 0.0;}
    if ((link&0x40000000u)!=0u) {return -0.65*b.radius;}
    let bud=(link&0x80000000u)!=0u;
    let clear=0.6*distance(a.centre,b.centre)*max(0.0,1.0-start);
    return select(-min(1.8*b.radius,clear),min(6.0*b.radius,clear),bud);
}

fn tip_bands(rho:f32,len:f32) -> u32 {
    if(len>0.0) {return clamp(u32(ceil(3.0*sqrt(rho))),9u,32u);}
    return clamp(u32(ceil(1.5*sqrt(rho))),6u,32u);
}

fn tip_profile(radius:f32,signed_len:f32,k:u32,bands:u32,reverse:bool) -> vec3f {
    let bud=signed_len>0.0;
    let len=abs(signed_len);
    if(reverse) {
        let a=0.25*TAU*f32(k)/f32(bands);
        return vec3f(-len*sin(a),cos(a),-sin(a)/(len*cos(a)));
    }
    let split=bands/3u;
    let gain=smoothstep(2.0,5.0,len/radius);
    let width=select(0.70,1.0+0.08*gain,bud);
    let cap=select(0.15,1.0-0.7*gain,bud);
    let first=select(0u,2u*split,cap<1.0);
    if(k<first) {
        var u=f32(k)/f32(first);
        var m=vec4f(0.0,0.85,1.0,-0.30);
        if(bud) {
            u=f32(k%split)/f32(split);
            m=select(vec4f(0.4*gain,0.3*gain,1.0-0.26*gain,0.34*gain),
                     vec4f(0.0,0.4*gain,1.0,-0.26*gain),k<split);
        }
        return vec3f(len*(1.0-m.x-m.y*u),m.z+m.w*u*u*(3.0-2.0*u),
            m.w*6.0*u*(1.0-u)/(len*m.y));
    }
    let a=0.25*TAU*f32(k-first)/f32(bands-first);
    let height=cap*len;
    return vec3f(height*(1.0-sin(a)),width*cos(a),-width*sin(a)/(height*cos(a)));
}

fn shoot_strength(a:Point,b:Point,rho:f32) -> f32 {
    let r=max(a.radius,b.radius);
    return min(a.radius,b.radius)*smoothstep(2.0,16.0,rho)*(1.0-smoothstep(0.014,0.018,r));
}

fn shoot_sag(a:Point,b:Point,amp:f32) -> f32 {
    let x=125.0*abs(b.along-a.along);
    return amp*(31.0+0.2*x+0.004*x*x);
}

// Mirror shoot::shape. The envelope and its derivative vanish at both
// ends, including where the branch leaves its socket.
fn shoot_shape(a:Point,b:Point,t:f32,start:f32,end:f32,amp:f32,
        p:ptr<function,Point>,slope:ptr<function,f32>) -> vec2f {
    let ds=max(b.along-a.along,1e-9);
    let span=end-start;
    let u=(t-start)/span;
    let x=4.0*u*(1.0-u);
    let gain=amp*min(1.0/(span*span),4.0)*smoothstep(0.0,5.0*amp,span*ds);
    let w=gain*span*span*x*x;
    let dw=gain*span*8.0*x*(1.0-2.0*u)/ds;
    let lateral=a.normal*cos(a.along*53.0)+a.binormal*sin(a.along*53.0);
    (*p).centre+=lateral*(0.19*w);
    let axis=normalize(tangent(*p)+lateral*(0.19*dw));
    (*p).normal=normalize((*p).normal-axis*dot((*p).normal,axis));
    (*p).binormal=cross(axis,(*p).normal);
    return vec2f(w,dw);
}

// Mirror surface/twig_joint.rs: where the joints of a shoot stand and the ring
// of bark each raises.
const JOINT_STRAY:f32=0.36;

fn joint_place(k:u32) -> f32 {
    var h=k*0x9E3779B1u;
    h=(h^(h>>15u))*0x85EBCA77u;
    return f32(k)+JOINT_STRAY*(f32(h>>16u)/65536.0-0.5);
}

fn joint_half(radius:f32) -> f32 {
    return 0.0008+0.5*min(radius,0.004);
}

// The stretch of a span on which joints raise rings, and how far apart they
// stand; zero where none does.
struct Joints {
    lo:f32,
    hi:f32,
    apart:f32,
}

const EVERYWHERE:f32=1e9;

fn joints_on(a:Point,b:Point,start:f32,stop:f32,apart:f32) -> Joints {
    let ds=b.along-a.along;
    if (apart<=0.0 || ds>256.0*apart) {return Joints(0.0,0.0,0.0);}
    return Joints(select(-EVERYWHERE,a.along+start*ds,start>0.0),
        select(EVERYWHERE,a.along+stop*ds,stop<1.0),apart);
}

// The place on the span of the first of its joints' rings from number `from`
// on, and the number after it.
fn joint_mark(js:Joints,a:Point,b:Point,start:f32,n:u32,end:f32,from:u32) -> vec2f {
    if (js.apart<=0.0) {return vec2f(1.0,0.0);}
    let ds=max(b.along-a.along,1e-9);
    let clear=joint_half(max(a.radius,b.radius));
    let lo=max(js.lo,a.along-clear);
    let hi=min(js.hi,b.along+clear);
    let first=u32(max(ceil(lo/js.apart-0.5*JOINT_STRAY),0.0));
    for (var i=from;i<5u*260u;i++) {
        let at=joint_place(first+i/5u)*js.apart;
        if (at>hi) {break;}
        if (at<lo) {continue;}
        let share=saturate((at-a.along)/ds);
        let reach=joint_half(a.radius+(b.radius-a.radius)*share);
        let t=(at+(0.5*f32(i%5u)-1.0)*reach-a.along)/ds;
        let x=t*f32(n)/end;
        if (t<=max(start,0.0) || t>=end || abs(x-round(x))<=1e-4) {continue;}
        return vec2f(t,f32(i+1u));
    }
    return vec2f(1.0,0.0);
}

// How far the ring of the joint next to `p` stands out there, as far as its
// pixels show it, and how fast that grows along the shoot.
fn joint_rise(js:Joints,rho:f32,p:Point) -> vec2f {
    if (js.apart<=0.0 || rho<=2.0) {return vec2f();}
    let along=p.along;
    let k=round(along/js.apart);
    var at=joint_place(u32(max(k,0.0)))*js.apart;
    for (var d=-1.0;d<=1.0;d+=2.0) {
        let other=joint_place(u32(max(k+d,0.0)))*js.apart;
        if (abs(other-along)<abs(at-along)) {at=other;}
    }
    let r=p.radius;
    let reach=joint_half(r);
    let x=(along-at)/reach;
    let near=1.0-x*x;
    if (near<=0.0 || at-reach<js.lo || at+reach>js.hi) {return vec2f();}
    let high=0.2*r*(1.0-smoothstep(0.004,0.009,r))*smoothstep(2.0,8.0,rho);
    return high*near*vec2f(near,-4.0*x/reach);
}

// Width, logarithmic angular derivative and axial slope.
fn shoot_section(r:f32,along:f32,slope:f32,angle:f32,form:vec2f) -> vec3f {
    let a=2.0*angle+17.0*along;
    let b=3.0*angle-9.0*along;
    let f=0.032*cos(a)+0.016*sin(b);
    let width=r+form.x*f;
    return vec3f(width,form.x*(-0.064*sin(a)+0.048*cos(b))/width,
        slope+form.y*f-form.x*(0.544*sin(a)+0.144*cos(b)));
}

// Follow the actual terminal arc. Only the last fan uses the terminal
// frame so the encoded pole offset returns exactly to the leaf seat.
fn tip_point(a:Point,b:Point,sa:f32,sb:f32,tapered:bool,len:f32,k:u32,bands:u32,reverse:bool,
             slope:ptr<function,f32>,pole:ptr<function,f32>) -> Point {
    let tip=tip_profile(b.radius,len,k,bands,reverse);
    var p=b;
    if(!reverse && k+1u<bands) {
        let span=distance(a.centre,b.centre);
        let t=1.0-tip.x/span;
        p=hermite(a,b,t);
        var dr=sa+(sb-sa)*t;
        if(tapered) {
            let m=taper(a,b,sa,sb,t);
            p.radius=m.x;
            dr=m.y;
        }
        *slope=dr*tip.y+p.radius*tip.z*span/max(b.along-a.along,1e-9);
    } else {
        p.centre-=tangent(b)*tip.x;
        p.along-=tip.x;
        *slope=b.radius*tip.z;
    }
    p.radius*=tip.y;
    if(k+1u==bands){*pole=select(tip.x,tip.x-len,reverse);}
    return p;
}
