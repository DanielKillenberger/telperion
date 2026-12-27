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
fn b_xp(xl:f32,xm:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xl))*(1f-smoothstep(0f,.35f,xm)));}
fn b_xu(xq:f32,xr:f32)->f32{return smoothstep(.012f,.032f,xq)*(1f-(.8f*xr));}
fn b_xw()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let xv=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(xv+_e23));}
fn b_yl(xx:vec3f,xy:vec3f,xz:f32,ya:f32,yb:f32,yc:f32)->Bch{let yj=normalize(xy.yz);let _e9=b_hd(ya,yb);let _e10=b_ja(yj,xy.x,xz,_e9,yc);let _e11=dpdx(xx);let _e12=dpdy(xx);let _e13=dpdx(xy);let _e14=dpdy(xy);let _e15=dpdx(yj);let _e16=dpdy(yj);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,yb);}
fn b_yq(ym:f32,yn:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gj(ym,yn,_e5,_e9,_e13,_e17);return _e18;}
fn b_yu(yr:f32)->f32{var yt:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;yt=_e26>0f;}else{yt=true;}
let _e30=yt;return select(_e4,mix(_e8,_e12,yr),_e30);}
fn b_yx(yv:f32)->f32{return smoothstep(.004f,.015f,yv);}
fn b_zc(yy:f32,yz:f32)->f32{let _e5=u.an.x;let _e6=b_xw();let _e8=b_tt(yy,_e5,yz*_e6);return _e8;}
fn b_zd()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zk(ze:f32,zf:f32,zg:f32)->f32{let _e6=u.bf.w;let _e7=b_fj(ze,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_zd();let _e23=b_tj(_e7,_e11,zf,_e15*(1f+(_e16*(1f-zg))));return _e23;}
fn b_zu(zl:vec4f,zm:f32,zn:i32,zo:f32)->f32{var zt:f32=0f;if(zm<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,zl.xy,zo);zt=_e11.z;}
if(zm>0f){let _e15=zt;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,zl.zw,zo);zt=mix(_e15,_e19.z,zm);}
let _e22=zt;return _e22-.5019608f;}
fn b_aan(zv:vec4f,zw:vec4f,zx:f32,zy:i32,zz:f32,aaa:f32)->f32{var aak:f32;var aal:f32=0f;var aam:i32=1i;let _e7=b_zu(zv,zx,zy,zz);aak=.49803922f-_e7;loop{let _e14=aal;if(_e14<1f){}else{break;}
{let _e17=aam;let aai=min(1f,f32(_e17)*aaa);let _e25=b_zu(zv-(aai*zw),zx,zy,zz);let aaj=(.49803922f-aai)-_e25;if(aaj<=0f){let _e29=aak;let _e30=aal;let _e31=b_vj(_e29,aaj,_e30,aai);aal=_e31;break;}
aak=aaj;aal=aai;}
continuing{let _e33=aam;aam=_e33+1i;}
}
let _e35=aal;return _e35;}
fn b_abh(aao:vec4f,aap:vec4f,aaq:f32,aar:i32,aas:f32,aat:f32,aau:f32)->f32{var abf:f32=0f;var abg:i32=1i;let abc=.49803922f-aat;loop{let _e13=abg;if(_e13<=3i){}else{break;}
{let _e16=abg;let _e17=abg;let abd=.075f*f32(_e16*_e17);let _e24=b_zu(aao+(abd*aap),aaq,aar,aas);let _e25=abf;let _e26=b_vt(_e24,abc,abd,aau);abf=max(_e25,_e26);}
continuing{let _e29=abg;abg=_e29+1i;}
}
let _e31=abf;return _e31;}
fn b_adv(abi:vec3f,abj:f32,abk:vec3f,abl:vec3f,abm:vec2f,abn:f32,abo:f32,abp:f32,abq:f32,abr:i32,abs_:f32,abt:Bch)->Bdd{var ads:f32=0f;var adt:f32=0f;var adu:bool;let acg=abt.bx;let ach=abt.by;let aci=normalize(abi.yz);let acj=abt.cd;let ack=abt.ce;let acl=abt.cf;let _e21=u.bg;let acm=_e21.xyz-abk;let acn=normalize(acm);let aco=dot(acn,abl);let acp=max(abm.x,abm.y);let acq=length(acm);let _e30=b_tt(abj,abq,abo);let _e36=b_tm(abo);let _e37=b_va(acq,abn,acp,abj,abq,aco,_e36);let acs=(1f-(_e30*(1f-abp)))*_e37;let _e44=b_ep(acp/max(.84f*abq,.0001f));let act=mix(acs,_e44,_e30);if((abn*max(acs,act))<=0f){return Bdd(abi,acj,1f);}
let acu=cross(ach,abl);let acv=cross(abl,acg);let acw=dot(acg,acu);let acx=sign(acw)/max(abs(acw),.0000000001f);let acy=vec2f(dot(acn,acu),dot(acn,acv))*((acx*abn)/max(aco,.38f));let acz=((ack*acy.x)+(acl*acy.y))*acs;let _e74=b_ey(aci);let adb=1f-smoothstep(2.8f,4.5f,acq);let _e81=b_hd(abq,abt.cg);let _e91=textureDimensions(bark_atlas_a,0i);let add=max(abm.x/_e81.x,abm.y/_e81.y)*f32(_e91.x);let ade=log2(max(max(1f,abn/.006f),4f*acq));let adf=log2(max(1f,2f*acq));let adg=max(mix(ade,adf,adb),log2(max(1f,add)));let adh=mix(8f,12f,smoothstep(.012f,.042f,abn));let adi=mix(4f,adh,adb);let adj=1f/adi;if(acs>0f){let _e130=b_aan(acj+(.49803922f*acz),acz,_e74,abr,adg,adj);ads=_e130;}else{let _e131=b_zu(acj,_e74,abr,adg);ads=.49803922f-_e131;}
let _e133=ads;let adl=select(0f,_e133-.49803922f,acs>0f);let adm=acj-(adl*acz);let _e143=u.bh;let adn=_e143.xyz;let ado=dot(abl,adn);if(ado>0f){adu=abs_>0f;}else{adu=false;}
let _e155=adu;if _e155{let adp=vec2f(dot(adn,acu),dot(adn,acv))*(acx*abn);let adq=(ack*adp.x)+(acl*adp.y);let _e166=ads;let _e167=b_abh(adm,adq,_e74,abr,adg,_e166,ado);adt=_e167;}
let adr=abi-(((abt.bz*acy.x)+(abt.ca*acy.y))*(adl*acs));let _e178=adt;let _e179=b_wd(abs_,act,ado,_e178);return Bdd(adr,adm,_e179);}
fn b_aea(adw:f32)->f32{let ady=1.1f*adw;if(ady<.1f){return(5f*ady)*ady;}
let adz=max(ady-1f,0f);return(ady-.05f)-((5f*adz)*adz);}
fn b_aef(aeb:f32,aec:f32)->f32{return clamp(((1.1f*aeb)-aec)/.1f,0f,1f);}
fn b_aej(aeg:f32)->f32{let aei=clamp(aeg,0f,1f);return(((aei*aei)*aei)*(1f-(.5f*aei)))+max(aeg-1f,0f);}
fn b_aev(aek:f32,ael:f32,aem:f32)->f32{let aeq=max(aem,.001f);if(ael<.001f){return smoothstep(-1f-aeq,-1f+aeq,aek)*(1f-smoothstep(1f-aeq,1f+aeq,aek));}
let aer=aek+(.5f*ael);let aes=aek-(.5f*ael);let _e32=b_aej(((aer+1f)+aeq)/(2f*aeq));let _e39=b_aej(((aes+1f)+aeq)/(2f*aeq));let aet=_e32-_e39;let _e47=b_aej(((aer-1f)+aeq)/(2f*aeq));let _e54=b_aej(((aes-1f)+aeq)/(2f*aeq));let aeu=_e47-_e54;return((2f*aeq)*(aet-aeu))/ael;}
fn b_agv(aew:vec2f,aex:f32,aey:f32,aez:vec2f,afa:vec4f,afb:vec2<i32>)->vec2f{var agr:vec2f=vec2(1f);var ags:i32;var agt:i32;var agu:i32;let afi=.5f*afa.y;let afj=.06f*afa.y;let afk=afi/.8f;let afl=max(1f/max(afa.x,.001f),afj/.3f);let _e24=b_aea(.8f);let afn=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(afj/afl);let afo=vec2(1f-exp(-(afn)));let _e48=b_ep(max(aez.x/min(.5f*aey,afa.y),aez.y/afl));if(_e48<=0f){return afo;}
let afq=vec3f((aew*aey)/vec2(afk),aex/afl);let afr=vec3<i32>(floor(afq));let afs=vec2f(-(aew.y),aew.x);let aft=min(i32(ceil(((.5f*aez.x)/afk)+.8f)),afb.x);let afu=fract(afq.z);let afv=(((.5f*aez.y)/afl)+.15f)+((1.15f*afj)/afl);let afw=vec2<i32>(max(i32(ceil((afu-afv)-.5f)),-(afb.y)),min(i32(floor((afu+afv)-.5f)),afb.y));if(afw.x>afw.y){return afo*(1f-_e48);}
let afx=aey/afk;ags=-(aft);loop{let _e112=ags;if(_e112<=aft){}else{break;}
{agt=-(aft);loop{let _e116=agt;if(_e116<=aft){}else{break;}
{let _e119=agt;let _e120=ags;let afy=vec2f(afr.xy+vec2<i32>(_e119,_e120));if(abs(length(afy+vec2(.5f))-afx)>1.5f){continue;}
agu=afw.x;loop{let _e134=agu;if(_e134<=afw.y){}else{break;}
{let _e138=agu;let afz=vec3f(afy,f32(afr.z+_e138));let _e153=b_eb((afz.xy+(vec2f(29f,13f)*afz.z))+vec2f(3.1f,47.9f));let _e165=b_eb((afz.xy+(vec2f(17f,37f)*afz.z))+vec2f(71.3f,23.7f));let _e173=b_aef(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let agd=afz+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let age=(agd-afq)*vec3f(afk,afk,afl);let agf=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let agg=dot(age.xy,aew)/(afi*agf);let agh=sqrt(max(1f-(agg*agg),0f));if(agh<=0f){continue;}
let agi=(afi*agf)*agh;let agj=(afj*agf)*agh;let agk=dot(age.xy,afs)/agi;let agl=age.z/agj;let agm=aez.x/agi;let agn=smoothstep(.58f,1f,abs(agk));let ago=1f+(((.21f-agn)*.7f)*(1f-smoothstep(.1f,.7f,agm)));let _e242=b_aev(agk,agm,.065f);let _e248=b_aev(agl/ago,aez.y/(agj*ago),.15f);let agp=_e242*_e248;let _e251=b_aev(agk,agm,.38f);let _e255=b_aev(agl,aez.y/agj,1f);let agq=_e251*_e255;let _e257=agr;agr=_e257*(vec2(1f)-(vec2f(agp,agq)*_e173));}
continuing{let _e265=agu;agu=_e265+1i;}
}
}
continuing{let _e268=agt;agt=_e268+1i;}
}
}
continuing{let _e271=ags;ags=_e271+1i;}
}
let _e273=agr;return mix(afo,vec2(1f)-_e273,_e48);}
fn b_ahf(agw:vec2f,agx:f32,agy:f32,agz:vec2f)->f32{let _e6=u.az;let _e8=b_agv(agw,agx,agy,agz,_e6,b_dw);let ahe=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*ahe;}
fn b_ahq(ahg:vec2f,ahh:f32,ahi:f32,ahj:vec2f)->f32{var aho:bool;var ahp:bool;if false{let _e10=u.az.z;aho=_e10<=0f;}else{aho=true;}
let _e14=aho;if!(_e14){let _e21=u.az.y;ahp=_e21<=0f;}else{ahp=true;}
let _e25=ahp;if _e25{return 0f;}
let _e27=b_ahf(ahg,ahh,ahi,ahj);return _e27;}
fn b_ahv(ahr:f32,ahs:f32)->f32{let _e5=u.bf.w;let _e6=b_fj(ahr,_e5);let _e10=u.an.x;let _e11=b_fs(_e6,_e10,ahs);let _e12=b_zd();return _e11*(1f+_e12);}
fn b_aio(ahw:vec2f,ahx:f32,ahy:f32,ahz:f32,aia:vec2f,aib:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_ie(ahw,ahx,ahy,_e14);let _e16=b_ahv(ahy,ahz);let _e26=textureDimensions(bark_atlas_a,0i);let ail=max(aia.x/_e14.x,aia.y/_e14.y)*f32(_e26.x);let aim=log2(max(max(1f,_e16/.006f),ail));let _e36=b_ey(ahw);let _e40=u.bi.x;let _e42=b_zu(_e15,_e36,i32(_e40),aim);return(_e16*_e42)-aib;}
fn b_akh(aip:vec3f,aiq:vec3f,air:vec3f,ais:vec3f,ait:vec3f,aiu:vec3f,aiv:vec3f,aiw:f32,aix:vec2f,aiy:f32,aiz:f32,aja:vec2f)->vec3f{var ake:bool;var akf:f32;var akg:u32=0u;let _e14=u.bg;let ajn=normalize(_e14.xyz-aiv);let ajo=dot(ais,ajn);let ajp=ajn-(ais*ajo);let ajq=length(ajp);if!(ajq<.0001f){ake=ajo<=0f;}else{ake=true;}
let _e30=ake;if _e30{return aip;}
let ajr=cross(aiu,ais);let ajs=cross(ais,ait);let ajt=dot(ait,ajr);let aju=sign(ajt)/max(abs(ajt),.0000000001f);let ajv=ajp/vec3(ajq);let ajw=vec2f(dot(ajv,ajr),dot(ajv,ajs))*aju;let ajx=max((aix.x+aix.y)-aiw,0f);let _e54=u.ao.z;akf=((_e54*ajx)*ajq)/max(ajo,.3f);loop{let _e63=akg;if(_e63<2u){}else{break;}
{let _e66=akf;let ajy=ajw*_e66;let ajz=(aip-(ajy.x*aiq))-(ajy.y*air);let aka=normalize(ajz.yz);let _e78=b_ahq(aka,ajz.x,aiy,aja);let _e79=b_aio(aka,ajz.x,aiy,aiz,aja,_e78);let akc=max((aix.x+aix.y)-_e79,0f);let _e86=akf;let _e90=u.ao.z;akf=mix(_e86,((_e90*akc)*ajq)/max(ajo,.3f),.5f);}
continuing{let _e98=akg;akg=_e98+1u;}
}
let _e101=akf;let akd=ajw*_e101;return(aip-(akd.x*aiq))-(akd.y*air);}
fn b_akp(aki:f32,akj:f32,akk:f32)->f32{let ako=mix(.15f,1f,smoothstep(1f,2.5f,aki/max(akj,.0001f)));return(akk*ako)*(.32f+(.24f*smoothstep(.01f,.05f,aki)));}
fn b_ald(akq:vec2f,akr:vec2f,aks:vec2f,akt:i32,aku:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ala=f32(_e7.x);let alb=log2(ala)+(.25f*log2(max(dot(akr,akr)*dot(aks,aks),.000000000000000000000001f)));let _e21=b_tw(0f);let _e22=b_ud(_e21,aku,ala);let alc=max(_e22,alb);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,akq,alc);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_alz(ale:vec2f,alf:vec2f)->vec4f{var aly:vec4f;let ali=vec2f(830f,510f);let _e7=b_jt(ale*ali,alf*ali);let alk=_e7.x-.5f;let all_=vec2f(1460f,215f);let alm=alf*all_;let _e21=b_jt((ale*all_)+(vec2f(.58f,.09f)*alk),alm);let _e25=b_ep(max(alm.x,alm.y));let alp=_e25*(_e21.x-.5f);let _e37=b_ep(max(alf.x*ali.x,alf.y*ali.y));let alr=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);aly=vec4f((.78f*alp)+((.72f*alk)*_e37),alr,0f);let als=vec2f(1930f,2990f);let alt=alf*als;let _e67=b_ep(max(alt.x,alt.y));if(_e67>0f){let alv=vec2f(.72f*alk,.85f*alp);let _e81=b_jt(((ale*als)+alv)+vec2f(37.1f,16.3f),alt);let alx=smoothstep(.68f,.95f,_e81.x);let _e86=aly;aly=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*alx));}
let _e102=aly;return _e102;}
fn b_amw(ama:vec2f,amb:f32,amc:f32,amd:vec2f,ame:f32)->vec4f{var amv:vec4f=vec4(0f);let amk=ama*amc;let _e17=b_ev(vec2f(dot(amk,vec2f(319f,248f)),amb*81f),amd*vec2f(405f,81f));let aml=_e17-.5f;if(ame<1f){let _e27=b_alz(vec2f(amk.x,amb),amd);amv=_e27*vec4f(1f,-(ama.y),1f,1f);}
if(ame>0f){let _e43=b_alz(vec2f(amk.y,amb)+vec2f(.031f,.113f),amd);let _e44=amv;amv=mix(_e44,_e43*vec4f(1f,ama.x,1f,1f),ame);}
let amn=amb*37f;let _e57=b_eb(vec2f(floor(amn),17f));let amp=dot(ama,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let amq=(fract(amn)-(.23f+(.54f*_e57)))+(.032f*amp);let _e78=amv.x;let amr=(amq*38f)+(.46f*_e78);let _e88=b_ep(amd.y*1600f);let _e91=amv.x;let ams=(smoothstep(-.32f,.84f,amp)*_e88)*smoothstep(-.5f,.1f,aml+_e91);let amt=1f-smoothstep(0f,1f,abs(amr));let amu=1f-smoothstep(0f,1f,abs(amr-.85f));let _e111=amv;return _e111+vec4f((.56f*aml)+(ams*((.39f*amu)-(.57f*amt))),0f,(ams*.18f)*(amt-amu),0f);}
fn b_aqg(amx:vec3f,amy:Bdd,amz:f32,ana:Bch,anb:vec3f,anc:f32,and:f32,ane:i32,anf:vec2f,ang:vec3f,anh:f32,ani:f32,anj:f32,ank:f32,anl:f32)->Bcm{var apx:vec4f=vec4(0f);var apy:vec4f=vec4(0f);var apz:vec4f=vec4(0f);var aqa:vec2f;var aqb:vec2f=vec2(0f);var aqc:vec3f;var aqd:vec3f=vec3(0f);var aqe:vec3f=vec3(0f);var aqf:vec2f;let aob=normalize(amx.yz);let aoc=amy.db;let _e18=b_ey(aob);let aoe=vec2f(-(aob.y),aob.x);let aof=vec2f(dot(ana.cb,aoe),dot(ana.cc,aoe));let aog=vec2f(ana.bz.x,ana.ca.x);let aoh=((ana.bx*aog.y)-(ana.by*aog.x))*sign((aof.x*aog.y)-(aof.y*aog.x));let aoi=ana.ce;let aoj=ana.cf;let aok=(ana.bx*aog.x)+(ana.by*aog.y);let aol=max(length(ana.bx),length(ana.by));let aom=smoothstep(.0005f,.002f,aol);let aon=1f-(.82f*aom);let aoo=max(length(ana.cb),length(ana.cc));let aop=1f-smoothstep(.24f,.85f,aoo);let _e81=textureDimensions(bark_atlas_b);let aoq=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(aop<=0f){let aor=textureLoad(bark_atlas_b,vec2(0i),aoq);return Bcm(anb,0f,1f,vec4f(aor.xy,0f,0f));}
if(_e18<1f){let _e121=textureSampleGrad(bark_atlas_a,bark_repeat,aoc.xy,aoi.xy,aoj.xy);apx=_e121;let _e127=textureSampleGrad(bark_atlas_b,bark_repeat,aoc.xy,aoi.xy,aoj.xy);apz=_e127;}
if(_e18>0f){let _e135=textureSampleGrad(bark_atlas_a,bark_repeat,aoc.zw,aoi.zw,aoj.zw);apy=_e135;let _e136=apz;let _e142=textureSampleGrad(bark_atlas_b,bark_repeat,aoc.zw,aoi.zw,aoj.zw);apz=mix(_e136,_e142,_e18);}
if(aop<1f){let _e149=textureLoad(bark_atlas_b,vec2(0i),aoq);let _e150=apz;apz=mix(_e149,_e150,aop);}
let _e153=apx;let _e154=apy;let aot=mix(_e153,_e154,_e18);let _e156=b_yx(amz);let aov=mix((.45f*aop)*(1f-aom),1f,_e156);let _e165=b_fj(amz,anl);let _e166=b_fe(_e165,ank);let aow=(aop*_e156)*_e166;let aox=aot.z-.5019608f;let _e173=apx.x;let _e178=apy.x;let aoy=vec2f(mix(-(aob.y)*(_e173-.5019608f),aob.x*(_e178-.5019608f),_e18),aot.y-.5019608f)*2.007874f;let aoz=aoh-(anb*dot(anb,aoh));let apa=aoz*inverseSqrt(max(dot(aoz,aoz),.000000000000000000000001f));let apb=cross(anb,apa);let apc=apb*sign(dot(apb,aok));let apd=sqrt(max(.02f,1f-dot(aoy,aoy)));let ape=smoothstep(0f,.002f,anc);let _e209=b_hd(anc,ana.cg);let _e212=u.bg;let apg=abs(dot(anb,normalize(_e212.xyz-ang)));let aph=mix(.18f,1f,smoothstep(.1f,.58f,apg));let api=mix(.32f,1f,smoothstep(.1f,.54f,apg));let _e230=b_akp(amz,ank,aov);let apj=max(aow,aop*_e230)*mix(.32f,and,ape);aqa=aoy*(apj*aph);if(ani>0f){let _e242=b_ui(anj,anc);let apk=(ani*aop)*max(_e242-apj,0f);if(_e18<1f){let _e255=b_ald(aoc.xy,aoi.xy,aoj.xy,ane,_e209);aqb=_e255*vec2f(-(aob.y),1f);}
if(_e18>0f){let _e263=aqb;let _e267=b_ald(aoc.zw,aoi.zw,aoj.zw,ane,_e209);aqb=mix(_e263,_e267*vec2f(aob.x,1f),_e18);}
let _e273=aqa;let _e274=aqb;aqa=_e273+(_e274*apk);}
let _e279=aqa.x;let _e283=aqa.y;aqc=normalize(((anb*apd)+(apa*_e279))+(apc*_e283));let apl=abs(aoi)+abs(aoj);let apm=max(1.15f*anf.x,.00001f);let _e305=b_ep(aol/apm);let apn=(((anf.y*aop)*aov)*smoothstep(0f,.001f,anf.x))*_e305;if(apn>0f){if(_e18<1f){let _e316=b_kq(aoc.xy,apm,apl.xy,_e209);aqd=_e316*vec3f(1f,-(aob.y),1f);}
if(_e18>0f){let _e327=b_kq(aoc.zw,apm,apl.zw,_e209);let apo=_e327*vec3f(1f,aob.x,1f);let _e333=aqd;aqd=mix(_e333,apo,_e18);}
let _e335=aqd;aqd=_e335*apn;let _e338=apz.z;let _e340=aqd.x;apz.z=_e338+(.28f*_e340);let _e344=aqc;let _e346=aqd.y;let _e349=aqd.z;aqc=normalize(_e344-(.3f*((apa*_e346)+(apc*_e349))));}
let _e358=u.bg;let app=length(_e358.xyz-ang);let apq=((((1f-smoothstep(1.4f,2.35f,app))*(1f-smoothstep(.0007f,.0016f,aol)))*smoothstep(.18f,.55f,apg))*aop)*aov;if(apq>0f){if(_e18<1f){let _e388=b_lw(aoc.xy,apl.xy,aol,ape,anh,_e209);aqe=_e388*vec3f(1f,-(aob.y),1f);}
if(_e18>0f){let _e399=b_lw(aoc.zw,apl.zw,aol,ape,anh,_e209);let apr=_e399*vec3f(1f,aob.x,1f);let _e405=aqe;aqe=mix(_e405,apr,_e18);}
let aps=smoothstep(.004f,.02f,anc);let apt=((apq*mix(.24f,.56f,aow))*mix(.32f,1f,aps))*(1f-(.44f*anh));let _e424=apz.z;let _e428=aqe.x;apz.z=_e424+((.42f*apt)*_e428);let _e432=apz.w;let _e438=aqe.x;apz.w=_e432+((mix(.26f,.64f,aps)*apt)*_e438);let _e441=aqc;let _e445=aqe.y;let _e448=aqe.z;aqc=normalize(_e441-((.86f*apt)*((apa*_e445)+(apc*_e448))));}
let _e456=apz;aqf=(2f*aov)*(_e456.zw-vec2(.5019608f));let _e467=b_ep(aol*880f);let apu=((1f-_e156)*aop)*_e467;if(apu>0f){let apv=vec2f(amz*(length(ana.cb)+length(ana.cc)),abs(aog.x)+abs(aog.y));let _e484=b_amw(aob,amx.x,amz,apv,_e18);let _e485=aqc;aqc=normalize(_e485-((apu*aph)*((apa*_e484.y)+(apc*_e484.z))));let _e496=aqf.x;aqf.x=_e496+(apu*(_e484.x+_e484.w));}
let _e502=aqc;let _e510=apz;let _e513=aqf.x;let _e515=aqf.y;return Bcm(_e502,((aox*apj)*ape)*api,mix(1f,aot.w,apj*api),vec4f(_e510.xy,_e513,_e515*aon));}
fn b_arj(aqh:vec3f,aqi:f32,aqj:Bcm,aqk:Bch,aql:vec2f,aqm:vec3f,aqn:f32,aqo:f32,aqp:vec4f,aqq:f32)->Bcz{var arh:vec2f=vec2(0f);var ari:bool;let arb=normalize(aqh.yz);if(aqp.z>0f){ari=aqp.y>0f;}else{ari=false;}
let _e24=ari;if _e24{let _e28=b_agv(arb,aqh.x,aqi,aql,aqp,b_dx);arh=aqp.z*_e28;}
let arc=1f-smoothstep(.24f,.85f,max(length(aqk.cb),length(aqk.cc)));let ard=mix(1f,.89f,aqo*arc)-(.12f*aqj.cl.z);let are=vec3f(1.16f,1f,.76f)*aqj.cl.z;let _e65=arh.x;let arf=(aqm*max(vec3(.16f),vec3(1f)+are))*(1f+(aqp.w*_e65));let _e74=arh.y;let arg=(-.03f*aqp.y)*_e74;let _e87=b_ey(arb);return Bcz(aqj,arf,clamp(aqn*ard,.04f,1f),0f,aqj.ck*(1f-(.12f*aqq)),arg,1f,0f,aqk.cd,_e87,abs(aqk.ce)+abs(aqk.cf),0f);}
fn b_arr(ark:f32,arl:f32,arm:f32)->f32{let arq=smoothstep(0f,.1f,arl)*(1f-smoothstep(0f,.05f,arm));return ark*(1f-arq);}
fn b_asb(ars:f32,art:f32,aru:f32)->f32{let ary=max(aru,0f);let arz=((.5208f*exp(-1.744f*ary))+((ars*.2839f)*exp(-2.376f*ary)))+((art*.3891f)*exp(-1.619f*ary));let asa=((.754f*exp(-1.62f*ary))+((ars*.5795f)*exp(-2.34f*ary)))+((art*.3038f)*exp(-1.44f*ary));let _e46=u.bd.x;return mix(arz,asa,_e46);}
fn b_asg(asc:f32,asd:f32)->f32{return select(asc,asc+(.5f*asd),b_dv);}
fn b_asl(ash:f32,asi:f32)->f32{return ash*asi;}
fn b_aso(asm_:f32)->f32{let _e8=b_eb(vec2f(asm_*53f,(asm_*131f)+11f));return _e8;}
fn b_ata(asp:f32,asq:f32,asr:f32,ass:f32)->f32{let asx=asq-asp;let asy=sqrt(max((ass*ass)-((.6f*asx)*asx),0f))/asx;if(asy<.001f){return smoothstep(asp,asq,asr);}
let asz=(asr-asp)/asx;let _e22=b_aej(asz+(.5f*asy));let _e26=b_aej(asz-(.5f*asy));return(_e22-_e26)/asy;}
fn b_ats(atb:f32,atc:f32,atd:f32,ate:f32,atf:vec3f,atg:f32,ath:f32)->f32{let _e8=b_ata(atd,atd+ate,atb,atc);let atq=clamp((atb-atd)/(atd+(2f*ate)),0f,1f);let _e21=b_ata(atd+ate,atd+(2.2f*ate),atb,atc);let atr=_e8*(1f-_e21);return(((_e8*atg)+((atf.x*atq)*_e8))+((atf.y*atr)*atg))+(((atf.z*1f)*atr)*smoothstep(0f,.25f,ath));}
fn b_avo(att:vec2f,atu:f32,atv:f32,atw:f32,atx:vec2f,aty:vec2f,atz:vec4f,aua:vec3f)->Bdj{var avm:f32;var avn:f32;let auj=aua.x;let auk=atz.z;let aul=atz.w;let aum=select(0f,aua.z,b_dv);let _e15=b_asg(aul,aum);let _e17=b_asb(auk,_e15,aua.y);let _e19=b_asl(atz.x,atw);let aup=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aup;}
let auq=_e19*(1f+max(atz.y,0f));let aur=1f+(3f*aum);let aus=_e19*aur;let aut=max(atx.x,atx.y)/_e19;let auu=1f+max(atz.y,0f);let auv=vec3f((att*atv)/vec2(aus),atu/auq);let _e71=b_ev(vec2f(dot(auv.xy,vec2f(.9f,-.7f)),auv.z*1.3f),vec2f((atx.x*1.14f)/aus,(atx.y*1.3f)/auq));let _e90=b_ev(vec2f(dot(auv.xy,vec2f(-.6f,1.1f)),auv.z*1.1f),vec2f((atx.x*1.3f)/aus,(atx.y*1.1f)/auq));let auw=vec2f(_e71,_e90);let aux=(auv+vec3f(.9f*(aty-vec2(.5f)),.45f*((aty.x+aty.y)-1f)))+(.55f*vec3f(auw.x-.5f,auw.y-.5f,.5f*(auw.x-auw.y)));let auy=vec3f(aur,aur,auu);let _e123=b_xk(aux,auy,false);let _e125=b_aso(_e123.ah);let avb=(2f*_e125)-1f;let avc=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let avd=1f+(auj*((.4f*avb)+(.75f*avc)));let ave=.2f*max(aua.y,0f);let avf=vec3f(auk,aul,aum);avm=_e123.ag;let _e158=avm;let _e163=b_ats(_e158,aut,ave+.012f,.14f,avf,avd,_e123.ai);avn=_e163;let _e168=u.bd.x;if(_e168>0f){let avg=vec2f(atx.x/aus,atx.y/_e19)*8f;let _e188=b_ev(vec2f(dot(auv.xy,vec2f(.8f,-.6f)),auv.z*auu)*8f,avg);let _e203=b_ev((vec2f(dot(auv.xy,vec2f(-.6f,.8f)),auv.z*auu)*8f)+vec2f(17.3f,29.1f),avg);let _e204=avm;let avj=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_ats(avj,aut,ave+.006f,.06f,avf,avd,_e123.ai);let _e216=avn;let _e220=u.bd.x;avn=mix(_e216,_e215,_e220);let _e222=avm;let _e226=u.bd.x;avm=mix(_e222,avj,_e226);}
let _e228=avm;let avl=clamp(_e228/max(aut,.00001f),0f,1f);let _e235=avn;let _e245=avm;return Bdj(_e235,mix(.5f,_e125,avl),_e125,select(vec3(.5f),aux+(_e123.aj/auy),b_dv),clamp(.5f+(_e245/max(aut,.15f)),.5f,1f));}
fn b_avu(avp:vec3f)->f32{let avr=floor(avp);let _e9=b_eb(avr.xy+(vec2f(37f,17f)*avr.z));let _e21=b_eb((avr.xy+(vec2f(11f,29f)*avr.z))+vec2f(53.1f,91.7f));let _e28=b_aso(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_awx(avv:vec2f,avw:f32,avx:f32,avy:f32,avz:vec2f,awa:vec4f,awb:vec3f)->vec3f{var awu:bool;var awv:bool;var aww:bool;if!(awa.x<=0f){awu=avy<=0f;}else{awu=true;}
let _e16=awu;if!(_e16){awv=avx<=avy;}else{awv=true;}
let _e22=awv;if _e22{return vec3f(.5f,0f,0f);}
let awj=.3f+(.7f*smoothstep(2.5f,20f,avx/avy));let _e41=b_ep(max(avz.x,avz.y)/(awa.x*awj));let awl=smoothstep(1f,2.5f,avx/avy)*smoothstep(0f,.002f,min(awa.x,avy));let awm=awb.z*awl;if(_e41<=0f){let _e56=b_aea(awm);return vec3f(.5f,_e56,0f);}
let awn=(avv*avx)/vec2(avy);let _e65=b_avo(awn,avw,avy,awj,avz,vec2(.5f),awa,awb);let _e69=b_asg(awa.w,awb.z);let _e71=b_asb(awa.z,_e69,awb.y);let awq=mix(.5f,_e65.df,awl*_e41);let awr=(_e65.de-_e71)*_e41;if false{aww=awb.z<=0f;}else{aww=true;}
let _e86=aww;if _e86{return vec3f(awq,0f,awr);}
let _e90=b_avu(_e65.dh);let _e91=b_aef(awm,_e90);let _e93=b_aef(awm,_e65.dg);let awt=mix(_e91,_e93,_e65.di);let _e96=b_aea(awm);return vec3f(awq,mix(_e96,awt,_e41),awr);}
fn b_axe(awy:vec3f,awz:vec3f)->vec3f{let _e4=u.ba;let axc=mix(awy,_e4.xyz,awz.z);let _e11=u.az.w;let axd=axc*(1f+(_e11*awz.y));let _e19=u.ay;return mix(axd,_e19.xyz,awz.x);}
fn b_ayj(axf:f32,axg:f32,axh:vec3f,axi:f32,axj:f32,axk:f32,axl:f32,axm:f32,axn:f32,axo:f32,axp:vec2f,axq:f32,axr:vec2f,axs:f32)->Baf{var ayi:Baf;let _e16=u.bh;let ayh=dot(axh,_e16.xyz);let _e20=b_qv(axf,axg,axh.y,ayh,axi,axj,axk,axl,axm,axn,axo,axp,axq,axr);ayi=_e20;let _e24=ayi.ac;let _e25=b_ra(_e24,axs);ayi.ac=_e25;let _e26=ayi;return _e26;}
fn b_ayy(ayk:Bcm,ayl:f32,aym:f32,ayn:f32,ayo:f32,ayp:f32,ayq:f32)->f32{let _e12=b_ta(ayk.cj,ayk.cl.x,ayk.cl.z,ayl,aym,ayn,ayo,ayp,ayq);return _e12;}
fn b_azg(ayz:Bcz,aza:Bcz,azb:f32)->Bcz{let azf=Bcm(normalize(mix(ayz.cn.ci,aza.cn.ci,azb)),mix(ayz.cn.cj,aza.cn.cj,azb),mix(ayz.cn.ck,aza.cn.ck,azb),mix(ayz.cn.cl,aza.cn.cl,azb));return Bcz(azf,mix(ayz.co,aza.co,azb),mix(ayz.cp,aza.cp,azb),mix(ayz.cq,aza.cq,azb),mix(ayz.cr,aza.cr,azb),mix(ayz.cs,aza.cs,azb),mix(ayz.ct,aza.ct,azb),mix(ayz.cu,aza.cu,azb),mix(ayz.cv,aza.cv,azb),mix(ayz.cw,aza.cw,azb),mix(ayz.cx,aza.cx,azb),mix(ayz.cy,aza.cy,azb));}
fn b_bcr(azh:Bbw,azi:Bch,azj:vec2f,azk:f32)->Bcz{var bbz:f32=1f;var bca:bool;var bcb:Bdd;var bcc:vec3f;var bcd:bool;var bce:bool;var bcf:bool;var bcg:Bcm;var bch:Bcz;var bci:f32=0f;var bcj:vec2f=vec2(0f);var bck:bool;var bcl:bool;var bcm:vec3f;var bcn:f32;var bco:f32;var bcp:f32;var bcq:f32;let azp=normalize(azh.br);let azq=azh.bu.x;let azr=normalize(azh.bt.yz);let azs=azr*azq;let azt=azi.bx;let azu=azi.by;let azv=azi.bz;let azw=azi.ca;let _e19=u.ap.x;let azx=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bca=_e35>0f;}else{bca=false;}
let _e39=bca;if _e39{let _e51=b_ev(vec2f(dot(azs,vec2f(.8f,.6f)),azh.bt.x)/vec2(azx),azj/vec2(azx));let _e52=bbz;let _e56=u.ap.y;bbz=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_yq(azq,max(azh.bu.y,0f));let _e68=b_yu(_e67);let _e71=u.am;let _e75=u.av;let bab=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(azq,_e81);let _e85=u.au;let bad=mix(bab,_e85.xyz,_e82);let _e88=b_yx(azq);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e97=u.bf.w;let _e98=b_fj(azq,_e97);let _e102=u.an.x;let bag=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zc(azq,_e68);let _e110=b_zk(azq,_e68,_e109);let bai=_e88*_e110;let baj=max(azh.bs.y,0f);let bak=azk*smoothstep(1.8f,3.5f,baj/max(azq,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bal=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let bam=saturate(bal+_e146);let _e151=b_xw();let _e158=u.an.x;let _e162=u.bi.x;let _e167=u.ao.y;let _e168=b_adv(azh.bt,azq,azh.bs,azp,azj,bai,_e68*_e151,azh.bv.z,_e158,i32(_e162),_e167,azi);bcb=_e168;let _e171=bcb.da;bcc=mix(_e171,azh.bt,bam*.9f);let _e179=u.bg;let ban=distance(_e179.xyz,azh.bs);if b_dv{bcd=_e88>0f;}else{bcd=false;}
let _e189=bcd;if _e189{bce=bal>0f;}else{bce=false;}
let _e195=bce;if _e195{let _e201=u.ao.z;bcf=_e201>0f;}else{bcf=false;}
let _e205=bcf;if _e205{let _e208=u.bg;let bao=dot(azp,normalize(_e208.xyz-azh.bs));let bap=max(azj.x,azj.y);let _e220=u.az.y;let _e227=u.ao.z;let baq=((.03f*_e220)*bal)*_e227;let _e237=b_ep(bap/max(baq,.00000001f));let bar=(((1f-smoothstep(3f,8f,ban))*_e237)*smoothstep(.24f,.65f,bao))*bag;if(bar>0f){let _e246=bcc;let bas=normalize(_e246.yz);let _e250=bcc.x;let _e251=b_ahq(bas,_e250,azq,azj);if(_e251>0f){let _e255=bcc.x;let _e257=b_aio(bas,_e255,azq,_e68,azj,0f);let _e258=bcc;let _e263=b_akh(_e258,azv,azw,azp,azt,azu,azh.bs,_e257-_e251,vec2f(_e257,0f),azq,_e68,azj);let _e264=bcc;bcc=mix(_e264,_e263,bar);}
}
}
let _e267=bcb;let _e271=u.an.x;let _e278=u.bi.x;let _e282=u.be;let _e290=u.an.x;let _e294=u.bf.w;let _e295=b_aqg(azh.bt,_e267,azq,azi,azp,_e88*_e271,mix(.32f,_e93,_e88),i32(_e278),_e282.xy,azh.bs,mix(1f,bam,_e88),_e109,bai,_e290,_e294);bcg=_e295;if(_e88<1f){let _e301=bcg;let _e302=bbz;let _e307=u.am.w;let _e310=u.az;let _e311=b_arj(azh.bt,azq,_e301,azi,azj,bad*_e302,_e307,_e82,_e310,azk);bch=_e311;if(_e88<=0f){let _e314=bch;return _e314;}
}
let _e315=bcc;let baw=normalize(_e315.yz);let _e321=u.az.y;let bax=((.05f*_e321)*bal)*smoothstep(.55f,1.2f,ban);let bay=max(azj,vec2(bax));let _e336=u.bc.x;let _e340=u.bc.y;let _e344=u.ba.w;let _e345=bci;let _e346=b_arr(_e340,_e344,_e345);let _e349=u.bc;let baz=vec4f(_e336,_e346,_e349.zw);let _e353=bcc.x;let _e357=u.an.x;let _e360=u.ao;let _e365=u.ba.w;let _e367=b_awx(baw,_e353,azq,_e357,bay,baz,vec3f(_e360.xw,_e365));if b_dv{let _e377=u.az.z;bck=_e377>0f;}else{bck=false;}
let _e381=bck;if _e381{let _e387=u.az.y;bcl=_e387>0f;}else{bcl=false;}
let _e391=bcl;if _e391{let _e395=u.az.z;let _e397=bcc.x;let _e400=u.az;let _e402=b_agv(baw,_e397,azq,bay,_e400,b_dx);bcj=_e395*_e402;}
let _e406=bcg.cl.y;let _e410=u.ay.w;let bbb=_e406*_e410;let _e413=bcj.x;let _e416=b_axe(bad,vec3f(bbb,_e413,_e367.y));bcm=_e416;let _e419=bcg.cj;let bbc=max(_e419,0f);let _e423=bcg.cj;let bbd=max(-(_e423),0f);let _e427=bcm;let bbe=dot(_e427,vec3f(.2126f,.7152f,.0722f));let _e434=bcm;let _e438=u.as_;let bbf=(vec3(bbe)-_e434)+_e438.xyz;let _e443=u.bh;let bbg=smoothstep(-.45f,.65f,-(dot(azp,_e443.xyz)));let _e452=u.bh;let bbh=saturate(.5f-(.5f*dot(azp,_e452.xyz)));let bbi=bbh*mix(.55f,1f,1f-smoothstep(0f,2.5f,baj));let _e469=bcm;let _e472=u.aq;let _e477=u.aq.w;let _e483=u.ar;let _e488=u.ar.w;let _e493=u.as_.w;let _e500=u.at;let _e505=u.at.w;let bbj=((_e469+((_e472.xyz*_e477)*bbd))+(((_e483.xyz*_e488)+(bbf*_e493))*bbc))+((_e500.xyz*_e505)*bbi);let _e512=u.ao.x;bcn=_e512*((2f*_e367.x)-1f);let _e521=bcg.cj;let bbk=smoothstep(-.18f,.14f,_e521);let bbl=smoothstep(.015f,.003f,max(azj.x,azj.y));bco=_e367.z;let _e535=bco;let _e540=bcn;let bbm=vec3(1f+((.1f*bag)*_e535))+(((_e540*mix(.28f,.62f,bbk))*mix(1f,.45f,bbl))*vec3f(.32f,.27f,.19f));let bbn=1f-smoothstep(0f,.22f+azq,baj);let _e561=bbz;let _e563=bcg.ck;let _e567=u.am.w;let _e575=u.bf.x;let _e576=b_ayj(baj,azq,azp,_e561,bbd,_e563,bak,_e567,bbb,azh.bv.x,azs,azh.bt.x,azj,_e575);let bbp=_e576.ad;let _e580=bcg.cl.z;let _e586=u.ap.y;let _e592=u.ap.x;let _e599=bcg.cl.w;let bbq=(1f+_e580)+(((.6f*_e586)*smoothstep(0f,.02f,_e592))*_e599);let _e603=bbz;let bbr=saturate((((bbj*bbm)*_e603)*bbq)*_e576.aa)*(1f-(.28f*bbp));let bbs=mix(bbr,_e576.ab,_e576.ac);if(_e576.ac>.001f){let bbt=normalize(azp+vec3f(0f,.48f,0f));let _e628=bcg.ci;bcg.ci=normalize(mix(_e628,bbt,.52f*_e576.ac));}
let bbu=max(bbn,bak);let _e636=bcg.ck;let _e640=u.ap.z;bcp=_e636*(1f-(_e640*bbu));let _e649=u.bc.x;let _e655=u.ba.w;let _e657=bco;let bbv=((.018f*_e649)*_e655)*_e657;let _e662=u.az.y;let _e666=bcj.y;let bbw=bag*(((-.03f*_e662)*_e666)+bbv);let _e670=bcg;let _e674=u.am.w;let _e678=u.an.z;let _e679=b_ayy(_e670,_e674,_e678,_e68,_e67,bbb,bbp);bcq=_e679;let _e681=bcq;bcq=mix(_e681,.95f,.85f*_e576.ac);let _e690=u.bf.w;let _e691=b_fj(azq,_e690);let _e695=u.an.x;let _e696=b_fe(_e691,_e695);let _e700=u.an.x;let bbx=(_e696*smoothstep(.015f,.032f,_e700))*(1f-smoothstep(.08f,.35f,bam));let _e711=bcg;let _e712=bcq;let _e713=bcp;let _e715=bcb.dc;let _e717=bcb.db;let _e718=b_ey(azr);let bby=Bcz(_e711,bbs,_e712,bbb,_e713,bbw,_e715,bbx,_e717,_e718,abs(azi.ce)+abs(azi.cf),_e576.ac);if(_e88<1f){let _e728=bch;let _e729=b_azg(_e728,bby,_e88);return _e729;}
return bby;}
fn b_bcz(bcs:f32,bct:vec3f,bcu:vec3f)->vec2f{let bcy=.22f*max(length(bct),length(bcu));let _e8=dpdx(bcs);let _e9=dpdy(bcs);return clamp(vec2f(_e8,_e9),vec2(-(bcy)),vec2(bcy));}
fn b_bds(bda:vec3f,bdb:vec3f,bdc:vec3f,bdd:vec3f,bde:f32,bdf:f32)->vec3f{let bdm=cross(bdd,bda);let bdn=cross(bda,bdc);let bdo=dot(bdc,bdm);let _e11=u.bg;let bdp=abs(dot(bda,normalize(_e11.xyz-bdb)));let bdq=(bde*bdm)+(bdf*bdn);let bdr=normalize(bda-((bdq*sign(bdo))/vec3(max(abs(bdo),.0000000001f))));return normalize(mix(bda,bdr,smoothstep(0f,.6f,bdp)));}
fn b_bhd(bdt:vec3f,bdu:vec3f,bdv:vec3f,bdw:Bcm,bdx:f32,bdy:f32,bdz:f32,bea:f32,beb:f32,bec:vec4f,bed:f32,bee:vec4f,bef:vec4f,beg:f32,beh:f32,bei:vec2f,bej:vec2f,bek:f32)->Bdq{var bgu:vec3f;var bgv:vec3f;var bgw:f32;var bgx:f32=1f;var bgy:f32;var bgz:f32=0f;var bha:f32;var bhb:vec3f;var bhc:bool;let _e20=u.bh;let bfd=_e20.xyz;let _e24=u.bg;let bfe=_e24.xyz-bdu;let bff=length(bfe);let bfg=normalize(bfe);let bfh=1f-smoothstep(24f,36f,bff);bgu=bdt;bgv=bdv;bgw=bdx;bgy=bdy;bha=bea;if(bfh>0f){bgz=saturate(-2.4f*bdw.cj)*bfh;let bfi=dot(bdv,vec3f(.3f,.6f,.1f));let _e55=bgv;let _e60=bgw;let _e61=b_sf(_e55,bdw.cj,bdw.ck,bdw.cl.w,beb,bfh,_e60,bef,beg);bgv=_e61.xyz;bgw=_e61.w;let _e70=bgu;let bfk=(((((beb*(1f-smoothstep(5.5f,8.5f,bff)))*smoothstep(.24f,.56f,abs(dot(_e70,bfg))))*smoothstep(.008f,.095f,bdw.cj))*smoothstep(.55f,.88f,bdw.ck))*(1f-(.85f*beh)))*bfh;if(bfk>.005f){let _e97=b_oq(bec,bed,bee,bdw.cl.w,bei,bej,bek);let bfm=_e97.x*bfk;if(bfm>.001f){let bfn=vec3f(.26f,.29f,.23f)*clamp((bfi*2f)+.42f,.48f,1.25f);let _e114=bgv;bgv=mix(_e114,bfn,.6f*bfm);let _e118=bha;bha=max(_e118,bfm);let _e129=bgu.y;let bfo=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bgu;let bfp=normalize(cross(bfo,_e134));let _e137=bgu;let bfq=cross(_e137,bfp);let bfr=(.22f*bfk)*(1f-smoothstep(2f,5f,bff));let _e147=bgu;bgu=normalize(_e147-(bfr*((bfp*_e97.y)+(bfq*_e97.z))));}
}
let bfs=clamp(bef.w*smoothstep(.01f,.25f,-(bdw.cj)),0f,1f);let _e166=bgz;let bft=(_e166*smoothstep(.58f,.84f,bdx))*(1f-(.75f*bfs));let _e176=bgz;let bfu=_e176*(1f-smoothstep(.58f,.8f,bdx));let _e183=bgw;let _e184=bha;bgw=saturate(_e183+(bfh*(((.14f*_e184)-(.1f*bdw.cl.z))-(.08f*bdw.cl.w))));let _e200=bgw;let _e201=bha;bgw=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bgw;bgw=mix(_e207,.95f,saturate(.85f*beh));let _e213=bgw;bgw=mix(_e213,.94f,bft);let _e216=bgw;bgw=mix(_e216,.55f,.65f*bfu);let _e221=bgy;bgy=max(_e221,.03f*bfu);let _e225=bgy;let _e230=bha;bgy=_e225*(((1f-(.86f*bft))*(1f-(.82f*_e230)))*(1f-(.88f*beh)));let _e242=bgu;let _e243=bgw;let _e244=b_ml(_e242,bfg,bfd,_e243);bgx=mix(1f,_e244,bfh);}
let _e247=bgv;let _e248=bgx;bhb=_e247*_e248;let _e251=bgu;let bfv=dot(_e251,bfd);let _e253=bgu;let bfw=dot(_e253,bfg);let bfx=1f-saturate(bfw);let _e258=bgw;let _e264=bgz;let bfy=((smoothstep(.62f,.94f,_e258)*bdw.ck)*(1f-(.85f*_e264)))*bfh;let bfz=(beh*.92f)*bfh;let bga=max(bfy,bfz);let _e275=bgv;let bgb=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bgc=vec3f(.18f,.24f,.06f);let bgd=mix(bgb,bgc,saturate(beh*1.15f));let bge=mix(.11f,.24f,beh);let bgf=bgd*((pow(bfx,mix(4.2f,3f,beh))*bga)*bge);if(min(bfv,bfw)>0f){bhc=bdz>0f;}else{bhc=false;}
let _e313=bhc;if _e313{let bgg=normalize(bfd+bfg);let _e316=bgu;let bgh=saturate(dot(_e316,bgg));let _e319=bgy;if(_e319>0f){let bgi=1f-saturate(dot(bgg,bfg));let bgj=((((bgi*bgi)*bgi)*bgi)*bgi)*smoothstep(0f,.02f,bdy);let _e334=bgy;let bgk=mix(_e334,1f,bgj)*(1f-((bfh*saturate(-3f*bdw.cj))*.7f));let _e347=bgw;let _e348=bgw;let bgl=max(.08f,_e347*_e348);let bgm=1f-((bgh*bgh)*(1f-(bgl*bgl)));let bgn=bgl*bgl;let bgo=vec2f(bfv,bfw)*sqrt(vec2(bgn)+((1f-bgn)*vec2f(bfw*bfw,bfv*bfv)));let bgp=.5f/max(bgo.x+bgo.y,.000001f);let bgq=((bgl*bgl)*bgp)/(bgm*bgm);let _e382=bhb;bhb=mix(_e382,vec3(bgq),bgk);}
if(bga>.001f){let _e390=b_ms(mix(.55f,.72f,beh),bgh);let bgs=.25f/max((bfv+bfw)-(bfv*bfw),.12f);let bgt=(((pow(bfx,mix(3f,2.4f,beh))*_e390)*bgs)*bga)*mix(.14f,.26f,beh);let _e409=bhb;bhb=_e409+(bgd*bgt);}
}
let _e412=bgv;let _e413=bhb;let _e414=bgw;let _e415=bgy;let _e416=bgu;return Bdq(_e412,_e413,_e414,_e415,bgf,_e416);}
fn b_bhi(bhe:f32,bhf:f32)->f32{return min(1f,bhe*(2.1f-(1.45f*bhf)));}
fn tree_bark(bhj:vec3f,bhk:vec4f,bhl:vec3f,bhm:vec3f,bhn:vec3f,bho:mat4x4f,bhp:mat4x4f,bhq:mat4x4f,bhr:mat4x4f,bhs:mat4x4f)->mat4x4f{var bir:vec3f;var bis:bool;var bit:bool;let bid=vec4(0f);u=Bbq(bho[0],bho[1],bho[2],bho[3],bhp[0],bhp[1],bhp[2],bhp[3],bhq[0],bhq[1],bhq[2],bhq[3],bhr[0],bhr[1],bhr[2],bhr[3],bhs[0],bhs[1],bhs[2],bhs[3],vec4f(bhm,1f),vec4f(bhn,0f),vec4(0u),bid,bid,bid,bid,bid,bid,bid);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_xp(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bie=bhk.w;let bif=normalize(bhk.yz);let big=bif*bie;let bih=Bbw(bhl,bhj,vec3f(bhk.x,bif),vec4f(bie,bhj.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(big);let _e94=dpdy(big);let _e98=fwidth(bhk.x);let bii=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_xu(_e103,_e107);let _e109=b_xw();let bij=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_fe(bie,_e123);let _e126=b_yl(bhj,bih.bt,bie,_e115,_e119,_e124*bij);let _e128=b_bcr(bih,_e126,bii,0f);let _e130=dpdx(bhj);let _e131=dpdy(bhj);let _e132=b_bcz(_e128.cs,_e130,_e131);bir=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bit=_e151>0f;}else{bit=true;}
let _e155=bit;bis=_e155;}else{bis=false;}
let _e157=bis;if _e157{let _e158=bir;let _e159=dpdx(bhj);let _e160=dpdy(bhj);let _e163=b_bds(_e158,bhj,_e159,_e160,_e132.x,_e132.y);bir=_e163;}
let _e164=bir;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_hd(_e189,_e193);let _e196=b_bhd(_e164,bhj,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,big,bhk.x);let bio=max(-(_e128.cn.cj),0f);let bip=max(dot(_e196.dp,bhn),0f);let _e209=u.ao.y;let _e210=b_bhi(bio,bip);let biq=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*biq,_e196.dn,0f,0f),bid);}`;
