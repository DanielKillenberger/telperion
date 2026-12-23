/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const BARK = `struct Baf{aa:vec3f,
ab:vec3f,
ac:f32,
ad:f32,
ae:f32,
}
struct Bal{ag:f32,
ah:f32,
ai:f32,
aj:vec3f,
ak:vec3f,
}
struct Bbq{am:vec4f,
an:vec4f,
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
bi:vec4<u32>,
bj:vec4f,
bk:vec4f,
bl:vec4f,
bm:vec4f,
bn:vec4f,
bo:vec4f,
bp:vec4f,
}
struct Bbw{br:vec3f,
bs:vec3f,
bt:vec3f,
bu:vec4f,
bv:vec3f,
}
struct Bcg{bx:vec3f,
by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec2f,
cc:vec2f,
cd:vec4f,
ce:vec4f,
cf:vec4f,
}
struct Bcl{ch:vec3f,
ci:f32,
cj:f32,
ck:vec4f,
}
struct Bcy{cm:Bcl,
cn:vec3f,
co:f32,
cp:f32,
cq:f32,
cr:f32,
cs:f32,
ct:f32,
cu:vec4f,
cv:f32,
cw:vec4f,
cx:f32,
}
struct Bdc{cz:vec3f,
da:vec4f,
db:f32,
}
struct Bdi{dd:f32,
de:f32,
df:f32,
dg:vec3f,
dh:f32,
}
struct Bdp{dj:vec3f,
dk:vec3f,
dl:f32,
dm:f32,
dn:vec3f,
do_:vec3f,
}
const b_dq:f32=1040f;const b_dr:f32=-1048f;const b_ds:f32=.8f;const b_dt:bool=false;const b_du:vec2<i32>=vec2<i32>(1i,0i);const b_dv:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bbq;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_dz(dw:vec2f)->f32{var dy:vec3f;dy=fract(vec3f(dw.x,dw.y,dw.x)*.1031f);let _e9=dy;let _e10=dy;let _e11=dy;dy=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=dy.x;let _e22=dy.y;let _e25=dy.z;return fract((_e20+_e22)*_e25);}
fn b_ef(ea:vec2f)->f32{let ec=floor(ea);let ed=fract(ea);let ee=(ed*ed)*(vec2(3f)-(2f*ed));let _e10=b_dz(ec);let _e15=b_dz(ec+vec2f(1f,0f));let _e22=b_dz(ec+vec2f(0f,1f));let _e27=b_dz(ec+vec2f(1f,1f));return mix(mix(_e10,_e15,ee.x),mix(_e22,_e27,ee.x),ee.y);}
fn b_ei(eg:f32)->f32{return 1f-smoothstep(.5f,1f,eg);}
fn b_eo(ej:vec2f,ek:vec2f)->f32{let _e7=b_ei(max(ek.x,ek.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_ef(ej);return .5f+((_e11-.5f)*_e7);}
fn b_er(ep:vec2f)->f32{return smoothstep(.36f,.64f,ep.x*ep.x);}
fn b_ex(es:f32,et:f32)->f32{let ew=es/max(et,.0001f);return(smoothstep(0f,.0001f,et)*smoothstep(1f,2.5f,ew))*(.67f+(.33f*smoothstep(2.5f,20f,ew)));}
fn b_fg(ey:f32,ez:f32,fa:f32)->f32{let fe=smoothstep(.032f,.085f,ez)*smoothstep(.08f,.28f,ey);let ff=min(.003f+((.031f+(.021f*fe))*fa),.055f);let _e19=b_ex(ey,ez);return(_e19*smoothstep(0f,.02f,ez))*ff;}
fn b_fx(fh:f32,fi:f32,fj:f32,fk:f32,fl:f32,fm:f32)->f32{let ft=clamp((fh-fj)/max(fk,.000001f),0f,1f);let fu=(ft*ft)*(3f-(2f*ft));if(fl>0f){let fv=clamp((max(fi,0f)-fl)/max(fm,.000001f),0f,1f);let fw=1f-((fv*fv)*(3f-(2f*fv)));return select(fw,fu*fw,fj>0f);}
return select(0f,fu,fj>0f);}
fn b_gc(fy:f32,fz:f32)->f32{return select(0f,1f-smoothstep(fz,max(2f*fz,.000001f),fy),fz>0f);}
fn b_gl(gd:f32,ge:f32)->f32{let gh=clamp(ge,0f,1f);let gi=max(gd,0f);let gj=max(.0066f,.45f*gi);let gk=max(.0066f*(.32f+(.75f*gh)),(.45f*gi)*(.04f+(1.03f*gh)));return gk/gj;}
fn b_gp(gm:f32)->vec2f{let go=clamp(gm*12f,.36f,1.44f);return vec2f(go,go*1.3333334f);}
fn b_hi(gq:vec2f,gr:f32,gs:f32,gt:f32)->vec4f{let _e4=b_gp(gt);let gz=gq*gs;let ha=smoothstep(.08f,.28f,gs);let _e18=b_ef(vec2f(dot(gz,vec2f(.62f,-.48f)),(gr*.58f)+11.3f));let hb=_e18-.5f;let _e30=b_ef(vec2f(dot(gz,vec2f(-.44f,.66f))+7.1f,gr*.52f));let hc=_e30-.5f;let hd=vec2f(.24f*hb,.22f*hc)*ha;let _e46=b_ef(vec2f(dot(gz,vec2f(5.1f,3.7f)),gr*2.3f));let he=_e46-.5f;let hf=((gz/vec2(_e4.x))+vec2(.114f*he))+vec2(hd.x);let hg=((gr/_e4.y)+(.19f*he))+hd.y;let hh=.32f*(.36f/_e4.x);return vec4f(hf.x,hg+(hh*gz.y),hf.y+.37f,(hg-(hh*gz.x))+.57f);}
fn b_ie(hj:vec2f,hk:f32,hl:f32,hm:f32,hn:f32)->vec4f{var id:vec4f;let _e5=b_hi(hj,hk,hl,hm);id=_e5;let ht=clamp(hn,0f,1f)*smoothstep(.035f,.12f,hl);if(ht>.001f){let hu=hj*hl;let hv=dot(hu,vec2f(3.4f,-2.6f))+(hk*1.9f);let hw=dot(hu,vec2f(2.1f,3.1f))-(hk*1.35f);let hx=smoothstep(.28f,.92f,sin(hw)*sin((hv*.65f)+1.1f));let hy=((.105f*ht)*hx)*cos(hv);let hz=((-.072f*ht)*hx)*sin(hw);let ia=dot(hu,vec2f(-2.8f,3.6f))+(hk*1.15f);let ib=smoothstep(.42f,.96f,cos(ia)*sin((hk*2.4f)-(hv*.4f)));let ic=((.068f*ht)*ib)*sin(ia);let _e74=id;id=_e74+vec4f(hy+ic,hz,-(hy+ic),hz);}
let _e80=id;return _e80;}
fn b_ix(if_:vec2f,ig:vec2f)->vec3f{let ij=floor(if_);let ik=fract(if_);let _e4=b_dz(ij);let _e9=b_dz(ij+vec2f(1f,0f));let _e14=b_dz(ij+vec2f(0f,1f));let _e19=b_dz(ij+vec2f(1f,1f));let ip=(ik*ik)*(vec2(3f)-(2f*ik));let iq=(6f*ik)*(vec2(1f)-ik);let ir=mix(vec2f(_e4,_e14),vec2f(_e9,_e19),ip.x);let is=mix(ir.x,ir.y,ip.y);let it=iq*vec2f(mix(_e9-_e4,_e19-_e14,ip.y),ir.y-ir.x);let iu=ig*ig;let iv=vec2(1f)/(vec2(1f)+(.13461539f*iu));let iw=vec2(1f)/(vec2(1f)+(.41666666f*iu));return vec3f(.5f+(((is-.5f)*iv.x)*iv.y),(it*iw)*iv.yx);}
fn b_ju(iy:vec2f,iz:f32,ja:vec2f,jb:vec2f)->vec3f{var jt:vec3f;let jg=jb/vec2(iz);let jh=jg*vec2f(1.65f,.23f);let ji=ja*jh;let _e16=b_ei(.5f*max(ji.x,ji.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_ix(iy*jh,ji);jt=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let jl=ja*(2.7f*jg);let _e41=b_ei(.5f*max(jl.x,jl.y));if(_e41>0f){let _e47=b_ix(iy*(2.7f*jg),jl);let _e48=jt;jt=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let jo=jg*vec2f(13f,4f);let jp=ja*jo;let _e69=b_ei(max(jp.x,jp.y));if(_e69>0f){let jr=(iy*jo)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_ix(jr,jp);let _e80=jt;jt=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=jt;return _e93;}
fn b_la(jv:vec2f,jw:vec2f,jx:f32,jy:f32,jz:f32,ka:vec2f)->vec3f{var kz:vec3f=vec3(0f);let kh=jy*(1f-(.92f*jz));let ki=ka/vec2f(.36f,.48f);let kj=mix(vec2f(42f,290f),vec2f(225f,38f),kh)*ki;let kk=jw*kj;let _e29=b_ei(.85f*max(kk.x,kk.y));if(_e29>0f){let _e36=b_ix(jv*kj,kk);let _e42=b_ei(1.6f*max(kk.x,kk.y));let ko=_e36.x-.5f;let kp=mix(ko,(.19f-abs(ko))*1.4f,.55f*_e42);let kq=mix(1f,1.35f*clamp(-(ko)*6f,-1f,1f),.45f*_e42);let _e66=kz;kz=_e66+(_e29*vec3f(kp,(_e36.y*kq)*mix(.3f,.82f,kh),(_e36.z*kq)*mix(.72f,.26f,kh)));}
let kr=mix(vec2f(175f,620f),vec2f(620f,230f),kh)*ki;let ks=jw*kr;let _e96=b_ei(.95f*max(ks.x,ks.y));let kt=_e96*(1f-smoothstep(.00035f,.0014f,jx));if(kt>0f){let _e110=b_ix((jv*kr)+vec2f(7.3f,13.1f),ks);let _e111=kz;kz=_e111+(kt*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let kv=mix(vec2f(460f,1420f),vec2f(1480f,520f),kh)*ki;let kw=jw*kv;let _e140=b_ei(.95f*max(kw.x,kw.y));let kx=_e140*(1f-smoothstep(.00018f,.00072f,jx));if(kx>0f){let _e154=b_ix((jv*kv)+vec2f(-19.4f,27.8f),kw);let _e155=kz;kz=_e155+(kx*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,kh),_e154.z*mix(1.2f,.48f,kh)));}
let _e174=kz;return _e174;}
fn b_lp(lb:vec3f,lc:vec3f,ld:vec3f,le:f32)->f32{let lj=saturate(dot(lb,ld));let lk=saturate(dot(lb,lc));let ll=max(0f,dot(lc,ld)-(lj*lk));let lm=(.36f*le)*le;let ln=1f-((.5f*lm)/(lm+.33f));let lo=(.45f*lm)/(lm+.09f);return ln+((lo*ll)/max(.22f,max(lj,lk)));}
fn b_lw(lq:f32,lr:f32)->f32{let lu=1f/max(lq,.18f);let lv=max(1f-(lr*lr),.0001f);return((2f+lu)*pow(lv,.5f*lu))/6.2831855f;}
fn b_nb(lx:vec2f,ly:vec2f,lz:f32,ma:vec2f)->vec3f{let mf=vec2f(11f,14f)*(ma/vec2f(.36f,.48f));let mg=max(ly.x*mf.x,ly.y*mf.y);let _e21=b_ei(mg*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let mj=lx*mf;let mk=floor(mj);let _e34=b_dz(mk+vec2f(89.2f,23.4f));let ml=smoothstep(.68f,.82f,_e34);if(ml<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_dz(mk+vec2f(17.3f,41.9f));let _e54=b_dz(mk+vec2f(53.1f,11.7f));let mo=((mj-mk)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let mp=dot(mo,mo);if(mp>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let mq=sqrt(mp);let mr=atan2(mo.y,mo.x);let ms=_e49*6.2831855f;let mt=((1f+(.18f*cos((5f*mr)+ms)))+(.12f*sin((9f*mr)-ms)))+(.1f*clamp(lz,-.5f,.5f));let mu=(.16f+(.13f*_e54))*mt;let mv=max(mg*.95f,mu*.22f);let mw=1f-smoothstep(mu-mv,mu+(.4f*mv),mq);let mx=smoothstep(mu*.55f,mu*.88f,mq)*mw;let my=mw*((.72f+(.35f*mx))+(.22f*clamp(lz,-.4f,.4f)));let mz=mo/vec2(max(mq,.02f));let na=((mx*(1f-smoothstep(mu*.84f,mu+(.35f*mv),mq)))*ml)*_e21;return vec3f(mix(.038f,saturate(my)*ml,_e21),mz.x*na,mz.y*na);}
fn b_nu(nc:vec4f,nd:f32,ne:vec4f,nf:f32,ng:vec2f,nh:vec2f,ni:f32)->vec3f{var nt:vec3f=vec3(0f);let _e16=b_ef(vec2f(dot(nh,vec2f(.72f,-.54f)),(ni*.65f)+4.3f));let _e26=b_ef(vec2f(dot(nh,vec2f(-.48f,.86f))+13.7f,ni*1.35f));let ns=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(ns<=.005f){return vec3(0f);}
if(nd<1f){let _e46=b_nb(nc.xy,ne.xy,nf,ng);nt=_e46;}
if(nd>0f){let _e49=nt;let _e52=b_nb(nc.zw,ne.zw,nf,ng);nt=mix(_e49,_e52,nd);}
let _e54=nt;return _e54*ns;}
fn b_pz(nv:f32,nw:f32,nx:f32,ny:f32,nz:f32,oa:f32,ob:f32,oc:f32,od:f32,oe:f32,of_:f32,og:vec2f,oh:f32,oi:vec2f)->Baf{var pw:bool;var px:bool;var py:bool;let ox=clamp(of_,0f,1f);let oy=smoothstep(-.42f,.65f,-(ny));let oz=(smoothstep(.1f,.82f,ny)*smoothstep(.45f,2.8f,nv))*od;let pa=smoothstep(.12f,.7f,nx);let pb=smoothstep(.018f,.095f,nw);let pc=pb*(1f-smoothstep(.2f,(2.6f+nw)+(1.5f*ox),nv));if(pc<=0f){pw=oc<=.001f;}else{pw=false;}
let _e52=pw;if _e52{px=nv>.36f;}else{px=false;}
let _e58=px;if _e58{py=oz<=.01f;}else{py=false;}
let _e64=py;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let pd=vec2f(dot(og,vec2f(.76f,-.65f)),oh)*4.4f;let _e84=b_eo(pd,oi*4.4f);let pf=vec2f(dot(og,vec2f(-.55f,.83f))+3.7f,oh)*14f;let _e96=b_eo(pf,oi*14f);let _e113=b_eo(vec2f(dot(og,vec2f(.82f,.57f))*12f,oh*1.15f),vec2f(oi.x*12f,oi.y*1.15f));let pi=clamp(((.46f*oy)+(.86f*pa))+(.8f*ox),0f,1f);let pj=((((_e84+(.24f*(_e96-.5f)))+(.34f*oa))+(.32f*(1f-ob)))+(.2f*oe))+(.42f*ox);let pk=smoothstep(.32f,.78f,pj);let pl=clamp((((pc*pi)*od)*pk)*(((.44f+(.38f*(1f-nz)))+(.36f*pa))+(.48f*ox)),0f,.84f);let pm=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pa),0f,1f));let pn=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,nw);let po=clamp((((.62f*oc)*(.5f+(.5f*_e113)))+((((pc*(1f-ob))*.28f)*pn)*(.55f+(.45f*oy))))+((((pb*oy)*.14f)*pn)*(1f-smoothstep(1.2f,6f,nv))),0f,.56f);let pp=(.23f+(.12f*_e84))+(.16f*ox);let pq=smoothstep(.015f,.085f,nw)*(1f-smoothstep(.01f,pp,nv));let pr=(smoothstep(.01f,.1f,nw)*(1f-smoothstep(.12f,(.85f+nw)+(.5f*ox),nv)))*saturate(((.65f+oa)+(1f-nz))+(.45f*ox));let ps=clamp(max(pr,max(.76f*pq,.52f*po)),0f,1f);let pt=vec3(1f)+((oz*((.09f*smoothstep(.35f,.85f,_e84))*(1f-oa)))*vec3f(1.05f,1f,.92f));let pu=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*pq);let pv=vec3(1f-(.4f*po));return Baf((pt*pu)*pv,pm,pl,ps,po);}
fn b_qe(qa:f32,qb:f32)->f32{return 1f-pow(1f-qa,(4f*qb)*qb);}
fn b_rj(qf:vec3f,qg:f32,qh:f32,qi:f32,qj:f32,qk:f32,ql:f32,qm:vec4f,qn:f32)->vec4f{var rh:vec3f;var ri:f32;rh=qf;ri=ql;if(qk>0f){let qx=saturate(-2.4f*qg)*qk;let qy=saturate(2.8f*qg)*qk;let qz=dot(qf,vec3f(.3f,.6f,.1f));let ra=(qx*smoothstep(.94f,.3f,qh))*qj;let rb=vec3f(.3f,.135f,.055f)*clamp((qz*3.4f)+.26f,.3f,1.45f);let _e43=rh;rh=mix(_e43,rb,.54f*ra);let rc=clamp(qm.w,0f,1f);let rd=1f-(.55f*clamp(qn,0f,1f));let re=clamp(((rc*ra)*rd)*1.15f,0f,.92f);let _e65=rh;rh=mix(_e65,qm.xyz,re);let _e68=ri;let _e69=ri;ri=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*re);let _e78=rh;rh=_e78*(vec3(1f)-(qx*vec3f(.11f,.2f,.28f)));let rf=1f+(.45f*clamp(qn,0f,1f));let rg=(vec3(qz*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=rh;rh=mix(_e108,rg,clamp((.28f*rf)*qy,0f,.52f));let _e116=ri;ri=mix(_e116,clamp(.9f+(.06f*clamp(qn,0f,1f)),.9f,.97f),qy);let _e128=rh;rh=_e128*(1f+((qk*qj)*clamp(.2f*qi,-.18f,.22f)));}
let _e139=rh;let _e140=ri;return vec4f(_e139,_e140);}
fn b_se(rk:f32,rl:f32,rm:f32,rn:f32,ro:f32,rp:f32,rq:f32,rr:f32,rs:f32)->f32{let sc=saturate(-1.85f*rk);let sd=rn+(ro*(((sc*(.5f+(.5f*rp)))-(1.4f*rk))+(.36f*rm)));return saturate((mix(sd,rl,rq)+((.55f*ro)*rr))-(.28f*rs));}
fn b_sn(sf:f32,sg:f32,sh:f32,si:f32)->f32{let _e6=b_fg(sf,sg,sh);return(1.8f*si)*_e6;}
fn b_sq(so:f32)->f32{return smoothstep(.14f,.24f,so);}
fn b_sx(sr:f32,ss:f32,st:f32)->f32{let _e3=b_sq(st);return(_e3*smoothstep(.025f,.065f,sr))*smoothstep(.005f,.01f,ss);}
fn b_ta(sy:f32)->f32{return max(4f*sy,.005f);}
fn b_th(tb:f32,tc:f32,td:f32)->f32{let _e6=b_gp(tc);return log2(max(((.75f*tb)*td)/_e6.x,1f));}
fn b_tm(ti:f32,tj:f32)->f32{return ti/max(.0066f,.45f*tj);}
fn b_ue(tn:f32,to:f32,tp:f32,tq:f32,tr:f32,ts:f32,tt:f32)->f32{let ub=min(tr,.085f)*smoothstep(.015f,.11f,tq);let uc=smoothstep(.6f,2f,to/max(tp,.000001f));let ud=mix(1f-smoothstep(3.5f,8f,tn),uc,tt);let _e30=b_ei(tp/max(.0001f,.84f*ub));return(ud*_e30)*smoothstep(.32f,.88f,ts);}
fn b_un(uf:f32,ug:f32,uh:f32,ui:f32)->f32{return mix(uh,ui,uf/max(uf-ug,.000001f));}
fn b_ux(uo:f32,up:f32,uq:f32,ur:f32)->f32{let uw=(uo-up)-(uq*ur);return smoothstep(.025f,.12f+(uq*.13f),uw);}
fn b_vh(uy:f32,uz:f32,va:f32,vb:f32)->f32{let vg=((uy*uz)*smoothstep(0f,.22f,va))*vb;return 1f-(.72f*vg);}
fn b_vm(vi:vec3f)->vec2f{var vl:u32;let vk=bitcast<vec3<u32>>(vec3<i32>(vi));vl=(((vk.x*2654435769u)+(vk.y*2246822507u))+(vk.z*3266489909u))+1757159915u;let _e17=vl;let _e18=vl;vl=(_e17^(_e18>>16u))*2146121005u;let _e24=vl;let _e25=vl;vl=(_e24^(_e25>>15u))*2221713035u;let _e31=vl;let _e32=vl;vl=_e31^(_e32>>16u);let _e36=vl;let _e40=vl;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_vp(vn:vec2f)->f32{return fract((vn.x*91.6875f)+(vn.y*13.875f));}
fn b_wo(vq:vec3f,vr:vec3f,vs:bool)->Bal{var wd:f32=4096f;var we:f32=4096f;var wf:vec3f=vec3(0f);var wg:vec3f=vec3(0f);var wh:f32=0f;var wi:i32=-1i;var wj:i32;var wk:i32;var wl:vec3f;var wm:f32;var wn:f32;let vw=floor(vq);loop{let _e18=wi;if(_e18<=1i){}else{break;}
{wj=-1i;loop{let _e23=wj;if(_e23<=1i){}else{break;}
{wk=-1i;loop{let _e28=wk;if(_e28<=1i){}else{break;}
{let _e31=wk;let _e33=wj;let _e35=wi;let vx=vw+vec3f(f32(_e31),f32(_e33),f32(_e35));wl=vec3f();wm=f32();wn=f32();if vs{let _e45=b_vm(vx);wl=vec3f(_e45,fract((_e45.x*43.6875f)+(_e45.y*71.3125f)));wm=mix(.72f,1.28f,fract((_e45.x*17.3125f)+(_e45.y*31.125f)));let _e66=b_vp(_e45);wn=_e66;}else{let _e74=b_dz(vx.xy+(vec2f(37f,17f)*vx.z));let _e86=b_dz((vx.xy+(vec2f(11f,29f)*vx.z))+vec2f(53.1f,91.7f));wl=vec3f(_e74,_e86,fract((_e74*43.7f)+(_e86*71.3f)));wm=mix(.72f,1.28f,fract((_e74*17.3f)+(_e86*31.1f)));wn=fract((_e74*91.7f)+(_e86*13.9f));}
let _e112=wl;let wb=(((vx+vec3(.15f))+(.7f*_e112))-vq)*vr;let _e119=wm;let _e120=wm;let wc=dot(wb,wb)/(_e119*_e120);let _e123=wd;if(wc<_e123){let _e125=wd;we=_e125;let _e126=wf;wg=_e126;wd=wc;wf=wb;let _e127=wn;wh=_e127;}else{let _e128=we;if(wc<_e128){we=wc;wg=wb;}
}
}
continuing{let _e131=wk;wk=_e131+1i;}
}
}
continuing{let _e134=wj;wj=_e134+1i;}
}
}
continuing{let _e137=wi;wi=_e137+1i;}
}
let _e139=we;let _e141=wd;let _e146=wg;let _e147=wf;let _e153=wh;let _e155=wf.z;let _e160=wg;let _e161=wf;let _e162=wg;return Bal((.5f*(sqrt(_e139)-sqrt(_e141)))/max(length(_e146-_e147),.001f),_e153,_e155/max(vr.z,.001f),_e160,_e161-_e162);}
fn b_wr(wp:f32)->f32{return smoothstep(.012f,.032f,wp);}
fn b_wt()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let ws=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(ws+_e23));}
fn b_xg(wu:vec3f,wv:vec3f,ww:f32,wx:f32,wy:f32)->Bcg{let xe=normalize(wv.yz);let _e8=b_ie(xe,wv.x,ww,wx,wy);let _e9=dpdx(wu);let _e10=dpdy(wu);let _e11=dpdx(wv);let _e12=dpdy(wv);let _e13=dpdx(xe);let _e14=dpdy(xe);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bcg(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_xl(xh:f32,xi:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_fx(xh,xi,_e5,_e9,_e13,_e17);return _e18;}
fn b_xp(xm:f32)->f32{var xo:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;xo=_e26>0f;}else{xo=true;}
let _e30=xo;return select(_e4,mix(_e8,_e12,xm),_e30);}
fn b_xs(xq:f32)->f32{return smoothstep(.004f,.015f,xq);}
fn b_xx(xt:f32,xu:f32)->f32{let _e5=u.an.x;let _e6=b_wt();let _e8=b_sx(xt,_e5,xu*_e6);return _e8;}
fn b_xy()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_yf(xz:f32,ya:f32,yb:f32)->f32{let _e6=u.an.x;let _e10=u.ao.z;let _e11=b_xy();let _e18=b_sn(xz,_e6,ya,_e10*(1f+(_e11*(1f-yb))));return _e18;}
fn b_yp(yg:vec4f,yh:f32,yi:i32,yj:f32)->f32{var yo:f32=0f;if(yh<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,yg.xy,yj);yo=_e11.z;}
if(yh>0f){let _e15=yo;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,yg.zw,yj);yo=mix(_e15,_e19.z,yh);}
let _e22=yo;return _e22-.5019608f;}
fn b_zi(yq:vec4f,yr:vec4f,ys:f32,yt:i32,yu:f32,yv:f32)->f32{var zf:f32;var zg:f32=0f;var zh:i32=1i;let _e7=b_yp(yq,ys,yt,yu);zf=.49803922f-_e7;loop{let _e14=zg;if(_e14<1f){}else{break;}
{let _e17=zh;let zd=min(1f,f32(_e17)*yv);let _e25=b_yp(yq-(zd*yr),ys,yt,yu);let ze=(.49803922f-zd)-_e25;if(ze<=0f){let _e29=zf;let _e30=zg;let _e31=b_un(_e29,ze,_e30,zd);zg=_e31;break;}
zf=ze;zg=zd;}
continuing{let _e33=zh;zh=_e33+1i;}
}
let _e35=zg;return _e35;}
fn b_aac(zj:vec4f,zk:vec4f,zl:f32,zm:i32,zn:f32,zo:f32,zp:f32)->f32{var aaa:f32=0f;var aab:i32=1i;let zx=.49803922f-zo;loop{let _e13=aab;if(_e13<=3i){}else{break;}
{let _e16=aab;let _e17=aab;let zy=.075f*f32(_e16*_e17);let _e24=b_yp(zj+(zy*zk),zl,zm,zn);let _e25=aaa;let _e26=b_ux(_e24,zx,zy,zp);aaa=max(_e25,_e26);}
continuing{let _e29=aab;aab=_e29+1i;}
}
let _e31=aaa;return _e31;}
fn b_acq(aad:vec3f,aae:f32,aaf:vec3f,aag:vec3f,aah:vec2f,aai:f32,aaj:f32,aak:f32,aal:f32,aam:i32,aan:f32,aao:Bcg)->Bdc{var acn:f32=0f;var aco:f32=0f;var acp:bool;let abb=aao.bx;let abc=aao.by;let abd=normalize(aad.yz);let abe=aao.cd;let abf=aao.ce;let abg=aao.cf;let _e21=u.bg;let abh=_e21.xyz-aaf;let abi=normalize(abh);let abj=dot(abi,aag);let abk=max(aah.x,aah.y);let abl=length(abh);let _e30=b_sx(aae,aal,aaj);let _e36=b_sq(aaj);let _e37=b_ue(abl,aai,abk,aae,aal,abj,_e36);let abn=(1f-(_e30*(1f-aak)))*_e37;let _e44=b_ei(abk/max(.84f*aal,.0001f));let abo=mix(abn,_e44,_e30);if((aai*max(abn,abo))<=0f){return Bdc(aad,abe,1f);}
let abp=cross(abc,aag);let abq=cross(aag,abb);let abr=dot(abb,abp);let abs_=sign(abr)/max(abs(abr),.0000000001f);let abt=vec2f(dot(abi,abp),dot(abi,abq))*((abs_*aai)/max(abj,.38f));let abu=((abf*abt.x)+(abg*abt.y))*abn;let _e74=b_er(abd);let abw=1f-smoothstep(2.8f,4.5f,abl);let _e80=b_gp(aal);let _e90=textureDimensions(bark_atlas_a,0i);let aby=max(aah.x/_e80.x,aah.y/_e80.y)*f32(_e90.x);let abz=log2(max(max(1f,aai/.006f),4f*abl));let aca=log2(max(1f,2f*abl));let acb=max(mix(abz,aca,abw),log2(max(1f,aby)));let acc=mix(8f,12f,smoothstep(.012f,.042f,aai));let acd=mix(4f,acc,abw);let ace=1f/acd;if(abn>0f){let _e129=b_zi(abe+(.49803922f*abu),abu,_e74,aam,acb,ace);acn=_e129;}else{let _e130=b_yp(abe,_e74,aam,acb);acn=.49803922f-_e130;}
let _e132=acn;let acg=select(0f,_e132-.49803922f,abn>0f);let ach=abe-(acg*abu);let _e142=u.bh;let aci=_e142.xyz;let acj=dot(aag,aci);if(acj>0f){acp=aan>0f;}else{acp=false;}
let _e154=acp;if _e154{let ack=vec2f(dot(aci,abp),dot(aci,abq))*(abs_*aai);let acl=(abf*ack.x)+(abg*ack.y);let _e165=acn;let _e166=b_aac(ach,acl,_e74,aam,acb,_e165,acj);aco=_e166;}
let acm=aad-(((aao.bz*abt.x)+(aao.ca*abt.y))*(acg*abn));let _e177=aco;let _e178=b_vh(aan,abo,acj,_e177);return Bdc(acm,ach,_e178);}
fn b_acv(acr:f32)->f32{let act=1.1f*acr;if(act<.1f){return(5f*act)*act;}
let acu=max(act-1f,0f);return(act-.05f)-((5f*acu)*acu);}
fn b_ada(acw:f32,acx:f32)->f32{return clamp(((1.1f*acw)-acx)/.1f,0f,1f);}
fn b_ade(adb:f32)->f32{let add=clamp(adb,0f,1f);return(((add*add)*add)*(1f-(.5f*add)))+max(adb-1f,0f);}
fn b_adq(adf:f32,adg:f32,adh:f32)->f32{let adl=max(adh,.001f);if(adg<.001f){return smoothstep(-1f-adl,-1f+adl,adf)*(1f-smoothstep(1f-adl,1f+adl,adf));}
let adm=adf+(.5f*adg);let adn=adf-(.5f*adg);let _e32=b_ade(((adm+1f)+adl)/(2f*adl));let _e39=b_ade(((adn+1f)+adl)/(2f*adl));let ado=_e32-_e39;let _e47=b_ade(((adm-1f)+adl)/(2f*adl));let _e54=b_ade(((adn-1f)+adl)/(2f*adl));let adp=_e47-_e54;return((2f*adl)*(ado-adp))/adg;}
fn b_afq(adr:vec2f,ads:f32,adt:f32,adu:vec2f,adv:vec4f,adw:vec2<i32>)->vec2f{var afm:vec2f=vec2(1f);var afn:i32;var afo:i32;var afp:i32;let aed=.5f*adv.y;let aee=.06f*adv.y;let aef=aed/.8f;let aeg=max(1f/max(adv.x,.001f),aee/.3f);let _e24=b_acv(.8f);let aei=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aee/aeg);let aej=vec2(1f-exp(-(aei)));let _e48=b_ei(max(adu.x/min(.5f*adt,adv.y),adu.y/aeg));if(_e48<=0f){return aej;}
let ael=vec3f((adr*adt)/vec2(aef),ads/aeg);let aem=floor(ael);let aen=vec2f(-(adr.y),adr.x);let aeo=min(i32(ceil(((.5f*adu.x)/aef)+.8f)),adw.x);let aep=fract(ael.z);let aeq=(((.5f*adu.y)/aeg)+.15f)+((1.15f*aee)/aeg);let aer=vec2<i32>(max(i32(ceil((aep-aeq)-.5f)),-(adw.y)),min(i32(floor((aep+aeq)-.5f)),adw.y));if(aer.x>aer.y){return aej*(1f-_e48);}
let aes=adt/aef;afn=-(aeo);loop{let _e111=afn;if(_e111<=aeo){}else{break;}
{afo=-(aeo);loop{let _e115=afo;if(_e115<=aeo){}else{break;}
{let _e118=afo;let _e120=afn;let aet=aem.xy+vec2f(f32(_e118),f32(_e120));if(abs(length(aet+vec2(.5f))-aes)>1.5f){continue;}
afp=aer.x;loop{let _e134=afp;if(_e134<=aer.y){}else{break;}
{let _e138=afp;let aeu=vec3f(aet,aem.z+f32(_e138));let _e153=b_dz((aeu.xy+(vec2f(29f,13f)*aeu.z))+vec2f(3.1f,47.9f));let _e165=b_dz((aeu.xy+(vec2f(17f,37f)*aeu.z))+vec2f(71.3f,23.7f));let _e173=b_ada(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let aey=aeu+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let aez=(aey-ael)*vec3f(aef,aef,aeg);let afa=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let afb=dot(aez.xy,adr)/(aed*afa);let afc=sqrt(max(1f-(afb*afb),0f));if(afc<=0f){continue;}
let afd=(aed*afa)*afc;let afe=(aee*afa)*afc;let aff=dot(aez.xy,aen)/afd;let afg=aez.z/afe;let afh=adu.x/afd;let afi=smoothstep(.58f,1f,abs(aff));let afj=1f+(((.21f-afi)*.7f)*(1f-smoothstep(.1f,.7f,afh)));let _e242=b_adq(aff,afh,.065f);let _e248=b_adq(afg/afj,adu.y/(afe*afj),.15f);let afk=_e242*_e248;let _e251=b_adq(aff,afh,.38f);let _e255=b_adq(afg,adu.y/afe,1f);let afl=_e251*_e255;let _e257=afm;afm=_e257*(vec2(1f)-(vec2f(afk,afl)*_e173));}
continuing{let _e265=afp;afp=_e265+1i;}
}
}
continuing{let _e268=afo;afo=_e268+1i;}
}
}
continuing{let _e271=afn;afn=_e271+1i;}
}
let _e273=afm;return mix(aej,vec2(1f)-_e273,_e48);}
fn b_aga(afr:vec2f,afs:f32,aft:f32,afu:vec2f)->f32{let _e6=u.az;let _e8=b_afq(afr,afs,aft,afu,_e6,b_du);let afz=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*afz;}
fn b_agl(agb:vec2f,agc:f32,agd:f32,age:vec2f)->f32{var agj:bool;var agk:bool;if false{let _e10=u.az.z;agj=_e10<=0f;}else{agj=true;}
let _e14=agj;if!(_e14){let _e21=u.az.y;agk=_e21<=0f;}else{agk=true;}
let _e25=agk;if _e25{return 0f;}
let _e27=b_aga(agb,agc,agd,age);return _e27;}
fn b_agq(agm:f32,agn:f32)->f32{let _e5=u.an.x;let _e6=b_fg(agm,_e5,agn);let _e7=b_xy();return _e6*(1f+_e7);}
fn b_ahj(agr:vec2f,ags:f32,agt:f32,agu:f32,agv:vec2f,agw:f32)->f32{let _e9=u.an.x;let _e10=b_gp(_e9);let _e14=u.an.x;let _e15=b_hi(agr,ags,agt,_e14);let _e16=b_agq(agt,agu);let _e26=textureDimensions(bark_atlas_a,0i);let ahg=max(agv.x/_e10.x,agv.y/_e10.y)*f32(_e26.x);let ahh=log2(max(max(1f,_e16/.006f),ahg));let _e36=b_er(agr);let _e40=u.bi.x;let _e42=b_yp(_e15,_e36,i32(_e40),ahh);return(_e16*_e42)-agw;}
fn b_ajc(ahk:vec3f,ahl:vec3f,ahm:vec3f,ahn:vec3f,aho:vec3f,ahp:vec3f,ahq:vec3f,ahr:f32,ahs:vec2f,aht:f32,ahu:f32,ahv:vec2f)->vec3f{var aiz:bool;var aja:f32;var ajb:u32=0u;let _e14=u.bg;let aii=normalize(_e14.xyz-ahq);let aij=dot(ahn,aii);let aik=aii-(ahn*aij);let ail=length(aik);if!(ail<.0001f){aiz=aij<=0f;}else{aiz=true;}
let _e30=aiz;if _e30{return ahk;}
let aim=cross(ahp,ahn);let ain=cross(ahn,aho);let aio=dot(aho,aim);let aip=sign(aio)/max(abs(aio),.0000000001f);let aiq=aik/vec3(ail);let air=vec2f(dot(aiq,aim),dot(aiq,ain))*aip;let ais=max((ahs.x+ahs.y)-ahr,0f);let _e54=u.ao.z;aja=((_e54*ais)*ail)/max(aij,.3f);loop{let _e63=ajb;if(_e63<2u){}else{break;}
{let _e66=aja;let ait=air*_e66;let aiu=(ahk-(ait.x*ahl))-(ait.y*ahm);let aiv=normalize(aiu.yz);let _e78=b_agl(aiv,aiu.x,aht,ahv);let _e79=b_ahj(aiv,aiu.x,aht,ahu,ahv,_e78);let aix=max((ahs.x+ahs.y)-_e79,0f);let _e86=aja;let _e90=u.ao.z;aja=mix(_e86,((_e90*aix)*ail)/max(aij,.3f),.5f);}
continuing{let _e98=ajb;ajb=_e98+1u;}
}
let _e101=aja;let aiy=air*_e101;return(ahk-(aiy.x*ahl))-(aiy.y*ahm);}
fn b_ajq(ajd:vec2f,aje:vec2f,ajf:vec2f,ajg:i32,ajh:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ajn=f32(_e7.x);let ajo=log2(ajn)+(.25f*log2(max(dot(aje,aje)*dot(ajf,ajf),.000000000000000000000001f)));let _e21=b_ta(0f);let _e22=b_th(_e21,ajh,ajn);let ajp=max(_e22,ajo);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ajd,ajp);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_akm(ajr:vec2f,ajs:vec2f)->vec4f{var akl:vec4f;let ajv=vec2f(830f,510f);let _e7=b_ix(ajr*ajv,ajs*ajv);let ajx=_e7.x-.5f;let ajy=vec2f(1460f,215f);let ajz=ajs*ajy;let _e21=b_ix((ajr*ajy)+(vec2f(.58f,.09f)*ajx),ajz);let _e25=b_ei(max(ajz.x,ajz.y));let akc=_e25*(_e21.x-.5f);let _e37=b_ei(max(ajs.x*ajv.x,ajs.y*ajv.y));let ake=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);akl=vec4f((.78f*akc)+((.72f*ajx)*_e37),ake,0f);let akf=vec2f(1930f,2990f);let akg=ajs*akf;let _e67=b_ei(max(akg.x,akg.y));if(_e67>0f){let aki=vec2f(.72f*ajx,.85f*akc);let _e81=b_ix(((ajr*akf)+aki)+vec2f(37.1f,16.3f),akg);let akk=smoothstep(.68f,.95f,_e81.x);let _e86=akl;akl=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*akk));}
let _e102=akl;return _e102;}
fn b_alj(akn:vec2f,ako:f32,akp:f32,akq:vec2f,akr:f32)->vec4f{var ali:vec4f=vec4(0f);let akx=akn*akp;let _e17=b_eo(vec2f(dot(akx,vec2f(319f,248f)),ako*81f),akq*vec2f(405f,81f));let aky=_e17-.5f;if(akr<1f){let _e27=b_akm(vec2f(akx.x,ako),akq);ali=_e27*vec4f(1f,-(akn.y),1f,1f);}
if(akr>0f){let _e43=b_akm(vec2f(akx.y,ako)+vec2f(.031f,.113f),akq);let _e44=ali;ali=mix(_e44,_e43*vec4f(1f,akn.x,1f,1f),akr);}
let ala=ako*37f;let _e57=b_dz(vec2f(floor(ala),17f));let alc=dot(akn,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ald=(fract(ala)-(.23f+(.54f*_e57)))+(.032f*alc);let _e78=ali.x;let ale=(ald*38f)+(.46f*_e78);let _e88=b_ei(akq.y*1600f);let _e91=ali.x;let alf=(smoothstep(-.32f,.84f,alc)*_e88)*smoothstep(-.5f,.1f,aky+_e91);let alg=1f-smoothstep(0f,1f,abs(ale));let alh=1f-smoothstep(0f,1f,abs(ale-.85f));let _e111=ali;return _e111+vec4f((.56f*aky)+(alf*((.39f*alh)-(.57f*alg))),0f,(alf*.18f)*(alg-alh),0f);}
fn b_aoq(alk:vec3f,all_:Bdc,alm:f32,aln:Bcg,alo:vec3f,alp:f32,alq:f32,alr:i32,als:vec2f,alt:vec3f,alu:f32,alv:f32,alw:f32)->Bcl{var aoh:vec4f=vec4(0f);var aoi:vec4f=vec4(0f);var aoj:vec4f=vec4(0f);var aok:vec2f;var aol:vec2f=vec2(0f);var aom:vec3f;var aon:vec3f=vec3(0f);var aoo:vec3f=vec3(0f);var aop:vec2f;let amk=normalize(alk.yz);let aml=all_.da;let _e16=b_er(amk);let amn=vec2f(-(amk.y),amk.x);let amo=vec2f(dot(aln.cb,amn),dot(aln.cc,amn));let amp=vec2f(aln.bz.x,aln.ca.x);let amq=((aln.bx*amp.y)-(aln.by*amp.x))*sign((amo.x*amp.y)-(amo.y*amp.x));let amr=aln.ce;let ams=aln.cf;let amt=(aln.bx*amp.x)+(aln.by*amp.y);let amu=max(length(aln.bx),length(aln.by));let amv=smoothstep(.0005f,.002f,amu);let amw=1f-(.82f*amv);let amx=max(length(aln.cb),length(aln.cc));let amy=1f-smoothstep(.24f,.85f,amx);let _e79=textureDimensions(bark_atlas_b);let amz=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(amy<=0f){let ana=textureLoad(bark_atlas_b,vec2(0i),amz);return Bcl(alo,0f,1f,vec4f(ana.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,aml.xy,amr.xy,ams.xy);aoh=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,aml.xy,amr.xy,ams.xy);aoj=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,aml.zw,amr.zw,ams.zw);aoi=_e133;let _e134=aoj;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,aml.zw,amr.zw,ams.zw);aoj=mix(_e134,_e140,_e16);}
if(amy<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),amz);let _e148=aoj;aoj=mix(_e147,_e148,amy);}
let _e151=aoh;let _e152=aoi;let anc=mix(_e151,_e152,_e16);let _e154=b_xs(alm);let ane=mix((.45f*amy)*(1f-amv),1f,_e154);let _e163=b_ex(alm,alp);let anf=(amy*_e154)*_e163;let ang=anc.z-.5019608f;let _e170=aoh.x;let _e175=aoi.x;let anh=vec2f(mix(-(amk.y)*(_e170-.5019608f),amk.x*(_e175-.5019608f),_e16),anc.y-.5019608f)*2.007874f;let ani=amq-(alo*dot(alo,amq));let anj=ani*inverseSqrt(max(dot(ani,ani),.000000000000000000000001f));let ank=cross(alo,anj);let anl=ank*sign(dot(ank,amt));let anm=sqrt(max(.02f,1f-dot(anh,anh)));let ann=(amy*ane)*(.32f+(.24f*smoothstep(.01f,.05f,alm)));let ano=smoothstep(0f,.002f,alp);let _e216=u.bg;let anp=abs(dot(alo,normalize(_e216.xyz-alt)));let anq=mix(.18f,1f,smoothstep(.1f,.58f,anp));let anr=mix(.32f,1f,smoothstep(.1f,.54f,anp));let ans=max(anf,ann)*mix(.32f,alq,ano);aok=anh*(ans*anq);if(alv>0f){let _e244=b_tm(alw,alp);let ant=(alv*amy)*max(_e244-ans,0f);if(_e16<1f){let _e257=b_ajq(aml.xy,amr.xy,ams.xy,alr,alp);aol=_e257*vec2f(-(amk.y),1f);}
if(_e16>0f){let _e265=aol;let _e269=b_ajq(aml.zw,amr.zw,ams.zw,alr,alp);aol=mix(_e265,_e269*vec2f(amk.x,1f),_e16);}
let _e275=aok;let _e276=aol;aok=_e275+(_e276*ant);}
let _e281=aok.x;let _e285=aok.y;aom=normalize(((alo*anm)+(anj*_e281))+(anl*_e285));let _e290=b_gp(alp);let anv=abs(amr)+abs(ams);let anw=max(1.15f*als.x,.00001f);let _e308=b_ei(amu/anw);let anx=(((als.y*amy)*ane)*smoothstep(0f,.001f,als.x))*_e308;if(anx>0f){if(_e16<1f){let _e319=b_ju(aml.xy,anw,anv.xy,_e290);aon=_e319*vec3f(1f,-(amk.y),1f);}
if(_e16>0f){let _e330=b_ju(aml.zw,anw,anv.zw,_e290);let any_=_e330*vec3f(1f,amk.x,1f);let _e336=aon;aon=mix(_e336,any_,_e16);}
let _e338=aon;aon=_e338*anx;let _e341=aoj.z;let _e343=aon.x;aoj.z=_e341+(.28f*_e343);let _e347=aom;let _e349=aon.y;let _e352=aon.z;aom=normalize(_e347-(.3f*((anj*_e349)+(anl*_e352))));}
let _e361=u.bg;let anz=length(_e361.xyz-alt);let aoa=((((1f-smoothstep(1.4f,2.35f,anz))*(1f-smoothstep(.0007f,.0016f,amu)))*smoothstep(.18f,.55f,anp))*amy)*ane;if(aoa>0f){if(_e16<1f){let _e391=b_la(aml.xy,anv.xy,amu,ano,alu,_e290);aoo=_e391*vec3f(1f,-(amk.y),1f);}
if(_e16>0f){let _e402=b_la(aml.zw,anv.zw,amu,ano,alu,_e290);let aob=_e402*vec3f(1f,amk.x,1f);let _e408=aoo;aoo=mix(_e408,aob,_e16);}
let aoc=smoothstep(.004f,.02f,alp);let aod=((aoa*mix(.24f,.56f,anf))*mix(.32f,1f,aoc))*(1f-(.44f*alu));let _e427=aoj.z;let _e431=aoo.x;aoj.z=_e427+((.42f*aod)*_e431);let _e435=aoj.w;let _e441=aoo.x;aoj.w=_e435+((mix(.26f,.64f,aoc)*aod)*_e441);let _e444=aom;let _e448=aoo.y;let _e451=aoo.z;aom=normalize(_e444-((.86f*aod)*((anj*_e448)+(anl*_e451))));}
let _e459=aoj;aop=(2f*ane)*(_e459.zw-vec2(.5019608f));let _e470=b_ei(amu*880f);let aoe=((1f-_e154)*amy)*_e470;if(aoe>0f){let aof=vec2f(alm*(length(aln.cb)+length(aln.cc)),abs(amp.x)+abs(amp.y));let _e487=b_alj(amk,alk.x,alm,aof,_e16);let _e488=aom;aom=normalize(_e488-((aoe*anq)*((anj*_e487.y)+(anl*_e487.z))));let _e499=aop.x;aop.x=_e499+(aoe*(_e487.x+_e487.w));}
let _e505=aom;let _e513=aoj;let _e516=aop.x;let _e518=aop.y;return Bcl(_e505,((ang*ans)*ano)*anr,mix(1f,anc.w,ans*anr),vec4f(_e513.xy,_e516,_e518*amw));}
fn b_apt(aor:vec3f,aos:f32,aot:Bcl,aou:Bcg,aov:vec2f,aow:vec3f,aox:f32,aoy:f32,aoz:vec4f,apa:f32)->Bcy{var apr:vec2f=vec2(0f);var aps:bool;let apl=normalize(aor.yz);if(aoz.z>0f){aps=aoz.y>0f;}else{aps=false;}
let _e24=aps;if _e24{let _e28=b_afq(apl,aor.x,aos,aov,aoz,b_dv);apr=aoz.z*_e28;}
let apm=1f-smoothstep(.24f,.85f,max(length(aou.cb),length(aou.cc)));let apn=mix(1f,.89f,aoy*apm)-(.12f*aot.ck.z);let apo=vec3f(1.16f,1f,.76f)*aot.ck.z;let _e65=apr.x;let app=(aow*max(vec3(.16f),vec3(1f)+apo))*(1f+(aoz.w*_e65));let _e74=apr.y;let apq=(-.03f*aoz.y)*_e74;let _e87=b_er(apl);return Bcy(aot,app,clamp(aox*apn,.04f,1f),0f,aot.cj*(1f-(.12f*apa)),apq,1f,0f,aou.cd,_e87,abs(aou.ce)+abs(aou.cf),0f);}
fn b_aqd(apu:f32,apv:f32,apw:f32)->f32{let aqa=max(apw,0f);let aqb=((.5208f*exp(-1.744f*aqa))+((apu*.2839f)*exp(-2.376f*aqa)))+((apv*.3891f)*exp(-1.619f*aqa));let aqc=((.754f*exp(-1.64f*aqa))+((apu*.5795f)*exp(-2.4f*aqa)))+((apv*.3038f)*exp(-1.44f*aqa));let _e46=u.bd.x;return mix(aqb,aqc,_e46);}
fn b_aqi(aqe:f32,aqf:f32)->f32{return select(aqe,aqe+(.5f*aqf),b_dt);}
fn b_aqn(aqj:f32,aqk:f32)->f32{return aqj*aqk;}
fn b_aqq(aqo:f32)->f32{let _e8=b_dz(vec2f(aqo*53f,(aqo*131f)+11f));return _e8;}
fn b_arc(aqr:f32,aqs:f32,aqt:f32,aqu:f32)->f32{let aqz=aqs-aqr;let ara=sqrt(max((aqu*aqu)-((.6f*aqz)*aqz),0f))/aqz;if(ara<.001f){return smoothstep(aqr,aqs,aqt);}
let arb=(aqt-aqr)/aqz;let _e22=b_ade(arb+(.5f*ara));let _e26=b_ade(arb-(.5f*ara));return(_e22-_e26)/ara;}
fn b_aru(ard:f32,are:f32,arf:f32,arg:f32,arh:vec3f,ari:f32,arj:f32)->f32{let _e8=b_arc(arf,arf+arg,ard,are);let ars=clamp((ard-arf)/(arf+(2f*arg)),0f,1f);let _e21=b_arc(arf+arg,arf+(2.2f*arg),ard,are);let art=_e8*(1f-_e21);return(((_e8*ari)+((arh.x*ars)*_e8))+((arh.y*art)*ari))+(((arh.z*1f)*art)*smoothstep(0f,.25f,arj));}
fn b_atq(arv:vec2f,arw:f32,arx:f32,ary:f32,arz:vec2f,asa:vec2f,asb:vec4f,asc:vec3f)->Bdi{var ato:f32;var atp:f32;let asl=asc.x;let asm_=asb.z;let asn=asb.w;let aso=select(0f,asc.z,b_dt);let _e15=b_aqi(asn,aso);let _e17=b_aqd(asm_,_e15,asc.y);let _e19=b_aqn(asb.x,ary);let asr=Bdi(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return asr;}
let ass=_e19*(1f+max(asb.y,0f));let ast=1f+(3f*aso);let asu=_e19*ast;let asv=max(arz.x,arz.y)/_e19;let asw=1f+max(asb.y,0f);let asx=vec3f((arv*arx)/vec2(asu),arw/ass);let _e71=b_eo(vec2f(dot(asx.xy,vec2f(.9f,-.7f)),asx.z*1.3f),vec2f((arz.x*1.14f)/asu,(arz.y*1.3f)/ass));let _e90=b_eo(vec2f(dot(asx.xy,vec2f(-.6f,1.1f)),asx.z*1.1f),vec2f((arz.x*1.3f)/asu,(arz.y*1.1f)/ass));let asy=vec2f(_e71,_e90);let asz=(asx+vec3f(.9f*(asa-vec2(.5f)),.45f*((asa.x+asa.y)-1f)))+(.55f*vec3f(asy.x-.5f,asy.y-.5f,.5f*(asy.x-asy.y)));let ata=vec3f(ast,ast,asw);let _e123=b_wo(asz,ata,false);let _e125=b_aqq(_e123.ah);let atd=(2f*_e125)-1f;let ate=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let atf=1f+(asl*((.4f*atd)+(.75f*ate)));let atg=.2f*max(asc.y,0f);let ath=vec3f(asm_,asn,aso);ato=_e123.ag;let _e158=ato;let _e163=b_aru(_e158,asv,atg+.012f,.14f,ath,atf,_e123.ai);atp=_e163;let _e168=u.bd.x;if(_e168>0f){let ati=vec2f(arz.x/asu,arz.y/_e19)*8f;let _e188=b_eo(vec2f(dot(asx.xy,vec2f(.8f,-.6f)),asx.z*asw)*8f,ati);let _e203=b_eo((vec2f(dot(asx.xy,vec2f(-.6f,.8f)),asx.z*asw)*8f)+vec2f(17.3f,29.1f),ati);let _e204=ato;let atl=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_aru(atl,asv,atg+.006f,.06f,ath,atf,_e123.ai);let _e216=atp;let _e220=u.bd.x;atp=mix(_e216,_e215,_e220);let _e222=ato;let _e226=u.bd.x;ato=mix(_e222,atl,_e226);}
let _e228=ato;let atn=clamp(_e228/max(asv,.00001f),0f,1f);let _e235=atp;let _e245=ato;return Bdi(_e235,mix(.5f,_e125,atn),_e125,select(vec3(.5f),asz+(_e123.aj/ata),b_dt),clamp(.5f+(_e245/max(asv,.15f)),.5f,1f));}
fn b_atw(atr:vec3f)->f32{let att=floor(atr);let _e9=b_dz(att.xy+(vec2f(37f,17f)*att.z));let _e21=b_dz((att.xy+(vec2f(11f,29f)*att.z))+vec2f(53.1f,91.7f));let _e28=b_aqq(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_auz(atx:vec2f,aty:f32,atz:f32,aua:f32,aub:vec2f,auc:vec4f,aud:vec3f)->vec3f{var auw:bool;var aux:bool;var auy:bool;if!(auc.x<=0f){auw=aua<=0f;}else{auw=true;}
let _e16=auw;if!(_e16){aux=atz<=aua;}else{aux=true;}
let _e22=aux;if _e22{return vec3f(.5f,0f,0f);}
let aul=.3f+(.7f*smoothstep(2.5f,20f,atz/aua));let _e41=b_ei(max(aub.x,aub.y)/(auc.x*aul));let aun=smoothstep(1f,2.5f,atz/aua)*smoothstep(0f,.002f,min(auc.x,aua));let auo=aud.z*aun;if(_e41<=0f){let _e56=b_acv(auo);return vec3f(.5f,_e56,0f);}
let aup=(atx*atz)/vec2(aua);let _e65=b_atq(aup,aty,aua,aul,aub,vec2(.5f),auc,aud);let _e69=b_aqi(auc.w,aud.z);let _e71=b_aqd(auc.z,_e69,aud.y);let aus=mix(.5f,_e65.de,aun*_e41);let aut=(_e65.dd-_e71)*_e41;if false{auy=aud.z<=0f;}else{auy=true;}
let _e86=auy;if _e86{return vec3f(aus,0f,aut);}
let _e90=b_atw(_e65.dg);let _e91=b_ada(auo,_e90);let _e93=b_ada(auo,_e65.df);let auv=mix(_e91,_e93,_e65.dh);let _e96=b_acv(auo);return vec3f(aus,mix(_e96,auv,_e41),aut);}
fn b_avg(ava:vec3f,avb:vec3f)->vec3f{let _e4=u.ba;let ave=mix(ava,_e4.xyz,avb.z);let _e11=u.az.w;let avf=ave*(1f+(_e11*avb.y));let _e19=u.ay;return mix(avf,_e19.xyz,avb.x);}
fn b_awl(avh:f32,avi:f32,avj:vec3f,avk:f32,avl:f32,avm:f32,avn:f32,avo:f32,avp:f32,avq:f32,avr:vec2f,avs:f32,avt:vec2f,avu:f32)->Baf{var awk:Baf;let _e16=u.bh;let awj=dot(avj,_e16.xyz);let _e20=b_pz(avh,avi,avj.y,awj,avk,avl,avm,avn,avo,avp,avq,avr,avs,avt);awk=_e20;let _e24=awk.ac;let _e25=b_qe(_e24,avu);awk.ac=_e25;let _e26=awk;return _e26;}
fn b_axa(awm:Bcl,awn:f32,awo:f32,awp:f32,awq:f32,awr:f32,aws:f32)->f32{let _e12=b_se(awm.ci,awm.ck.x,awm.ck.z,awn,awo,awp,awq,awr,aws);return _e12;}
fn b_axi(axb:Bcy,axc:Bcy,axd:f32)->Bcy{let axh=Bcl(normalize(mix(axb.cm.ch,axc.cm.ch,axd)),mix(axb.cm.ci,axc.cm.ci,axd),mix(axb.cm.cj,axc.cm.cj,axd),mix(axb.cm.ck,axc.cm.ck,axd));return Bcy(axh,mix(axb.cn,axc.cn,axd),mix(axb.co,axc.co,axd),mix(axb.cp,axc.cp,axd),mix(axb.cq,axc.cq,axd),mix(axb.cr,axc.cr,axd),mix(axb.cs,axc.cs,axd),mix(axb.ct,axc.ct,axd),mix(axb.cu,axc.cu,axd),mix(axb.cv,axc.cv,axd),mix(axb.cw,axc.cw,axd),mix(axb.cx,axc.cx,axd));}
fn b_bar(axj:Bbw,axk:Bcg,axl:vec2f,axm:f32)->Bcy{var baa:f32=1f;var bab:bool;var bac:Bdc;var bad:vec3f;var bae:bool;var baf:bool;var bag:bool;var bah:Bcl;var bai:Bcy;var baj:vec2f=vec2(0f);var bak:bool;var bal:bool;var bam:vec3f;var ban:f32;var bao:f32;var bap:f32;var baq:f32;let axr=normalize(axj.br);let axs=axj.bu.x;let axt=normalize(axj.bt.yz);let axu=axt*axs;let axv=axk.bx;let axw=axk.by;let axx=axk.bz;let axy=axk.ca;let _e19=u.ap.x;let axz=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bab=_e35>0f;}else{bab=false;}
let _e39=bab;if _e39{let _e51=b_eo(vec2f(dot(axu,vec2f(.8f,.6f)),axj.bt.x)/vec2(axz),axl/vec2(axz));let _e52=baa;let _e56=u.ap.y;baa=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_xl(axs,max(axj.bu.y,0f));let _e68=b_xp(_e67);let _e71=u.am;let _e75=u.av;let ayd=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gc(axs,_e81);let _e85=u.au;let ayf=mix(ayd,_e85.xyz,_e82);let _e88=b_xs(axs);let _e92=u.an.x;let _e93=b_gl(_e92,_e68);let _e97=u.an.x;let ayi=smoothstep(1f,2.5f,axs/max(_e97,.0001f));let _e104=b_xx(axs,_e68);let _e105=b_yf(axs,_e68,_e104);let ayk=_e88*_e105;let ayl=max(axj.bs.y,0f);let aym=axm*smoothstep(1.8f,3.5f,ayl/max(axs,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let ayn=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let ayo=saturate(ayn+_e141);let _e146=b_wt();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_acq(axj.bt,axs,axj.bs,axr,axl,ayk,_e68*_e146,axj.bv.z,_e153,i32(_e157),_e162,axk);bac=_e163;let _e166=bac.cz;bad=mix(_e166,axj.bt,ayo*.9f);let _e174=u.bg;let ayp=distance(_e174.xyz,axj.bs);if b_dt{bae=_e88>0f;}else{bae=false;}
let _e184=bae;if _e184{baf=ayn>0f;}else{baf=false;}
let _e190=baf;if _e190{let _e196=u.ao.z;bag=_e196>0f;}else{bag=false;}
let _e200=bag;if _e200{let _e203=u.bg;let ayq=dot(axr,normalize(_e203.xyz-axj.bs));let ayr=max(axl.x,axl.y);let _e215=u.az.y;let _e222=u.ao.z;let ays=((.03f*_e215)*ayn)*_e222;let _e232=b_ei(ayr/max(ays,.00000001f));let ayt=(((1f-smoothstep(3f,8f,ayp))*_e232)*smoothstep(.24f,.65f,ayq))*ayi;if(ayt>0f){let _e241=bad;let ayu=normalize(_e241.yz);let _e245=bad.x;let _e246=b_agl(ayu,_e245,axs,axl);if(_e246>0f){let _e250=bad.x;let _e252=b_ahj(ayu,_e250,axs,_e68,axl,0f);let _e253=bad;let _e258=b_ajc(_e253,axx,axy,axr,axv,axw,axj.bs,_e252-_e246,vec2f(_e252,0f),axs,_e68,axl);let _e259=bad;bad=mix(_e259,_e258,ayt);}
}
}
let _e262=bac;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e282=b_aoq(axj.bt,_e262,axs,axk,axr,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,axj.bs,mix(1f,ayo,_e88),_e104,ayk);bah=_e282;if(_e88<1f){let _e288=bah;let _e289=baa;let _e294=u.am.w;let _e297=u.az;let _e298=b_apt(axj.bt,axs,_e288,axk,axl,ayf*_e289,_e294,_e82,_e297,axm);bai=_e298;if(_e88<=0f){let _e301=bai;return _e301;}
}
let _e302=bad;let ayy=normalize(_e302.yz);let _e308=u.az.y;let ayz=((.05f*_e308)*ayn)*smoothstep(.55f,1.2f,ayp);let aza=max(axl,vec2(ayz));let _e319=bad.x;let _e323=u.an.x;let _e326=u.bc;let _e329=u.ao;let _e334=u.ba.w;let _e336=b_auz(ayy,_e319,axs,_e323,aza,_e326,vec3f(_e329.xw,_e334));if b_dt{let _e346=u.az.z;bak=_e346>0f;}else{bak=false;}
let _e350=bak;if _e350{let _e356=u.az.y;bal=_e356>0f;}else{bal=false;}
let _e360=bal;if _e360{let _e364=u.az.z;let _e366=bad.x;let _e369=u.az;let _e371=b_afq(ayy,_e366,axs,aza,_e369,b_dv);baj=_e364*_e371;}
let _e375=bah.ck.y;let _e379=u.ay.w;let azc=_e375*_e379;let _e382=baj.x;let _e385=b_avg(ayf,vec3f(azc,_e382,_e336.y));bam=_e385;let _e388=bah.ci;let azd=max(_e388,0f);let _e392=bah.ci;let aze=max(-(_e392),0f);let _e396=bam;let azf=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bam;let _e407=u.as_;let azg=(vec3(azf)-_e403)+_e407.xyz;let _e412=u.bh;let azh=smoothstep(-.45f,.65f,-(dot(axr,_e412.xyz)));let _e421=u.bh;let azi=saturate(.5f-(.5f*dot(axr,_e421.xyz)));let azj=azi*mix(.55f,1f,1f-smoothstep(0f,2.5f,ayl));let _e438=bam;let _e441=u.aq;let _e446=u.aq.w;let _e452=u.ar;let _e457=u.ar.w;let _e462=u.as_.w;let _e469=u.at;let _e474=u.at.w;let azk=((_e438+((_e441.xyz*_e446)*aze))+(((_e452.xyz*_e457)+(azg*_e462))*azd))+((_e469.xyz*_e474)*azj);let _e481=u.ao.x;ban=_e481*((2f*_e336.x)-1f);let _e490=bah.ci;let azl=smoothstep(-.18f,.14f,_e490);let azm=smoothstep(.015f,.003f,max(axl.x,axl.y));bao=_e336.z;let _e504=bao;let _e509=ban;let azn=vec3(1f+((.1f*ayi)*_e504))+(((_e509*mix(.28f,.62f,azl))*mix(1f,.45f,azm))*vec3f(.32f,.27f,.19f));let azo=1f-smoothstep(0f,.22f+axs,ayl);let _e530=baa;let _e532=bah.cj;let _e536=u.am.w;let _e544=u.bf.x;let _e545=b_awl(ayl,axs,axr,_e530,aze,_e532,aym,_e536,azc,axj.bv.x,axu,axj.bt.x,axl,_e544);let azq=_e545.ad;let _e549=bah.ck.z;let _e555=u.ap.y;let _e561=u.ap.x;let _e568=bah.ck.w;let azr=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=baa;let azs=saturate((((azk*azn)*_e572)*azr)*_e545.aa)*(1f-(.28f*azq));let azt=mix(azs,_e545.ab,_e545.ac);if(_e545.ac>.001f){let azu=normalize(axr+vec3f(0f,.48f,0f));let _e597=bah.ch;bah.ch=normalize(mix(_e597,azu,.52f*_e545.ac));}
let azv=max(azo,aym);let _e605=bah.cj;let _e609=u.ap.z;bap=_e605*(1f-(_e609*azv));let _e618=u.bc.x;let _e624=u.ba.w;let _e626=bao;let azw=((.018f*_e618)*_e624)*_e626;let _e631=u.az.y;let _e635=baj.y;let azx=ayi*(((-.03f*_e631)*_e635)+azw);let _e639=bah;let _e643=u.am.w;let _e647=u.an.z;let _e648=b_axa(_e639,_e643,_e647,_e68,_e67,azc,azq);baq=_e648;let _e650=baq;baq=mix(_e650,.95f,.85f*_e545.ac);let _e659=u.an.x;let _e660=b_ex(axs,_e659);let _e664=u.an.x;let azy=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,ayo));let _e675=bah;let _e676=baq;let _e677=bap;let _e679=bac.db;let _e681=bac.da;let _e682=b_er(axt);let azz=Bcy(_e675,azt,_e676,azc,_e677,azx,_e679,azy,_e681,_e682,abs(axk.ce)+abs(axk.cf),_e545.ac);if(_e88<1f){let _e692=bai;let _e693=b_axi(_e692,azz,_e88);return _e693;}
return azz;}
fn b_baz(bas:f32,bat:vec3f,bau:vec3f)->vec2f{let bay=.22f*max(length(bat),length(bau));let _e8=dpdx(bas);let _e9=dpdy(bas);return clamp(vec2f(_e8,_e9),vec2(-(bay)),vec2(bay));}
fn b_bbs(bba:vec3f,bbb:vec3f,bbc:vec3f,bbd:vec3f,bbe:f32,bbf:f32)->vec3f{let bbm=cross(bbd,bba);let bbn=cross(bba,bbc);let bbo=dot(bbc,bbm);let _e11=u.bg;let bbp=abs(dot(bba,normalize(_e11.xyz-bbb)));let bbq=(bbe*bbm)+(bbf*bbn);let bbr=normalize(bba-((bbq*sign(bbo))/vec3(max(abs(bbo),.0000000001f))));return normalize(mix(bba,bbr,smoothstep(0f,.6f,bbp)));}
fn b_bfe(bbt:vec3f,bbu:vec3f,bbv:vec3f,bbw:Bcl,bbx:f32,bby:f32,bbz:f32,bca:f32,bcb:f32,bcc:vec4f,bcd:f32,bce:vec4f,bcf:vec4f,bcg:f32,bch:f32,bci:f32,bcj:vec2f,bck:f32)->Bdp{var bev:vec3f;var bew:vec3f;var bex:f32;var bey:f32=1f;var bez:f32;var bfa:f32=0f;var bfb:f32;var bfc:vec3f;var bfd:bool;let _e20=u.bh;let bdd=_e20.xyz;let _e24=u.bg;let bde=_e24.xyz-bbu;let bdf=length(bde);let bdg=normalize(bde);let bdh=1f-smoothstep(24f,36f,bdf);bev=bbt;bew=bbv;bex=bbx;bez=bby;bfb=bca;if(bdh>0f){bfa=saturate(-2.4f*bbw.ci)*bdh;let bdi=dot(bbv,vec3f(.3f,.6f,.1f));let _e55=bew;let _e60=bex;let _e61=b_rj(_e55,bbw.ci,bbw.cj,bbw.ck.w,bcb,bdh,_e60,bcf,bcg);bew=_e61.xyz;bex=_e61.w;let _e70=bev;let bdk=(((((bcb*(1f-smoothstep(5.5f,8.5f,bdf)))*smoothstep(.24f,.56f,abs(dot(_e70,bdg))))*smoothstep(.008f,.095f,bbw.ci))*smoothstep(.55f,.88f,bbw.cj))*(1f-(.85f*bch)))*bdh;if(bdk>.005f){let _e95=b_gp(bci);let _e98=b_nu(bcc,bcd,bce,bbw.ck.w,_e95,bcj,bck);let bdn=_e98.x*bdk;if(bdn>.001f){let bdo=vec3f(.26f,.29f,.23f)*clamp((bdi*2f)+.42f,.48f,1.25f);let _e115=bew;bew=mix(_e115,bdo,.6f*bdn);let _e119=bfb;bfb=max(_e119,bdn);let _e130=bev.y;let bdp=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=bev;let bdq=normalize(cross(bdp,_e135));let _e138=bev;let bdr=cross(_e138,bdq);let bds=(.22f*bdk)*(1f-smoothstep(2f,5f,bdf));let _e148=bev;bev=normalize(_e148-(bds*((bdq*_e98.y)+(bdr*_e98.z))));}
}
let bdt=clamp(bcf.w*smoothstep(.01f,.25f,-(bbw.ci)),0f,1f);let _e167=bfa;let bdu=(_e167*smoothstep(.58f,.84f,bbx))*(1f-(.75f*bdt));let _e177=bfa;let bdv=_e177*(1f-smoothstep(.58f,.8f,bbx));let _e184=bex;let _e185=bfb;bex=saturate(_e184+(bdh*(((.14f*_e185)-(.1f*bbw.ck.z))-(.08f*bbw.ck.w))));let _e201=bex;let _e202=bfb;bex=mix(_e201,.96f,saturate(.8f*_e202));let _e208=bex;bex=mix(_e208,.95f,saturate(.85f*bch));let _e214=bex;bex=mix(_e214,.94f,bdu);let _e217=bex;bex=mix(_e217,.55f,.65f*bdv);let _e222=bez;bez=max(_e222,.03f*bdv);let _e226=bez;let _e231=bfb;bez=_e226*(((1f-(.86f*bdu))*(1f-(.82f*_e231)))*(1f-(.88f*bch)));let _e243=bev;let _e244=bex;let _e245=b_lp(_e243,bdg,bdd,_e244);bey=mix(1f,_e245,bdh);}
let _e248=bew;let _e249=bey;bfc=_e248*_e249;let _e252=bev;let bdw=dot(_e252,bdd);let _e254=bev;let bdx=dot(_e254,bdg);let bdy=1f-saturate(bdx);let _e259=bex;let _e265=bfa;let bdz=((smoothstep(.62f,.94f,_e259)*bbw.cj)*(1f-(.85f*_e265)))*bdh;let bea=(bch*.92f)*bdh;let beb=max(bdz,bea);let _e276=bew;let bec=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bed=vec3f(.18f,.24f,.06f);let bee=mix(bec,bed,saturate(bch*1.15f));let bef=mix(.11f,.24f,bch);let beg=bee*((pow(bdy,mix(4.2f,3f,bch))*beb)*bef);if(min(bdw,bdx)>0f){bfd=bbz>0f;}else{bfd=false;}
let _e314=bfd;if _e314{let beh=normalize(bdd+bdg);let _e317=bev;let bei=saturate(dot(_e317,beh));let _e320=bez;if(_e320>0f){let bej=1f-saturate(dot(beh,bdg));let bek=((((bej*bej)*bej)*bej)*bej)*smoothstep(0f,.02f,bby);let _e335=bez;let bel=mix(_e335,1f,bek)*(1f-((bdh*saturate(-3f*bbw.ci))*.7f));let _e348=bex;let _e349=bex;let bem=max(.08f,_e348*_e349);let ben=1f-((bei*bei)*(1f-(bem*bem)));let beo=bem*bem;let bep=vec2f(bdw,bdx)*sqrt(vec2(beo)+((1f-beo)*vec2f(bdx*bdx,bdw*bdw)));let beq=.5f/max(bep.x+bep.y,.000001f);let ber=((bem*bem)*beq)/(ben*ben);let _e383=bfc;bfc=mix(_e383,vec3(ber),bel);}
if(beb>.001f){let _e391=b_lw(mix(.55f,.72f,bch),bei);let bet=.25f/max((bdw+bdx)-(bdw*bdx),.12f);let beu=(((pow(bdy,mix(3f,2.4f,bch))*_e391)*bet)*beb)*mix(.14f,.26f,bch);let _e410=bfc;bfc=_e410+(bee*beu);}
}
let _e413=bew;let _e414=bfc;let _e415=bex;let _e416=bez;let _e417=bev;return Bdp(_e413,_e414,_e415,_e416,beg,_e417);}
fn b_bfj(bff:f32,bfg:f32)->f32{return min(1f,bff*(2.1f-(1.45f*bfg)));}
fn tree_bark(bfk:vec3f,bfl:vec4f,bfm:vec3f,bfn:vec3f,bfo:vec3f,bfp:mat4x4f,bfq:mat4x4f,bfr:mat4x4f,bfs:mat4x4f,bft:mat4x4f)->mat4x4f{var bgs:vec3f;var bgt:bool;var bgu:bool;let bge=vec4(0f);u=Bbq(bfp[0],bfp[1],bfp[2],bfp[3],bfq[0],bfq[1],bfq[2],bfq[3],bfr[0],bfr[1],bfr[2],bfr[3],bfs[0],bfs[1],bfs[2],bfs[3],bft[0],bft[1],bft[2],bft[3],vec4f(bfn,1f),vec4f(bfo,0f),vec4(0u),bge,bge,bge,bge,bge,bge,bge);let bgf=bfl.w;let bgg=normalize(bfl.yz);let bgh=bgg*bgf;let bgi=Bbw(bfm,bfk,vec3f(bfl.x,bgg),vec4f(bgf,bfk.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bgh);let _e57=dpdy(bgh);let _e61=fwidth(bfl.x);let bgj=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_wr(_e66);let _e68=b_wt();let bgk=_e67*_e68;let _e74=u.an.x;let _e78=u.an.x;let _e79=b_ex(bgf,_e78);let _e81=b_xg(bfk,bgi.bt,bgf,_e74,_e79*bgk);let _e83=b_bar(bgi,_e81,bgj,0f);let _e85=dpdx(bfk);let _e86=dpdy(bfk);let _e87=b_baz(_e83.cr,_e85,_e86);bgs=_e83.cm.ch;if b_dt{let _e97=u.az.z;if!(_e97>0f){let _e106=u.ba.w;bgu=_e106>0f;}else{bgu=true;}
let _e110=bgu;bgt=_e110;}else{bgt=false;}
let _e112=bgt;if _e112{let _e113=bgs;let _e114=dpdx(bfk);let _e115=dpdy(bfk);let _e118=b_bbs(_e113,bfk,_e114,_e115,_e87.x,_e87.y);bgs=_e118;}
let _e119=bgs;let _e126=u.bb.x;let _e135=u.ax;let _e139=u.as_.w;let _e144=u.an.x;let _e146=b_bfe(_e119,bfk,_e83.cn,_e83.cm,_e83.co,_e126,0f,_e83.cp,_e83.ct,_e83.cu,_e83.cv,_e83.cw,_e135,_e139,_e83.cx,_e144,bgh,bfl.x);let bgp=max(-(_e83.cm.ci),0f);let bgq=max(dot(_e146.do_,bfo),0f);let _e159=u.ao.y;let _e160=b_bfj(bgp,bgq);let bgr=1f-(_e159*_e160);return mat4x4f(vec4f(_e146.dj,_e146.dl),vec4f(_e146.do_,_e83.cq),vec4f(_e83.cs*bgr,_e146.dm,0f,0f),bge);}`;
