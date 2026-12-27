/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const BARK: string = `struct Baf{aa:vec3f,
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
struct Bch{bx:vec3f,
by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec2f,
cc:vec2f,
cd:vec4f,
ce:vec4f,
cf:vec4f,
cg:f32,
}
struct Bcm{ci:vec3f,
cj:f32,
ck:f32,
cl:vec4f,
}
struct Bcz{cn:Bcm,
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
struct Bdd{da:vec3f,
db:vec4f,
dc:f32,
}
struct Bdj{de:f32,
df:f32,
dg:f32,
dh:vec3f,
di:f32,
}
struct Bdq{dk:vec3f,
dl:vec3f,
dm:f32,
dn:f32,
do_:vec3f,
dp:vec3f,
}
const b_dr:f32=1040f;const b_ds:f32=-1048f;const b_dt:f32=.8f;const b_du:vec3f=vec3f(.86f,1f,.46f);const b_dv:bool=false;const b_dw:vec2<i32>=vec2<i32>(1i,0i);const b_dx:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bbq;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_eb(dy:vec2f)->f32{var ea:vec3f;ea=fract(vec3f(dy.x,dy.y,dy.x)*.1031f);let _e9=ea;let _e10=ea;let _e11=ea;ea=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=ea.x;let _e22=ea.y;let _e25=ea.z;return fract((_e20+_e22)*_e25);}
fn b_eg(ec:vec2f,ed:vec2<i32>)->vec2f{return vec2f(vec2<i32>(ec)+ed);}
fn b_em(eh:vec2f)->f32{let ej=floor(eh);let ek=fract(eh);let el=(ek*ek)*(vec2(3f)-(2f*ek));let _e13=b_eg(ej,vec2<i32>(0i,0i));let _e14=b_eb(_e13);let _e18=b_eg(ej,vec2<i32>(1i,0i));let _e19=b_eb(_e18);let _e25=b_eg(ej,vec2<i32>(0i,1i));let _e26=b_eb(_e25);let _e30=b_eg(ej,vec2<i32>(1i,1i));let _e31=b_eb(_e30);return mix(mix(_e14,_e19,el.x),mix(_e26,_e31,el.x),el.y);}
fn b_ep(en:f32)->f32{return 1f-smoothstep(.5f,1f,en);}
fn b_ev(eq:vec2f,er:vec2f)->f32{let _e7=b_ep(max(er.x,er.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_em(eq);return .5f+((_e11-.5f)*_e7);}
fn b_ey(ew:vec2f)->f32{return smoothstep(.36f,.64f,ew.x*ew.x);}
fn b_fe(ez:f32,fa:f32)->f32{let fd=ez/max(fa,.0001f);return(smoothstep(0f,.0001f,fa)*smoothstep(1f,2.5f,fd))*(.67f+(.33f*smoothstep(2.5f,20f,fd)));}
fn b_fj(ff:f32,fg:f32)->f32{return ff*(1f+(2.5f*fg));}
fn b_fs(fk:f32,fl:f32,fm:f32)->f32{let fq=smoothstep(.032f,.085f,fl)*smoothstep(.08f,.28f,fk);let fr=min(.003f+((.031f+(.021f*fq))*fm),.055f);let _e19=b_fe(fk,fl);return(_e19*smoothstep(0f,.02f,fl))*fr;}
fn b_gj(ft:f32,fu:f32,fv:f32,fw:f32,fx:f32,fy:f32)->f32{let gf=clamp((ft-fv)/max(fw,.000001f),0f,1f);let gg=(gf*gf)*(3f-(2f*gf));if(fx>0f){let gh=clamp((max(fu,0f)-fx)/max(fy,.000001f),0f,1f);let gi=1f-((gh*gh)*(3f-(2f*gh)));return select(gi,gg*gi,fv>0f);}
return select(0f,gg,fv>0f);}
fn b_go(gk:f32,gl:f32)->f32{return select(0f,1f-smoothstep(gl,max(2f*gl,.000001f),gk),gl>0f);}
fn b_gx(gp:f32,gq:f32)->f32{let gt=clamp(gq,0f,1f);let gu=max(gp,0f);let gv=max(.0066f,.45f*gu);let gw=max(.0066f*(.32f+(.75f*gt)),(.45f*gu)*(.04f+(1.03f*gt)));return gw/gv;}
fn b_hd(gy:f32,gz:f32)->vec2f{let hc=clamp(gy*12f,.36f,1.44f);return vec2f(hc,(hc*1.3333334f)*((1f+gz)/4.44f));}
fn b_hm(he:vec4f)->vec4f{let hh=he.xz;let hi=he.yw;let hj=vec2f(.3f,2.1f);let hk=.02f*sin((8.377581f*(hi+(.31f*hh)))+hj);let hl=-.015f*sin((8.377581f*(hh-(.41f*hi)))+hj);return he+vec4f(hk.x,hl.x,hk.y,hl.y);}
fn b_ie(hn:vec2f,ho:f32,hp:f32,hq:vec2f)->vec4f{let hv=hn*hp;let hw=smoothstep(.08f,.28f,hp);let _e17=b_em(vec2f(dot(hv,vec2f(.62f,-.48f)),(ho*.58f)+11.3f));let hx=_e17-.5f;let _e29=b_em(vec2f(dot(hv,vec2f(-.44f,.66f))+7.1f,ho*.52f));let hy=_e29-.5f;let hz=vec2f(.24f*hx,.22f*hy)*hw;let _e45=b_em(vec2f(dot(hv,vec2f(5.1f,3.7f)),ho*2.3f));let ia=_e45-.5f;let ib=((hv/vec2(hq.x))+vec2(.114f*ia))+vec2(hz.x);let ic=((ho/hq.y)+(.19f*ia))+hz.y;let id=.32f*(.36f/hq.x);let _e83=b_hm(vec4f(ib.x,ic+(id*hv.y),ib.y+.37f,(ic-(id*hv.x))+.57f));return _e83;}
fn b_ja(if_:vec2f,ig:f32,ih:f32,ii:vec2f,ij:f32)->vec4f{var iz:vec4f;let _e5=b_ie(if_,ig,ih,ii);iz=_e5;let ip=clamp(ij,0f,1f)*smoothstep(.035f,.12f,ih);if(ip>.001f){let iq=if_*ih;let ir=dot(iq,vec2f(3.4f,-2.6f))+(ig*1.9f);let is=dot(iq,vec2f(2.1f,3.1f))-(ig*1.35f);let it=smoothstep(.28f,.92f,sin(is)*sin((ir*.65f)+1.1f));let iu=((.105f*ip)*it)*cos(ir);let iv=((-.072f*ip)*it)*sin(is);let iw=dot(iq,vec2f(-2.8f,3.6f))+(ig*1.15f);let ix=smoothstep(.42f,.96f,cos(iw)*sin((ig*2.4f)-(ir*.4f)));let iy=((.068f*ip)*ix)*sin(iw);let _e74=iz;iz=_e74+vec4f(iu+iy,iv,-(iu+iy),iv);}
let _e80=iz;return _e80;}
fn b_jt(jb:vec2f,jc:vec2f)->vec3f{let jf=floor(jb);let jg=fract(jb);let _e7=b_eg(jf,vec2<i32>(0i,0i));let _e8=b_eb(_e7);let _e12=b_eg(jf,vec2<i32>(1i,0i));let _e13=b_eb(_e12);let _e17=b_eg(jf,vec2<i32>(0i,1i));let _e18=b_eb(_e17);let _e22=b_eg(jf,vec2<i32>(1i,1i));let _e23=b_eb(_e22);let jl=(jg*jg)*(vec2(3f)-(2f*jg));let jm=(6f*jg)*(vec2(1f)-jg);let jn=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),jl.x);let jo=mix(jn.x,jn.y,jl.y);let jp=jm*vec2f(mix(_e13-_e8,_e23-_e18,jl.y),jn.y-jn.x);let jq=jc*jc;let jr=vec2(1f)/(vec2(1f)+(.13461539f*jq));let js=vec2(1f)/(vec2(1f)+(.41666666f*jq));return vec3f(.5f+(((jo-.5f)*jr.x)*jr.y),(jp*js)*jr.yx);}
fn b_kq(ju:vec2f,jv:f32,jw:vec2f,jx:vec2f)->vec3f{var kp:vec3f;let kc=jx/vec2(jv);let kd=kc*vec2f(1.65f,.23f);let ke=jw*kd;let _e16=b_ep(.5f*max(ke.x,ke.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_jt(ju*kd,ke);kp=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let kh=jw*(2.7f*kc);let _e41=b_ep(.5f*max(kh.x,kh.y));if(_e41>0f){let _e47=b_jt(ju*(2.7f*kc),kh);let _e48=kp;kp=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let kk=kc*vec2f(13f,4f);let kl=jw*kk;let _e69=b_ep(max(kl.x,kl.y));if(_e69>0f){let kn=(ju*kk)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_jt(kn,kl);let _e80=kp;kp=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=kp;return _e93;}
fn b_lw(kr:vec2f,ks:vec2f,kt:f32,ku:f32,kv:f32,kw:vec2f)->vec3f{var lv:vec3f=vec3(0f);let ld=ku*(1f-(.92f*kv));let le=kw/vec2f(.36f,.48f);let lf=mix(vec2f(42f,290f),vec2f(225f,38f),ld)*le;let lg=ks*lf;let _e29=b_ep(.85f*max(lg.x,lg.y));if(_e29>0f){let _e36=b_jt(kr*lf,lg);let _e42=b_ep(1.6f*max(lg.x,lg.y));let lk=_e36.x-.5f;let ll=mix(lk,(.19f-abs(lk))*1.4f,.55f*_e42);let lm=mix(1f,1.35f*clamp(-(lk)*6f,-1f,1f),.45f*_e42);let _e66=lv;lv=_e66+(_e29*vec3f(ll,(_e36.y*lm)*mix(.3f,.82f,ld),(_e36.z*lm)*mix(.72f,.26f,ld)));}
let ln=mix(vec2f(175f,620f),vec2f(620f,230f),ld)*le;let lo=ks*ln;let _e96=b_ep(.95f*max(lo.x,lo.y));let lp=_e96*(1f-smoothstep(.00035f,.0014f,kt));if(lp>0f){let _e110=b_jt((kr*ln)+vec2f(7.3f,13.1f),lo);let _e111=lv;lv=_e111+(lp*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let lr=mix(vec2f(460f,1420f),vec2f(1480f,520f),ld)*le;let ls=ks*lr;let _e140=b_ep(.95f*max(ls.x,ls.y));let lt=_e140*(1f-smoothstep(.00018f,.00072f,kt));if(lt>0f){let _e154=b_jt((kr*lr)+vec2f(-19.4f,27.8f),ls);let _e155=lv;lv=_e155+(lt*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,ld),_e154.z*mix(1.2f,.48f,ld)));}
let _e174=lv;return _e174;}
fn b_ml(lx:vec3f,ly:vec3f,lz:vec3f,ma:f32)->f32{let mf=saturate(dot(lx,lz));let mg=saturate(dot(lx,ly));let mh=max(0f,dot(ly,lz)-(mf*mg));let mi=(.36f*ma)*ma;let mj=1f-((.5f*mi)/(mi+.33f));let mk=(.45f*mi)/(mi+.09f);return mj+((mk*mh)/max(.22f,max(mf,mg)));}
fn b_ms(mm:f32,mn:f32)->f32{let mq=1f/max(mm,.18f);let mr=max(1f-(mn*mn),.0001f);return((2f+mq)*pow(mr,.5f*mq))/6.2831855f;}
fn b_nx(mt:vec2f,mu:vec2f,mv:f32,mw:vec2f)->vec3f{let nb=vec2f(11f,14f)*(mw/vec2f(.36f,.48f));let nc=max(mu.x*nb.x,mu.y*nb.y);let _e21=b_ep(nc*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let nf=mt*nb;let ng=floor(nf);let _e34=b_eb(ng+vec2f(89.2f,23.4f));let nh=smoothstep(.68f,.82f,_e34);if(nh<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_eb(ng+vec2f(17.3f,41.9f));let _e54=b_eb(ng+vec2f(53.1f,11.7f));let nk=((nf-ng)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let nl=dot(nk,nk);if(nl>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let nm=sqrt(nl);let nn=atan2(nk.y,nk.x);let no=_e49*6.2831855f;let np=((1f+(.18f*cos((5f*nn)+no)))+(.12f*sin((9f*nn)-no)))+(.1f*clamp(mv,-.5f,.5f));let nq=(.16f+(.13f*_e54))*np;let nr=max(nc*.95f,nq*.22f);let ns=1f-smoothstep(nq-nr,nq+(.4f*nr),nm);let nt=smoothstep(nq*.55f,nq*.88f,nm)*ns;let nu=ns*((.72f+(.35f*nt))+(.22f*clamp(mv,-.4f,.4f)));let nv=nk/vec2(max(nm,.02f));let nw=((nt*(1f-smoothstep(nq*.84f,nq+(.35f*nr),nm)))*nh)*_e21;return vec3f(mix(.038f,saturate(nu)*nh,_e21),nv.x*nw,nv.y*nw);}
fn b_oq(ny:vec4f,nz:f32,oa:vec4f,ob:f32,oc:vec2f,od:vec2f,oe:f32)->vec3f{var op:vec3f=vec3(0f);let _e16=b_em(vec2f(dot(od,vec2f(.72f,-.54f)),(oe*.65f)+4.3f));let _e26=b_em(vec2f(dot(od,vec2f(-.48f,.86f))+13.7f,oe*1.35f));let oo=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(oo<=.005f){return vec3(0f);}
if(nz<1f){let _e46=b_nx(ny.xy,oa.xy,ob,oc);op=_e46;}
if(nz>0f){let _e49=op;let _e52=b_nx(ny.zw,oa.zw,ob,oc);op=mix(_e49,_e52,nz);}
let _e54=op;return _e54*oo;}
fn b_qv(or:f32,os:f32,ot:f32,ou:f32,ov:f32,ow:f32,ox:f32,oy:f32,oz:f32,pa:f32,pb:f32,pc:vec2f,pd:f32,pe:vec2f)->Baf{var qs:bool;var qt:bool;var qu:bool;let pt=clamp(pb,0f,1f);let pu=smoothstep(-.42f,.65f,-(ou));let pv=(smoothstep(.1f,.82f,ou)*smoothstep(.45f,2.8f,or))*oz;let pw=smoothstep(.12f,.7f,ot);let px=smoothstep(.018f,.095f,os);let py=px*(1f-smoothstep(.2f,(2.6f+os)+(1.5f*pt),or));if(py<=0f){qs=oy<=.001f;}else{qs=false;}
let _e52=qs;if _e52{qt=or>.36f;}else{qt=false;}
let _e58=qt;if _e58{qu=pv<=.01f;}else{qu=false;}
let _e64=qu;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let pz=vec2f(dot(pc,vec2f(.76f,-.65f)),pd)*4.4f;let _e84=b_ev(pz,pe*4.4f);let qb=vec2f(dot(pc,vec2f(-.55f,.83f))+3.7f,pd)*14f;let _e96=b_ev(qb,pe*14f);let _e113=b_ev(vec2f(dot(pc,vec2f(.82f,.57f))*12f,pd*1.15f),vec2f(pe.x*12f,pe.y*1.15f));let qe=clamp(((.46f*pu)+(.86f*pw))+(.8f*pt),0f,1f);let qf=((((_e84+(.24f*(_e96-.5f)))+(.34f*ow))+(.32f*(1f-ox)))+(.2f*pa))+(.42f*pt);let qg=smoothstep(.32f,.78f,qf);let qh=clamp((((py*qe)*oz)*qg)*(((.44f+(.38f*(1f-ov)))+(.36f*pw))+(.48f*pt)),0f,.84f);let qi=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pw),0f,1f));let qj=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,os);let qk=clamp((((.62f*oy)*(.5f+(.5f*_e113)))+((((py*(1f-ox))*.28f)*qj)*(.55f+(.45f*pu))))+((((px*pu)*.14f)*qj)*(1f-smoothstep(1.2f,6f,or))),0f,.56f);let ql=(.23f+(.12f*_e84))+(.16f*pt);let qm=smoothstep(.015f,.085f,os)*(1f-smoothstep(.01f,ql,or));let qn=(smoothstep(.01f,.1f,os)*(1f-smoothstep(.12f,(.85f+os)+(.5f*pt),or)))*saturate(((.65f+ow)+(1f-ov))+(.45f*pt));let qo=clamp(max(qn,max(.76f*qm,.52f*qk)),0f,1f);let qp=vec3(1f)+((pv*((.09f*smoothstep(.35f,.85f,_e84))*(1f-ow)))*vec3f(1.05f,1f,.92f));let qq=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qm);let qr=vec3(1f-(.4f*qk));return Baf((qp*qq)*qr,qi,qh,qo,qk);}
fn b_ra(qw:f32,qx:f32)->f32{return 1f-pow(1f-qw,(4f*qx)*qx);}
fn b_sf(rb:vec3f,rc:f32,rd:f32,re:f32,rf:f32,rg:f32,rh:f32,ri:vec4f,rj:f32)->vec4f{var sd:vec3f;var se:f32;sd=rb;se=rh;if(rg>0f){let rt=saturate(-2.4f*rc)*rg;let ru=saturate(2.8f*rc)*rg;let rv=dot(rb,vec3f(.3f,.6f,.1f));let rw=(rt*smoothstep(.94f,.3f,rd))*rf;let rx=vec3f(.3f,.135f,.055f)*clamp((rv*3.4f)+.26f,.3f,1.45f);let _e43=sd;sd=mix(_e43,rx,.54f*rw);let ry=clamp(ri.w,0f,1f);let rz=1f-(.55f*clamp(rj,0f,1f));let sa=clamp(((ry*rw)*rz)*1.15f,0f,.92f);let _e65=sd;sd=mix(_e65,ri.xyz,sa);let _e68=se;let _e69=se;se=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*sa);let _e78=sd;sd=_e78*(vec3(1f)-(rt*vec3f(.11f,.2f,.28f)));let sb=1f+(.45f*clamp(rj,0f,1f));let sc=(vec3(rv*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=sd;sd=mix(_e108,sc,clamp((.28f*sb)*ru,0f,.52f));let _e116=se;se=mix(_e116,clamp(.9f+(.06f*clamp(rj,0f,1f)),.9f,.97f),ru);let _e128=sd;sd=_e128*(1f+((rg*rf)*clamp(.2f*re,-.18f,.22f)));}
let _e139=sd;let _e140=se;return vec4f(_e139,_e140);}
fn b_ta(sg:f32,sh:f32,si:f32,sj:f32,sk:f32,sl:f32,sm:f32,sn:f32,so:f32)->f32{let sy=saturate(-1.85f*sg);let sz=sj+(sk*(((sy*(.5f+(.5f*sl)))-(1.4f*sg))+(.36f*si)));return saturate((mix(sz,sh,sm)+((.55f*sk)*sn))-(.28f*so));}
fn b_tj(tb:f32,tc:f32,td:f32,te:f32)->f32{let _e6=b_fs(tb,tc,td);return(1.8f*te)*_e6;}
fn b_tm(tk:f32)->f32{return smoothstep(.14f,.24f,tk);}
fn b_tt(tn:f32,to:f32,tp:f32)->f32{let _e3=b_tm(tp);return(_e3*smoothstep(.025f,.065f,tn))*smoothstep(.005f,.01f,to);}
fn b_tw(tu:f32)->f32{return max(4f*tu,.005f);}
fn b_ud(tx:f32,ty:vec2f,tz:f32)->f32{return log2(max(((.75f*tx)*tz)/min(ty.x,ty.y),1f));}
fn b_ui(ue:f32,uf:f32)->f32{return ue/max(.0066f,.45f*uf);}
fn b_va(uj:f32,uk:f32,ul:f32,um:f32,un:f32,uo:f32,up:f32)->f32{let ux=min(un,.085f)*smoothstep(.015f,.11f,um);let uy=smoothstep(.6f,2f,uk/max(ul,.000001f));let uz=mix(1f-smoothstep(3.5f,8f,uj),uy,up);let _e30=b_ep(ul/max(.0001f,.84f*ux));return(uz*_e30)*smoothstep(.32f,.88f,uo);}
fn b_vj(vb:f32,vc:f32,vd:f32,ve:f32)->f32{return mix(vd,ve,vb/max(vb-vc,.000001f));}
fn b_vt(vk:f32,vl:f32,vm:f32,vn:f32)->f32{let vs=(vk-vl)-(vm*vn);return smoothstep(.025f,.12f+(vm*.13f),vs);}
fn b_wd(vu:f32,vv:f32,vw:f32,vx:f32)->f32{let wc=((vu*vv)*smoothstep(0f,.22f,vw))*vx;return 1f-(.72f*wc);}
fn b_wi(we:vec3f)->vec2f{var wh:u32;let wg=bitcast<vec3<u32>>(vec3<i32>(we));wh=(((wg.x*2654435769u)+(wg.y*2246822507u))+(wg.z*3266489909u))+1757159915u;let _e17=wh;let _e18=wh;wh=(_e17^(_e18>>16u))*2146121005u;let _e24=wh;let _e25=wh;wh=(_e24^(_e25>>15u))*2221713035u;let _e31=wh;let _e32=wh;wh=_e31^(_e32>>16u);let _e36=wh;let _e40=wh;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_wl(wj:vec2f)->f32{return fract((wj.x*91.6875f)+(wj.y*13.875f));}
fn b_xk(wm:vec3f,wn:vec3f,wo:bool)->Bal{var wz:f32=4096f;var xa:f32=4096f;var xb:vec3f=vec3(0f);var xc:vec3f=vec3(0f);var xd:f32=0f;var xe:i32=-1i;var xf:i32;var xg:i32;var xh:vec3f;var xi:f32;var xj:f32;let ws=vec3<i32>(floor(wm));loop{let _e19=xe;if(_e19<=1i){}else{break;}
{xf=-1i;loop{let _e24=xf;if(_e24<=1i){}else{break;}
{xg=-1i;loop{let _e29=xg;if(_e29<=1i){}else{break;}
{let _e32=xg;let _e33=xf;let _e34=xe;let wt=vec3f(ws+vec3<i32>(_e32,_e33,_e34));xh=vec3f();xi=f32();xj=f32();if wo{let _e44=b_wi(wt);xh=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xi=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_wl(_e44);xj=_e65;}else{let _e73=b_eb(wt.xy+(vec2f(37f,17f)*wt.z));let _e85=b_eb((wt.xy+(vec2f(11f,29f)*wt.z))+vec2f(53.1f,91.7f));xh=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xi=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xj=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xh;let wx=(((wt+vec3(.15f))+(.7f*_e111))-wm)*wn;let _e118=xi;let _e119=xi;let wy=dot(wx,wx)/(_e118*_e119);let _e122=wz;if(wy<_e122){let _e124=wz;xa=_e124;let _e125=xb;xc=_e125;wz=wy;xb=wx;let _e126=xj;xd=_e126;}else{let _e127=xa;if(wy<_e127){xa=wy;xc=wx;}
}
}
continuing{let _e130=xg;xg=_e130+1i;}
}
}
continuing{let _e133=xf;xf=_e133+1i;}
}
}
continuing{let _e136=xe;xe=_e136+1i;}
}
let _e138=xa;let _e140=wz;let _e145=xc;let _e146=xb;let _e152=xd;let _e154=xb.z;let _e159=xc;let _e160=xb;let _e161=xc;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(wn.z,.001f),_e159,_e160-_e161);}
fn b_xp(xl:f32,xm:f32)->f32{return smoothstep(.012f,.032f,xl)*(1f-(.8f*xm));}
fn b_xr()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let xq=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(xq+_e23));}
fn b_yg(xs:vec3f,xt:vec3f,xu:f32,xv:f32,xw:f32,xx:f32)->Bch{let ye=normalize(xt.yz);let _e9=b_hd(xv,xw);let _e10=b_ja(ye,xt.x,xu,_e9,xx);let _e11=dpdx(xs);let _e12=dpdy(xs);let _e13=dpdx(xt);let _e14=dpdy(xt);let _e15=dpdx(ye);let _e16=dpdy(ye);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,xw);}
fn b_yl(yh:f32,yi:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gj(yh,yi,_e5,_e9,_e13,_e17);return _e18;}
fn b_yp(ym:f32)->f32{var yo:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;yo=_e26>0f;}else{yo=true;}
let _e30=yo;return select(_e4,mix(_e8,_e12,ym),_e30);}
fn b_ys(yq:f32)->f32{return smoothstep(.004f,.015f,yq);}
fn b_yt()->f32{let _e3=u.bf.w;let _e4=b_xr();return _e3*_e4;}
fn b_yy(yu:f32,yv:f32)->f32{let _e5=u.an.x;let _e6=b_xr();let _e8=b_tt(yu,_e5,yv*_e6);return _e8;}
fn b_yz()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zg(za:f32,zb:f32,zc:f32)->f32{let _e3=b_yt();let _e4=b_fj(za,_e3);let _e8=u.an.x;let _e12=u.ao.z;let _e13=b_yz();let _e20=b_tj(_e4,_e8,zb,_e12*(1f+(_e13*(1f-zc))));return _e20;}
fn b_zq(zh:vec4f,zi:f32,zj:i32,zk:f32)->f32{var zp:f32=0f;if(zi<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,zh.xy,zk);zp=_e11.z;}
if(zi>0f){let _e15=zp;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,zh.zw,zk);zp=mix(_e15,_e19.z,zi);}
let _e22=zp;return _e22-.5019608f;}
fn b_aaj(zr:vec4f,zs:vec4f,zt:f32,zu:i32,zv:f32,zw:f32)->f32{var aag:f32;var aah:f32=0f;var aai:i32=1i;let _e7=b_zq(zr,zt,zu,zv);aag=.49803922f-_e7;loop{let _e14=aah;if(_e14<1f){}else{break;}
{let _e17=aai;let aae=min(1f,f32(_e17)*zw);let _e25=b_zq(zr-(aae*zs),zt,zu,zv);let aaf=(.49803922f-aae)-_e25;if(aaf<=0f){let _e29=aag;let _e30=aah;let _e31=b_vj(_e29,aaf,_e30,aae);aah=_e31;break;}
aag=aaf;aah=aae;}
continuing{let _e33=aai;aai=_e33+1i;}
}
let _e35=aah;return _e35;}
fn b_abd(aak:vec4f,aal:vec4f,aam:f32,aan:i32,aao:f32,aap:f32,aaq:f32)->f32{var abb:f32=0f;var abc:i32=1i;let aay=.49803922f-aap;loop{let _e13=abc;if(_e13<=3i){}else{break;}
{let _e16=abc;let _e17=abc;let aaz=.075f*f32(_e16*_e17);let _e24=b_zq(aak+(aaz*aal),aam,aan,aao);let _e25=abb;let _e26=b_vt(_e24,aay,aaz,aaq);abb=max(_e25,_e26);}
continuing{let _e29=abc;abc=_e29+1i;}
}
let _e31=abb;return _e31;}
fn b_adr(abe:vec3f,abf:f32,abg:vec3f,abh:vec3f,abi:vec2f,abj:f32,abk:f32,abl:f32,abm:f32,abn:i32,abo:f32,abp:Bch)->Bdd{var ado:f32=0f;var adp:f32=0f;var adq:bool;let acc=abp.bx;let acd=abp.by;let ace=normalize(abe.yz);let acf=abp.cd;let acg=abp.ce;let ach=abp.cf;let _e21=u.bg;let aci=_e21.xyz-abg;let acj=normalize(aci);let ack=dot(acj,abh);let acl=max(abi.x,abi.y);let acm=length(aci);let _e30=b_tt(abf,abm,abk);let _e36=b_tm(abk);let _e37=b_va(acm,abj,acl,abf,abm,ack,_e36);let aco=(1f-(_e30*(1f-abl)))*_e37;let _e44=b_ep(acl/max(.84f*abm,.0001f));let acp=mix(aco,_e44,_e30);if((abj*max(aco,acp))<=0f){return Bdd(abe,acf,1f);}
let acq=cross(acd,abh);let acr=cross(abh,acc);let acs=dot(acc,acq);let act=sign(acs)/max(abs(acs),.0000000001f);let acu=vec2f(dot(acj,acq),dot(acj,acr))*((act*abj)/max(ack,.38f));let acv=((acg*acu.x)+(ach*acu.y))*aco;let _e74=b_ey(ace);let acx=1f-smoothstep(2.8f,4.5f,acm);let _e81=b_hd(abm,abp.cg);let _e91=textureDimensions(bark_atlas_a,0i);let acz=max(abi.x/_e81.x,abi.y/_e81.y)*f32(_e91.x);let ada=log2(max(max(1f,abj/.006f),4f*acm));let adb=log2(max(1f,2f*acm));let adc=max(mix(ada,adb,acx),log2(max(1f,acz)));let add=mix(8f,12f,smoothstep(.012f,.042f,abj));let ade=mix(4f,add,acx);let adf=1f/ade;if(aco>0f){let _e130=b_aaj(acf+(.49803922f*acv),acv,_e74,abn,adc,adf);ado=_e130;}else{let _e131=b_zq(acf,_e74,abn,adc);ado=.49803922f-_e131;}
let _e133=ado;let adh=select(0f,_e133-.49803922f,aco>0f);let adi=acf-(adh*acv);let _e143=u.bh;let adj=_e143.xyz;let adk=dot(abh,adj);if(adk>0f){adq=abo>0f;}else{adq=false;}
let _e155=adq;if _e155{let adl=vec2f(dot(adj,acq),dot(adj,acr))*(act*abj);let adm=(acg*adl.x)+(ach*adl.y);let _e166=ado;let _e167=b_abd(adi,adm,_e74,abn,adc,_e166,adk);adp=_e167;}
let adn=abe-(((abp.bz*acu.x)+(abp.ca*acu.y))*(adh*aco));let _e178=adp;let _e179=b_wd(abo,acp,adk,_e178);return Bdd(adn,adi,_e179);}
fn b_adw(ads:f32)->f32{let adu=1.1f*ads;if(adu<.1f){return(5f*adu)*adu;}
let adv=max(adu-1f,0f);return(adu-.05f)-((5f*adv)*adv);}
fn b_aeb(adx:f32,ady:f32)->f32{return clamp(((1.1f*adx)-ady)/.1f,0f,1f);}
fn b_aef(aec:f32)->f32{let aee=clamp(aec,0f,1f);return(((aee*aee)*aee)*(1f-(.5f*aee)))+max(aec-1f,0f);}
fn b_aer(aeg:f32,aeh:f32,aei:f32)->f32{let aem=max(aei,.001f);if(aeh<.001f){return smoothstep(-1f-aem,-1f+aem,aeg)*(1f-smoothstep(1f-aem,1f+aem,aeg));}
let aen=aeg+(.5f*aeh);let aeo=aeg-(.5f*aeh);let _e32=b_aef(((aen+1f)+aem)/(2f*aem));let _e39=b_aef(((aeo+1f)+aem)/(2f*aem));let aep=_e32-_e39;let _e47=b_aef(((aen-1f)+aem)/(2f*aem));let _e54=b_aef(((aeo-1f)+aem)/(2f*aem));let aeq=_e47-_e54;return((2f*aem)*(aep-aeq))/aeh;}
fn b_agr(aes:vec2f,aet:f32,aeu:f32,aev:vec2f,aew:vec4f,aex:vec2<i32>)->vec2f{var agn:vec2f=vec2(1f);var ago:i32;var agp:i32;var agq:i32;let afe=.5f*aew.y;let aff=.06f*aew.y;let afg=afe/.8f;let afh=max(1f/max(aew.x,.001f),aff/.3f);let _e24=b_adw(.8f);let afj=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aff/afh);let afk=vec2(1f-exp(-(afj)));let _e48=b_ep(max(aev.x/min(.5f*aeu,aew.y),aev.y/afh));if(_e48<=0f){return afk;}
let afm=vec3f((aes*aeu)/vec2(afg),aet/afh);let afn=vec3<i32>(floor(afm));let afo=vec2f(-(aes.y),aes.x);let afp=min(i32(ceil(((.5f*aev.x)/afg)+.8f)),aex.x);let afq=fract(afm.z);let afr=(((.5f*aev.y)/afh)+.15f)+((1.15f*aff)/afh);let afs=vec2<i32>(max(i32(ceil((afq-afr)-.5f)),-(aex.y)),min(i32(floor((afq+afr)-.5f)),aex.y));if(afs.x>afs.y){return afk*(1f-_e48);}
let aft=aeu/afg;ago=-(afp);loop{let _e112=ago;if(_e112<=afp){}else{break;}
{agp=-(afp);loop{let _e116=agp;if(_e116<=afp){}else{break;}
{let _e119=agp;let _e120=ago;let afu=vec2f(afn.xy+vec2<i32>(_e119,_e120));if(abs(length(afu+vec2(.5f))-aft)>1.5f){continue;}
agq=afs.x;loop{let _e134=agq;if(_e134<=afs.y){}else{break;}
{let _e138=agq;let afv=vec3f(afu,f32(afn.z+_e138));let _e153=b_eb((afv.xy+(vec2f(29f,13f)*afv.z))+vec2f(3.1f,47.9f));let _e165=b_eb((afv.xy+(vec2f(17f,37f)*afv.z))+vec2f(71.3f,23.7f));let _e173=b_aeb(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let afz=afv+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let aga=(afz-afm)*vec3f(afg,afg,afh);let agb=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let agc=dot(aga.xy,aes)/(afe*agb);let agd=sqrt(max(1f-(agc*agc),0f));if(agd<=0f){continue;}
let age=(afe*agb)*agd;let agf=(aff*agb)*agd;let agg=dot(aga.xy,afo)/age;let agh=aga.z/agf;let agi=aev.x/age;let agj=smoothstep(.58f,1f,abs(agg));let agk=1f+(((.21f-agj)*.7f)*(1f-smoothstep(.1f,.7f,agi)));let _e242=b_aer(agg,agi,.065f);let _e248=b_aer(agh/agk,aev.y/(agf*agk),.15f);let agl=_e242*_e248;let _e251=b_aer(agg,agi,.38f);let _e255=b_aer(agh,aev.y/agf,1f);let agm=_e251*_e255;let _e257=agn;agn=_e257*(vec2(1f)-(vec2f(agl,agm)*_e173));}
continuing{let _e265=agq;agq=_e265+1i;}
}
}
continuing{let _e268=agp;agp=_e268+1i;}
}
}
continuing{let _e271=ago;ago=_e271+1i;}
}
let _e273=agn;return mix(afk,vec2(1f)-_e273,_e48);}
fn b_ahb(ags:vec2f,agt:f32,agu:f32,agv:vec2f)->f32{let _e6=u.az;let _e8=b_agr(ags,agt,agu,agv,_e6,b_dw);let aha=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*aha;}
fn b_ahm(ahc:vec2f,ahd:f32,ahe:f32,ahf:vec2f)->f32{var ahk:bool;var ahl:bool;if false{let _e10=u.az.z;ahk=_e10<=0f;}else{ahk=true;}
let _e14=ahk;if!(_e14){let _e21=u.az.y;ahl=_e21<=0f;}else{ahl=true;}
let _e25=ahl;if _e25{return 0f;}
let _e27=b_ahb(ahc,ahd,ahe,ahf);return _e27;}
fn b_ahr(ahn:f32,aho:f32)->f32{let _e2=b_yt();let _e3=b_fj(ahn,_e2);let _e7=u.an.x;let _e8=b_fs(_e3,_e7,aho);let _e9=b_yz();return _e8*(1f+_e9);}
fn b_aik(ahs:vec2f,aht:f32,ahu:f32,ahv:f32,ahw:vec2f,ahx:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_ie(ahs,aht,ahu,_e14);let _e16=b_ahr(ahu,ahv);let _e26=textureDimensions(bark_atlas_a,0i);let aih=max(ahw.x/_e14.x,ahw.y/_e14.y)*f32(_e26.x);let aii=log2(max(max(1f,_e16/.006f),aih));let _e36=b_ey(ahs);let _e40=u.bi.x;let _e42=b_zq(_e15,_e36,i32(_e40),aii);return(_e16*_e42)-ahx;}
fn b_akd(ail:vec3f,aim:vec3f,ain:vec3f,aio:vec3f,aip:vec3f,aiq:vec3f,air:vec3f,ais:f32,ait:vec2f,aiu:f32,aiv:f32,aiw:vec2f)->vec3f{var aka:bool;var akb:f32;var akc:u32=0u;let _e14=u.bg;let ajj=normalize(_e14.xyz-air);let ajk=dot(aio,ajj);let ajl=ajj-(aio*ajk);let ajm=length(ajl);if!(ajm<.0001f){aka=ajk<=0f;}else{aka=true;}
let _e30=aka;if _e30{return ail;}
let ajn=cross(aiq,aio);let ajo=cross(aio,aip);let ajp=dot(aip,ajn);let ajq=sign(ajp)/max(abs(ajp),.0000000001f);let ajr=ajl/vec3(ajm);let ajs=vec2f(dot(ajr,ajn),dot(ajr,ajo))*ajq;let ajt=max((ait.x+ait.y)-ais,0f);let _e54=u.ao.z;akb=((_e54*ajt)*ajm)/max(ajk,.3f);loop{let _e63=akc;if(_e63<2u){}else{break;}
{let _e66=akb;let aju=ajs*_e66;let ajv=(ail-(aju.x*aim))-(aju.y*ain);let ajw=normalize(ajv.yz);let _e78=b_ahm(ajw,ajv.x,aiu,aiw);let _e79=b_aik(ajw,ajv.x,aiu,aiv,aiw,_e78);let ajy=max((ait.x+ait.y)-_e79,0f);let _e86=akb;let _e90=u.ao.z;akb=mix(_e86,((_e90*ajy)*ajm)/max(ajk,.3f),.5f);}
continuing{let _e98=akc;akc=_e98+1u;}
}
let _e101=akb;let ajz=ajs*_e101;return(ail-(ajz.x*aim))-(ajz.y*ain);}
fn b_akl(ake:f32,akf:f32,akg:f32)->f32{let akk=mix(.15f,1f,smoothstep(1f,2.5f,ake/max(akf,.0001f)));return(akg*akk)*(.32f+(.24f*smoothstep(.01f,.05f,ake)));}
fn b_akz(akm:vec2f,akn:vec2f,ako:vec2f,akp:i32,akq:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let akw=f32(_e7.x);let akx=log2(akw)+(.25f*log2(max(dot(akn,akn)*dot(ako,ako),.000000000000000000000001f)));let _e21=b_tw(0f);let _e22=b_ud(_e21,akq,akw);let aky=max(_e22,akx);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,akm,aky);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_alv(ala:vec2f,alb:vec2f)->vec4f{var alu:vec4f;let ale=vec2f(830f,510f);let _e7=b_jt(ala*ale,alb*ale);let alg=_e7.x-.5f;let alh=vec2f(1460f,215f);let ali=alb*alh;let _e21=b_jt((ala*alh)+(vec2f(.58f,.09f)*alg),ali);let _e25=b_ep(max(ali.x,ali.y));let all_=_e25*(_e21.x-.5f);let _e37=b_ep(max(alb.x*ale.x,alb.y*ale.y));let aln=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);alu=vec4f((.78f*all_)+((.72f*alg)*_e37),aln,0f);let alo=vec2f(1930f,2990f);let alp=alb*alo;let _e67=b_ep(max(alp.x,alp.y));if(_e67>0f){let alr=vec2f(.72f*alg,.85f*all_);let _e81=b_jt(((ala*alo)+alr)+vec2f(37.1f,16.3f),alp);let alt=smoothstep(.68f,.95f,_e81.x);let _e86=alu;alu=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*alt));}
let _e102=alu;return _e102;}
fn b_ams(alw:vec2f,alx:f32,aly:f32,alz:vec2f,ama:f32)->vec4f{var amr:vec4f=vec4(0f);let amg=alw*aly;let _e17=b_ev(vec2f(dot(amg,vec2f(319f,248f)),alx*81f),alz*vec2f(405f,81f));let amh=_e17-.5f;if(ama<1f){let _e27=b_alv(vec2f(amg.x,alx),alz);amr=_e27*vec4f(1f,-(alw.y),1f,1f);}
if(ama>0f){let _e43=b_alv(vec2f(amg.y,alx)+vec2f(.031f,.113f),alz);let _e44=amr;amr=mix(_e44,_e43*vec4f(1f,alw.x,1f,1f),ama);}
let amj=alx*37f;let _e57=b_eb(vec2f(floor(amj),17f));let aml=dot(alw,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let amm=(fract(amj)-(.23f+(.54f*_e57)))+(.032f*aml);let _e78=amr.x;let amn=(amm*38f)+(.46f*_e78);let _e88=b_ep(alz.y*1600f);let _e91=amr.x;let amo=(smoothstep(-.32f,.84f,aml)*_e88)*smoothstep(-.5f,.1f,amh+_e91);let amp=1f-smoothstep(0f,1f,abs(amn));let amq=1f-smoothstep(0f,1f,abs(amn-.85f));let _e111=amr;return _e111+vec4f((.56f*amh)+(amo*((.39f*amq)-(.57f*amp))),0f,(amo*.18f)*(amp-amq),0f);}
fn b_aqc(amt:vec3f,amu:Bdd,amv:f32,amw:Bch,amx:vec3f,amy:f32,amz:f32,ana:i32,anb:vec2f,anc:vec3f,and:f32,ane:f32,anf:f32,ang:f32,anh:f32)->Bcm{var apt:vec4f=vec4(0f);var apu:vec4f=vec4(0f);var apv:vec4f=vec4(0f);var apw:vec2f;var apx:vec2f=vec2(0f);var apy:vec3f;var apz:vec3f=vec3(0f);var aqa:vec3f=vec3(0f);var aqb:vec2f;let anx=normalize(amt.yz);let any_=amu.db;let _e18=b_ey(anx);let aoa=vec2f(-(anx.y),anx.x);let aob=vec2f(dot(amw.cb,aoa),dot(amw.cc,aoa));let aoc=vec2f(amw.bz.x,amw.ca.x);let aod=((amw.bx*aoc.y)-(amw.by*aoc.x))*sign((aob.x*aoc.y)-(aob.y*aoc.x));let aoe=amw.ce;let aof=amw.cf;let aog=(amw.bx*aoc.x)+(amw.by*aoc.y);let aoh=max(length(amw.bx),length(amw.by));let aoi=smoothstep(.0005f,.002f,aoh);let aoj=1f-(.82f*aoi);let aok=max(length(amw.cb),length(amw.cc));let aol=1f-smoothstep(.24f,.85f,aok);let _e81=textureDimensions(bark_atlas_b);let aom=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(aol<=0f){let aon=textureLoad(bark_atlas_b,vec2(0i),aom);return Bcm(amx,0f,1f,vec4f(aon.xy,0f,0f));}
if(_e18<1f){let _e121=textureSampleGrad(bark_atlas_a,bark_repeat,any_.xy,aoe.xy,aof.xy);apt=_e121;let _e127=textureSampleGrad(bark_atlas_b,bark_repeat,any_.xy,aoe.xy,aof.xy);apv=_e127;}
if(_e18>0f){let _e135=textureSampleGrad(bark_atlas_a,bark_repeat,any_.zw,aoe.zw,aof.zw);apu=_e135;let _e136=apv;let _e142=textureSampleGrad(bark_atlas_b,bark_repeat,any_.zw,aoe.zw,aof.zw);apv=mix(_e136,_e142,_e18);}
if(aol<1f){let _e149=textureLoad(bark_atlas_b,vec2(0i),aom);let _e150=apv;apv=mix(_e149,_e150,aol);}
let _e153=apt;let _e154=apu;let aop=mix(_e153,_e154,_e18);let _e156=b_ys(amv);let aor=mix((.45f*aol)*(1f-aoi),1f,_e156);let _e165=b_fj(amv,anh);let _e166=b_fe(_e165,ang);let aos=(aol*_e156)*_e166;let aot=aop.z-.5019608f;let _e173=apt.x;let _e178=apu.x;let aou=vec2f(mix(-(anx.y)*(_e173-.5019608f),anx.x*(_e178-.5019608f),_e18),aop.y-.5019608f)*2.007874f;let aov=aod-(amx*dot(amx,aod));let aow=aov*inverseSqrt(max(dot(aov,aov),.000000000000000000000001f));let aox=cross(amx,aow);let aoy=aox*sign(dot(aox,aog));let aoz=sqrt(max(.02f,1f-dot(aou,aou)));let apa=smoothstep(0f,.002f,amy);let _e209=b_hd(amy,amw.cg);let _e212=u.bg;let apc=abs(dot(amx,normalize(_e212.xyz-anc)));let apd=mix(.18f,1f,smoothstep(.1f,.58f,apc));let ape=mix(.32f,1f,smoothstep(.1f,.54f,apc));let _e230=b_akl(amv,ang,aor);let apf=max(aos,aol*_e230)*mix(.32f,amz,apa);apw=aou*(apf*apd);if(ane>0f){let _e242=b_ui(anf,amy);let apg=(ane*aol)*max(_e242-apf,0f);if(_e18<1f){let _e255=b_akz(any_.xy,aoe.xy,aof.xy,ana,_e209);apx=_e255*vec2f(-(anx.y),1f);}
if(_e18>0f){let _e263=apx;let _e267=b_akz(any_.zw,aoe.zw,aof.zw,ana,_e209);apx=mix(_e263,_e267*vec2f(anx.x,1f),_e18);}
let _e273=apw;let _e274=apx;apw=_e273+(_e274*apg);}
let _e279=apw.x;let _e283=apw.y;apy=normalize(((amx*aoz)+(aow*_e279))+(aoy*_e283));let aph=abs(aoe)+abs(aof);let api=max(1.15f*anb.x,.00001f);let _e305=b_ep(aoh/api);let apj=(((anb.y*aol)*aor)*smoothstep(0f,.001f,anb.x))*_e305;if(apj>0f){if(_e18<1f){let _e316=b_kq(any_.xy,api,aph.xy,_e209);apz=_e316*vec3f(1f,-(anx.y),1f);}
if(_e18>0f){let _e327=b_kq(any_.zw,api,aph.zw,_e209);let apk=_e327*vec3f(1f,anx.x,1f);let _e333=apz;apz=mix(_e333,apk,_e18);}
let _e335=apz;apz=_e335*apj;let _e338=apv.z;let _e340=apz.x;apv.z=_e338+(.28f*_e340);let _e344=apy;let _e346=apz.y;let _e349=apz.z;apy=normalize(_e344-(.3f*((aow*_e346)+(aoy*_e349))));}
let _e358=u.bg;let apl=length(_e358.xyz-anc);let apm=((((1f-smoothstep(1.4f,2.35f,apl))*(1f-smoothstep(.0007f,.0016f,aoh)))*smoothstep(.18f,.55f,apc))*aol)*aor;if(apm>0f){if(_e18<1f){let _e388=b_lw(any_.xy,aph.xy,aoh,apa,and,_e209);aqa=_e388*vec3f(1f,-(anx.y),1f);}
if(_e18>0f){let _e399=b_lw(any_.zw,aph.zw,aoh,apa,and,_e209);let apn=_e399*vec3f(1f,anx.x,1f);let _e405=aqa;aqa=mix(_e405,apn,_e18);}
let apo=smoothstep(.004f,.02f,amy);let app=((apm*mix(.24f,.56f,aos))*mix(.32f,1f,apo))*(1f-(.44f*and));let _e424=apv.z;let _e428=aqa.x;apv.z=_e424+((.42f*app)*_e428);let _e432=apv.w;let _e438=aqa.x;apv.w=_e432+((mix(.26f,.64f,apo)*app)*_e438);let _e441=apy;let _e445=aqa.y;let _e448=aqa.z;apy=normalize(_e441-((.86f*app)*((aow*_e445)+(aoy*_e448))));}
let _e456=apv;aqb=(2f*aor)*(_e456.zw-vec2(.5019608f));let _e467=b_ep(aoh*880f);let apq=((1f-_e156)*aol)*_e467;if(apq>0f){let apr=vec2f(amv*(length(amw.cb)+length(amw.cc)),abs(aoc.x)+abs(aoc.y));let _e484=b_ams(anx,amt.x,amv,apr,_e18);let _e485=apy;apy=normalize(_e485-((apq*apd)*((aow*_e484.y)+(aoy*_e484.z))));let _e496=aqb.x;aqb.x=_e496+(apq*(_e484.x+_e484.w));}
let _e502=apy;let _e510=apv;let _e513=aqb.x;let _e515=aqb.y;return Bcm(_e502,((aot*apf)*apa)*ape,mix(1f,aop.w,apf*ape),vec4f(_e510.xy,_e513,_e515*aoj));}
fn b_arf(aqd:vec3f,aqe:f32,aqf:Bcm,aqg:Bch,aqh:vec2f,aqi:vec3f,aqj:f32,aqk:f32,aql:vec4f,aqm:f32)->Bcz{var ard:vec2f=vec2(0f);var are:bool;let aqx=normalize(aqd.yz);if(aql.z>0f){are=aql.y>0f;}else{are=false;}
let _e24=are;if _e24{let _e28=b_agr(aqx,aqd.x,aqe,aqh,aql,b_dx);ard=aql.z*_e28;}
let aqy=1f-smoothstep(.24f,.85f,max(length(aqg.cb),length(aqg.cc)));let aqz=mix(1f,.89f,aqk*aqy)-(.12f*aqf.cl.z);let ara=vec3f(1.16f,1f,.76f)*aqf.cl.z;let _e65=ard.x;let arb=(aqi*max(vec3(.16f),vec3(1f)+ara))*(1f+(aql.w*_e65));let _e74=ard.y;let arc=(-.03f*aql.y)*_e74;let _e87=b_ey(aqx);return Bcz(aqf,arb,clamp(aqj*aqz,.04f,1f),0f,aqf.ck*(1f-(.12f*aqm)),arc,1f,0f,aqg.cd,_e87,abs(aqg.ce)+abs(aqg.cf),0f);}
fn b_arn(arg:f32,arh:f32,ari:f32)->f32{let arm=smoothstep(0f,.1f,arh)*(1f-smoothstep(0f,.05f,ari));return arg*(1f-arm);}
fn b_arx(aro:f32,arp:f32,arq:f32)->f32{let aru=max(arq,0f);let arv=((.5208f*exp(-1.744f*aru))+((aro*.2839f)*exp(-2.376f*aru)))+((arp*.3891f)*exp(-1.619f*aru));let arw=((.754f*exp(-1.62f*aru))+((aro*.5795f)*exp(-2.34f*aru)))+((arp*.3038f)*exp(-1.44f*aru));let _e46=u.bd.x;return mix(arv,arw,_e46);}
fn b_asc(ary:f32,arz:f32)->f32{return select(ary,ary+(.5f*arz),b_dv);}
fn b_ash(asd:f32,ase:f32)->f32{return asd*ase;}
fn b_ask(asi:f32)->f32{let _e8=b_eb(vec2f(asi*53f,(asi*131f)+11f));return _e8;}
fn b_asw(asl:f32,asm_:f32,asn:f32,aso:f32)->f32{let ast=asm_-asl;let asu=sqrt(max((aso*aso)-((.6f*ast)*ast),0f))/ast;if(asu<.001f){return smoothstep(asl,asm_,asn);}
let asv=(asn-asl)/ast;let _e22=b_aef(asv+(.5f*asu));let _e26=b_aef(asv-(.5f*asu));return(_e22-_e26)/asu;}
fn b_ato(asx:f32,asy:f32,asz:f32,ata:f32,atb:vec3f,atc:f32,atd:f32)->f32{let _e8=b_asw(asz,asz+ata,asx,asy);let atm=clamp((asx-asz)/(asz+(2f*ata)),0f,1f);let _e21=b_asw(asz+ata,asz+(2.2f*ata),asx,asy);let atn=_e8*(1f-_e21);return(((_e8*atc)+((atb.x*atm)*_e8))+((atb.y*atn)*atc))+(((atb.z*1f)*atn)*smoothstep(0f,.25f,atd));}
fn b_avk(atp:vec2f,atq:f32,atr:f32,ats:f32,att:vec2f,atu:vec2f,atv:vec4f,atw:vec3f)->Bdj{var avi:f32;var avj:f32;let auf=atw.x;let aug=atv.z;let auh=atv.w;let aui=select(0f,atw.z,b_dv);let _e15=b_asc(auh,aui);let _e17=b_arx(aug,_e15,atw.y);let _e19=b_ash(atv.x,ats);let aul=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aul;}
let aum=_e19*(1f+max(atv.y,0f));let aun=1f+(3f*aui);let auo=_e19*aun;let aup=max(att.x,att.y)/_e19;let auq=1f+max(atv.y,0f);let aur=vec3f((atp*atr)/vec2(auo),atq/aum);let _e71=b_ev(vec2f(dot(aur.xy,vec2f(.9f,-.7f)),aur.z*1.3f),vec2f((att.x*1.14f)/auo,(att.y*1.3f)/aum));let _e90=b_ev(vec2f(dot(aur.xy,vec2f(-.6f,1.1f)),aur.z*1.1f),vec2f((att.x*1.3f)/auo,(att.y*1.1f)/aum));let aus=vec2f(_e71,_e90);let aut=(aur+vec3f(.9f*(atu-vec2(.5f)),.45f*((atu.x+atu.y)-1f)))+(.55f*vec3f(aus.x-.5f,aus.y-.5f,.5f*(aus.x-aus.y)));let auu=vec3f(aun,aun,auq);let _e123=b_xk(aut,auu,false);let _e125=b_ask(_e123.ah);let aux=(2f*_e125)-1f;let auy=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let auz=1f+(auf*((.4f*aux)+(.75f*auy)));let ava=.2f*max(atw.y,0f);let avb=vec3f(aug,auh,aui);avi=_e123.ag;let _e158=avi;let _e163=b_ato(_e158,aup,ava+.012f,.14f,avb,auz,_e123.ai);avj=_e163;let _e168=u.bd.x;if(_e168>0f){let avc=vec2f(att.x/auo,att.y/_e19)*8f;let _e188=b_ev(vec2f(dot(aur.xy,vec2f(.8f,-.6f)),aur.z*auq)*8f,avc);let _e203=b_ev((vec2f(dot(aur.xy,vec2f(-.6f,.8f)),aur.z*auq)*8f)+vec2f(17.3f,29.1f),avc);let _e204=avi;let avf=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_ato(avf,aup,ava+.006f,.06f,avb,auz,_e123.ai);let _e216=avj;let _e220=u.bd.x;avj=mix(_e216,_e215,_e220);let _e222=avi;let _e226=u.bd.x;avi=mix(_e222,avf,_e226);}
let _e228=avi;let avh=clamp(_e228/max(aup,.00001f),0f,1f);let _e235=avj;let _e245=avi;return Bdj(_e235,mix(.5f,_e125,avh),_e125,select(vec3(.5f),aut+(_e123.aj/auu),b_dv),clamp(.5f+(_e245/max(aup,.15f)),.5f,1f));}
fn b_avq(avl:vec3f)->f32{let avn=floor(avl);let _e9=b_eb(avn.xy+(vec2f(37f,17f)*avn.z));let _e21=b_eb((avn.xy+(vec2f(11f,29f)*avn.z))+vec2f(53.1f,91.7f));let _e28=b_ask(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_awt(avr:vec2f,avs:f32,avt:f32,avu:f32,avv:vec2f,avw:vec4f,avx:vec3f)->vec3f{var awq:bool;var awr:bool;var aws:bool;if!(avw.x<=0f){awq=avu<=0f;}else{awq=true;}
let _e16=awq;if!(_e16){awr=avt<=avu;}else{awr=true;}
let _e22=awr;if _e22{return vec3f(.5f,0f,0f);}
let awf=.3f+(.7f*smoothstep(2.5f,20f,avt/avu));let _e41=b_ep(max(avv.x,avv.y)/(avw.x*awf));let awh=smoothstep(1f,2.5f,avt/avu)*smoothstep(0f,.002f,min(avw.x,avu));let awi=avx.z*awh;if(_e41<=0f){let _e56=b_adw(awi);return vec3f(.5f,_e56,0f);}
let awj=(avr*avt)/vec2(avu);let _e65=b_avk(awj,avs,avu,awf,avv,vec2(.5f),avw,avx);let _e69=b_asc(avw.w,avx.z);let _e71=b_arx(avw.z,_e69,avx.y);let awm=mix(.5f,_e65.df,awh*_e41);let awn=(_e65.de-_e71)*_e41;if false{aws=avx.z<=0f;}else{aws=true;}
let _e86=aws;if _e86{return vec3f(awm,0f,awn);}
let _e90=b_avq(_e65.dh);let _e91=b_aeb(awi,_e90);let _e93=b_aeb(awi,_e65.dg);let awp=mix(_e91,_e93,_e65.di);let _e96=b_adw(awi);return vec3f(awm,mix(_e96,awp,_e41),awn);}
fn b_axa(awu:vec3f,awv:vec3f)->vec3f{let _e4=u.ba;let awy=mix(awu,_e4.xyz,awv.z);let _e11=u.az.w;let awz=awy*(1f+(_e11*awv.y));let _e19=u.ay;return mix(awz,_e19.xyz,awv.x);}
fn b_ayf(axb:f32,axc:f32,axd:vec3f,axe:f32,axf:f32,axg:f32,axh:f32,axi:f32,axj:f32,axk:f32,axl:vec2f,axm:f32,axn:vec2f,axo:f32)->Baf{var aye:Baf;let _e16=u.bh;let ayd=dot(axd,_e16.xyz);let _e20=b_qv(axb,axc,axd.y,ayd,axe,axf,axg,axh,axi,axj,axk,axl,axm,axn);aye=_e20;let _e24=aye.ac;let _e25=b_ra(_e24,axo);aye.ac=_e25;let _e26=aye;return _e26;}
fn b_ayu(ayg:Bcm,ayh:f32,ayi:f32,ayj:f32,ayk:f32,ayl:f32,aym:f32)->f32{let _e12=b_ta(ayg.cj,ayg.cl.x,ayg.cl.z,ayh,ayi,ayj,ayk,ayl,aym);return _e12;}
fn b_azc(ayv:Bcz,ayw:Bcz,ayx:f32)->Bcz{let azb=Bcm(normalize(mix(ayv.cn.ci,ayw.cn.ci,ayx)),mix(ayv.cn.cj,ayw.cn.cj,ayx),mix(ayv.cn.ck,ayw.cn.ck,ayx),mix(ayv.cn.cl,ayw.cn.cl,ayx));return Bcz(azb,mix(ayv.co,ayw.co,ayx),mix(ayv.cp,ayw.cp,ayx),mix(ayv.cq,ayw.cq,ayx),mix(ayv.cr,ayw.cr,ayx),mix(ayv.cs,ayw.cs,ayx),mix(ayv.ct,ayw.ct,ayx),mix(ayv.cu,ayw.cu,ayx),mix(ayv.cv,ayw.cv,ayx),mix(ayv.cw,ayw.cw,ayx),mix(ayv.cx,ayw.cx,ayx),mix(ayv.cy,ayw.cy,ayx));}
fn b_bcn(azd:Bbw,aze:Bch,azf:vec2f,azg:f32)->Bcz{var bbv:f32=1f;var bbw:bool;var bbx:Bdd;var bby:vec3f;var bbz:bool;var bca:bool;var bcb:bool;var bcc:Bcm;var bcd:Bcz;var bce:f32=0f;var bcf:vec2f=vec2(0f);var bcg:bool;var bch:bool;var bci:vec3f;var bcj:f32;var bck:f32;var bcl:f32;var bcm:f32;let azl=normalize(azd.br);let azm=azd.bu.x;let azn=normalize(azd.bt.yz);let azo=azn*azm;let azp=aze.bx;let azq=aze.by;let azr=aze.bz;let azs=aze.ca;let _e19=u.ap.x;let azt=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bbw=_e35>0f;}else{bbw=false;}
let _e39=bbw;if _e39{let _e51=b_ev(vec2f(dot(azo,vec2f(.8f,.6f)),azd.bt.x)/vec2(azt),azf/vec2(azt));let _e52=bbv;let _e56=u.ap.y;bbv=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_yl(azm,max(azd.bu.y,0f));let _e68=b_yp(_e67);let _e71=u.am;let _e75=u.av;let azx=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(azm,_e81);let _e85=u.au;let azz=mix(azx,_e85.xyz,_e82);let _e88=b_ys(azm);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e94=b_yt();let _e95=b_fj(azm,_e94);let _e99=u.an.x;let bac=smoothstep(1f,2.5f,_e95/max(_e99,.0001f));let _e106=b_yy(azm,_e68);let _e107=b_zg(azm,_e68,_e106);let bae=_e88*_e107;let baf=max(azd.bs.y,0f);let bag=azg*smoothstep(1.8f,3.5f,baf/max(azm,.000001f));let _e123=u.az.z;let _e127=u.az.y;let _e135=u.az.x;let bah=(_e123*smoothstep(0f,.001f,_e127))*smoothstep(0f,1f,_e135);let _e143=u.ba.w;let bai=saturate(bah+_e143);let _e148=b_xr();let _e155=u.an.x;let _e159=u.bi.x;let _e164=u.ao.y;let _e165=b_adr(azd.bt,azm,azd.bs,azl,azf,bae,_e68*_e148,azd.bv.z,_e155,i32(_e159),_e164,aze);bbx=_e165;let _e168=bbx.da;bby=mix(_e168,azd.bt,bai*.9f);let _e176=u.bg;let baj=distance(_e176.xyz,azd.bs);if b_dv{bbz=_e88>0f;}else{bbz=false;}
let _e186=bbz;if _e186{bca=bah>0f;}else{bca=false;}
let _e192=bca;if _e192{let _e198=u.ao.z;bcb=_e198>0f;}else{bcb=false;}
let _e202=bcb;if _e202{let _e205=u.bg;let bak=dot(azl,normalize(_e205.xyz-azd.bs));let bal=max(azf.x,azf.y);let _e217=u.az.y;let _e224=u.ao.z;let bam=((.03f*_e217)*bah)*_e224;let _e234=b_ep(bal/max(bam,.00000001f));let ban=(((1f-smoothstep(3f,8f,baj))*_e234)*smoothstep(.24f,.65f,bak))*bac;if(ban>0f){let _e243=bby;let bao=normalize(_e243.yz);let _e247=bby.x;let _e248=b_ahm(bao,_e247,azm,azf);if(_e248>0f){let _e252=bby.x;let _e254=b_aik(bao,_e252,azm,_e68,azf,0f);let _e255=bby;let _e260=b_akd(_e255,azr,azs,azl,azp,azq,azd.bs,_e254-_e248,vec2f(_e254,0f),azm,_e68,azf);let _e261=bby;bby=mix(_e261,_e260,ban);}
}
}
let _e264=bbx;let _e268=u.an.x;let _e275=u.bi.x;let _e279=u.be;let _e287=u.an.x;let _e288=b_yt();let _e289=b_aqc(azd.bt,_e264,azm,aze,azl,_e88*_e268,mix(.32f,_e93,_e88),i32(_e275),_e279.xy,azd.bs,mix(1f,bai,_e88),_e106,bae,_e287,_e288);bcc=_e289;if(_e88<1f){let _e295=bcc;let _e296=bbv;let _e301=u.am.w;let _e304=u.az;let _e305=b_arf(azd.bt,azm,_e295,aze,azf,azz*_e296,_e301,_e82,_e304,azg);bcd=_e305;if(_e88<=0f){let _e308=bcd;return _e308;}
}
let _e309=bby;let bas=normalize(_e309.yz);let _e315=u.az.y;let bat=((.05f*_e315)*bah)*smoothstep(.55f,1.2f,baj);let bau=max(azf,vec2(bat));let _e330=u.bc.x;let _e334=u.bc.y;let _e338=u.ba.w;let _e339=bce;let _e340=b_arn(_e334,_e338,_e339);let _e343=u.bc;let bav=vec4f(_e330,_e340,_e343.zw);let _e347=bby.x;let _e351=u.an.x;let _e354=u.ao;let _e359=u.ba.w;let _e361=b_awt(bas,_e347,azm,_e351,bau,bav,vec3f(_e354.xw,_e359));if b_dv{let _e371=u.az.z;bcg=_e371>0f;}else{bcg=false;}
let _e375=bcg;if _e375{let _e381=u.az.y;bch=_e381>0f;}else{bch=false;}
let _e385=bch;if _e385{let _e389=u.az.z;let _e391=bby.x;let _e394=u.az;let _e396=b_agr(bas,_e391,azm,bau,_e394,b_dx);bcf=_e389*_e396;}
let _e400=bcc.cl.y;let _e404=u.ay.w;let bax=_e400*_e404;let _e407=bcf.x;let _e410=b_axa(azz,vec3f(bax,_e407,_e361.y));bci=_e410;let _e413=bcc.cj;let bay=max(_e413,0f);let _e417=bcc.cj;let baz=max(-(_e417),0f);let _e421=bci;let bba=dot(_e421,vec3f(.2126f,.7152f,.0722f));let _e428=bci;let _e432=u.as_;let bbb=(vec3(bba)-_e428)+_e432.xyz;let _e437=u.bh;let bbc=smoothstep(-.45f,.65f,-(dot(azl,_e437.xyz)));let _e446=u.bh;let bbd=saturate(.5f-(.5f*dot(azl,_e446.xyz)));let bbe=bbd*mix(.55f,1f,1f-smoothstep(0f,2.5f,baf));let _e463=bci;let _e466=u.aq;let _e471=u.aq.w;let _e477=u.ar;let _e482=u.ar.w;let _e487=u.as_.w;let _e494=u.at;let _e499=u.at.w;let bbf=((_e463+((_e466.xyz*_e471)*baz))+(((_e477.xyz*_e482)+(bbb*_e487))*bay))+((_e494.xyz*_e499)*bbe);let _e506=u.ao.x;bcj=_e506*((2f*_e361.x)-1f);let _e515=bcc.cj;let bbg=smoothstep(-.18f,.14f,_e515);let bbh=smoothstep(.015f,.003f,max(azf.x,azf.y));bck=_e361.z;let _e529=bck;let _e534=bcj;let bbi=vec3(1f+((.1f*bac)*_e529))+(((_e534*mix(.28f,.62f,bbg))*mix(1f,.45f,bbh))*vec3f(.32f,.27f,.19f));let bbj=1f-smoothstep(0f,.22f+azm,baf);let _e555=bbv;let _e557=bcc.ck;let _e561=u.am.w;let _e569=u.bf.x;let _e570=b_ayf(baf,azm,azl,_e555,baz,_e557,bag,_e561,bax,azd.bv.x,azo,azd.bt.x,azf,_e569);let bbl=_e570.ad;let _e574=bcc.cl.z;let _e580=u.ap.y;let _e586=u.ap.x;let _e593=bcc.cl.w;let bbm=(1f+_e574)+(((.6f*_e580)*smoothstep(0f,.02f,_e586))*_e593);let _e597=bbv;let bbn=saturate((((bbf*bbi)*_e597)*bbm)*_e570.aa)*(1f-(.28f*bbl));let bbo=mix(bbn,_e570.ab,_e570.ac);if(_e570.ac>.001f){let bbp=normalize(azl+vec3f(0f,.48f,0f));let _e622=bcc.ci;bcc.ci=normalize(mix(_e622,bbp,.52f*_e570.ac));}
let bbq=max(bbj,bag);let _e630=bcc.ck;let _e634=u.ap.z;bcl=_e630*(1f-(_e634*bbq));let _e643=u.bc.x;let _e649=u.ba.w;let _e651=bck;let bbr=((.018f*_e643)*_e649)*_e651;let _e656=u.az.y;let _e660=bcf.y;let bbs=bac*(((-.03f*_e656)*_e660)+bbr);let _e664=bcc;let _e668=u.am.w;let _e672=u.an.z;let _e673=b_ayu(_e664,_e668,_e672,_e68,_e67,bax,bbl);bcm=_e673;let _e675=bcm;bcm=mix(_e675,.95f,.85f*_e570.ac);let _e681=b_yt();let _e682=b_fj(azm,_e681);let _e686=u.an.x;let _e687=b_fe(_e682,_e686);let _e691=u.an.x;let bbt=(_e687*smoothstep(.015f,.032f,_e691))*(1f-smoothstep(.08f,.35f,bai));let _e702=bcc;let _e703=bcm;let _e704=bcl;let _e706=bbx.dc;let _e708=bbx.db;let _e709=b_ey(azn);let bbu=Bcz(_e702,bbo,_e703,bax,_e704,bbs,_e706,bbt,_e708,_e709,abs(aze.ce)+abs(aze.cf),_e570.ac);if(_e88<1f){let _e719=bcd;let _e720=b_azc(_e719,bbu,_e88);return _e720;}
return bbu;}
fn b_bcv(bco:f32,bcp:vec3f,bcq:vec3f)->vec2f{let bcu=.22f*max(length(bcp),length(bcq));let _e8=dpdx(bco);let _e9=dpdy(bco);return clamp(vec2f(_e8,_e9),vec2(-(bcu)),vec2(bcu));}
fn b_bdo(bcw:vec3f,bcx:vec3f,bcy:vec3f,bcz:vec3f,bda:f32,bdb:f32)->vec3f{let bdi=cross(bcz,bcw);let bdj=cross(bcw,bcy);let bdk=dot(bcy,bdi);let _e11=u.bg;let bdl=abs(dot(bcw,normalize(_e11.xyz-bcx)));let bdm=(bda*bdi)+(bdb*bdj);let bdn=normalize(bcw-((bdm*sign(bdk))/vec3(max(abs(bdk),.0000000001f))));return normalize(mix(bcw,bdn,smoothstep(0f,.6f,bdl)));}
fn b_bgz(bdp:vec3f,bdq:vec3f,bdr:vec3f,bds:Bcm,bdt:f32,bdu:f32,bdv:f32,bdw:f32,bdx:f32,bdy:vec4f,bdz:f32,bea:vec4f,beb:vec4f,bec:f32,bed:f32,bee:vec2f,bef:vec2f,beg:f32)->Bdq{var bgq:vec3f;var bgr:vec3f;var bgs:f32;var bgt:f32=1f;var bgu:f32;var bgv:f32=0f;var bgw:f32;var bgx:vec3f;var bgy:bool;let _e20=u.bh;let bez=_e20.xyz;let _e24=u.bg;let bfa=_e24.xyz-bdq;let bfb=length(bfa);let bfc=normalize(bfa);let bfd=1f-smoothstep(24f,36f,bfb);bgq=bdp;bgr=bdr;bgs=bdt;bgu=bdu;bgw=bdw;if(bfd>0f){bgv=saturate(-2.4f*bds.cj)*bfd;let bfe=dot(bdr,vec3f(.3f,.6f,.1f));let _e55=bgr;let _e60=bgs;let _e61=b_sf(_e55,bds.cj,bds.ck,bds.cl.w,bdx,bfd,_e60,beb,bec);bgr=_e61.xyz;bgs=_e61.w;let _e70=bgq;let bfg=(((((bdx*(1f-smoothstep(5.5f,8.5f,bfb)))*smoothstep(.24f,.56f,abs(dot(_e70,bfc))))*smoothstep(.008f,.095f,bds.cj))*smoothstep(.55f,.88f,bds.ck))*(1f-(.85f*bed)))*bfd;if(bfg>.005f){let _e97=b_oq(bdy,bdz,bea,bds.cl.w,bee,bef,beg);let bfi=_e97.x*bfg;if(bfi>.001f){let bfj=vec3f(.26f,.29f,.23f)*clamp((bfe*2f)+.42f,.48f,1.25f);let _e114=bgr;bgr=mix(_e114,bfj,.6f*bfi);let _e118=bgw;bgw=max(_e118,bfi);let _e129=bgq.y;let bfk=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bgq;let bfl=normalize(cross(bfk,_e134));let _e137=bgq;let bfm=cross(_e137,bfl);let bfn=(.22f*bfg)*(1f-smoothstep(2f,5f,bfb));let _e147=bgq;bgq=normalize(_e147-(bfn*((bfl*_e97.y)+(bfm*_e97.z))));}
}
let bfo=clamp(beb.w*smoothstep(.01f,.25f,-(bds.cj)),0f,1f);let _e166=bgv;let bfp=(_e166*smoothstep(.58f,.84f,bdt))*(1f-(.75f*bfo));let _e176=bgv;let bfq=_e176*(1f-smoothstep(.58f,.8f,bdt));let _e183=bgs;let _e184=bgw;bgs=saturate(_e183+(bfd*(((.14f*_e184)-(.1f*bds.cl.z))-(.08f*bds.cl.w))));let _e200=bgs;let _e201=bgw;bgs=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bgs;bgs=mix(_e207,.95f,saturate(.85f*bed));let _e213=bgs;bgs=mix(_e213,.94f,bfp);let _e216=bgs;bgs=mix(_e216,.55f,.65f*bfq);let _e221=bgu;bgu=max(_e221,.03f*bfq);let _e225=bgu;let _e230=bgw;bgu=_e225*(((1f-(.86f*bfp))*(1f-(.82f*_e230)))*(1f-(.88f*bed)));let _e242=bgq;let _e243=bgs;let _e244=b_ml(_e242,bfc,bez,_e243);bgt=mix(1f,_e244,bfd);}
let _e247=bgr;let _e248=bgt;bgx=_e247*_e248;let _e251=bgq;let bfr=dot(_e251,bez);let _e253=bgq;let bfs=dot(_e253,bfc);let bft=1f-saturate(bfs);let _e258=bgs;let _e264=bgv;let bfu=((smoothstep(.62f,.94f,_e258)*bds.ck)*(1f-(.85f*_e264)))*bfd;let bfv=(bed*.92f)*bfd;let bfw=max(bfu,bfv);let _e275=bgr;let bfx=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bfy=vec3f(.18f,.24f,.06f);let bfz=mix(bfx,bfy,saturate(bed*1.15f));let bga=mix(.11f,.24f,bed);let bgb=bfz*((pow(bft,mix(4.2f,3f,bed))*bfw)*bga);if(min(bfr,bfs)>0f){bgy=bdv>0f;}else{bgy=false;}
let _e313=bgy;if _e313{let bgc=normalize(bez+bfc);let _e316=bgq;let bgd=saturate(dot(_e316,bgc));let _e319=bgu;if(_e319>0f){let bge=1f-saturate(dot(bgc,bfc));let bgf=((((bge*bge)*bge)*bge)*bge)*smoothstep(0f,.02f,bdu);let _e334=bgu;let bgg=mix(_e334,1f,bgf)*(1f-((bfd*saturate(-3f*bds.cj))*.7f));let _e347=bgs;let _e348=bgs;let bgh=max(.08f,_e347*_e348);let bgi=1f-((bgd*bgd)*(1f-(bgh*bgh)));let bgj=bgh*bgh;let bgk=vec2f(bfr,bfs)*sqrt(vec2(bgj)+((1f-bgj)*vec2f(bfs*bfs,bfr*bfr)));let bgl=.5f/max(bgk.x+bgk.y,.000001f);let bgm=((bgh*bgh)*bgl)/(bgi*bgi);let _e382=bgx;bgx=mix(_e382,vec3(bgm),bgg);}
if(bfw>.001f){let _e390=b_ms(mix(.55f,.72f,bed),bgd);let bgo=.25f/max((bfr+bfs)-(bfr*bfs),.12f);let bgp=(((pow(bft,mix(3f,2.4f,bed))*_e390)*bgo)*bfw)*mix(.14f,.26f,bed);let _e409=bgx;bgx=_e409+(bfz*bgp);}
}
let _e412=bgr;let _e413=bgx;let _e414=bgs;let _e415=bgu;let _e416=bgq;return Bdq(_e412,_e413,_e414,_e415,bgb,_e416);}
fn b_bhe(bha:f32,bhb:f32)->f32{return min(1f,bha*(2.1f-(1.45f*bhb)));}
fn tree_bark(bhf:vec3f,bhg:vec4f,bhh:vec3f,bhi:vec3f,bhj:vec3f,bhk:mat4x4f,bhl:mat4x4f,bhm:mat4x4f,bhn:mat4x4f,bho:mat4x4f)->mat4x4f{var bin:vec3f;var bio:bool;var bip:bool;let bhz=vec4(0f);u=Bbq(bhk[0],bhk[1],bhk[2],bhk[3],bhl[0],bhl[1],bhl[2],bhl[3],bhm[0],bhm[1],bhm[2],bhm[3],bhn[0],bhn[1],bhn[2],bhn[3],bho[0],bho[1],bho[2],bho[3],vec4f(bhi,1f),vec4f(bhj,0f),vec4(0u),bhz,bhz,bhz,bhz,bhz,bhz,bhz);let bia=bhg.w;let bib=normalize(bhg.yz);let bic=bib*bia;let bid=Bbw(bhh,bhf,vec3f(bhg.x,bib),vec4f(bia,bhf.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bic);let _e57=dpdy(bic);let _e61=fwidth(bhg.x);let bie=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e70=u.bf.w;let _e71=b_xp(_e66,_e70);let _e72=b_xr();let bif=_e71*_e72;let _e78=u.an.x;let _e82=u.bc.y;let _e86=u.an.x;let _e87=b_fe(bia,_e86);let _e89=b_yg(bhf,bid.bt,bia,_e78,_e82,_e87*bif);let _e91=b_bcn(bid,_e89,bie,0f);let _e93=dpdx(bhf);let _e94=dpdy(bhf);let _e95=b_bcv(_e91.cs,_e93,_e94);bin=_e91.cn.ci;if b_dv{let _e105=u.az.z;if!(_e105>0f){let _e114=u.ba.w;bip=_e114>0f;}else{bip=true;}
let _e118=bip;bio=_e118;}else{bio=false;}
let _e120=bio;if _e120{let _e121=bin;let _e122=dpdx(bhf);let _e123=dpdy(bhf);let _e126=b_bdo(_e121,bhf,_e122,_e123,_e95.x,_e95.y);bin=_e126;}
let _e127=bin;let _e134=u.bb.x;let _e143=u.ax;let _e147=u.as_.w;let _e152=u.an.x;let _e156=u.bc.y;let _e157=b_hd(_e152,_e156);let _e159=b_bgz(_e127,bhf,_e91.co,_e91.cn,_e91.cp,_e134,0f,_e91.cq,_e91.cu,_e91.cv,_e91.cw,_e91.cx,_e143,_e147,_e91.cy,_e157,bic,bhg.x);let bik=max(-(_e91.cn.cj),0f);let bil=max(dot(_e159.dp,bhj),0f);let _e172=u.ao.y;let _e173=b_bhe(bik,bil);let bim=1f-(_e172*_e173);return mat4x4f(vec4f(_e159.dk,_e159.dm),vec4f(_e159.dp,_e91.cr),vec4f(_e91.ct*bim,_e159.dn,0f,0f),bhz);}`;
