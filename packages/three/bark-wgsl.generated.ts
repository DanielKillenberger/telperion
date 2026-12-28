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
fn b_hs(hq:vec2f)->f32{return min(.48f/hq.y,1f);}
fn b_ik(ht:vec2f,hu:f32,hv:f32,hw:vec2f)->vec4f{let ib=ht*hv;let ic=smoothstep(.08f,.28f,hv);let _e17=b_em(vec2f(dot(ib,vec2f(.62f,-.48f)),(hu*.58f)+11.3f));let id=_e17-.5f;let _e29=b_em(vec2f(dot(ib,vec2f(-.44f,.66f))+7.1f,hu*.52f));let ie=_e29-.5f;let if_=vec2f(.24f*id,.22f*ie)*ic;let _e45=b_em(vec2f(dot(ib,vec2f(5.1f,3.7f)),hu*2.3f));let ig=_e45-.5f;let ih=((ib/vec2(hw.x))+vec2(.114f*ig))+vec2(if_.x);let _e64=b_hs(hw);let ii=(hu/hw.y)+(((.19f*ig)+if_.y)*_e64);let ij=.32f*(.36f/hw.x);let _e85=b_hp(vec4f(ih.x,ii+(ij*ib.y),ih.y+.37f,(ii-(ij*ib.x))+.57f));return _e85;}
fn b_jg(il:vec2f,im:f32,in:f32,io:vec2f,ip:f32)->vec4f{var jf:vec4f;let _e5=b_ik(il,im,in,io);jf=_e5;let iv=clamp(ip,0f,1f)*smoothstep(.035f,.12f,in);if(iv>.001f){let iw=il*in;let ix=dot(iw,vec2f(3.4f,-2.6f))+(im*1.9f);let iy=dot(iw,vec2f(2.1f,3.1f))-(im*1.35f);let iz=smoothstep(.28f,.92f,sin(iy)*sin((ix*.65f)+1.1f));let ja=((.105f*iv)*iz)*cos(ix);let _e46=b_hs(io);let jb=(((-.072f*_e46)*iv)*iz)*sin(iy);let jc=dot(iw,vec2f(-2.8f,3.6f))+(im*1.15f);let jd=smoothstep(.42f,.96f,cos(jc)*sin((im*2.4f)-(ix*.4f)));let je=((.068f*iv)*jd)*sin(jc);let _e76=jf;jf=_e76+vec4f(ja+je,jb,-(ja+je),jb);}
let _e82=jf;return _e82;}
fn b_jz(jh:vec2f,ji:vec2f)->vec3f{let jl=floor(jh);let jm=fract(jh);let _e7=b_eg(jl,vec2<i32>(0i,0i));let _e8=b_eb(_e7);let _e12=b_eg(jl,vec2<i32>(1i,0i));let _e13=b_eb(_e12);let _e17=b_eg(jl,vec2<i32>(0i,1i));let _e18=b_eb(_e17);let _e22=b_eg(jl,vec2<i32>(1i,1i));let _e23=b_eb(_e22);let jr=(jm*jm)*(vec2(3f)-(2f*jm));let js=(6f*jm)*(vec2(1f)-jm);let jt=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),jr.x);let ju=mix(jt.x,jt.y,jr.y);let jv=js*vec2f(mix(_e13-_e8,_e23-_e18,jr.y),jt.y-jt.x);let jw=ji*ji;let jx=vec2(1f)/(vec2(1f)+(.13461539f*jw));let jy=vec2(1f)/(vec2(1f)+(.41666666f*jw));return vec3f(.5f+(((ju-.5f)*jx.x)*jx.y),(jv*jy)*jx.yx);}
fn b_kw(ka:vec2f,kb:f32,kc:vec2f,kd:vec2f)->vec3f{var kv:vec3f;let ki=kd/vec2(kb);let kj=ki*vec2f(1.65f,.23f);let kk=kc*kj;let _e16=b_ep(.5f*max(kk.x,kk.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_jz(ka*kj,kk);kv=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let kn=kc*(2.7f*ki);let _e41=b_ep(.5f*max(kn.x,kn.y));if(_e41>0f){let _e47=b_jz(ka*(2.7f*ki),kn);let _e48=kv;kv=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let kq=ki*vec2f(13f,4f);let kr=kc*kq;let _e69=b_ep(max(kr.x,kr.y));if(_e69>0f){let kt=(ka*kq)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_jz(kt,kr);let _e80=kv;kv=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=kv;return _e93;}
fn b_mc(kx:vec2f,ky:vec2f,kz:f32,la:f32,lb:f32,lc:vec2f)->vec3f{var mb:vec3f=vec3(0f);let lj=la*(1f-(.92f*lb));let lk=lc/vec2f(.36f,.48f);let ll=mix(vec2f(42f,290f),vec2f(225f,38f),lj)*lk;let lm=ky*ll;let _e29=b_ep(.85f*max(lm.x,lm.y));if(_e29>0f){let _e36=b_jz(kx*ll,lm);let _e42=b_ep(1.6f*max(lm.x,lm.y));let lq=_e36.x-.5f;let lr=mix(lq,(.19f-abs(lq))*1.4f,.55f*_e42);let ls=mix(1f,1.35f*clamp(-(lq)*6f,-1f,1f),.45f*_e42);let _e66=mb;mb=_e66+(_e29*vec3f(lr,(_e36.y*ls)*mix(.3f,.82f,lj),(_e36.z*ls)*mix(.72f,.26f,lj)));}
let lt=mix(vec2f(175f,620f),vec2f(620f,230f),lj)*lk;let lu=ky*lt;let _e96=b_ep(.95f*max(lu.x,lu.y));let lv=_e96*(1f-smoothstep(.00035f,.0014f,kz));if(lv>0f){let _e110=b_jz((kx*lt)+vec2f(7.3f,13.1f),lu);let _e111=mb;mb=_e111+(lv*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let lx=mix(vec2f(460f,1420f),vec2f(1480f,520f),lj)*lk;let ly=ky*lx;let _e140=b_ep(.95f*max(ly.x,ly.y));let lz=_e140*(1f-smoothstep(.00018f,.00072f,kz));if(lz>0f){let _e154=b_jz((kx*lx)+vec2f(-19.4f,27.8f),ly);let _e155=mb;mb=_e155+(lz*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,lj),_e154.z*mix(1.2f,.48f,lj)));}
let _e174=mb;return _e174;}
fn b_mr(md:vec3f,me:vec3f,mf:vec3f,mg:f32)->f32{let ml=saturate(dot(md,mf));let mm=saturate(dot(md,me));let mn=max(0f,dot(me,mf)-(ml*mm));let mo=(.36f*mg)*mg;let mp=1f-((.5f*mo)/(mo+.33f));let mq=(.45f*mo)/(mo+.09f);return mp+((mq*mn)/max(.22f,max(ml,mm)));}
fn b_my(ms:f32,mt:f32)->f32{let mw=1f/max(ms,.18f);let mx=max(1f-(mt*mt),.0001f);return((2f+mw)*pow(mx,.5f*mw))/6.2831855f;}
fn b_od(mz:vec2f,na:vec2f,nb:f32,nc:vec2f)->vec3f{let nh=vec2f(11f,14f)*(nc/vec2f(.36f,.48f));let ni=max(na.x*nh.x,na.y*nh.y);let _e21=b_ep(ni*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let nl=mz*nh;let nm=floor(nl);let _e34=b_eb(nm+vec2f(89.2f,23.4f));let nn=smoothstep(.68f,.82f,_e34);if(nn<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_eb(nm+vec2f(17.3f,41.9f));let _e54=b_eb(nm+vec2f(53.1f,11.7f));let nq=((nl-nm)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let nr=dot(nq,nq);if(nr>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let ns=sqrt(nr);let nt=atan2(nq.y,nq.x);let nu=_e49*6.2831855f;let nv=((1f+(.18f*cos((5f*nt)+nu)))+(.12f*sin((9f*nt)-nu)))+(.1f*clamp(nb,-.5f,.5f));let nw=(.16f+(.13f*_e54))*nv;let nx=max(ni*.95f,nw*.22f);let ny=1f-smoothstep(nw-nx,nw+(.4f*nx),ns);let nz=smoothstep(nw*.55f,nw*.88f,ns)*ny;let oa=ny*((.72f+(.35f*nz))+(.22f*clamp(nb,-.4f,.4f)));let ob=nq/vec2(max(ns,.02f));let oc=((nz*(1f-smoothstep(nw*.84f,nw+(.35f*nx),ns)))*nn)*_e21;return vec3f(mix(.038f,saturate(oa)*nn,_e21),ob.x*oc,ob.y*oc);}
fn b_ow(oe:vec4f,of_:f32,og:vec4f,oh:f32,oi:vec2f,oj:vec2f,ok:f32)->vec3f{var ov:vec3f=vec3(0f);let _e16=b_em(vec2f(dot(oj,vec2f(.72f,-.54f)),(ok*.65f)+4.3f));let _e26=b_em(vec2f(dot(oj,vec2f(-.48f,.86f))+13.7f,ok*1.35f));let ou=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(ou<=.005f){return vec3(0f);}
if(of_<1f){let _e46=b_od(oe.xy,og.xy,oh,oi);ov=_e46;}
if(of_>0f){let _e49=ov;let _e52=b_od(oe.zw,og.zw,oh,oi);ov=mix(_e49,_e52,of_);}
let _e54=ov;return _e54*ou;}
fn b_rb(ox:f32,oy:f32,oz:f32,pa:f32,pb:f32,pc:f32,pd:f32,pe:f32,pf:f32,pg:f32,ph:f32,pi:vec2f,pj:f32,pk:vec2f)->Baf{var qy:bool;var qz:bool;var ra:bool;let pz=clamp(ph,0f,1f);let qa=smoothstep(-.42f,.65f,-(pa));let qb=(smoothstep(.1f,.82f,pa)*smoothstep(.45f,2.8f,ox))*pf;let qc=smoothstep(.12f,.7f,oz);let qd=smoothstep(.018f,.095f,oy);let qe=qd*(1f-smoothstep(.2f,(2.6f+oy)+(1.5f*pz),ox));if(qe<=0f){qy=pe<=.001f;}else{qy=false;}
let _e52=qy;if _e52{qz=ox>.36f;}else{qz=false;}
let _e58=qz;if _e58{ra=qb<=.01f;}else{ra=false;}
let _e64=ra;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let qf=vec2f(dot(pi,vec2f(.76f,-.65f)),pj)*4.4f;let _e84=b_ev(qf,pk*4.4f);let qh=vec2f(dot(pi,vec2f(-.55f,.83f))+3.7f,pj)*14f;let _e96=b_ev(qh,pk*14f);let _e113=b_ev(vec2f(dot(pi,vec2f(.82f,.57f))*12f,pj*1.15f),vec2f(pk.x*12f,pk.y*1.15f));let qk=clamp(((.46f*qa)+(.86f*qc))+(.8f*pz),0f,1f);let ql=((((_e84+(.24f*(_e96-.5f)))+(.34f*pc))+(.32f*(1f-pd)))+(.2f*pg))+(.42f*pz);let qm=smoothstep(.32f,.78f,ql);let qn=clamp((((qe*qk)*pf)*qm)*(((.44f+(.38f*(1f-pb)))+(.36f*qc))+(.48f*pz)),0f,.84f);let qo=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*qc),0f,1f));let qp=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,oy);let qq=clamp((((.62f*pe)*(.5f+(.5f*_e113)))+((((qe*(1f-pd))*.28f)*qp)*(.55f+(.45f*qa))))+((((qd*qa)*.14f)*qp)*(1f-smoothstep(1.2f,6f,ox))),0f,.56f);let qr=(.23f+(.12f*_e84))+(.16f*pz);let qs=smoothstep(.015f,.085f,oy)*(1f-smoothstep(.01f,qr,ox));let qt=(smoothstep(.01f,.1f,oy)*(1f-smoothstep(.12f,(.85f+oy)+(.5f*pz),ox)))*saturate(((.65f+pc)+(1f-pb))+(.45f*pz));let qu=clamp(max(qt,max(.76f*qs,.52f*qq)),0f,1f);let qv=vec3(1f)+((qb*((.09f*smoothstep(.35f,.85f,_e84))*(1f-pc)))*vec3f(1.05f,1f,.92f));let qw=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qs);let qx=vec3(1f-(.4f*qq));return Baf((qv*qw)*qx,qo,qn,qu,qq);}
fn b_rg(rc:f32,rd:f32)->f32{return 1f-pow(1f-rc,(4f*rd)*rd);}
fn b_sl(rh:vec3f,ri:f32,rj:f32,rk:f32,rl:f32,rm:f32,rn:f32,ro:vec4f,rp:f32)->vec4f{var sj:vec3f;var sk:f32;sj=rh;sk=rn;if(rm>0f){let rz=saturate(-2.4f*ri)*rm;let sa=saturate(2.8f*ri)*rm;let sb=dot(rh,vec3f(.3f,.6f,.1f));let sc=(rz*smoothstep(.94f,.3f,rj))*rl;let sd=vec3f(.3f,.135f,.055f)*clamp((sb*3.4f)+.26f,.3f,1.45f);let _e43=sj;sj=mix(_e43,sd,.54f*sc);let se=clamp(ro.w,0f,1f);let sf=1f-(.55f*clamp(rp,0f,1f));let sg=clamp(((se*sc)*sf)*1.15f,0f,.92f);let _e65=sj;sj=mix(_e65,ro.xyz,sg);let _e68=sk;let _e69=sk;sk=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*sg);let _e78=sj;sj=_e78*(vec3(1f)-(rz*vec3f(.11f,.2f,.28f)));let sh=1f+(.45f*clamp(rp,0f,1f));let si=(vec3(sb*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=sj;sj=mix(_e108,si,clamp((.28f*sh)*sa,0f,.52f));let _e116=sk;sk=mix(_e116,clamp(.9f+(.06f*clamp(rp,0f,1f)),.9f,.97f),sa);let _e128=sj;sj=_e128*(1f+((rm*rl)*clamp(.2f*rk,-.18f,.22f)));}
let _e139=sj;let _e140=sk;return vec4f(_e139,_e140);}
fn b_tg(sm:f32,sn:f32,so:f32,sp:f32,sq:f32,sr:f32,ss:f32,st:f32,su:f32)->f32{let te=saturate(-1.85f*sm);let tf=sp+(sq*(((te*(.5f+(.5f*sr)))-(1.4f*sm))+(.36f*so)));return saturate((mix(tf,sn,ss)+((.55f*sq)*st))-(.28f*su));}
fn b_tp(th:f32,ti:f32,tj:f32,tk:f32)->f32{let _e6=b_fs(th,ti,tj);return(1.8f*tk)*_e6;}
fn b_ts(tq:f32)->f32{return smoothstep(.14f,.24f,tq);}
fn b_tz(tt:f32,tu:f32,tv:f32)->f32{let _e3=b_ts(tv);return(_e3*smoothstep(.025f,.065f,tt))*smoothstep(.005f,.01f,tu);}
fn b_uc(ua:f32)->f32{return max(4f*ua,.005f);}
fn b_uj(ud:f32,ue:vec2f,uf:f32)->f32{return log2(max(((.75f*ud)*uf)/min(ue.x,ue.y),1f));}
fn b_uo(uk:f32,ul:f32)->f32{return uk/max(.0066f,.45f*ul);}
fn b_vg(up:f32,uq:f32,ur:f32,us:f32,ut:f32,uu:f32,uv:f32)->f32{let vd=min(ut,.085f)*smoothstep(.015f,.11f,us);let ve=smoothstep(.6f,2f,uq/max(ur,.000001f));let vf=mix(1f-smoothstep(3.5f,8f,up),ve,uv);let _e30=b_ep(ur/max(.0001f,.84f*vd));return(vf*_e30)*smoothstep(.32f,.88f,uu);}
fn b_vp(vh:f32,vi:f32,vj:f32,vk:f32)->f32{return mix(vj,vk,vh/max(vh-vi,.000001f));}
fn b_vz(vq:f32,vr:f32,vs:f32,vt:f32)->f32{let vy=(vq-vr)-(vs*vt);return smoothstep(.025f,.12f+(vs*.13f),vy);}
fn b_wj(wa:f32,wb:f32,wc:f32,wd:f32)->f32{let wi=((wa*wb)*smoothstep(0f,.22f,wc))*wd;return 1f-(.72f*wi);}
fn b_wo(wk:vec3f)->vec2f{var wn:u32;let wm=bitcast<vec3<u32>>(vec3<i32>(wk));wn=(((wm.x*2654435769u)+(wm.y*2246822507u))+(wm.z*3266489909u))+1757159915u;let _e17=wn;let _e18=wn;wn=(_e17^(_e18>>16u))*2146121005u;let _e24=wn;let _e25=wn;wn=(_e24^(_e25>>15u))*2221713035u;let _e31=wn;let _e32=wn;wn=_e31^(_e32>>16u);let _e36=wn;let _e40=wn;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_wr(wp:vec2f)->f32{return fract((wp.x*91.6875f)+(wp.y*13.875f));}
fn b_xq(ws:vec3f,wt:vec3f,wu:bool)->Bal{var xf:f32=4096f;var xg:f32=4096f;var xh:vec3f=vec3(0f);var xi:vec3f=vec3(0f);var xj:f32=0f;var xk:i32=-1i;var xl:i32;var xm:i32;var xn:vec3f;var xo:f32;var xp:f32;let wy=vec3<i32>(floor(ws));loop{let _e19=xk;if(_e19<=1i){}else{break;}
{xl=-1i;loop{let _e24=xl;if(_e24<=1i){}else{break;}
{xm=-1i;loop{let _e29=xm;if(_e29<=1i){}else{break;}
{let _e32=xm;let _e33=xl;let _e34=xk;let wz=vec3f(wy+vec3<i32>(_e32,_e33,_e34));xn=vec3f();xo=f32();xp=f32();if wu{let _e44=b_wo(wz);xn=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xo=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_wr(_e44);xp=_e65;}else{let _e73=b_eb(wz.xy+(vec2f(37f,17f)*wz.z));let _e85=b_eb((wz.xy+(vec2f(11f,29f)*wz.z))+vec2f(53.1f,91.7f));xn=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xo=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xp=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xn;let xd=(((wz+vec3(.15f))+(.7f*_e111))-ws)*wt;let _e118=xo;let _e119=xo;let xe=dot(xd,xd)/(_e118*_e119);let _e122=xf;if(xe<_e122){let _e124=xf;xg=_e124;let _e125=xh;xi=_e125;xf=xe;xh=xd;let _e126=xp;xj=_e126;}else{let _e127=xg;if(xe<_e127){xg=xe;xi=xd;}
}
}
continuing{let _e130=xm;xm=_e130+1i;}
}
}
continuing{let _e133=xl;xl=_e133+1i;}
}
}
continuing{let _e136=xk;xk=_e136+1i;}
}
let _e138=xg;let _e140=xf;let _e145=xi;let _e146=xh;let _e152=xj;let _e154=xh.z;let _e159=xi;let _e160=xh;let _e161=xi;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(wt.z,.001f),_e159,_e160-_e161);}
fn b_xv(xr:f32,xs:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xr))*(1f-smoothstep(0f,.35f,xs)));}
fn b_ya(xw:f32,xx:f32)->f32{return smoothstep(.012f,.032f,xw)*(1f-(.8f*xx));}
fn b_yc()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let yb=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(yb+_e23));}
fn b_yr(yd:vec3f,ye:vec3f,yf:f32,yg:f32,yh:f32,yi:f32)->Bch{let yp=normalize(ye.yz);let _e9=b_hd(yg,yh);let _e10=b_jg(yp,ye.x,yf,_e9,yi);let _e11=dpdx(yd);let _e12=dpdy(yd);let _e13=dpdx(ye);let _e14=dpdy(ye);let _e15=dpdx(yp);let _e16=dpdy(yp);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,yh);}
fn b_yw(ys:f32,yt:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gj(ys,yt,_e5,_e9,_e13,_e17);return _e18;}
fn b_za(yx:f32)->f32{var yz:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;yz=_e26>0f;}else{yz=true;}
let _e30=yz;return select(_e4,mix(_e8,_e12,yx),_e30);}
fn b_zd(zb:f32)->f32{return smoothstep(.004f,.015f,zb);}
fn b_zi(ze:f32,zf:f32)->f32{let _e5=u.an.x;let _e6=b_yc();let _e8=b_tz(ze,_e5,zf*_e6);return _e8;}
fn b_zj()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zq(zk:f32,zl:f32,zm:f32)->f32{let _e6=u.bf.w;let _e7=b_fj(zk,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_zj();let _e23=b_tp(_e7,_e11,zl,_e15*(1f+(_e16*(1f-zm))));return _e23;}
fn b_aab(zr:vec4f,zs:f32,zt:i32,zu:f32)->f32{var aaa:f32=0f;let _e4=b_hg(zr);if(zs<1f){let _e12=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.xy,zu);aaa=_e12.z;}
if(zs>0f){let _e16=aaa;let _e20=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.zw,zu);aaa=mix(_e16,_e20.z,zs);}
let _e23=aaa;return _e23-.5019608f;}
fn b_aau(aac:vec4f,aad:vec4f,aae:f32,aaf:i32,aag:f32,aah:f32)->f32{var aar:f32;var aas:f32=0f;var aat:i32=1i;let _e7=b_aab(aac,aae,aaf,aag);aar=.49803922f-_e7;loop{let _e14=aas;if(_e14<1f){}else{break;}
{let _e17=aat;let aap=min(1f,f32(_e17)*aah);let _e25=b_aab(aac-(aap*aad),aae,aaf,aag);let aaq=(.49803922f-aap)-_e25;if(aaq<=0f){let _e29=aar;let _e30=aas;let _e31=b_vp(_e29,aaq,_e30,aap);aas=_e31;break;}
aar=aaq;aas=aap;}
continuing{let _e33=aat;aat=_e33+1i;}
}
let _e35=aas;return _e35;}
fn b_abo(aav:vec4f,aaw:vec4f,aax:f32,aay:i32,aaz:f32,aba:f32,abb:f32)->f32{var abm:f32=0f;var abn:i32=1i;let abj=.49803922f-aba;loop{let _e13=abn;if(_e13<=3i){}else{break;}
{let _e16=abn;let _e17=abn;let abk=.075f*f32(_e16*_e17);let _e24=b_aab(aav+(abk*aaw),aax,aay,aaz);let _e25=abm;let _e26=b_vz(_e24,abj,abk,abb);abm=max(_e25,_e26);}
continuing{let _e29=abn;abn=_e29+1i;}
}
let _e31=abm;return _e31;}
fn b_aec(abp:vec3f,abq:f32,abr:vec3f,abs_:vec3f,abt:vec2f,abu:f32,abv:f32,abw:f32,abx:f32,aby:i32,abz:f32,aca:Bch)->Bdd{var adz:f32=0f;var aea:f32=0f;var aeb:bool;let acn=aca.bx;let aco=aca.by;let acp=normalize(abp.yz);let acq=aca.cd;let acr=aca.ce;let acs=aca.cf;let _e21=u.bg;let act=_e21.xyz-abr;let acu=normalize(act);let acv=dot(acu,abs_);let acw=max(abt.x,abt.y);let acx=length(act);let _e30=b_tz(abq,abx,abv);let _e36=b_ts(abv);let _e37=b_vg(acx,abu,acw,abq,abx,acv,_e36);let acz=(1f-(_e30*(1f-abw)))*_e37;let _e44=b_ep(acw/max(.84f*abx,.0001f));let ada=mix(acz,_e44,_e30);if((abu*max(acz,ada))<=0f){return Bdd(abp,acq,1f);}
let adb=cross(aco,abs_);let adc=cross(abs_,acn);let add=dot(acn,adb);let ade=sign(add)/max(abs(add),.0000000001f);let adf=vec2f(dot(acu,adb),dot(acu,adc))*((ade*abu)/max(acv,.38f));let adg=((acr*adf.x)+(acs*adf.y))*acz;let _e74=b_ey(acp);let adi=1f-smoothstep(2.8f,4.5f,acx);let _e81=b_hd(abx,aca.cg);let _e91=textureDimensions(bark_atlas_a,0i);let adk=max(abt.x/_e81.x,abt.y/_e81.y)*f32(_e91.x);let adl=log2(max(max(1f,abu/.006f),4f*acx));let adm=log2(max(1f,2f*acx));let adn=max(mix(adl,adm,adi),log2(max(1f,adk)));let ado=mix(8f,12f,smoothstep(.012f,.042f,abu));let adp=mix(4f,ado,adi);let adq=1f/adp;if(acz>0f){let _e130=b_aau(acq+(.49803922f*adg),adg,_e74,aby,adn,adq);adz=_e130;}else{let _e131=b_aab(acq,_e74,aby,adn);adz=.49803922f-_e131;}
let _e133=adz;let ads=select(0f,_e133-.49803922f,acz>0f);let adt=acq-(ads*adg);let _e143=u.bh;let adu=_e143.xyz;let adv=dot(abs_,adu);if(adv>0f){aeb=abz>0f;}else{aeb=false;}
let _e155=aeb;if _e155{let adw=vec2f(dot(adu,adb),dot(adu,adc))*(ade*abu);let adx=(acr*adw.x)+(acs*adw.y);let _e166=adz;let _e167=b_abo(adt,adx,_e74,aby,adn,_e166,adv);aea=_e167;}
let ady=abp-(((aca.bz*adf.x)+(aca.ca*adf.y))*(ads*acz));let _e178=aea;let _e179=b_wj(abz,ada,adv,_e178);return Bdd(ady,adt,_e179);}
fn b_aeh(aed:f32)->f32{let aef=1.1f*aed;if(aef<.1f){return(5f*aef)*aef;}
let aeg=max(aef-1f,0f);return(aef-.05f)-((5f*aeg)*aeg);}
fn b_aem(aei:f32,aej:f32)->f32{return clamp(((1.1f*aei)-aej)/.1f,0f,1f);}
fn b_aeq(aen:f32)->f32{let aep=clamp(aen,0f,1f);return(((aep*aep)*aep)*(1f-(.5f*aep)))+max(aen-1f,0f);}
fn b_afc(aer:f32,aes:f32,aet:f32)->f32{let aex=max(aet,.001f);if(aes<.001f){return smoothstep(-1f-aex,-1f+aex,aer)*(1f-smoothstep(1f-aex,1f+aex,aer));}
let aey=aer+(.5f*aes);let aez=aer-(.5f*aes);let _e32=b_aeq(((aey+1f)+aex)/(2f*aex));let _e39=b_aeq(((aez+1f)+aex)/(2f*aex));let afa=_e32-_e39;let _e47=b_aeq(((aey-1f)+aex)/(2f*aex));let _e54=b_aeq(((aez-1f)+aex)/(2f*aex));let afb=_e47-_e54;return((2f*aex)*(afa-afb))/aes;}
fn b_ahc(afd:vec2f,afe:f32,aff:f32,afg:vec2f,afh:vec4f,afi:vec2<i32>)->vec2f{var agy:vec2f=vec2(1f);var agz:i32;var aha:i32;var ahb:i32;let afp=.5f*afh.y;let afq=.06f*afh.y;let afr=afp/.8f;let afs=max(1f/max(afh.x,.001f),afq/.3f);let _e24=b_aeh(.8f);let afu=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(afq/afs);let afv=vec2(1f-exp(-(afu)));let _e48=b_ep(max(afg.x/min(.5f*aff,afh.y),afg.y/afs));if(_e48<=0f){return afv;}
let afx=vec3f((afd*aff)/vec2(afr),afe/afs);let afy=vec3<i32>(floor(afx));let afz=vec2f(-(afd.y),afd.x);let aga=min(i32(ceil(((.5f*afg.x)/afr)+.8f)),afi.x);let agb=fract(afx.z);let agc=(((.5f*afg.y)/afs)+.15f)+((1.15f*afq)/afs);let agd=vec2<i32>(max(i32(ceil((agb-agc)-.5f)),-(afi.y)),min(i32(floor((agb+agc)-.5f)),afi.y));if(agd.x>agd.y){return afv*(1f-_e48);}
let age=aff/afr;agz=-(aga);loop{let _e112=agz;if(_e112<=aga){}else{break;}
{aha=-(aga);loop{let _e116=aha;if(_e116<=aga){}else{break;}
{let _e119=aha;let _e120=agz;let agf=vec2f(afy.xy+vec2<i32>(_e119,_e120));if(abs(length(agf+vec2(.5f))-age)>1.5f){continue;}
ahb=agd.x;loop{let _e134=ahb;if(_e134<=agd.y){}else{break;}
{let _e138=ahb;let agg=vec3f(agf,f32(afy.z+_e138));let _e153=b_eb((agg.xy+(vec2f(29f,13f)*agg.z))+vec2f(3.1f,47.9f));let _e165=b_eb((agg.xy+(vec2f(17f,37f)*agg.z))+vec2f(71.3f,23.7f));let _e173=b_aem(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let agk=agg+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let agl=(agk-afx)*vec3f(afr,afr,afs);let agm=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let agn=dot(agl.xy,afd)/(afp*agm);let ago=sqrt(max(1f-(agn*agn),0f));if(ago<=0f){continue;}
let agp=(afp*agm)*ago;let agq=(afq*agm)*ago;let agr=dot(agl.xy,afz)/agp;let ags=agl.z/agq;let agt=afg.x/agp;let agu=smoothstep(.58f,1f,abs(agr));let agv=1f+(((.21f-agu)*.7f)*(1f-smoothstep(.1f,.7f,agt)));let _e242=b_afc(agr,agt,.065f);let _e248=b_afc(ags/agv,afg.y/(agq*agv),.15f);let agw=_e242*_e248;let _e251=b_afc(agr,agt,.38f);let _e255=b_afc(ags,afg.y/agq,1f);let agx=_e251*_e255;let _e257=agy;agy=_e257*(vec2(1f)-(vec2f(agw,agx)*_e173));}
continuing{let _e265=ahb;ahb=_e265+1i;}
}
}
continuing{let _e268=aha;aha=_e268+1i;}
}
}
continuing{let _e271=agz;agz=_e271+1i;}
}
let _e273=agy;return mix(afv,vec2(1f)-_e273,_e48);}
fn b_ahm(ahd:vec2f,ahe:f32,ahf:f32,ahg:vec2f)->f32{let _e6=u.az;let _e8=b_ahc(ahd,ahe,ahf,ahg,_e6,b_dw);let ahl=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*ahl;}
fn b_ahx(ahn:vec2f,aho:f32,ahp:f32,ahq:vec2f)->f32{var ahv:bool;var ahw:bool;if false{let _e10=u.az.z;ahv=_e10<=0f;}else{ahv=true;}
let _e14=ahv;if!(_e14){let _e21=u.az.y;ahw=_e21<=0f;}else{ahw=true;}
let _e25=ahw;if _e25{return 0f;}
let _e27=b_ahm(ahn,aho,ahp,ahq);return _e27;}
fn b_aic(ahy:f32,ahz:f32)->f32{let _e5=u.bf.w;let _e6=b_fj(ahy,_e5);let _e10=u.an.x;let _e11=b_fs(_e6,_e10,ahz);let _e12=b_zj();return _e11*(1f+_e12);}
fn b_aiv(aid:vec2f,aie:f32,aif:f32,aig:f32,aih:vec2f,aii:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_ik(aid,aie,aif,_e14);let _e16=b_aic(aif,aig);let _e26=textureDimensions(bark_atlas_a,0i);let ais=max(aih.x/_e14.x,aih.y/_e14.y)*f32(_e26.x);let ait=log2(max(max(1f,_e16/.006f),ais));let _e36=b_ey(aid);let _e40=u.bi.x;let _e42=b_aab(_e15,_e36,i32(_e40),ait);return(_e16*_e42)-aii;}
fn b_ako(aiw:vec3f,aix:vec3f,aiy:vec3f,aiz:vec3f,aja:vec3f,ajb:vec3f,ajc:vec3f,ajd:f32,aje:vec2f,ajf:f32,ajg:f32,ajh:vec2f)->vec3f{var akl:bool;var akm:f32;var akn:u32=0u;let _e14=u.bg;let aju=normalize(_e14.xyz-ajc);let ajv=dot(aiz,aju);let ajw=aju-(aiz*ajv);let ajx=length(ajw);if!(ajx<.0001f){akl=ajv<=0f;}else{akl=true;}
let _e30=akl;if _e30{return aiw;}
let ajy=cross(ajb,aiz);let ajz=cross(aiz,aja);let aka=dot(aja,ajy);let akb=sign(aka)/max(abs(aka),.0000000001f);let akc=ajw/vec3(ajx);let akd=vec2f(dot(akc,ajy),dot(akc,ajz))*akb;let ake=max((aje.x+aje.y)-ajd,0f);let _e54=u.ao.z;akm=((_e54*ake)*ajx)/max(ajv,.3f);loop{let _e63=akn;if(_e63<2u){}else{break;}
{let _e66=akm;let akf=akd*_e66;let akg=(aiw-(akf.x*aix))-(akf.y*aiy);let akh=normalize(akg.yz);let _e78=b_ahx(akh,akg.x,ajf,ajh);let _e79=b_aiv(akh,akg.x,ajf,ajg,ajh,_e78);let akj=max((aje.x+aje.y)-_e79,0f);let _e86=akm;let _e90=u.ao.z;akm=mix(_e86,((_e90*akj)*ajx)/max(ajv,.3f),.5f);}
continuing{let _e98=akn;akn=_e98+1u;}
}
let _e101=akm;let akk=akd*_e101;return(aiw-(akk.x*aix))-(akk.y*aiy);}
fn b_akw(akp:f32,akq:f32,akr:f32)->f32{let akv=mix(.15f,1f,smoothstep(1f,2.5f,akp/max(akq,.0001f)));return(akr*akv)*(.32f+(.24f*smoothstep(.01f,.05f,akp)));}
fn b_alk(akx:vec2f,aky:vec2f,akz:vec2f,ala:i32,alb:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let alh=f32(_e7.x);let ali=log2(alh)+(.25f*log2(max(dot(aky,aky)*dot(akz,akz),.000000000000000000000001f)));let _e21=b_uc(0f);let _e22=b_uj(_e21,alb,alh);let alj=max(_e22,ali);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,akx,alj);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_amg(all_:vec2f,alm:vec2f)->vec4f{var amf:vec4f;let alp=vec2f(830f,510f);let _e7=b_jz(all_*alp,alm*alp);let alr=_e7.x-.5f;let als=vec2f(1460f,215f);let alt=alm*als;let _e21=b_jz((all_*als)+(vec2f(.58f,.09f)*alr),alt);let _e25=b_ep(max(alt.x,alt.y));let alw=_e25*(_e21.x-.5f);let _e37=b_ep(max(alm.x*alp.x,alm.y*alp.y));let aly=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);amf=vec4f((.78f*alw)+((.72f*alr)*_e37),aly,0f);let alz=vec2f(1930f,2990f);let ama=alm*alz;let _e67=b_ep(max(ama.x,ama.y));if(_e67>0f){let amc=vec2f(.72f*alr,.85f*alw);let _e81=b_jz(((all_*alz)+amc)+vec2f(37.1f,16.3f),ama);let ame=smoothstep(.68f,.95f,_e81.x);let _e86=amf;amf=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*ame));}
let _e102=amf;return _e102;}
fn b_and(amh:vec2f,ami:f32,amj:f32,amk:vec2f,aml:f32)->vec4f{var anc:vec4f=vec4(0f);let amr=amh*amj;let _e17=b_ev(vec2f(dot(amr,vec2f(319f,248f)),ami*81f),amk*vec2f(405f,81f));let ams=_e17-.5f;if(aml<1f){let _e27=b_amg(vec2f(amr.x,ami),amk);anc=_e27*vec4f(1f,-(amh.y),1f,1f);}
if(aml>0f){let _e43=b_amg(vec2f(amr.y,ami)+vec2f(.031f,.113f),amk);let _e44=anc;anc=mix(_e44,_e43*vec4f(1f,amh.x,1f,1f),aml);}
let amu=ami*37f;let _e57=b_eb(vec2f(floor(amu),17f));let amw=dot(amh,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let amx=(fract(amu)-(.23f+(.54f*_e57)))+(.032f*amw);let _e78=anc.x;let amy=(amx*38f)+(.46f*_e78);let _e88=b_ep(amk.y*1600f);let _e91=anc.x;let amz=(smoothstep(-.32f,.84f,amw)*_e88)*smoothstep(-.5f,.1f,ams+_e91);let ana=1f-smoothstep(0f,1f,abs(amy));let anb=1f-smoothstep(0f,1f,abs(amy-.85f));let _e111=anc;return _e111+vec4f((.56f*ams)+(amz*((.39f*anb)-(.57f*ana))),0f,(amz*.18f)*(ana-anb),0f);}
fn b_aqq(ane:vec3f,anf:Bdd,ang:f32,anh:Bch,ani:vec3f,anj:f32,ank:f32,anl:i32,anm:vec2f,ann:vec3f,ano:f32,anp:f32,anq:f32,anr:f32,ans:f32)->Bcm{var aqh:vec4f=vec4(0f);var aqi:vec4f=vec4(0f);var aqj:vec4f=vec4(0f);var aqk:vec2f;var aql:vec2f=vec2(0f);var aqm:vec3f;var aqn:vec3f=vec3(0f);var aqo:vec3f=vec3(0f);var aqp:vec2f;let aoi=normalize(ane.yz);let aoj=anf.db;let _e18=b_ey(aoi);let aol=vec2f(-(aoi.y),aoi.x);let aom=vec2f(dot(anh.cb,aol),dot(anh.cc,aol));let aon=vec2f(anh.bz.x,anh.ca.x);let aoo=((anh.bx*aon.y)-(anh.by*aon.x))*sign((aom.x*aon.y)-(aom.y*aon.x));let aop=anh.ce;let aoq=anh.cf;let aor=(anh.bx*aon.x)+(anh.by*aon.y);let aos=max(length(anh.bx),length(anh.by));let aot=smoothstep(.0005f,.002f,aos);let aou=1f-(.82f*aot);let aov=max(length(anh.cb),length(anh.cc));let aow=1f-smoothstep(.24f,.85f,aov);let _e81=textureDimensions(bark_atlas_b);let aox=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(aow<=0f){let aoy=textureLoad(bark_atlas_b,vec2(0i),aox);return Bcm(ani,0f,1f,vec4f(aoy.xy,0f,0f));}
let _e114=b_hg(aoj);let _e115=b_hg(aop);let _e116=b_hg(aoq);if(_e18<1f){let _e124=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqh=_e124;let _e130=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqj=_e130;}
if(_e18>0f){let _e138=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqi=_e138;let _e139=aqj;let _e145=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqj=mix(_e139,_e145,_e18);}
if(aow<1f){let _e152=textureLoad(bark_atlas_b,vec2(0i),aox);let _e153=aqj;aqj=mix(_e152,_e153,aow);}
let _e156=aqh;let _e157=aqi;let apd=mix(_e156,_e157,_e18);let _e159=b_zd(ang);let apf=mix((.45f*aow)*(1f-aot),1f,_e159);let _e168=b_fj(ang,ans);let _e169=b_fe(_e168,anr);let apg=(aow*_e159)*_e169;let aph=apd.z-.5019608f;let _e176=aqh.x;let _e181=aqi.x;let api=vec2f(mix(-(aoi.y)*(_e176-.5019608f),aoi.x*(_e181-.5019608f),_e18),apd.y-.5019608f)*2.007874f;let apj=aoo-(ani*dot(ani,aoo));let apk=apj*inverseSqrt(max(dot(apj,apj),.000000000000000000000001f));let apl=cross(ani,apk);let apm=apl*sign(dot(apl,aor));let apn=sqrt(max(.02f,1f-dot(api,api)));let apo=smoothstep(0f,.002f,anj);let _e212=b_hd(anj,anh.cg);let _e215=u.bg;let apq=abs(dot(ani,normalize(_e215.xyz-ann)));let apr=mix(.18f,1f,smoothstep(.1f,.58f,apq));let aps=mix(.32f,1f,smoothstep(.1f,.54f,apq));let _e233=b_akw(ang,anr,apf);let apt=max(apg,aow*_e233)*mix(.32f,ank,apo);aqk=api*(apt*apr);if(anp>0f){let _e245=b_uo(anq,anj);let apu=(anp*aow)*max(_e245-apt,0f);if(_e18<1f){let _e258=b_alk(_e114.xy,aop.xy,aoq.xy,anl,_e212);aql=_e258*vec2f(-(aoi.y),1f);}
if(_e18>0f){let _e266=aql;let _e270=b_alk(_e114.zw,aop.zw,aoq.zw,anl,_e212);aql=mix(_e266,_e270*vec2f(aoi.x,1f),_e18);}
let _e276=aqk;let _e277=aql;aqk=_e276+(_e277*apu);}
let _e282=aqk.x;let _e286=aqk.y;aqm=normalize(((ani*apn)+(apk*_e282))+(apm*_e286));let apv=abs(aop)+abs(aoq);let apw=max(1.15f*anm.x,.00001f);let _e308=b_ep(aos/apw);let apx=(((anm.y*aow)*apf)*smoothstep(0f,.001f,anm.x))*_e308;if(apx>0f){if(_e18<1f){let _e319=b_kw(aoj.xy,apw,apv.xy,_e212);aqn=_e319*vec3f(1f,-(aoi.y),1f);}
if(_e18>0f){let _e330=b_kw(aoj.zw,apw,apv.zw,_e212);let apy=_e330*vec3f(1f,aoi.x,1f);let _e336=aqn;aqn=mix(_e336,apy,_e18);}
let _e338=aqn;aqn=_e338*apx;let _e341=aqj.z;let _e343=aqn.x;aqj.z=_e341+(.28f*_e343);let _e347=aqm;let _e349=aqn.y;let _e352=aqn.z;aqm=normalize(_e347-(.3f*((apk*_e349)+(apm*_e352))));}
let _e361=u.bg;let apz=length(_e361.xyz-ann);let aqa=((((1f-smoothstep(1.4f,2.35f,apz))*(1f-smoothstep(.0007f,.0016f,aos)))*smoothstep(.18f,.55f,apq))*aow)*apf;if(aqa>0f){if(_e18<1f){let _e391=b_mc(aoj.xy,apv.xy,aos,apo,ano,_e212);aqo=_e391*vec3f(1f,-(aoi.y),1f);}
if(_e18>0f){let _e402=b_mc(aoj.zw,apv.zw,aos,apo,ano,_e212);let aqb=_e402*vec3f(1f,aoi.x,1f);let _e408=aqo;aqo=mix(_e408,aqb,_e18);}
let aqc=smoothstep(.004f,.02f,anj);let aqd=((aqa*mix(.24f,.56f,apg))*mix(.32f,1f,aqc))*(1f-(.44f*ano));let _e427=aqj.z;let _e431=aqo.x;aqj.z=_e427+((.42f*aqd)*_e431);let _e435=aqj.w;let _e441=aqo.x;aqj.w=_e435+((mix(.26f,.64f,aqc)*aqd)*_e441);let _e444=aqm;let _e448=aqo.y;let _e451=aqo.z;aqm=normalize(_e444-((.86f*aqd)*((apk*_e448)+(apm*_e451))));}
let _e459=aqj;aqp=(2f*apf)*(_e459.zw-vec2(.5019608f));let _e470=b_ep(aos*880f);let aqe=((1f-_e159)*aow)*_e470;if(aqe>0f){let aqf=vec2f(ang*(length(anh.cb)+length(anh.cc)),abs(aon.x)+abs(aon.y));let _e487=b_and(aoi,ane.x,ang,aqf,_e18);let _e488=aqm;aqm=normalize(_e488-((aqe*apr)*((apk*_e487.y)+(apm*_e487.z))));let _e499=aqp.x;aqp.x=_e499+(aqe*(_e487.x+_e487.w));}
let _e505=aqm;let _e513=aqj;let _e516=aqp.x;let _e518=aqp.y;return Bcm(_e505,((aph*apt)*apo)*aps,mix(1f,apd.w,apt*aps),vec4f(_e513.xy,_e516,_e518*aou));}
fn b_art(aqr:vec3f,aqs:f32,aqt:Bcm,aqu:Bch,aqv:vec2f,aqw:vec3f,aqx:f32,aqy:f32,aqz:vec4f,ara:f32)->Bcz{var arr:vec2f=vec2(0f);var ars:bool;let arl=normalize(aqr.yz);if(aqz.z>0f){ars=aqz.y>0f;}else{ars=false;}
let _e24=ars;if _e24{let _e28=b_ahc(arl,aqr.x,aqs,aqv,aqz,b_dx);arr=aqz.z*_e28;}
let arm=1f-smoothstep(.24f,.85f,max(length(aqu.cb),length(aqu.cc)));let arn=mix(1f,.89f,aqy*arm)-(.12f*aqt.cl.z);let aro=vec3f(1.16f,1f,.76f)*aqt.cl.z;let _e65=arr.x;let arp=(aqw*max(vec3(.16f),vec3(1f)+aro))*(1f+(aqz.w*_e65));let _e74=arr.y;let arq=(-.03f*aqz.y)*_e74;let _e87=b_ey(arl);return Bcz(aqt,arp,clamp(aqx*arn,.04f,1f),0f,aqt.ck*(1f-(.12f*ara)),arq,1f,0f,aqu.cd,_e87,abs(aqu.ce)+abs(aqu.cf),0f);}
fn b_asb(aru:f32,arv:f32,arw:f32)->f32{let asa=smoothstep(0f,.1f,arv)*(1f-smoothstep(0f,.05f,arw));return aru*(1f-asa);}
fn b_asl(asc:f32,asd:f32,ase:f32)->f32{let asi=max(ase,0f);let asj=((.5208f*exp(-1.744f*asi))+((asc*.2839f)*exp(-2.376f*asi)))+((asd*.3891f)*exp(-1.619f*asi));let ask=((.754f*exp(-1.62f*asi))+((asc*.5795f)*exp(-2.34f*asi)))+((asd*.3038f)*exp(-1.44f*asi));let _e46=u.bd.x;return mix(asj,ask,_e46);}
fn b_asq(asm_:f32,asn:f32)->f32{return select(asm_,asm_+(.5f*asn),b_dv);}
fn b_asv(asr:f32,ass:f32)->f32{return asr*ass;}
fn b_asy(asw:f32)->f32{let _e8=b_eb(vec2f(asw*53f,(asw*131f)+11f));return _e8;}
fn b_atk(asz:f32,ata:f32,atb:f32,atc:f32)->f32{let ath=ata-asz;let ati=sqrt(max((atc*atc)-((.6f*ath)*ath),0f))/ath;if(ati<.001f){return smoothstep(asz,ata,atb);}
let atj=(atb-asz)/ath;let _e22=b_aeq(atj+(.5f*ati));let _e26=b_aeq(atj-(.5f*ati));return(_e22-_e26)/ati;}
fn b_auc(atl:f32,atm:f32,atn:f32,ato:f32,atp:vec3f,atq:f32,atr:f32)->f32{let _e8=b_atk(atn,atn+ato,atl,atm);let aua=clamp((atl-atn)/(atn+(2f*ato)),0f,1f);let _e21=b_atk(atn+ato,atn+(2.2f*ato),atl,atm);let aub=_e8*(1f-_e21);return(((_e8*atq)+((atp.x*aua)*_e8))+((atp.y*aub)*atq))+(((atp.z*1f)*aub)*smoothstep(0f,.25f,atr));}
fn b_avy(aud:vec2f,aue:f32,auf:f32,aug:f32,auh:vec2f,aui:vec2f,auj:vec4f,auk:vec3f)->Bdj{var avw:f32;var avx:f32;let aut=auk.x;let auu=auj.z;let auv=auj.w;let auw=select(0f,auk.z,b_dv);let _e15=b_asq(auv,auw);let _e17=b_asl(auu,_e15,auk.y);let _e19=b_asv(auj.x,aug);let auz=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return auz;}
let ava=_e19*(1f+max(auj.y,0f));let avb=1f+(3f*auw);let avc=_e19*avb;let avd=max(auh.x,auh.y)/_e19;let ave=1f+max(auj.y,0f);let avf=vec3f((aud*auf)/vec2(avc),aue/ava);let _e71=b_ev(vec2f(dot(avf.xy,vec2f(.9f,-.7f)),avf.z*1.3f),vec2f((auh.x*1.14f)/avc,(auh.y*1.3f)/ava));let _e90=b_ev(vec2f(dot(avf.xy,vec2f(-.6f,1.1f)),avf.z*1.1f),vec2f((auh.x*1.3f)/avc,(auh.y*1.1f)/ava));let avg=vec2f(_e71,_e90);let avh=(avf+vec3f(.9f*(aui-vec2(.5f)),.45f*((aui.x+aui.y)-1f)))+(.55f*vec3f(avg.x-.5f,avg.y-.5f,.5f*(avg.x-avg.y)));let avi=vec3f(avb,avb,ave);let _e123=b_xq(avh,avi,false);let _e125=b_asy(_e123.ah);let avl=(2f*_e125)-1f;let avm=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let avn=1f+(aut*((.4f*avl)+(.75f*avm)));let avo=.2f*max(auk.y,0f);let avp=vec3f(auu,auv,auw);avw=_e123.ag;let _e158=avw;let _e163=b_auc(_e158,avd,avo+.012f,.14f,avp,avn,_e123.ai);avx=_e163;let _e168=u.bd.x;if(_e168>0f){let avq=vec2f(auh.x/avc,auh.y/_e19)*8f;let _e188=b_ev(vec2f(dot(avf.xy,vec2f(.8f,-.6f)),avf.z*ave)*8f,avq);let _e203=b_ev((vec2f(dot(avf.xy,vec2f(-.6f,.8f)),avf.z*ave)*8f)+vec2f(17.3f,29.1f),avq);let _e204=avw;let avt=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_auc(avt,avd,avo+.006f,.06f,avp,avn,_e123.ai);let _e216=avx;let _e220=u.bd.x;avx=mix(_e216,_e215,_e220);let _e222=avw;let _e226=u.bd.x;avw=mix(_e222,avt,_e226);}
let _e228=avw;let avv=clamp(_e228/max(avd,.00001f),0f,1f);let _e235=avx;let _e245=avw;return Bdj(_e235,mix(.5f,_e125,avv),_e125,select(vec3(.5f),avh+(_e123.aj/avi),b_dv),clamp(.5f+(_e245/max(avd,.15f)),.5f,1f));}
fn b_awe(avz:vec3f)->f32{let awb=floor(avz);let _e9=b_eb(awb.xy+(vec2f(37f,17f)*awb.z));let _e21=b_eb((awb.xy+(vec2f(11f,29f)*awb.z))+vec2f(53.1f,91.7f));let _e28=b_asy(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_axh(awf:vec2f,awg:f32,awh:f32,awi:f32,awj:vec2f,awk:vec4f,awl:vec3f)->vec3f{var axe:bool;var axf:bool;var axg:bool;if!(awk.x<=0f){axe=awi<=0f;}else{axe=true;}
let _e16=axe;if!(_e16){axf=awh<=awi;}else{axf=true;}
let _e22=axf;if _e22{return vec3f(.5f,0f,0f);}
let awt=.3f+(.7f*smoothstep(2.5f,20f,awh/awi));let _e41=b_ep(max(awj.x,awj.y)/(awk.x*awt));let awv=smoothstep(1f,2.5f,awh/awi)*smoothstep(0f,.002f,min(awk.x,awi));let aww=awl.z*awv;if(_e41<=0f){let _e56=b_aeh(aww);return vec3f(.5f,_e56,0f);}
let awx=(awf*awh)/vec2(awi);let _e65=b_avy(awx,awg,awi,awt,awj,vec2(.5f),awk,awl);let _e69=b_asq(awk.w,awl.z);let _e71=b_asl(awk.z,_e69,awl.y);let axa=mix(.5f,_e65.df,awv*_e41);let axb=(_e65.de-_e71)*_e41;if false{axg=awl.z<=0f;}else{axg=true;}
let _e86=axg;if _e86{return vec3f(axa,0f,axb);}
let _e90=b_awe(_e65.dh);let _e91=b_aem(aww,_e90);let _e93=b_aem(aww,_e65.dg);let axd=mix(_e91,_e93,_e65.di);let _e96=b_aeh(aww);return vec3f(axa,mix(_e96,axd,_e41),axb);}
fn b_axo(axi:vec3f,axj:vec3f)->vec3f{let _e4=u.ba;let axm=mix(axi,_e4.xyz,axj.z);let _e11=u.az.w;let axn=axm*(1f+(_e11*axj.y));let _e19=u.ay;return mix(axn,_e19.xyz,axj.x);}
fn b_ayt(axp:f32,axq:f32,axr:vec3f,axs:f32,axt:f32,axu:f32,axv:f32,axw:f32,axx:f32,axy:f32,axz:vec2f,aya:f32,ayb:vec2f,ayc:f32)->Baf{var ays:Baf;let _e16=u.bh;let ayr=dot(axr,_e16.xyz);let _e20=b_rb(axp,axq,axr.y,ayr,axs,axt,axu,axv,axw,axx,axy,axz,aya,ayb);ays=_e20;let _e24=ays.ac;let _e25=b_rg(_e24,ayc);ays.ac=_e25;let _e26=ays;return _e26;}
fn b_azi(ayu:Bcm,ayv:f32,ayw:f32,ayx:f32,ayy:f32,ayz:f32,aza:f32)->f32{let _e12=b_tg(ayu.cj,ayu.cl.x,ayu.cl.z,ayv,ayw,ayx,ayy,ayz,aza);return _e12;}
fn b_azq(azj:Bcz,azk:Bcz,azl:f32)->Bcz{let azp=Bcm(normalize(mix(azj.cn.ci,azk.cn.ci,azl)),mix(azj.cn.cj,azk.cn.cj,azl),mix(azj.cn.ck,azk.cn.ck,azl),mix(azj.cn.cl,azk.cn.cl,azl));return Bcz(azp,mix(azj.co,azk.co,azl),mix(azj.cp,azk.cp,azl),mix(azj.cq,azk.cq,azl),mix(azj.cr,azk.cr,azl),mix(azj.cs,azk.cs,azl),mix(azj.ct,azk.ct,azl),mix(azj.cu,azk.cu,azl),mix(azj.cv,azk.cv,azl),mix(azj.cw,azk.cw,azl),mix(azj.cx,azk.cx,azl),mix(azj.cy,azk.cy,azl));}
fn b_bdb(azr:Bbw,azs:Bch,azt:vec2f,azu:f32)->Bcz{var bcj:f32=1f;var bck:bool;var bcl:Bdd;var bcm:vec3f;var bcn:bool;var bco:bool;var bcp:bool;var bcq:Bcm;var bcr:Bcz;var bcs:f32=0f;var bct:vec2f=vec2(0f);var bcu:bool;var bcv:bool;var bcw:vec3f;var bcx:f32;var bcy:f32;var bcz:f32;var bda:f32;let azz=normalize(azr.br);let baa=azr.bu.x;let bab=normalize(azr.bt.yz);let bac=bab*baa;let bad=azs.bx;let bae=azs.by;let baf=azs.bz;let bag=azs.ca;let _e19=u.ap.x;let bah=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bck=_e35>0f;}else{bck=false;}
let _e39=bck;if _e39{let _e51=b_ev(vec2f(dot(bac,vec2f(.8f,.6f)),azr.bt.x)/vec2(bah),azt/vec2(bah));let _e52=bcj;let _e56=u.ap.y;bcj=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_yw(baa,max(azr.bu.y,0f));let _e68=b_za(_e67);let _e71=u.am;let _e75=u.av;let bal=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(baa,_e81);let _e85=u.au;let ban=mix(bal,_e85.xyz,_e82);let _e88=b_zd(baa);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e97=u.bf.w;let _e98=b_fj(baa,_e97);let _e102=u.an.x;let baq=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zi(baa,_e68);let _e110=b_zq(baa,_e68,_e109);let bas=_e88*_e110;let bat=max(azr.bs.y,0f);let bau=azu*smoothstep(1.8f,3.5f,bat/max(baa,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bav=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let baw=saturate(bav+_e146);let _e151=b_yc();let _e158=u.an.x;let _e162=u.bi.x;let _e167=u.ao.y;let _e168=b_aec(azr.bt,baa,azr.bs,azz,azt,bas,_e68*_e151,azr.bv.z,_e158,i32(_e162),_e167,azs);bcl=_e168;let _e171=bcl.da;bcm=mix(_e171,azr.bt,baw*.9f);let _e179=u.bg;let bax=distance(_e179.xyz,azr.bs);if b_dv{bcn=_e88>0f;}else{bcn=false;}
let _e189=bcn;if _e189{bco=bav>0f;}else{bco=false;}
let _e195=bco;if _e195{let _e201=u.ao.z;bcp=_e201>0f;}else{bcp=false;}
let _e205=bcp;if _e205{let _e208=u.bg;let bay=dot(azz,normalize(_e208.xyz-azr.bs));let baz=max(azt.x,azt.y);let _e220=u.az.y;let _e227=u.ao.z;let bba=((.03f*_e220)*bav)*_e227;let _e237=b_ep(baz/max(bba,.00000001f));let bbb=(((1f-smoothstep(3f,8f,bax))*_e237)*smoothstep(.24f,.65f,bay))*baq;if(bbb>0f){let _e246=bcm;let bbc=normalize(_e246.yz);let _e250=bcm.x;let _e251=b_ahx(bbc,_e250,baa,azt);if(_e251>0f){let _e255=bcm.x;let _e257=b_aiv(bbc,_e255,baa,_e68,azt,0f);let _e258=bcm;let _e263=b_ako(_e258,baf,bag,azz,bad,bae,azr.bs,_e257-_e251,vec2f(_e257,0f),baa,_e68,azt);let _e264=bcm;bcm=mix(_e264,_e263,bbb);}
}
}
let _e267=bcl;let _e271=u.an.x;let _e278=u.bi.x;let _e282=u.be;let _e290=u.an.x;let _e294=u.bf.w;let _e295=b_aqq(azr.bt,_e267,baa,azs,azz,_e88*_e271,mix(.32f,_e93,_e88),i32(_e278),_e282.xy,azr.bs,mix(1f,baw,_e88),_e109,bas,_e290,_e294);bcq=_e295;if(_e88<1f){let _e301=bcq;let _e302=bcj;let _e307=u.am.w;let _e310=u.az;let _e311=b_art(azr.bt,baa,_e301,azs,azt,ban*_e302,_e307,_e82,_e310,azu);bcr=_e311;if(_e88<=0f){let _e314=bcr;return _e314;}
}
let _e315=bcm;let bbg=normalize(_e315.yz);let _e321=u.az.y;let bbh=((.05f*_e321)*bav)*smoothstep(.55f,1.2f,bax);let bbi=max(azt,vec2(bbh));let _e336=u.bc.x;let _e340=u.bc.y;let _e344=u.ba.w;let _e345=bcs;let _e346=b_asb(_e340,_e344,_e345);let _e349=u.bc;let bbj=vec4f(_e336,_e346,_e349.zw);let _e353=bcm.x;let _e357=u.an.x;let _e360=u.ao;let _e365=u.ba.w;let _e367=b_axh(bbg,_e353,baa,_e357,bbi,bbj,vec3f(_e360.xw,_e365));if b_dv{let _e377=u.az.z;bcu=_e377>0f;}else{bcu=false;}
let _e381=bcu;if _e381{let _e387=u.az.y;bcv=_e387>0f;}else{bcv=false;}
let _e391=bcv;if _e391{let _e395=u.az.z;let _e397=bcm.x;let _e400=u.az;let _e402=b_ahc(bbg,_e397,baa,bbi,_e400,b_dx);bct=_e395*_e402;}
let _e406=bcq.cl.y;let _e410=u.ay.w;let bbl=_e406*_e410;let _e413=bct.x;let _e416=b_axo(ban,vec3f(bbl,_e413,_e367.y));bcw=_e416;let _e419=bcq.cj;let bbm=max(_e419,0f);let _e423=bcq.cj;let bbn=max(-(_e423),0f);let _e427=bcw;let bbo=dot(_e427,vec3f(.2126f,.7152f,.0722f));let _e434=bcw;let _e438=u.as_;let bbp=(vec3(bbo)-_e434)+_e438.xyz;let _e443=u.bh;let bbq=smoothstep(-.45f,.65f,-(dot(azz,_e443.xyz)));let _e452=u.bh;let bbr=saturate(.5f-(.5f*dot(azz,_e452.xyz)));let bbs=bbr*mix(.55f,1f,1f-smoothstep(0f,2.5f,bat));let _e469=bcw;let _e472=u.aq;let _e477=u.aq.w;let _e483=u.ar;let _e488=u.ar.w;let _e493=u.as_.w;let _e500=u.at;let _e505=u.at.w;let bbt=((_e469+((_e472.xyz*_e477)*bbn))+(((_e483.xyz*_e488)+(bbp*_e493))*bbm))+((_e500.xyz*_e505)*bbs);let _e512=u.ao.x;bcx=_e512*((2f*_e367.x)-1f);let _e521=bcq.cj;let bbu=smoothstep(-.18f,.14f,_e521);let bbv=smoothstep(.015f,.003f,max(azt.x,azt.y));bcy=_e367.z;let _e535=bcy;let _e540=bcx;let bbw=vec3(1f+((.1f*baq)*_e535))+(((_e540*mix(.28f,.62f,bbu))*mix(1f,.45f,bbv))*vec3f(.32f,.27f,.19f));let bbx=1f-smoothstep(0f,.22f+baa,bat);let _e561=bcj;let _e563=bcq.ck;let _e567=u.am.w;let _e575=u.bf.x;let _e576=b_ayt(bat,baa,azz,_e561,bbn,_e563,bau,_e567,bbl,azr.bv.x,bac,azr.bt.x,azt,_e575);let bbz=_e576.ad;let _e580=bcq.cl.z;let _e586=u.ap.y;let _e592=u.ap.x;let _e599=bcq.cl.w;let bca=(1f+_e580)+(((.6f*_e586)*smoothstep(0f,.02f,_e592))*_e599);let _e603=bcj;let bcb=saturate((((bbt*bbw)*_e603)*bca)*_e576.aa)*(1f-(.28f*bbz));let bcc=mix(bcb,_e576.ab,_e576.ac);if(_e576.ac>.001f){let bcd=normalize(azz+vec3f(0f,.48f,0f));let _e628=bcq.ci;bcq.ci=normalize(mix(_e628,bcd,.52f*_e576.ac));}
let bce=max(bbx,bau);let _e636=bcq.ck;let _e640=u.ap.z;bcz=_e636*(1f-(_e640*bce));let _e649=u.bc.x;let _e655=u.ba.w;let _e657=bcy;let bcf=((.018f*_e649)*_e655)*_e657;let _e662=u.az.y;let _e666=bct.y;let bcg=baq*(((-.03f*_e662)*_e666)+bcf);let _e670=bcq;let _e674=u.am.w;let _e678=u.an.z;let _e679=b_azi(_e670,_e674,_e678,_e68,_e67,bbl,bbz);bda=_e679;let _e681=bda;bda=mix(_e681,.95f,.85f*_e576.ac);let _e690=u.bf.w;let _e691=b_fj(baa,_e690);let _e695=u.an.x;let _e696=b_fe(_e691,_e695);let _e700=u.an.x;let bch=(_e696*smoothstep(.015f,.032f,_e700))*(1f-smoothstep(.08f,.35f,baw));let _e711=bcq;let _e712=bda;let _e713=bcz;let _e715=bcl.dc;let _e717=bcl.db;let _e718=b_ey(bab);let bci=Bcz(_e711,bcc,_e712,bbl,_e713,bcg,_e715,bch,_e717,_e718,abs(azs.ce)+abs(azs.cf),_e576.ac);if(_e88<1f){let _e728=bcr;let _e729=b_azq(_e728,bci,_e88);return _e729;}
return bci;}
fn b_bdj(bdc:f32,bdd:vec3f,bde:vec3f)->vec2f{let bdi=.22f*max(length(bdd),length(bde));let _e8=dpdx(bdc);let _e9=dpdy(bdc);return clamp(vec2f(_e8,_e9),vec2(-(bdi)),vec2(bdi));}
fn b_bec(bdk:vec3f,bdl:vec3f,bdm:vec3f,bdn:vec3f,bdo:f32,bdp:f32)->vec3f{let bdw=cross(bdn,bdk);let bdx=cross(bdk,bdm);let bdy=dot(bdm,bdw);let _e11=u.bg;let bdz=abs(dot(bdk,normalize(_e11.xyz-bdl)));let bea=(bdo*bdw)+(bdp*bdx);let beb=normalize(bdk-((bea*sign(bdy))/vec3(max(abs(bdy),.0000000001f))));return normalize(mix(bdk,beb,smoothstep(0f,.6f,bdz)));}
fn b_bhn(bed:vec3f,bee:vec3f,bef:vec3f,beg:Bcm,beh:f32,bei:f32,bej:f32,bek:f32,bel:f32,bem:vec4f,ben:f32,beo:vec4f,bep:vec4f,beq:f32,ber:f32,bes:vec2f,bet:vec2f,beu:f32)->Bdq{var bhe:vec3f;var bhf:vec3f;var bhg:f32;var bhh:f32=1f;var bhi:f32;var bhj:f32=0f;var bhk:f32;var bhl:vec3f;var bhm:bool;let _e20=u.bh;let bfn=_e20.xyz;let _e24=u.bg;let bfo=_e24.xyz-bee;let bfp=length(bfo);let bfq=normalize(bfo);let bfr=1f-smoothstep(24f,36f,bfp);bhe=bed;bhf=bef;bhg=beh;bhi=bei;bhk=bek;if(bfr>0f){bhj=saturate(-2.4f*beg.cj)*bfr;let bfs=dot(bef,vec3f(.3f,.6f,.1f));let _e55=bhf;let _e60=bhg;let _e61=b_sl(_e55,beg.cj,beg.ck,beg.cl.w,bel,bfr,_e60,bep,beq);bhf=_e61.xyz;bhg=_e61.w;let _e70=bhe;let bfu=(((((bel*(1f-smoothstep(5.5f,8.5f,bfp)))*smoothstep(.24f,.56f,abs(dot(_e70,bfq))))*smoothstep(.008f,.095f,beg.cj))*smoothstep(.55f,.88f,beg.ck))*(1f-(.85f*ber)))*bfr;if(bfu>.005f){let _e97=b_ow(bem,ben,beo,beg.cl.w,bes,bet,beu);let bfw=_e97.x*bfu;if(bfw>.001f){let bfx=vec3f(.26f,.29f,.23f)*clamp((bfs*2f)+.42f,.48f,1.25f);let _e114=bhf;bhf=mix(_e114,bfx,.6f*bfw);let _e118=bhk;bhk=max(_e118,bfw);let _e129=bhe.y;let bfy=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bhe;let bfz=normalize(cross(bfy,_e134));let _e137=bhe;let bga=cross(_e137,bfz);let bgb=(.22f*bfu)*(1f-smoothstep(2f,5f,bfp));let _e147=bhe;bhe=normalize(_e147-(bgb*((bfz*_e97.y)+(bga*_e97.z))));}
}
let bgc=clamp(bep.w*smoothstep(.01f,.25f,-(beg.cj)),0f,1f);let _e166=bhj;let bgd=(_e166*smoothstep(.58f,.84f,beh))*(1f-(.75f*bgc));let _e176=bhj;let bge=_e176*(1f-smoothstep(.58f,.8f,beh));let _e183=bhg;let _e184=bhk;bhg=saturate(_e183+(bfr*(((.14f*_e184)-(.1f*beg.cl.z))-(.08f*beg.cl.w))));let _e200=bhg;let _e201=bhk;bhg=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bhg;bhg=mix(_e207,.95f,saturate(.85f*ber));let _e213=bhg;bhg=mix(_e213,.94f,bgd);let _e216=bhg;bhg=mix(_e216,.55f,.65f*bge);let _e221=bhi;bhi=max(_e221,.03f*bge);let _e225=bhi;let _e230=bhk;bhi=_e225*(((1f-(.86f*bgd))*(1f-(.82f*_e230)))*(1f-(.88f*ber)));let _e242=bhe;let _e243=bhg;let _e244=b_mr(_e242,bfq,bfn,_e243);bhh=mix(1f,_e244,bfr);}
let _e247=bhf;let _e248=bhh;bhl=_e247*_e248;let _e251=bhe;let bgf=dot(_e251,bfn);let _e253=bhe;let bgg=dot(_e253,bfq);let bgh=1f-saturate(bgg);let _e258=bhg;let _e264=bhj;let bgi=((smoothstep(.62f,.94f,_e258)*beg.ck)*(1f-(.85f*_e264)))*bfr;let bgj=(ber*.92f)*bfr;let bgk=max(bgi,bgj);let _e275=bhf;let bgl=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bgm=vec3f(.18f,.24f,.06f);let bgn=mix(bgl,bgm,saturate(ber*1.15f));let bgo=mix(.11f,.24f,ber);let bgp=bgn*((pow(bgh,mix(4.2f,3f,ber))*bgk)*bgo);if(min(bgf,bgg)>0f){bhm=bej>0f;}else{bhm=false;}
let _e313=bhm;if _e313{let bgq=normalize(bfn+bfq);let _e316=bhe;let bgr=saturate(dot(_e316,bgq));let _e319=bhi;if(_e319>0f){let bgs=1f-saturate(dot(bgq,bfq));let bgt=((((bgs*bgs)*bgs)*bgs)*bgs)*smoothstep(0f,.02f,bei);let _e334=bhi;let bgu=mix(_e334,1f,bgt)*(1f-((bfr*saturate(-3f*beg.cj))*.7f));let _e347=bhg;let _e348=bhg;let bgv=max(.08f,_e347*_e348);let bgw=1f-((bgr*bgr)*(1f-(bgv*bgv)));let bgx=bgv*bgv;let bgy=vec2f(bgf,bgg)*sqrt(vec2(bgx)+((1f-bgx)*vec2f(bgg*bgg,bgf*bgf)));let bgz=.5f/max(bgy.x+bgy.y,.000001f);let bha=((bgv*bgv)*bgz)/(bgw*bgw);let _e382=bhl;bhl=mix(_e382,vec3(bha),bgu);}
if(bgk>.001f){let _e390=b_my(mix(.55f,.72f,ber),bgr);let bhc=.25f/max((bgf+bgg)-(bgf*bgg),.12f);let bhd=(((pow(bgh,mix(3f,2.4f,ber))*_e390)*bhc)*bgk)*mix(.14f,.26f,ber);let _e409=bhl;bhl=_e409+(bgn*bhd);}
}
let _e412=bhf;let _e413=bhl;let _e414=bhg;let _e415=bhi;let _e416=bhe;return Bdq(_e412,_e413,_e414,_e415,bgp,_e416);}
fn b_bhs(bho:f32,bhp:f32)->f32{return min(1f,bho*(2.1f-(1.45f*bhp)));}
fn tree_bark(bht:vec3f,bhu:vec4f,bhv:vec3f,bhw:vec3f,bhx:vec3f,bhy:mat4x4f,bhz:mat4x4f,bia:mat4x4f,bib:mat4x4f,bic:mat4x4f)->mat4x4f{var bjb:vec3f;var bjc:bool;var bjd:bool;let bin=vec4(0f);u=Bbq(bhy[0],bhy[1],bhy[2],bhy[3],bhz[0],bhz[1],bhz[2],bhz[3],bia[0],bia[1],bia[2],bia[3],bib[0],bib[1],bib[2],bib[3],bic[0],bic[1],bic[2],bic[3],vec4f(bhw,1f),vec4f(bhx,0f),vec4(0u),bin,bin,bin,bin,bin,bin,bin);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_xv(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bio=bhu.w;let bip=normalize(bhu.yz);let biq=bip*bio;let bir=Bbw(bhv,bht,vec3f(bhu.x,bip),vec4f(bio,bht.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(biq);let _e94=dpdy(biq);let _e98=fwidth(bhu.x);let bis=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_ya(_e103,_e107);let _e109=b_yc();let bit=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_fe(bio,_e123);let _e126=b_yr(bht,bir.bt,bio,_e115,_e119,_e124*bit);let _e128=b_bdb(bir,_e126,bis,0f);let _e130=dpdx(bht);let _e131=dpdy(bht);let _e132=b_bdj(_e128.cs,_e130,_e131);bjb=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bjd=_e151>0f;}else{bjd=true;}
let _e155=bjd;bjc=_e155;}else{bjc=false;}
let _e157=bjc;if _e157{let _e158=bjb;let _e159=dpdx(bht);let _e160=dpdy(bht);let _e163=b_bec(_e158,bht,_e159,_e160,_e132.x,_e132.y);bjb=_e163;}
let _e164=bjb;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_hd(_e189,_e193);let _e196=b_bhn(_e164,bht,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,biq,bhu.x);let biy=max(-(_e128.cn.cj),0f);let biz=max(dot(_e196.dp,bhx),0f);let _e209=u.ao.y;let _e210=b_bhs(biy,biz);let bja=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*bja,_e196.dn,0f,0f),bin);}`;
