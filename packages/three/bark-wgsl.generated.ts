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
fn b_hg(he:vec4f)->vec4f{return he+(.38f*vec4f(0f,he.x,0f,he.z));}
fn b_hp(hh:vec4f)->vec4f{let hk=hh.xz;let hl=hh.yw;let hm=vec2f(.3f,2.1f);let hn=.02f*sin((8.377581f*(hl+(.31f*hk)))+hm);let ho=-.015f*sin((8.377581f*(hk-(.41f*hl)))+hm);return hh+vec4f(hn.x,ho.x,hn.y,ho.y);}
fn b_ih(hq:vec2f,hr:f32,hs:f32,ht:vec2f)->vec4f{let hy=hq*hs;let hz=smoothstep(.08f,.28f,hs);let _e17=b_em(vec2f(dot(hy,vec2f(.62f,-.48f)),(hr*.58f)+11.3f));let ia=_e17-.5f;let _e29=b_em(vec2f(dot(hy,vec2f(-.44f,.66f))+7.1f,hr*.52f));let ib=_e29-.5f;let ic=vec2f(.24f*ia,.22f*ib)*hz;let _e45=b_em(vec2f(dot(hy,vec2f(5.1f,3.7f)),hr*2.3f));let id=_e45-.5f;let ie=((hy/vec2(ht.x))+vec2(.114f*id))+vec2(ic.x);let if_=((hr/ht.y)+(.19f*id))+ic.y;let ig=.32f*(.36f/ht.x);let _e83=b_hp(vec4f(ie.x,if_+(ig*hy.y),ie.y+.37f,(if_-(ig*hy.x))+.57f));return _e83;}
fn b_jd(ii:vec2f,ij:f32,ik:f32,il:vec2f,im:f32)->vec4f{var jc:vec4f;let _e5=b_ih(ii,ij,ik,il);jc=_e5;let is=clamp(im,0f,1f)*smoothstep(.035f,.12f,ik);if(is>.001f){let it=ii*ik;let iu=dot(it,vec2f(3.4f,-2.6f))+(ij*1.9f);let iv=dot(it,vec2f(2.1f,3.1f))-(ij*1.35f);let iw=smoothstep(.28f,.92f,sin(iv)*sin((iu*.65f)+1.1f));let ix=((.105f*is)*iw)*cos(iu);let iy=((-.072f*is)*iw)*sin(iv);let iz=dot(it,vec2f(-2.8f,3.6f))+(ij*1.15f);let ja=smoothstep(.42f,.96f,cos(iz)*sin((ij*2.4f)-(iu*.4f)));let jb=((.068f*is)*ja)*sin(iz);let _e74=jc;jc=_e74+vec4f(ix+jb,iy,-(ix+jb),iy);}
let _e80=jc;return _e80;}
fn b_jw(je:vec2f,jf:vec2f)->vec3f{let ji=floor(je);let jj=fract(je);let _e7=b_eg(ji,vec2<i32>(0i,0i));let _e8=b_eb(_e7);let _e12=b_eg(ji,vec2<i32>(1i,0i));let _e13=b_eb(_e12);let _e17=b_eg(ji,vec2<i32>(0i,1i));let _e18=b_eb(_e17);let _e22=b_eg(ji,vec2<i32>(1i,1i));let _e23=b_eb(_e22);let jo=(jj*jj)*(vec2(3f)-(2f*jj));let jp=(6f*jj)*(vec2(1f)-jj);let jq=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),jo.x);let jr=mix(jq.x,jq.y,jo.y);let js=jp*vec2f(mix(_e13-_e8,_e23-_e18,jo.y),jq.y-jq.x);let jt=jf*jf;let ju=vec2(1f)/(vec2(1f)+(.13461539f*jt));let jv=vec2(1f)/(vec2(1f)+(.41666666f*jt));return vec3f(.5f+(((jr-.5f)*ju.x)*ju.y),(js*jv)*ju.yx);}
fn b_kt(jx:vec2f,jy:f32,jz:vec2f,ka:vec2f)->vec3f{var ks:vec3f;let kf=ka/vec2(jy);let kg=kf*vec2f(1.65f,.23f);let kh=jz*kg;let _e16=b_ep(.5f*max(kh.x,kh.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_jw(jx*kg,kh);ks=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let kk=jz*(2.7f*kf);let _e41=b_ep(.5f*max(kk.x,kk.y));if(_e41>0f){let _e47=b_jw(jx*(2.7f*kf),kk);let _e48=ks;ks=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let kn=kf*vec2f(13f,4f);let ko=jz*kn;let _e69=b_ep(max(ko.x,ko.y));if(_e69>0f){let kq=(jx*kn)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_jw(kq,ko);let _e80=ks;ks=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=ks;return _e93;}
fn b_lz(ku:vec2f,kv:vec2f,kw:f32,kx:f32,ky:f32,kz:vec2f)->vec3f{var ly:vec3f=vec3(0f);let lg=kx*(1f-(.92f*ky));let lh=kz/vec2f(.36f,.48f);let li=mix(vec2f(42f,290f),vec2f(225f,38f),lg)*lh;let lj=kv*li;let _e29=b_ep(.85f*max(lj.x,lj.y));if(_e29>0f){let _e36=b_jw(ku*li,lj);let _e42=b_ep(1.6f*max(lj.x,lj.y));let ln=_e36.x-.5f;let lo=mix(ln,(.19f-abs(ln))*1.4f,.55f*_e42);let lp=mix(1f,1.35f*clamp(-(ln)*6f,-1f,1f),.45f*_e42);let _e66=ly;ly=_e66+(_e29*vec3f(lo,(_e36.y*lp)*mix(.3f,.82f,lg),(_e36.z*lp)*mix(.72f,.26f,lg)));}
let lq=mix(vec2f(175f,620f),vec2f(620f,230f),lg)*lh;let lr=kv*lq;let _e96=b_ep(.95f*max(lr.x,lr.y));let ls=_e96*(1f-smoothstep(.00035f,.0014f,kw));if(ls>0f){let _e110=b_jw((ku*lq)+vec2f(7.3f,13.1f),lr);let _e111=ly;ly=_e111+(ls*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let lu=mix(vec2f(460f,1420f),vec2f(1480f,520f),lg)*lh;let lv=kv*lu;let _e140=b_ep(.95f*max(lv.x,lv.y));let lw=_e140*(1f-smoothstep(.00018f,.00072f,kw));if(lw>0f){let _e154=b_jw((ku*lu)+vec2f(-19.4f,27.8f),lv);let _e155=ly;ly=_e155+(lw*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,lg),_e154.z*mix(1.2f,.48f,lg)));}
let _e174=ly;return _e174;}
fn b_mo(ma:vec3f,mb:vec3f,mc:vec3f,md:f32)->f32{let mi=saturate(dot(ma,mc));let mj=saturate(dot(ma,mb));let mk=max(0f,dot(mb,mc)-(mi*mj));let ml=(.36f*md)*md;let mm=1f-((.5f*ml)/(ml+.33f));let mn=(.45f*ml)/(ml+.09f);return mm+((mn*mk)/max(.22f,max(mi,mj)));}
fn b_mv(mp:f32,mq:f32)->f32{let mt=1f/max(mp,.18f);let mu=max(1f-(mq*mq),.0001f);return((2f+mt)*pow(mu,.5f*mt))/6.2831855f;}
fn b_oa(mw:vec2f,mx:vec2f,my:f32,mz:vec2f)->vec3f{let ne=vec2f(11f,14f)*(mz/vec2f(.36f,.48f));let nf=max(mx.x*ne.x,mx.y*ne.y);let _e21=b_ep(nf*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let ni=mw*ne;let nj=floor(ni);let _e34=b_eb(nj+vec2f(89.2f,23.4f));let nk=smoothstep(.68f,.82f,_e34);if(nk<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_eb(nj+vec2f(17.3f,41.9f));let _e54=b_eb(nj+vec2f(53.1f,11.7f));let nn=((ni-nj)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let no=dot(nn,nn);if(no>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let np=sqrt(no);let nq=atan2(nn.y,nn.x);let nr=_e49*6.2831855f;let ns=((1f+(.18f*cos((5f*nq)+nr)))+(.12f*sin((9f*nq)-nr)))+(.1f*clamp(my,-.5f,.5f));let nt=(.16f+(.13f*_e54))*ns;let nu=max(nf*.95f,nt*.22f);let nv=1f-smoothstep(nt-nu,nt+(.4f*nu),np);let nw=smoothstep(nt*.55f,nt*.88f,np)*nv;let nx=nv*((.72f+(.35f*nw))+(.22f*clamp(my,-.4f,.4f)));let ny=nn/vec2(max(np,.02f));let nz=((nw*(1f-smoothstep(nt*.84f,nt+(.35f*nu),np)))*nk)*_e21;return vec3f(mix(.038f,saturate(nx)*nk,_e21),ny.x*nz,ny.y*nz);}
fn b_ot(ob:vec4f,oc:f32,od:vec4f,oe:f32,of_:vec2f,og:vec2f,oh:f32)->vec3f{var os:vec3f=vec3(0f);let _e16=b_em(vec2f(dot(og,vec2f(.72f,-.54f)),(oh*.65f)+4.3f));let _e26=b_em(vec2f(dot(og,vec2f(-.48f,.86f))+13.7f,oh*1.35f));let or=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(or<=.005f){return vec3(0f);}
if(oc<1f){let _e46=b_oa(ob.xy,od.xy,oe,of_);os=_e46;}
if(oc>0f){let _e49=os;let _e52=b_oa(ob.zw,od.zw,oe,of_);os=mix(_e49,_e52,oc);}
let _e54=os;return _e54*or;}
fn b_qy(ou:f32,ov:f32,ow:f32,ox:f32,oy:f32,oz:f32,pa:f32,pb:f32,pc:f32,pd:f32,pe:f32,pf:vec2f,pg:f32,ph:vec2f)->Baf{var qv:bool;var qw:bool;var qx:bool;let pw=clamp(pe,0f,1f);let px=smoothstep(-.42f,.65f,-(ox));let py=(smoothstep(.1f,.82f,ox)*smoothstep(.45f,2.8f,ou))*pc;let pz=smoothstep(.12f,.7f,ow);let qa=smoothstep(.018f,.095f,ov);let qb=qa*(1f-smoothstep(.2f,(2.6f+ov)+(1.5f*pw),ou));if(qb<=0f){qv=pb<=.001f;}else{qv=false;}
let _e52=qv;if _e52{qw=ou>.36f;}else{qw=false;}
let _e58=qw;if _e58{qx=py<=.01f;}else{qx=false;}
let _e64=qx;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let qc=vec2f(dot(pf,vec2f(.76f,-.65f)),pg)*4.4f;let _e84=b_ev(qc,ph*4.4f);let qe=vec2f(dot(pf,vec2f(-.55f,.83f))+3.7f,pg)*14f;let _e96=b_ev(qe,ph*14f);let _e113=b_ev(vec2f(dot(pf,vec2f(.82f,.57f))*12f,pg*1.15f),vec2f(ph.x*12f,ph.y*1.15f));let qh=clamp(((.46f*px)+(.86f*pz))+(.8f*pw),0f,1f);let qi=((((_e84+(.24f*(_e96-.5f)))+(.34f*oz))+(.32f*(1f-pa)))+(.2f*pd))+(.42f*pw);let qj=smoothstep(.32f,.78f,qi);let qk=clamp((((qb*qh)*pc)*qj)*(((.44f+(.38f*(1f-oy)))+(.36f*pz))+(.48f*pw)),0f,.84f);let ql=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pz),0f,1f));let qm=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,ov);let qn=clamp((((.62f*pb)*(.5f+(.5f*_e113)))+((((qb*(1f-pa))*.28f)*qm)*(.55f+(.45f*px))))+((((qa*px)*.14f)*qm)*(1f-smoothstep(1.2f,6f,ou))),0f,.56f);let qo=(.23f+(.12f*_e84))+(.16f*pw);let qp=smoothstep(.015f,.085f,ov)*(1f-smoothstep(.01f,qo,ou));let qq=(smoothstep(.01f,.1f,ov)*(1f-smoothstep(.12f,(.85f+ov)+(.5f*pw),ou)))*saturate(((.65f+oz)+(1f-oy))+(.45f*pw));let qr=clamp(max(qq,max(.76f*qp,.52f*qn)),0f,1f);let qs=vec3(1f)+((py*((.09f*smoothstep(.35f,.85f,_e84))*(1f-oz)))*vec3f(1.05f,1f,.92f));let qt=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qp);let qu=vec3(1f-(.4f*qn));return Baf((qs*qt)*qu,ql,qk,qr,qn);}
fn b_rd(qz:f32,ra:f32)->f32{return 1f-pow(1f-qz,(4f*ra)*ra);}
fn b_si(re:vec3f,rf:f32,rg:f32,rh:f32,ri:f32,rj:f32,rk:f32,rl:vec4f,rm:f32)->vec4f{var sg:vec3f;var sh:f32;sg=re;sh=rk;if(rj>0f){let rw=saturate(-2.4f*rf)*rj;let rx=saturate(2.8f*rf)*rj;let ry=dot(re,vec3f(.3f,.6f,.1f));let rz=(rw*smoothstep(.94f,.3f,rg))*ri;let sa=vec3f(.3f,.135f,.055f)*clamp((ry*3.4f)+.26f,.3f,1.45f);let _e43=sg;sg=mix(_e43,sa,.54f*rz);let sb=clamp(rl.w,0f,1f);let sc=1f-(.55f*clamp(rm,0f,1f));let sd=clamp(((sb*rz)*sc)*1.15f,0f,.92f);let _e65=sg;sg=mix(_e65,rl.xyz,sd);let _e68=sh;let _e69=sh;sh=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*sd);let _e78=sg;sg=_e78*(vec3(1f)-(rw*vec3f(.11f,.2f,.28f)));let se=1f+(.45f*clamp(rm,0f,1f));let sf=(vec3(ry*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=sg;sg=mix(_e108,sf,clamp((.28f*se)*rx,0f,.52f));let _e116=sh;sh=mix(_e116,clamp(.9f+(.06f*clamp(rm,0f,1f)),.9f,.97f),rx);let _e128=sg;sg=_e128*(1f+((rj*ri)*clamp(.2f*rh,-.18f,.22f)));}
let _e139=sg;let _e140=sh;return vec4f(_e139,_e140);}
fn b_td(sj:f32,sk:f32,sl:f32,sm:f32,sn:f32,so:f32,sp:f32,sq:f32,sr:f32)->f32{let tb=saturate(-1.85f*sj);let tc=sm+(sn*(((tb*(.5f+(.5f*so)))-(1.4f*sj))+(.36f*sl)));return saturate((mix(tc,sk,sp)+((.55f*sn)*sq))-(.28f*sr));}
fn b_tm(te:f32,tf:f32,tg:f32,th:f32)->f32{let _e6=b_fs(te,tf,tg);return(1.8f*th)*_e6;}
fn b_tp(tn:f32)->f32{return smoothstep(.14f,.24f,tn);}
fn b_tw(tq:f32,tr:f32,ts:f32)->f32{let _e3=b_tp(ts);return(_e3*smoothstep(.025f,.065f,tq))*smoothstep(.005f,.01f,tr);}
fn b_tz(tx:f32)->f32{return max(4f*tx,.005f);}
fn b_ug(ua:f32,ub:vec2f,uc:f32)->f32{return log2(max(((.75f*ua)*uc)/min(ub.x,ub.y),1f));}
fn b_ul(uh:f32,ui:f32)->f32{return uh/max(.0066f,.45f*ui);}
fn b_vd(um:f32,un:f32,uo:f32,up:f32,uq:f32,ur:f32,us:f32)->f32{let va=min(uq,.085f)*smoothstep(.015f,.11f,up);let vb=smoothstep(.6f,2f,un/max(uo,.000001f));let vc=mix(1f-smoothstep(3.5f,8f,um),vb,us);let _e30=b_ep(uo/max(.0001f,.84f*va));return(vc*_e30)*smoothstep(.32f,.88f,ur);}
fn b_vm(ve:f32,vf:f32,vg:f32,vh:f32)->f32{return mix(vg,vh,ve/max(ve-vf,.000001f));}
fn b_vw(vn:f32,vo:f32,vp:f32,vq:f32)->f32{let vv=(vn-vo)-(vp*vq);return smoothstep(.025f,.12f+(vp*.13f),vv);}
fn b_wg(vx:f32,vy:f32,vz:f32,wa:f32)->f32{let wf=((vx*vy)*smoothstep(0f,.22f,vz))*wa;return 1f-(.72f*wf);}
fn b_wl(wh:vec3f)->vec2f{var wk:u32;let wj=bitcast<vec3<u32>>(vec3<i32>(wh));wk=(((wj.x*2654435769u)+(wj.y*2246822507u))+(wj.z*3266489909u))+1757159915u;let _e17=wk;let _e18=wk;wk=(_e17^(_e18>>16u))*2146121005u;let _e24=wk;let _e25=wk;wk=(_e24^(_e25>>15u))*2221713035u;let _e31=wk;let _e32=wk;wk=_e31^(_e32>>16u);let _e36=wk;let _e40=wk;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_wo(wm:vec2f)->f32{return fract((wm.x*91.6875f)+(wm.y*13.875f));}
fn b_xn(wp:vec3f,wq:vec3f,wr:bool)->Bal{var xc:f32=4096f;var xd:f32=4096f;var xe:vec3f=vec3(0f);var xf:vec3f=vec3(0f);var xg:f32=0f;var xh:i32=-1i;var xi:i32;var xj:i32;var xk:vec3f;var xl:f32;var xm:f32;let wv=vec3<i32>(floor(wp));loop{let _e19=xh;if(_e19<=1i){}else{break;}
{xi=-1i;loop{let _e24=xi;if(_e24<=1i){}else{break;}
{xj=-1i;loop{let _e29=xj;if(_e29<=1i){}else{break;}
{let _e32=xj;let _e33=xi;let _e34=xh;let ww=vec3f(wv+vec3<i32>(_e32,_e33,_e34));xk=vec3f();xl=f32();xm=f32();if wr{let _e44=b_wl(ww);xk=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xl=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_wo(_e44);xm=_e65;}else{let _e73=b_eb(ww.xy+(vec2f(37f,17f)*ww.z));let _e85=b_eb((ww.xy+(vec2f(11f,29f)*ww.z))+vec2f(53.1f,91.7f));xk=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xl=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xm=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xk;let xa=(((ww+vec3(.15f))+(.7f*_e111))-wp)*wq;let _e118=xl;let _e119=xl;let xb=dot(xa,xa)/(_e118*_e119);let _e122=xc;if(xb<_e122){let _e124=xc;xd=_e124;let _e125=xe;xf=_e125;xc=xb;xe=xa;let _e126=xm;xg=_e126;}else{let _e127=xd;if(xb<_e127){xd=xb;xf=xa;}
}
}
continuing{let _e130=xj;xj=_e130+1i;}
}
}
continuing{let _e133=xi;xi=_e133+1i;}
}
}
continuing{let _e136=xh;xh=_e136+1i;}
}
let _e138=xd;let _e140=xc;let _e145=xf;let _e146=xe;let _e152=xg;let _e154=xe.z;let _e159=xf;let _e160=xe;let _e161=xf;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(wq.z,.001f),_e159,_e160-_e161);}
fn b_xs(xo:f32,xp:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xo))*(1f-smoothstep(0f,.35f,xp)));}
fn b_xx(xt:f32,xu:f32)->f32{return smoothstep(.012f,.032f,xt)*(1f-(.8f*xu));}
fn b_xz()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let xy=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(xy+_e23));}
fn b_yo(ya:vec3f,yb:vec3f,yc:f32,yd:f32,ye:f32,yf:f32)->Bch{let ym=normalize(yb.yz);let _e9=b_hd(yd,ye);let _e10=b_jd(ym,yb.x,yc,_e9,yf);let _e11=dpdx(ya);let _e12=dpdy(ya);let _e13=dpdx(yb);let _e14=dpdy(yb);let _e15=dpdx(ym);let _e16=dpdy(ym);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,ye);}
fn b_yt(yp:f32,yq:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gj(yp,yq,_e5,_e9,_e13,_e17);return _e18;}
fn b_yx(yu:f32)->f32{var yw:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;yw=_e26>0f;}else{yw=true;}
let _e30=yw;return select(_e4,mix(_e8,_e12,yu),_e30);}
fn b_za(yy:f32)->f32{return smoothstep(.004f,.015f,yy);}
fn b_zf(zb:f32,zc:f32)->f32{let _e5=u.an.x;let _e6=b_xz();let _e8=b_tw(zb,_e5,zc*_e6);return _e8;}
fn b_zg()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zn(zh:f32,zi:f32,zj:f32)->f32{let _e6=u.bf.w;let _e7=b_fj(zh,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_zg();let _e23=b_tm(_e7,_e11,zi,_e15*(1f+(_e16*(1f-zj))));return _e23;}
fn b_zy(zo:vec4f,zp:f32,zq:i32,zr:f32)->f32{var zx:f32=0f;let _e4=b_hg(zo);if(zp<1f){let _e12=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.xy,zr);zx=_e12.z;}
if(zp>0f){let _e16=zx;let _e20=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.zw,zr);zx=mix(_e16,_e20.z,zp);}
let _e23=zx;return _e23-.5019608f;}
fn b_aar(zz:vec4f,aaa:vec4f,aab:f32,aac:i32,aad:f32,aae:f32)->f32{var aao:f32;var aap:f32=0f;var aaq:i32=1i;let _e7=b_zy(zz,aab,aac,aad);aao=.49803922f-_e7;loop{let _e14=aap;if(_e14<1f){}else{break;}
{let _e17=aaq;let aam=min(1f,f32(_e17)*aae);let _e25=b_zy(zz-(aam*aaa),aab,aac,aad);let aan=(.49803922f-aam)-_e25;if(aan<=0f){let _e29=aao;let _e30=aap;let _e31=b_vm(_e29,aan,_e30,aam);aap=_e31;break;}
aao=aan;aap=aam;}
continuing{let _e33=aaq;aaq=_e33+1i;}
}
let _e35=aap;return _e35;}
fn b_abl(aas:vec4f,aat:vec4f,aau:f32,aav:i32,aaw:f32,aax:f32,aay:f32)->f32{var abj:f32=0f;var abk:i32=1i;let abg=.49803922f-aax;loop{let _e13=abk;if(_e13<=3i){}else{break;}
{let _e16=abk;let _e17=abk;let abh=.075f*f32(_e16*_e17);let _e24=b_zy(aas+(abh*aat),aau,aav,aaw);let _e25=abj;let _e26=b_vw(_e24,abg,abh,aay);abj=max(_e25,_e26);}
continuing{let _e29=abk;abk=_e29+1i;}
}
let _e31=abj;return _e31;}
fn b_adz(abm:vec3f,abn:f32,abo:vec3f,abp:vec3f,abq:vec2f,abr:f32,abs_:f32,abt:f32,abu:f32,abv:i32,abw:f32,abx:Bch)->Bdd{var adw:f32=0f;var adx:f32=0f;var ady:bool;let ack=abx.bx;let acl=abx.by;let acm=normalize(abm.yz);let acn=abx.cd;let aco=abx.ce;let acp=abx.cf;let _e21=u.bg;let acq=_e21.xyz-abo;let acr=normalize(acq);let acs=dot(acr,abp);let act=max(abq.x,abq.y);let acu=length(acq);let _e30=b_tw(abn,abu,abs_);let _e36=b_tp(abs_);let _e37=b_vd(acu,abr,act,abn,abu,acs,_e36);let acw=(1f-(_e30*(1f-abt)))*_e37;let _e44=b_ep(act/max(.84f*abu,.0001f));let acx=mix(acw,_e44,_e30);if((abr*max(acw,acx))<=0f){return Bdd(abm,acn,1f);}
let acy=cross(acl,abp);let acz=cross(abp,ack);let ada=dot(ack,acy);let adb=sign(ada)/max(abs(ada),.0000000001f);let adc=vec2f(dot(acr,acy),dot(acr,acz))*((adb*abr)/max(acs,.38f));let add=((aco*adc.x)+(acp*adc.y))*acw;let _e74=b_ey(acm);let adf=1f-smoothstep(2.8f,4.5f,acu);let _e81=b_hd(abu,abx.cg);let _e91=textureDimensions(bark_atlas_a,0i);let adh=max(abq.x/_e81.x,abq.y/_e81.y)*f32(_e91.x);let adi=log2(max(max(1f,abr/.006f),4f*acu));let adj=log2(max(1f,2f*acu));let adk=max(mix(adi,adj,adf),log2(max(1f,adh)));let adl=mix(8f,12f,smoothstep(.012f,.042f,abr));let adm=mix(4f,adl,adf);let adn=1f/adm;if(acw>0f){let _e130=b_aar(acn+(.49803922f*add),add,_e74,abv,adk,adn);adw=_e130;}else{let _e131=b_zy(acn,_e74,abv,adk);adw=.49803922f-_e131;}
let _e133=adw;let adp=select(0f,_e133-.49803922f,acw>0f);let adq=acn-(adp*add);let _e143=u.bh;let adr=_e143.xyz;let ads=dot(abp,adr);if(ads>0f){ady=abw>0f;}else{ady=false;}
let _e155=ady;if _e155{let adt=vec2f(dot(adr,acy),dot(adr,acz))*(adb*abr);let adu=(aco*adt.x)+(acp*adt.y);let _e166=adw;let _e167=b_abl(adq,adu,_e74,abv,adk,_e166,ads);adx=_e167;}
let adv=abm-(((abx.bz*adc.x)+(abx.ca*adc.y))*(adp*acw));let _e178=adx;let _e179=b_wg(abw,acx,ads,_e178);return Bdd(adv,adq,_e179);}
fn b_aee(aea:f32)->f32{let aec=1.1f*aea;if(aec<.1f){return(5f*aec)*aec;}
let aed=max(aec-1f,0f);return(aec-.05f)-((5f*aed)*aed);}
fn b_aej(aef:f32,aeg:f32)->f32{return clamp(((1.1f*aef)-aeg)/.1f,0f,1f);}
fn b_aen(aek:f32)->f32{let aem=clamp(aek,0f,1f);return(((aem*aem)*aem)*(1f-(.5f*aem)))+max(aek-1f,0f);}
fn b_aez(aeo:f32,aep:f32,aeq:f32)->f32{let aeu=max(aeq,.001f);if(aep<.001f){return smoothstep(-1f-aeu,-1f+aeu,aeo)*(1f-smoothstep(1f-aeu,1f+aeu,aeo));}
let aev=aeo+(.5f*aep);let aew=aeo-(.5f*aep);let _e32=b_aen(((aev+1f)+aeu)/(2f*aeu));let _e39=b_aen(((aew+1f)+aeu)/(2f*aeu));let aex=_e32-_e39;let _e47=b_aen(((aev-1f)+aeu)/(2f*aeu));let _e54=b_aen(((aew-1f)+aeu)/(2f*aeu));let aey=_e47-_e54;return((2f*aeu)*(aex-aey))/aep;}
fn b_agz(afa:vec2f,afb:f32,afc:f32,afd:vec2f,afe:vec4f,aff:vec2<i32>)->vec2f{var agv:vec2f=vec2(1f);var agw:i32;var agx:i32;var agy:i32;let afm=.5f*afe.y;let afn=.06f*afe.y;let afo=afm/.8f;let afp=max(1f/max(afe.x,.001f),afn/.3f);let _e24=b_aee(.8f);let afr=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(afn/afp);let afs=vec2(1f-exp(-(afr)));let _e48=b_ep(max(afd.x/min(.5f*afc,afe.y),afd.y/afp));if(_e48<=0f){return afs;}
let afu=vec3f((afa*afc)/vec2(afo),afb/afp);let afv=vec3<i32>(floor(afu));let afw=vec2f(-(afa.y),afa.x);let afx=min(i32(ceil(((.5f*afd.x)/afo)+.8f)),aff.x);let afy=fract(afu.z);let afz=(((.5f*afd.y)/afp)+.15f)+((1.15f*afn)/afp);let aga=vec2<i32>(max(i32(ceil((afy-afz)-.5f)),-(aff.y)),min(i32(floor((afy+afz)-.5f)),aff.y));if(aga.x>aga.y){return afs*(1f-_e48);}
let agb=afc/afo;agw=-(afx);loop{let _e112=agw;if(_e112<=afx){}else{break;}
{agx=-(afx);loop{let _e116=agx;if(_e116<=afx){}else{break;}
{let _e119=agx;let _e120=agw;let agc=vec2f(afv.xy+vec2<i32>(_e119,_e120));if(abs(length(agc+vec2(.5f))-agb)>1.5f){continue;}
agy=aga.x;loop{let _e134=agy;if(_e134<=aga.y){}else{break;}
{let _e138=agy;let agd=vec3f(agc,f32(afv.z+_e138));let _e153=b_eb((agd.xy+(vec2f(29f,13f)*agd.z))+vec2f(3.1f,47.9f));let _e165=b_eb((agd.xy+(vec2f(17f,37f)*agd.z))+vec2f(71.3f,23.7f));let _e173=b_aej(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let agh=agd+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let agi=(agh-afu)*vec3f(afo,afo,afp);let agj=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let agk=dot(agi.xy,afa)/(afm*agj);let agl=sqrt(max(1f-(agk*agk),0f));if(agl<=0f){continue;}
let agm=(afm*agj)*agl;let agn=(afn*agj)*agl;let ago=dot(agi.xy,afw)/agm;let agp=agi.z/agn;let agq=afd.x/agm;let agr=smoothstep(.58f,1f,abs(ago));let ags=1f+(((.21f-agr)*.7f)*(1f-smoothstep(.1f,.7f,agq)));let _e242=b_aez(ago,agq,.065f);let _e248=b_aez(agp/ags,afd.y/(agn*ags),.15f);let agt=_e242*_e248;let _e251=b_aez(ago,agq,.38f);let _e255=b_aez(agp,afd.y/agn,1f);let agu=_e251*_e255;let _e257=agv;agv=_e257*(vec2(1f)-(vec2f(agt,agu)*_e173));}
continuing{let _e265=agy;agy=_e265+1i;}
}
}
continuing{let _e268=agx;agx=_e268+1i;}
}
}
continuing{let _e271=agw;agw=_e271+1i;}
}
let _e273=agv;return mix(afs,vec2(1f)-_e273,_e48);}
fn b_ahj(aha:vec2f,ahb:f32,ahc:f32,ahd:vec2f)->f32{let _e6=u.az;let _e8=b_agz(aha,ahb,ahc,ahd,_e6,b_dw);let ahi=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*ahi;}
fn b_ahu(ahk:vec2f,ahl:f32,ahm:f32,ahn:vec2f)->f32{var ahs:bool;var aht:bool;if false{let _e10=u.az.z;ahs=_e10<=0f;}else{ahs=true;}
let _e14=ahs;if!(_e14){let _e21=u.az.y;aht=_e21<=0f;}else{aht=true;}
let _e25=aht;if _e25{return 0f;}
let _e27=b_ahj(ahk,ahl,ahm,ahn);return _e27;}
fn b_ahz(ahv:f32,ahw:f32)->f32{let _e5=u.bf.w;let _e6=b_fj(ahv,_e5);let _e10=u.an.x;let _e11=b_fs(_e6,_e10,ahw);let _e12=b_zg();return _e11*(1f+_e12);}
fn b_ais(aia:vec2f,aib:f32,aic:f32,aid:f32,aie:vec2f,aif:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_ih(aia,aib,aic,_e14);let _e16=b_ahz(aic,aid);let _e26=textureDimensions(bark_atlas_a,0i);let aip=max(aie.x/_e14.x,aie.y/_e14.y)*f32(_e26.x);let aiq=log2(max(max(1f,_e16/.006f),aip));let _e36=b_ey(aia);let _e40=u.bi.x;let _e42=b_zy(_e15,_e36,i32(_e40),aiq);return(_e16*_e42)-aif;}
fn b_akl(ait:vec3f,aiu:vec3f,aiv:vec3f,aiw:vec3f,aix:vec3f,aiy:vec3f,aiz:vec3f,aja:f32,ajb:vec2f,ajc:f32,ajd:f32,aje:vec2f)->vec3f{var aki:bool;var akj:f32;var akk:u32=0u;let _e14=u.bg;let ajr=normalize(_e14.xyz-aiz);let ajs=dot(aiw,ajr);let ajt=ajr-(aiw*ajs);let aju=length(ajt);if!(aju<.0001f){aki=ajs<=0f;}else{aki=true;}
let _e30=aki;if _e30{return ait;}
let ajv=cross(aiy,aiw);let ajw=cross(aiw,aix);let ajx=dot(aix,ajv);let ajy=sign(ajx)/max(abs(ajx),.0000000001f);let ajz=ajt/vec3(aju);let aka=vec2f(dot(ajz,ajv),dot(ajz,ajw))*ajy;let akb=max((ajb.x+ajb.y)-aja,0f);let _e54=u.ao.z;akj=((_e54*akb)*aju)/max(ajs,.3f);loop{let _e63=akk;if(_e63<2u){}else{break;}
{let _e66=akj;let akc=aka*_e66;let akd=(ait-(akc.x*aiu))-(akc.y*aiv);let ake=normalize(akd.yz);let _e78=b_ahu(ake,akd.x,ajc,aje);let _e79=b_ais(ake,akd.x,ajc,ajd,aje,_e78);let akg=max((ajb.x+ajb.y)-_e79,0f);let _e86=akj;let _e90=u.ao.z;akj=mix(_e86,((_e90*akg)*aju)/max(ajs,.3f),.5f);}
continuing{let _e98=akk;akk=_e98+1u;}
}
let _e101=akj;let akh=aka*_e101;return(ait-(akh.x*aiu))-(akh.y*aiv);}
fn b_akt(akm:f32,akn:f32,ako:f32)->f32{let aks=mix(.15f,1f,smoothstep(1f,2.5f,akm/max(akn,.0001f)));return(ako*aks)*(.32f+(.24f*smoothstep(.01f,.05f,akm)));}
fn b_alh(aku:vec2f,akv:vec2f,akw:vec2f,akx:i32,aky:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ale=f32(_e7.x);let alf=log2(ale)+(.25f*log2(max(dot(akv,akv)*dot(akw,akw),.000000000000000000000001f)));let _e21=b_tz(0f);let _e22=b_ug(_e21,aky,ale);let alg=max(_e22,alf);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,aku,alg);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_amd(ali:vec2f,alj:vec2f)->vec4f{var amc:vec4f;let alm=vec2f(830f,510f);let _e7=b_jw(ali*alm,alj*alm);let alo=_e7.x-.5f;let alp=vec2f(1460f,215f);let alq=alj*alp;let _e21=b_jw((ali*alp)+(vec2f(.58f,.09f)*alo),alq);let _e25=b_ep(max(alq.x,alq.y));let alt=_e25*(_e21.x-.5f);let _e37=b_ep(max(alj.x*alm.x,alj.y*alm.y));let alv=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);amc=vec4f((.78f*alt)+((.72f*alo)*_e37),alv,0f);let alw=vec2f(1930f,2990f);let alx=alj*alw;let _e67=b_ep(max(alx.x,alx.y));if(_e67>0f){let alz=vec2f(.72f*alo,.85f*alt);let _e81=b_jw(((ali*alw)+alz)+vec2f(37.1f,16.3f),alx);let amb=smoothstep(.68f,.95f,_e81.x);let _e86=amc;amc=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*amb));}
let _e102=amc;return _e102;}
fn b_ana(ame:vec2f,amf:f32,amg:f32,amh:vec2f,ami:f32)->vec4f{var amz:vec4f=vec4(0f);let amo=ame*amg;let _e17=b_ev(vec2f(dot(amo,vec2f(319f,248f)),amf*81f),amh*vec2f(405f,81f));let amp=_e17-.5f;if(ami<1f){let _e27=b_amd(vec2f(amo.x,amf),amh);amz=_e27*vec4f(1f,-(ame.y),1f,1f);}
if(ami>0f){let _e43=b_amd(vec2f(amo.y,amf)+vec2f(.031f,.113f),amh);let _e44=amz;amz=mix(_e44,_e43*vec4f(1f,ame.x,1f,1f),ami);}
let amr=amf*37f;let _e57=b_eb(vec2f(floor(amr),17f));let amt=dot(ame,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let amu=(fract(amr)-(.23f+(.54f*_e57)))+(.032f*amt);let _e78=amz.x;let amv=(amu*38f)+(.46f*_e78);let _e88=b_ep(amh.y*1600f);let _e91=amz.x;let amw=(smoothstep(-.32f,.84f,amt)*_e88)*smoothstep(-.5f,.1f,amp+_e91);let amx=1f-smoothstep(0f,1f,abs(amv));let amy=1f-smoothstep(0f,1f,abs(amv-.85f));let _e111=amz;return _e111+vec4f((.56f*amp)+(amw*((.39f*amy)-(.57f*amx))),0f,(amw*.18f)*(amx-amy),0f);}
fn b_aqn(anb:vec3f,anc:Bdd,and:f32,ane:Bch,anf:vec3f,ang:f32,anh:f32,ani:i32,anj:vec2f,ank:vec3f,anl:f32,anm:f32,ann:f32,ano:f32,anp:f32)->Bcm{var aqe:vec4f=vec4(0f);var aqf:vec4f=vec4(0f);var aqg:vec4f=vec4(0f);var aqh:vec2f;var aqi:vec2f=vec2(0f);var aqj:vec3f;var aqk:vec3f=vec3(0f);var aql:vec3f=vec3(0f);var aqm:vec2f;let aof=normalize(anb.yz);let aog=anc.db;let _e18=b_ey(aof);let aoi=vec2f(-(aof.y),aof.x);let aoj=vec2f(dot(ane.cb,aoi),dot(ane.cc,aoi));let aok=vec2f(ane.bz.x,ane.ca.x);let aol=((ane.bx*aok.y)-(ane.by*aok.x))*sign((aoj.x*aok.y)-(aoj.y*aok.x));let aom=ane.ce;let aon=ane.cf;let aoo=(ane.bx*aok.x)+(ane.by*aok.y);let aop=max(length(ane.bx),length(ane.by));let aoq=smoothstep(.0005f,.002f,aop);let aor=1f-(.82f*aoq);let aos=max(length(ane.cb),length(ane.cc));let aot=1f-smoothstep(.24f,.85f,aos);let _e81=textureDimensions(bark_atlas_b);let aou=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(aot<=0f){let aov=textureLoad(bark_atlas_b,vec2(0i),aou);return Bcm(anf,0f,1f,vec4f(aov.xy,0f,0f));}
let _e114=b_hg(aog);let _e115=b_hg(aom);let _e116=b_hg(aon);if(_e18<1f){let _e124=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqe=_e124;let _e130=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqg=_e130;}
if(_e18>0f){let _e138=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqf=_e138;let _e139=aqg;let _e145=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqg=mix(_e139,_e145,_e18);}
if(aot<1f){let _e152=textureLoad(bark_atlas_b,vec2(0i),aou);let _e153=aqg;aqg=mix(_e152,_e153,aot);}
let _e156=aqe;let _e157=aqf;let apa=mix(_e156,_e157,_e18);let _e159=b_za(and);let apc=mix((.45f*aot)*(1f-aoq),1f,_e159);let _e168=b_fj(and,anp);let _e169=b_fe(_e168,ano);let apd=(aot*_e159)*_e169;let ape=apa.z-.5019608f;let _e176=aqe.x;let _e181=aqf.x;let apf=vec2f(mix(-(aof.y)*(_e176-.5019608f),aof.x*(_e181-.5019608f),_e18),apa.y-.5019608f)*2.007874f;let apg=aol-(anf*dot(anf,aol));let aph=apg*inverseSqrt(max(dot(apg,apg),.000000000000000000000001f));let api=cross(anf,aph);let apj=api*sign(dot(api,aoo));let apk=sqrt(max(.02f,1f-dot(apf,apf)));let apl=smoothstep(0f,.002f,ang);let _e212=b_hd(ang,ane.cg);let _e215=u.bg;let apn=abs(dot(anf,normalize(_e215.xyz-ank)));let apo=mix(.18f,1f,smoothstep(.1f,.58f,apn));let app=mix(.32f,1f,smoothstep(.1f,.54f,apn));let _e233=b_akt(and,ano,apc);let apq=max(apd,aot*_e233)*mix(.32f,anh,apl);aqh=apf*(apq*apo);if(anm>0f){let _e245=b_ul(ann,ang);let apr=(anm*aot)*max(_e245-apq,0f);if(_e18<1f){let _e258=b_alh(_e114.xy,aom.xy,aon.xy,ani,_e212);aqi=_e258*vec2f(-(aof.y),1f);}
if(_e18>0f){let _e266=aqi;let _e270=b_alh(_e114.zw,aom.zw,aon.zw,ani,_e212);aqi=mix(_e266,_e270*vec2f(aof.x,1f),_e18);}
let _e276=aqh;let _e277=aqi;aqh=_e276+(_e277*apr);}
let _e282=aqh.x;let _e286=aqh.y;aqj=normalize(((anf*apk)+(aph*_e282))+(apj*_e286));let aps=abs(aom)+abs(aon);let apt=max(1.15f*anj.x,.00001f);let _e308=b_ep(aop/apt);let apu=(((anj.y*aot)*apc)*smoothstep(0f,.001f,anj.x))*_e308;if(apu>0f){if(_e18<1f){let _e319=b_kt(aog.xy,apt,aps.xy,_e212);aqk=_e319*vec3f(1f,-(aof.y),1f);}
if(_e18>0f){let _e330=b_kt(aog.zw,apt,aps.zw,_e212);let apv=_e330*vec3f(1f,aof.x,1f);let _e336=aqk;aqk=mix(_e336,apv,_e18);}
let _e338=aqk;aqk=_e338*apu;let _e341=aqg.z;let _e343=aqk.x;aqg.z=_e341+(.28f*_e343);let _e347=aqj;let _e349=aqk.y;let _e352=aqk.z;aqj=normalize(_e347-(.3f*((aph*_e349)+(apj*_e352))));}
let _e361=u.bg;let apw=length(_e361.xyz-ank);let apx=((((1f-smoothstep(1.4f,2.35f,apw))*(1f-smoothstep(.0007f,.0016f,aop)))*smoothstep(.18f,.55f,apn))*aot)*apc;if(apx>0f){if(_e18<1f){let _e391=b_lz(aog.xy,aps.xy,aop,apl,anl,_e212);aql=_e391*vec3f(1f,-(aof.y),1f);}
if(_e18>0f){let _e402=b_lz(aog.zw,aps.zw,aop,apl,anl,_e212);let apy=_e402*vec3f(1f,aof.x,1f);let _e408=aql;aql=mix(_e408,apy,_e18);}
let apz=smoothstep(.004f,.02f,ang);let aqa=((apx*mix(.24f,.56f,apd))*mix(.32f,1f,apz))*(1f-(.44f*anl));let _e427=aqg.z;let _e431=aql.x;aqg.z=_e427+((.42f*aqa)*_e431);let _e435=aqg.w;let _e441=aql.x;aqg.w=_e435+((mix(.26f,.64f,apz)*aqa)*_e441);let _e444=aqj;let _e448=aql.y;let _e451=aql.z;aqj=normalize(_e444-((.86f*aqa)*((aph*_e448)+(apj*_e451))));}
let _e459=aqg;aqm=(2f*apc)*(_e459.zw-vec2(.5019608f));let _e470=b_ep(aop*880f);let aqb=((1f-_e159)*aot)*_e470;if(aqb>0f){let aqc=vec2f(and*(length(ane.cb)+length(ane.cc)),abs(aok.x)+abs(aok.y));let _e487=b_ana(aof,anb.x,and,aqc,_e18);let _e488=aqj;aqj=normalize(_e488-((aqb*apo)*((aph*_e487.y)+(apj*_e487.z))));let _e499=aqm.x;aqm.x=_e499+(aqb*(_e487.x+_e487.w));}
let _e505=aqj;let _e513=aqg;let _e516=aqm.x;let _e518=aqm.y;return Bcm(_e505,((ape*apq)*apl)*app,mix(1f,apa.w,apq*app),vec4f(_e513.xy,_e516,_e518*aor));}
fn b_arq(aqo:vec3f,aqp:f32,aqq:Bcm,aqr:Bch,aqs:vec2f,aqt:vec3f,aqu:f32,aqv:f32,aqw:vec4f,aqx:f32)->Bcz{var aro:vec2f=vec2(0f);var arp:bool;let ari=normalize(aqo.yz);if(aqw.z>0f){arp=aqw.y>0f;}else{arp=false;}
let _e24=arp;if _e24{let _e28=b_agz(ari,aqo.x,aqp,aqs,aqw,b_dx);aro=aqw.z*_e28;}
let arj=1f-smoothstep(.24f,.85f,max(length(aqr.cb),length(aqr.cc)));let ark=mix(1f,.89f,aqv*arj)-(.12f*aqq.cl.z);let arl=vec3f(1.16f,1f,.76f)*aqq.cl.z;let _e65=aro.x;let arm=(aqt*max(vec3(.16f),vec3(1f)+arl))*(1f+(aqw.w*_e65));let _e74=aro.y;let arn=(-.03f*aqw.y)*_e74;let _e87=b_ey(ari);return Bcz(aqq,arm,clamp(aqu*ark,.04f,1f),0f,aqq.ck*(1f-(.12f*aqx)),arn,1f,0f,aqr.cd,_e87,abs(aqr.ce)+abs(aqr.cf),0f);}
fn b_ary(arr:f32,ars:f32,art:f32)->f32{let arx=smoothstep(0f,.1f,ars)*(1f-smoothstep(0f,.05f,art));return arr*(1f-arx);}
fn b_asi(arz:f32,asa:f32,asb:f32)->f32{let asf=max(asb,0f);let asg=((.5208f*exp(-1.744f*asf))+((arz*.2839f)*exp(-2.376f*asf)))+((asa*.3891f)*exp(-1.619f*asf));let ash=((.754f*exp(-1.62f*asf))+((arz*.5795f)*exp(-2.34f*asf)))+((asa*.3038f)*exp(-1.44f*asf));let _e46=u.bd.x;return mix(asg,ash,_e46);}
fn b_asn(asj:f32,ask:f32)->f32{return select(asj,asj+(.5f*ask),b_dv);}
fn b_ass(aso:f32,asp:f32)->f32{return aso*asp;}
fn b_asv(ast:f32)->f32{let _e8=b_eb(vec2f(ast*53f,(ast*131f)+11f));return _e8;}
fn b_ath(asw:f32,asx:f32,asy:f32,asz:f32)->f32{let ate=asx-asw;let atf=sqrt(max((asz*asz)-((.6f*ate)*ate),0f))/ate;if(atf<.001f){return smoothstep(asw,asx,asy);}
let atg=(asy-asw)/ate;let _e22=b_aen(atg+(.5f*atf));let _e26=b_aen(atg-(.5f*atf));return(_e22-_e26)/atf;}
fn b_atz(ati:f32,atj:f32,atk:f32,atl:f32,atm:vec3f,atn:f32,ato:f32)->f32{let _e8=b_ath(atk,atk+atl,ati,atj);let atx=clamp((ati-atk)/(atk+(2f*atl)),0f,1f);let _e21=b_ath(atk+atl,atk+(2.2f*atl),ati,atj);let aty=_e8*(1f-_e21);return(((_e8*atn)+((atm.x*atx)*_e8))+((atm.y*aty)*atn))+(((atm.z*1f)*aty)*smoothstep(0f,.25f,ato));}
fn b_avv(aua:vec2f,aub:f32,auc:f32,aud:f32,aue:vec2f,auf:vec2f,aug:vec4f,auh:vec3f)->Bdj{var avt:f32;var avu:f32;let auq=auh.x;let aur=aug.z;let aus=aug.w;let aut=select(0f,auh.z,b_dv);let _e15=b_asn(aus,aut);let _e17=b_asi(aur,_e15,auh.y);let _e19=b_ass(aug.x,aud);let auw=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return auw;}
let aux=_e19*(1f+max(aug.y,0f));let auy=1f+(3f*aut);let auz=_e19*auy;let ava=max(aue.x,aue.y)/_e19;let avb=1f+max(aug.y,0f);let avc=vec3f((aua*auc)/vec2(auz),aub/aux);let _e71=b_ev(vec2f(dot(avc.xy,vec2f(.9f,-.7f)),avc.z*1.3f),vec2f((aue.x*1.14f)/auz,(aue.y*1.3f)/aux));let _e90=b_ev(vec2f(dot(avc.xy,vec2f(-.6f,1.1f)),avc.z*1.1f),vec2f((aue.x*1.3f)/auz,(aue.y*1.1f)/aux));let avd=vec2f(_e71,_e90);let ave=(avc+vec3f(.9f*(auf-vec2(.5f)),.45f*((auf.x+auf.y)-1f)))+(.55f*vec3f(avd.x-.5f,avd.y-.5f,.5f*(avd.x-avd.y)));let avf=vec3f(auy,auy,avb);let _e123=b_xn(ave,avf,false);let _e125=b_asv(_e123.ah);let avi=(2f*_e125)-1f;let avj=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let avk=1f+(auq*((.4f*avi)+(.75f*avj)));let avl=.2f*max(auh.y,0f);let avm=vec3f(aur,aus,aut);avt=_e123.ag;let _e158=avt;let _e163=b_atz(_e158,ava,avl+.012f,.14f,avm,avk,_e123.ai);avu=_e163;let _e168=u.bd.x;if(_e168>0f){let avn=vec2f(aue.x/auz,aue.y/_e19)*8f;let _e188=b_ev(vec2f(dot(avc.xy,vec2f(.8f,-.6f)),avc.z*avb)*8f,avn);let _e203=b_ev((vec2f(dot(avc.xy,vec2f(-.6f,.8f)),avc.z*avb)*8f)+vec2f(17.3f,29.1f),avn);let _e204=avt;let avq=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_atz(avq,ava,avl+.006f,.06f,avm,avk,_e123.ai);let _e216=avu;let _e220=u.bd.x;avu=mix(_e216,_e215,_e220);let _e222=avt;let _e226=u.bd.x;avt=mix(_e222,avq,_e226);}
let _e228=avt;let avs=clamp(_e228/max(ava,.00001f),0f,1f);let _e235=avu;let _e245=avt;return Bdj(_e235,mix(.5f,_e125,avs),_e125,select(vec3(.5f),ave+(_e123.aj/avf),b_dv),clamp(.5f+(_e245/max(ava,.15f)),.5f,1f));}
fn b_awb(avw:vec3f)->f32{let avy=floor(avw);let _e9=b_eb(avy.xy+(vec2f(37f,17f)*avy.z));let _e21=b_eb((avy.xy+(vec2f(11f,29f)*avy.z))+vec2f(53.1f,91.7f));let _e28=b_asv(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_axe(awc:vec2f,awd:f32,awe:f32,awf:f32,awg:vec2f,awh:vec4f,awi:vec3f)->vec3f{var axb:bool;var axc:bool;var axd:bool;if!(awh.x<=0f){axb=awf<=0f;}else{axb=true;}
let _e16=axb;if!(_e16){axc=awe<=awf;}else{axc=true;}
let _e22=axc;if _e22{return vec3f(.5f,0f,0f);}
let awq=.3f+(.7f*smoothstep(2.5f,20f,awe/awf));let _e41=b_ep(max(awg.x,awg.y)/(awh.x*awq));let aws=smoothstep(1f,2.5f,awe/awf)*smoothstep(0f,.002f,min(awh.x,awf));let awt=awi.z*aws;if(_e41<=0f){let _e56=b_aee(awt);return vec3f(.5f,_e56,0f);}
let awu=(awc*awe)/vec2(awf);let _e65=b_avv(awu,awd,awf,awq,awg,vec2(.5f),awh,awi);let _e69=b_asn(awh.w,awi.z);let _e71=b_asi(awh.z,_e69,awi.y);let awx=mix(.5f,_e65.df,aws*_e41);let awy=(_e65.de-_e71)*_e41;if false{axd=awi.z<=0f;}else{axd=true;}
let _e86=axd;if _e86{return vec3f(awx,0f,awy);}
let _e90=b_awb(_e65.dh);let _e91=b_aej(awt,_e90);let _e93=b_aej(awt,_e65.dg);let axa=mix(_e91,_e93,_e65.di);let _e96=b_aee(awt);return vec3f(awx,mix(_e96,axa,_e41),awy);}
fn b_axl(axf:vec3f,axg:vec3f)->vec3f{let _e4=u.ba;let axj=mix(axf,_e4.xyz,axg.z);let _e11=u.az.w;let axk=axj*(1f+(_e11*axg.y));let _e19=u.ay;return mix(axk,_e19.xyz,axg.x);}
fn b_ayq(axm:f32,axn:f32,axo:vec3f,axp:f32,axq:f32,axr:f32,axs:f32,axt:f32,axu:f32,axv:f32,axw:vec2f,axx:f32,axy:vec2f,axz:f32)->Baf{var ayp:Baf;let _e16=u.bh;let ayo=dot(axo,_e16.xyz);let _e20=b_qy(axm,axn,axo.y,ayo,axp,axq,axr,axs,axt,axu,axv,axw,axx,axy);ayp=_e20;let _e24=ayp.ac;let _e25=b_rd(_e24,axz);ayp.ac=_e25;let _e26=ayp;return _e26;}
fn b_azf(ayr:Bcm,ays:f32,ayt:f32,ayu:f32,ayv:f32,ayw:f32,ayx:f32)->f32{let _e12=b_td(ayr.cj,ayr.cl.x,ayr.cl.z,ays,ayt,ayu,ayv,ayw,ayx);return _e12;}
fn b_azn(azg:Bcz,azh:Bcz,azi:f32)->Bcz{let azm=Bcm(normalize(mix(azg.cn.ci,azh.cn.ci,azi)),mix(azg.cn.cj,azh.cn.cj,azi),mix(azg.cn.ck,azh.cn.ck,azi),mix(azg.cn.cl,azh.cn.cl,azi));return Bcz(azm,mix(azg.co,azh.co,azi),mix(azg.cp,azh.cp,azi),mix(azg.cq,azh.cq,azi),mix(azg.cr,azh.cr,azi),mix(azg.cs,azh.cs,azi),mix(azg.ct,azh.ct,azi),mix(azg.cu,azh.cu,azi),mix(azg.cv,azh.cv,azi),mix(azg.cw,azh.cw,azi),mix(azg.cx,azh.cx,azi),mix(azg.cy,azh.cy,azi));}
fn b_bcy(azo:Bbw,azp:Bch,azq:vec2f,azr:f32)->Bcz{var bcg:f32=1f;var bch:bool;var bci:Bdd;var bcj:vec3f;var bck:bool;var bcl:bool;var bcm:bool;var bcn:Bcm;var bco:Bcz;var bcp:f32=0f;var bcq:vec2f=vec2(0f);var bcr:bool;var bcs:bool;var bct:vec3f;var bcu:f32;var bcv:f32;var bcw:f32;var bcx:f32;let azw=normalize(azo.br);let azx=azo.bu.x;let azy=normalize(azo.bt.yz);let azz=azy*azx;let baa=azp.bx;let bab=azp.by;let bac=azp.bz;let bad=azp.ca;let _e19=u.ap.x;let bae=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bch=_e35>0f;}else{bch=false;}
let _e39=bch;if _e39{let _e51=b_ev(vec2f(dot(azz,vec2f(.8f,.6f)),azo.bt.x)/vec2(bae),azq/vec2(bae));let _e52=bcg;let _e56=u.ap.y;bcg=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_yt(azx,max(azo.bu.y,0f));let _e68=b_yx(_e67);let _e71=u.am;let _e75=u.av;let bai=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(azx,_e81);let _e85=u.au;let bak=mix(bai,_e85.xyz,_e82);let _e88=b_za(azx);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e97=u.bf.w;let _e98=b_fj(azx,_e97);let _e102=u.an.x;let ban=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zf(azx,_e68);let _e110=b_zn(azx,_e68,_e109);let bap=_e88*_e110;let baq=max(azo.bs.y,0f);let bar=azr*smoothstep(1.8f,3.5f,baq/max(azx,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bas=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let bat=saturate(bas+_e146);let _e151=b_xz();let _e158=u.an.x;let _e162=u.bi.x;let _e167=u.ao.y;let _e168=b_adz(azo.bt,azx,azo.bs,azw,azq,bap,_e68*_e151,azo.bv.z,_e158,i32(_e162),_e167,azp);bci=_e168;let _e171=bci.da;bcj=mix(_e171,azo.bt,bat*.9f);let _e179=u.bg;let bau=distance(_e179.xyz,azo.bs);if b_dv{bck=_e88>0f;}else{bck=false;}
let _e189=bck;if _e189{bcl=bas>0f;}else{bcl=false;}
let _e195=bcl;if _e195{let _e201=u.ao.z;bcm=_e201>0f;}else{bcm=false;}
let _e205=bcm;if _e205{let _e208=u.bg;let bav=dot(azw,normalize(_e208.xyz-azo.bs));let baw=max(azq.x,azq.y);let _e220=u.az.y;let _e227=u.ao.z;let bax=((.03f*_e220)*bas)*_e227;let _e237=b_ep(baw/max(bax,.00000001f));let bay=(((1f-smoothstep(3f,8f,bau))*_e237)*smoothstep(.24f,.65f,bav))*ban;if(bay>0f){let _e246=bcj;let baz=normalize(_e246.yz);let _e250=bcj.x;let _e251=b_ahu(baz,_e250,azx,azq);if(_e251>0f){let _e255=bcj.x;let _e257=b_ais(baz,_e255,azx,_e68,azq,0f);let _e258=bcj;let _e263=b_akl(_e258,bac,bad,azw,baa,bab,azo.bs,_e257-_e251,vec2f(_e257,0f),azx,_e68,azq);let _e264=bcj;bcj=mix(_e264,_e263,bay);}
}
}
let _e267=bci;let _e271=u.an.x;let _e278=u.bi.x;let _e282=u.be;let _e290=u.an.x;let _e294=u.bf.w;let _e295=b_aqn(azo.bt,_e267,azx,azp,azw,_e88*_e271,mix(.32f,_e93,_e88),i32(_e278),_e282.xy,azo.bs,mix(1f,bat,_e88),_e109,bap,_e290,_e294);bcn=_e295;if(_e88<1f){let _e301=bcn;let _e302=bcg;let _e307=u.am.w;let _e310=u.az;let _e311=b_arq(azo.bt,azx,_e301,azp,azq,bak*_e302,_e307,_e82,_e310,azr);bco=_e311;if(_e88<=0f){let _e314=bco;return _e314;}
}
let _e315=bcj;let bbd=normalize(_e315.yz);let _e321=u.az.y;let bbe=((.05f*_e321)*bas)*smoothstep(.55f,1.2f,bau);let bbf=max(azq,vec2(bbe));let _e336=u.bc.x;let _e340=u.bc.y;let _e344=u.ba.w;let _e345=bcp;let _e346=b_ary(_e340,_e344,_e345);let _e349=u.bc;let bbg=vec4f(_e336,_e346,_e349.zw);let _e353=bcj.x;let _e357=u.an.x;let _e360=u.ao;let _e365=u.ba.w;let _e367=b_axe(bbd,_e353,azx,_e357,bbf,bbg,vec3f(_e360.xw,_e365));if b_dv{let _e377=u.az.z;bcr=_e377>0f;}else{bcr=false;}
let _e381=bcr;if _e381{let _e387=u.az.y;bcs=_e387>0f;}else{bcs=false;}
let _e391=bcs;if _e391{let _e395=u.az.z;let _e397=bcj.x;let _e400=u.az;let _e402=b_agz(bbd,_e397,azx,bbf,_e400,b_dx);bcq=_e395*_e402;}
let _e406=bcn.cl.y;let _e410=u.ay.w;let bbi=_e406*_e410;let _e413=bcq.x;let _e416=b_axl(bak,vec3f(bbi,_e413,_e367.y));bct=_e416;let _e419=bcn.cj;let bbj=max(_e419,0f);let _e423=bcn.cj;let bbk=max(-(_e423),0f);let _e427=bct;let bbl=dot(_e427,vec3f(.2126f,.7152f,.0722f));let _e434=bct;let _e438=u.as_;let bbm=(vec3(bbl)-_e434)+_e438.xyz;let _e443=u.bh;let bbn=smoothstep(-.45f,.65f,-(dot(azw,_e443.xyz)));let _e452=u.bh;let bbo=saturate(.5f-(.5f*dot(azw,_e452.xyz)));let bbp=bbo*mix(.55f,1f,1f-smoothstep(0f,2.5f,baq));let _e469=bct;let _e472=u.aq;let _e477=u.aq.w;let _e483=u.ar;let _e488=u.ar.w;let _e493=u.as_.w;let _e500=u.at;let _e505=u.at.w;let bbq=((_e469+((_e472.xyz*_e477)*bbk))+(((_e483.xyz*_e488)+(bbm*_e493))*bbj))+((_e500.xyz*_e505)*bbp);let _e512=u.ao.x;bcu=_e512*((2f*_e367.x)-1f);let _e521=bcn.cj;let bbr=smoothstep(-.18f,.14f,_e521);let bbs=smoothstep(.015f,.003f,max(azq.x,azq.y));bcv=_e367.z;let _e535=bcv;let _e540=bcu;let bbt=vec3(1f+((.1f*ban)*_e535))+(((_e540*mix(.28f,.62f,bbr))*mix(1f,.45f,bbs))*vec3f(.32f,.27f,.19f));let bbu=1f-smoothstep(0f,.22f+azx,baq);let _e561=bcg;let _e563=bcn.ck;let _e567=u.am.w;let _e575=u.bf.x;let _e576=b_ayq(baq,azx,azw,_e561,bbk,_e563,bar,_e567,bbi,azo.bv.x,azz,azo.bt.x,azq,_e575);let bbw=_e576.ad;let _e580=bcn.cl.z;let _e586=u.ap.y;let _e592=u.ap.x;let _e599=bcn.cl.w;let bbx=(1f+_e580)+(((.6f*_e586)*smoothstep(0f,.02f,_e592))*_e599);let _e603=bcg;let bby=saturate((((bbq*bbt)*_e603)*bbx)*_e576.aa)*(1f-(.28f*bbw));let bbz=mix(bby,_e576.ab,_e576.ac);if(_e576.ac>.001f){let bca=normalize(azw+vec3f(0f,.48f,0f));let _e628=bcn.ci;bcn.ci=normalize(mix(_e628,bca,.52f*_e576.ac));}
let bcb=max(bbu,bar);let _e636=bcn.ck;let _e640=u.ap.z;bcw=_e636*(1f-(_e640*bcb));let _e649=u.bc.x;let _e655=u.ba.w;let _e657=bcv;let bcc=((.018f*_e649)*_e655)*_e657;let _e662=u.az.y;let _e666=bcq.y;let bcd=ban*(((-.03f*_e662)*_e666)+bcc);let _e670=bcn;let _e674=u.am.w;let _e678=u.an.z;let _e679=b_azf(_e670,_e674,_e678,_e68,_e67,bbi,bbw);bcx=_e679;let _e681=bcx;bcx=mix(_e681,.95f,.85f*_e576.ac);let _e690=u.bf.w;let _e691=b_fj(azx,_e690);let _e695=u.an.x;let _e696=b_fe(_e691,_e695);let _e700=u.an.x;let bce=(_e696*smoothstep(.015f,.032f,_e700))*(1f-smoothstep(.08f,.35f,bat));let _e711=bcn;let _e712=bcx;let _e713=bcw;let _e715=bci.dc;let _e717=bci.db;let _e718=b_ey(azy);let bcf=Bcz(_e711,bbz,_e712,bbi,_e713,bcd,_e715,bce,_e717,_e718,abs(azp.ce)+abs(azp.cf),_e576.ac);if(_e88<1f){let _e728=bco;let _e729=b_azn(_e728,bcf,_e88);return _e729;}
return bcf;}
fn b_bdg(bcz:f32,bda:vec3f,bdb:vec3f)->vec2f{let bdf=.22f*max(length(bda),length(bdb));let _e8=dpdx(bcz);let _e9=dpdy(bcz);return clamp(vec2f(_e8,_e9),vec2(-(bdf)),vec2(bdf));}
fn b_bdz(bdh:vec3f,bdi:vec3f,bdj:vec3f,bdk:vec3f,bdl:f32,bdm:f32)->vec3f{let bdt=cross(bdk,bdh);let bdu=cross(bdh,bdj);let bdv=dot(bdj,bdt);let _e11=u.bg;let bdw=abs(dot(bdh,normalize(_e11.xyz-bdi)));let bdx=(bdl*bdt)+(bdm*bdu);let bdy=normalize(bdh-((bdx*sign(bdv))/vec3(max(abs(bdv),.0000000001f))));return normalize(mix(bdh,bdy,smoothstep(0f,.6f,bdw)));}
fn b_bhk(bea:vec3f,beb:vec3f,bec:vec3f,bed:Bcm,bee:f32,bef:f32,beg:f32,beh:f32,bei:f32,bej:vec4f,bek:f32,bel:vec4f,bem:vec4f,ben:f32,beo:f32,bep:vec2f,beq:vec2f,ber:f32)->Bdq{var bhb:vec3f;var bhc:vec3f;var bhd:f32;var bhe:f32=1f;var bhf:f32;var bhg:f32=0f;var bhh:f32;var bhi:vec3f;var bhj:bool;let _e20=u.bh;let bfk=_e20.xyz;let _e24=u.bg;let bfl=_e24.xyz-beb;let bfm=length(bfl);let bfn=normalize(bfl);let bfo=1f-smoothstep(24f,36f,bfm);bhb=bea;bhc=bec;bhd=bee;bhf=bef;bhh=beh;if(bfo>0f){bhg=saturate(-2.4f*bed.cj)*bfo;let bfp=dot(bec,vec3f(.3f,.6f,.1f));let _e55=bhc;let _e60=bhd;let _e61=b_si(_e55,bed.cj,bed.ck,bed.cl.w,bei,bfo,_e60,bem,ben);bhc=_e61.xyz;bhd=_e61.w;let _e70=bhb;let bfr=(((((bei*(1f-smoothstep(5.5f,8.5f,bfm)))*smoothstep(.24f,.56f,abs(dot(_e70,bfn))))*smoothstep(.008f,.095f,bed.cj))*smoothstep(.55f,.88f,bed.ck))*(1f-(.85f*beo)))*bfo;if(bfr>.005f){let _e97=b_ot(bej,bek,bel,bed.cl.w,bep,beq,ber);let bft=_e97.x*bfr;if(bft>.001f){let bfu=vec3f(.26f,.29f,.23f)*clamp((bfp*2f)+.42f,.48f,1.25f);let _e114=bhc;bhc=mix(_e114,bfu,.6f*bft);let _e118=bhh;bhh=max(_e118,bft);let _e129=bhb.y;let bfv=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bhb;let bfw=normalize(cross(bfv,_e134));let _e137=bhb;let bfx=cross(_e137,bfw);let bfy=(.22f*bfr)*(1f-smoothstep(2f,5f,bfm));let _e147=bhb;bhb=normalize(_e147-(bfy*((bfw*_e97.y)+(bfx*_e97.z))));}
}
let bfz=clamp(bem.w*smoothstep(.01f,.25f,-(bed.cj)),0f,1f);let _e166=bhg;let bga=(_e166*smoothstep(.58f,.84f,bee))*(1f-(.75f*bfz));let _e176=bhg;let bgb=_e176*(1f-smoothstep(.58f,.8f,bee));let _e183=bhd;let _e184=bhh;bhd=saturate(_e183+(bfo*(((.14f*_e184)-(.1f*bed.cl.z))-(.08f*bed.cl.w))));let _e200=bhd;let _e201=bhh;bhd=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bhd;bhd=mix(_e207,.95f,saturate(.85f*beo));let _e213=bhd;bhd=mix(_e213,.94f,bga);let _e216=bhd;bhd=mix(_e216,.55f,.65f*bgb);let _e221=bhf;bhf=max(_e221,.03f*bgb);let _e225=bhf;let _e230=bhh;bhf=_e225*(((1f-(.86f*bga))*(1f-(.82f*_e230)))*(1f-(.88f*beo)));let _e242=bhb;let _e243=bhd;let _e244=b_mo(_e242,bfn,bfk,_e243);bhe=mix(1f,_e244,bfo);}
let _e247=bhc;let _e248=bhe;bhi=_e247*_e248;let _e251=bhb;let bgc=dot(_e251,bfk);let _e253=bhb;let bgd=dot(_e253,bfn);let bge=1f-saturate(bgd);let _e258=bhd;let _e264=bhg;let bgf=((smoothstep(.62f,.94f,_e258)*bed.ck)*(1f-(.85f*_e264)))*bfo;let bgg=(beo*.92f)*bfo;let bgh=max(bgf,bgg);let _e275=bhc;let bgi=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bgj=vec3f(.18f,.24f,.06f);let bgk=mix(bgi,bgj,saturate(beo*1.15f));let bgl=mix(.11f,.24f,beo);let bgm=bgk*((pow(bge,mix(4.2f,3f,beo))*bgh)*bgl);if(min(bgc,bgd)>0f){bhj=beg>0f;}else{bhj=false;}
let _e313=bhj;if _e313{let bgn=normalize(bfk+bfn);let _e316=bhb;let bgo=saturate(dot(_e316,bgn));let _e319=bhf;if(_e319>0f){let bgp=1f-saturate(dot(bgn,bfn));let bgq=((((bgp*bgp)*bgp)*bgp)*bgp)*smoothstep(0f,.02f,bef);let _e334=bhf;let bgr=mix(_e334,1f,bgq)*(1f-((bfo*saturate(-3f*bed.cj))*.7f));let _e347=bhd;let _e348=bhd;let bgs=max(.08f,_e347*_e348);let bgt=1f-((bgo*bgo)*(1f-(bgs*bgs)));let bgu=bgs*bgs;let bgv=vec2f(bgc,bgd)*sqrt(vec2(bgu)+((1f-bgu)*vec2f(bgd*bgd,bgc*bgc)));let bgw=.5f/max(bgv.x+bgv.y,.000001f);let bgx=((bgs*bgs)*bgw)/(bgt*bgt);let _e382=bhi;bhi=mix(_e382,vec3(bgx),bgr);}
if(bgh>.001f){let _e390=b_mv(mix(.55f,.72f,beo),bgo);let bgz=.25f/max((bgc+bgd)-(bgc*bgd),.12f);let bha=(((pow(bge,mix(3f,2.4f,beo))*_e390)*bgz)*bgh)*mix(.14f,.26f,beo);let _e409=bhi;bhi=_e409+(bgk*bha);}
}
let _e412=bhc;let _e413=bhi;let _e414=bhd;let _e415=bhf;let _e416=bhb;return Bdq(_e412,_e413,_e414,_e415,bgm,_e416);}
fn b_bhp(bhl:f32,bhm:f32)->f32{return min(1f,bhl*(2.1f-(1.45f*bhm)));}
fn tree_bark(bhq:vec3f,bhr:vec4f,bhs:vec3f,bht:vec3f,bhu:vec3f,bhv:mat4x4f,bhw:mat4x4f,bhx:mat4x4f,bhy:mat4x4f,bhz:mat4x4f)->mat4x4f{var biy:vec3f;var biz:bool;var bja:bool;let bik=vec4(0f);u=Bbq(bhv[0],bhv[1],bhv[2],bhv[3],bhw[0],bhw[1],bhw[2],bhw[3],bhx[0],bhx[1],bhx[2],bhx[3],bhy[0],bhy[1],bhy[2],bhy[3],bhz[0],bhz[1],bhz[2],bhz[3],vec4f(bht,1f),vec4f(bhu,0f),vec4(0u),bik,bik,bik,bik,bik,bik,bik);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_xs(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bil=bhr.w;let bim=normalize(bhr.yz);let bin=bim*bil;let bio=Bbw(bhs,bhq,vec3f(bhr.x,bim),vec4f(bil,bhq.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(bin);let _e94=dpdy(bin);let _e98=fwidth(bhr.x);let bip=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_xx(_e103,_e107);let _e109=b_xz();let biq=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_fe(bil,_e123);let _e126=b_yo(bhq,bio.bt,bil,_e115,_e119,_e124*biq);let _e128=b_bcy(bio,_e126,bip,0f);let _e130=dpdx(bhq);let _e131=dpdy(bhq);let _e132=b_bdg(_e128.cs,_e130,_e131);biy=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bja=_e151>0f;}else{bja=true;}
let _e155=bja;biz=_e155;}else{biz=false;}
let _e157=biz;if _e157{let _e158=biy;let _e159=dpdx(bhq);let _e160=dpdy(bhq);let _e163=b_bdz(_e158,bhq,_e159,_e160,_e132.x,_e132.y);biy=_e163;}
let _e164=biy;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_hd(_e189,_e193);let _e196=b_bhk(_e164,bhq,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,bin,bhr.x);let biv=max(-(_e128.cn.cj),0f);let biw=max(dot(_e196.dp,bhu),0f);let _e209=u.ao.y;let _e210=b_bhp(biv,biw);let bix=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*bix,_e196.dn,0f,0f),bik);}`;
