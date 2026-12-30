// One more point than segment per run makes the link directory index
// independent of both page placement and simplification.
struct ShootPlan {
    socket:Socket,
    pieces:u32,
    extra:u32,
    bands:u32,
    cap:u32,
    amp:f32,
    len:f32,
    reverse:bool,
    stop:f32,
    // The shoot's joints, those on this span, and whether its two ends show
    // them: the run's own do not.
    whole:Joints,
    joints:Joints,
    ends:vec2<bool>,
    rho:vec2f,
}

// The joints of the run that holds segment `local`, whose segments follow one
// another point by point.
fn run_joints(job:CurveJob,local:u32,tail:u32,law:JointLaw) -> Joints {
    var head=local;
    while (head>0u && job_segment(job,head-1u).p0+1u==job_segment(job,head).p0) {head--;}
    var to=local+1u;
    while (to<job.seg_count && job_segment(job,to-1u).p0+1u==job_segment(job,to).p0) {to++;}
    let foot=job_segment(job,head).p0;
    let end=job_segment(job,to-1u).p0+1u;
    let links=tail+points[tail+2u]*POINT_WORDS;
    let link=points[links+(foot-job_segment(job,0u).p0-head)];
    return joints_of(law,bitcast<f32>(points[foot*POINT_WORDS+4u]),
        bitcast<f32>(points[end*POINT_WORDS+4u]),link>>30u!=3u);
}

fn shoot_plan(job:CurveJob, local:u32, seg:CurveSegment, a:Point,b:Point,
              rho0:f32,rho1:f32,scale:f32) -> ShootPlan {
    var plan:ShootPlan;
    plan.pieces=1u;
    plan.stop=1.0;
    plan.bands=1u;
    let first=local==0u || job_segment(job,local-1u).p0+1u!=seg.p0;
    let last=local+1u==job.seg_count || job_segment(job,local+1u).p0!=seg.p0+1u;
    if ((first && rho0>2.0) || last) {
        let base=job_segment(job,0u).p0;
        let tail=(job_segment(job,job.seg_count-1u).p0+2u)*POINT_WORDS;
        let links=tail+points[tail+2u]*POINT_WORDS;
        let link=points[links+(seg.p0-base-local)];
        if (first && (link&0x3fffffffu)!=0u && rho0>2.0 && scale>0.5) {
            let hi=base+(link&0x3fffffffu);
            plan.socket=socket_at(a,b,load_point(hi-1u),load_point(hi),rho0);
            plan.socket.weight*=smoothstep(0.5,1.0,scale);
        }
        if (last) {plan.cap=1u;}
        if (last && rho1>2.0) {
            let len=tip_length(a,b,link,contact_end(plan.socket));
            if (abs(len)>=1e-8) {
                plan.len=len;
                plan.bands=tip_bands(rho1,len);
                plan.reverse=(link&0x40000000u)!=0u;
                plan.stop=1.0-select(abs(len),0.0,plan.reverse)/max(distance(a.centre,b.centre),1e-9);
            }
        }
    }
    if (max(rho0,rho1)>2.0) {
        // Endpoint bounds on the linearly varying second derivative.
        let chord=b.centre-a.centre;
        let ta=tangent(a)*length(chord);
        let tb=tangent(b)*length(chord);
        let bend=max(length(3.0*chord-2.0*ta-tb),length(3.0*chord-ta-2.0*tb));
        let ppm=max(rho0/max(a.radius,1e-9),rho1/max(b.radius,1e-9));
        if ((seg.flags&FLAG_TRUNK)==0u) {
            plan.amp=shoot_strength(a,b,min(rho0,rho1));
            let tail=(job_segment(job,job.seg_count-1u).p0+2u)*POINT_WORDS;
            let law=JointLaw(bitcast<f32>(points[tail+3u]),bitcast<f32>(points[tail+4u]),
                bitcast<f32>(points[tail+5u]),bitcast<f32>(points[tail+6u]),
                bitcast<f32>(points[tail+7u]));
            if (law.high>0.0 && min(a.radius,b.radius)<0.018) {
                plan.whole=run_joints(job,local,tail,law);
                plan.joints=joints_on(plan.whole,a,b,contact_end(plan.socket),plan.stop,max(rho0,rho1));
                plan.ends=vec2(!first,!last);
            }
            plan.rho=vec2f(rho0,rho1);
        }
        let sag=bend+3.0*abs(a.radius-b.radius)+0.5*shoot_sag(a,b,plan.amp);
        plan.pieces=clamp(u32(ceil(sqrt(sag*ppm))),1u,256u);
    }
    plan.extra=plan.pieces-1u;
    let start=contact_end(plan.socket);
    var node=joint_mark(plan.joints,a,b,start,plan.pieces,plan.stop,0u);
    while (node.x<1.0) {
        plan.extra++;
        node=joint_mark(plan.joints,a,b,max(start,node.x),plan.pieces,plan.stop,u32(node.y));
    }
    if (plan.socket.weight>0.0) {
        var mark=next_mark(plan.socket,0u,plan.pieces,plan.stop);
        while (mark.x<1.0) {
            plan.extra++;
            mark=next_mark(plan.socket,u32(mark.y),plan.pieces,plan.stop);
        }
    }
    return plan;
}

