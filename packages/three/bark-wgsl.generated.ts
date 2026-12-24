/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const BARK = `struct Baa{ab:vec3f,
ac:vec3f,
ad:f32,
ae:f32,
af:f32,
}
struct Bag{ah:f32,
ai:f32,
aj:f32,
ak:vec3f,
al:vec3f,
}
struct Bam{an:vec4f,
ao:vec4f,
ap:vec4f,
aq:vec4f,
ar:vec4f,
as_:vec4f,
at:vec4f,
au:vec4f,
av:vec4f,
aw:vec4f,
ax:vec4f,
ay:vec4f,
az:vec4f,
ba:vec4f,
bb:vec4f,
bc:vec4f,
bd:vec4f,
be:vec4f,
bf:vec4f,
bg:vec4f,
bh:vec4f,
bi:vec4f,
bj:vec4<u32>,
bk:vec4f,
bl:vec4f,
bm:vec4f,
bn:vec4f,
bo:vec4f,
bp:vec4f,
bq:vec4f,
}
struct Bbr{bs:vec3f,
bt:vec3f,
bu:vec3f,
bv:vec4f,
bw:vec3f,
}
struct Bbx{by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec3f,
cc:vec2f,
cd:vec2f,
ce:vec4f,
cf:vec4f,
cg:vec4f,
}
struct Bch{ci:vec3f,
cj:f32,
ck:f32,
cl:vec4f,
}
struct Bcm{cn:Bch,
co:vec3f,
cp:f32,
cq:f32,
cr:f32,
cs:f32,
ct:f32,
cu:f32,
cv:vec4f,
cw:f32,
cx:vec4f,
cy:f32,
}
struct Bcz{da:vec3f,
db:vec4f,
dc:f32,
}
struct Bdd{de:f32,
df:f32,
dg:f32,
dh:vec3f,
di:f32,
}
struct Bdj{dk:vec3f,
dl:vec3f,
dm:f32,
dn:f32,
do_:vec3f,
dp:vec3f,
}
const b_dq:f32=1040f;const b_dr:f32=-1048f;const b_ds:f32=.8f;const b_dt:vec3f=vec3f(.86f,1f,.46f);const b_du:bool=false;const b_dv:vec2<i32>=vec2<i32>(1i,0i);const b_dw:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bam;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_dx(dy:vec2f)->f32{var q:vec3f;q=fract(vec3f(dy.x,dy.y,dy.x)*.1031f);let _e9=q;let _e10=q;let _e11=q;q=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=q.x;let _e22=q.y;let _e25=q.z;return fract((_e20+_e22)*_e25);}
fn b_ea(eb:vec2f)->f32{let ed=floor(eb);let ee=fract(eb);let ef=(ee*ee)*(vec2(3f)-(2f*ee));let _e10=b_dx(ed);let _e15=b_dx(ed+vec2f(1f,0f));let _e22=b_dx(ed+vec2f(0f,1f));let _e27=b_dx(ed+vec2f(1f,1f));return mix(mix(_e10,_e15,ef.x),mix(_e22,_e27,ef.x),ef.y);}
fn b_eg(eh:f32)->f32{return 1f-smoothstep(.5f,1f,eh);}
fn b_ej(ek:vec2f,el:vec2f)->f32{let _e7=b_eg(max(el.x,el.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_ea(ek);return .5f+((_e11-.5f)*_e7);}
fn b_ep(eq:vec2f)->f32{return smoothstep(.36f,.64f,eq.x*eq.x);}
fn b_es(et:f32,eu:f32)->f32{let ex=et/max(eu,.0001f);return(smoothstep(0f,.0001f,eu)*smoothstep(1f,2.5f,ex))*(.67f+(.33f*smoothstep(2.5f,20f,ex)));}
fn b_ey(ez:f32,fa:f32,fb:f32)->f32{let ff=smoothstep(.032f,.085f,fa)*smoothstep(.08f,.28f,ez);let fg=min(.003f+((.031f+(.021f*ff))*fb),.055f);let _e19=b_es(ez,fa);return(_e19*smoothstep(0f,.02f,fa))*fg;}
fn b_fh(fi:f32,fj:f32,fk:f32,fl:f32,fm:f32,fn_:f32)->f32{let fu=clamp((fi-fk)/max(fl,.000001f),0f,1f);let fv=(fu*fu)*(3f-(2f*fu));if(fm>0f){let fw=clamp((max(fj,0f)-fm)/max(fn_,.000001f),0f,1f);let fx=1f-((fw*fw)*(3f-(2f*fw)));return select(fx,fv*fx,fk>0f);}
return select(0f,fv,fk>0f);}
fn b_fy(fz:f32,ga:f32)->f32{return select(0f,1f-smoothstep(ga,max(2f*ga,.000001f),fz),ga>0f);}
fn b_gd(ge:f32,gf:f32)->f32{let gi=clamp(gf,0f,1f);let gj=max(ge,0f);let gk=max(.0066f,.45f*gj);let gl=max(.0066f*(.32f+(.75f*gi)),(.45f*gj)*(.04f+(1.03f*gi)));return gl/gk;}
fn b_gm(gn:f32)->vec2f{let gp=clamp(gn*12f,.36f,1.44f);return vec2f(gp,gp*1.3333334f);}
fn b_gq(gr:vec2f,gs:f32,gt:f32,gu:f32)->vec4f{let _e4=b_gm(gu);let ha=gr*gt;let hb=smoothstep(.08f,.28f,gt);let _e18=b_ea(vec2f(dot(ha,vec2f(.62f,-.48f)),(gs*.58f)+11.3f));let hc=_e18-.5f;let _e30=b_ea(vec2f(dot(ha,vec2f(-.44f,.66f))+7.1f,gs*.52f));let hd=_e30-.5f;let he=vec2f(.24f*hc,.22f*hd)*hb;let _e46=b_ea(vec2f(dot(ha,vec2f(5.1f,3.7f)),gs*2.3f));let hf=_e46-.5f;let hg=((ha/vec2(_e4.x))+vec2(.114f*hf))+vec2(he.x);let hh=((gs/_e4.y)+(.19f*hf))+he.y;let hi=.32f*(.36f/_e4.x);return vec4f(hg.x,hh+(hi*ha.y),hg.y+.37f,(hh-(hi*ha.x))+.57f);}
fn b_hj(hk:vec2f,hl:f32,hm:f32,hn:f32,ho:f32)->vec4f{var uv:vec4f;let _e5=b_gq(hk,hl,hm,hn);uv=_e5;let hu=clamp(ho,0f,1f)*smoothstep(.035f,.12f,hm);if(hu>.001f){let hv=hk*hm;let hw=dot(hv,vec2f(3.4f,-2.6f))+(hl*1.9f);let hx=dot(hv,vec2f(2.1f,3.1f))-(hl*1.35f);let hy=smoothstep(.28f,.92f,sin(hx)*sin((hw*.65f)+1.1f));let hz=((.105f*hu)*hy)*cos(hw);let ia=((-.072f*hu)*hy)*sin(hx);let ib=dot(hv,vec2f(-2.8f,3.6f))+(hl*1.15f);let ic=smoothstep(.42f,.96f,cos(ib)*sin((hl*2.4f)-(hw*.4f)));let id=((.068f*hu)*ic)*sin(ib);let _e74=uv;uv=_e74+vec4f(hz+id,ia,-(hz+id),ia);}
let _e80=uv;return _e80;}
fn b_ie(if_:vec2f,ig:vec2f)->vec3f{let ij=floor(if_);let ik=fract(if_);let _e4=b_dx(ij);let _e9=b_dx(ij+vec2f(1f,0f));let _e14=b_dx(ij+vec2f(0f,1f));let _e19=b_dx(ij+vec2f(1f,1f));let ip=(ik*ik)*(vec2(3f)-(2f*ik));let iq=(6f*ik)*(vec2(1f)-ik);let ir=mix(vec2f(_e4,_e14),vec2f(_e9,_e19),ip.x);let is=mix(ir.x,ir.y,ip.y);let it=iq*vec2f(mix(_e9-_e4,_e19-_e14,ip.y),ir.y-ir.x);let iu=ig*ig;let iv=vec2(1f)/(vec2(1f)+(.13461539f*iu));let iw=vec2(1f)/(vec2(1f)+(.41666666f*iu));return vec3f(.5f+(((is-.5f)*iv.x)*iv.y),(it*iw)*iv.yx);}
fn b_ix(iy:vec2f,iz:f32,ja:vec2f,jb:vec2f)->vec3f{var detail:vec3f;let jg=jb/vec2(iz);let jh=jg*vec2f(1.65f,.23f);let ji=ja*jh;let _e16=b_eg(.5f*max(ji.x,ji.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_ie(iy*jh,ji);detail=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let jl=ja*(2.7f*jg);let _e41=b_eg(.5f*max(jl.x,jl.y));if(_e41>0f){let _e47=b_ie(iy*(2.7f*jg),jl);let _e48=detail;detail=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let jo=jg*vec2f(13f,4f);let jp=ja*jo;let _e69=b_eg(max(jp.x,jp.y));if(_e69>0f){let jr=(iy*jo)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_ie(jr,jp);let _e80=detail;detail=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=detail;return _e93;}
fn b_jt(ju:vec2f,jv:vec2f,jw:f32,jx:f32,jy:f32,jz:vec2f)->vec3f{var out_v:vec3f=vec3(0f);let kg=jx*(1f-(.92f*jy));let kh=jz/vec2f(.36f,.48f);let ki=mix(vec2f(42f,290f),vec2f(225f,38f),kg)*kh;let kj=jv*ki;let _e29=b_eg(.85f*max(kj.x,kj.y));if(_e29>0f){let _e36=b_ie(ju*ki,kj);let _e42=b_eg(1.6f*max(kj.x,kj.y));let kn=_e36.x-.5f;let ko=mix(kn,(.19f-abs(kn))*1.4f,.55f*_e42);let kp=mix(1f,1.35f*clamp(-(kn)*6f,-1f,1f),.45f*_e42);let _e66=out_v;out_v=_e66+(_e29*vec3f(ko,(_e36.y*kp)*mix(.3f,.82f,kg),(_e36.z*kp)*mix(.72f,.26f,kg)));}
let kq=mix(vec2f(175f,620f),vec2f(620f,230f),kg)*kh;let kr=jv*kq;let _e96=b_eg(.95f*max(kr.x,kr.y));let ks=_e96*(1f-smoothstep(.00035f,.0014f,jw));if(ks>0f){let _e110=b_ie((ju*kq)+vec2f(7.3f,13.1f),kr);let _e111=out_v;out_v=_e111+(ks*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let ku=mix(vec2f(460f,1420f),vec2f(1480f,520f),kg)*kh;let kv=jv*ku;let _e140=b_eg(.95f*max(kv.x,kv.y));let kw=_e140*(1f-smoothstep(.00018f,.00072f,jw));if(kw>0f){let _e154=b_ie((ju*ku)+vec2f(-19.4f,27.8f),kv);let _e155=out_v;out_v=_e155+(kw*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,kg),_e154.z*mix(1.2f,.48f,kg)));}
let _e174=out_v;return _e174;}
fn b_ky(kz:vec3f,la:vec3f,lb:vec3f,lc:f32)->f32{let lh=saturate(dot(kz,lb));let li=saturate(dot(kz,la));let lj=max(0f,dot(la,lb)-(lh*li));let lk=(.36f*lc)*lc;let ll=1f-((.5f*lk)/(lk+.33f));let lm=(.45f*lk)/(lk+.09f);return ll+((lm*lj)/max(.22f,max(lh,li)));}
fn b_ln(lo:f32,lp:f32)->f32{let ls=1f/max(lo,.18f);let lt=max(1f-(lp*lp),.0001f);return((2f+ls)*pow(lt,.5f*ls))/6.2831855f;}
fn b_lu(lv:vec2f,lw:vec2f,lx:f32,ly:vec2f)->vec3f{let md=vec2f(11f,14f)*(ly/vec2f(.36f,.48f));let me=max(lw.x*md.x,lw.y*md.y);let _e21=b_eg(me*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let mh=lv*md;let mi=floor(mh);let _e34=b_dx(mi+vec2f(89.2f,23.4f));let mj=smoothstep(.68f,.82f,_e34);if(mj<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_dx(mi+vec2f(17.3f,41.9f));let _e54=b_dx(mi+vec2f(53.1f,11.7f));let mm=((mh-mi)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let mn=dot(mm,mm);if(mn>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let mo=sqrt(mn);let mp=atan2(mm.y,mm.x);let mq=_e49*6.2831855f;let mr=((1f+(.18f*cos((5f*mp)+mq)))+(.12f*sin((9f*mp)-mq)))+(.1f*clamp(lx,-.5f,.5f));let ms=(.16f+(.13f*_e54))*mr;let mt=max(me*.95f,ms*.22f);let mu=1f-smoothstep(ms-mt,ms+(.4f*mt),mo);let mv=smoothstep(ms*.55f,ms*.88f,mo)*mu;let mw=mu*((.72f+(.35f*mv))+(.22f*clamp(lx,-.4f,.4f)));let mx=mm/vec2(max(mo,.02f));let my=((mv*(1f-smoothstep(ms*.84f,ms+(.35f*mt),mo)))*mj)*_e21;return vec3f(mix(.038f,saturate(mw)*mj,_e21),mx.x*my,mx.y*my);}
fn b_mz(na:vec4f,nb:f32,nc:vec4f,nd:f32,ne:vec2f,nf:vec2f,ng:f32)->vec3f{var r:vec3f=vec3(0f);let _e16=b_ea(vec2f(dot(nf,vec2f(.72f,-.54f)),(ng*.65f)+4.3f));let _e26=b_ea(vec2f(dot(nf,vec2f(-.48f,.86f))+13.7f,ng*1.35f));let nq=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(nq<=.005f){return vec3(0f);}
if(nb<1f){let _e46=b_lu(na.xy,nc.xy,nd,ne);r=_e46;}
if(nb>0f){let _e49=r;let _e52=b_lu(na.zw,nc.zw,nd,ne);r=mix(_e49,_e52,nb);}
let _e54=r;return _e54*nq;}
fn b_nr(ns:f32,nt:f32,nu:f32,nv:f32,nw:f32,nx:f32,ny:f32,nz:f32,oa:f32,ob:f32,oc:f32,od:vec2f,oe:f32,of_:vec2f)->Baa{var local:bool;var local_1:bool;var local_2:bool;let ou=clamp(oc,0f,1f);let ov=smoothstep(-.42f,.65f,-(nv));let ow=(smoothstep(.1f,.82f,nv)*smoothstep(.45f,2.8f,ns))*oa;let ox=smoothstep(.12f,.7f,nu);let oy=smoothstep(.018f,.095f,nt);let oz=oy*(1f-smoothstep(.2f,(2.6f+nt)+(1.5f*ou),ns));if(oz<=0f){local=nz<=.001f;}else{local=false;}
let _e52=local;if _e52{local_1=ns>.36f;}else{local_1=false;}
let _e58=local_1;if _e58{local_2=ow<=.01f;}else{local_2=false;}
let _e64=local_2;if _e64{return Baa(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let pa=vec2f(dot(od,vec2f(.76f,-.65f)),oe)*4.4f;let _e84=b_ej(pa,of_*4.4f);let pc=vec2f(dot(od,vec2f(-.55f,.83f))+3.7f,oe)*14f;let _e96=b_ej(pc,of_*14f);let _e113=b_ej(vec2f(dot(od,vec2f(.82f,.57f))*12f,oe*1.15f),vec2f(of_.x*12f,of_.y*1.15f));let pf=clamp(((.46f*ov)+(.86f*ox))+(.8f*ou),0f,1f);let pg=((((_e84+(.24f*(_e96-.5f)))+(.34f*nx))+(.32f*(1f-ny)))+(.2f*ob))+(.42f*ou);let ph=smoothstep(.32f,.78f,pg);let pi=clamp((((oz*pf)*oa)*ph)*(((.44f+(.38f*(1f-nw)))+(.36f*ox))+(.48f*ou)),0f,.84f);let pj=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*ox),0f,1f));let pk=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,nt);let pl=clamp((((.62f*nz)*(.5f+(.5f*_e113)))+((((oz*(1f-ny))*.28f)*pk)*(.55f+(.45f*ov))))+((((oy*ov)*.14f)*pk)*(1f-smoothstep(1.2f,6f,ns))),0f,.56f);let pm=(.23f+(.12f*_e84))+(.16f*ou);let pn=smoothstep(.015f,.085f,nt)*(1f-smoothstep(.01f,pm,ns));let po=(smoothstep(.01f,.1f,nt)*(1f-smoothstep(.12f,(.85f+nt)+(.5f*ou),ns)))*saturate(((.65f+nx)+(1f-nw))+(.45f*ou));let pp=clamp(max(po,max(.76f*pn,.52f*pl)),0f,1f);let pq=vec3(1f)+((ow*((.09f*smoothstep(.35f,.85f,_e84))*(1f-nx)))*vec3f(1.05f,1f,.92f));let pr=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*pn);let ps=vec3(1f-(.4f*pl));return Baa((pq*pr)*ps,pj,pi,pp,pl);}
fn b_pt(pu:f32,pv:f32)->f32{return 1f-pow(1f-pu,(4f*pv)*pv);}
fn b_py(pz:vec3f,qa:f32,qb:f32,qc:f32,qd:f32,qe:f32,qf:f32,qg:vec4f,qh:f32)->vec4f{var pigment:vec3f;var out_rough:f32;pigment=pz;out_rough=qf;if(qe>0f){let qr=saturate(-2.4f*qa)*qe;let qs=saturate(2.8f*qa)*qe;let qt=dot(pz,vec3f(.3f,.6f,.1f));let qu=(qr*smoothstep(.94f,.3f,qb))*qd;let qv=vec3f(.3f,.135f,.055f)*clamp((qt*3.4f)+.26f,.3f,1.45f);let _e43=pigment;pigment=mix(_e43,qv,.54f*qu);let qw=clamp(qg.w,0f,1f);let qx=1f-(.55f*clamp(qh,0f,1f));let qy=clamp(((qw*qu)*qx)*1.15f,0f,.92f);let _e65=pigment;pigment=mix(_e65,qg.xyz,qy);let _e68=out_rough;let _e69=out_rough;out_rough=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*qy);let _e78=pigment;pigment=_e78*(vec3(1f)-(qr*vec3f(.11f,.2f,.28f)));let qz=1f+(.45f*clamp(qh,0f,1f));let ra=(vec3(qt*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=pigment;pigment=mix(_e108,ra,clamp((.28f*qz)*qs,0f,.52f));let _e116=out_rough;out_rough=mix(_e116,clamp(.9f+(.06f*clamp(qh,0f,1f)),.9f,.97f),qs);let _e128=pigment;pigment=_e128*(1f+((qe*qd)*clamp(.2f*qc,-.18f,.22f)));}
let _e139=pigment;let _e140=out_rough;return vec4f(_e139,_e140);}
fn b_rb(rc:f32,rd:f32,re:f32,rf:f32,rg:f32,rh:f32,ri:f32,rj:f32,rk:f32)->f32{let ru=saturate(-1.85f*rc);let rv=rf+(rg*(((ru*(.5f+(.5f*rh)))-(1.4f*rc))+(.36f*re)));return saturate((mix(rv,rd,ri)+((.55f*rg)*rj))-(.28f*rk));}
fn b_rw(rx:f32,ry:f32,rz:f32,sa:f32)->f32{let _e6=b_ey(rx,ry,rz);return(1.8f*sa)*_e6;}
fn b_sf(sg:f32)->f32{return smoothstep(.14f,.24f,sg);}
fn b_si(sj:f32,sk:f32,sl:f32)->f32{let _e3=b_sf(sl);return(_e3*smoothstep(.025f,.065f,sj))*smoothstep(.005f,.01f,sk);}
fn b_sp(sq:f32)->f32{return max(4f*sq,.005f);}
fn b_ss(st:f32,su:f32,sv:f32)->f32{let _e6=b_gm(su);return log2(max(((.75f*st)*sv)/_e6.x,1f));}
fn b_sz(ta:f32,tb:f32)->f32{return ta/max(.0066f,.45f*tb);}
fn b_te(tf:f32,tg:f32,th:f32,ti:f32,tj:f32,tk:f32,tl:f32)->f32{let tt=min(tj,.085f)*smoothstep(.015f,.11f,ti);let tu=smoothstep(.6f,2f,tg/max(th,.000001f));let tv=mix(1f-smoothstep(3.5f,8f,tf),tu,tl);let _e30=b_eg(th/max(.0001f,.84f*tt));return(tv*_e30)*smoothstep(.32f,.88f,tk);}
fn b_tw(tx:f32,ty:f32,tz:f32,ua:f32)->f32{return mix(tz,ua,tx/max(tx-ty,.000001f));}
fn b_uf(ug:f32,uh:f32,ui:f32,uj:f32)->f32{let uo=(ug-uh)-(ui*uj);return smoothstep(.025f,.12f+(ui*.13f),uo);}
fn b_up(uq:f32,ur:f32,us:f32,ut:f32)->f32{let uy=((uq*ur)*smoothstep(0f,.22f,us))*ut;return 1f-(.72f*uy);}
fn b_uz(va:vec3f)->vec2f{var h:u32;let vc=bitcast<vec3<u32>>(vec3<i32>(va));h=(((vc.x*2654435769u)+(vc.y*2246822507u))+(vc.z*3266489909u))+1757159915u;let _e17=h;let _e18=h;h=(_e17^(_e18>>16u))*2146121005u;let _e24=h;let _e25=h;h=(_e24^(_e25>>15u))*2221713035u;let _e31=h;let _e32=h;h=_e31^(_e32>>16u);let _e36=h;let _e40=h;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_vd(ve:vec2f)->f32{return fract((ve.x*91.6875f)+(ve.y*13.875f));}
fn b_vg(vh:vec3f,vi:vec3f,vj:bool)->Bag{var first:f32=4096f;var second:f32=4096f;var nearest:vec3f=vec3(0f);var next:vec3f=vec3(0f);var seed:f32=0f;var z:i32=-1i;var y:i32;var x:i32;var jitter:vec3f;var weight:f32;var age:f32;let vn=floor(vh);loop{let _e18=z;if(_e18<=1i){}else{break;}
{y=-1i;loop{let _e23=y;if(_e23<=1i){}else{break;}
{x=-1i;loop{let _e28=x;if(_e28<=1i){}else{break;}
{let _e31=x;let _e33=y;let _e35=z;let vo=vn+vec3f(f32(_e31),f32(_e33),f32(_e35));jitter=vec3f();weight=f32();age=f32();if vj{let _e45=b_uz(vo);jitter=vec3f(_e45,fract((_e45.x*43.6875f)+(_e45.y*71.3125f)));weight=mix(.72f,1.28f,fract((_e45.x*17.3125f)+(_e45.y*31.125f)));let _e66=b_vd(_e45);age=_e66;}else{let _e74=b_dx(vo.xy+(vec2f(37f,17f)*vo.z));let _e86=b_dx((vo.xy+(vec2f(11f,29f)*vo.z))+vec2f(53.1f,91.7f));jitter=vec3f(_e74,_e86,fract((_e74*43.7f)+(_e86*71.3f)));weight=mix(.72f,1.28f,fract((_e74*17.3f)+(_e86*31.1f)));age=fract((_e74*91.7f)+(_e86*13.9f));}
let _e112=jitter;let vs=(((vo+vec3(.15f))+(.7f*_e112))-vh)*vi;let _e119=weight;let _e120=weight;let vt=dot(vs,vs)/(_e119*_e120);let _e123=first;if(vt<_e123){let _e125=first;second=_e125;let _e126=nearest;next=_e126;first=vt;nearest=vs;let _e127=age;seed=_e127;}else{let _e128=second;if(vt<_e128){second=vt;next=vs;}
}
}
continuing{let _e131=x;x=_e131+1i;}
}
}
continuing{let _e134=y;y=_e134+1i;}
}
}
continuing{let _e137=z;z=_e137+1i;}
}
let _e139=second;let _e141=first;let _e146=next;let _e147=nearest;let _e153=seed;let _e155=nearest.z;let _e160=next;let _e161=nearest;let _e162=next;return Bag((.5f*(sqrt(_e139)-sqrt(_e141)))/max(length(_e146-_e147),.001f),_e153,_e155/max(vi.z,.001f),_e160,_e161-_e162);}
fn b_vu(vv:f32)->f32{return smoothstep(.012f,.032f,vv);}
fn b_vx()->f32{let _e3=u.ba.z;let _e7=u.ba.y;let _e15=u.ba.x;let vy=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.bb.w;return 1f-smoothstep(.08f,.35f,saturate(vy+_e23));}
fn b_vz(wa:vec3f,wb:vec3f,wc:f32,wd:f32,we:f32)->Bbx{let wk=normalize(wb.yz);let _e8=b_hj(wk,wb.x,wc,wd,we);let _e9=dpdx(wa);let _e10=dpdy(wa);let _e11=dpdx(wb);let _e12=dpdy(wb);let _e13=dpdx(wk);let _e14=dpdy(wk);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bbx(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_wm(wn:f32,wo:f32)->f32{let _e5=u.ax.x;let _e9=u.ax.y;let _e13=u.ax.z;let _e17=u.ax.w;let _e18=b_fh(wn,wo,_e5,_e9,_e13,_e17);return _e18;}
fn b_wr(ws:f32)->f32{var local_3:bool;let _e4=u.ao.w;let _e8=u.ao.w;let _e12=u.aw.w;let _e17=u.ax.x;if!(_e17>0f){let _e26=u.ax.z;local_3=_e26>0f;}else{local_3=true;}
let _e30=local_3;return select(_e4,mix(_e8,_e12,ws),_e30);}
fn b_wu(wv:f32)->f32{return smoothstep(.004f,.015f,wv);}
fn b_wx(wy:f32,wz:f32)->f32{let _e5=u.ao.x;let _e6=b_vx();let _e8=b_si(wy,_e5,wz*_e6);return _e8;}
fn b_xc()->f32{let _e3=u.bd.x;let _e12=u.bd.z;let _e16=u.bd.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_xd(xe:f32,xf:f32,xg:f32)->f32{let _e6=u.ao.x;let _e10=u.ap.z;let _e11=b_xc();let _e18=b_rw(xe,_e6,xf,_e10*(1f+(_e11*(1f-xg))));return _e18;}
fn b_xk(xl:vec4f,xm:f32,xn:i32,xo:f32)->f32{var h_1:f32=0f;if(xm<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,xl.xy,xo);h_1=_e11.z;}
if(xm>0f){let _e15=h_1;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,xl.zw,xo);h_1=mix(_e15,_e19.z,xm);}
let _e22=h_1;return _e22-.5019608f;}
fn b_xt(xu:vec4f,xv:vec4f,xw:f32,xx:i32,xy:f32,xz:f32)->f32{var gap:f32;var travel:f32=0f;var i:i32=1i;let _e7=b_xk(xu,xw,xx,xy);gap=.49803922f-_e7;loop{let _e14=travel;if(_e14<1f){}else{break;}
{let _e17=i;let yh=min(1f,f32(_e17)*xz);let _e25=b_xk(xu-(yh*xv),xw,xx,xy);let yi=(.49803922f-yh)-_e25;if(yi<=0f){let _e29=gap;let _e30=travel;let _e31=b_tw(_e29,yi,_e30,yh);travel=_e31;break;}
gap=yi;travel=yh;}
continuing{let _e33=i;i=_e33+1i;}
}
let _e35=travel;return _e35;}
fn b_yj(yk:vec4f,yl:vec4f,ym:f32,yn:i32,yo:f32,yp:f32,yq:f32)->f32{var horizon:f32=0f;var i_1:i32=1i;let yy=.49803922f-yp;loop{let _e13=i_1;if(_e13<=3i){}else{break;}
{let _e16=i_1;let _e17=i_1;let yz=.075f*f32(_e16*_e17);let _e24=b_xk(yk+(yz*yl),ym,yn,yo);let _e25=horizon;let _e26=b_uf(_e24,yy,yz,yq);horizon=max(_e25,_e26);}
continuing{let _e29=i_1;i_1=_e29+1i;}
}
let _e31=horizon;return _e31;}
fn b_zb(zc:vec3f,zd:f32,ze:vec3f,zf:vec3f,zg:vec2f,zh:f32,zi:f32,zj:f32,zk:f32,zl:i32,zm:f32,zn:Bbx)->Bcz{var travel_1:f32=0f;var horizon_1:f32=0f;var local_4:bool;let aaa=zn.by;let aab=zn.bz;let aac=normalize(zc.yz);let aad=zn.ce;let aae=zn.cf;let aaf=zn.cg;let _e21=u.bh;let aag=_e21.xyz-ze;let aah=normalize(aag);let aai=dot(aah,zf);let aaj=max(zg.x,zg.y);let aak=length(aag);let _e30=b_si(zd,zk,zi);let _e36=b_sf(zi);let _e37=b_te(aak,zh,aaj,zd,zk,aai,_e36);let aam=(1f-(_e30*(1f-zj)))*_e37;let _e44=b_eg(aaj/max(.84f*zk,.0001f));let aan=mix(aam,_e44,_e30);if((zh*max(aam,aan))<=0f){return Bcz(zc,aad,1f);}
let aao=cross(aab,zf);let aap=cross(zf,aaa);let aaq=dot(aaa,aao);let aar=sign(aaq)/max(abs(aaq),.0000000001f);let aas=vec2f(dot(aah,aao),dot(aah,aap))*((aar*zh)/max(aai,.38f));let aat=((aae*aas.x)+(aaf*aas.y))*aam;let _e74=b_ep(aac);let aav=1f-smoothstep(2.8f,4.5f,aak);let _e80=b_gm(zk);let _e90=textureDimensions(bark_atlas_a,0i);let aax=max(zg.x/_e80.x,zg.y/_e80.y)*f32(_e90.x);let aay=log2(max(max(1f,zh/.006f),4f*aak));let aaz=log2(max(1f,2f*aak));let aba=max(mix(aay,aaz,aav),log2(max(1f,aax)));let abb=mix(8f,12f,smoothstep(.012f,.042f,zh));let abc=mix(4f,abb,aav);let abd=1f/abc;if(aam>0f){let _e129=b_xt(aad+(.49803922f*aat),aat,_e74,zl,aba,abd);travel_1=_e129;}else{let _e130=b_xk(aad,_e74,zl,aba);travel_1=.49803922f-_e130;}
let _e132=travel_1;let abf=select(0f,_e132-.49803922f,aam>0f);let abg=aad-(abf*aat);let _e142=u.bi;let abh=_e142.xyz;let abi=dot(zf,abh);if(abi>0f){local_4=zm>0f;}else{local_4=false;}
let _e154=local_4;if _e154{let abj=vec2f(dot(abh,aao),dot(abh,aap))*(aar*zh);let abk=(aae*abj.x)+(aaf*abj.y);let _e165=travel_1;let _e166=b_yj(abg,abk,_e74,zl,aba,_e165,abi);horizon_1=_e166;}
let abl=zc-(((zn.ca*aas.x)+(zn.cb*aas.y))*(abf*aam));let _e177=horizon_1;let _e178=b_up(zm,aan,abi,_e177);return Bcz(abl,abg,_e178);}
fn b_abm(abn:f32)->f32{let abp=1.1f*abn;if(abp<.1f){return(5f*abp)*abp;}
let abq=max(abp-1f,0f);return(abp-.05f)-((5f*abq)*abq);}
fn b_abr(abs_:f32,abt:f32)->f32{return clamp(((1.1f*abs_)-abt)/.1f,0f,1f);}
fn b_abw(abx:f32)->f32{let abz=clamp(abx,0f,1f);return(((abz*abz)*abz)*(1f-(.5f*abz)))+max(abx-1f,0f);}
fn b_aca(acb:f32,acc:f32,acd:f32)->f32{let ach=max(acd,.001f);if(acc<.001f){return smoothstep(-1f-ach,-1f+ach,acb)*(1f-smoothstep(1f-ach,1f+ach,acb));}
let aci=acb+(.5f*acc);let acj=acb-(.5f*acc);let _e32=b_abw(((aci+1f)+ach)/(2f*ach));let _e39=b_abw(((acj+1f)+ach)/(2f*ach));let ack=_e32-_e39;let _e47=b_abw(((aci-1f)+ach)/(2f*ach));let _e54=b_abw(((acj-1f)+ach)/(2f*ach));let acl=_e47-_e54;return((2f*ach)*(ack-acl))/acc;}
fn b_acm(acn:vec2f,aco:f32,acp:f32,acq:vec2f,acr:vec4f,acs:vec2<i32>)->vec2f{var clear:vec2f=vec2(1f);var y_1:i32;var x_1:i32;var z_1:i32;let acz=.5f*acr.y;let ada=.06f*acr.y;let adb=acz/.8f;let adc=max(1f/max(acr.x,.001f),ada/.3f);let _e24=b_abm(.8f);let ade=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(ada/adc);let adf=vec2(1f-exp(-(ade)));let _e48=b_eg(max(acq.x/min(.5f*acp,acr.y),acq.y/adc));if(_e48<=0f){return adf;}
let adh=vec3f((acn*acp)/vec2(adb),aco/adc);let adi=floor(adh);let adj=vec2f(-(acn.y),acn.x);let adk=min(i32(ceil(((.5f*acq.x)/adb)+.8f)),acs.x);let adl=fract(adh.z);let adm=(((.5f*acq.y)/adc)+.15f)+((1.15f*ada)/adc);let adn=vec2<i32>(max(i32(ceil((adl-adm)-.5f)),-(acs.y)),min(i32(floor((adl+adm)-.5f)),acs.y));if(adn.x>adn.y){return adf*(1f-_e48);}
let ado=acp/adb;y_1=-(adk);loop{let _e111=y_1;if(_e111<=adk){}else{break;}
{x_1=-(adk);loop{let _e115=x_1;if(_e115<=adk){}else{break;}
{let _e118=x_1;let _e120=y_1;let adp=adi.xy+vec2f(f32(_e118),f32(_e120));if(abs(length(adp+vec2(.5f))-ado)>1.5f){continue;}
z_1=adn.x;loop{let _e134=z_1;if(_e134<=adn.y){}else{break;}
{let _e138=z_1;let adq=vec3f(adp,adi.z+f32(_e138));let _e153=b_dx((adq.xy+(vec2f(29f,13f)*adq.z))+vec2f(3.1f,47.9f));let _e165=b_dx((adq.xy+(vec2f(17f,37f)*adq.z))+vec2f(71.3f,23.7f));let _e173=b_abr(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let adu=adq+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let adv=(adu-adh)*vec3f(adb,adb,adc);let adw=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let adx=dot(adv.xy,acn)/(acz*adw);let ady=sqrt(max(1f-(adx*adx),0f));if(ady<=0f){continue;}
let adz=(acz*adw)*ady;let aea=(ada*adw)*ady;let aeb=dot(adv.xy,adj)/adz;let aec=adv.z/aea;let aed=acq.x/adz;let aee=smoothstep(.58f,1f,abs(aeb));let aef=1f+(((.21f-aee)*.7f)*(1f-smoothstep(.1f,.7f,aed)));let _e242=b_aca(aeb,aed,.065f);let _e248=b_aca(aec/aef,acq.y/(aea*aef),.15f);let aeg=_e242*_e248;let _e251=b_aca(aeb,aed,.38f);let _e255=b_aca(aec,acq.y/aea,1f);let aeh=_e251*_e255;let _e257=clear;clear=_e257*(vec2(1f)-(vec2f(aeg,aeh)*_e173));}
continuing{let _e265=z_1;z_1=_e265+1i;}
}
}
continuing{let _e268=x_1;x_1=_e268+1i;}
}
}
continuing{let _e271=y_1;y_1=_e271+1i;}
}
let _e273=clear;return mix(adf,vec2(1f)-_e273,_e48);}
fn b_aei(aej:vec2f,aek:f32,ael:f32,aem:vec2f)->f32{let _e6=u.ba;let _e8=b_acm(aej,aek,ael,aem,_e6,b_dv);let aer=_e8.y;let _e13=u.ba.y;let _e19=u.ba.z;return((.03f*_e13)*_e19)*aer;}
fn b_aes(aet:vec2f,aeu:f32,aev:f32,aew:vec2f)->f32{var local_5:bool;var local_6:bool;if false{let _e10=u.ba.z;local_5=_e10<=0f;}else{local_5=true;}
let _e14=local_5;if!(_e14){let _e21=u.ba.y;local_6=_e21<=0f;}else{local_6=true;}
let _e25=local_6;if _e25{return 0f;}
let _e27=b_aei(aet,aeu,aev,aew);return _e27;}
fn b_afb(afc:f32,afd:f32)->f32{let _e5=u.ao.x;let _e6=b_ey(afc,_e5,afd);let _e7=b_xc();return _e6*(1f+_e7);}
fn b_afg(afh:vec2f,afi:f32,afj:f32,afk:f32,afl:vec2f,afm:f32)->f32{let _e9=u.ao.x;let _e10=b_gm(_e9);let _e14=u.ao.x;let _e15=b_gq(afh,afi,afj,_e14);let _e16=b_afb(afj,afk);let _e26=textureDimensions(bark_atlas_a,0i);let afw=max(afl.x/_e10.x,afl.y/_e10.y)*f32(_e26.x);let afx=log2(max(max(1f,_e16/.006f),afw));let _e36=b_ep(afh);let _e40=u.bj.x;let _e42=b_xk(_e15,_e36,i32(_e40),afx);return(_e16*_e42)-afm;}
fn b_afz(aga:vec3f,agb:vec3f,agc:vec3f,agd:vec3f,age_1:vec3f,agf:vec3f,agg:vec3f,agh:f32,agi:vec2f,agj:f32,agk:f32,agl:vec2f)->vec3f{var local_7:bool;var walk:f32;var correction:u32=0u;let _e14=u.bh;let agy=normalize(_e14.xyz-agg);let agz=dot(agd,agy);let aha=agy-(agd*agz);let ahb=length(aha);if!(ahb<.0001f){local_7=agz<=0f;}else{local_7=true;}
let _e30=local_7;if _e30{return aga;}
let ahc=cross(agf,agd);let ahd=cross(agd,age_1);let ahe=dot(age_1,ahc);let ahf=sign(ahe)/max(abs(ahe),.0000000001f);let ahg=aha/vec3(ahb);let ahh=vec2f(dot(ahg,ahc),dot(ahg,ahd))*ahf;let ahi=max((agi.x+agi.y)-agh,0f);let _e54=u.ap.z;walk=((_e54*ahi)*ahb)/max(agz,.3f);loop{let _e63=correction;if(_e63<2u){}else{break;}
{let _e66=walk;let ahj=ahh*_e66;let ahk=(aga-(ahj.x*agb))-(ahj.y*agc);let ahl=normalize(ahk.yz);let _e78=b_aes(ahl,ahk.x,agj,agl);let _e79=b_afg(ahl,ahk.x,agj,agk,agl,_e78);let ahn=max((agi.x+agi.y)-_e79,0f);let _e86=walk;let _e90=u.ap.z;walk=mix(_e86,((_e90*ahn)*ahb)/max(agz,.3f),.5f);}
continuing{let _e98=correction;correction=_e98+1u;}
}
let _e101=walk;let aho=ahh*_e101;return(aga-(aho.x*agb))-(aho.y*agc);}
fn b_ahp(ahq:vec2f,ahr:vec2f,ahs:vec2f,aht:i32,ahu:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let aia=f32(_e7.x);let aib=log2(aia)+(.25f*log2(max(dot(ahr,ahr)*dot(ahs,ahs),.000000000000000000000001f)));let _e21=b_sp(0f);let _e22=b_ss(_e21,ahu,aia);let aic=max(_e22,aib);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ahq,aic);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_aid(aie:vec2f,aif:vec2f)->vec4f{var out:vec4f;let aii=vec2f(830f,510f);let _e7=b_ie(aie*aii,aif*aii);let aik=_e7.x-.5f;let ail=vec2f(1460f,215f);let aim=aif*ail;let _e21=b_ie((aie*ail)+(vec2f(.58f,.09f)*aik),aim);let _e25=b_eg(max(aim.x,aim.y));let aip=_e25*(_e21.x-.5f);let _e37=b_eg(max(aif.x*aii.x,aif.y*aii.y));let air=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);out=vec4f((.78f*aip)+((.72f*aik)*_e37),air,0f);let ais=vec2f(1930f,2990f);let ait=aif*ais;let _e67=b_eg(max(ait.x,ait.y));if(_e67>0f){let aiv=vec2f(.72f*aik,.85f*aip);let _e81=b_ie(((aie*ais)+aiv)+vec2f(37.1f,16.3f),ait);let aix=smoothstep(.68f,.95f,_e81.x);let _e86=out;out=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*aix));}
let _e102=out;return _e102;}
fn b_aiy(aiz:vec2f,aja:f32,ajb:f32,ajc:vec2f,ajd:f32)->vec4f{var skin:vec4f=vec4(0f);let ajj=aiz*ajb;let _e17=b_ej(vec2f(dot(ajj,vec2f(319f,248f)),aja*81f),ajc*vec2f(405f,81f));let ajk=_e17-.5f;if(ajd<1f){let _e27=b_aid(vec2f(ajj.x,aja),ajc);skin=_e27*vec4f(1f,-(aiz.y),1f,1f);}
if(ajd>0f){let _e43=b_aid(vec2f(ajj.y,aja)+vec2f(.031f,.113f),ajc);let _e44=skin;skin=mix(_e44,_e43*vec4f(1f,aiz.x,1f,1f),ajd);}
let ajm=aja*37f;let _e57=b_dx(vec2f(floor(ajm),17f));let ajo=dot(aiz,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ajp=(fract(ajm)-(.23f+(.54f*_e57)))+(.032f*ajo);let _e78=skin.x;let ajq=(ajp*38f)+(.46f*_e78);let _e88=b_eg(ajc.y*1600f);let _e91=skin.x;let ajr=(smoothstep(-.32f,.84f,ajo)*_e88)*smoothstep(-.5f,.1f,ajk+_e91);let ajs=1f-smoothstep(0f,1f,abs(ajq));let ajt=1f-smoothstep(0f,1f,abs(ajq-.85f));let _e111=skin;return _e111+vec4f((.56f*ajk)+(ajr*((.39f*ajt)-(.57f*ajs))),0f,(ajr*.18f)*(ajs-ajt),0f);}
fn b_aju(ajv:vec3f,ajw:Bcz,ajx:f32,ajy:Bbx,ajz:vec3f,aka:f32,akb:f32,akc:i32,akd:vec2f,ake:vec3f,akf:f32,akg:f32,akh:f32)->Bch{var a_1:vec4f=vec4(0f);var b_1:vec4f=vec4(0f);var detail_1:vec4f=vec4(0f);var lean:vec2f;var broad:vec2f=vec2(0f);var normal:vec3f;var fibre:vec3f=vec3(0f);var mf:vec3f=vec3(0f);var pigment_1:vec2f;let akv=normalize(ajv.yz);let akw=ajw.db;let _e16=b_ep(akv);let aky=vec2f(-(akv.y),akv.x);let akz=vec2f(dot(ajy.cc,aky),dot(ajy.cd,aky));let ala=vec2f(ajy.ca.x,ajy.cb.x);let alb=((ajy.by*ala.y)-(ajy.bz*ala.x))*sign((akz.x*ala.y)-(akz.y*ala.x));let alc=ajy.cf;let ald=ajy.cg;let ale=(ajy.by*ala.x)+(ajy.bz*ala.y);let alf=max(length(ajy.by),length(ajy.bz));let alg=smoothstep(.0005f,.002f,alf);let alh=1f-(.82f*alg);let ali=max(length(ajy.cc),length(ajy.cd));let alj=1f-smoothstep(.24f,.85f,ali);let _e79=textureDimensions(bark_atlas_b);let alk=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(alj<=0f){let all_=textureLoad(bark_atlas_b,vec2(0i),alk);return Bch(ajz,0f,1f,vec4f(all_.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,akw.xy,alc.xy,ald.xy);a_1=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,akw.xy,alc.xy,ald.xy);detail_1=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,akw.zw,alc.zw,ald.zw);b_1=_e133;let _e134=detail_1;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,akw.zw,alc.zw,ald.zw);detail_1=mix(_e134,_e140,_e16);}
if(alj<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),alk);let _e148=detail_1;detail_1=mix(_e147,_e148,alj);}
let _e151=a_1;let _e152=b_1;let aln=mix(_e151,_e152,_e16);let _e154=b_wu(ajx);let alp=mix((.45f*alj)*(1f-alg),1f,_e154);let _e163=b_es(ajx,aka);let alq=(alj*_e154)*_e163;let alr=aln.z-.5019608f;let _e170=a_1.x;let _e175=b_1.x;let als=vec2f(mix(-(akv.y)*(_e170-.5019608f),akv.x*(_e175-.5019608f),_e16),aln.y-.5019608f)*2.007874f;let alt=alb-(ajz*dot(ajz,alb));let alu=alt*inverseSqrt(max(dot(alt,alt),.000000000000000000000001f));let alv=cross(ajz,alu);let alw=alv*sign(dot(alv,ale));let alx=sqrt(max(.02f,1f-dot(als,als)));let aly=(alj*alp)*(.32f+(.24f*smoothstep(.01f,.05f,ajx)));let alz=smoothstep(0f,.002f,aka);let _e216=u.bh;let ama=abs(dot(ajz,normalize(_e216.xyz-ake)));let amb=mix(.18f,1f,smoothstep(.1f,.58f,ama));let amc=mix(.32f,1f,smoothstep(.1f,.54f,ama));let amd=max(alq,aly)*mix(.32f,akb,alz);lean=als*(amd*amb);if(akg>0f){let _e244=b_sz(akh,aka);let ame=(akg*alj)*max(_e244-amd,0f);if(_e16<1f){let _e257=b_ahp(akw.xy,alc.xy,ald.xy,akc,aka);broad=_e257*vec2f(-(akv.y),1f);}
if(_e16>0f){let _e265=broad;let _e269=b_ahp(akw.zw,alc.zw,ald.zw,akc,aka);broad=mix(_e265,_e269*vec2f(akv.x,1f),_e16);}
let _e275=lean;let _e276=broad;lean=_e275+(_e276*ame);}
let _e281=lean.x;let _e285=lean.y;normal=normalize(((ajz*alx)+(alu*_e281))+(alw*_e285));let _e290=b_gm(aka);let amg=abs(alc)+abs(ald);let amh=max(1.15f*akd.x,.00001f);let _e308=b_eg(alf/amh);let ami=(((akd.y*alj)*alp)*smoothstep(0f,.001f,akd.x))*_e308;if(ami>0f){if(_e16<1f){let _e319=b_ix(akw.xy,amh,amg.xy,_e290);fibre=_e319*vec3f(1f,-(akv.y),1f);}
if(_e16>0f){let _e330=b_ix(akw.zw,amh,amg.zw,_e290);let amj=_e330*vec3f(1f,akv.x,1f);let _e336=fibre;fibre=mix(_e336,amj,_e16);}
let _e338=fibre;fibre=_e338*ami;let _e341=detail_1.z;let _e343=fibre.x;detail_1.z=_e341+(.28f*_e343);let _e347=normal;let _e349=fibre.y;let _e352=fibre.z;normal=normalize(_e347-(.3f*((alu*_e349)+(alw*_e352))));}
let _e361=u.bh;let amk=length(_e361.xyz-ake);let aml=((((1f-smoothstep(1.4f,2.35f,amk))*(1f-smoothstep(.0007f,.0016f,alf)))*smoothstep(.18f,.55f,ama))*alj)*alp;if(aml>0f){if(_e16<1f){let _e391=b_jt(akw.xy,amg.xy,alf,alz,akf,_e290);mf=_e391*vec3f(1f,-(akv.y),1f);}
if(_e16>0f){let _e402=b_jt(akw.zw,amg.zw,alf,alz,akf,_e290);let amm=_e402*vec3f(1f,akv.x,1f);let _e408=mf;mf=mix(_e408,amm,_e16);}
let amn=smoothstep(.004f,.02f,aka);let amo=((aml*mix(.24f,.56f,alq))*mix(.32f,1f,amn))*(1f-(.44f*akf));let _e427=detail_1.z;let _e431=mf.x;detail_1.z=_e427+((.42f*amo)*_e431);let _e435=detail_1.w;let _e441=mf.x;detail_1.w=_e435+((mix(.26f,.64f,amn)*amo)*_e441);let _e444=normal;let _e448=mf.y;let _e451=mf.z;normal=normalize(_e444-((.86f*amo)*((alu*_e448)+(alw*_e451))));}
let _e459=detail_1;pigment_1=(2f*alp)*(_e459.zw-vec2(.5019608f));let _e470=b_eg(alf*880f);let amp=((1f-_e154)*alj)*_e470;if(amp>0f){let amq=vec2f(ajx*(length(ajy.cc)+length(ajy.cd)),abs(ala.x)+abs(ala.y));let _e487=b_aiy(akv,ajv.x,ajx,amq,_e16);let _e488=normal;normal=normalize(_e488-((amp*amb)*((alu*_e487.y)+(alw*_e487.z))));let _e499=pigment_1.x;pigment_1.x=_e499+(amp*(_e487.x+_e487.w));}
let _e505=normal;let _e513=detail_1;let _e516=pigment_1.x;let _e518=pigment_1.y;return Bch(_e505,((alr*amd)*alz)*amc,mix(1f,aln.w,amd*amc),vec4f(_e513.xy,_e516,_e518*alh));}
fn b_ams(amt:vec3f,amu:f32,amv:Bch,amw:Bbx,amx:vec2f,amy:vec3f,amz:f32,ana:f32,anb:vec4f,anc:f32)->Bcm{var dash:vec2f=vec2(0f);var local_8:bool;let ann=normalize(amt.yz);if(anb.z>0f){local_8=anb.y>0f;}else{local_8=false;}
let _e24=local_8;if _e24{let _e28=b_acm(ann,amt.x,amu,amx,anb,b_dw);dash=anb.z*_e28;}
let ano=1f-smoothstep(.24f,.85f,max(length(amw.cc),length(amw.cd)));let anp=mix(1f,.89f,ana*ano)-(.12f*amv.cl.z);let anq=vec3f(1.16f,1f,.76f)*amv.cl.z;let _e65=dash.x;let anr=(amy*max(vec3(.16f),vec3(1f)+anq))*(1f+(anb.w*_e65));let _e74=dash.y;let ans=(-.03f*anb.y)*_e74;let _e87=b_ep(ann);return Bcm(amv,anr,clamp(amz*anp,.04f,1f),0f,amv.ck*(1f-(.12f*anc)),ans,1f,0f,amw.ce,_e87,abs(amw.cf)+abs(amw.cg),0f);}
fn b_ant(anu:f32,anv:f32,anw:f32)->f32{let aoa=max(anw,0f);let aob=((.5208f*exp(-1.744f*aoa))+((anu*.2839f)*exp(-2.376f*aoa)))+((anv*.3891f)*exp(-1.619f*aoa));let aoc=((.754f*exp(-1.64f*aoa))+((anu*.5795f)*exp(-2.4f*aoa)))+((anv*.3038f)*exp(-1.44f*aoa));let _e46=u.be.x;return mix(aob,aoc,_e46);}
fn b_aod(aoe:f32,aof:f32)->f32{return select(aoe,aoe+(.5f*aof),b_du);}
fn b_aoi(aoj:f32,aok:f32)->f32{return aoj*aok;}
fn b_aon(aoo:f32)->f32{let _e8=b_dx(vec2f(aoo*53f,(aoo*131f)+11f));return _e8;}
fn b_aoq(aor:f32,aos:f32,aot:f32,aou:f32)->f32{let aoz=aos-aor;let apa=sqrt(max((aou*aou)-((.6f*aoz)*aoz),0f))/aoz;if(apa<.001f){return smoothstep(aor,aos,aot);}
let apb=(aot-aor)/aoz;let _e22=b_abw(apb+(.5f*apa));let _e26=b_abw(apb-(.5f*apa));return(_e22-_e26)/apa;}
fn b_apc(apd:f32,ape:f32,apf:f32,apg:f32,aph:vec3f,api:f32,apj:f32)->f32{let _e8=b_aoq(apf,apf+apg,apd,ape);let aps=clamp((apd-apf)/(apf+(2f*apg)),0f,1f);let _e21=b_aoq(apf+apg,apf+(2.2f*apg),apd,ape);let apt=_e8*(1f-_e21);return(((_e8*api)+((aph.x*aps)*_e8))+((aph.y*apt)*api))+(((aph.z*1f)*apt)*smoothstep(0f,.25f,apj));}
fn b_apu(apv:vec2f,apw:f32,apx:f32,apy:f32,apz:vec2f,aqa:vec2f,aqb:vec4f,aqc:vec3f)->Bdd{var edge:f32;var relief:f32;let aql=aqc.x;let aqm=aqb.z;let aqn=aqb.w;let aqo=select(0f,aqc.z,b_du);let _e15=b_aod(aqn,aqo);let _e17=b_ant(aqm,_e15,aqc.y);let _e19=b_aoi(aqb.x,apy);let aqr=Bdd(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aqr;}
let aqs=_e19*(1f+max(aqb.y,0f));let aqt=1f+(3f*aqo);let aqu=_e19*aqt;let aqv=max(apz.x,apz.y)/_e19;let aqw=1f+max(aqb.y,0f);let aqx=vec3f((apv*apx)/vec2(aqu),apw/aqs);let _e71=b_ej(vec2f(dot(aqx.xy,vec2f(.9f,-.7f)),aqx.z*1.3f),vec2f((apz.x*1.14f)/aqu,(apz.y*1.3f)/aqs));let _e90=b_ej(vec2f(dot(aqx.xy,vec2f(-.6f,1.1f)),aqx.z*1.1f),vec2f((apz.x*1.3f)/aqu,(apz.y*1.1f)/aqs));let aqy=vec2f(_e71,_e90);let aqz=(aqx+vec3f(.9f*(aqa-vec2(.5f)),.45f*((aqa.x+aqa.y)-1f)))+(.55f*vec3f(aqy.x-.5f,aqy.y-.5f,.5f*(aqy.x-aqy.y)));let ara=vec3f(aqt,aqt,aqw);let _e123=b_vg(aqz,ara,false);let _e125=b_aon(_e123.ai);let ard=(2f*_e125)-1f;let are=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.aj,-1f,1f);let arf=1f+(aql*((.4f*ard)+(.75f*are)));let arg=.2f*max(aqc.y,0f);let arh=vec3f(aqm,aqn,aqo);edge=_e123.ah;let _e158=edge;let _e163=b_apc(_e158,aqv,arg+.012f,.14f,arh,arf,_e123.aj);relief=_e163;let _e168=u.be.x;if(_e168>0f){let ari=vec2f(apz.x/aqu,apz.y/_e19)*8f;let _e188=b_ej(vec2f(dot(aqx.xy,vec2f(.8f,-.6f)),aqx.z*aqw)*8f,ari);let _e203=b_ej((vec2f(dot(aqx.xy,vec2f(-.6f,.8f)),aqx.z*aqw)*8f)+vec2f(17.3f,29.1f),ari);let _e204=edge;let arl=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_apc(arl,aqv,arg+.006f,.06f,arh,arf,_e123.aj);let _e216=relief;let _e220=u.be.x;relief=mix(_e216,_e215,_e220);let _e222=edge;let _e226=u.be.x;edge=mix(_e222,arl,_e226);}
let _e228=edge;let arn=clamp(_e228/max(aqv,.00001f),0f,1f);let _e235=relief;let _e245=edge;return Bdd(_e235,mix(.5f,_e125,arn),_e125,select(vec3(.5f),aqz+(_e123.ak/ara),b_du),clamp(.5f+(_e245/max(aqv,.15f)),.5f,1f));}
fn b_aro(arp:vec3f)->f32{let arr=floor(arp);let _e9=b_dx(arr.xy+(vec2f(37f,17f)*arr.z));let _e21=b_dx((arr.xy+(vec2f(11f,29f)*arr.z))+vec2f(53.1f,91.7f));let _e28=b_aon(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_aru(arv:vec2f,arw:f32,arx:f32,ary:f32,arz:vec2f,asa:vec4f,asb:vec3f)->vec3f{var local_9:bool;var local_10:bool;var local_11:bool;if!(asa.x<=0f){local_9=ary<=0f;}else{local_9=true;}
let _e16=local_9;if!(_e16){local_10=arx<=ary;}else{local_10=true;}
let _e22=local_10;if _e22{return vec3f(.5f,0f,0f);}
let asj=.3f+(.7f*smoothstep(2.5f,20f,arx/ary));let _e41=b_eg(max(arz.x,arz.y)/(asa.x*asj));let asl=smoothstep(1f,2.5f,arx/ary)*smoothstep(0f,.002f,min(asa.x,ary));let asm_=asb.z*asl;if(_e41<=0f){let _e56=b_abm(asm_);return vec3f(.5f,_e56,0f);}
let asn=(arv*arx)/vec2(ary);let _e65=b_apu(asn,arw,ary,asj,arz,vec2(.5f),asa,asb);let _e69=b_aod(asa.w,asb.z);let _e71=b_ant(asa.z,_e69,asb.y);let asq=mix(.5f,_e65.df,asl*_e41);let asr=(_e65.de-_e71)*_e41;if false{local_11=asb.z<=0f;}else{local_11=true;}
let _e86=local_11;if _e86{return vec3f(asq,0f,asr);}
let _e90=b_aro(_e65.dh);let _e91=b_abr(asm_,_e90);let _e93=b_abr(asm_,_e65.dg);let ast=mix(_e91,_e93,_e65.di);let _e96=b_abm(asm_);return vec3f(asq,mix(_e96,ast,_e41),asr);}
fn b_asu(asv:vec3f,asw:vec3f)->vec3f{let _e4=u.bb;let asz=mix(asv,_e4.xyz,asw.z);let _e11=u.ba.w;let ata=asz*(1f+(_e11*asw.y));let _e19=u.az;return mix(ata,_e19.xyz,asw.x);}
fn b_atb(atc:f32,atd:f32,ate:vec3f,atf:f32,atg:f32,ath:f32,ati:f32,atj:f32,atk:f32,atl:f32,atm:vec2f,atn:f32,ato:vec2f,atp:f32)->Baa{var weather:Baa;let _e16=u.bi;let aue=dot(ate,_e16.xyz);let _e20=b_nr(atc,atd,ate.y,aue,atf,atg,ath,ati,atj,atk,atl,atm,atn,ato);weather=_e20;let _e24=weather.ad;let _e25=b_pt(_e24,atp);weather.ad=_e25;let _e26=weather;return _e26;}
fn b_auf(aug:Bch,auh:f32,aui:f32,auj:f32,auk:f32,aul:f32,aum:f32)->f32{let _e12=b_rb(aug.cj,aug.cl.x,aug.cl.z,auh,aui,auj,auk,aul,aum);return _e12;}
fn b_auu(auv:Bcm,auw:Bcm,aux:f32)->Bcm{let avb=Bch(normalize(mix(auv.cn.ci,auw.cn.ci,aux)),mix(auv.cn.cj,auw.cn.cj,aux),mix(auv.cn.ck,auw.cn.ck,aux),mix(auv.cn.cl,auw.cn.cl,aux));return Bcm(avb,mix(auv.co,auw.co,aux),mix(auv.cp,auw.cp,aux),mix(auv.cq,auw.cq,aux),mix(auv.cr,auw.cr,aux),mix(auv.cs,auw.cs,aux),mix(auv.ct,auw.ct,aux),mix(auv.cu,auw.cu,aux),mix(auv.cv,auw.cv,aux),mix(auv.cw,auw.cw,aux),mix(auv.cx,auw.cx,aux),mix(auv.cy,auw.cy,aux));}
fn b_avc(avd:Bbr,ave:Bbx,avf:vec2f,avg:f32)->Bcm{var mottle:f32=1f;var local_12:bool;var hit:Bcz;var surface:vec3f;var local_13:bool;var local_14:bool;var local_15:bool;var sample:Bch;var shoot:Bcm;var dash_1:vec2f=vec2(0f);var local_16:bool;var local_17:bool;var bark:vec3f;var own:f32;var plate_lip:f32;var visibility:f32;var rough:f32;let avl=normalize(avd.bs);let avm=avd.bv.x;let avn=normalize(avd.bu.yz);let avo=avn*avm;let avp=ave.by;let avq=ave.bz;let avr=ave.ca;let avs=ave.cb;let _e19=u.aq.x;let avt=max(_e19,.0001f);let _e27=u.aq.x;if(_e27>0f){let _e35=u.aq.y;local_12=_e35>0f;}else{local_12=false;}
let _e39=local_12;if _e39{let _e51=b_ej(vec2f(dot(avo,vec2f(.8f,.6f)),avd.bu.x)/vec2(avt),avf/vec2(avt));let _e52=mottle;let _e56=u.aq.y;mottle=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_wm(avm,max(avd.bv.y,0f));let _e68=b_wr(_e67);let _e71=u.an;let _e75=u.aw;let avx=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.av.w;let _e82=b_fy(avm,_e81);let _e85=u.av;let avz=mix(avx,_e85.xyz,_e82);let _e88=b_wu(avm);let _e92=u.ao.x;let _e93=b_gd(_e92,_e68);let _e97=u.ao.x;let awc=smoothstep(1f,2.5f,avm/max(_e97,.0001f));let _e104=b_wx(avm,_e68);let _e105=b_xd(avm,_e68,_e104);let awe=_e88*_e105;let awf=max(avd.bt.y,0f);let awg=avg*smoothstep(1.8f,3.5f,awf/max(avm,.000001f));let _e121=u.ba.z;let _e125=u.ba.y;let _e133=u.ba.x;let awh=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.bb.w;let awi=saturate(awh+_e141);let _e146=b_vx();let _e153=u.ao.x;let _e157=u.bj.x;let _e162=u.ap.y;let _e163=b_zb(avd.bu,avm,avd.bt,avl,avf,awe,_e68*_e146,avd.bw.z,_e153,i32(_e157),_e162,ave);hit=_e163;let _e166=hit.da;surface=mix(_e166,avd.bu,awi*.9f);let _e174=u.bh;let awj=distance(_e174.xyz,avd.bt);if b_du{local_13=_e88>0f;}else{local_13=false;}
let _e184=local_13;if _e184{local_14=awh>0f;}else{local_14=false;}
let _e190=local_14;if _e190{let _e196=u.ap.z;local_15=_e196>0f;}else{local_15=false;}
let _e200=local_15;if _e200{let _e203=u.bh;let awk=dot(avl,normalize(_e203.xyz-avd.bt));let awl=max(avf.x,avf.y);let _e215=u.ba.y;let _e222=u.ap.z;let awm=((.03f*_e215)*awh)*_e222;let _e232=b_eg(awl/max(awm,.00000001f));let awn=(((1f-smoothstep(3f,8f,awj))*_e232)*smoothstep(.24f,.65f,awk))*awc;if(awn>0f){let _e241=surface;let awo=normalize(_e241.yz);let _e245=surface.x;let _e246=b_aes(awo,_e245,avm,avf);if(_e246>0f){let _e250=surface.x;let _e252=b_afg(awo,_e250,avm,_e68,avf,0f);let _e253=surface;let _e258=b_afz(_e253,avr,avs,avl,avp,avq,avd.bt,_e252-_e246,vec2f(_e252,0f),avm,_e68,avf);let _e259=surface;surface=mix(_e259,_e258,awn);}
}
}
let _e262=hit;let _e266=u.ao.x;let _e273=u.bj.x;let _e277=u.bf;let _e282=b_aju(avd.bu,_e262,avm,ave,avl,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,avd.bt,mix(1f,awi,_e88),_e104,awe);sample=_e282;if(_e88<1f){let _e288=sample;let _e289=mottle;let _e294=u.an.w;let _e297=u.ba;let _e298=b_ams(avd.bu,avm,_e288,ave,avf,avz*_e289,_e294,_e82,_e297,avg);shoot=_e298;if(_e88<=0f){let _e301=shoot;return _e301;}
}
let _e302=surface;let aws=normalize(_e302.yz);let _e308=u.ba.y;let awt=((.05f*_e308)*awh)*smoothstep(.55f,1.2f,awj);let awu=max(avf,vec2(awt));let _e319=surface.x;let _e323=u.ao.x;let _e326=u.bd;let _e329=u.ap;let _e334=u.bb.w;let _e336=b_aru(aws,_e319,avm,_e323,awu,_e326,vec3f(_e329.xw,_e334));if b_du{let _e346=u.ba.z;local_16=_e346>0f;}else{local_16=false;}
let _e350=local_16;if _e350{let _e356=u.ba.y;local_17=_e356>0f;}else{local_17=false;}
let _e360=local_17;if _e360{let _e364=u.ba.z;let _e366=surface.x;let _e369=u.ba;let _e371=b_acm(aws,_e366,avm,awu,_e369,b_dw);dash_1=_e364*_e371;}
let _e375=sample.cl.y;let _e379=u.az.w;let aww=_e375*_e379;let _e382=dash_1.x;let _e385=b_asu(avz,vec3f(aww,_e382,_e336.y));bark=_e385;let _e388=sample.cj;let awx=max(_e388,0f);let _e392=sample.cj;let awy=max(-(_e392),0f);let _e396=bark;let awz=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bark;let _e407=u.at;let axa=(vec3(awz)-_e403)+_e407.xyz;let _e412=u.bi;let axb=smoothstep(-.45f,.65f,-(dot(avl,_e412.xyz)));let _e421=u.bi;let axc=saturate(.5f-(.5f*dot(avl,_e421.xyz)));let axd=axc*mix(.55f,1f,1f-smoothstep(0f,2.5f,awf));let _e438=bark;let _e441=u.ar;let _e446=u.ar.w;let _e452=u.as_;let _e457=u.as_.w;let _e462=u.at.w;let _e469=u.au;let _e474=u.au.w;let axe=((_e438+((_e441.xyz*_e446)*awy))+(((_e452.xyz*_e457)+(axa*_e462))*awx))+((_e469.xyz*_e474)*axd);let _e481=u.ap.x;own=_e481*((2f*_e336.x)-1f);let _e490=sample.cj;let axf=smoothstep(-.18f,.14f,_e490);let axg=smoothstep(.015f,.003f,max(avf.x,avf.y));plate_lip=_e336.z;let _e504=plate_lip;let _e509=own;let axh=vec3(1f+((.1f*awc)*_e504))+(((_e509*mix(.28f,.62f,axf))*mix(1f,.45f,axg))*vec3f(.32f,.27f,.19f));let axi=1f-smoothstep(0f,.22f+avm,awf);let _e530=mottle;let _e532=sample.ck;let _e536=u.an.w;let _e544=u.bg.x;let _e545=b_atb(awf,avm,avl,_e530,awy,_e532,awg,_e536,aww,avd.bw.x,avo,avd.bu.x,avf,_e544);let axk=_e545.ae;let _e549=sample.cl.z;let _e555=u.aq.y;let _e561=u.aq.x;let _e568=sample.cl.w;let axl=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=mottle;let axm=saturate((((axe*axh)*_e572)*axl)*_e545.ab)*(1f-(.28f*axk));let axn=mix(axm,_e545.ac,_e545.ad);if(_e545.ad>.001f){let axo=normalize(avl+vec3f(0f,.48f,0f));let _e597=sample.ci;sample.ci=normalize(mix(_e597,axo,.52f*_e545.ad));}
let axp=max(axi,awg);let _e605=sample.ck;let _e609=u.aq.z;visibility=_e605*(1f-(_e609*axp));let _e618=u.bd.x;let _e624=u.bb.w;let _e626=plate_lip;let axq=((.018f*_e618)*_e624)*_e626;let _e631=u.ba.y;let _e635=dash_1.y;let axr=awc*(((-.03f*_e631)*_e635)+axq);let _e639=sample;let _e643=u.an.w;let _e647=u.ao.z;let _e648=b_auf(_e639,_e643,_e647,_e68,_e67,aww,axk);rough=_e648;let _e650=rough;rough=mix(_e650,.95f,.85f*_e545.ad);let _e659=u.ao.x;let _e660=b_es(avm,_e659);let _e664=u.ao.x;let axs=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,awi));let _e675=sample;let _e676=rough;let _e677=visibility;let _e679=hit.dc;let _e681=hit.db;let _e682=b_ep(avn);let axt=Bcm(_e675,axn,_e676,aww,_e677,axr,_e679,axs,_e681,_e682,abs(ave.cf)+abs(ave.cg),_e545.ad);if(_e88<1f){let _e692=shoot;let _e693=b_auu(_e692,axt,_e88);return _e693;}
return axt;}
fn b_axu(axv:vec3f,axw:vec3f,axx:vec3f,axy:Bch,axz:f32,aya:f32,ayb:f32,ayc:f32,ayd:f32,aye:vec4f,ayf:f32,ayg:vec4f,ayh:vec4f,ayi:f32,ayj:f32,ayk:f32,ayl:vec2f,aym:f32)->Bdj{var n:vec3f;var pigment_2:vec3f;var rough_1:f32;var diffuse:f32=1f;var mirror:f32;var cavity_depth:f32=0f;var total_lichen:f32;var direct:vec3f;var local_18:bool;let _e20=u.bi;let azf=_e20.xyz;let _e24=u.bh;let azg=_e24.xyz-axw;let azh=length(azg);let azi=normalize(azg);let azj=1f-smoothstep(24f,36f,azh);n=axv;pigment_2=axx;rough_1=axz;mirror=aya;total_lichen=ayc;if(azj>0f){cavity_depth=saturate(-2.4f*axy.cj)*azj;let azk=dot(axx,vec3f(.3f,.6f,.1f));let _e55=pigment_2;let _e60=rough_1;let _e61=b_py(_e55,axy.cj,axy.ck,axy.cl.w,ayd,azj,_e60,ayh,ayi);pigment_2=_e61.xyz;rough_1=_e61.w;let _e70=n;let azm=(((((ayd*(1f-smoothstep(5.5f,8.5f,azh)))*smoothstep(.24f,.56f,abs(dot(_e70,azi))))*smoothstep(.008f,.095f,axy.cj))*smoothstep(.55f,.88f,axy.ck))*(1f-(.85f*ayj)))*azj;if(azm>.005f){let _e95=b_gm(ayk);let _e98=b_mz(aye,ayf,ayg,axy.cl.w,_e95,ayl,aym);let azp=_e98.x*azm;if(azp>.001f){let azq=vec3f(.26f,.29f,.23f)*clamp((azk*2f)+.42f,.48f,1.25f);let _e115=pigment_2;pigment_2=mix(_e115,azq,.6f*azp);let _e119=total_lichen;total_lichen=max(_e119,azp);let _e130=n.y;let azr=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=n;let azs=normalize(cross(azr,_e135));let _e138=n;let azt=cross(_e138,azs);let azu=(.22f*azm)*(1f-smoothstep(2f,5f,azh));let _e148=n;n=normalize(_e148-(azu*((azs*_e98.y)+(azt*_e98.z))));}
}
let azv=clamp(ayh.w*smoothstep(.01f,.25f,-(axy.cj)),0f,1f);let _e167=cavity_depth;let azw=(_e167*smoothstep(.58f,.84f,axz))*(1f-(.75f*azv));let _e177=cavity_depth;let azx=_e177*(1f-smoothstep(.58f,.8f,axz));let _e184=rough_1;let _e185=total_lichen;rough_1=saturate(_e184+(azj*(((.14f*_e185)-(.1f*axy.cl.z))-(.08f*axy.cl.w))));let _e201=rough_1;let _e202=total_lichen;rough_1=mix(_e201,.96f,saturate(.8f*_e202));let _e208=rough_1;rough_1=mix(_e208,.95f,saturate(.85f*ayj));let _e214=rough_1;rough_1=mix(_e214,.94f,azw);let _e217=rough_1;rough_1=mix(_e217,.55f,.65f*azx);let _e222=mirror;mirror=max(_e222,.03f*azx);let _e226=mirror;let _e231=total_lichen;mirror=_e226*(((1f-(.86f*azw))*(1f-(.82f*_e231)))*(1f-(.88f*ayj)));let _e243=n;let _e244=rough_1;let _e245=b_ky(_e243,azi,azf,_e244);diffuse=mix(1f,_e245,azj);}
let _e248=pigment_2;let _e249=diffuse;direct=_e248*_e249;let _e252=n;let azy=dot(_e252,azf);let _e254=n;let azz=dot(_e254,azi);let baa=1f-saturate(azz);let _e259=rough_1;let _e265=cavity_depth;let bab=((smoothstep(.62f,.94f,_e259)*axy.ck)*(1f-(.85f*_e265)))*azj;let bac=(ayj*.92f)*azj;let bad=max(bab,bac);let _e276=pigment_2;let bae=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let baf=vec3f(.18f,.24f,.06f);let bag=mix(bae,baf,saturate(ayj*1.15f));let bah=mix(.11f,.24f,ayj);let bai=bag*((pow(baa,mix(4.2f,3f,ayj))*bad)*bah);if(min(azy,azz)>0f){local_18=ayb>0f;}else{local_18=false;}
let _e314=local_18;if _e314{let baj=normalize(azf+azi);let _e317=n;let bak=saturate(dot(_e317,baj));let _e320=mirror;if(_e320>0f){let bal=1f-saturate(dot(baj,azi));let bam=((((bal*bal)*bal)*bal)*bal)*smoothstep(0f,.02f,aya);let _e335=mirror;let ban=mix(_e335,1f,bam)*(1f-((azj*saturate(-3f*axy.cj))*.7f));let _e348=rough_1;let _e349=rough_1;let bao=max(.08f,_e348*_e349);let bap=1f-((bak*bak)*(1f-(bao*bao)));let baq=bao*bao;let bar=vec2f(azy,azz)*sqrt(vec2(baq)+((1f-baq)*vec2f(azz*azz,azy*azy)));let bas=.5f/max(bar.x+bar.y,.000001f);let bat=((bao*bao)*bas)/(bap*bap);let _e383=direct;direct=mix(_e383,vec3(bat),ban);}
if(bad>.001f){let _e391=b_ln(mix(.55f,.72f,ayj),bak);let bav=.25f/max((azy+azz)-(azy*azz),.12f);let baw=(((pow(baa,mix(3f,2.4f,ayj))*_e391)*bav)*bad)*mix(.14f,.26f,ayj);let _e410=direct;direct=_e410+(bag*baw);}
}
let _e413=pigment_2;let _e414=direct;let _e415=rough_1;let _e416=mirror;let _e417=n;return Bdj(_e413,_e414,_e415,_e416,bai,_e417);}
fn b_bax(bay:f32,baz:f32)->f32{return min(1f,bay*(2.1f-(1.45f*baz)));}
fn tree_bark(bbc:vec3f,bbd:vec4f,bbe:vec3f,bbf:vec3f,bbg:vec3f,bbh:mat4x4f,bbi:mat4x4f,bbj:mat4x4f,bbk:mat4x4f,bbl:mat4x4f)->mat4x4f{let bbw=vec4(0f);u=Bam(bbh[0],bbh[1],bbh[2],bbh[3],bbi[0],bbi[1],bbi[2],bbi[3],bbj[0],bbj[1],bbj[2],bbj[3],bbk[0],bbk[1],bbk[2],bbk[3],bbl[0],bbl[1],bbl[2],bbl[3],vec4f(bbf,1f),vec4f(bbg,0f),vec4(0u),bbw,bbw,bbw,bbw,bbw,bbw,bbw);let bbx=bbd.w;let bby=normalize(bbd.yz);let bbz=bby*bbx;let bca=Bbr(bbe,bbc,vec3f(bbd.x,bby),vec4f(bbx,bbc.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bbz);let _e57=dpdy(bbz);let _e61=fwidth(bbd.x);let bcb=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.ao.x;let _e67=b_vu(_e66);let _e68=b_vx();let bcc=_e67*_e68;let _e74=u.ao.x;let _e78=u.ao.x;let _e79=b_es(bbx,_e78);let _e81=b_vz(bbc,bca.bu,bbx,_e74,_e79*bcc);let _e83=b_avc(bca,_e81,bcb,0f);let _e92=u.bc.x;let _e101=u.ay;let _e105=u.at.w;let _e110=u.ao.x;let _e112=b_axu(_e83.cn.ci,bbc,_e83.co,_e83.cn,_e83.cp,_e92,0f,_e83.cq,_e83.cu,_e83.cv,_e83.cw,_e83.cx,_e101,_e105,_e83.cy,_e110,bbz,bbd.x);let bcg=max(-(_e83.cn.cj),0f);let bch=max(dot(_e112.dp,bbg),0f);let _e125=u.ap.y;let _e126=b_bax(bcg,bch);let bci=1f-(_e125*_e126);return mat4x4f(vec4f(_e112.dk,_e112.dm),vec4f(_e112.dp,_e83.cr),vec4f(_e83.ct*bci,_e112.dn,0f,0f),bbw);}`;
