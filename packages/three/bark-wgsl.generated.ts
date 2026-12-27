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
fn b_yx(yt:f32,yu:f32)->f32{let _e5=u.an.x;let _e6=b_xr();let _e8=b_tt(yt,_e5,yu*_e6);return _e8;}
fn b_yy()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zf(yz:f32,za:f32,zb:f32)->f32{let _e6=u.bf.w;let _e7=b_fj(yz,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_yy();let _e23=b_tj(_e7,_e11,za,_e15*(1f+(_e16*(1f-zb))));return _e23;}
fn b_zp(zg:vec4f,zh:f32,zi:i32,zj:f32)->f32{var zo:f32=0f;if(zh<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,zg.xy,zj);zo=_e11.z;}
if(zh>0f){let _e15=zo;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,zg.zw,zj);zo=mix(_e15,_e19.z,zh);}
let _e22=zo;return _e22-.5019608f;}
fn b_aai(zq:vec4f,zr:vec4f,zs:f32,zt:i32,zu:f32,zv:f32)->f32{var aaf:f32;var aag:f32=0f;var aah:i32=1i;let _e7=b_zp(zq,zs,zt,zu);aaf=.49803922f-_e7;loop{let _e14=aag;if(_e14<1f){}else{break;}
{let _e17=aah;let aad=min(1f,f32(_e17)*zv);let _e25=b_zp(zq-(aad*zr),zs,zt,zu);let aae=(.49803922f-aad)-_e25;if(aae<=0f){let _e29=aaf;let _e30=aag;let _e31=b_vj(_e29,aae,_e30,aad);aag=_e31;break;}
aaf=aae;aag=aad;}
continuing{let _e33=aah;aah=_e33+1i;}
}
let _e35=aag;return _e35;}
fn b_abc(aaj:vec4f,aak:vec4f,aal:f32,aam:i32,aan:f32,aao:f32,aap:f32)->f32{var aba:f32=0f;var abb:i32=1i;let aax=.49803922f-aao;loop{let _e13=abb;if(_e13<=3i){}else{break;}
{let _e16=abb;let _e17=abb;let aay=.075f*f32(_e16*_e17);let _e24=b_zp(aaj+(aay*aak),aal,aam,aan);let _e25=aba;let _e26=b_vt(_e24,aax,aay,aap);aba=max(_e25,_e26);}
continuing{let _e29=abb;abb=_e29+1i;}
}
let _e31=aba;return _e31;}
fn b_adq(abd:vec3f,abe:f32,abf:vec3f,abg:vec3f,abh:vec2f,abi:f32,abj:f32,abk:f32,abl:f32,abm:i32,abn:f32,abo:Bch)->Bdd{var adn:f32=0f;var ado:f32=0f;var adp:bool;let acb=abo.bx;let acc=abo.by;let acd=normalize(abd.yz);let ace=abo.cd;let acf=abo.ce;let acg=abo.cf;let _e21=u.bg;let ach=_e21.xyz-abf;let aci=normalize(ach);let acj=dot(aci,abg);let ack=max(abh.x,abh.y);let acl=length(ach);let _e30=b_tt(abe,abl,abj);let _e36=b_tm(abj);let _e37=b_va(acl,abi,ack,abe,abl,acj,_e36);let acn=(1f-(_e30*(1f-abk)))*_e37;let _e44=b_ep(ack/max(.84f*abl,.0001f));let aco=mix(acn,_e44,_e30);if((abi*max(acn,aco))<=0f){return Bdd(abd,ace,1f);}
let acp=cross(acc,abg);let acq=cross(abg,acb);let acr=dot(acb,acp);let acs=sign(acr)/max(abs(acr),.0000000001f);let act=vec2f(dot(aci,acp),dot(aci,acq))*((acs*abi)/max(acj,.38f));let acu=((acf*act.x)+(acg*act.y))*acn;let _e74=b_ey(acd);let acw=1f-smoothstep(2.8f,4.5f,acl);let _e81=b_hd(abl,abo.cg);let _e91=textureDimensions(bark_atlas_a,0i);let acy=max(abh.x/_e81.x,abh.y/_e81.y)*f32(_e91.x);let acz=log2(max(max(1f,abi/.006f),4f*acl));let ada=log2(max(1f,2f*acl));let adb=max(mix(acz,ada,acw),log2(max(1f,acy)));let adc=mix(8f,12f,smoothstep(.012f,.042f,abi));let add=mix(4f,adc,acw);let ade=1f/add;if(acn>0f){let _e130=b_aai(ace+(.49803922f*acu),acu,_e74,abm,adb,ade);adn=_e130;}else{let _e131=b_zp(ace,_e74,abm,adb);adn=.49803922f-_e131;}
let _e133=adn;let adg=select(0f,_e133-.49803922f,acn>0f);let adh=ace-(adg*acu);let _e143=u.bh;let adi=_e143.xyz;let adj=dot(abg,adi);if(adj>0f){adp=abn>0f;}else{adp=false;}
let _e155=adp;if _e155{let adk=vec2f(dot(adi,acp),dot(adi,acq))*(acs*abi);let adl=(acf*adk.x)+(acg*adk.y);let _e166=adn;let _e167=b_abc(adh,adl,_e74,abm,adb,_e166,adj);ado=_e167;}
let adm=abd-(((abo.bz*act.x)+(abo.ca*act.y))*(adg*acn));let _e178=ado;let _e179=b_wd(abn,aco,adj,_e178);return Bdd(adm,adh,_e179);}
fn b_adv(adr:f32)->f32{let adt=1.1f*adr;if(adt<.1f){return(5f*adt)*adt;}
let adu=max(adt-1f,0f);return(adt-.05f)-((5f*adu)*adu);}
fn b_aea(adw:f32,adx:f32)->f32{return clamp(((1.1f*adw)-adx)/.1f,0f,1f);}
fn b_aee(aeb:f32)->f32{let aed=clamp(aeb,0f,1f);return(((aed*aed)*aed)*(1f-(.5f*aed)))+max(aeb-1f,0f);}
fn b_aeq(aef:f32,aeg:f32,aeh:f32)->f32{let ael=max(aeh,.001f);if(aeg<.001f){return smoothstep(-1f-ael,-1f+ael,aef)*(1f-smoothstep(1f-ael,1f+ael,aef));}
let aem=aef+(.5f*aeg);let aen=aef-(.5f*aeg);let _e32=b_aee(((aem+1f)+ael)/(2f*ael));let _e39=b_aee(((aen+1f)+ael)/(2f*ael));let aeo=_e32-_e39;let _e47=b_aee(((aem-1f)+ael)/(2f*ael));let _e54=b_aee(((aen-1f)+ael)/(2f*ael));let aep=_e47-_e54;return((2f*ael)*(aeo-aep))/aeg;}
fn b_agq(aer:vec2f,aes:f32,aet:f32,aeu:vec2f,aev:vec4f,aew:vec2<i32>)->vec2f{var agm:vec2f=vec2(1f);var agn:i32;var ago:i32;var agp:i32;let afd=.5f*aev.y;let afe=.06f*aev.y;let aff=afd/.8f;let afg=max(1f/max(aev.x,.001f),afe/.3f);let _e24=b_adv(.8f);let afi=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(afe/afg);let afj=vec2(1f-exp(-(afi)));let _e48=b_ep(max(aeu.x/min(.5f*aet,aev.y),aeu.y/afg));if(_e48<=0f){return afj;}
let afl=vec3f((aer*aet)/vec2(aff),aes/afg);let afm=vec3<i32>(floor(afl));let afn=vec2f(-(aer.y),aer.x);let afo=min(i32(ceil(((.5f*aeu.x)/aff)+.8f)),aew.x);let afp=fract(afl.z);let afq=(((.5f*aeu.y)/afg)+.15f)+((1.15f*afe)/afg);let afr=vec2<i32>(max(i32(ceil((afp-afq)-.5f)),-(aew.y)),min(i32(floor((afp+afq)-.5f)),aew.y));if(afr.x>afr.y){return afj*(1f-_e48);}
let afs=aet/aff;agn=-(afo);loop{let _e112=agn;if(_e112<=afo){}else{break;}
{ago=-(afo);loop{let _e116=ago;if(_e116<=afo){}else{break;}
{let _e119=ago;let _e120=agn;let aft=vec2f(afm.xy+vec2<i32>(_e119,_e120));if(abs(length(aft+vec2(.5f))-afs)>1.5f){continue;}
agp=afr.x;loop{let _e134=agp;if(_e134<=afr.y){}else{break;}
{let _e138=agp;let afu=vec3f(aft,f32(afm.z+_e138));let _e153=b_eb((afu.xy+(vec2f(29f,13f)*afu.z))+vec2f(3.1f,47.9f));let _e165=b_eb((afu.xy+(vec2f(17f,37f)*afu.z))+vec2f(71.3f,23.7f));let _e173=b_aea(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let afy=afu+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let afz=(afy-afl)*vec3f(aff,aff,afg);let aga=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let agb=dot(afz.xy,aer)/(afd*aga);let agc=sqrt(max(1f-(agb*agb),0f));if(agc<=0f){continue;}
let agd=(afd*aga)*agc;let age=(afe*aga)*agc;let agf=dot(afz.xy,afn)/agd;let agg=afz.z/age;let agh=aeu.x/agd;let agi=smoothstep(.58f,1f,abs(agf));let agj=1f+(((.21f-agi)*.7f)*(1f-smoothstep(.1f,.7f,agh)));let _e242=b_aeq(agf,agh,.065f);let _e248=b_aeq(agg/agj,aeu.y/(age*agj),.15f);let agk=_e242*_e248;let _e251=b_aeq(agf,agh,.38f);let _e255=b_aeq(agg,aeu.y/age,1f);let agl=_e251*_e255;let _e257=agm;agm=_e257*(vec2(1f)-(vec2f(agk,agl)*_e173));}
continuing{let _e265=agp;agp=_e265+1i;}
}
}
continuing{let _e268=ago;ago=_e268+1i;}
}
}
continuing{let _e271=agn;agn=_e271+1i;}
}
let _e273=agm;return mix(afj,vec2(1f)-_e273,_e48);}
fn b_aha(agr:vec2f,ags:f32,agt:f32,agu:vec2f)->f32{let _e6=u.az;let _e8=b_agq(agr,ags,agt,agu,_e6,b_dw);let agz=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*agz;}
fn b_ahl(ahb:vec2f,ahc:f32,ahd:f32,ahe:vec2f)->f32{var ahj:bool;var ahk:bool;if false{let _e10=u.az.z;ahj=_e10<=0f;}else{ahj=true;}
let _e14=ahj;if!(_e14){let _e21=u.az.y;ahk=_e21<=0f;}else{ahk=true;}
let _e25=ahk;if _e25{return 0f;}
let _e27=b_aha(ahb,ahc,ahd,ahe);return _e27;}
fn b_ahq(ahm:f32,ahn:f32)->f32{let _e5=u.bf.w;let _e6=b_fj(ahm,_e5);let _e10=u.an.x;let _e11=b_fs(_e6,_e10,ahn);let _e12=b_yy();return _e11*(1f+_e12);}
fn b_aij(ahr:vec2f,ahs:f32,aht:f32,ahu:f32,ahv:vec2f,ahw:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_ie(ahr,ahs,aht,_e14);let _e16=b_ahq(aht,ahu);let _e26=textureDimensions(bark_atlas_a,0i);let aig=max(ahv.x/_e14.x,ahv.y/_e14.y)*f32(_e26.x);let aih=log2(max(max(1f,_e16/.006f),aig));let _e36=b_ey(ahr);let _e40=u.bi.x;let _e42=b_zp(_e15,_e36,i32(_e40),aih);return(_e16*_e42)-ahw;}
fn b_akc(aik:vec3f,ail:vec3f,aim:vec3f,ain:vec3f,aio:vec3f,aip:vec3f,aiq:vec3f,air:f32,ais:vec2f,ait:f32,aiu:f32,aiv:vec2f)->vec3f{var ajz:bool;var aka:f32;var akb:u32=0u;let _e14=u.bg;let aji=normalize(_e14.xyz-aiq);let ajj=dot(ain,aji);let ajk=aji-(ain*ajj);let ajl=length(ajk);if!(ajl<.0001f){ajz=ajj<=0f;}else{ajz=true;}
let _e30=ajz;if _e30{return aik;}
let ajm=cross(aip,ain);let ajn=cross(ain,aio);let ajo=dot(aio,ajm);let ajp=sign(ajo)/max(abs(ajo),.0000000001f);let ajq=ajk/vec3(ajl);let ajr=vec2f(dot(ajq,ajm),dot(ajq,ajn))*ajp;let ajs=max((ais.x+ais.y)-air,0f);let _e54=u.ao.z;aka=((_e54*ajs)*ajl)/max(ajj,.3f);loop{let _e63=akb;if(_e63<2u){}else{break;}
{let _e66=aka;let ajt=ajr*_e66;let aju=(aik-(ajt.x*ail))-(ajt.y*aim);let ajv=normalize(aju.yz);let _e78=b_ahl(ajv,aju.x,ait,aiv);let _e79=b_aij(ajv,aju.x,ait,aiu,aiv,_e78);let ajx=max((ais.x+ais.y)-_e79,0f);let _e86=aka;let _e90=u.ao.z;aka=mix(_e86,((_e90*ajx)*ajl)/max(ajj,.3f),.5f);}
continuing{let _e98=akb;akb=_e98+1u;}
}
let _e101=aka;let ajy=ajr*_e101;return(aik-(ajy.x*ail))-(ajy.y*aim);}
fn b_akk(akd:f32,ake:f32,akf:f32)->f32{let akj=mix(.15f,1f,smoothstep(1f,2.5f,akd/max(ake,.0001f)));return(akf*akj)*(.32f+(.24f*smoothstep(.01f,.05f,akd)));}
fn b_aky(akl:vec2f,akm:vec2f,akn:vec2f,ako:i32,akp:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let akv=f32(_e7.x);let akw=log2(akv)+(.25f*log2(max(dot(akm,akm)*dot(akn,akn),.000000000000000000000001f)));let _e21=b_tw(0f);let _e22=b_ud(_e21,akp,akv);let akx=max(_e22,akw);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,akl,akx);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_alu(akz:vec2f,ala:vec2f)->vec4f{var alt:vec4f;let ald=vec2f(830f,510f);let _e7=b_jt(akz*ald,ala*ald);let alf=_e7.x-.5f;let alg=vec2f(1460f,215f);let alh=ala*alg;let _e21=b_jt((akz*alg)+(vec2f(.58f,.09f)*alf),alh);let _e25=b_ep(max(alh.x,alh.y));let alk=_e25*(_e21.x-.5f);let _e37=b_ep(max(ala.x*ald.x,ala.y*ald.y));let alm=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);alt=vec4f((.78f*alk)+((.72f*alf)*_e37),alm,0f);let aln=vec2f(1930f,2990f);let alo=ala*aln;let _e67=b_ep(max(alo.x,alo.y));if(_e67>0f){let alq=vec2f(.72f*alf,.85f*alk);let _e81=b_jt(((akz*aln)+alq)+vec2f(37.1f,16.3f),alo);let als=smoothstep(.68f,.95f,_e81.x);let _e86=alt;alt=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*als));}
let _e102=alt;return _e102;}
fn b_amr(alv:vec2f,alw:f32,alx:f32,aly:vec2f,alz:f32)->vec4f{var amq:vec4f=vec4(0f);let amf=alv*alx;let _e17=b_ev(vec2f(dot(amf,vec2f(319f,248f)),alw*81f),aly*vec2f(405f,81f));let amg=_e17-.5f;if(alz<1f){let _e27=b_alu(vec2f(amf.x,alw),aly);amq=_e27*vec4f(1f,-(alv.y),1f,1f);}
if(alz>0f){let _e43=b_alu(vec2f(amf.y,alw)+vec2f(.031f,.113f),aly);let _e44=amq;amq=mix(_e44,_e43*vec4f(1f,alv.x,1f,1f),alz);}
let ami=alw*37f;let _e57=b_eb(vec2f(floor(ami),17f));let amk=dot(alv,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let aml=(fract(ami)-(.23f+(.54f*_e57)))+(.032f*amk);let _e78=amq.x;let amm=(aml*38f)+(.46f*_e78);let _e88=b_ep(aly.y*1600f);let _e91=amq.x;let amn=(smoothstep(-.32f,.84f,amk)*_e88)*smoothstep(-.5f,.1f,amg+_e91);let amo=1f-smoothstep(0f,1f,abs(amm));let amp=1f-smoothstep(0f,1f,abs(amm-.85f));let _e111=amq;return _e111+vec4f((.56f*amg)+(amn*((.39f*amp)-(.57f*amo))),0f,(amn*.18f)*(amo-amp),0f);}
fn b_aqb(ams:vec3f,amt:Bdd,amu:f32,amv:Bch,amw:vec3f,amx:f32,amy:f32,amz:i32,ana:vec2f,anb:vec3f,anc:f32,and:f32,ane:f32,anf:f32,ang:f32)->Bcm{var aps:vec4f=vec4(0f);var apt:vec4f=vec4(0f);var apu:vec4f=vec4(0f);var apv:vec2f;var apw:vec2f=vec2(0f);var apx:vec3f;var apy:vec3f=vec3(0f);var apz:vec3f=vec3(0f);var aqa:vec2f;let anw=normalize(ams.yz);let anx=amt.db;let _e18=b_ey(anw);let anz=vec2f(-(anw.y),anw.x);let aoa=vec2f(dot(amv.cb,anz),dot(amv.cc,anz));let aob=vec2f(amv.bz.x,amv.ca.x);let aoc=((amv.bx*aob.y)-(amv.by*aob.x))*sign((aoa.x*aob.y)-(aoa.y*aob.x));let aod=amv.ce;let aoe=amv.cf;let aof=(amv.bx*aob.x)+(amv.by*aob.y);let aog=max(length(amv.bx),length(amv.by));let aoh=smoothstep(.0005f,.002f,aog);let aoi=1f-(.82f*aoh);let aoj=max(length(amv.cb),length(amv.cc));let aok=1f-smoothstep(.24f,.85f,aoj);let _e81=textureDimensions(bark_atlas_b);let aol=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(aok<=0f){let aom=textureLoad(bark_atlas_b,vec2(0i),aol);return Bcm(amw,0f,1f,vec4f(aom.xy,0f,0f));}
if(_e18<1f){let _e121=textureSampleGrad(bark_atlas_a,bark_repeat,anx.xy,aod.xy,aoe.xy);aps=_e121;let _e127=textureSampleGrad(bark_atlas_b,bark_repeat,anx.xy,aod.xy,aoe.xy);apu=_e127;}
if(_e18>0f){let _e135=textureSampleGrad(bark_atlas_a,bark_repeat,anx.zw,aod.zw,aoe.zw);apt=_e135;let _e136=apu;let _e142=textureSampleGrad(bark_atlas_b,bark_repeat,anx.zw,aod.zw,aoe.zw);apu=mix(_e136,_e142,_e18);}
if(aok<1f){let _e149=textureLoad(bark_atlas_b,vec2(0i),aol);let _e150=apu;apu=mix(_e149,_e150,aok);}
let _e153=aps;let _e154=apt;let aoo=mix(_e153,_e154,_e18);let _e156=b_ys(amu);let aoq=mix((.45f*aok)*(1f-aoh),1f,_e156);let _e165=b_fj(amu,ang);let _e166=b_fe(_e165,anf);let aor=(aok*_e156)*_e166;let aos=aoo.z-.5019608f;let _e173=aps.x;let _e178=apt.x;let aot=vec2f(mix(-(anw.y)*(_e173-.5019608f),anw.x*(_e178-.5019608f),_e18),aoo.y-.5019608f)*2.007874f;let aou=aoc-(amw*dot(amw,aoc));let aov=aou*inverseSqrt(max(dot(aou,aou),.000000000000000000000001f));let aow=cross(amw,aov);let aox=aow*sign(dot(aow,aof));let aoy=sqrt(max(.02f,1f-dot(aot,aot)));let aoz=smoothstep(0f,.002f,amx);let _e209=b_hd(amx,amv.cg);let _e212=u.bg;let apb=abs(dot(amw,normalize(_e212.xyz-anb)));let apc=mix(.18f,1f,smoothstep(.1f,.58f,apb));let apd=mix(.32f,1f,smoothstep(.1f,.54f,apb));let _e230=b_akk(amu,anf,aoq);let ape=max(aor,aok*_e230)*mix(.32f,amy,aoz);apv=aot*(ape*apc);if(and>0f){let _e242=b_ui(ane,amx);let apf=(and*aok)*max(_e242-ape,0f);if(_e18<1f){let _e255=b_aky(anx.xy,aod.xy,aoe.xy,amz,_e209);apw=_e255*vec2f(-(anw.y),1f);}
if(_e18>0f){let _e263=apw;let _e267=b_aky(anx.zw,aod.zw,aoe.zw,amz,_e209);apw=mix(_e263,_e267*vec2f(anw.x,1f),_e18);}
let _e273=apv;let _e274=apw;apv=_e273+(_e274*apf);}
let _e279=apv.x;let _e283=apv.y;apx=normalize(((amw*aoy)+(aov*_e279))+(aox*_e283));let apg=abs(aod)+abs(aoe);let aph=max(1.15f*ana.x,.00001f);let _e305=b_ep(aog/aph);let api=(((ana.y*aok)*aoq)*smoothstep(0f,.001f,ana.x))*_e305;if(api>0f){if(_e18<1f){let _e316=b_kq(anx.xy,aph,apg.xy,_e209);apy=_e316*vec3f(1f,-(anw.y),1f);}
if(_e18>0f){let _e327=b_kq(anx.zw,aph,apg.zw,_e209);let apj=_e327*vec3f(1f,anw.x,1f);let _e333=apy;apy=mix(_e333,apj,_e18);}
let _e335=apy;apy=_e335*api;let _e338=apu.z;let _e340=apy.x;apu.z=_e338+(.28f*_e340);let _e344=apx;let _e346=apy.y;let _e349=apy.z;apx=normalize(_e344-(.3f*((aov*_e346)+(aox*_e349))));}
let _e358=u.bg;let apk=length(_e358.xyz-anb);let apl=((((1f-smoothstep(1.4f,2.35f,apk))*(1f-smoothstep(.0007f,.0016f,aog)))*smoothstep(.18f,.55f,apb))*aok)*aoq;if(apl>0f){if(_e18<1f){let _e388=b_lw(anx.xy,apg.xy,aog,aoz,anc,_e209);apz=_e388*vec3f(1f,-(anw.y),1f);}
if(_e18>0f){let _e399=b_lw(anx.zw,apg.zw,aog,aoz,anc,_e209);let apm=_e399*vec3f(1f,anw.x,1f);let _e405=apz;apz=mix(_e405,apm,_e18);}
let apn=smoothstep(.004f,.02f,amx);let apo=((apl*mix(.24f,.56f,aor))*mix(.32f,1f,apn))*(1f-(.44f*anc));let _e424=apu.z;let _e428=apz.x;apu.z=_e424+((.42f*apo)*_e428);let _e432=apu.w;let _e438=apz.x;apu.w=_e432+((mix(.26f,.64f,apn)*apo)*_e438);let _e441=apx;let _e445=apz.y;let _e448=apz.z;apx=normalize(_e441-((.86f*apo)*((aov*_e445)+(aox*_e448))));}
let _e456=apu;aqa=(2f*aoq)*(_e456.zw-vec2(.5019608f));let _e467=b_ep(aog*880f);let app=((1f-_e156)*aok)*_e467;if(app>0f){let apq=vec2f(amu*(length(amv.cb)+length(amv.cc)),abs(aob.x)+abs(aob.y));let _e484=b_amr(anw,ams.x,amu,apq,_e18);let _e485=apx;apx=normalize(_e485-((app*apc)*((aov*_e484.y)+(aox*_e484.z))));let _e496=aqa.x;aqa.x=_e496+(app*(_e484.x+_e484.w));}
let _e502=apx;let _e510=apu;let _e513=aqa.x;let _e515=aqa.y;return Bcm(_e502,((aos*ape)*aoz)*apd,mix(1f,aoo.w,ape*apd),vec4f(_e510.xy,_e513,_e515*aoi));}
fn b_are(aqc:vec3f,aqd:f32,aqe:Bcm,aqf:Bch,aqg:vec2f,aqh:vec3f,aqi:f32,aqj:f32,aqk:vec4f,aql:f32)->Bcz{var arc:vec2f=vec2(0f);var ard:bool;let aqw=normalize(aqc.yz);if(aqk.z>0f){ard=aqk.y>0f;}else{ard=false;}
let _e24=ard;if _e24{let _e28=b_agq(aqw,aqc.x,aqd,aqg,aqk,b_dx);arc=aqk.z*_e28;}
let aqx=1f-smoothstep(.24f,.85f,max(length(aqf.cb),length(aqf.cc)));let aqy=mix(1f,.89f,aqj*aqx)-(.12f*aqe.cl.z);let aqz=vec3f(1.16f,1f,.76f)*aqe.cl.z;let _e65=arc.x;let ara=(aqh*max(vec3(.16f),vec3(1f)+aqz))*(1f+(aqk.w*_e65));let _e74=arc.y;let arb=(-.03f*aqk.y)*_e74;let _e87=b_ey(aqw);return Bcz(aqe,ara,clamp(aqi*aqy,.04f,1f),0f,aqe.ck*(1f-(.12f*aql)),arb,1f,0f,aqf.cd,_e87,abs(aqf.ce)+abs(aqf.cf),0f);}
fn b_arm(arf:f32,arg:f32,arh:f32)->f32{let arl=smoothstep(0f,.1f,arg)*(1f-smoothstep(0f,.05f,arh));return arf*(1f-arl);}
fn b_arw(arn:f32,aro:f32,arp:f32)->f32{let art=max(arp,0f);let aru=((.5208f*exp(-1.744f*art))+((arn*.2839f)*exp(-2.376f*art)))+((aro*.3891f)*exp(-1.619f*art));let arv=((.754f*exp(-1.62f*art))+((arn*.5795f)*exp(-2.34f*art)))+((aro*.3038f)*exp(-1.44f*art));let _e46=u.bd.x;return mix(aru,arv,_e46);}
fn b_asb(arx:f32,ary:f32)->f32{return select(arx,arx+(.5f*ary),b_dv);}
fn b_asg(asc:f32,asd:f32)->f32{return asc*asd;}
fn b_asj(ash:f32)->f32{let _e8=b_eb(vec2f(ash*53f,(ash*131f)+11f));return _e8;}
fn b_asv(ask:f32,asl:f32,asm_:f32,asn:f32)->f32{let ass=asl-ask;let ast=sqrt(max((asn*asn)-((.6f*ass)*ass),0f))/ass;if(ast<.001f){return smoothstep(ask,asl,asm_);}
let asu=(asm_-ask)/ass;let _e22=b_aee(asu+(.5f*ast));let _e26=b_aee(asu-(.5f*ast));return(_e22-_e26)/ast;}
fn b_atn(asw:f32,asx:f32,asy:f32,asz:f32,ata:vec3f,atb:f32,atc:f32)->f32{let _e8=b_asv(asy,asy+asz,asw,asx);let atl=clamp((asw-asy)/(asy+(2f*asz)),0f,1f);let _e21=b_asv(asy+asz,asy+(2.2f*asz),asw,asx);let atm=_e8*(1f-_e21);return(((_e8*atb)+((ata.x*atl)*_e8))+((ata.y*atm)*atb))+(((ata.z*1f)*atm)*smoothstep(0f,.25f,atc));}
fn b_avj(ato:vec2f,atp:f32,atq:f32,atr:f32,ats:vec2f,att:vec2f,atu:vec4f,atv:vec3f)->Bdj{var avh:f32;var avi:f32;let aue=atv.x;let auf=atu.z;let aug=atu.w;let auh=select(0f,atv.z,b_dv);let _e15=b_asb(aug,auh);let _e17=b_arw(auf,_e15,atv.y);let _e19=b_asg(atu.x,atr);let auk=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return auk;}
let aul=_e19*(1f+max(atu.y,0f));let aum=1f+(3f*auh);let aun=_e19*aum;let auo=max(ats.x,ats.y)/_e19;let aup=1f+max(atu.y,0f);let auq=vec3f((ato*atq)/vec2(aun),atp/aul);let _e71=b_ev(vec2f(dot(auq.xy,vec2f(.9f,-.7f)),auq.z*1.3f),vec2f((ats.x*1.14f)/aun,(ats.y*1.3f)/aul));let _e90=b_ev(vec2f(dot(auq.xy,vec2f(-.6f,1.1f)),auq.z*1.1f),vec2f((ats.x*1.3f)/aun,(ats.y*1.1f)/aul));let aur=vec2f(_e71,_e90);let aus=(auq+vec3f(.9f*(att-vec2(.5f)),.45f*((att.x+att.y)-1f)))+(.55f*vec3f(aur.x-.5f,aur.y-.5f,.5f*(aur.x-aur.y)));let aut=vec3f(aum,aum,aup);let _e123=b_xk(aus,aut,false);let _e125=b_asj(_e123.ah);let auw=(2f*_e125)-1f;let aux=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let auy=1f+(aue*((.4f*auw)+(.75f*aux)));let auz=.2f*max(atv.y,0f);let ava=vec3f(auf,aug,auh);avh=_e123.ag;let _e158=avh;let _e163=b_atn(_e158,auo,auz+.012f,.14f,ava,auy,_e123.ai);avi=_e163;let _e168=u.bd.x;if(_e168>0f){let avb=vec2f(ats.x/aun,ats.y/_e19)*8f;let _e188=b_ev(vec2f(dot(auq.xy,vec2f(.8f,-.6f)),auq.z*aup)*8f,avb);let _e203=b_ev((vec2f(dot(auq.xy,vec2f(-.6f,.8f)),auq.z*aup)*8f)+vec2f(17.3f,29.1f),avb);let _e204=avh;let ave=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_atn(ave,auo,auz+.006f,.06f,ava,auy,_e123.ai);let _e216=avi;let _e220=u.bd.x;avi=mix(_e216,_e215,_e220);let _e222=avh;let _e226=u.bd.x;avh=mix(_e222,ave,_e226);}
let _e228=avh;let avg=clamp(_e228/max(auo,.00001f),0f,1f);let _e235=avi;let _e245=avh;return Bdj(_e235,mix(.5f,_e125,avg),_e125,select(vec3(.5f),aus+(_e123.aj/aut),b_dv),clamp(.5f+(_e245/max(auo,.15f)),.5f,1f));}
fn b_avp(avk:vec3f)->f32{let avm=floor(avk);let _e9=b_eb(avm.xy+(vec2f(37f,17f)*avm.z));let _e21=b_eb((avm.xy+(vec2f(11f,29f)*avm.z))+vec2f(53.1f,91.7f));let _e28=b_asj(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_aws(avq:vec2f,avr:f32,avs:f32,avt:f32,avu:vec2f,avv:vec4f,avw:vec3f)->vec3f{var awp:bool;var awq:bool;var awr:bool;if!(avv.x<=0f){awp=avt<=0f;}else{awp=true;}
let _e16=awp;if!(_e16){awq=avs<=avt;}else{awq=true;}
let _e22=awq;if _e22{return vec3f(.5f,0f,0f);}
let awe=.3f+(.7f*smoothstep(2.5f,20f,avs/avt));let _e41=b_ep(max(avu.x,avu.y)/(avv.x*awe));let awg=smoothstep(1f,2.5f,avs/avt)*smoothstep(0f,.002f,min(avv.x,avt));let awh=avw.z*awg;if(_e41<=0f){let _e56=b_adv(awh);return vec3f(.5f,_e56,0f);}
let awi=(avq*avs)/vec2(avt);let _e65=b_avj(awi,avr,avt,awe,avu,vec2(.5f),avv,avw);let _e69=b_asb(avv.w,avw.z);let _e71=b_arw(avv.z,_e69,avw.y);let awl=mix(.5f,_e65.df,awg*_e41);let awm=(_e65.de-_e71)*_e41;if false{awr=avw.z<=0f;}else{awr=true;}
let _e86=awr;if _e86{return vec3f(awl,0f,awm);}
let _e90=b_avp(_e65.dh);let _e91=b_aea(awh,_e90);let _e93=b_aea(awh,_e65.dg);let awo=mix(_e91,_e93,_e65.di);let _e96=b_adv(awh);return vec3f(awl,mix(_e96,awo,_e41),awm);}
fn b_awz(awt:vec3f,awu:vec3f)->vec3f{let _e4=u.ba;let awx=mix(awt,_e4.xyz,awu.z);let _e11=u.az.w;let awy=awx*(1f+(_e11*awu.y));let _e19=u.ay;return mix(awy,_e19.xyz,awu.x);}
fn b_aye(axa:f32,axb:f32,axc:vec3f,axd:f32,axe:f32,axf:f32,axg:f32,axh:f32,axi:f32,axj:f32,axk:vec2f,axl:f32,axm:vec2f,axn:f32)->Baf{var ayd:Baf;let _e16=u.bh;let ayc=dot(axc,_e16.xyz);let _e20=b_qv(axa,axb,axc.y,ayc,axd,axe,axf,axg,axh,axi,axj,axk,axl,axm);ayd=_e20;let _e24=ayd.ac;let _e25=b_ra(_e24,axn);ayd.ac=_e25;let _e26=ayd;return _e26;}
fn b_ayt(ayf:Bcm,ayg:f32,ayh:f32,ayi:f32,ayj:f32,ayk:f32,ayl:f32)->f32{let _e12=b_ta(ayf.cj,ayf.cl.x,ayf.cl.z,ayg,ayh,ayi,ayj,ayk,ayl);return _e12;}
fn b_azb(ayu:Bcz,ayv:Bcz,ayw:f32)->Bcz{let aza=Bcm(normalize(mix(ayu.cn.ci,ayv.cn.ci,ayw)),mix(ayu.cn.cj,ayv.cn.cj,ayw),mix(ayu.cn.ck,ayv.cn.ck,ayw),mix(ayu.cn.cl,ayv.cn.cl,ayw));return Bcz(aza,mix(ayu.co,ayv.co,ayw),mix(ayu.cp,ayv.cp,ayw),mix(ayu.cq,ayv.cq,ayw),mix(ayu.cr,ayv.cr,ayw),mix(ayu.cs,ayv.cs,ayw),mix(ayu.ct,ayv.ct,ayw),mix(ayu.cu,ayv.cu,ayw),mix(ayu.cv,ayv.cv,ayw),mix(ayu.cw,ayv.cw,ayw),mix(ayu.cx,ayv.cx,ayw),mix(ayu.cy,ayv.cy,ayw));}
fn b_bcm(azc:Bbw,azd:Bch,aze:vec2f,azf:f32)->Bcz{var bbu:f32=1f;var bbv:bool;var bbw:Bdd;var bbx:vec3f;var bby:bool;var bbz:bool;var bca:bool;var bcb:Bcm;var bcc:Bcz;var bcd:f32=0f;var bce:vec2f=vec2(0f);var bcf:bool;var bcg:bool;var bch:vec3f;var bci:f32;var bcj:f32;var bck:f32;var bcl:f32;let azk=normalize(azc.br);let azl=azc.bu.x;let azm=normalize(azc.bt.yz);let azn=azm*azl;let azo=azd.bx;let azp=azd.by;let azq=azd.bz;let azr=azd.ca;let _e19=u.ap.x;let azs=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bbv=_e35>0f;}else{bbv=false;}
let _e39=bbv;if _e39{let _e51=b_ev(vec2f(dot(azn,vec2f(.8f,.6f)),azc.bt.x)/vec2(azs),aze/vec2(azs));let _e52=bbu;let _e56=u.ap.y;bbu=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_yl(azl,max(azc.bu.y,0f));let _e68=b_yp(_e67);let _e71=u.am;let _e75=u.av;let azw=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(azl,_e81);let _e85=u.au;let azy=mix(azw,_e85.xyz,_e82);let _e88=b_ys(azl);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e97=u.bf.w;let _e98=b_fj(azl,_e97);let _e102=u.an.x;let bab=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_yx(azl,_e68);let _e110=b_zf(azl,_e68,_e109);let bad=_e88*_e110;let bae=max(azc.bs.y,0f);let baf=azf*smoothstep(1.8f,3.5f,bae/max(azl,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bag=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let bah=saturate(bag+_e146);let _e151=b_xr();let _e158=u.an.x;let _e162=u.bi.x;let _e167=u.ao.y;let _e168=b_adq(azc.bt,azl,azc.bs,azk,aze,bad,_e68*_e151,azc.bv.z,_e158,i32(_e162),_e167,azd);bbw=_e168;let _e171=bbw.da;bbx=mix(_e171,azc.bt,bah*.9f);let _e179=u.bg;let bai=distance(_e179.xyz,azc.bs);if b_dv{bby=_e88>0f;}else{bby=false;}
let _e189=bby;if _e189{bbz=bag>0f;}else{bbz=false;}
let _e195=bbz;if _e195{let _e201=u.ao.z;bca=_e201>0f;}else{bca=false;}
let _e205=bca;if _e205{let _e208=u.bg;let baj=dot(azk,normalize(_e208.xyz-azc.bs));let bak=max(aze.x,aze.y);let _e220=u.az.y;let _e227=u.ao.z;let bal=((.03f*_e220)*bag)*_e227;let _e237=b_ep(bak/max(bal,.00000001f));let bam=(((1f-smoothstep(3f,8f,bai))*_e237)*smoothstep(.24f,.65f,baj))*bab;if(bam>0f){let _e246=bbx;let ban=normalize(_e246.yz);let _e250=bbx.x;let _e251=b_ahl(ban,_e250,azl,aze);if(_e251>0f){let _e255=bbx.x;let _e257=b_aij(ban,_e255,azl,_e68,aze,0f);let _e258=bbx;let _e263=b_akc(_e258,azq,azr,azk,azo,azp,azc.bs,_e257-_e251,vec2f(_e257,0f),azl,_e68,aze);let _e264=bbx;bbx=mix(_e264,_e263,bam);}
}
}
let _e267=bbw;let _e271=u.an.x;let _e278=u.bi.x;let _e282=u.be;let _e290=u.an.x;let _e294=u.bf.w;let _e295=b_aqb(azc.bt,_e267,azl,azd,azk,_e88*_e271,mix(.32f,_e93,_e88),i32(_e278),_e282.xy,azc.bs,mix(1f,bah,_e88),_e109,bad,_e290,_e294);bcb=_e295;if(_e88<1f){let _e301=bcb;let _e302=bbu;let _e307=u.am.w;let _e310=u.az;let _e311=b_are(azc.bt,azl,_e301,azd,aze,azy*_e302,_e307,_e82,_e310,azf);bcc=_e311;if(_e88<=0f){let _e314=bcc;return _e314;}
}
let _e315=bbx;let bar=normalize(_e315.yz);let _e321=u.az.y;let bas=((.05f*_e321)*bag)*smoothstep(.55f,1.2f,bai);let bat=max(aze,vec2(bas));let _e336=u.bc.x;let _e340=u.bc.y;let _e344=u.ba.w;let _e345=bcd;let _e346=b_arm(_e340,_e344,_e345);let _e349=u.bc;let bau=vec4f(_e336,_e346,_e349.zw);let _e353=bbx.x;let _e357=u.an.x;let _e360=u.ao;let _e365=u.ba.w;let _e367=b_aws(bar,_e353,azl,_e357,bat,bau,vec3f(_e360.xw,_e365));if b_dv{let _e377=u.az.z;bcf=_e377>0f;}else{bcf=false;}
let _e381=bcf;if _e381{let _e387=u.az.y;bcg=_e387>0f;}else{bcg=false;}
let _e391=bcg;if _e391{let _e395=u.az.z;let _e397=bbx.x;let _e400=u.az;let _e402=b_agq(bar,_e397,azl,bat,_e400,b_dx);bce=_e395*_e402;}
let _e406=bcb.cl.y;let _e410=u.ay.w;let baw=_e406*_e410;let _e413=bce.x;let _e416=b_awz(azy,vec3f(baw,_e413,_e367.y));bch=_e416;let _e419=bcb.cj;let bax=max(_e419,0f);let _e423=bcb.cj;let bay=max(-(_e423),0f);let _e427=bch;let baz=dot(_e427,vec3f(.2126f,.7152f,.0722f));let _e434=bch;let _e438=u.as_;let bba=(vec3(baz)-_e434)+_e438.xyz;let _e443=u.bh;let bbb=smoothstep(-.45f,.65f,-(dot(azk,_e443.xyz)));let _e452=u.bh;let bbc=saturate(.5f-(.5f*dot(azk,_e452.xyz)));let bbd=bbc*mix(.55f,1f,1f-smoothstep(0f,2.5f,bae));let _e469=bch;let _e472=u.aq;let _e477=u.aq.w;let _e483=u.ar;let _e488=u.ar.w;let _e493=u.as_.w;let _e500=u.at;let _e505=u.at.w;let bbe=((_e469+((_e472.xyz*_e477)*bay))+(((_e483.xyz*_e488)+(bba*_e493))*bax))+((_e500.xyz*_e505)*bbd);let _e512=u.ao.x;bci=_e512*((2f*_e367.x)-1f);let _e521=bcb.cj;let bbf=smoothstep(-.18f,.14f,_e521);let bbg=smoothstep(.015f,.003f,max(aze.x,aze.y));bcj=_e367.z;let _e535=bcj;let _e540=bci;let bbh=vec3(1f+((.1f*bab)*_e535))+(((_e540*mix(.28f,.62f,bbf))*mix(1f,.45f,bbg))*vec3f(.32f,.27f,.19f));let bbi=1f-smoothstep(0f,.22f+azl,bae);let _e561=bbu;let _e563=bcb.ck;let _e567=u.am.w;let _e575=u.bf.x;let _e576=b_aye(bae,azl,azk,_e561,bay,_e563,baf,_e567,baw,azc.bv.x,azn,azc.bt.x,aze,_e575);let bbk=_e576.ad;let _e580=bcb.cl.z;let _e586=u.ap.y;let _e592=u.ap.x;let _e599=bcb.cl.w;let bbl=(1f+_e580)+(((.6f*_e586)*smoothstep(0f,.02f,_e592))*_e599);let _e603=bbu;let bbm=saturate((((bbe*bbh)*_e603)*bbl)*_e576.aa)*(1f-(.28f*bbk));let bbn=mix(bbm,_e576.ab,_e576.ac);if(_e576.ac>.001f){let bbo=normalize(azk+vec3f(0f,.48f,0f));let _e628=bcb.ci;bcb.ci=normalize(mix(_e628,bbo,.52f*_e576.ac));}
let bbp=max(bbi,baf);let _e636=bcb.ck;let _e640=u.ap.z;bck=_e636*(1f-(_e640*bbp));let _e649=u.bc.x;let _e655=u.ba.w;let _e657=bcj;let bbq=((.018f*_e649)*_e655)*_e657;let _e662=u.az.y;let _e666=bce.y;let bbr=bab*(((-.03f*_e662)*_e666)+bbq);let _e670=bcb;let _e674=u.am.w;let _e678=u.an.z;let _e679=b_ayt(_e670,_e674,_e678,_e68,_e67,baw,bbk);bcl=_e679;let _e681=bcl;bcl=mix(_e681,.95f,.85f*_e576.ac);let _e690=u.bf.w;let _e691=b_fj(azl,_e690);let _e695=u.an.x;let _e696=b_fe(_e691,_e695);let _e700=u.an.x;let bbs=(_e696*smoothstep(.015f,.032f,_e700))*(1f-smoothstep(.08f,.35f,bah));let _e711=bcb;let _e712=bcl;let _e713=bck;let _e715=bbw.dc;let _e717=bbw.db;let _e718=b_ey(azm);let bbt=Bcz(_e711,bbn,_e712,baw,_e713,bbr,_e715,bbs,_e717,_e718,abs(azd.ce)+abs(azd.cf),_e576.ac);if(_e88<1f){let _e728=bcc;let _e729=b_azb(_e728,bbt,_e88);return _e729;}
return bbt;}
fn b_bcu(bcn:f32,bco:vec3f,bcp:vec3f)->vec2f{let bct=.22f*max(length(bco),length(bcp));let _e8=dpdx(bcn);let _e9=dpdy(bcn);return clamp(vec2f(_e8,_e9),vec2(-(bct)),vec2(bct));}
fn b_bdn(bcv:vec3f,bcw:vec3f,bcx:vec3f,bcy:vec3f,bcz:f32,bda:f32)->vec3f{let bdh=cross(bcy,bcv);let bdi=cross(bcv,bcx);let bdj=dot(bcx,bdh);let _e11=u.bg;let bdk=abs(dot(bcv,normalize(_e11.xyz-bcw)));let bdl=(bcz*bdh)+(bda*bdi);let bdm=normalize(bcv-((bdl*sign(bdj))/vec3(max(abs(bdj),.0000000001f))));return normalize(mix(bcv,bdm,smoothstep(0f,.6f,bdk)));}
fn b_bgy(bdo:vec3f,bdp:vec3f,bdq:vec3f,bdr:Bcm,bds:f32,bdt:f32,bdu:f32,bdv:f32,bdw:f32,bdx:vec4f,bdy:f32,bdz:vec4f,bea:vec4f,beb:f32,bec:f32,bed:vec2f,bee:vec2f,bef:f32)->Bdq{var bgp:vec3f;var bgq:vec3f;var bgr:f32;var bgs:f32=1f;var bgt:f32;var bgu:f32=0f;var bgv:f32;var bgw:vec3f;var bgx:bool;let _e20=u.bh;let bey=_e20.xyz;let _e24=u.bg;let bez=_e24.xyz-bdp;let bfa=length(bez);let bfb=normalize(bez);let bfc=1f-smoothstep(24f,36f,bfa);bgp=bdo;bgq=bdq;bgr=bds;bgt=bdt;bgv=bdv;if(bfc>0f){bgu=saturate(-2.4f*bdr.cj)*bfc;let bfd=dot(bdq,vec3f(.3f,.6f,.1f));let _e55=bgq;let _e60=bgr;let _e61=b_sf(_e55,bdr.cj,bdr.ck,bdr.cl.w,bdw,bfc,_e60,bea,beb);bgq=_e61.xyz;bgr=_e61.w;let _e70=bgp;let bff=(((((bdw*(1f-smoothstep(5.5f,8.5f,bfa)))*smoothstep(.24f,.56f,abs(dot(_e70,bfb))))*smoothstep(.008f,.095f,bdr.cj))*smoothstep(.55f,.88f,bdr.ck))*(1f-(.85f*bec)))*bfc;if(bff>.005f){let _e97=b_oq(bdx,bdy,bdz,bdr.cl.w,bed,bee,bef);let bfh=_e97.x*bff;if(bfh>.001f){let bfi=vec3f(.26f,.29f,.23f)*clamp((bfd*2f)+.42f,.48f,1.25f);let _e114=bgq;bgq=mix(_e114,bfi,.6f*bfh);let _e118=bgv;bgv=max(_e118,bfh);let _e129=bgp.y;let bfj=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bgp;let bfk=normalize(cross(bfj,_e134));let _e137=bgp;let bfl=cross(_e137,bfk);let bfm=(.22f*bff)*(1f-smoothstep(2f,5f,bfa));let _e147=bgp;bgp=normalize(_e147-(bfm*((bfk*_e97.y)+(bfl*_e97.z))));}
}
let bfn=clamp(bea.w*smoothstep(.01f,.25f,-(bdr.cj)),0f,1f);let _e166=bgu;let bfo=(_e166*smoothstep(.58f,.84f,bds))*(1f-(.75f*bfn));let _e176=bgu;let bfp=_e176*(1f-smoothstep(.58f,.8f,bds));let _e183=bgr;let _e184=bgv;bgr=saturate(_e183+(bfc*(((.14f*_e184)-(.1f*bdr.cl.z))-(.08f*bdr.cl.w))));let _e200=bgr;let _e201=bgv;bgr=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bgr;bgr=mix(_e207,.95f,saturate(.85f*bec));let _e213=bgr;bgr=mix(_e213,.94f,bfo);let _e216=bgr;bgr=mix(_e216,.55f,.65f*bfp);let _e221=bgt;bgt=max(_e221,.03f*bfp);let _e225=bgt;let _e230=bgv;bgt=_e225*(((1f-(.86f*bfo))*(1f-(.82f*_e230)))*(1f-(.88f*bec)));let _e242=bgp;let _e243=bgr;let _e244=b_ml(_e242,bfb,bey,_e243);bgs=mix(1f,_e244,bfc);}
let _e247=bgq;let _e248=bgs;bgw=_e247*_e248;let _e251=bgp;let bfq=dot(_e251,bey);let _e253=bgp;let bfr=dot(_e253,bfb);let bfs=1f-saturate(bfr);let _e258=bgr;let _e264=bgu;let bft=((smoothstep(.62f,.94f,_e258)*bdr.ck)*(1f-(.85f*_e264)))*bfc;let bfu=(bec*.92f)*bfc;let bfv=max(bft,bfu);let _e275=bgq;let bfw=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bfx=vec3f(.18f,.24f,.06f);let bfy=mix(bfw,bfx,saturate(bec*1.15f));let bfz=mix(.11f,.24f,bec);let bga=bfy*((pow(bfs,mix(4.2f,3f,bec))*bfv)*bfz);if(min(bfq,bfr)>0f){bgx=bdu>0f;}else{bgx=false;}
let _e313=bgx;if _e313{let bgb=normalize(bey+bfb);let _e316=bgp;let bgc=saturate(dot(_e316,bgb));let _e319=bgt;if(_e319>0f){let bgd=1f-saturate(dot(bgb,bfb));let bge=((((bgd*bgd)*bgd)*bgd)*bgd)*smoothstep(0f,.02f,bdt);let _e334=bgt;let bgf=mix(_e334,1f,bge)*(1f-((bfc*saturate(-3f*bdr.cj))*.7f));let _e347=bgr;let _e348=bgr;let bgg=max(.08f,_e347*_e348);let bgh=1f-((bgc*bgc)*(1f-(bgg*bgg)));let bgi=bgg*bgg;let bgj=vec2f(bfq,bfr)*sqrt(vec2(bgi)+((1f-bgi)*vec2f(bfr*bfr,bfq*bfq)));let bgk=.5f/max(bgj.x+bgj.y,.000001f);let bgl=((bgg*bgg)*bgk)/(bgh*bgh);let _e382=bgw;bgw=mix(_e382,vec3(bgl),bgf);}
if(bfv>.001f){let _e390=b_ms(mix(.55f,.72f,bec),bgc);let bgn=.25f/max((bfq+bfr)-(bfq*bfr),.12f);let bgo=(((pow(bfs,mix(3f,2.4f,bec))*_e390)*bgn)*bfv)*mix(.14f,.26f,bec);let _e409=bgw;bgw=_e409+(bfy*bgo);}
}
let _e412=bgq;let _e413=bgw;let _e414=bgr;let _e415=bgt;let _e416=bgp;return Bdq(_e412,_e413,_e414,_e415,bga,_e416);}
fn b_bhd(bgz:f32,bha:f32)->f32{return min(1f,bgz*(2.1f-(1.45f*bha)));}
fn tree_bark(bhe:vec3f,bhf:vec4f,bhg:vec3f,bhh:vec3f,bhi:vec3f,bhj:mat4x4f,bhk:mat4x4f,bhl:mat4x4f,bhm:mat4x4f,bhn:mat4x4f)->mat4x4f{var bim:vec3f;var bin:bool;var bio:bool;let bhy=vec4(0f);u=Bbq(bhj[0],bhj[1],bhj[2],bhj[3],bhk[0],bhk[1],bhk[2],bhk[3],bhl[0],bhl[1],bhl[2],bhl[3],bhm[0],bhm[1],bhm[2],bhm[3],bhn[0],bhn[1],bhn[2],bhn[3],vec4f(bhh,1f),vec4f(bhi,0f),vec4(0u),bhy,bhy,bhy,bhy,bhy,bhy,bhy);let bhz=bhf.w;let bia=normalize(bhf.yz);let bib=bia*bhz;let bic=Bbw(bhg,bhe,vec3f(bhf.x,bia),vec4f(bhz,bhe.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bib);let _e57=dpdy(bib);let _e61=fwidth(bhf.x);let bid=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e70=u.bf.w;let _e71=b_xp(_e66,_e70);let _e72=b_xr();let bie=_e71*_e72;let _e78=u.an.x;let _e82=u.bc.y;let _e86=u.an.x;let _e87=b_fe(bhz,_e86);let _e89=b_yg(bhe,bic.bt,bhz,_e78,_e82,_e87*bie);let _e91=b_bcm(bic,_e89,bid,0f);let _e93=dpdx(bhe);let _e94=dpdy(bhe);let _e95=b_bcu(_e91.cs,_e93,_e94);bim=_e91.cn.ci;if b_dv{let _e105=u.az.z;if!(_e105>0f){let _e114=u.ba.w;bio=_e114>0f;}else{bio=true;}
let _e118=bio;bin=_e118;}else{bin=false;}
let _e120=bin;if _e120{let _e121=bim;let _e122=dpdx(bhe);let _e123=dpdy(bhe);let _e126=b_bdn(_e121,bhe,_e122,_e123,_e95.x,_e95.y);bim=_e126;}
let _e127=bim;let _e134=u.bb.x;let _e143=u.ax;let _e147=u.as_.w;let _e152=u.an.x;let _e156=u.bc.y;let _e157=b_hd(_e152,_e156);let _e159=b_bgy(_e127,bhe,_e91.co,_e91.cn,_e91.cp,_e134,0f,_e91.cq,_e91.cu,_e91.cv,_e91.cw,_e91.cx,_e143,_e147,_e91.cy,_e157,bib,bhf.x);let bij=max(-(_e91.cn.cj),0f);let bik=max(dot(_e159.dp,bhi),0f);let _e172=u.ao.y;let _e173=b_bhd(bij,bik);let bil=1f-(_e172*_e173);return mat4x4f(vec4f(_e159.dk,_e159.dm),vec4f(_e159.dp,_e91.cr),vec4f(_e91.ct*bil,_e159.dn,0f,0f),bhy);}`;