// Smooth shoots have no relief sites, fluting, buttress or root load.
// Preserve the same gravity oval and surface derivatives as the mature path.
fn shoot_ring(p:Point, slope:f32, lean:vec2f, form:vec2f, sides:u32, socket:Socket, tree:ForestTreeGpu,
              start:u32, id:u32, limb:u32, clear:bool) {
    let match_r=tube_radius_match(sides);
    let rate=TAU*MAX_SPIRAL_TURNS*tree.curve_shape.y*tree.curve_shape.w;
    let load=0.20*smoothstep(0.014,0.075,p.radius)
        +0.36*smoothstep(0.0,0.04,tree.curve_shape.z)*smoothstep(0.01,0.04,p.radius);
    let frame=ortho_frame(p,tangent(p));
    ring_maturity=0.0;
    for(var k=emit_lane;k<sides;k+=emit_lanes) {
        let angle=TAU*f32(k)/f32(sides);
        let rad=frame[0]*cos(angle)+frame[1]*sin(angle);
        let around=frame[1]*cos(angle)-frame[0]*sin(angle);
        let oval=inverseSqrt(1.0+load*around.y*around.y);
        var f=vec3f(p.radius,0.0,slope);
        if(form.x>0.0) {f=shoot_section(p.radius,p.along,slope,angle,form);}
        let r=f.x*match_r;
        let turn=load*around.y*rad.y*oval*oval+f.y;
        let n=normalize(rad-around*turn-frame[2]*(f.z*oval+joint_leaning(lean,angle,turn)));
        let pos=p.centre+rad*(r*oval);
        var chart=vec3f(p.along,angle+rate*p.along,r*oval);
        var v=array(pos,n);
        if (socket.weight>0.0) {v=socket_weld(socket,p,pos,n,rate,tree.curve_shape.z,tree.curve_shape.x,&chart);}
        write_vertex(start+k,v[0],v[1],chart.x,chart.y,chart.z,clear,id,limb,p.sky_vis);
    }
}

fn emit_shoot(plan:ShootPlan, a:Point,b:Point,sa:f32,sb:f32,s0:u32,s1:u32,
              scale:f32,tree:ForestTreeGpu,
              v_dst:u32,i_dst:u32,id:u32,limb:u32,clear:bool) {
    var v=v_dst;
    var idx=i_dst;
    var prev=0u;
    var j=0u;
    var mark=next_mark(plan.socket,0u,plan.pieces,plan.stop);
    let start=contact_end(plan.socket);
    var node=joint_mark(plan.joints,a,b,start,plan.pieces,plan.stop,0u);
    let end=1u+plan.extra;
    for(var i=0u;i<end+plan.bands;i++) {
        var socket:Socket;
        var form=vec2f(0.0);
        var sides=s1;
        var p=b;
        var slope=sb;
        var up=vec3f(0.0);
        if (i<end) {
            var t=plan.stop*f32(j)/f32(plan.pieces);
            if (mark.x<t) {
                t=mark.x;
                mark=next_mark(plan.socket,u32(mark.y),plan.pieces,plan.stop);
            } else if (node.x<t) {
                t=node.x;
                node=joint_mark(plan.joints,a,b,max(start,node.x),plan.pieces,plan.stop,u32(node.y));
            } else {j++;}
            sides=select(max(s0,s1),s0,i==0u);
            p=hermite(a,b,t);
            slope=sa;
            if (i>0u) {
                let m=taper(a,b,sa/scale,sb/scale,t);
                p.radius=m.x;
                slope=m.y;
                if(t<=start) {socket=plan.socket;}
                else if(plan.amp>0.0) {form=shoot_shape(a,b,t,start,plan.stop,plan.amp,&p,&slope);}
                if(t>start) {
                    up=joint_raise(plan.joints,mix(plan.rho.x,plan.rho.y,t),scale,&p);
                    slope+=up.x;
                }
                slope*=scale;
            } else if (plan.ends.x) {
                // A point between two spans is shaped the same from both.
                up=joint_raise(plan.whole,plan.rho.x,scale,&p);
                slope+=scale*up.x;
            }
        } else if(plan.bands==1u) {
            if (plan.ends.y) {
                up=joint_raise(plan.whole,plan.rho.y,scale,&p);
                slope+=scale*up.x;
            }
        } else {
            var pole=0.0;
            p=tip_point(a,b,sa/scale,sb/scale,true,plan.len,i-end,plan.bands,plan.reverse,&slope,&pole);
            slope*=scale;
        }
        p.radius*=scale;
        if (i>0u || a.radius<=0.025) {
            shoot_ring(p,slope,up.yz,form*scale,sides,socket,tree,v,id,limb,clear);
        }
        if (prev!=0u) {
            emit_zipper(idx,v-prev,prev,v,sides);
            idx+=3u*(prev+sides);
        }
        v+=sides;
        prev=sides;
    }
    if (plan.cap!=0u && emit_lane==0u) {
        let extension=select(0.0,-plan.len,plan.reverse);
        write_vertex(v,b.centre+tangent(b)*extension,tangent(b),b.along+extension,0.0,b.radius*scale,clear,id,limb,b.sky_vis);
        for(var k=0u;k<s1;k++) {
            out_indices[idx+3u*k]=v;
            out_indices[idx+3u*k+1u]=v-s1+k;
            out_indices[idx+3u*k+2u]=v-s1+(k+1u)%s1;
        }
    }
}
