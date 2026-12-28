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
fn b_hs(hq:vec2f)->vec2f{return vec2f((.8f*hq.x)-(.6f*hq.y),(.6f*hq.x)+(.8f*hq.y));}
fn b_hv(ht:vec2f)->f32{return min(.48f/ht.y,1f);}
fn b_in(hw:vec2f,hx:f32,hy:f32,hz:vec2f)->vec4f{let ie=hw*hy;let if_=smoothstep(.08f,.28f,hy);let _e17=b_hs(vec2f(dot(ie,vec2f(.62f,-.48f)),(hx*.58f)+11.3f));let _e18=b_em(_e17);let ig=_e18-.5f;let _e30=b_hs(vec2f(dot(ie,vec2f(-.44f,.66f))+7.1f,hx*.52f));let _e31=b_em(_e30);let ih=_e31-.5f;let ii=vec2f(.24f*ig,.22f*ih)*if_;let _e47=b_hs(vec2f(dot(ie,vec2f(5.1f,3.7f)),hx*2.3f));let _e48=b_em(_e47);let ij=_e48-.5f;let ik=((ie/vec2(hz.x))+vec2(.114f*ij))+vec2(ii.x);let _e67=b_hv(hz);let il=(hx/hz.y)+(((.19f*ij)+ii.y)*_e67);let im=.32f*(.36f/hz.x);let _e88=b_hp(vec4f(ik.x,il+(im*ie.y),ik.y+.37f,(il-(im*ie.x))+.57f));return _e88;}
fn b_jj(io:vec2f,ip:f32,iq:f32,ir:vec2f,is:f32)->vec4f{var ji:vec4f;let _e5=b_in(io,ip,iq,ir);ji=_e5;let iy=clamp(is,0f,1f)*smoothstep(.035f,.12f,iq);if(iy>.001f){let iz=io*iq;let ja=dot(iz,vec2f(3.4f,-2.6f))+(ip*1.9f);let jb=dot(iz,vec2f(2.1f,3.1f))-(ip*1.35f);let jc=smoothstep(.28f,.92f,sin(jb)*sin((ja*.65f)+1.1f));let jd=((.105f*iy)*jc)*cos(ja);let _e46=b_hv(ir);let je=(((-.072f*_e46)*iy)*jc)*sin(jb);let jf=dot(iz,vec2f(-2.8f,3.6f))+(ip*1.15f);let jg=smoothstep(.42f,.96f,cos(jf)*sin((ip*2.4f)-(ja*.4f)));let jh=((.068f*iy)*jg)*sin(jf);let _e76=ji;ji=_e76+vec4f(jd+jh,je,-(jd+jh),je);}
let _e82=ji;return _e82;}
fn b_kc(jk:vec2f,jl:vec2f)->vec3f{let jo=floor(jk);let jp=fract(jk);let _e7=b_eg(jo,vec2<i32>(0i,0i));let _e8=b_eb(_e7);let _e12=b_eg(jo,vec2<i32>(1i,0i));let _e13=b_eb(_e12);let _e17=b_eg(jo,vec2<i32>(0i,1i));let _e18=b_eb(_e17);let _e22=b_eg(jo,vec2<i32>(1i,1i));let _e23=b_eb(_e22);let ju=(jp*jp)*(vec2(3f)-(2f*jp));let jv=(6f*jp)*(vec2(1f)-jp);let jw=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),ju.x);let jx=mix(jw.x,jw.y,ju.y);let jy=jv*vec2f(mix(_e13-_e8,_e23-_e18,ju.y),jw.y-jw.x);let jz=jl*jl;let ka=vec2(1f)/(vec2(1f)+(.13461539f*jz));let kb=vec2(1f)/(vec2(1f)+(.41666666f*jz));return vec3f(.5f+(((jx-.5f)*ka.x)*ka.y),(jy*kb)*ka.yx);}
fn b_kz(kd:vec2f,ke:f32,kf:vec2f,kg:vec2f)->vec3f{var ky:vec3f;let kl=kg/vec2(ke);let km=kl*vec2f(1.65f,.23f);let kn=kf*km;let _e16=b_ep(.5f*max(kn.x,kn.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_kc(kd*km,kn);ky=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let kq=kf*(2.7f*kl);let _e41=b_ep(.5f*max(kq.x,kq.y));if(_e41>0f){let _e47=b_kc(kd*(2.7f*kl),kq);let _e48=ky;ky=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let kt=kl*vec2f(13f,4f);let ku=kf*kt;let _e69=b_ep(max(ku.x,ku.y));if(_e69>0f){let kw=(kd*kt)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_kc(kw,ku);let _e80=ky;ky=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=ky;return _e93;}
fn b_mf(la:vec2f,lb:vec2f,lc:f32,ld:f32,le:f32,lf:vec2f)->vec3f{var me:vec3f=vec3(0f);let lm=ld*(1f-(.92f*le));let ln=lf/vec2f(.36f,.48f);let lo=mix(vec2f(42f,290f),vec2f(225f,38f),lm)*ln;let lp=lb*lo;let _e29=b_ep(.85f*max(lp.x,lp.y));if(_e29>0f){let _e36=b_kc(la*lo,lp);let _e42=b_ep(1.6f*max(lp.x,lp.y));let lt=_e36.x-.5f;let lu=mix(lt,(.19f-abs(lt))*1.4f,.55f*_e42);let lv=mix(1f,1.35f*clamp(-(lt)*6f,-1f,1f),.45f*_e42);let _e66=me;me=_e66+(_e29*vec3f(lu,(_e36.y*lv)*mix(.3f,.82f,lm),(_e36.z*lv)*mix(.72f,.26f,lm)));}
let lw=mix(vec2f(175f,620f),vec2f(620f,230f),lm)*ln;let lx=lb*lw;let _e96=b_ep(.95f*max(lx.x,lx.y));let ly=_e96*(1f-smoothstep(.00035f,.0014f,lc));if(ly>0f){let _e110=b_kc((la*lw)+vec2f(7.3f,13.1f),lx);let _e111=me;me=_e111+(ly*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let ma=mix(vec2f(460f,1420f),vec2f(1480f,520f),lm)*ln;let mb=lb*ma;let _e140=b_ep(.95f*max(mb.x,mb.y));let mc=_e140*(1f-smoothstep(.00018f,.00072f,lc));if(mc>0f){let _e154=b_kc((la*ma)+vec2f(-19.4f,27.8f),mb);let _e155=me;me=_e155+(mc*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,lm),_e154.z*mix(1.2f,.48f,lm)));}
let _e174=me;return _e174;}
fn b_mu(mg:vec3f,mh:vec3f,mi:vec3f,mj:f32)->f32{let mo=saturate(dot(mg,mi));let mp=saturate(dot(mg,mh));let mq=max(0f,dot(mh,mi)-(mo*mp));let mr=(.36f*mj)*mj;let ms=1f-((.5f*mr)/(mr+.33f));let mt=(.45f*mr)/(mr+.09f);return ms+((mt*mq)/max(.22f,max(mo,mp)));}
fn b_nb(mv:f32,mw:f32)->f32{let mz=1f/max(mv,.18f);let na=max(1f-(mw*mw),.0001f);return((2f+mz)*pow(na,.5f*mz))/6.2831855f;}
fn b_og(nc:vec2f,nd:vec2f,ne:f32,nf:vec2f)->vec3f{let nk=vec2f(11f,14f)*(nf/vec2f(.36f,.48f));let nl=max(nd.x*nk.x,nd.y*nk.y);let _e21=b_ep(nl*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let no=nc*nk;let np=floor(no);let _e34=b_eb(np+vec2f(89.2f,23.4f));let nq=smoothstep(.68f,.82f,_e34);if(nq<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_eb(np+vec2f(17.3f,41.9f));let _e54=b_eb(np+vec2f(53.1f,11.7f));let nt=((no-np)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let nu=dot(nt,nt);if(nu>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let nv=sqrt(nu);let nw=atan2(nt.y,nt.x);let nx=_e49*6.2831855f;let ny=((1f+(.18f*cos((5f*nw)+nx)))+(.12f*sin((9f*nw)-nx)))+(.1f*clamp(ne,-.5f,.5f));let nz=(.16f+(.13f*_e54))*ny;let oa=max(nl*.95f,nz*.22f);let ob=1f-smoothstep(nz-oa,nz+(.4f*oa),nv);let oc=smoothstep(nz*.55f,nz*.88f,nv)*ob;let od=ob*((.72f+(.35f*oc))+(.22f*clamp(ne,-.4f,.4f)));let oe=nt/vec2(max(nv,.02f));let of_=((oc*(1f-smoothstep(nz*.84f,nz+(.35f*oa),nv)))*nq)*_e21;return vec3f(mix(.038f,saturate(od)*nq,_e21),oe.x*of_,oe.y*of_);}
fn b_oz(oh:vec4f,oi:f32,oj:vec4f,ok:f32,ol:vec2f,om:vec2f,on:f32)->vec3f{var oy:vec3f=vec3(0f);let _e16=b_em(vec2f(dot(om,vec2f(.72f,-.54f)),(on*.65f)+4.3f));let _e26=b_em(vec2f(dot(om,vec2f(-.48f,.86f))+13.7f,on*1.35f));let ox=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(ox<=.005f){return vec3(0f);}
if(oi<1f){let _e46=b_og(oh.xy,oj.xy,ok,ol);oy=_e46;}
if(oi>0f){let _e49=oy;let _e52=b_og(oh.zw,oj.zw,ok,ol);oy=mix(_e49,_e52,oi);}
let _e54=oy;return _e54*ox;}
fn b_re(pa:f32,pb:f32,pc:f32,pd:f32,pe:f32,pf:f32,pg:f32,ph:f32,pi:f32,pj:f32,pk:f32,pl:vec2f,pm:f32,pn:vec2f)->Baf{var rb:bool;var rc:bool;var rd:bool;let qc=clamp(pk,0f,1f);let qd=smoothstep(-.42f,.65f,-(pd));let qe=(smoothstep(.1f,.82f,pd)*smoothstep(.45f,2.8f,pa))*pi;let qf=smoothstep(.12f,.7f,pc);let qg=smoothstep(.018f,.095f,pb);let qh=qg*(1f-smoothstep(.2f,(2.6f+pb)+(1.5f*qc),pa));if(qh<=0f){rb=ph<=.001f;}else{rb=false;}
let _e52=rb;if _e52{rc=pa>.36f;}else{rc=false;}
let _e58=rc;if _e58{rd=qe<=.01f;}else{rd=false;}
let _e64=rd;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let qi=vec2f(dot(pl,vec2f(.76f,-.65f)),pm)*4.4f;let _e84=b_ev(qi,pn*4.4f);let qk=vec2f(dot(pl,vec2f(-.55f,.83f))+3.7f,pm)*14f;let _e96=b_ev(qk,pn*14f);let _e113=b_ev(vec2f(dot(pl,vec2f(.82f,.57f))*12f,pm*1.15f),vec2f(pn.x*12f,pn.y*1.15f));let qn=clamp(((.46f*qd)+(.86f*qf))+(.8f*qc),0f,1f);let qo=((((_e84+(.24f*(_e96-.5f)))+(.34f*pf))+(.32f*(1f-pg)))+(.2f*pj))+(.42f*qc);let qp=smoothstep(.32f,.78f,qo);let qq=clamp((((qh*qn)*pi)*qp)*(((.44f+(.38f*(1f-pe)))+(.36f*qf))+(.48f*qc)),0f,.84f);let qr=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*qf),0f,1f));let qs=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,pb);let qt=clamp((((.62f*ph)*(.5f+(.5f*_e113)))+((((qh*(1f-pg))*.28f)*qs)*(.55f+(.45f*qd))))+((((qg*qd)*.14f)*qs)*(1f-smoothstep(1.2f,6f,pa))),0f,.56f);let qu=(.23f+(.12f*_e84))+(.16f*qc);let qv=smoothstep(.015f,.085f,pb)*(1f-smoothstep(.01f,qu,pa));let qw=(smoothstep(.01f,.1f,pb)*(1f-smoothstep(.12f,(.85f+pb)+(.5f*qc),pa)))*saturate(((.65f+pf)+(1f-pe))+(.45f*qc));let qx=clamp(max(qw,max(.76f*qv,.52f*qt)),0f,1f);let qy=vec3(1f)+((qe*((.09f*smoothstep(.35f,.85f,_e84))*(1f-pf)))*vec3f(1.05f,1f,.92f));let qz=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qv);let ra=vec3(1f-(.4f*qt));return Baf((qy*qz)*ra,qr,qq,qx,qt);}
fn b_rj(rf:f32,rg:f32)->f32{return 1f-pow(1f-rf,(4f*rg)*rg);}
fn b_so(rk:vec3f,rl:f32,rm:f32,rn:f32,ro:f32,rp:f32,rq:f32,rr:vec4f,rs:f32)->vec4f{var sm:vec3f;var sn:f32;sm=rk;sn=rq;if(rp>0f){let sc=saturate(-2.4f*rl)*rp;let sd=saturate(2.8f*rl)*rp;let se=dot(rk,vec3f(.3f,.6f,.1f));let sf=(sc*smoothstep(.94f,.3f,rm))*ro;let sg=vec3f(.3f,.135f,.055f)*clamp((se*3.4f)+.26f,.3f,1.45f);let _e43=sm;sm=mix(_e43,sg,.54f*sf);let sh=clamp(rr.w,0f,1f);let si=1f-(.55f*clamp(rs,0f,1f));let sj=clamp(((sh*sf)*si)*1.15f,0f,.92f);let _e65=sm;sm=mix(_e65,rr.xyz,sj);let _e68=sn;let _e69=sn;sn=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*sj);let _e78=sm;sm=_e78*(vec3(1f)-(sc*vec3f(.11f,.2f,.28f)));let sk=1f+(.45f*clamp(rs,0f,1f));let sl=(vec3(se*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=sm;sm=mix(_e108,sl,clamp((.28f*sk)*sd,0f,.52f));let _e116=sn;sn=mix(_e116,clamp(.9f+(.06f*clamp(rs,0f,1f)),.9f,.97f),sd);let _e128=sm;sm=_e128*(1f+((rp*ro)*clamp(.2f*rn,-.18f,.22f)));}
let _e139=sm;let _e140=sn;return vec4f(_e139,_e140);}
fn b_tj(sp:f32,sq:f32,sr:f32,ss:f32,st:f32,su:f32,sv:f32,sw:f32,sx:f32)->f32{let th=saturate(-1.85f*sp);let ti=ss+(st*(((th*(.5f+(.5f*su)))-(1.4f*sp))+(.36f*sr)));return saturate((mix(ti,sq,sv)+((.55f*st)*sw))-(.28f*sx));}
fn b_ts(tk:f32,tl:f32,tm:f32,tn:f32)->f32{let _e6=b_fs(tk,tl,tm);return(1.8f*tn)*_e6;}
fn b_tv(tt:f32)->f32{return smoothstep(.14f,.24f,tt);}
fn b_uc(tw:f32,tx:f32,ty:f32)->f32{let _e3=b_tv(ty);return(_e3*smoothstep(.025f,.065f,tw))*smoothstep(.005f,.01f,tx);}
fn b_uf(ud:f32)->f32{return max(4f*ud,.005f);}
fn b_um(ug:f32,uh:vec2f,ui:f32)->f32{return log2(max(((.75f*ug)*ui)/min(uh.x,uh.y),1f));}
fn b_ur(un:f32,uo:f32)->f32{return un/max(.0066f,.45f*uo);}
fn b_vj(us:f32,ut:f32,uu:f32,uv:f32,uw:f32,ux:f32,uy:f32)->f32{let vg=min(uw,.085f)*smoothstep(.015f,.11f,uv);let vh=smoothstep(.6f,2f,ut/max(uu,.000001f));let vi=mix(1f-smoothstep(3.5f,8f,us),vh,uy);let _e30=b_ep(uu/max(.0001f,.84f*vg));return(vi*_e30)*smoothstep(.32f,.88f,ux);}
fn b_vs(vk:f32,vl:f32,vm:f32,vn:f32)->f32{return mix(vm,vn,vk/max(vk-vl,.000001f));}
fn b_wc(vt:f32,vu:f32,vv:f32,vw:f32)->f32{let wb=(vt-vu)-(vv*vw);return smoothstep(.025f,.12f+(vv*.13f),wb);}
fn b_wm(wd:f32,we:f32,wf:f32,wg:f32)->f32{let wl=((wd*we)*smoothstep(0f,.22f,wf))*wg;return 1f-(.72f*wl);}
fn b_wr(wn:vec3f)->vec2f{var wq:u32;let wp=bitcast<vec3<u32>>(vec3<i32>(wn));wq=(((wp.x*2654435769u)+(wp.y*2246822507u))+(wp.z*3266489909u))+1757159915u;let _e17=wq;let _e18=wq;wq=(_e17^(_e18>>16u))*2146121005u;let _e24=wq;let _e25=wq;wq=(_e24^(_e25>>15u))*2221713035u;let _e31=wq;let _e32=wq;wq=_e31^(_e32>>16u);let _e36=wq;let _e40=wq;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_wu(ws:vec2f)->f32{return fract((ws.x*91.6875f)+(ws.y*13.875f));}
fn b_xv(wv:vec3f,ww:vec3f,wx:bool,wy:f32)->Bal{var xk:f32=4096f;var xl:f32=4096f;var xm:vec3f=vec3(0f);var xn:vec3f=vec3(0f);var xo:f32=0f;var xp:i32=-1i;var xq:i32;var xr:i32;var xs:vec3f;var xt:f32;var xu:f32;let xd=vec3<i32>(floor(wv));loop{let _e20=xp;if(_e20<=1i){}else{break;}
{xq=-1i;loop{let _e25=xq;if(_e25<=1i){}else{break;}
{xr=-1i;loop{let _e30=xr;if(_e30<=1i){}else{break;}
{let _e33=xr;let _e34=xq;let _e35=xp;let xe=vec3f(xd+vec3<i32>(_e33,_e34,_e35));xs=vec3f();xt=f32();xu=f32();if wx{let _e45=b_wr(xe);xs=vec3f(_e45,fract((_e45.x*43.6875f)+(_e45.y*71.3125f)));xt=mix(1f-wy,1f+wy,fract((_e45.x*17.3125f)+(_e45.y*31.125f)));let _e68=b_wu(_e45);xu=_e68;}else{let _e76=b_eb(xe.xy+(vec2f(37f,17f)*xe.z));let _e88=b_eb((xe.xy+(vec2f(11f,29f)*xe.z))+vec2f(53.1f,91.7f));xs=vec3f(_e76,_e88,fract((_e76*43.7f)+(_e88*71.3f)));xt=mix(.72f,1.28f,fract((_e76*17.3f)+(_e88*31.1f)));xu=fract((_e76*91.7f)+(_e88*13.9f));}
let _e114=xs;let xi=(((xe+vec3(.15f))+(.7f*_e114))-wv)*ww;let _e121=xt;let _e122=xt;let xj=dot(xi,xi)/(_e121*_e122);let _e125=xk;if(xj<_e125){let _e127=xk;xl=_e127;let _e128=xm;xn=_e128;xk=xj;xm=xi;let _e129=xu;xo=_e129;}else{let _e130=xl;if(xj<_e130){xl=xj;xn=xi;}
}
}
continuing{let _e133=xr;xr=_e133+1i;}
}
}
continuing{let _e136=xq;xq=_e136+1i;}
}
}
continuing{let _e139=xp;xp=_e139+1i;}
}
let _e141=xl;let _e143=xk;let _e148=xn;let _e149=xm;let _e155=xo;let _e157=xm.z;let _e162=xn;let _e163=xm;let _e164=xn;return Bal((.5f*(sqrt(_e141)-sqrt(_e143)))/max(length(_e148-_e149),.001f),_e155,_e157/max(ww.z,.001f),_e162,_e163-_e164);}
fn b_ya(xw:f32,xx:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xw))*(1f-smoothstep(0f,.35f,xx)));}
fn b_yf(yb:f32,yc:f32)->f32{return smoothstep(.012f,.032f,yb)*(1f-(.8f*yc));}
fn b_yh()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let yg=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(yg+_e23));}
fn b_yw(yi:vec3f,yj:vec3f,yk:f32,yl:f32,ym:f32,yn:f32)->Bch{let yu=normalize(yj.yz);let _e9=b_hd(yl,ym);let _e10=b_jj(yu,yj.x,yk,_e9,yn);let _e11=dpdx(yi);let _e12=dpdy(yi);let _e13=dpdx(yj);let _e14=dpdy(yj);let _e15=dpdx(yu);let _e16=dpdy(yu);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,ym);}
fn b_zb(yx:f32,yy:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gj(yx,yy,_e5,_e9,_e13,_e17);return _e18;}
fn b_zf(zc:f32)->f32{var ze:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;ze=_e26>0f;}else{ze=true;}
let _e30=ze;return select(_e4,mix(_e8,_e12,zc),_e30);}
fn b_zi(zg:f32)->f32{return smoothstep(.004f,.015f,zg);}
fn b_zn(zj:f32,zk:f32)->f32{let _e5=u.an.x;let _e6=b_yh();let _e8=b_uc(zj,_e5,zk*_e6);return _e8;}
fn b_zo()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zv(zp:f32,zq:f32,zr:f32)->f32{let _e6=u.bf.w;let _e7=b_fj(zp,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_zo();let _e23=b_ts(_e7,_e11,zq,_e15*(1f+(_e16*(1f-zr))));return _e23;}
fn b_aag(zw:vec4f,zx:f32,zy:i32,zz:f32)->f32{var aaf:f32=0f;let _e4=b_hg(zw);if(zx<1f){let _e12=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.xy,zz);aaf=_e12.z;}
if(zx>0f){let _e16=aaf;let _e20=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.zw,zz);aaf=mix(_e16,_e20.z,zx);}
let _e23=aaf;return _e23-.5019608f;}
fn b_aaz(aah:vec4f,aai:vec4f,aaj:f32,aak:i32,aal:f32,aam:f32)->f32{var aaw:f32;var aax:f32=0f;var aay:i32=1i;let _e7=b_aag(aah,aaj,aak,aal);aaw=.49803922f-_e7;loop{let _e14=aax;if(_e14<1f){}else{break;}
{let _e17=aay;let aau=min(1f,f32(_e17)*aam);let _e25=b_aag(aah-(aau*aai),aaj,aak,aal);let aav=(.49803922f-aau)-_e25;if(aav<=0f){let _e29=aaw;let _e30=aax;let _e31=b_vs(_e29,aav,_e30,aau);aax=_e31;break;}
aaw=aav;aax=aau;}
continuing{let _e33=aay;aay=_e33+1i;}
}
let _e35=aax;return _e35;}
fn b_abt(aba:vec4f,abb:vec4f,abc:f32,abd:i32,abe:f32,abf:f32,abg:f32)->f32{var abr:f32=0f;var abs_:i32=1i;let abo=.49803922f-abf;loop{let _e13=abs_;if(_e13<=3i){}else{break;}
{let _e16=abs_;let _e17=abs_;let abp=.075f*f32(_e16*_e17);let _e24=b_aag(aba+(abp*abb),abc,abd,abe);let _e25=abr;let _e26=b_wc(_e24,abo,abp,abg);abr=max(_e25,_e26);}
continuing{let _e29=abs_;abs_=_e29+1i;}
}
let _e31=abr;return _e31;}
fn b_aeh(abu:vec3f,abv:f32,abw:vec3f,abx:vec3f,aby:vec2f,abz:f32,aca:f32,acb:f32,acc:f32,acd:i32,ace:f32,acf:Bch)->Bdd{var aee:f32=0f;var aef:f32=0f;var aeg:bool;let acs=acf.bx;let act=acf.by;let acu=normalize(abu.yz);let acv=acf.cd;let acw=acf.ce;let acx=acf.cf;let _e21=u.bg;let acy=_e21.xyz-abw;let acz=normalize(acy);let ada=dot(acz,abx);let adb=max(aby.x,aby.y);let adc=length(acy);let _e30=b_uc(abv,acc,aca);let _e36=b_tv(aca);let _e37=b_vj(adc,abz,adb,abv,acc,ada,_e36);let ade=(1f-(_e30*(1f-acb)))*_e37;let _e44=b_ep(adb/max(.84f*acc,.0001f));let adf=mix(ade,_e44,_e30);if((abz*max(ade,adf))<=0f){return Bdd(abu,acv,1f);}
let adg=cross(act,abx);let adh=cross(abx,acs);let adi=dot(acs,adg);let adj=sign(adi)/max(abs(adi),.0000000001f);let adk=vec2f(dot(acz,adg),dot(acz,adh))*((adj*abz)/max(ada,.38f));let adl=((acw*adk.x)+(acx*adk.y))*ade;let _e74=b_ey(acu);let adn=1f-smoothstep(2.8f,4.5f,adc);let _e81=b_hd(acc,acf.cg);let _e91=textureDimensions(bark_atlas_a,0i);let adp=max(aby.x/_e81.x,aby.y/_e81.y)*f32(_e91.x);let adq=log2(max(max(1f,abz/.006f),4f*adc));let adr=log2(max(1f,2f*adc));let ads=max(mix(adq,adr,adn),log2(max(1f,adp)));let adt=mix(8f,12f,smoothstep(.012f,.042f,abz));let adu=mix(4f,adt,adn);let adv=1f/adu;if(ade>0f){let _e130=b_aaz(acv+(.49803922f*adl),adl,_e74,acd,ads,adv);aee=_e130;}else{let _e131=b_aag(acv,_e74,acd,ads);aee=.49803922f-_e131;}
let _e133=aee;let adx=select(0f,_e133-.49803922f,ade>0f);let ady=acv-(adx*adl);let _e143=u.bh;let adz=_e143.xyz;let aea=dot(abx,adz);if(aea>0f){aeg=ace>0f;}else{aeg=false;}
let _e155=aeg;if _e155{let aeb=vec2f(dot(adz,adg),dot(adz,adh))*(adj*abz);let aec=(acw*aeb.x)+(acx*aeb.y);let _e166=aee;let _e167=b_abt(ady,aec,_e74,acd,ads,_e166,aea);aef=_e167;}
let aed=abu-(((acf.bz*adk.x)+(acf.ca*adk.y))*(adx*ade));let _e178=aef;let _e179=b_wm(ace,adf,aea,_e178);return Bdd(aed,ady,_e179);}
fn b_aem(aei:f32)->f32{let aek=1.1f*aei;if(aek<.1f){return(5f*aek)*aek;}
let ael=max(aek-1f,0f);return(aek-.05f)-((5f*ael)*ael);}
fn b_aer(aen:f32,aeo:f32)->f32{return clamp(((1.1f*aen)-aeo)/.1f,0f,1f);}
fn b_aev(aes:f32)->f32{let aeu=clamp(aes,0f,1f);return(((aeu*aeu)*aeu)*(1f-(.5f*aeu)))+max(aes-1f,0f);}
fn b_afh(aew:f32,aex:f32,aey:f32)->f32{let afc=max(aey,.001f);if(aex<.001f){return smoothstep(-1f-afc,-1f+afc,aew)*(1f-smoothstep(1f-afc,1f+afc,aew));}
let afd=aew+(.5f*aex);let afe=aew-(.5f*aex);let _e32=b_aev(((afd+1f)+afc)/(2f*afc));let _e39=b_aev(((afe+1f)+afc)/(2f*afc));let aff=_e32-_e39;let _e47=b_aev(((afd-1f)+afc)/(2f*afc));let _e54=b_aev(((afe-1f)+afc)/(2f*afc));let afg=_e47-_e54;return((2f*afc)*(aff-afg))/aex;}
fn b_ahh(afi:vec2f,afj:f32,afk:f32,afl:vec2f,afm:vec4f,afn:vec2<i32>)->vec2f{var ahd:vec2f=vec2(1f);var ahe:i32;var ahf:i32;var ahg:i32;let afu=.5f*afm.y;let afv=.06f*afm.y;let afw=afu/.8f;let afx=max(1f/max(afm.x,.001f),afv/.3f);let _e24=b_aem(.8f);let afz=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(afv/afx);let aga=vec2(1f-exp(-(afz)));let _e48=b_ep(max(afl.x/min(.5f*afk,afm.y),afl.y/afx));if(_e48<=0f){return aga;}
let agc=vec3f((afi*afk)/vec2(afw),afj/afx);let agd=vec3<i32>(floor(agc));let age=vec2f(-(afi.y),afi.x);let agf=min(i32(ceil(((.5f*afl.x)/afw)+.8f)),afn.x);let agg=fract(agc.z);let agh=(((.5f*afl.y)/afx)+.15f)+((1.15f*afv)/afx);let agi=vec2<i32>(max(i32(ceil((agg-agh)-.5f)),-(afn.y)),min(i32(floor((agg+agh)-.5f)),afn.y));if(agi.x>agi.y){return aga*(1f-_e48);}
let agj=afk/afw;ahe=-(agf);loop{let _e112=ahe;if(_e112<=agf){}else{break;}
{ahf=-(agf);loop{let _e116=ahf;if(_e116<=agf){}else{break;}
{let _e119=ahf;let _e120=ahe;let agk=vec2f(agd.xy+vec2<i32>(_e119,_e120));if(abs(length(agk+vec2(.5f))-agj)>1.5f){continue;}
ahg=agi.x;loop{let _e134=ahg;if(_e134<=agi.y){}else{break;}
{let _e138=ahg;let agl=vec3f(agk,f32(agd.z+_e138));let _e153=b_eb((agl.xy+(vec2f(29f,13f)*agl.z))+vec2f(3.1f,47.9f));let _e165=b_eb((agl.xy+(vec2f(17f,37f)*agl.z))+vec2f(71.3f,23.7f));let _e173=b_aer(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let agp=agl+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let agq=(agp-agc)*vec3f(afw,afw,afx);let agr=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let ags=dot(agq.xy,afi)/(afu*agr);let agt=sqrt(max(1f-(ags*ags),0f));if(agt<=0f){continue;}
let agu=(afu*agr)*agt;let agv=(afv*agr)*agt;let agw=dot(agq.xy,age)/agu;let agx=agq.z/agv;let agy=afl.x/agu;let agz=smoothstep(.58f,1f,abs(agw));let aha=1f+(((.21f-agz)*.7f)*(1f-smoothstep(.1f,.7f,agy)));let _e242=b_afh(agw,agy,.065f);let _e248=b_afh(agx/aha,afl.y/(agv*aha),.15f);let ahb=_e242*_e248;let _e251=b_afh(agw,agy,.38f);let _e255=b_afh(agx,afl.y/agv,1f);let ahc=_e251*_e255;let _e257=ahd;ahd=_e257*(vec2(1f)-(vec2f(ahb,ahc)*_e173));}
continuing{let _e265=ahg;ahg=_e265+1i;}
}
}
continuing{let _e268=ahf;ahf=_e268+1i;}
}
}
continuing{let _e271=ahe;ahe=_e271+1i;}
}
let _e273=ahd;return mix(aga,vec2(1f)-_e273,_e48);}
fn b_ahr(ahi:vec2f,ahj:f32,ahk:f32,ahl:vec2f)->f32{let _e6=u.az;let _e8=b_ahh(ahi,ahj,ahk,ahl,_e6,b_dw);let ahq=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*ahq;}
fn b_aic(ahs:vec2f,aht:f32,ahu:f32,ahv:vec2f)->f32{var aia:bool;var aib:bool;if false{let _e10=u.az.z;aia=_e10<=0f;}else{aia=true;}
let _e14=aia;if!(_e14){let _e21=u.az.y;aib=_e21<=0f;}else{aib=true;}
let _e25=aib;if _e25{return 0f;}
let _e27=b_ahr(ahs,aht,ahu,ahv);return _e27;}
fn b_aih(aid:f32,aie:f32)->f32{let _e5=u.bf.w;let _e6=b_fj(aid,_e5);let _e10=u.an.x;let _e11=b_fs(_e6,_e10,aie);let _e12=b_zo();return _e11*(1f+_e12);}
fn b_aja(aii:vec2f,aij:f32,aik:f32,ail:f32,aim:vec2f,ain:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_in(aii,aij,aik,_e14);let _e16=b_aih(aik,ail);let _e26=textureDimensions(bark_atlas_a,0i);let aix=max(aim.x/_e14.x,aim.y/_e14.y)*f32(_e26.x);let aiy=log2(max(max(1f,_e16/.006f),aix));let _e36=b_ey(aii);let _e40=u.bi.x;let _e42=b_aag(_e15,_e36,i32(_e40),aiy);return(_e16*_e42)-ain;}
fn b_akt(ajb:vec3f,ajc:vec3f,ajd:vec3f,aje:vec3f,ajf:vec3f,ajg:vec3f,ajh:vec3f,aji:f32,ajj:vec2f,ajk:f32,ajl:f32,ajm:vec2f)->vec3f{var akq:bool;var akr:f32;var aks:u32=0u;let _e14=u.bg;let ajz=normalize(_e14.xyz-ajh);let aka=dot(aje,ajz);let akb=ajz-(aje*aka);let akc=length(akb);if!(akc<.0001f){akq=aka<=0f;}else{akq=true;}
let _e30=akq;if _e30{return ajb;}
let akd=cross(ajg,aje);let ake=cross(aje,ajf);let akf=dot(ajf,akd);let akg=sign(akf)/max(abs(akf),.0000000001f);let akh=akb/vec3(akc);let aki=vec2f(dot(akh,akd),dot(akh,ake))*akg;let akj=max((ajj.x+ajj.y)-aji,0f);let _e54=u.ao.z;akr=((_e54*akj)*akc)/max(aka,.3f);loop{let _e63=aks;if(_e63<2u){}else{break;}
{let _e66=akr;let akk=aki*_e66;let akl=(ajb-(akk.x*ajc))-(akk.y*ajd);let akm=normalize(akl.yz);let _e78=b_aic(akm,akl.x,ajk,ajm);let _e79=b_aja(akm,akl.x,ajk,ajl,ajm,_e78);let ako=max((ajj.x+ajj.y)-_e79,0f);let _e86=akr;let _e90=u.ao.z;akr=mix(_e86,((_e90*ako)*akc)/max(aka,.3f),.5f);}
continuing{let _e98=aks;aks=_e98+1u;}
}
let _e101=akr;let akp=aki*_e101;return(ajb-(akp.x*ajc))-(akp.y*ajd);}
fn b_alb(aku:f32,akv:f32,akw:f32)->f32{let ala=mix(.15f,1f,smoothstep(1f,2.5f,aku/max(akv,.0001f)));return(akw*ala)*(.32f+(.24f*smoothstep(.01f,.05f,aku)));}
fn b_alp(alc:vec2f,ald:vec2f,ale:vec2f,alf:i32,alg:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let alm=f32(_e7.x);let aln=log2(alm)+(.25f*log2(max(dot(ald,ald)*dot(ale,ale),.000000000000000000000001f)));let _e21=b_uf(0f);let _e22=b_um(_e21,alg,alm);let alo=max(_e22,aln);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,alc,alo);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_aml(alq:vec2f,alr:vec2f)->vec4f{var amk:vec4f;let alu=vec2f(830f,510f);let _e7=b_kc(alq*alu,alr*alu);let alw=_e7.x-.5f;let alx=vec2f(1460f,215f);let aly=alr*alx;let _e21=b_kc((alq*alx)+(vec2f(.58f,.09f)*alw),aly);let _e25=b_ep(max(aly.x,aly.y));let amb=_e25*(_e21.x-.5f);let _e37=b_ep(max(alr.x*alu.x,alr.y*alu.y));let amd=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);amk=vec4f((.78f*amb)+((.72f*alw)*_e37),amd,0f);let ame=vec2f(1930f,2990f);let amf=alr*ame;let _e67=b_ep(max(amf.x,amf.y));if(_e67>0f){let amh=vec2f(.72f*alw,.85f*amb);let _e81=b_kc(((alq*ame)+amh)+vec2f(37.1f,16.3f),amf);let amj=smoothstep(.68f,.95f,_e81.x);let _e86=amk;amk=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*amj));}
let _e102=amk;return _e102;}
fn b_ani(amm:vec2f,amn:f32,amo:f32,amp:vec2f,amq:f32)->vec4f{var anh:vec4f=vec4(0f);let amw=amm*amo;let _e17=b_ev(vec2f(dot(amw,vec2f(319f,248f)),amn*81f),amp*vec2f(405f,81f));let amx=_e17-.5f;if(amq<1f){let _e27=b_aml(vec2f(amw.x,amn),amp);anh=_e27*vec4f(1f,-(amm.y),1f,1f);}
if(amq>0f){let _e43=b_aml(vec2f(amw.y,amn)+vec2f(.031f,.113f),amp);let _e44=anh;anh=mix(_e44,_e43*vec4f(1f,amm.x,1f,1f),amq);}
let amz=amn*37f;let _e57=b_eb(vec2f(floor(amz),17f));let anb=dot(amm,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let anc=(fract(amz)-(.23f+(.54f*_e57)))+(.032f*anb);let _e78=anh.x;let and=(anc*38f)+(.46f*_e78);let _e88=b_ep(amp.y*1600f);let _e91=anh.x;let ane=(smoothstep(-.32f,.84f,anb)*_e88)*smoothstep(-.5f,.1f,amx+_e91);let anf=1f-smoothstep(0f,1f,abs(and));let ang=1f-smoothstep(0f,1f,abs(and-.85f));let _e111=anh;return _e111+vec4f((.56f*amx)+(ane*((.39f*ang)-(.57f*anf))),0f,(ane*.18f)*(anf-ang),0f);}
fn b_aqv(anj:vec3f,ank:Bdd,anl:f32,anm:Bch,ann:vec3f,ano:f32,anp:f32,anq:i32,anr:vec2f,ans:vec3f,ant:f32,anu:f32,anv:f32,anw:f32,anx:f32)->Bcm{var aqm:vec4f=vec4(0f);var aqn:vec4f=vec4(0f);var aqo:vec4f=vec4(0f);var aqp:vec2f;var aqq:vec2f=vec2(0f);var aqr:vec3f;var aqs:vec3f=vec3(0f);var aqt:vec3f=vec3(0f);var aqu:vec2f;let aon=normalize(anj.yz);let aoo=ank.db;let _e18=b_ey(aon);let aoq=vec2f(-(aon.y),aon.x);let aor=vec2f(dot(anm.cb,aoq),dot(anm.cc,aoq));let aos=vec2f(anm.bz.x,anm.ca.x);let aot=((anm.bx*aos.y)-(anm.by*aos.x))*sign((aor.x*aos.y)-(aor.y*aos.x));let aou=anm.ce;let aov=anm.cf;let aow=(anm.bx*aos.x)+(anm.by*aos.y);let aox=max(length(anm.bx),length(anm.by));let aoy=smoothstep(.0005f,.002f,aox);let aoz=1f-(.82f*aoy);let apa=max(length(anm.cb),length(anm.cc));let apb=1f-smoothstep(.24f,.85f,apa);let _e81=textureDimensions(bark_atlas_b);let apc=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(apb<=0f){let apd=textureLoad(bark_atlas_b,vec2(0i),apc);return Bcm(ann,0f,1f,vec4f(apd.xy,0f,0f));}
let _e114=b_hg(aoo);let _e115=b_hg(aou);let _e116=b_hg(aov);if(_e18<1f){let _e124=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqm=_e124;let _e130=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqo=_e130;}
if(_e18>0f){let _e138=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqn=_e138;let _e139=aqo;let _e145=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqo=mix(_e139,_e145,_e18);}
if(apb<1f){let _e152=textureLoad(bark_atlas_b,vec2(0i),apc);let _e153=aqo;aqo=mix(_e152,_e153,apb);}
let _e156=aqm;let _e157=aqn;let api=mix(_e156,_e157,_e18);let _e159=b_zi(anl);let apk=mix((.45f*apb)*(1f-aoy),1f,_e159);let _e168=b_fj(anl,anx);let _e169=b_fe(_e168,anw);let apl=(apb*_e159)*_e169;let apm=api.z-.5019608f;let _e176=aqm.x;let _e181=aqn.x;let apn=vec2f(mix(-(aon.y)*(_e176-.5019608f),aon.x*(_e181-.5019608f),_e18),api.y-.5019608f)*2.007874f;let apo=aot-(ann*dot(ann,aot));let app=apo*inverseSqrt(max(dot(apo,apo),.000000000000000000000001f));let apq=cross(ann,app);let apr=apq*sign(dot(apq,aow));let aps=sqrt(max(.02f,1f-dot(apn,apn)));let apt=smoothstep(0f,.002f,ano);let _e212=b_hd(ano,anm.cg);let _e215=u.bg;let apv=abs(dot(ann,normalize(_e215.xyz-ans)));let apw=mix(.18f,1f,smoothstep(.1f,.58f,apv));let apx=mix(.32f,1f,smoothstep(.1f,.54f,apv));let _e233=b_alb(anl,anw,apk);let apy=max(apl,apb*_e233)*mix(.32f,anp,apt);aqp=apn*(apy*apw);if(anu>0f){let _e245=b_ur(anv,ano);let apz=(anu*apb)*max(_e245-apy,0f);if(_e18<1f){let _e258=b_alp(_e114.xy,aou.xy,aov.xy,anq,_e212);aqq=_e258*vec2f(-(aon.y),1f);}
if(_e18>0f){let _e266=aqq;let _e270=b_alp(_e114.zw,aou.zw,aov.zw,anq,_e212);aqq=mix(_e266,_e270*vec2f(aon.x,1f),_e18);}
let _e276=aqp;let _e277=aqq;aqp=_e276+(_e277*apz);}
let _e282=aqp.x;let _e286=aqp.y;aqr=normalize(((ann*aps)+(app*_e282))+(apr*_e286));let aqa=abs(aou)+abs(aov);let aqb=max(1.15f*anr.x,.00001f);let _e308=b_ep(aox/aqb);let aqc=(((anr.y*apb)*apk)*smoothstep(0f,.001f,anr.x))*_e308;if(aqc>0f){if(_e18<1f){let _e319=b_kz(aoo.xy,aqb,aqa.xy,_e212);aqs=_e319*vec3f(1f,-(aon.y),1f);}
if(_e18>0f){let _e330=b_kz(aoo.zw,aqb,aqa.zw,_e212);let aqd=_e330*vec3f(1f,aon.x,1f);let _e336=aqs;aqs=mix(_e336,aqd,_e18);}
let _e338=aqs;aqs=_e338*aqc;let _e341=aqo.z;let _e343=aqs.x;aqo.z=_e341+(.28f*_e343);let _e347=aqr;let _e349=aqs.y;let _e352=aqs.z;aqr=normalize(_e347-(.3f*((app*_e349)+(apr*_e352))));}
let _e361=u.bg;let aqe=length(_e361.xyz-ans);let aqf=((((1f-smoothstep(1.4f,2.35f,aqe))*(1f-smoothstep(.0007f,.0016f,aox)))*smoothstep(.18f,.55f,apv))*apb)*apk;if(aqf>0f){if(_e18<1f){let _e391=b_mf(aoo.xy,aqa.xy,aox,apt,ant,_e212);aqt=_e391*vec3f(1f,-(aon.y),1f);}
if(_e18>0f){let _e402=b_mf(aoo.zw,aqa.zw,aox,apt,ant,_e212);let aqg=_e402*vec3f(1f,aon.x,1f);let _e408=aqt;aqt=mix(_e408,aqg,_e18);}
let aqh=smoothstep(.004f,.02f,ano);let aqi=((aqf*mix(.24f,.56f,apl))*mix(.32f,1f,aqh))*(1f-(.44f*ant));let _e427=aqo.z;let _e431=aqt.x;aqo.z=_e427+((.42f*aqi)*_e431);let _e435=aqo.w;let _e441=aqt.x;aqo.w=_e435+((mix(.26f,.64f,aqh)*aqi)*_e441);let _e444=aqr;let _e448=aqt.y;let _e451=aqt.z;aqr=normalize(_e444-((.86f*aqi)*((app*_e448)+(apr*_e451))));}
let _e459=aqo;aqu=(2f*apk)*(_e459.zw-vec2(.5019608f));let _e470=b_ep(aox*880f);let aqj=((1f-_e159)*apb)*_e470;if(aqj>0f){let aqk=vec2f(anl*(length(anm.cb)+length(anm.cc)),abs(aos.x)+abs(aos.y));let _e487=b_ani(aon,anj.x,anl,aqk,_e18);let _e488=aqr;aqr=normalize(_e488-((aqj*apw)*((app*_e487.y)+(apr*_e487.z))));let _e499=aqu.x;aqu.x=_e499+(aqj*(_e487.x+_e487.w));}
let _e505=aqr;let _e513=aqo;let _e516=aqu.x;let _e518=aqu.y;return Bcm(_e505,((apm*apy)*apt)*apx,mix(1f,api.w,apy*apx),vec4f(_e513.xy,_e516,_e518*aoz));}
fn b_ary(aqw:vec3f,aqx:f32,aqy:Bcm,aqz:Bch,ara:vec2f,arb:vec3f,arc:f32,ard:f32,are:vec4f,arf:f32)->Bcz{var arw:vec2f=vec2(0f);var arx:bool;let arq=normalize(aqw.yz);if(are.z>0f){arx=are.y>0f;}else{arx=false;}
let _e24=arx;if _e24{let _e28=b_ahh(arq,aqw.x,aqx,ara,are,b_dx);arw=are.z*_e28;}
let arr=1f-smoothstep(.24f,.85f,max(length(aqz.cb),length(aqz.cc)));let ars=mix(1f,.89f,ard*arr)-(.12f*aqy.cl.z);let art=vec3f(1.16f,1f,.76f)*aqy.cl.z;let _e65=arw.x;let aru=(arb*max(vec3(.16f),vec3(1f)+art))*(1f+(are.w*_e65));let _e74=arw.y;let arv=(-.03f*are.y)*_e74;let _e87=b_ey(arq);return Bcz(aqy,aru,clamp(arc*ars,.04f,1f),0f,aqy.ck*(1f-(.12f*arf)),arv,1f,0f,aqz.cd,_e87,abs(aqz.ce)+abs(aqz.cf),0f);}
fn b_asg(arz:f32,asa:f32,asb:f32)->f32{let asf=smoothstep(0f,.1f,asa)*(1f-smoothstep(0f,.05f,asb));return arz*(1f-asf);}
fn b_asq(ash:f32,asi:f32,asj:f32)->f32{let asn=max(asj,0f);let aso=((.5208f*exp(-1.744f*asn))+((ash*.2839f)*exp(-2.376f*asn)))+((asi*.3891f)*exp(-1.619f*asn));let asp=((.754f*exp(-1.62f*asn))+((ash*.5795f)*exp(-2.34f*asn)))+((asi*.3038f)*exp(-1.44f*asn));let _e46=u.bd.x;return mix(aso,asp,_e46);}
fn b_asv(asr:f32,ass:f32)->f32{return select(asr,asr+(.5f*ass),b_dv);}
fn b_ata(asw:f32,asx:f32)->f32{return asw*asx;}
fn b_atd(atb:f32)->f32{let _e8=b_eb(vec2f(atb*53f,(atb*131f)+11f));return _e8;}
fn b_atp(ate:f32,atf:f32,atg:f32,ath:f32)->f32{let atm=atf-ate;let atn=sqrt(max((ath*ath)-((.6f*atm)*atm),0f))/atm;if(atn<.001f){return smoothstep(ate,atf,atg);}
let ato=(atg-ate)/atm;let _e22=b_aev(ato+(.5f*atn));let _e26=b_aev(ato-(.5f*atn));return(_e22-_e26)/atn;}
fn b_auh(atq:f32,atr:f32,ats:f32,att:f32,atu:vec3f,atv:f32,atw:f32)->f32{let _e8=b_atp(ats,ats+att,atq,atr);let auf=clamp((atq-ats)/(ats+(2f*att)),0f,1f);let _e21=b_atp(ats+att,ats+(2.2f*att),atq,atr);let aug=_e8*(1f-_e21);return(((_e8*atv)+((atu.x*auf)*_e8))+((atu.y*aug)*atv))+(((atu.z*1f)*aug)*smoothstep(0f,.25f,atw));}
fn b_awd(aui:vec2f,auj:f32,auk:f32,aul:f32,aum:vec2f,aun:vec2f,auo:vec4f,aup:vec3f)->Bdj{var awb:f32;var awc:f32;let auy=aup.x;let auz=auo.z;let ava=auo.w;let avb=select(0f,aup.z,b_dv);let _e15=b_asv(ava,avb);let _e17=b_asq(auz,_e15,aup.y);let _e19=b_ata(auo.x,aul);let ave=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return ave;}
let avf=_e19*(1f+max(auo.y,0f));let avg=1f+(3f*avb);let avh=_e19*avg;let avi=max(aum.x,aum.y)/_e19;let avj=1f+max(auo.y,0f);let avk=vec3f((aui*auk)/vec2(avh),auj/avf);let _e71=b_ev(vec2f(dot(avk.xy,vec2f(.9f,-.7f)),avk.z*1.3f),vec2f((aum.x*1.14f)/avh,(aum.y*1.3f)/avf));let _e90=b_ev(vec2f(dot(avk.xy,vec2f(-.6f,1.1f)),avk.z*1.1f),vec2f((aum.x*1.3f)/avh,(aum.y*1.1f)/avf));let avl=vec2f(_e71,_e90);let avm=(avk+vec3f(.9f*(aun-vec2(.5f)),.45f*((aun.x+aun.y)-1f)))+(.55f*vec3f(avl.x-.5f,avl.y-.5f,.5f*(avl.x-avl.y)));let avn=vec3f(avg,avg,avj);let _e124=b_xv(avm,avn,false,0f);let _e126=b_atd(_e124.ah);let avq=(2f*_e126)-1f;let avr=((2f*fract(_e126*71.7f))-1f)*clamp(_e124.ai,-1f,1f);let avs=1f+(auy*((.4f*avq)+(.75f*avr)));let avt=.2f*max(aup.y,0f);let avu=vec3f(auz,ava,avb);awb=_e124.ag;let _e159=awb;let _e164=b_auh(_e159,avi,avt+.012f,.14f,avu,avs,_e124.ai);awc=_e164;let _e169=u.bd.x;if(_e169>0f){let avv=vec2f(aum.x/avh,aum.y/_e19)*8f;let _e189=b_ev(vec2f(dot(avk.xy,vec2f(.8f,-.6f)),avk.z*avj)*8f,avv);let _e204=b_ev((vec2f(dot(avk.xy,vec2f(-.6f,.8f)),avk.z*avj)*8f)+vec2f(17.3f,29.1f),avv);let _e205=awb;let avy=_e205+(.1f*((_e189+_e204)-1f));let _e216=b_auh(avy,avi,avt+.006f,.06f,avu,avs,_e124.ai);let _e217=awc;let _e221=u.bd.x;awc=mix(_e217,_e216,_e221);let _e223=awb;let _e227=u.bd.x;awb=mix(_e223,avy,_e227);}
let _e229=awb;let awa=clamp(_e229/max(avi,.00001f),0f,1f);let _e236=awc;let _e246=awb;return Bdj(_e236,mix(.5f,_e126,awa),_e126,select(vec3(.5f),avm+(_e124.aj/avn),b_dv),clamp(.5f+(_e246/max(avi,.15f)),.5f,1f));}
fn b_awj(awe:vec3f)->f32{let awg=floor(awe);let _e9=b_eb(awg.xy+(vec2f(37f,17f)*awg.z));let _e21=b_eb((awg.xy+(vec2f(11f,29f)*awg.z))+vec2f(53.1f,91.7f));let _e28=b_atd(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_axm(awk:vec2f,awl:f32,awm:f32,awn:f32,awo:vec2f,awp:vec4f,awq:vec3f)->vec3f{var axj:bool;var axk:bool;var axl:bool;if!(awp.x<=0f){axj=awn<=0f;}else{axj=true;}
let _e16=axj;if!(_e16){axk=awm<=awn;}else{axk=true;}
let _e22=axk;if _e22{return vec3f(.5f,0f,0f);}
let awy=.3f+(.7f*smoothstep(2.5f,20f,awm/awn));let _e41=b_ep(max(awo.x,awo.y)/(awp.x*awy));let axa=smoothstep(1f,2.5f,awm/awn)*smoothstep(0f,.002f,min(awp.x,awn));let axb=awq.z*axa;if(_e41<=0f){let _e56=b_aem(axb);return vec3f(.5f,_e56,0f);}
let axc=(awk*awm)/vec2(awn);let _e65=b_awd(axc,awl,awn,awy,awo,vec2(.5f),awp,awq);let _e69=b_asv(awp.w,awq.z);let _e71=b_asq(awp.z,_e69,awq.y);let axf=mix(.5f,_e65.df,axa*_e41);let axg=(_e65.de-_e71)*_e41;if false{axl=awq.z<=0f;}else{axl=true;}
let _e86=axl;if _e86{return vec3f(axf,0f,axg);}
let _e90=b_awj(_e65.dh);let _e91=b_aer(axb,_e90);let _e93=b_aer(axb,_e65.dg);let axi=mix(_e91,_e93,_e65.di);let _e96=b_aem(axb);return vec3f(axf,mix(_e96,axi,_e41),axg);}
fn b_axt(axn:vec3f,axo:vec3f)->vec3f{let _e4=u.ba;let axr=mix(axn,_e4.xyz,axo.z);let _e11=u.az.w;let axs=axr*(1f+(_e11*axo.y));let _e19=u.ay;return mix(axs,_e19.xyz,axo.x);}
fn b_ayy(axu:f32,axv:f32,axw:vec3f,axx:f32,axy:f32,axz:f32,aya:f32,ayb:f32,ayc:f32,ayd:f32,aye:vec2f,ayf:f32,ayg:vec2f,ayh:f32)->Baf{var ayx:Baf;let _e16=u.bh;let ayw=dot(axw,_e16.xyz);let _e20=b_re(axu,axv,axw.y,ayw,axx,axy,axz,aya,ayb,ayc,ayd,aye,ayf,ayg);ayx=_e20;let _e24=ayx.ac;let _e25=b_rj(_e24,ayh);ayx.ac=_e25;let _e26=ayx;return _e26;}
fn b_azn(ayz:Bcm,aza:f32,azb:f32,azc:f32,azd:f32,aze:f32,azf:f32)->f32{let _e12=b_tj(ayz.cj,ayz.cl.x,ayz.cl.z,aza,azb,azc,azd,aze,azf);return _e12;}
fn b_azv(azo:Bcz,azp:Bcz,azq:f32)->Bcz{let azu=Bcm(normalize(mix(azo.cn.ci,azp.cn.ci,azq)),mix(azo.cn.cj,azp.cn.cj,azq),mix(azo.cn.ck,azp.cn.ck,azq),mix(azo.cn.cl,azp.cn.cl,azq));return Bcz(azu,mix(azo.co,azp.co,azq),mix(azo.cp,azp.cp,azq),mix(azo.cq,azp.cq,azq),mix(azo.cr,azp.cr,azq),mix(azo.cs,azp.cs,azq),mix(azo.ct,azp.ct,azq),mix(azo.cu,azp.cu,azq),mix(azo.cv,azp.cv,azq),mix(azo.cw,azp.cw,azq),mix(azo.cx,azp.cx,azq),mix(azo.cy,azp.cy,azq));}
fn b_bdg(azw:Bbw,azx:Bch,azy:vec2f,azz:f32)->Bcz{var bco:f32=1f;var bcp:bool;var bcq:Bdd;var bcr:vec3f;var bcs:bool;var bct:bool;var bcu:bool;var bcv:Bcm;var bcw:Bcz;var bcx:f32=0f;var bcy:vec2f=vec2(0f);var bcz:bool;var bda:bool;var bdb:vec3f;var bdc:f32;var bdd:f32;var bde:f32;var bdf:f32;let bae=normalize(azw.br);let baf=azw.bu.x;let bag=normalize(azw.bt.yz);let bah=bag*baf;let bai=azx.bx;let baj=azx.by;let bak=azx.bz;let bal=azx.ca;let _e19=u.ap.x;let bam=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bcp=_e35>0f;}else{bcp=false;}
let _e39=bcp;if _e39{let _e51=b_ev(vec2f(dot(bah,vec2f(.8f,.6f)),azw.bt.x)/vec2(bam),azy/vec2(bam));let _e52=bco;let _e56=u.ap.y;bco=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_zb(baf,max(azw.bu.y,0f));let _e68=b_zf(_e67);let _e71=u.am;let _e75=u.av;let baq=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(baf,_e81);let _e85=u.au;let bas=mix(baq,_e85.xyz,_e82);let _e88=b_zi(baf);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e97=u.bf.w;let _e98=b_fj(baf,_e97);let _e102=u.an.x;let bav=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zn(baf,_e68);let _e110=b_zv(baf,_e68,_e109);let bax=_e88*_e110;let bay=max(azw.bs.y,0f);let baz=azz*smoothstep(1.8f,3.5f,bay/max(baf,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bba=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let bbb=saturate(bba+_e146);let _e151=b_yh();let _e158=u.an.x;let _e162=u.bi.x;let _e167=u.ao.y;let _e168=b_aeh(azw.bt,baf,azw.bs,bae,azy,bax,_e68*_e151,azw.bv.z,_e158,i32(_e162),_e167,azx);bcq=_e168;let _e171=bcq.da;bcr=mix(_e171,azw.bt,bbb*.9f);let _e179=u.bg;let bbc=distance(_e179.xyz,azw.bs);if b_dv{bcs=_e88>0f;}else{bcs=false;}
let _e189=bcs;if _e189{bct=bba>0f;}else{bct=false;}
let _e195=bct;if _e195{let _e201=u.ao.z;bcu=_e201>0f;}else{bcu=false;}
let _e205=bcu;if _e205{let _e208=u.bg;let bbd=dot(bae,normalize(_e208.xyz-azw.bs));let bbe=max(azy.x,azy.y);let _e220=u.az.y;let _e227=u.ao.z;let bbf=((.03f*_e220)*bba)*_e227;let _e237=b_ep(bbe/max(bbf,.00000001f));let bbg=(((1f-smoothstep(3f,8f,bbc))*_e237)*smoothstep(.24f,.65f,bbd))*bav;if(bbg>0f){let _e246=bcr;let bbh=normalize(_e246.yz);let _e250=bcr.x;let _e251=b_aic(bbh,_e250,baf,azy);if(_e251>0f){let _e255=bcr.x;let _e257=b_aja(bbh,_e255,baf,_e68,azy,0f);let _e258=bcr;let _e263=b_akt(_e258,bak,bal,bae,bai,baj,azw.bs,_e257-_e251,vec2f(_e257,0f),baf,_e68,azy);let _e264=bcr;bcr=mix(_e264,_e263,bbg);}
}
}
let _e267=bcq;let _e271=u.an.x;let _e278=u.bi.x;let _e282=u.be;let _e290=u.an.x;let _e294=u.bf.w;let _e295=b_aqv(azw.bt,_e267,baf,azx,bae,_e88*_e271,mix(.32f,_e93,_e88),i32(_e278),_e282.xy,azw.bs,mix(1f,bbb,_e88),_e109,bax,_e290,_e294);bcv=_e295;if(_e88<1f){let _e301=bcv;let _e302=bco;let _e307=u.am.w;let _e310=u.az;let _e311=b_ary(azw.bt,baf,_e301,azx,azy,bas*_e302,_e307,_e82,_e310,azz);bcw=_e311;if(_e88<=0f){let _e314=bcw;return _e314;}
}
let _e315=bcr;let bbl=normalize(_e315.yz);let _e321=u.az.y;let bbm=((.05f*_e321)*bba)*smoothstep(.55f,1.2f,bbc);let bbn=max(azy,vec2(bbm));let _e336=u.bc.x;let _e340=u.bc.y;let _e344=u.ba.w;let _e345=bcx;let _e346=b_asg(_e340,_e344,_e345);let _e349=u.bc;let bbo=vec4f(_e336,_e346,_e349.zw);let _e353=bcr.x;let _e357=u.an.x;let _e360=u.ao;let _e365=u.ba.w;let _e367=b_axm(bbl,_e353,baf,_e357,bbn,bbo,vec3f(_e360.xw,_e365));if b_dv{let _e377=u.az.z;bcz=_e377>0f;}else{bcz=false;}
let _e381=bcz;if _e381{let _e387=u.az.y;bda=_e387>0f;}else{bda=false;}
let _e391=bda;if _e391{let _e395=u.az.z;let _e397=bcr.x;let _e400=u.az;let _e402=b_ahh(bbl,_e397,baf,bbn,_e400,b_dx);bcy=_e395*_e402;}
let _e406=bcv.cl.y;let _e410=u.ay.w;let bbq=_e406*_e410;let _e413=bcy.x;let _e416=b_axt(bas,vec3f(bbq,_e413,_e367.y));bdb=_e416;let _e419=bcv.cj;let bbr=max(_e419,0f);let _e423=bcv.cj;let bbs=max(-(_e423),0f);let _e427=bdb;let bbt=dot(_e427,vec3f(.2126f,.7152f,.0722f));let _e434=bdb;let _e438=u.as_;let bbu=(vec3(bbt)-_e434)+_e438.xyz;let _e443=u.bh;let bbv=smoothstep(-.45f,.65f,-(dot(bae,_e443.xyz)));let _e452=u.bh;let bbw=saturate(.5f-(.5f*dot(bae,_e452.xyz)));let bbx=bbw*mix(.55f,1f,1f-smoothstep(0f,2.5f,bay));let _e469=bdb;let _e472=u.aq;let _e477=u.aq.w;let _e483=u.ar;let _e488=u.ar.w;let _e493=u.as_.w;let _e500=u.at;let _e505=u.at.w;let bby=((_e469+((_e472.xyz*_e477)*bbs))+(((_e483.xyz*_e488)+(bbu*_e493))*bbr))+((_e500.xyz*_e505)*bbx);let _e512=u.ao.x;bdc=_e512*((2f*_e367.x)-1f);let _e521=bcv.cj;let bbz=smoothstep(-.18f,.14f,_e521);let bca=smoothstep(.015f,.003f,max(azy.x,azy.y));bdd=_e367.z;let _e535=bdd;let _e540=bdc;let bcb=vec3(1f+((.1f*bav)*_e535))+(((_e540*mix(.28f,.62f,bbz))*mix(1f,.45f,bca))*vec3f(.32f,.27f,.19f));let bcc=1f-smoothstep(0f,.22f+baf,bay);let _e561=bco;let _e563=bcv.ck;let _e567=u.am.w;let _e575=u.bf.x;let _e576=b_ayy(bay,baf,bae,_e561,bbs,_e563,baz,_e567,bbq,azw.bv.x,bah,azw.bt.x,azy,_e575);let bce=_e576.ad;let _e580=bcv.cl.z;let _e586=u.ap.y;let _e592=u.ap.x;let _e599=bcv.cl.w;let bcf=(1f+_e580)+(((.6f*_e586)*smoothstep(0f,.02f,_e592))*_e599);let _e603=bco;let bcg=saturate((((bby*bcb)*_e603)*bcf)*_e576.aa)*(1f-(.28f*bce));let bch=mix(bcg,_e576.ab,_e576.ac);if(_e576.ac>.001f){let bci=normalize(bae+vec3f(0f,.48f,0f));let _e628=bcv.ci;bcv.ci=normalize(mix(_e628,bci,.52f*_e576.ac));}
let bcj=max(bcc,baz);let _e636=bcv.ck;let _e640=u.ap.z;bde=_e636*(1f-(_e640*bcj));let _e649=u.bc.x;let _e655=u.ba.w;let _e657=bdd;let bck=((.018f*_e649)*_e655)*_e657;let _e662=u.az.y;let _e666=bcy.y;let bcl=bav*(((-.03f*_e662)*_e666)+bck);let _e670=bcv;let _e674=u.am.w;let _e678=u.an.z;let _e679=b_azn(_e670,_e674,_e678,_e68,_e67,bbq,bce);bdf=_e679;let _e681=bdf;bdf=mix(_e681,.95f,.85f*_e576.ac);let _e690=u.bf.w;let _e691=b_fj(baf,_e690);let _e695=u.an.x;let _e696=b_fe(_e691,_e695);let _e700=u.an.x;let bcm=(_e696*smoothstep(.015f,.032f,_e700))*(1f-smoothstep(.08f,.35f,bbb));let _e711=bcv;let _e712=bdf;let _e713=bde;let _e715=bcq.dc;let _e717=bcq.db;let _e718=b_ey(bag);let bcn=Bcz(_e711,bch,_e712,bbq,_e713,bcl,_e715,bcm,_e717,_e718,abs(azx.ce)+abs(azx.cf),_e576.ac);if(_e88<1f){let _e728=bcw;let _e729=b_azv(_e728,bcn,_e88);return _e729;}
return bcn;}
fn b_bdo(bdh:f32,bdi:vec3f,bdj:vec3f)->vec2f{let bdn=.22f*max(length(bdi),length(bdj));let _e8=dpdx(bdh);let _e9=dpdy(bdh);return clamp(vec2f(_e8,_e9),vec2(-(bdn)),vec2(bdn));}
fn b_beh(bdp:vec3f,bdq:vec3f,bdr:vec3f,bds:vec3f,bdt:f32,bdu:f32)->vec3f{let beb=cross(bds,bdp);let bec=cross(bdp,bdr);let bed=dot(bdr,beb);let _e11=u.bg;let bee=abs(dot(bdp,normalize(_e11.xyz-bdq)));let bef=(bdt*beb)+(bdu*bec);let beg=normalize(bdp-((bef*sign(bed))/vec3(max(abs(bed),.0000000001f))));return normalize(mix(bdp,beg,smoothstep(0f,.6f,bee)));}
fn b_bhs(bei:vec3f,bej:vec3f,bek:vec3f,bel:Bcm,bem:f32,ben:f32,beo:f32,bep:f32,beq:f32,ber:vec4f,bes:f32,bet:vec4f,beu:vec4f,bev:f32,bew:f32,bex:vec2f,bey:vec2f,bez:f32)->Bdq{var bhj:vec3f;var bhk:vec3f;var bhl:f32;var bhm:f32=1f;var bhn:f32;var bho:f32=0f;var bhp:f32;var bhq:vec3f;var bhr:bool;let _e20=u.bh;let bfs=_e20.xyz;let _e24=u.bg;let bft=_e24.xyz-bej;let bfu=length(bft);let bfv=normalize(bft);let bfw=1f-smoothstep(24f,36f,bfu);bhj=bei;bhk=bek;bhl=bem;bhn=ben;bhp=bep;if(bfw>0f){bho=saturate(-2.4f*bel.cj)*bfw;let bfx=dot(bek,vec3f(.3f,.6f,.1f));let _e55=bhk;let _e60=bhl;let _e61=b_so(_e55,bel.cj,bel.ck,bel.cl.w,beq,bfw,_e60,beu,bev);bhk=_e61.xyz;bhl=_e61.w;let _e70=bhj;let bfz=(((((beq*(1f-smoothstep(5.5f,8.5f,bfu)))*smoothstep(.24f,.56f,abs(dot(_e70,bfv))))*smoothstep(.008f,.095f,bel.cj))*smoothstep(.55f,.88f,bel.ck))*(1f-(.85f*bew)))*bfw;if(bfz>.005f){let _e97=b_oz(ber,bes,bet,bel.cl.w,bex,bey,bez);let bgb=_e97.x*bfz;if(bgb>.001f){let bgc=vec3f(.26f,.29f,.23f)*clamp((bfx*2f)+.42f,.48f,1.25f);let _e114=bhk;bhk=mix(_e114,bgc,.6f*bgb);let _e118=bhp;bhp=max(_e118,bgb);let _e129=bhj.y;let bgd=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bhj;let bge=normalize(cross(bgd,_e134));let _e137=bhj;let bgf=cross(_e137,bge);let bgg=(.22f*bfz)*(1f-smoothstep(2f,5f,bfu));let _e147=bhj;bhj=normalize(_e147-(bgg*((bge*_e97.y)+(bgf*_e97.z))));}
}
let bgh=clamp(beu.w*smoothstep(.01f,.25f,-(bel.cj)),0f,1f);let _e166=bho;let bgi=(_e166*smoothstep(.58f,.84f,bem))*(1f-(.75f*bgh));let _e176=bho;let bgj=_e176*(1f-smoothstep(.58f,.8f,bem));let _e183=bhl;let _e184=bhp;bhl=saturate(_e183+(bfw*(((.14f*_e184)-(.1f*bel.cl.z))-(.08f*bel.cl.w))));let _e200=bhl;let _e201=bhp;bhl=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bhl;bhl=mix(_e207,.95f,saturate(.85f*bew));let _e213=bhl;bhl=mix(_e213,.94f,bgi);let _e216=bhl;bhl=mix(_e216,.55f,.65f*bgj);let _e221=bhn;bhn=max(_e221,.03f*bgj);let _e225=bhn;let _e230=bhp;bhn=_e225*(((1f-(.86f*bgi))*(1f-(.82f*_e230)))*(1f-(.88f*bew)));let _e242=bhj;let _e243=bhl;let _e244=b_mu(_e242,bfv,bfs,_e243);bhm=mix(1f,_e244,bfw);}
let _e247=bhk;let _e248=bhm;bhq=_e247*_e248;let _e251=bhj;let bgk=dot(_e251,bfs);let _e253=bhj;let bgl=dot(_e253,bfv);let bgm=1f-saturate(bgl);let _e258=bhl;let _e264=bho;let bgn=((smoothstep(.62f,.94f,_e258)*bel.ck)*(1f-(.85f*_e264)))*bfw;let bgo=(bew*.92f)*bfw;let bgp=max(bgn,bgo);let _e275=bhk;let bgq=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bgr=vec3f(.18f,.24f,.06f);let bgs=mix(bgq,bgr,saturate(bew*1.15f));let bgt=mix(.11f,.24f,bew);let bgu=bgs*((pow(bgm,mix(4.2f,3f,bew))*bgp)*bgt);if(min(bgk,bgl)>0f){bhr=beo>0f;}else{bhr=false;}
let _e313=bhr;if _e313{let bgv=normalize(bfs+bfv);let _e316=bhj;let bgw=saturate(dot(_e316,bgv));let _e319=bhn;if(_e319>0f){let bgx=1f-saturate(dot(bgv,bfv));let bgy=((((bgx*bgx)*bgx)*bgx)*bgx)*smoothstep(0f,.02f,ben);let _e334=bhn;let bgz=mix(_e334,1f,bgy)*(1f-((bfw*saturate(-3f*bel.cj))*.7f));let _e347=bhl;let _e348=bhl;let bha=max(.08f,_e347*_e348);let bhb=1f-((bgw*bgw)*(1f-(bha*bha)));let bhc=bha*bha;let bhd=vec2f(bgk,bgl)*sqrt(vec2(bhc)+((1f-bhc)*vec2f(bgl*bgl,bgk*bgk)));let bhe=.5f/max(bhd.x+bhd.y,.000001f);let bhf=((bha*bha)*bhe)/(bhb*bhb);let _e382=bhq;bhq=mix(_e382,vec3(bhf),bgz);}
if(bgp>.001f){let _e390=b_nb(mix(.55f,.72f,bew),bgw);let bhh=.25f/max((bgk+bgl)-(bgk*bgl),.12f);let bhi=(((pow(bgm,mix(3f,2.4f,bew))*_e390)*bhh)*bgp)*mix(.14f,.26f,bew);let _e409=bhq;bhq=_e409+(bgs*bhi);}
}
let _e412=bhk;let _e413=bhq;let _e414=bhl;let _e415=bhn;let _e416=bhj;return Bdq(_e412,_e413,_e414,_e415,bgu,_e416);}
fn b_bhx(bht:f32,bhu:f32)->f32{return min(1f,bht*(2.1f-(1.45f*bhu)));}
fn tree_bark(bhy:vec3f,bhz:vec4f,bia:vec3f,bib:vec3f,bic:vec3f,bid:mat4x4f,bie:mat4x4f,bif:mat4x4f,big:mat4x4f,bih:mat4x4f)->mat4x4f{var bjg:vec3f;var bjh:bool;var bji:bool;let bis=vec4(0f);u=Bbq(bid[0],bid[1],bid[2],bid[3],bie[0],bie[1],bie[2],bie[3],bif[0],bif[1],bif[2],bif[3],big[0],big[1],big[2],big[3],bih[0],bih[1],bih[2],bih[3],vec4f(bib,1f),vec4f(bic,0f),vec4(0u),bis,bis,bis,bis,bis,bis,bis);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_ya(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bit=bhz.w;let biu=normalize(bhz.yz);let biv=biu*bit;let biw=Bbw(bia,bhy,vec3f(bhz.x,biu),vec4f(bit,bhy.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(biv);let _e94=dpdy(biv);let _e98=fwidth(bhz.x);let bix=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_yf(_e103,_e107);let _e109=b_yh();let biy=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_fe(bit,_e123);let _e126=b_yw(bhy,biw.bt,bit,_e115,_e119,_e124*biy);let _e128=b_bdg(biw,_e126,bix,0f);let _e130=dpdx(bhy);let _e131=dpdy(bhy);let _e132=b_bdo(_e128.cs,_e130,_e131);bjg=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bji=_e151>0f;}else{bji=true;}
let _e155=bji;bjh=_e155;}else{bjh=false;}
let _e157=bjh;if _e157{let _e158=bjg;let _e159=dpdx(bhy);let _e160=dpdy(bhy);let _e163=b_beh(_e158,bhy,_e159,_e160,_e132.x,_e132.y);bjg=_e163;}
let _e164=bjg;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_hd(_e189,_e193);let _e196=b_bhs(_e164,bhy,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,biv,bhz.x);let bjd=max(-(_e128.cn.cj),0f);let bje=max(dot(_e196.dp,bic),0f);let _e209=u.ao.y;let _e210=b_bhx(bjd,bje);let bjf=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*bjf,_e196.dn,0f,0f),bis);}`;
