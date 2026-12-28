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
fn b_xt(wv:vec3f,ww:vec3f,wx:bool)->Bal{var xi:f32=4096f;var xj:f32=4096f;var xk:vec3f=vec3(0f);var xl:vec3f=vec3(0f);var xm:f32=0f;var xn:i32=-1i;var xo:i32;var xp:i32;var xq:vec3f;var xr:f32;var xs:f32;let xb=vec3<i32>(floor(wv));loop{let _e19=xn;if(_e19<=1i){}else{break;}
{xo=-1i;loop{let _e24=xo;if(_e24<=1i){}else{break;}
{xp=-1i;loop{let _e29=xp;if(_e29<=1i){}else{break;}
{let _e32=xp;let _e33=xo;let _e34=xn;let xc=vec3f(xb+vec3<i32>(_e32,_e33,_e34));xq=vec3f();xr=f32();xs=f32();if wx{let _e44=b_wr(xc);xq=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xr=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_wu(_e44);xs=_e65;}else{let _e73=b_eb(xc.xy+(vec2f(37f,17f)*xc.z));let _e85=b_eb((xc.xy+(vec2f(11f,29f)*xc.z))+vec2f(53.1f,91.7f));xq=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xr=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xs=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xq;let xg=(((xc+vec3(.15f))+(.7f*_e111))-wv)*ww;let _e118=xr;let _e119=xr;let xh=dot(xg,xg)/(_e118*_e119);let _e122=xi;if(xh<_e122){let _e124=xi;xj=_e124;let _e125=xk;xl=_e125;xi=xh;xk=xg;let _e126=xs;xm=_e126;}else{let _e127=xj;if(xh<_e127){xj=xh;xl=xg;}
}
}
continuing{let _e130=xp;xp=_e130+1i;}
}
}
continuing{let _e133=xo;xo=_e133+1i;}
}
}
continuing{let _e136=xn;xn=_e136+1i;}
}
let _e138=xj;let _e140=xi;let _e145=xl;let _e146=xk;let _e152=xm;let _e154=xk.z;let _e159=xl;let _e160=xk;let _e161=xl;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(ww.z,.001f),_e159,_e160-_e161);}
fn b_xy(xu:f32,xv:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xu))*(1f-smoothstep(0f,.35f,xv)));}
fn b_yd(xz:f32,ya:f32)->f32{return smoothstep(.012f,.032f,xz)*(1f-(.8f*ya));}
fn b_yf()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let ye=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(ye+_e23));}
fn b_yu(yg:vec3f,yh:vec3f,yi:f32,yj:f32,yk:f32,yl:f32)->Bch{let ys=normalize(yh.yz);let _e9=b_hd(yj,yk);let _e10=b_jj(ys,yh.x,yi,_e9,yl);let _e11=dpdx(yg);let _e12=dpdy(yg);let _e13=dpdx(yh);let _e14=dpdy(yh);let _e15=dpdx(ys);let _e16=dpdy(ys);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,yk);}
fn b_yz(yv:f32,yw:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gj(yv,yw,_e5,_e9,_e13,_e17);return _e18;}
fn b_zd(za:f32)->f32{var zc:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;zc=_e26>0f;}else{zc=true;}
let _e30=zc;return select(_e4,mix(_e8,_e12,za),_e30);}
fn b_zg(ze:f32)->f32{return smoothstep(.004f,.015f,ze);}
fn b_zl(zh:f32,zi:f32)->f32{let _e5=u.an.x;let _e6=b_yf();let _e8=b_uc(zh,_e5,zi*_e6);return _e8;}
fn b_zm()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zt(zn:f32,zo:f32,zp:f32)->f32{let _e6=u.bf.w;let _e7=b_fj(zn,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_zm();let _e23=b_ts(_e7,_e11,zo,_e15*(1f+(_e16*(1f-zp))));return _e23;}
fn b_aae(zu:vec4f,zv:f32,zw:i32,zx:f32)->f32{var aad:f32=0f;let _e4=b_hg(zu);if(zv<1f){let _e12=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.xy,zx);aad=_e12.z;}
if(zv>0f){let _e16=aad;let _e20=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.zw,zx);aad=mix(_e16,_e20.z,zv);}
let _e23=aad;return _e23-.5019608f;}
fn b_aax(aaf:vec4f,aag:vec4f,aah:f32,aai:i32,aaj:f32,aak:f32)->f32{var aau:f32;var aav:f32=0f;var aaw:i32=1i;let _e7=b_aae(aaf,aah,aai,aaj);aau=.49803922f-_e7;loop{let _e14=aav;if(_e14<1f){}else{break;}
{let _e17=aaw;let aas=min(1f,f32(_e17)*aak);let _e25=b_aae(aaf-(aas*aag),aah,aai,aaj);let aat=(.49803922f-aas)-_e25;if(aat<=0f){let _e29=aau;let _e30=aav;let _e31=b_vs(_e29,aat,_e30,aas);aav=_e31;break;}
aau=aat;aav=aas;}
continuing{let _e33=aaw;aaw=_e33+1i;}
}
let _e35=aav;return _e35;}
fn b_abr(aay:vec4f,aaz:vec4f,aba:f32,abb:i32,abc:f32,abd:f32,abe:f32)->f32{var abp:f32=0f;var abq:i32=1i;let abm=.49803922f-abd;loop{let _e13=abq;if(_e13<=3i){}else{break;}
{let _e16=abq;let _e17=abq;let abn=.075f*f32(_e16*_e17);let _e24=b_aae(aay+(abn*aaz),aba,abb,abc);let _e25=abp;let _e26=b_wc(_e24,abm,abn,abe);abp=max(_e25,_e26);}
continuing{let _e29=abq;abq=_e29+1i;}
}
let _e31=abp;return _e31;}
fn b_aef(abs_:vec3f,abt:f32,abu:vec3f,abv:vec3f,abw:vec2f,abx:f32,aby:f32,abz:f32,aca:f32,acb:i32,acc:f32,acd:Bch)->Bdd{var aec:f32=0f;var aed:f32=0f;var aee:bool;let acq=acd.bx;let acr=acd.by;let acs=normalize(abs_.yz);let act=acd.cd;let acu=acd.ce;let acv=acd.cf;let _e21=u.bg;let acw=_e21.xyz-abu;let acx=normalize(acw);let acy=dot(acx,abv);let acz=max(abw.x,abw.y);let ada=length(acw);let _e30=b_uc(abt,aca,aby);let _e36=b_tv(aby);let _e37=b_vj(ada,abx,acz,abt,aca,acy,_e36);let adc=(1f-(_e30*(1f-abz)))*_e37;let _e44=b_ep(acz/max(.84f*aca,.0001f));let add=mix(adc,_e44,_e30);if((abx*max(adc,add))<=0f){return Bdd(abs_,act,1f);}
let ade=cross(acr,abv);let adf=cross(abv,acq);let adg=dot(acq,ade);let adh=sign(adg)/max(abs(adg),.0000000001f);let adi=vec2f(dot(acx,ade),dot(acx,adf))*((adh*abx)/max(acy,.38f));let adj=((acu*adi.x)+(acv*adi.y))*adc;let _e74=b_ey(acs);let adl=1f-smoothstep(2.8f,4.5f,ada);let _e81=b_hd(aca,acd.cg);let _e91=textureDimensions(bark_atlas_a,0i);let adn=max(abw.x/_e81.x,abw.y/_e81.y)*f32(_e91.x);let ado=log2(max(max(1f,abx/.006f),4f*ada));let adp=log2(max(1f,2f*ada));let adq=max(mix(ado,adp,adl),log2(max(1f,adn)));let adr=mix(8f,12f,smoothstep(.012f,.042f,abx));let ads=mix(4f,adr,adl);let adt=1f/ads;if(adc>0f){let _e130=b_aax(act+(.49803922f*adj),adj,_e74,acb,adq,adt);aec=_e130;}else{let _e131=b_aae(act,_e74,acb,adq);aec=.49803922f-_e131;}
let _e133=aec;let adv=select(0f,_e133-.49803922f,adc>0f);let adw=act-(adv*adj);let _e143=u.bh;let adx=_e143.xyz;let ady=dot(abv,adx);if(ady>0f){aee=acc>0f;}else{aee=false;}
let _e155=aee;if _e155{let adz=vec2f(dot(adx,ade),dot(adx,adf))*(adh*abx);let aea=(acu*adz.x)+(acv*adz.y);let _e166=aec;let _e167=b_abr(adw,aea,_e74,acb,adq,_e166,ady);aed=_e167;}
let aeb=abs_-(((acd.bz*adi.x)+(acd.ca*adi.y))*(adv*adc));let _e178=aed;let _e179=b_wm(acc,add,ady,_e178);return Bdd(aeb,adw,_e179);}
fn b_aek(aeg:f32)->f32{let aei=1.1f*aeg;if(aei<.1f){return(5f*aei)*aei;}
let aej=max(aei-1f,0f);return(aei-.05f)-((5f*aej)*aej);}
fn b_aep(ael:f32,aem:f32)->f32{return clamp(((1.1f*ael)-aem)/.1f,0f,1f);}
fn b_aet(aeq:f32)->f32{let aes=clamp(aeq,0f,1f);return(((aes*aes)*aes)*(1f-(.5f*aes)))+max(aeq-1f,0f);}
fn b_aff(aeu:f32,aev:f32,aew:f32)->f32{let afa=max(aew,.001f);if(aev<.001f){return smoothstep(-1f-afa,-1f+afa,aeu)*(1f-smoothstep(1f-afa,1f+afa,aeu));}
let afb=aeu+(.5f*aev);let afc=aeu-(.5f*aev);let _e32=b_aet(((afb+1f)+afa)/(2f*afa));let _e39=b_aet(((afc+1f)+afa)/(2f*afa));let afd=_e32-_e39;let _e47=b_aet(((afb-1f)+afa)/(2f*afa));let _e54=b_aet(((afc-1f)+afa)/(2f*afa));let afe=_e47-_e54;return((2f*afa)*(afd-afe))/aev;}
fn b_ahf(afg:vec2f,afh:f32,afi:f32,afj:vec2f,afk:vec4f,afl:vec2<i32>)->vec2f{var ahb:vec2f=vec2(1f);var ahc:i32;var ahd:i32;var ahe:i32;let afs=.5f*afk.y;let aft=.06f*afk.y;let afu=afs/.8f;let afv=max(1f/max(afk.x,.001f),aft/.3f);let _e24=b_aek(.8f);let afx=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aft/afv);let afy=vec2(1f-exp(-(afx)));let _e48=b_ep(max(afj.x/min(.5f*afi,afk.y),afj.y/afv));if(_e48<=0f){return afy;}
let aga=vec3f((afg*afi)/vec2(afu),afh/afv);let agb=vec3<i32>(floor(aga));let agc=vec2f(-(afg.y),afg.x);let agd=min(i32(ceil(((.5f*afj.x)/afu)+.8f)),afl.x);let age=fract(aga.z);let agf=(((.5f*afj.y)/afv)+.15f)+((1.15f*aft)/afv);let agg=vec2<i32>(max(i32(ceil((age-agf)-.5f)),-(afl.y)),min(i32(floor((age+agf)-.5f)),afl.y));if(agg.x>agg.y){return afy*(1f-_e48);}
let agh=afi/afu;ahc=-(agd);loop{let _e112=ahc;if(_e112<=agd){}else{break;}
{ahd=-(agd);loop{let _e116=ahd;if(_e116<=agd){}else{break;}
{let _e119=ahd;let _e120=ahc;let agi=vec2f(agb.xy+vec2<i32>(_e119,_e120));if(abs(length(agi+vec2(.5f))-agh)>1.5f){continue;}
ahe=agg.x;loop{let _e134=ahe;if(_e134<=agg.y){}else{break;}
{let _e138=ahe;let agj=vec3f(agi,f32(agb.z+_e138));let _e153=b_eb((agj.xy+(vec2f(29f,13f)*agj.z))+vec2f(3.1f,47.9f));let _e165=b_eb((agj.xy+(vec2f(17f,37f)*agj.z))+vec2f(71.3f,23.7f));let _e173=b_aep(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let agn=agj+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let ago=(agn-aga)*vec3f(afu,afu,afv);let agp=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let agq=dot(ago.xy,afg)/(afs*agp);let agr=sqrt(max(1f-(agq*agq),0f));if(agr<=0f){continue;}
let ags=(afs*agp)*agr;let agt=(aft*agp)*agr;let agu=dot(ago.xy,agc)/ags;let agv=ago.z/agt;let agw=afj.x/ags;let agx=smoothstep(.58f,1f,abs(agu));let agy=1f+(((.21f-agx)*.7f)*(1f-smoothstep(.1f,.7f,agw)));let _e242=b_aff(agu,agw,.065f);let _e248=b_aff(agv/agy,afj.y/(agt*agy),.15f);let agz=_e242*_e248;let _e251=b_aff(agu,agw,.38f);let _e255=b_aff(agv,afj.y/agt,1f);let aha=_e251*_e255;let _e257=ahb;ahb=_e257*(vec2(1f)-(vec2f(agz,aha)*_e173));}
continuing{let _e265=ahe;ahe=_e265+1i;}
}
}
continuing{let _e268=ahd;ahd=_e268+1i;}
}
}
continuing{let _e271=ahc;ahc=_e271+1i;}
}
let _e273=ahb;return mix(afy,vec2(1f)-_e273,_e48);}
fn b_ahp(ahg:vec2f,ahh:f32,ahi:f32,ahj:vec2f)->f32{let _e6=u.az;let _e8=b_ahf(ahg,ahh,ahi,ahj,_e6,b_dw);let aho=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*aho;}
fn b_aia(ahq:vec2f,ahr:f32,ahs:f32,aht:vec2f)->f32{var ahy:bool;var ahz:bool;if false{let _e10=u.az.z;ahy=_e10<=0f;}else{ahy=true;}
let _e14=ahy;if!(_e14){let _e21=u.az.y;ahz=_e21<=0f;}else{ahz=true;}
let _e25=ahz;if _e25{return 0f;}
let _e27=b_ahp(ahq,ahr,ahs,aht);return _e27;}
fn b_aif(aib:f32,aic:f32)->f32{let _e5=u.bf.w;let _e6=b_fj(aib,_e5);let _e10=u.an.x;let _e11=b_fs(_e6,_e10,aic);let _e12=b_zm();return _e11*(1f+_e12);}
fn b_aiy(aig:vec2f,aih:f32,aii:f32,aij:f32,aik:vec2f,ail:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_hd(_e9,_e13);let _e15=b_in(aig,aih,aii,_e14);let _e16=b_aif(aii,aij);let _e26=textureDimensions(bark_atlas_a,0i);let aiv=max(aik.x/_e14.x,aik.y/_e14.y)*f32(_e26.x);let aiw=log2(max(max(1f,_e16/.006f),aiv));let _e36=b_ey(aig);let _e40=u.bi.x;let _e42=b_aae(_e15,_e36,i32(_e40),aiw);return(_e16*_e42)-ail;}
fn b_akr(aiz:vec3f,aja:vec3f,ajb:vec3f,ajc:vec3f,ajd:vec3f,aje:vec3f,ajf:vec3f,ajg:f32,ajh:vec2f,aji:f32,ajj:f32,ajk:vec2f)->vec3f{var ako:bool;var akp:f32;var akq:u32=0u;let _e14=u.bg;let ajx=normalize(_e14.xyz-ajf);let ajy=dot(ajc,ajx);let ajz=ajx-(ajc*ajy);let aka=length(ajz);if!(aka<.0001f){ako=ajy<=0f;}else{ako=true;}
let _e30=ako;if _e30{return aiz;}
let akb=cross(aje,ajc);let akc=cross(ajc,ajd);let akd=dot(ajd,akb);let ake=sign(akd)/max(abs(akd),.0000000001f);let akf=ajz/vec3(aka);let akg=vec2f(dot(akf,akb),dot(akf,akc))*ake;let akh=max((ajh.x+ajh.y)-ajg,0f);let _e54=u.ao.z;akp=((_e54*akh)*aka)/max(ajy,.3f);loop{let _e63=akq;if(_e63<2u){}else{break;}
{let _e66=akp;let aki=akg*_e66;let akj=(aiz-(aki.x*aja))-(aki.y*ajb);let akk=normalize(akj.yz);let _e78=b_aia(akk,akj.x,aji,ajk);let _e79=b_aiy(akk,akj.x,aji,ajj,ajk,_e78);let akm=max((ajh.x+ajh.y)-_e79,0f);let _e86=akp;let _e90=u.ao.z;akp=mix(_e86,((_e90*akm)*aka)/max(ajy,.3f),.5f);}
continuing{let _e98=akq;akq=_e98+1u;}
}
let _e101=akp;let akn=akg*_e101;return(aiz-(akn.x*aja))-(akn.y*ajb);}
fn b_akz(aks:f32,akt:f32,aku:f32)->f32{let aky=mix(.15f,1f,smoothstep(1f,2.5f,aks/max(akt,.0001f)));return(aku*aky)*(.32f+(.24f*smoothstep(.01f,.05f,aks)));}
fn b_aln(ala:vec2f,alb:vec2f,alc:vec2f,ald:i32,ale:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let alk=f32(_e7.x);let all_=log2(alk)+(.25f*log2(max(dot(alb,alb)*dot(alc,alc),.000000000000000000000001f)));let _e21=b_uf(0f);let _e22=b_um(_e21,ale,alk);let alm=max(_e22,all_);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ala,alm);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_amj(alo:vec2f,alp:vec2f)->vec4f{var ami:vec4f;let als=vec2f(830f,510f);let _e7=b_kc(alo*als,alp*als);let alu=_e7.x-.5f;let alv=vec2f(1460f,215f);let alw=alp*alv;let _e21=b_kc((alo*alv)+(vec2f(.58f,.09f)*alu),alw);let _e25=b_ep(max(alw.x,alw.y));let alz=_e25*(_e21.x-.5f);let _e37=b_ep(max(alp.x*als.x,alp.y*als.y));let amb=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);ami=vec4f((.78f*alz)+((.72f*alu)*_e37),amb,0f);let amc=vec2f(1930f,2990f);let amd=alp*amc;let _e67=b_ep(max(amd.x,amd.y));if(_e67>0f){let amf=vec2f(.72f*alu,.85f*alz);let _e81=b_kc(((alo*amc)+amf)+vec2f(37.1f,16.3f),amd);let amh=smoothstep(.68f,.95f,_e81.x);let _e86=ami;ami=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*amh));}
let _e102=ami;return _e102;}
fn b_ang(amk:vec2f,aml:f32,amm:f32,amn:vec2f,amo:f32)->vec4f{var anf:vec4f=vec4(0f);let amu=amk*amm;let _e17=b_ev(vec2f(dot(amu,vec2f(319f,248f)),aml*81f),amn*vec2f(405f,81f));let amv=_e17-.5f;if(amo<1f){let _e27=b_amj(vec2f(amu.x,aml),amn);anf=_e27*vec4f(1f,-(amk.y),1f,1f);}
if(amo>0f){let _e43=b_amj(vec2f(amu.y,aml)+vec2f(.031f,.113f),amn);let _e44=anf;anf=mix(_e44,_e43*vec4f(1f,amk.x,1f,1f),amo);}
let amx=aml*37f;let _e57=b_eb(vec2f(floor(amx),17f));let amz=dot(amk,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ana=(fract(amx)-(.23f+(.54f*_e57)))+(.032f*amz);let _e78=anf.x;let anb=(ana*38f)+(.46f*_e78);let _e88=b_ep(amn.y*1600f);let _e91=anf.x;let anc=(smoothstep(-.32f,.84f,amz)*_e88)*smoothstep(-.5f,.1f,amv+_e91);let and=1f-smoothstep(0f,1f,abs(anb));let ane=1f-smoothstep(0f,1f,abs(anb-.85f));let _e111=anf;return _e111+vec4f((.56f*amv)+(anc*((.39f*ane)-(.57f*and))),0f,(anc*.18f)*(and-ane),0f);}
fn b_aqt(anh:vec3f,ani:Bdd,anj:f32,ank:Bch,anl:vec3f,anm:f32,ann:f32,ano:i32,anp:vec2f,anq:vec3f,anr:f32,ans:f32,ant:f32,anu:f32,anv:f32)->Bcm{var aqk:vec4f=vec4(0f);var aql:vec4f=vec4(0f);var aqm:vec4f=vec4(0f);var aqn:vec2f;var aqo:vec2f=vec2(0f);var aqp:vec3f;var aqq:vec3f=vec3(0f);var aqr:vec3f=vec3(0f);var aqs:vec2f;let aol=normalize(anh.yz);let aom=ani.db;let _e18=b_ey(aol);let aoo=vec2f(-(aol.y),aol.x);let aop=vec2f(dot(ank.cb,aoo),dot(ank.cc,aoo));let aoq=vec2f(ank.bz.x,ank.ca.x);let aor=((ank.bx*aoq.y)-(ank.by*aoq.x))*sign((aop.x*aoq.y)-(aop.y*aoq.x));let aos=ank.ce;let aot=ank.cf;let aou=(ank.bx*aoq.x)+(ank.by*aoq.y);let aov=max(length(ank.bx),length(ank.by));let aow=smoothstep(.0005f,.002f,aov);let aox=1f-(.82f*aow);let aoy=max(length(ank.cb),length(ank.cc));let aoz=1f-smoothstep(.24f,.85f,aoy);let _e81=textureDimensions(bark_atlas_b);let apa=i32(u32(round(log2(f32(_e81.x))))+1u)-1i;if(aoz<=0f){let apb=textureLoad(bark_atlas_b,vec2(0i),apa);return Bcm(anl,0f,1f,vec4f(apb.xy,0f,0f));}
let _e114=b_hg(aom);let _e115=b_hg(aos);let _e116=b_hg(aot);if(_e18<1f){let _e124=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqk=_e124;let _e130=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.xy,_e115.xy,_e116.xy);aqm=_e130;}
if(_e18>0f){let _e138=textureSampleGrad(bark_atlas_a,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aql=_e138;let _e139=aqm;let _e145=textureSampleGrad(bark_atlas_b,bark_repeat,_e114.zw,_e115.zw,_e116.zw);aqm=mix(_e139,_e145,_e18);}
if(aoz<1f){let _e152=textureLoad(bark_atlas_b,vec2(0i),apa);let _e153=aqm;aqm=mix(_e152,_e153,aoz);}
let _e156=aqk;let _e157=aql;let apg=mix(_e156,_e157,_e18);let _e159=b_zg(anj);let api=mix((.45f*aoz)*(1f-aow),1f,_e159);let _e168=b_fj(anj,anv);let _e169=b_fe(_e168,anu);let apj=(aoz*_e159)*_e169;let apk=apg.z-.5019608f;let _e176=aqk.x;let _e181=aql.x;let apl=vec2f(mix(-(aol.y)*(_e176-.5019608f),aol.x*(_e181-.5019608f),_e18),apg.y-.5019608f)*2.007874f;let apm=aor-(anl*dot(anl,aor));let apn=apm*inverseSqrt(max(dot(apm,apm),.000000000000000000000001f));let apo=cross(anl,apn);let app=apo*sign(dot(apo,aou));let apq=sqrt(max(.02f,1f-dot(apl,apl)));let apr=smoothstep(0f,.002f,anm);let _e212=b_hd(anm,ank.cg);let _e215=u.bg;let apt=abs(dot(anl,normalize(_e215.xyz-anq)));let apu=mix(.18f,1f,smoothstep(.1f,.58f,apt));let apv=mix(.32f,1f,smoothstep(.1f,.54f,apt));let _e233=b_akz(anj,anu,api);let apw=max(apj,aoz*_e233)*mix(.32f,ann,apr);aqn=apl*(apw*apu);if(ans>0f){let _e245=b_ur(ant,anm);let apx=(ans*aoz)*max(_e245-apw,0f);if(_e18<1f){let _e258=b_aln(_e114.xy,aos.xy,aot.xy,ano,_e212);aqo=_e258*vec2f(-(aol.y),1f);}
if(_e18>0f){let _e266=aqo;let _e270=b_aln(_e114.zw,aos.zw,aot.zw,ano,_e212);aqo=mix(_e266,_e270*vec2f(aol.x,1f),_e18);}
let _e276=aqn;let _e277=aqo;aqn=_e276+(_e277*apx);}
let _e282=aqn.x;let _e286=aqn.y;aqp=normalize(((anl*apq)+(apn*_e282))+(app*_e286));let apy=abs(aos)+abs(aot);let apz=max(1.15f*anp.x,.00001f);let _e308=b_ep(aov/apz);let aqa=(((anp.y*aoz)*api)*smoothstep(0f,.001f,anp.x))*_e308;if(aqa>0f){if(_e18<1f){let _e319=b_kz(aom.xy,apz,apy.xy,_e212);aqq=_e319*vec3f(1f,-(aol.y),1f);}
if(_e18>0f){let _e330=b_kz(aom.zw,apz,apy.zw,_e212);let aqb=_e330*vec3f(1f,aol.x,1f);let _e336=aqq;aqq=mix(_e336,aqb,_e18);}
let _e338=aqq;aqq=_e338*aqa;let _e341=aqm.z;let _e343=aqq.x;aqm.z=_e341+(.28f*_e343);let _e347=aqp;let _e349=aqq.y;let _e352=aqq.z;aqp=normalize(_e347-(.3f*((apn*_e349)+(app*_e352))));}
let _e361=u.bg;let aqc=length(_e361.xyz-anq);let aqd=((((1f-smoothstep(1.4f,2.35f,aqc))*(1f-smoothstep(.0007f,.0016f,aov)))*smoothstep(.18f,.55f,apt))*aoz)*api;if(aqd>0f){if(_e18<1f){let _e391=b_mf(aom.xy,apy.xy,aov,apr,anr,_e212);aqr=_e391*vec3f(1f,-(aol.y),1f);}
if(_e18>0f){let _e402=b_mf(aom.zw,apy.zw,aov,apr,anr,_e212);let aqe=_e402*vec3f(1f,aol.x,1f);let _e408=aqr;aqr=mix(_e408,aqe,_e18);}
let aqf=smoothstep(.004f,.02f,anm);let aqg=((aqd*mix(.24f,.56f,apj))*mix(.32f,1f,aqf))*(1f-(.44f*anr));let _e427=aqm.z;let _e431=aqr.x;aqm.z=_e427+((.42f*aqg)*_e431);let _e435=aqm.w;let _e441=aqr.x;aqm.w=_e435+((mix(.26f,.64f,aqf)*aqg)*_e441);let _e444=aqp;let _e448=aqr.y;let _e451=aqr.z;aqp=normalize(_e444-((.86f*aqg)*((apn*_e448)+(app*_e451))));}
let _e459=aqm;aqs=(2f*api)*(_e459.zw-vec2(.5019608f));let _e470=b_ep(aov*880f);let aqh=((1f-_e159)*aoz)*_e470;if(aqh>0f){let aqi=vec2f(anj*(length(ank.cb)+length(ank.cc)),abs(aoq.x)+abs(aoq.y));let _e487=b_ang(aol,anh.x,anj,aqi,_e18);let _e488=aqp;aqp=normalize(_e488-((aqh*apu)*((apn*_e487.y)+(app*_e487.z))));let _e499=aqs.x;aqs.x=_e499+(aqh*(_e487.x+_e487.w));}
let _e505=aqp;let _e513=aqm;let _e516=aqs.x;let _e518=aqs.y;return Bcm(_e505,((apk*apw)*apr)*apv,mix(1f,apg.w,apw*apv),vec4f(_e513.xy,_e516,_e518*aox));}
fn b_arw(aqu:vec3f,aqv:f32,aqw:Bcm,aqx:Bch,aqy:vec2f,aqz:vec3f,ara:f32,arb:f32,arc:vec4f,ard:f32)->Bcz{var aru:vec2f=vec2(0f);var arv:bool;let aro=normalize(aqu.yz);if(arc.z>0f){arv=arc.y>0f;}else{arv=false;}
let _e24=arv;if _e24{let _e28=b_ahf(aro,aqu.x,aqv,aqy,arc,b_dx);aru=arc.z*_e28;}
let arp=1f-smoothstep(.24f,.85f,max(length(aqx.cb),length(aqx.cc)));let arq=mix(1f,.89f,arb*arp)-(.12f*aqw.cl.z);let arr=vec3f(1.16f,1f,.76f)*aqw.cl.z;let _e65=aru.x;let ars=(aqz*max(vec3(.16f),vec3(1f)+arr))*(1f+(arc.w*_e65));let _e74=aru.y;let art=(-.03f*arc.y)*_e74;let _e87=b_ey(aro);return Bcz(aqw,ars,clamp(ara*arq,.04f,1f),0f,aqw.ck*(1f-(.12f*ard)),art,1f,0f,aqx.cd,_e87,abs(aqx.ce)+abs(aqx.cf),0f);}
fn b_ase(arx:f32,ary:f32,arz:f32)->f32{let asd=smoothstep(0f,.1f,ary)*(1f-smoothstep(0f,.05f*max(ary,.01f),arz));return arx*(1f-asd);}
fn b_aso(asf:f32,asg:f32,ash:f32)->f32{let asl=max(ash,0f);let asm_=((.5208f*exp(-1.744f*asl))+((asf*.2839f)*exp(-2.376f*asl)))+((asg*.3891f)*exp(-1.619f*asl));let asn=((.754f*exp(-1.62f*asl))+((asf*.5795f)*exp(-2.34f*asl)))+((asg*.3038f)*exp(-1.44f*asl));let _e46=u.bd.x;return mix(asm_,asn,_e46);}
fn b_ast(asp:f32,asq:f32)->f32{return select(asp,asp+(.5f*asq),b_dv);}
fn b_asy(asu:f32,asv:f32)->f32{return asu*asv;}
fn b_atb(asz:f32)->f32{let _e8=b_eb(vec2f(asz*53f,(asz*131f)+11f));return _e8;}
fn b_atn(atc:f32,atd:f32,ate:f32,atf:f32)->f32{let atk=atd-atc;let atl=sqrt(max((atf*atf)-((.6f*atk)*atk),0f))/atk;if(atl<.001f){return smoothstep(atc,atd,ate);}
let atm=(ate-atc)/atk;let _e22=b_aet(atm+(.5f*atl));let _e26=b_aet(atm-(.5f*atl));return(_e22-_e26)/atl;}
fn b_auf(ato:f32,atp:f32,atq:f32,atr:f32,ats:vec3f,att:f32,atu:f32)->f32{let _e8=b_atn(atq,atq+atr,ato,atp);let aud=clamp((ato-atq)/(atq+(2f*atr)),0f,1f);let _e21=b_atn(atq+atr,atq+(2.2f*atr),ato,atp);let aue=_e8*(1f-_e21);return(((_e8*att)+((ats.x*aud)*_e8))+((ats.y*aue)*att))+(((ats.z*1f)*aue)*smoothstep(0f,.25f,atu));}
fn b_awb(aug:vec2f,auh:f32,aui:f32,auj:f32,auk:vec2f,aul:vec2f,aum:vec4f,aun:vec3f)->Bdj{var avz:f32;var awa:f32;let auw=aun.x;let aux=aum.z;let auy=aum.w;let auz=select(0f,aun.z,b_dv);let _e15=b_ast(auy,auz);let _e17=b_aso(aux,_e15,aun.y);let _e19=b_asy(aum.x,auj);let avc=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return avc;}
let avd=_e19*(1f+max(aum.y,0f));let ave=1f+(3f*auz);let avf=_e19*ave;let avg=max(auk.x,auk.y)/_e19;let avh=1f+max(aum.y,0f);let avi=vec3f((aug*aui)/vec2(avf),auh/avd);let _e71=b_ev(vec2f(dot(avi.xy,vec2f(.9f,-.7f)),avi.z*1.3f),vec2f((auk.x*1.14f)/avf,(auk.y*1.3f)/avd));let _e90=b_ev(vec2f(dot(avi.xy,vec2f(-.6f,1.1f)),avi.z*1.1f),vec2f((auk.x*1.3f)/avf,(auk.y*1.1f)/avd));let avj=vec2f(_e71,_e90);let avk=(avi+vec3f(.9f*(aul-vec2(.5f)),.45f*((aul.x+aul.y)-1f)))+(.55f*vec3f(avj.x-.5f,avj.y-.5f,.5f*(avj.x-avj.y)));let avl=vec3f(ave,ave,avh);let _e123=b_xt(avk,avl,false);let _e125=b_atb(_e123.ah);let avo=(2f*_e125)-1f;let avp=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let avq=1f+(auw*((.4f*avo)+(.75f*avp)));let avr=.2f*max(aun.y,0f);let avs=vec3f(aux,auy,auz);avz=_e123.ag;let _e158=avz;let _e163=b_auf(_e158,avg,avr+.012f,.14f,avs,avq,_e123.ai);awa=_e163;let _e168=u.bd.x;if(_e168>0f){let avt=vec2f(auk.x/avf,auk.y/_e19)*8f;let _e188=b_ev(vec2f(dot(avi.xy,vec2f(.8f,-.6f)),avi.z*avh)*8f,avt);let _e203=b_ev((vec2f(dot(avi.xy,vec2f(-.6f,.8f)),avi.z*avh)*8f)+vec2f(17.3f,29.1f),avt);let _e204=avz;let avw=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_auf(avw,avg,avr+.006f,.06f,avs,avq,_e123.ai);let _e216=awa;let _e220=u.bd.x;awa=mix(_e216,_e215,_e220);let _e222=avz;let _e226=u.bd.x;avz=mix(_e222,avw,_e226);}
let _e228=avz;let avy=clamp(_e228/max(avg,.00001f),0f,1f);let _e235=awa;let _e245=avz;return Bdj(_e235,mix(.5f,_e125,avy),_e125,select(vec3(.5f),avk+(_e123.aj/avl),b_dv),clamp(.5f+(_e245/max(avg,.15f)),.5f,1f));}
fn b_awh(awc:vec3f)->f32{let awe=floor(awc);let _e9=b_eb(awe.xy+(vec2f(37f,17f)*awe.z));let _e21=b_eb((awe.xy+(vec2f(11f,29f)*awe.z))+vec2f(53.1f,91.7f));let _e28=b_atb(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_axk(awi:vec2f,awj:f32,awk:f32,awl:f32,awm:vec2f,awn:vec4f,awo:vec3f)->vec3f{var axh:bool;var axi:bool;var axj:bool;if!(awn.x<=0f){axh=awl<=0f;}else{axh=true;}
let _e16=axh;if!(_e16){axi=awk<=awl;}else{axi=true;}
let _e22=axi;if _e22{return vec3f(.5f,0f,0f);}
let aww=.3f+(.7f*smoothstep(2.5f,20f,awk/awl));let _e41=b_ep(max(awm.x,awm.y)/(awn.x*aww));let awy=smoothstep(1f,2.5f,awk/awl)*smoothstep(0f,.002f,min(awn.x,awl));let awz=awo.z*awy;if(_e41<=0f){let _e56=b_aek(awz);return vec3f(.5f,_e56,0f);}
let axa=(awi*awk)/vec2(awl);let _e65=b_awb(axa,awj,awl,aww,awm,vec2(.5f),awn,awo);let _e69=b_ast(awn.w,awo.z);let _e71=b_aso(awn.z,_e69,awo.y);let axd=mix(.5f,_e65.df,awy*_e41);let axe=(_e65.de-_e71)*_e41;if false{axj=awo.z<=0f;}else{axj=true;}
let _e86=axj;if _e86{return vec3f(axd,0f,axe);}
let _e90=b_awh(_e65.dh);let _e91=b_aep(awz,_e90);let _e93=b_aep(awz,_e65.dg);let axg=mix(_e91,_e93,_e65.di);let _e96=b_aek(awz);return vec3f(axd,mix(_e96,axg,_e41),axe);}
fn b_axr(axl:vec3f,axm:vec3f)->vec3f{let _e4=u.ba;let axp=mix(axl,_e4.xyz,axm.z);let _e11=u.az.w;let axq=axp*(1f+(_e11*axm.y));let _e19=u.ay;return mix(axq,_e19.xyz,axm.x);}
fn b_ayw(axs:f32,axt:f32,axu:vec3f,axv:f32,axw:f32,axx:f32,axy:f32,axz:f32,aya:f32,ayb:f32,ayc:vec2f,ayd:f32,aye:vec2f,ayf:f32)->Baf{var ayv:Baf;let _e16=u.bh;let ayu=dot(axu,_e16.xyz);let _e20=b_re(axs,axt,axu.y,ayu,axv,axw,axx,axy,axz,aya,ayb,ayc,ayd,aye);ayv=_e20;let _e24=ayv.ac;let _e25=b_rj(_e24,ayf);ayv.ac=_e25;let _e26=ayv;return _e26;}
fn b_azl(ayx:Bcm,ayy:f32,ayz:f32,aza:f32,azb:f32,azc:f32,azd:f32)->f32{let _e12=b_tj(ayx.cj,ayx.cl.x,ayx.cl.z,ayy,ayz,aza,azb,azc,azd);return _e12;}
fn b_azt(azm:Bcz,azn:Bcz,azo:f32)->Bcz{let azs=Bcm(normalize(mix(azm.cn.ci,azn.cn.ci,azo)),mix(azm.cn.cj,azn.cn.cj,azo),mix(azm.cn.ck,azn.cn.ck,azo),mix(azm.cn.cl,azn.cn.cl,azo));return Bcz(azs,mix(azm.co,azn.co,azo),mix(azm.cp,azn.cp,azo),mix(azm.cq,azn.cq,azo),mix(azm.cr,azn.cr,azo),mix(azm.cs,azn.cs,azo),mix(azm.ct,azn.ct,azo),mix(azm.cu,azn.cu,azo),mix(azm.cv,azn.cv,azo),mix(azm.cw,azn.cw,azo),mix(azm.cx,azn.cx,azo),mix(azm.cy,azn.cy,azo));}
fn b_bde(azu:Bbw,azv:Bch,azw:vec2f,azx:f32)->Bcz{var bcm:f32=1f;var bcn:bool;var bco:Bdd;var bcp:vec3f;var bcq:bool;var bcr:bool;var bcs:bool;var bct:Bcm;var bcu:Bcz;var bcv:f32=0f;var bcw:vec2f=vec2(0f);var bcx:bool;var bcy:bool;var bcz:vec3f;var bda:f32;var bdb:f32;var bdc:f32;var bdd:f32;let bac=normalize(azu.br);let bad=azu.bu.x;let bae=normalize(azu.bt.yz);let baf=bae*bad;let bag=azv.bx;let bah=azv.by;let bai=azv.bz;let baj=azv.ca;let _e19=u.ap.x;let bak=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bcn=_e35>0f;}else{bcn=false;}
let _e39=bcn;if _e39{let _e51=b_ev(vec2f(dot(baf,vec2f(.8f,.6f)),azu.bt.x)/vec2(bak),azw/vec2(bak));let _e52=bcm;let _e56=u.ap.y;bcm=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_yz(bad,max(azu.bu.y,0f));let _e68=b_zd(_e67);let _e71=u.am;let _e75=u.av;let bao=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_go(bad,_e81);let _e85=u.au;let baq=mix(bao,_e85.xyz,_e82);let _e88=b_zg(bad);let _e92=u.an.x;let _e93=b_gx(_e92,_e68);let _e97=u.bf.w;let _e98=b_fj(bad,_e97);let _e102=u.an.x;let bat=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zl(bad,_e68);let _e110=b_zt(bad,_e68,_e109);let bav=_e88*_e110;let baw=max(azu.bs.y,0f);let bax=azx*smoothstep(1.8f,3.5f,baw/max(bad,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bay=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let baz=saturate(bay+_e146);let _e151=b_yf();let _e158=u.an.x;let _e162=u.bi.x;let _e167=u.ao.y;let _e168=b_aef(azu.bt,bad,azu.bs,bac,azw,bav,_e68*_e151,azu.bv.z,_e158,i32(_e162),_e167,azv);bco=_e168;let _e171=bco.da;bcp=mix(_e171,azu.bt,baz*.9f);let _e179=u.bg;let bba=distance(_e179.xyz,azu.bs);if b_dv{bcq=_e88>0f;}else{bcq=false;}
let _e189=bcq;if _e189{bcr=bay>0f;}else{bcr=false;}
let _e195=bcr;if _e195{let _e201=u.ao.z;bcs=_e201>0f;}else{bcs=false;}
let _e205=bcs;if _e205{let _e208=u.bg;let bbb=dot(bac,normalize(_e208.xyz-azu.bs));let bbc=max(azw.x,azw.y);let _e220=u.az.y;let _e227=u.ao.z;let bbd=((.03f*_e220)*bay)*_e227;let _e237=b_ep(bbc/max(bbd,.00000001f));let bbe=(((1f-smoothstep(3f,8f,bba))*_e237)*smoothstep(.24f,.65f,bbb))*bat;if(bbe>0f){let _e246=bcp;let bbf=normalize(_e246.yz);let _e250=bcp.x;let _e251=b_aia(bbf,_e250,bad,azw);if(_e251>0f){let _e255=bcp.x;let _e257=b_aiy(bbf,_e255,bad,_e68,azw,0f);let _e258=bcp;let _e263=b_akr(_e258,bai,baj,bac,bag,bah,azu.bs,_e257-_e251,vec2f(_e257,0f),bad,_e68,azw);let _e264=bcp;bcp=mix(_e264,_e263,bbe);}
}
}
let _e267=bco;let _e271=u.an.x;let _e278=u.bi.x;let _e282=u.be;let _e290=u.an.x;let _e294=u.bf.w;let _e295=b_aqt(azu.bt,_e267,bad,azv,bac,_e88*_e271,mix(.32f,_e93,_e88),i32(_e278),_e282.xy,azu.bs,mix(1f,baz,_e88),_e109,bav,_e290,_e294);bct=_e295;if(_e88<1f){let _e301=bct;let _e302=bcm;let _e307=u.am.w;let _e310=u.az;let _e311=b_arw(azu.bt,bad,_e301,azv,azw,baq*_e302,_e307,_e82,_e310,azx);bcu=_e311;if(_e88<=0f){let _e314=bcu;return _e314;}
}
let _e315=bcp;let bbj=normalize(_e315.yz);let _e321=u.az.y;let bbk=((.05f*_e321)*bay)*smoothstep(.55f,1.2f,bba);let bbl=max(azw,vec2(bbk));let _e336=u.bc.x;let _e340=u.bc.y;let _e344=u.ba.w;let _e345=bcv;let _e346=b_ase(_e340,_e344,_e345);let _e349=u.bc;let bbm=vec4f(_e336,_e346,_e349.zw);let _e353=bcp.x;let _e357=u.an.x;let _e360=u.ao;let _e365=u.ba.w;let _e367=b_axk(bbj,_e353,bad,_e357,bbl,bbm,vec3f(_e360.xw,_e365));if b_dv{let _e377=u.az.z;bcx=_e377>0f;}else{bcx=false;}
let _e381=bcx;if _e381{let _e387=u.az.y;bcy=_e387>0f;}else{bcy=false;}
let _e391=bcy;if _e391{let _e395=u.az.z;let _e397=bcp.x;let _e400=u.az;let _e402=b_ahf(bbj,_e397,bad,bbl,_e400,b_dx);bcw=_e395*_e402;}
let _e406=bct.cl.y;let _e410=u.ay.w;let bbo=_e406*_e410;let _e413=bcw.x;let _e416=b_axr(baq,vec3f(bbo,_e413,_e367.y));bcz=_e416;let _e419=bct.cj;let bbp=max(_e419,0f);let _e423=bct.cj;let bbq=max(-(_e423),0f);let _e427=bcz;let bbr=dot(_e427,vec3f(.2126f,.7152f,.0722f));let _e434=bcz;let _e438=u.as_;let bbs=(vec3(bbr)-_e434)+_e438.xyz;let _e443=u.bh;let bbt=smoothstep(-.45f,.65f,-(dot(bac,_e443.xyz)));let _e452=u.bh;let bbu=saturate(.5f-(.5f*dot(bac,_e452.xyz)));let bbv=bbu*mix(.55f,1f,1f-smoothstep(0f,2.5f,baw));let _e469=bcz;let _e472=u.aq;let _e477=u.aq.w;let _e483=u.ar;let _e488=u.ar.w;let _e493=u.as_.w;let _e500=u.at;let _e505=u.at.w;let bbw=((_e469+((_e472.xyz*_e477)*bbq))+(((_e483.xyz*_e488)+(bbs*_e493))*bbp))+((_e500.xyz*_e505)*bbv);let _e512=u.ao.x;bda=_e512*((2f*_e367.x)-1f);let _e521=bct.cj;let bbx=smoothstep(-.18f,.14f,_e521);let bby=smoothstep(.015f,.003f,max(azw.x,azw.y));bdb=_e367.z;let _e535=bdb;let _e540=bda;let bbz=vec3(1f+((.1f*bat)*_e535))+(((_e540*mix(.28f,.62f,bbx))*mix(1f,.45f,bby))*vec3f(.32f,.27f,.19f));let bca=1f-smoothstep(0f,.22f+bad,baw);let _e561=bcm;let _e563=bct.ck;let _e567=u.am.w;let _e575=u.bf.x;let _e576=b_ayw(baw,bad,bac,_e561,bbq,_e563,bax,_e567,bbo,azu.bv.x,baf,azu.bt.x,azw,_e575);let bcc=_e576.ad;let _e580=bct.cl.z;let _e586=u.ap.y;let _e592=u.ap.x;let _e599=bct.cl.w;let bcd=(1f+_e580)+(((.6f*_e586)*smoothstep(0f,.02f,_e592))*_e599);let _e603=bcm;let bce=saturate((((bbw*bbz)*_e603)*bcd)*_e576.aa)*(1f-(.28f*bcc));let bcf=mix(bce,_e576.ab,_e576.ac);if(_e576.ac>.001f){let bcg=normalize(bac+vec3f(0f,.48f,0f));let _e628=bct.ci;bct.ci=normalize(mix(_e628,bcg,.52f*_e576.ac));}
let bch=max(bca,bax);let _e636=bct.ck;let _e640=u.ap.z;bdc=_e636*(1f-(_e640*bch));let _e649=u.bc.x;let _e655=u.ba.w;let _e657=bdb;let bci=((.018f*_e649)*_e655)*_e657;let _e662=u.az.y;let _e666=bcw.y;let bcj=bat*(((-.03f*_e662)*_e666)+bci);let _e670=bct;let _e674=u.am.w;let _e678=u.an.z;let _e679=b_azl(_e670,_e674,_e678,_e68,_e67,bbo,bcc);bdd=_e679;let _e681=bdd;bdd=mix(_e681,.95f,.85f*_e576.ac);let _e690=u.bf.w;let _e691=b_fj(bad,_e690);let _e695=u.an.x;let _e696=b_fe(_e691,_e695);let _e700=u.an.x;let bck=(_e696*smoothstep(.015f,.032f,_e700))*(1f-smoothstep(.08f,.35f,baz));let _e711=bct;let _e712=bdd;let _e713=bdc;let _e715=bco.dc;let _e717=bco.db;let _e718=b_ey(bae);let bcl=Bcz(_e711,bcf,_e712,bbo,_e713,bcj,_e715,bck,_e717,_e718,abs(azv.ce)+abs(azv.cf),_e576.ac);if(_e88<1f){let _e728=bcu;let _e729=b_azt(_e728,bcl,_e88);return _e729;}
return bcl;}
fn b_bdm(bdf:f32,bdg:vec3f,bdh:vec3f)->vec2f{let bdl=.22f*max(length(bdg),length(bdh));let _e8=dpdx(bdf);let _e9=dpdy(bdf);return clamp(vec2f(_e8,_e9),vec2(-(bdl)),vec2(bdl));}
fn b_bef(bdn:vec3f,bdo:vec3f,bdp:vec3f,bdq:vec3f,bdr:f32,bds:f32)->vec3f{let bdz=cross(bdq,bdn);let bea=cross(bdn,bdp);let beb=dot(bdp,bdz);let _e11=u.bg;let bec=abs(dot(bdn,normalize(_e11.xyz-bdo)));let bed=(bdr*bdz)+(bds*bea);let bee=normalize(bdn-((bed*sign(beb))/vec3(max(abs(beb),.0000000001f))));return normalize(mix(bdn,bee,smoothstep(0f,.6f,bec)));}
fn b_bhq(beg:vec3f,beh:vec3f,bei:vec3f,bej:Bcm,bek:f32,bel:f32,bem:f32,ben:f32,beo:f32,bep:vec4f,beq:f32,ber:vec4f,bes:vec4f,bet:f32,beu:f32,bev:vec2f,bew:vec2f,bex:f32)->Bdq{var bhh:vec3f;var bhi:vec3f;var bhj:f32;var bhk:f32=1f;var bhl:f32;var bhm:f32=0f;var bhn:f32;var bho:vec3f;var bhp:bool;let _e20=u.bh;let bfq=_e20.xyz;let _e24=u.bg;let bfr=_e24.xyz-beh;let bfs=length(bfr);let bft=normalize(bfr);let bfu=1f-smoothstep(24f,36f,bfs);bhh=beg;bhi=bei;bhj=bek;bhl=bel;bhn=ben;if(bfu>0f){bhm=saturate(-2.4f*bej.cj)*bfu;let bfv=dot(bei,vec3f(.3f,.6f,.1f));let _e55=bhi;let _e60=bhj;let _e61=b_so(_e55,bej.cj,bej.ck,bej.cl.w,beo,bfu,_e60,bes,bet);bhi=_e61.xyz;bhj=_e61.w;let _e70=bhh;let bfx=(((((beo*(1f-smoothstep(5.5f,8.5f,bfs)))*smoothstep(.24f,.56f,abs(dot(_e70,bft))))*smoothstep(.008f,.095f,bej.cj))*smoothstep(.55f,.88f,bej.ck))*(1f-(.85f*beu)))*bfu;if(bfx>.005f){let _e97=b_oz(bep,beq,ber,bej.cl.w,bev,bew,bex);let bfz=_e97.x*bfx;if(bfz>.001f){let bga=vec3f(.26f,.29f,.23f)*clamp((bfv*2f)+.42f,.48f,1.25f);let _e114=bhi;bhi=mix(_e114,bga,.6f*bfz);let _e118=bhn;bhn=max(_e118,bfz);let _e129=bhh.y;let bgb=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bhh;let bgc=normalize(cross(bgb,_e134));let _e137=bhh;let bgd=cross(_e137,bgc);let bge=(.22f*bfx)*(1f-smoothstep(2f,5f,bfs));let _e147=bhh;bhh=normalize(_e147-(bge*((bgc*_e97.y)+(bgd*_e97.z))));}
}
let bgf=clamp(bes.w*smoothstep(.01f,.25f,-(bej.cj)),0f,1f);let _e166=bhm;let bgg=(_e166*smoothstep(.58f,.84f,bek))*(1f-(.75f*bgf));let _e176=bhm;let bgh=_e176*(1f-smoothstep(.58f,.8f,bek));let _e183=bhj;let _e184=bhn;bhj=saturate(_e183+(bfu*(((.14f*_e184)-(.1f*bej.cl.z))-(.08f*bej.cl.w))));let _e200=bhj;let _e201=bhn;bhj=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bhj;bhj=mix(_e207,.95f,saturate(.85f*beu));let _e213=bhj;bhj=mix(_e213,.94f,bgg);let _e216=bhj;bhj=mix(_e216,.55f,.65f*bgh);let _e221=bhl;bhl=max(_e221,.03f*bgh);let _e225=bhl;let _e230=bhn;bhl=_e225*(((1f-(.86f*bgg))*(1f-(.82f*_e230)))*(1f-(.88f*beu)));let _e242=bhh;let _e243=bhj;let _e244=b_mu(_e242,bft,bfq,_e243);bhk=mix(1f,_e244,bfu);}
let _e247=bhi;let _e248=bhk;bho=_e247*_e248;let _e251=bhh;let bgi=dot(_e251,bfq);let _e253=bhh;let bgj=dot(_e253,bft);let bgk=1f-saturate(bgj);let _e258=bhj;let _e264=bhm;let bgl=((smoothstep(.62f,.94f,_e258)*bej.ck)*(1f-(.85f*_e264)))*bfu;let bgm=(beu*.92f)*bfu;let bgn=max(bgl,bgm);let _e275=bhi;let bgo=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bgp=vec3f(.18f,.24f,.06f);let bgq=mix(bgo,bgp,saturate(beu*1.15f));let bgr=mix(.11f,.24f,beu);let bgs=bgq*((pow(bgk,mix(4.2f,3f,beu))*bgn)*bgr);if(min(bgi,bgj)>0f){bhp=bem>0f;}else{bhp=false;}
let _e313=bhp;if _e313{let bgt=normalize(bfq+bft);let _e316=bhh;let bgu=saturate(dot(_e316,bgt));let _e319=bhl;if(_e319>0f){let bgv=1f-saturate(dot(bgt,bft));let bgw=((((bgv*bgv)*bgv)*bgv)*bgv)*smoothstep(0f,.02f,bel);let _e334=bhl;let bgx=mix(_e334,1f,bgw)*(1f-((bfu*saturate(-3f*bej.cj))*.7f));let _e347=bhj;let _e348=bhj;let bgy=max(.08f,_e347*_e348);let bgz=1f-((bgu*bgu)*(1f-(bgy*bgy)));let bha=bgy*bgy;let bhb=vec2f(bgi,bgj)*sqrt(vec2(bha)+((1f-bha)*vec2f(bgj*bgj,bgi*bgi)));let bhc=.5f/max(bhb.x+bhb.y,.000001f);let bhd=((bgy*bgy)*bhc)/(bgz*bgz);let _e382=bho;bho=mix(_e382,vec3(bhd),bgx);}
if(bgn>.001f){let _e390=b_nb(mix(.55f,.72f,beu),bgu);let bhf=.25f/max((bgi+bgj)-(bgi*bgj),.12f);let bhg=(((pow(bgk,mix(3f,2.4f,beu))*_e390)*bhf)*bgn)*mix(.14f,.26f,beu);let _e409=bho;bho=_e409+(bgq*bhg);}
}
let _e412=bhi;let _e413=bho;let _e414=bhj;let _e415=bhl;let _e416=bhh;return Bdq(_e412,_e413,_e414,_e415,bgs,_e416);}
fn b_bhv(bhr:f32,bhs:f32)->f32{return min(1f,bhr*(2.1f-(1.45f*bhs)));}
fn tree_bark(bhw:vec3f,bhx:vec4f,bhy:vec3f,bhz:vec3f,bia:vec3f,bib:mat4x4f,bic:mat4x4f,bid:mat4x4f,bie:mat4x4f,bif:mat4x4f)->mat4x4f{var bje:vec3f;var bjf:bool;var bjg:bool;let biq=vec4(0f);u=Bbq(bib[0],bib[1],bib[2],bib[3],bic[0],bic[1],bic[2],bic[3],bid[0],bid[1],bid[2],bid[3],bie[0],bie[1],bie[2],bie[3],bif[0],bif[1],bif[2],bif[3],vec4f(bhz,1f),vec4f(bia,0f),vec4(0u),biq,biq,biq,biq,biq,biq,biq);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_xy(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bir=bhx.w;let bis=normalize(bhx.yz);let bit=bis*bir;let biu=Bbw(bhy,bhw,vec3f(bhx.x,bis),vec4f(bir,bhw.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(bit);let _e94=dpdy(bit);let _e98=fwidth(bhx.x);let biv=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_yd(_e103,_e107);let _e109=b_yf();let biw=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_fe(bir,_e123);let _e126=b_yu(bhw,biu.bt,bir,_e115,_e119,_e124*biw);let _e128=b_bde(biu,_e126,biv,0f);let _e130=dpdx(bhw);let _e131=dpdy(bhw);let _e132=b_bdm(_e128.cs,_e130,_e131);bje=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bjg=_e151>0f;}else{bjg=true;}
let _e155=bjg;bjf=_e155;}else{bjf=false;}
let _e157=bjf;if _e157{let _e158=bje;let _e159=dpdx(bhw);let _e160=dpdy(bhw);let _e163=b_bef(_e158,bhw,_e159,_e160,_e132.x,_e132.y);bje=_e163;}
let _e164=bje;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_hd(_e189,_e193);let _e196=b_bhq(_e164,bhw,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,bit,bhx.x);let bjb=max(-(_e128.cn.cj),0f);let bjc=max(dot(_e196.dp,bia),0f);let _e209=u.ao.y;let _e210=b_bhv(bjb,bjc);let bjd=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*bjd,_e196.dn,0f,0f),biq);}`;
