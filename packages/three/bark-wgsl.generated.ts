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
const b_dq:f32=1040f;const b_dr:f32=-1048f;const b_ds:f32=.8f;const b_dt:vec3f=vec3f(.86f,1f,.46f);const b_du:bool=false;const b_dv:vec2<i32>=vec2<i32>(1i,0i);const b_dw:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bbq;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_ea(dx:vec2f)->f32{var dz:vec3f;dz=fract(vec3f(dx.x,dx.y,dx.x)*.1031f);let _e9=dz;let _e10=dz;let _e11=dz;dz=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=dz.x;let _e22=dz.y;let _e25=dz.z;return fract((_e20+_e22)*_e25);}
fn b_ef(eb:vec2f,ec:vec2<i32>)->vec2f{return vec2f(vec2<i32>(eb)+ec);}
fn b_el(eg:vec2f)->f32{let ei=floor(eg);let ej=fract(eg);let ek=(ej*ej)*(vec2(3f)-(2f*ej));let _e13=b_ef(ei,vec2<i32>(0i,0i));let _e14=b_ea(_e13);let _e18=b_ef(ei,vec2<i32>(1i,0i));let _e19=b_ea(_e18);let _e25=b_ef(ei,vec2<i32>(0i,1i));let _e26=b_ea(_e25);let _e30=b_ef(ei,vec2<i32>(1i,1i));let _e31=b_ea(_e30);return mix(mix(_e14,_e19,ek.x),mix(_e26,_e31,ek.x),ek.y);}
fn b_eo(em:f32)->f32{return 1f-smoothstep(.5f,1f,em);}
fn b_eu(ep:vec2f,eq:vec2f)->f32{let _e7=b_eo(max(eq.x,eq.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_el(ep);return .5f+((_e11-.5f)*_e7);}
fn b_ex(ev:vec2f)->f32{return smoothstep(.36f,.64f,ev.x*ev.x);}
fn b_fd(ey:f32,ez:f32)->f32{let fc=ey/max(ez,.0001f);return(smoothstep(0f,.0001f,ez)*smoothstep(1f,2.5f,fc))*(.67f+(.33f*smoothstep(2.5f,20f,fc)));}
fn b_fm(fe:f32,ff:f32,fg:f32)->f32{let fk=smoothstep(.032f,.085f,ff)*smoothstep(.08f,.28f,fe);let fl=min(.003f+((.031f+(.021f*fk))*fg),.055f);let _e19=b_fd(fe,ff);return(_e19*smoothstep(0f,.02f,ff))*fl;}
fn b_gd(fn_:f32,fo:f32,fp:f32,fq:f32,fr:f32,fs:f32)->f32{let fz=clamp((fn_-fp)/max(fq,.000001f),0f,1f);let ga=(fz*fz)*(3f-(2f*fz));if(fr>0f){let gb=clamp((max(fo,0f)-fr)/max(fs,.000001f),0f,1f);let gc=1f-((gb*gb)*(3f-(2f*gb)));return select(gc,ga*gc,fp>0f);}
return select(0f,ga,fp>0f);}
fn b_gi(ge:f32,gf:f32)->f32{return select(0f,1f-smoothstep(gf,max(2f*gf,.000001f),ge),gf>0f);}
fn b_gr(gj:f32,gk:f32)->f32{let gn=clamp(gk,0f,1f);let go=max(gj,0f);let gp=max(.0066f,.45f*go);let gq=max(.0066f*(.32f+(.75f*gn)),(.45f*go)*(.04f+(1.03f*gn)));return gq/gp;}
fn b_gv(gs:f32)->vec2f{let gu=clamp(gs*12f,.36f,1.44f);return vec2f(gu,gu*1.3333334f);}
fn b_ho(gw:vec2f,gx:f32,gy:f32,gz:f32)->vec4f{let _e4=b_gv(gz);let hf=gw*gy;let hg=smoothstep(.08f,.28f,gy);let _e18=b_el(vec2f(dot(hf,vec2f(.62f,-.48f)),(gx*.58f)+11.3f));let hh=_e18-.5f;let _e30=b_el(vec2f(dot(hf,vec2f(-.44f,.66f))+7.1f,gx*.52f));let hi=_e30-.5f;let hj=vec2f(.24f*hh,.22f*hi)*hg;let _e46=b_el(vec2f(dot(hf,vec2f(5.1f,3.7f)),gx*2.3f));let hk=_e46-.5f;let hl=((hf/vec2(_e4.x))+vec2(.114f*hk))+vec2(hj.x);let hm=((gx/_e4.y)+(.19f*hk))+hj.y;let hn=.32f*(.36f/_e4.x);return vec4f(hl.x,hm+(hn*hf.y),hl.y+.37f,(hm-(hn*hf.x))+.57f);}
fn b_ik(hp:vec2f,hq:f32,hr:f32,hs:f32,ht:f32)->vec4f{var ij:vec4f;let _e5=b_ho(hp,hq,hr,hs);ij=_e5;let hz=clamp(ht,0f,1f)*smoothstep(.035f,.12f,hr);if(hz>.001f){let ia=hp*hr;let ib=dot(ia,vec2f(3.4f,-2.6f))+(hq*1.9f);let ic=dot(ia,vec2f(2.1f,3.1f))-(hq*1.35f);let id=smoothstep(.28f,.92f,sin(ic)*sin((ib*.65f)+1.1f));let ie=((.105f*hz)*id)*cos(ib);let if_=((-.072f*hz)*id)*sin(ic);let ig=dot(ia,vec2f(-2.8f,3.6f))+(hq*1.15f);let ih=smoothstep(.42f,.96f,cos(ig)*sin((hq*2.4f)-(ib*.4f)));let ii=((.068f*hz)*ih)*sin(ig);let _e74=ij;ij=_e74+vec4f(ie+ii,if_,-(ie+ii),if_);}
let _e80=ij;return _e80;}
fn b_jd(il:vec2f,im:vec2f)->vec3f{let ip=floor(il);let iq=fract(il);let _e7=b_ef(ip,vec2<i32>(0i,0i));let _e8=b_ea(_e7);let _e12=b_ef(ip,vec2<i32>(1i,0i));let _e13=b_ea(_e12);let _e17=b_ef(ip,vec2<i32>(0i,1i));let _e18=b_ea(_e17);let _e22=b_ef(ip,vec2<i32>(1i,1i));let _e23=b_ea(_e22);let iv=(iq*iq)*(vec2(3f)-(2f*iq));let iw=(6f*iq)*(vec2(1f)-iq);let ix=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),iv.x);let iy=mix(ix.x,ix.y,iv.y);let iz=iw*vec2f(mix(_e13-_e8,_e23-_e18,iv.y),ix.y-ix.x);let ja=im*im;let jb=vec2(1f)/(vec2(1f)+(.13461539f*ja));let jc=vec2(1f)/(vec2(1f)+(.41666666f*ja));return vec3f(.5f+(((iy-.5f)*jb.x)*jb.y),(iz*jc)*jb.yx);}
fn b_ka(je:vec2f,jf:f32,jg:vec2f,jh:vec2f)->vec3f{var jz:vec3f;let jm=jh/vec2(jf);let jn=jm*vec2f(1.65f,.23f);let jo=jg*jn;let _e16=b_eo(.5f*max(jo.x,jo.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_jd(je*jn,jo);jz=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let jr=jg*(2.7f*jm);let _e41=b_eo(.5f*max(jr.x,jr.y));if(_e41>0f){let _e47=b_jd(je*(2.7f*jm),jr);let _e48=jz;jz=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let ju=jm*vec2f(13f,4f);let jv=jg*ju;let _e69=b_eo(max(jv.x,jv.y));if(_e69>0f){let jx=(je*ju)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_jd(jx,jv);let _e80=jz;jz=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=jz;return _e93;}
fn b_lg(kb:vec2f,kc:vec2f,kd:f32,ke:f32,kf:f32,kg:vec2f)->vec3f{var lf:vec3f=vec3(0f);let kn=ke*(1f-(.92f*kf));let ko=kg/vec2f(.36f,.48f);let kp=mix(vec2f(42f,290f),vec2f(225f,38f),kn)*ko;let kq=kc*kp;let _e29=b_eo(.85f*max(kq.x,kq.y));if(_e29>0f){let _e36=b_jd(kb*kp,kq);let _e42=b_eo(1.6f*max(kq.x,kq.y));let ku=_e36.x-.5f;let kv=mix(ku,(.19f-abs(ku))*1.4f,.55f*_e42);let kw=mix(1f,1.35f*clamp(-(ku)*6f,-1f,1f),.45f*_e42);let _e66=lf;lf=_e66+(_e29*vec3f(kv,(_e36.y*kw)*mix(.3f,.82f,kn),(_e36.z*kw)*mix(.72f,.26f,kn)));}
let kx=mix(vec2f(175f,620f),vec2f(620f,230f),kn)*ko;let ky=kc*kx;let _e96=b_eo(.95f*max(ky.x,ky.y));let kz=_e96*(1f-smoothstep(.00035f,.0014f,kd));if(kz>0f){let _e110=b_jd((kb*kx)+vec2f(7.3f,13.1f),ky);let _e111=lf;lf=_e111+(kz*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let lb=mix(vec2f(460f,1420f),vec2f(1480f,520f),kn)*ko;let lc=kc*lb;let _e140=b_eo(.95f*max(lc.x,lc.y));let ld=_e140*(1f-smoothstep(.00018f,.00072f,kd));if(ld>0f){let _e154=b_jd((kb*lb)+vec2f(-19.4f,27.8f),lc);let _e155=lf;lf=_e155+(ld*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,kn),_e154.z*mix(1.2f,.48f,kn)));}
let _e174=lf;return _e174;}
fn b_lv(lh:vec3f,li:vec3f,lj:vec3f,lk:f32)->f32{let lp=saturate(dot(lh,lj));let lq=saturate(dot(lh,li));let lr=max(0f,dot(li,lj)-(lp*lq));let ls=(.36f*lk)*lk;let lt=1f-((.5f*ls)/(ls+.33f));let lu=(.45f*ls)/(ls+.09f);return lt+((lu*lr)/max(.22f,max(lp,lq)));}
fn b_mc(lw:f32,lx:f32)->f32{let ma=1f/max(lw,.18f);let mb=max(1f-(lx*lx),.0001f);return((2f+ma)*pow(mb,.5f*ma))/6.2831855f;}
fn b_nh(md:vec2f,me:vec2f,mf:f32,mg:vec2f)->vec3f{let ml=vec2f(11f,14f)*(mg/vec2f(.36f,.48f));let mm=max(me.x*ml.x,me.y*ml.y);let _e21=b_eo(mm*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let mp=md*ml;let mq=floor(mp);let _e34=b_ea(mq+vec2f(89.2f,23.4f));let mr=smoothstep(.68f,.82f,_e34);if(mr<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_ea(mq+vec2f(17.3f,41.9f));let _e54=b_ea(mq+vec2f(53.1f,11.7f));let mu=((mp-mq)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let mv=dot(mu,mu);if(mv>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let mw=sqrt(mv);let mx=atan2(mu.y,mu.x);let my=_e49*6.2831855f;let mz=((1f+(.18f*cos((5f*mx)+my)))+(.12f*sin((9f*mx)-my)))+(.1f*clamp(mf,-.5f,.5f));let na=(.16f+(.13f*_e54))*mz;let nb=max(mm*.95f,na*.22f);let nc=1f-smoothstep(na-nb,na+(.4f*nb),mw);let nd=smoothstep(na*.55f,na*.88f,mw)*nc;let ne=nc*((.72f+(.35f*nd))+(.22f*clamp(mf,-.4f,.4f)));let nf=mu/vec2(max(mw,.02f));let ng=((nd*(1f-smoothstep(na*.84f,na+(.35f*nb),mw)))*mr)*_e21;return vec3f(mix(.038f,saturate(ne)*mr,_e21),nf.x*ng,nf.y*ng);}
fn b_oa(ni:vec4f,nj:f32,nk:vec4f,nl:f32,nm:vec2f,nn:vec2f,no:f32)->vec3f{var nz:vec3f=vec3(0f);let _e16=b_el(vec2f(dot(nn,vec2f(.72f,-.54f)),(no*.65f)+4.3f));let _e26=b_el(vec2f(dot(nn,vec2f(-.48f,.86f))+13.7f,no*1.35f));let ny=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(ny<=.005f){return vec3(0f);}
if(nj<1f){let _e46=b_nh(ni.xy,nk.xy,nl,nm);nz=_e46;}
if(nj>0f){let _e49=nz;let _e52=b_nh(ni.zw,nk.zw,nl,nm);nz=mix(_e49,_e52,nj);}
let _e54=nz;return _e54*ny;}
fn b_qf(ob:f32,oc:f32,od:f32,oe:f32,of_:f32,og:f32,oh:f32,oi:f32,oj:f32,ok:f32,ol:f32,om:vec2f,on:f32,oo:vec2f)->Baf{var qc:bool;var qd:bool;var qe:bool;let pd=clamp(ol,0f,1f);let pe=smoothstep(-.42f,.65f,-(oe));let pf=(smoothstep(.1f,.82f,oe)*smoothstep(.45f,2.8f,ob))*oj;let pg=smoothstep(.12f,.7f,od);let ph=smoothstep(.018f,.095f,oc);let pi=ph*(1f-smoothstep(.2f,(2.6f+oc)+(1.5f*pd),ob));if(pi<=0f){qc=oi<=.001f;}else{qc=false;}
let _e52=qc;if _e52{qd=ob>.36f;}else{qd=false;}
let _e58=qd;if _e58{qe=pf<=.01f;}else{qe=false;}
let _e64=qe;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let pj=vec2f(dot(om,vec2f(.76f,-.65f)),on)*4.4f;let _e84=b_eu(pj,oo*4.4f);let pl=vec2f(dot(om,vec2f(-.55f,.83f))+3.7f,on)*14f;let _e96=b_eu(pl,oo*14f);let _e113=b_eu(vec2f(dot(om,vec2f(.82f,.57f))*12f,on*1.15f),vec2f(oo.x*12f,oo.y*1.15f));let po=clamp(((.46f*pe)+(.86f*pg))+(.8f*pd),0f,1f);let pp=((((_e84+(.24f*(_e96-.5f)))+(.34f*og))+(.32f*(1f-oh)))+(.2f*ok))+(.42f*pd);let pq=smoothstep(.32f,.78f,pp);let pr=clamp((((pi*po)*oj)*pq)*(((.44f+(.38f*(1f-of_)))+(.36f*pg))+(.48f*pd)),0f,.84f);let ps=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pg),0f,1f));let pt=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,oc);let pu=clamp((((.62f*oi)*(.5f+(.5f*_e113)))+((((pi*(1f-oh))*.28f)*pt)*(.55f+(.45f*pe))))+((((ph*pe)*.14f)*pt)*(1f-smoothstep(1.2f,6f,ob))),0f,.56f);let pv=(.23f+(.12f*_e84))+(.16f*pd);let pw=smoothstep(.015f,.085f,oc)*(1f-smoothstep(.01f,pv,ob));let px=(smoothstep(.01f,.1f,oc)*(1f-smoothstep(.12f,(.85f+oc)+(.5f*pd),ob)))*saturate(((.65f+og)+(1f-of_))+(.45f*pd));let py=clamp(max(px,max(.76f*pw,.52f*pu)),0f,1f);let pz=vec3(1f)+((pf*((.09f*smoothstep(.35f,.85f,_e84))*(1f-og)))*vec3f(1.05f,1f,.92f));let qa=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*pw);let qb=vec3(1f-(.4f*pu));return Baf((pz*qa)*qb,ps,pr,py,pu);}
fn b_qk(qg:f32,qh:f32)->f32{return 1f-pow(1f-qg,(4f*qh)*qh);}
fn b_rp(ql:vec3f,qm:f32,qn:f32,qo:f32,qp:f32,qq:f32,qr:f32,qs:vec4f,qt:f32)->vec4f{var rn:vec3f;var ro:f32;rn=ql;ro=qr;if(qq>0f){let rd=saturate(-2.4f*qm)*qq;let re=saturate(2.8f*qm)*qq;let rf=dot(ql,vec3f(.3f,.6f,.1f));let rg=(rd*smoothstep(.94f,.3f,qn))*qp;let rh=vec3f(.3f,.135f,.055f)*clamp((rf*3.4f)+.26f,.3f,1.45f);let _e43=rn;rn=mix(_e43,rh,.54f*rg);let ri=clamp(qs.w,0f,1f);let rj=1f-(.55f*clamp(qt,0f,1f));let rk=clamp(((ri*rg)*rj)*1.15f,0f,.92f);let _e65=rn;rn=mix(_e65,qs.xyz,rk);let _e68=ro;let _e69=ro;ro=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*rk);let _e78=rn;rn=_e78*(vec3(1f)-(rd*vec3f(.11f,.2f,.28f)));let rl=1f+(.45f*clamp(qt,0f,1f));let rm=(vec3(rf*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=rn;rn=mix(_e108,rm,clamp((.28f*rl)*re,0f,.52f));let _e116=ro;ro=mix(_e116,clamp(.9f+(.06f*clamp(qt,0f,1f)),.9f,.97f),re);let _e128=rn;rn=_e128*(1f+((qq*qp)*clamp(.2f*qo,-.18f,.22f)));}
let _e139=rn;let _e140=ro;return vec4f(_e139,_e140);}
fn b_sk(rq:f32,rr:f32,rs:f32,rt:f32,ru:f32,rv:f32,rw:f32,rx:f32,ry:f32)->f32{let si=saturate(-1.85f*rq);let sj=rt+(ru*(((si*(.5f+(.5f*rv)))-(1.4f*rq))+(.36f*rs)));return saturate((mix(sj,rr,rw)+((.55f*ru)*rx))-(.28f*ry));}
fn b_st(sl:f32,sm:f32,sn:f32,so:f32)->f32{let _e6=b_fm(sl,sm,sn);return(1.8f*so)*_e6;}
fn b_sw(su:f32)->f32{return smoothstep(.14f,.24f,su);}
fn b_td(sx:f32,sy:f32,sz:f32)->f32{let _e3=b_sw(sz);return(_e3*smoothstep(.025f,.065f,sx))*smoothstep(.005f,.01f,sy);}
fn b_tg(te:f32)->f32{return max(4f*te,.005f);}
fn b_tn(th:f32,ti:f32,tj:f32)->f32{let _e6=b_gv(ti);return log2(max(((.75f*th)*tj)/_e6.x,1f));}
fn b_ts(to:f32,tp:f32)->f32{return to/max(.0066f,.45f*tp);}
fn b_uk(tt:f32,tu:f32,tv:f32,tw:f32,tx:f32,ty:f32,tz:f32)->f32{let uh=min(tx,.085f)*smoothstep(.015f,.11f,tw);let ui=smoothstep(.6f,2f,tu/max(tv,.000001f));let uj=mix(1f-smoothstep(3.5f,8f,tt),ui,tz);let _e30=b_eo(tv/max(.0001f,.84f*uh));return(uj*_e30)*smoothstep(.32f,.88f,ty);}
fn b_ut(ul:f32,um:f32,un:f32,uo:f32)->f32{return mix(un,uo,ul/max(ul-um,.000001f));}
fn b_vd(uu:f32,uv:f32,uw:f32,ux:f32)->f32{let vc=(uu-uv)-(uw*ux);return smoothstep(.025f,.12f+(uw*.13f),vc);}
fn b_vn(ve:f32,vf:f32,vg:f32,vh:f32)->f32{let vm=((ve*vf)*smoothstep(0f,.22f,vg))*vh;return 1f-(.72f*vm);}
fn b_vs(vo:vec3f)->vec2f{var vr:u32;let vq=bitcast<vec3<u32>>(vec3<i32>(vo));vr=(((vq.x*2654435769u)+(vq.y*2246822507u))+(vq.z*3266489909u))+1757159915u;let _e17=vr;let _e18=vr;vr=(_e17^(_e18>>16u))*2146121005u;let _e24=vr;let _e25=vr;vr=(_e24^(_e25>>15u))*2221713035u;let _e31=vr;let _e32=vr;vr=_e31^(_e32>>16u);let _e36=vr;let _e40=vr;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_vv(vt:vec2f)->f32{return fract((vt.x*91.6875f)+(vt.y*13.875f));}
fn b_wu(vw:vec3f,vx:vec3f,vy:bool)->Bal{var wj:f32=4096f;var wk:f32=4096f;var wl:vec3f=vec3(0f);var wm:vec3f=vec3(0f);var wn:f32=0f;var wo:i32=-1i;var wp:i32;var wq:i32;var wr:vec3f;var ws:f32;var wt:f32;let wc=vec3<i32>(floor(vw));loop{let _e19=wo;if(_e19<=1i){}else{break;}
{wp=-1i;loop{let _e24=wp;if(_e24<=1i){}else{break;}
{wq=-1i;loop{let _e29=wq;if(_e29<=1i){}else{break;}
{let _e32=wq;let _e33=wp;let _e34=wo;let wd=vec3f(wc+vec3<i32>(_e32,_e33,_e34));wr=vec3f();ws=f32();wt=f32();if vy{let _e44=b_vs(wd);wr=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));ws=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_vv(_e44);wt=_e65;}else{let _e73=b_ea(wd.xy+(vec2f(37f,17f)*wd.z));let _e85=b_ea((wd.xy+(vec2f(11f,29f)*wd.z))+vec2f(53.1f,91.7f));wr=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));ws=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));wt=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=wr;let wh=(((wd+vec3(.15f))+(.7f*_e111))-vw)*vx;let _e118=ws;let _e119=ws;let wi=dot(wh,wh)/(_e118*_e119);let _e122=wj;if(wi<_e122){let _e124=wj;wk=_e124;let _e125=wl;wm=_e125;wj=wi;wl=wh;let _e126=wt;wn=_e126;}else{let _e127=wk;if(wi<_e127){wk=wi;wm=wh;}
}
}
continuing{let _e130=wq;wq=_e130+1i;}
}
}
continuing{let _e133=wp;wp=_e133+1i;}
}
}
continuing{let _e136=wo;wo=_e136+1i;}
}
let _e138=wk;let _e140=wj;let _e145=wm;let _e146=wl;let _e152=wn;let _e154=wl.z;let _e159=wm;let _e160=wl;let _e161=wm;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(vx.z,.001f),_e159,_e160-_e161);}
fn b_wx(wv:f32)->f32{return smoothstep(.012f,.032f,wv);}
fn b_wz()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let wy=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(wy+_e23));}
fn b_xm(xa:vec3f,xb:vec3f,xc:f32,xd:f32,xe:f32)->Bcg{let xk=normalize(xb.yz);let _e8=b_ik(xk,xb.x,xc,xd,xe);let _e9=dpdx(xa);let _e10=dpdy(xa);let _e11=dpdx(xb);let _e12=dpdy(xb);let _e13=dpdx(xk);let _e14=dpdy(xk);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bcg(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_xr(xn:f32,xo:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gd(xn,xo,_e5,_e9,_e13,_e17);return _e18;}
fn b_xv(xs:f32)->f32{var xu:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;xu=_e26>0f;}else{xu=true;}
let _e30=xu;return select(_e4,mix(_e8,_e12,xs),_e30);}
fn b_xy(xw:f32)->f32{return smoothstep(.004f,.015f,xw);}
fn b_yd(xz:f32,ya:f32)->f32{let _e5=u.an.x;let _e6=b_wz();let _e8=b_td(xz,_e5,ya*_e6);return _e8;}
fn b_ye()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_yl(yf:f32,yg:f32,yh:f32)->f32{let _e6=u.an.x;let _e10=u.ao.z;let _e11=b_ye();let _e18=b_st(yf,_e6,yg,_e10*(1f+(_e11*(1f-yh))));return _e18;}
fn b_yv(ym:vec4f,yn:f32,yo:i32,yp:f32)->f32{var yu:f32=0f;if(yn<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,ym.xy,yp);yu=_e11.z;}
if(yn>0f){let _e15=yu;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,ym.zw,yp);yu=mix(_e15,_e19.z,yn);}
let _e22=yu;return _e22-.5019608f;}
fn b_zo(yw:vec4f,yx:vec4f,yy:f32,yz:i32,za:f32,zb:f32)->f32{var zl:f32;var zm:f32=0f;var zn:i32=1i;let _e7=b_yv(yw,yy,yz,za);zl=.49803922f-_e7;loop{let _e14=zm;if(_e14<1f){}else{break;}
{let _e17=zn;let zj=min(1f,f32(_e17)*zb);let _e25=b_yv(yw-(zj*yx),yy,yz,za);let zk=(.49803922f-zj)-_e25;if(zk<=0f){let _e29=zl;let _e30=zm;let _e31=b_ut(_e29,zk,_e30,zj);zm=_e31;break;}
zl=zk;zm=zj;}
continuing{let _e33=zn;zn=_e33+1i;}
}
let _e35=zm;return _e35;}
fn b_aai(zp:vec4f,zq:vec4f,zr:f32,zs:i32,zt:f32,zu:f32,zv:f32)->f32{var aag:f32=0f;var aah:i32=1i;let aad=.49803922f-zu;loop{let _e13=aah;if(_e13<=3i){}else{break;}
{let _e16=aah;let _e17=aah;let aae=.075f*f32(_e16*_e17);let _e24=b_yv(zp+(aae*zq),zr,zs,zt);let _e25=aag;let _e26=b_vd(_e24,aad,aae,zv);aag=max(_e25,_e26);}
continuing{let _e29=aah;aah=_e29+1i;}
}
let _e31=aag;return _e31;}
fn b_acw(aaj:vec3f,aak:f32,aal:vec3f,aam:vec3f,aan:vec2f,aao:f32,aap:f32,aaq:f32,aar:f32,aas:i32,aat:f32,aau:Bcg)->Bdc{var act:f32=0f;var acu:f32=0f;var acv:bool;let abh=aau.bx;let abi=aau.by;let abj=normalize(aaj.yz);let abk=aau.cd;let abl=aau.ce;let abm=aau.cf;let _e21=u.bg;let abn=_e21.xyz-aal;let abo=normalize(abn);let abp=dot(abo,aam);let abq=max(aan.x,aan.y);let abr=length(abn);let _e30=b_td(aak,aar,aap);let _e36=b_sw(aap);let _e37=b_uk(abr,aao,abq,aak,aar,abp,_e36);let abt=(1f-(_e30*(1f-aaq)))*_e37;let _e44=b_eo(abq/max(.84f*aar,.0001f));let abu=mix(abt,_e44,_e30);if((aao*max(abt,abu))<=0f){return Bdc(aaj,abk,1f);}
let abv=cross(abi,aam);let abw=cross(aam,abh);let abx=dot(abh,abv);let aby=sign(abx)/max(abs(abx),.0000000001f);let abz=vec2f(dot(abo,abv),dot(abo,abw))*((aby*aao)/max(abp,.38f));let aca=((abl*abz.x)+(abm*abz.y))*abt;let _e74=b_ex(abj);let acc=1f-smoothstep(2.8f,4.5f,abr);let _e80=b_gv(aar);let _e90=textureDimensions(bark_atlas_a,0i);let ace=max(aan.x/_e80.x,aan.y/_e80.y)*f32(_e90.x);let acf=log2(max(max(1f,aao/.006f),4f*abr));let acg=log2(max(1f,2f*abr));let ach=max(mix(acf,acg,acc),log2(max(1f,ace)));let aci=mix(8f,12f,smoothstep(.012f,.042f,aao));let acj=mix(4f,aci,acc);let ack=1f/acj;if(abt>0f){let _e129=b_zo(abk+(.49803922f*aca),aca,_e74,aas,ach,ack);act=_e129;}else{let _e130=b_yv(abk,_e74,aas,ach);act=.49803922f-_e130;}
let _e132=act;let acm=select(0f,_e132-.49803922f,abt>0f);let acn=abk-(acm*aca);let _e142=u.bh;let aco=_e142.xyz;let acp=dot(aam,aco);if(acp>0f){acv=aat>0f;}else{acv=false;}
let _e154=acv;if _e154{let acq=vec2f(dot(aco,abv),dot(aco,abw))*(aby*aao);let acr=(abl*acq.x)+(abm*acq.y);let _e165=act;let _e166=b_aai(acn,acr,_e74,aas,ach,_e165,acp);acu=_e166;}
let acs=aaj-(((aau.bz*abz.x)+(aau.ca*abz.y))*(acm*abt));let _e177=acu;let _e178=b_vn(aat,abu,acp,_e177);return Bdc(acs,acn,_e178);}
fn b_adb(acx:f32)->f32{let acz=1.1f*acx;if(acz<.1f){return(5f*acz)*acz;}
let ada=max(acz-1f,0f);return(acz-.05f)-((5f*ada)*ada);}
fn b_adg(adc:f32,add:f32)->f32{return clamp(((1.1f*adc)-add)/.1f,0f,1f);}
fn b_adk(adh:f32)->f32{let adj=clamp(adh,0f,1f);return(((adj*adj)*adj)*(1f-(.5f*adj)))+max(adh-1f,0f);}
fn b_adw(adl:f32,adm:f32,adn:f32)->f32{let adr=max(adn,.001f);if(adm<.001f){return smoothstep(-1f-adr,-1f+adr,adl)*(1f-smoothstep(1f-adr,1f+adr,adl));}
let ads=adl+(.5f*adm);let adt=adl-(.5f*adm);let _e32=b_adk(((ads+1f)+adr)/(2f*adr));let _e39=b_adk(((adt+1f)+adr)/(2f*adr));let adu=_e32-_e39;let _e47=b_adk(((ads-1f)+adr)/(2f*adr));let _e54=b_adk(((adt-1f)+adr)/(2f*adr));let adv=_e47-_e54;return((2f*adr)*(adu-adv))/adm;}
fn b_afw(adx:vec2f,ady:f32,adz:f32,aea:vec2f,aeb:vec4f,aec:vec2<i32>)->vec2f{var afs:vec2f=vec2(1f);var aft:i32;var afu:i32;var afv:i32;let aej=.5f*aeb.y;let aek=.06f*aeb.y;let ael=aej/.8f;let aem=max(1f/max(aeb.x,.001f),aek/.3f);let _e24=b_adb(.8f);let aeo=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aek/aem);let aep=vec2(1f-exp(-(aeo)));let _e48=b_eo(max(aea.x/min(.5f*adz,aeb.y),aea.y/aem));if(_e48<=0f){return aep;}
let aer=vec3f((adx*adz)/vec2(ael),ady/aem);let aes=vec3<i32>(floor(aer));let aet=vec2f(-(adx.y),adx.x);let aeu=min(i32(ceil(((.5f*aea.x)/ael)+.8f)),aec.x);let aev=fract(aer.z);let aew=(((.5f*aea.y)/aem)+.15f)+((1.15f*aek)/aem);let aex=vec2<i32>(max(i32(ceil((aev-aew)-.5f)),-(aec.y)),min(i32(floor((aev+aew)-.5f)),aec.y));if(aex.x>aex.y){return aep*(1f-_e48);}
let aey=adz/ael;aft=-(aeu);loop{let _e112=aft;if(_e112<=aeu){}else{break;}
{afu=-(aeu);loop{let _e116=afu;if(_e116<=aeu){}else{break;}
{let _e119=afu;let _e120=aft;let aez=vec2f(aes.xy+vec2<i32>(_e119,_e120));if(abs(length(aez+vec2(.5f))-aey)>1.5f){continue;}
afv=aex.x;loop{let _e134=afv;if(_e134<=aex.y){}else{break;}
{let _e138=afv;let afa=vec3f(aez,f32(aes.z+_e138));let _e153=b_ea((afa.xy+(vec2f(29f,13f)*afa.z))+vec2f(3.1f,47.9f));let _e165=b_ea((afa.xy+(vec2f(17f,37f)*afa.z))+vec2f(71.3f,23.7f));let _e173=b_adg(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let afe=afa+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let aff=(afe-aer)*vec3f(ael,ael,aem);let afg=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let afh=dot(aff.xy,adx)/(aej*afg);let afi=sqrt(max(1f-(afh*afh),0f));if(afi<=0f){continue;}
let afj=(aej*afg)*afi;let afk=(aek*afg)*afi;let afl=dot(aff.xy,aet)/afj;let afm=aff.z/afk;let afn=aea.x/afj;let afo=smoothstep(.58f,1f,abs(afl));let afp=1f+(((.21f-afo)*.7f)*(1f-smoothstep(.1f,.7f,afn)));let _e242=b_adw(afl,afn,.065f);let _e248=b_adw(afm/afp,aea.y/(afk*afp),.15f);let afq=_e242*_e248;let _e251=b_adw(afl,afn,.38f);let _e255=b_adw(afm,aea.y/afk,1f);let afr=_e251*_e255;let _e257=afs;afs=_e257*(vec2(1f)-(vec2f(afq,afr)*_e173));}
continuing{let _e265=afv;afv=_e265+1i;}
}
}
continuing{let _e268=afu;afu=_e268+1i;}
}
}
continuing{let _e271=aft;aft=_e271+1i;}
}
let _e273=afs;return mix(aep,vec2(1f)-_e273,_e48);}
fn b_agg(afx:vec2f,afy:f32,afz:f32,aga:vec2f)->f32{let _e6=u.az;let _e8=b_afw(afx,afy,afz,aga,_e6,b_dv);let agf=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*agf;}
fn b_agr(agh:vec2f,agi:f32,agj:f32,agk:vec2f)->f32{var agp:bool;var agq:bool;if false{let _e10=u.az.z;agp=_e10<=0f;}else{agp=true;}
let _e14=agp;if!(_e14){let _e21=u.az.y;agq=_e21<=0f;}else{agq=true;}
let _e25=agq;if _e25{return 0f;}
let _e27=b_agg(agh,agi,agj,agk);return _e27;}
fn b_agw(ags:f32,agt:f32)->f32{let _e5=u.an.x;let _e6=b_fm(ags,_e5,agt);let _e7=b_ye();return _e6*(1f+_e7);}
fn b_ahp(agx:vec2f,agy:f32,agz:f32,aha:f32,ahb:vec2f,ahc:f32)->f32{let _e9=u.an.x;let _e10=b_gv(_e9);let _e14=u.an.x;let _e15=b_ho(agx,agy,agz,_e14);let _e16=b_agw(agz,aha);let _e26=textureDimensions(bark_atlas_a,0i);let ahm=max(ahb.x/_e10.x,ahb.y/_e10.y)*f32(_e26.x);let ahn=log2(max(max(1f,_e16/.006f),ahm));let _e36=b_ex(agx);let _e40=u.bi.x;let _e42=b_yv(_e15,_e36,i32(_e40),ahn);return(_e16*_e42)-ahc;}
fn b_aji(ahq:vec3f,ahr:vec3f,ahs:vec3f,aht:vec3f,ahu:vec3f,ahv:vec3f,ahw:vec3f,ahx:f32,ahy:vec2f,ahz:f32,aia:f32,aib:vec2f)->vec3f{var ajf:bool;var ajg:f32;var ajh:u32=0u;let _e14=u.bg;let aio=normalize(_e14.xyz-ahw);let aip=dot(aht,aio);let aiq=aio-(aht*aip);let air=length(aiq);if!(air<.0001f){ajf=aip<=0f;}else{ajf=true;}
let _e30=ajf;if _e30{return ahq;}
let ais=cross(ahv,aht);let ait=cross(aht,ahu);let aiu=dot(ahu,ais);let aiv=sign(aiu)/max(abs(aiu),.0000000001f);let aiw=aiq/vec3(air);let aix=vec2f(dot(aiw,ais),dot(aiw,ait))*aiv;let aiy=max((ahy.x+ahy.y)-ahx,0f);let _e54=u.ao.z;ajg=((_e54*aiy)*air)/max(aip,.3f);loop{let _e63=ajh;if(_e63<2u){}else{break;}
{let _e66=ajg;let aiz=aix*_e66;let aja=(ahq-(aiz.x*ahr))-(aiz.y*ahs);let ajb=normalize(aja.yz);let _e78=b_agr(ajb,aja.x,ahz,aib);let _e79=b_ahp(ajb,aja.x,ahz,aia,aib,_e78);let ajd=max((ahy.x+ahy.y)-_e79,0f);let _e86=ajg;let _e90=u.ao.z;ajg=mix(_e86,((_e90*ajd)*air)/max(aip,.3f),.5f);}
continuing{let _e98=ajh;ajh=_e98+1u;}
}
let _e101=ajg;let aje=aix*_e101;return(ahq-(aje.x*ahr))-(aje.y*ahs);}
fn b_ajw(ajj:vec2f,ajk:vec2f,ajl:vec2f,ajm:i32,ajn:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ajt=f32(_e7.x);let aju=log2(ajt)+(.25f*log2(max(dot(ajk,ajk)*dot(ajl,ajl),.000000000000000000000001f)));let _e21=b_tg(0f);let _e22=b_tn(_e21,ajn,ajt);let ajv=max(_e22,aju);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ajj,ajv);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_aks(ajx:vec2f,ajy:vec2f)->vec4f{var akr:vec4f;let akb=vec2f(830f,510f);let _e7=b_jd(ajx*akb,ajy*akb);let akd=_e7.x-.5f;let ake=vec2f(1460f,215f);let akf=ajy*ake;let _e21=b_jd((ajx*ake)+(vec2f(.58f,.09f)*akd),akf);let _e25=b_eo(max(akf.x,akf.y));let aki=_e25*(_e21.x-.5f);let _e37=b_eo(max(ajy.x*akb.x,ajy.y*akb.y));let akk=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);akr=vec4f((.78f*aki)+((.72f*akd)*_e37),akk,0f);let akl=vec2f(1930f,2990f);let akm=ajy*akl;let _e67=b_eo(max(akm.x,akm.y));if(_e67>0f){let ako=vec2f(.72f*akd,.85f*aki);let _e81=b_jd(((ajx*akl)+ako)+vec2f(37.1f,16.3f),akm);let akq=smoothstep(.68f,.95f,_e81.x);let _e86=akr;akr=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*akq));}
let _e102=akr;return _e102;}
fn b_alp(akt:vec2f,aku:f32,akv:f32,akw:vec2f,akx:f32)->vec4f{var alo:vec4f=vec4(0f);let ald=akt*akv;let _e17=b_eu(vec2f(dot(ald,vec2f(319f,248f)),aku*81f),akw*vec2f(405f,81f));let ale=_e17-.5f;if(akx<1f){let _e27=b_aks(vec2f(ald.x,aku),akw);alo=_e27*vec4f(1f,-(akt.y),1f,1f);}
if(akx>0f){let _e43=b_aks(vec2f(ald.y,aku)+vec2f(.031f,.113f),akw);let _e44=alo;alo=mix(_e44,_e43*vec4f(1f,akt.x,1f,1f),akx);}
let alg=aku*37f;let _e57=b_ea(vec2f(floor(alg),17f));let ali=dot(akt,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let alj=(fract(alg)-(.23f+(.54f*_e57)))+(.032f*ali);let _e78=alo.x;let alk=(alj*38f)+(.46f*_e78);let _e88=b_eo(akw.y*1600f);let _e91=alo.x;let all_=(smoothstep(-.32f,.84f,ali)*_e88)*smoothstep(-.5f,.1f,ale+_e91);let alm=1f-smoothstep(0f,1f,abs(alk));let aln=1f-smoothstep(0f,1f,abs(alk-.85f));let _e111=alo;return _e111+vec4f((.56f*ale)+(all_*((.39f*aln)-(.57f*alm))),0f,(all_*.18f)*(alm-aln),0f);}
fn b_aow(alq:vec3f,alr:Bdc,als:f32,alt:Bcg,alu:vec3f,alv:f32,alw:f32,alx:i32,aly:vec2f,alz:vec3f,ama:f32,amb:f32,amc:f32)->Bcl{var aon:vec4f=vec4(0f);var aoo:vec4f=vec4(0f);var aop:vec4f=vec4(0f);var aoq:vec2f;var aor:vec2f=vec2(0f);var aos:vec3f;var aot:vec3f=vec3(0f);var aou:vec3f=vec3(0f);var aov:vec2f;let amq=normalize(alq.yz);let amr=alr.da;let _e16=b_ex(amq);let amt=vec2f(-(amq.y),amq.x);let amu=vec2f(dot(alt.cb,amt),dot(alt.cc,amt));let amv=vec2f(alt.bz.x,alt.ca.x);let amw=((alt.bx*amv.y)-(alt.by*amv.x))*sign((amu.x*amv.y)-(amu.y*amv.x));let amx=alt.ce;let amy=alt.cf;let amz=(alt.bx*amv.x)+(alt.by*amv.y);let ana=max(length(alt.bx),length(alt.by));let anb=smoothstep(.0005f,.002f,ana);let anc=1f-(.82f*anb);let and=max(length(alt.cb),length(alt.cc));let ane=1f-smoothstep(.24f,.85f,and);let _e79=textureDimensions(bark_atlas_b);let anf=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(ane<=0f){let ang=textureLoad(bark_atlas_b,vec2(0i),anf);return Bcl(alu,0f,1f,vec4f(ang.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,amr.xy,amx.xy,amy.xy);aon=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,amr.xy,amx.xy,amy.xy);aop=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,amr.zw,amx.zw,amy.zw);aoo=_e133;let _e134=aop;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,amr.zw,amx.zw,amy.zw);aop=mix(_e134,_e140,_e16);}
if(ane<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),anf);let _e148=aop;aop=mix(_e147,_e148,ane);}
let _e151=aon;let _e152=aoo;let ani=mix(_e151,_e152,_e16);let _e154=b_xy(als);let ank=mix((.45f*ane)*(1f-anb),1f,_e154);let _e163=b_fd(als,alv);let anl=(ane*_e154)*_e163;let anm=ani.z-.5019608f;let _e170=aon.x;let _e175=aoo.x;let ann=vec2f(mix(-(amq.y)*(_e170-.5019608f),amq.x*(_e175-.5019608f),_e16),ani.y-.5019608f)*2.007874f;let ano=amw-(alu*dot(alu,amw));let anp=ano*inverseSqrt(max(dot(ano,ano),.000000000000000000000001f));let anq=cross(alu,anp);let anr=anq*sign(dot(anq,amz));let ans=sqrt(max(.02f,1f-dot(ann,ann)));let ant=(ane*ank)*(.32f+(.24f*smoothstep(.01f,.05f,als)));let anu=smoothstep(0f,.002f,alv);let _e216=u.bg;let anv=abs(dot(alu,normalize(_e216.xyz-alz)));let anw=mix(.18f,1f,smoothstep(.1f,.58f,anv));let anx=mix(.32f,1f,smoothstep(.1f,.54f,anv));let any_=max(anl,ant)*mix(.32f,alw,anu);aoq=ann*(any_*anw);if(amb>0f){let _e244=b_ts(amc,alv);let anz=(amb*ane)*max(_e244-any_,0f);if(_e16<1f){let _e257=b_ajw(amr.xy,amx.xy,amy.xy,alx,alv);aor=_e257*vec2f(-(amq.y),1f);}
if(_e16>0f){let _e265=aor;let _e269=b_ajw(amr.zw,amx.zw,amy.zw,alx,alv);aor=mix(_e265,_e269*vec2f(amq.x,1f),_e16);}
let _e275=aoq;let _e276=aor;aoq=_e275+(_e276*anz);}
let _e281=aoq.x;let _e285=aoq.y;aos=normalize(((alu*ans)+(anp*_e281))+(anr*_e285));let _e290=b_gv(alv);let aob=abs(amx)+abs(amy);let aoc=max(1.15f*aly.x,.00001f);let _e308=b_eo(ana/aoc);let aod=(((aly.y*ane)*ank)*smoothstep(0f,.001f,aly.x))*_e308;if(aod>0f){if(_e16<1f){let _e319=b_ka(amr.xy,aoc,aob.xy,_e290);aot=_e319*vec3f(1f,-(amq.y),1f);}
if(_e16>0f){let _e330=b_ka(amr.zw,aoc,aob.zw,_e290);let aoe=_e330*vec3f(1f,amq.x,1f);let _e336=aot;aot=mix(_e336,aoe,_e16);}
let _e338=aot;aot=_e338*aod;let _e341=aop.z;let _e343=aot.x;aop.z=_e341+(.28f*_e343);let _e347=aos;let _e349=aot.y;let _e352=aot.z;aos=normalize(_e347-(.3f*((anp*_e349)+(anr*_e352))));}
let _e361=u.bg;let aof=length(_e361.xyz-alz);let aog=((((1f-smoothstep(1.4f,2.35f,aof))*(1f-smoothstep(.0007f,.0016f,ana)))*smoothstep(.18f,.55f,anv))*ane)*ank;if(aog>0f){if(_e16<1f){let _e391=b_lg(amr.xy,aob.xy,ana,anu,ama,_e290);aou=_e391*vec3f(1f,-(amq.y),1f);}
if(_e16>0f){let _e402=b_lg(amr.zw,aob.zw,ana,anu,ama,_e290);let aoh=_e402*vec3f(1f,amq.x,1f);let _e408=aou;aou=mix(_e408,aoh,_e16);}
let aoi=smoothstep(.004f,.02f,alv);let aoj=((aog*mix(.24f,.56f,anl))*mix(.32f,1f,aoi))*(1f-(.44f*ama));let _e427=aop.z;let _e431=aou.x;aop.z=_e427+((.42f*aoj)*_e431);let _e435=aop.w;let _e441=aou.x;aop.w=_e435+((mix(.26f,.64f,aoi)*aoj)*_e441);let _e444=aos;let _e448=aou.y;let _e451=aou.z;aos=normalize(_e444-((.86f*aoj)*((anp*_e448)+(anr*_e451))));}
let _e459=aop;aov=(2f*ank)*(_e459.zw-vec2(.5019608f));let _e470=b_eo(ana*880f);let aok=((1f-_e154)*ane)*_e470;if(aok>0f){let aol=vec2f(als*(length(alt.cb)+length(alt.cc)),abs(amv.x)+abs(amv.y));let _e487=b_alp(amq,alq.x,als,aol,_e16);let _e488=aos;aos=normalize(_e488-((aok*anw)*((anp*_e487.y)+(anr*_e487.z))));let _e499=aov.x;aov.x=_e499+(aok*(_e487.x+_e487.w));}
let _e505=aos;let _e513=aop;let _e516=aov.x;let _e518=aov.y;return Bcl(_e505,((anm*any_)*anu)*anx,mix(1f,ani.w,any_*anx),vec4f(_e513.xy,_e516,_e518*anc));}
fn b_apz(aox:vec3f,aoy:f32,aoz:Bcl,apa:Bcg,apb:vec2f,apc:vec3f,apd:f32,ape:f32,apf:vec4f,apg:f32)->Bcy{var apx:vec2f=vec2(0f);var apy:bool;let apr=normalize(aox.yz);if(apf.z>0f){apy=apf.y>0f;}else{apy=false;}
let _e24=apy;if _e24{let _e28=b_afw(apr,aox.x,aoy,apb,apf,b_dw);apx=apf.z*_e28;}
let aps=1f-smoothstep(.24f,.85f,max(length(apa.cb),length(apa.cc)));let apt=mix(1f,.89f,ape*aps)-(.12f*aoz.ck.z);let apu=vec3f(1.16f,1f,.76f)*aoz.ck.z;let _e65=apx.x;let apv=(apc*max(vec3(.16f),vec3(1f)+apu))*(1f+(apf.w*_e65));let _e74=apx.y;let apw=(-.03f*apf.y)*_e74;let _e87=b_ex(apr);return Bcy(aoz,apv,clamp(apd*apt,.04f,1f),0f,aoz.cj*(1f-(.12f*apg)),apw,1f,0f,apa.cd,_e87,abs(apa.ce)+abs(apa.cf),0f);}
fn b_aqj(aqa:f32,aqb:f32,aqc:f32)->f32{let aqg=max(aqc,0f);let aqh=((.5208f*exp(-1.744f*aqg))+((aqa*.2839f)*exp(-2.376f*aqg)))+((aqb*.3891f)*exp(-1.619f*aqg));let aqi=((.754f*exp(-1.64f*aqg))+((aqa*.5795f)*exp(-2.4f*aqg)))+((aqb*.3038f)*exp(-1.44f*aqg));let _e46=u.bd.x;return mix(aqh,aqi,_e46);}
fn b_aqo(aqk:f32,aql:f32)->f32{return select(aqk,aqk+(.5f*aql),b_du);}
fn b_aqt(aqp:f32,aqq:f32)->f32{return aqp*aqq;}
fn b_aqw(aqu:f32)->f32{let _e8=b_ea(vec2f(aqu*53f,(aqu*131f)+11f));return _e8;}
fn b_ari(aqx:f32,aqy:f32,aqz:f32,ara:f32)->f32{let arf=aqy-aqx;let arg=sqrt(max((ara*ara)-((.6f*arf)*arf),0f))/arf;if(arg<.001f){return smoothstep(aqx,aqy,aqz);}
let arh=(aqz-aqx)/arf;let _e22=b_adk(arh+(.5f*arg));let _e26=b_adk(arh-(.5f*arg));return(_e22-_e26)/arg;}
fn b_asa(arj:f32,ark:f32,arl:f32,arm:f32,arn:vec3f,aro:f32,arp:f32)->f32{let _e8=b_ari(arl,arl+arm,arj,ark);let ary=clamp((arj-arl)/(arl+(2f*arm)),0f,1f);let _e21=b_ari(arl+arm,arl+(2.2f*arm),arj,ark);let arz=_e8*(1f-_e21);return(((_e8*aro)+((arn.x*ary)*_e8))+((arn.y*arz)*aro))+(((arn.z*1f)*arz)*smoothstep(0f,.25f,arp));}
fn b_atw(asb:vec2f,asc:f32,asd:f32,ase:f32,asf:vec2f,asg:vec2f,ash:vec4f,asi:vec3f)->Bdi{var atu:f32;var atv:f32;let asr=asi.x;let ass=ash.z;let ast=ash.w;let asu=select(0f,asi.z,b_du);let _e15=b_aqo(ast,asu);let _e17=b_aqj(ass,_e15,asi.y);let _e19=b_aqt(ash.x,ase);let asx=Bdi(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return asx;}
let asy=_e19*(1f+max(ash.y,0f));let asz=1f+(3f*asu);let ata=_e19*asz;let atb=max(asf.x,asf.y)/_e19;let atc=1f+max(ash.y,0f);let atd=vec3f((asb*asd)/vec2(ata),asc/asy);let _e71=b_eu(vec2f(dot(atd.xy,vec2f(.9f,-.7f)),atd.z*1.3f),vec2f((asf.x*1.14f)/ata,(asf.y*1.3f)/asy));let _e90=b_eu(vec2f(dot(atd.xy,vec2f(-.6f,1.1f)),atd.z*1.1f),vec2f((asf.x*1.3f)/ata,(asf.y*1.1f)/asy));let ate=vec2f(_e71,_e90);let atf=(atd+vec3f(.9f*(asg-vec2(.5f)),.45f*((asg.x+asg.y)-1f)))+(.55f*vec3f(ate.x-.5f,ate.y-.5f,.5f*(ate.x-ate.y)));let atg=vec3f(asz,asz,atc);let _e123=b_wu(atf,atg,false);let _e125=b_aqw(_e123.ah);let atj=(2f*_e125)-1f;let atk=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let atl=1f+(asr*((.4f*atj)+(.75f*atk)));let atm=.2f*max(asi.y,0f);let atn=vec3f(ass,ast,asu);atu=_e123.ag;let _e158=atu;let _e163=b_asa(_e158,atb,atm+.012f,.14f,atn,atl,_e123.ai);atv=_e163;let _e168=u.bd.x;if(_e168>0f){let ato=vec2f(asf.x/ata,asf.y/_e19)*8f;let _e188=b_eu(vec2f(dot(atd.xy,vec2f(.8f,-.6f)),atd.z*atc)*8f,ato);let _e203=b_eu((vec2f(dot(atd.xy,vec2f(-.6f,.8f)),atd.z*atc)*8f)+vec2f(17.3f,29.1f),ato);let _e204=atu;let atr=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_asa(atr,atb,atm+.006f,.06f,atn,atl,_e123.ai);let _e216=atv;let _e220=u.bd.x;atv=mix(_e216,_e215,_e220);let _e222=atu;let _e226=u.bd.x;atu=mix(_e222,atr,_e226);}
let _e228=atu;let att=clamp(_e228/max(atb,.00001f),0f,1f);let _e235=atv;let _e245=atu;return Bdi(_e235,mix(.5f,_e125,att),_e125,select(vec3(.5f),atf+(_e123.aj/atg),b_du),clamp(.5f+(_e245/max(atb,.15f)),.5f,1f));}
fn b_auc(atx:vec3f)->f32{let atz=floor(atx);let _e9=b_ea(atz.xy+(vec2f(37f,17f)*atz.z));let _e21=b_ea((atz.xy+(vec2f(11f,29f)*atz.z))+vec2f(53.1f,91.7f));let _e28=b_aqw(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_avf(aud:vec2f,aue:f32,auf:f32,aug:f32,auh:vec2f,aui:vec4f,auj:vec3f)->vec3f{var avc:bool;var avd:bool;var ave:bool;if!(aui.x<=0f){avc=aug<=0f;}else{avc=true;}
let _e16=avc;if!(_e16){avd=auf<=aug;}else{avd=true;}
let _e22=avd;if _e22{return vec3f(.5f,0f,0f);}
let aur=.3f+(.7f*smoothstep(2.5f,20f,auf/aug));let _e41=b_eo(max(auh.x,auh.y)/(aui.x*aur));let aut=smoothstep(1f,2.5f,auf/aug)*smoothstep(0f,.002f,min(aui.x,aug));let auu=auj.z*aut;if(_e41<=0f){let _e56=b_adb(auu);return vec3f(.5f,_e56,0f);}
let auv=(aud*auf)/vec2(aug);let _e65=b_atw(auv,aue,aug,aur,auh,vec2(.5f),aui,auj);let _e69=b_aqo(aui.w,auj.z);let _e71=b_aqj(aui.z,_e69,auj.y);let auy=mix(.5f,_e65.de,aut*_e41);let auz=(_e65.dd-_e71)*_e41;if false{ave=auj.z<=0f;}else{ave=true;}
let _e86=ave;if _e86{return vec3f(auy,0f,auz);}
let _e90=b_auc(_e65.dg);let _e91=b_adg(auu,_e90);let _e93=b_adg(auu,_e65.df);let avb=mix(_e91,_e93,_e65.dh);let _e96=b_adb(auu);return vec3f(auy,mix(_e96,avb,_e41),auz);}
fn b_avm(avg:vec3f,avh:vec3f)->vec3f{let _e4=u.ba;let avk=mix(avg,_e4.xyz,avh.z);let _e11=u.az.w;let avl=avk*(1f+(_e11*avh.y));let _e19=u.ay;return mix(avl,_e19.xyz,avh.x);}
fn b_awr(avn:f32,avo:f32,avp:vec3f,avq:f32,avr:f32,avs:f32,avt:f32,avu:f32,avv:f32,avw:f32,avx:vec2f,avy:f32,avz:vec2f,awa:f32)->Baf{var awq:Baf;let _e16=u.bh;let awp=dot(avp,_e16.xyz);let _e20=b_qf(avn,avo,avp.y,awp,avq,avr,avs,avt,avu,avv,avw,avx,avy,avz);awq=_e20;let _e24=awq.ac;let _e25=b_qk(_e24,awa);awq.ac=_e25;let _e26=awq;return _e26;}
fn b_axg(aws:Bcl,awt:f32,awu:f32,awv:f32,aww:f32,awx:f32,awy:f32)->f32{let _e12=b_sk(aws.ci,aws.ck.x,aws.ck.z,awt,awu,awv,aww,awx,awy);return _e12;}
fn b_axo(axh:Bcy,axi:Bcy,axj:f32)->Bcy{let axn=Bcl(normalize(mix(axh.cm.ch,axi.cm.ch,axj)),mix(axh.cm.ci,axi.cm.ci,axj),mix(axh.cm.cj,axi.cm.cj,axj),mix(axh.cm.ck,axi.cm.ck,axj));return Bcy(axn,mix(axh.cn,axi.cn,axj),mix(axh.co,axi.co,axj),mix(axh.cp,axi.cp,axj),mix(axh.cq,axi.cq,axj),mix(axh.cr,axi.cr,axj),mix(axh.cs,axi.cs,axj),mix(axh.ct,axi.ct,axj),mix(axh.cu,axi.cu,axj),mix(axh.cv,axi.cv,axj),mix(axh.cw,axi.cw,axj),mix(axh.cx,axi.cx,axj));}
fn b_bax(axp:Bbw,axq:Bcg,axr:vec2f,axs:f32)->Bcy{var bag:f32=1f;var bah:bool;var bai:Bdc;var baj:vec3f;var bak:bool;var bal:bool;var bam:bool;var ban:Bcl;var bao:Bcy;var bap:vec2f=vec2(0f);var baq:bool;var bar:bool;var bas:vec3f;var bat:f32;var bau:f32;var bav:f32;var baw:f32;let axx=normalize(axp.br);let axy=axp.bu.x;let axz=normalize(axp.bt.yz);let aya=axz*axy;let ayb=axq.bx;let ayc=axq.by;let ayd=axq.bz;let aye=axq.ca;let _e19=u.ap.x;let ayf=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bah=_e35>0f;}else{bah=false;}
let _e39=bah;if _e39{let _e51=b_eu(vec2f(dot(aya,vec2f(.8f,.6f)),axp.bt.x)/vec2(ayf),axr/vec2(ayf));let _e52=bag;let _e56=u.ap.y;bag=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_xr(axy,max(axp.bu.y,0f));let _e68=b_xv(_e67);let _e71=u.am;let _e75=u.av;let ayj=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gi(axy,_e81);let _e85=u.au;let ayl=mix(ayj,_e85.xyz,_e82);let _e88=b_xy(axy);let _e92=u.an.x;let _e93=b_gr(_e92,_e68);let _e97=u.an.x;let ayo=smoothstep(1f,2.5f,axy/max(_e97,.0001f));let _e104=b_yd(axy,_e68);let _e105=b_yl(axy,_e68,_e104);let ayq=_e88*_e105;let ayr=max(axp.bs.y,0f);let ays=axs*smoothstep(1.8f,3.5f,ayr/max(axy,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let ayt=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let ayu=saturate(ayt+_e141);let _e146=b_wz();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_acw(axp.bt,axy,axp.bs,axx,axr,ayq,_e68*_e146,axp.bv.z,_e153,i32(_e157),_e162,axq);bai=_e163;let _e166=bai.cz;baj=mix(_e166,axp.bt,ayu*.9f);let _e174=u.bg;let ayv=distance(_e174.xyz,axp.bs);if b_du{bak=_e88>0f;}else{bak=false;}
let _e184=bak;if _e184{bal=ayt>0f;}else{bal=false;}
let _e190=bal;if _e190{let _e196=u.ao.z;bam=_e196>0f;}else{bam=false;}
let _e200=bam;if _e200{let _e203=u.bg;let ayw=dot(axx,normalize(_e203.xyz-axp.bs));let ayx=max(axr.x,axr.y);let _e215=u.az.y;let _e222=u.ao.z;let ayy=((.03f*_e215)*ayt)*_e222;let _e232=b_eo(ayx/max(ayy,.00000001f));let ayz=(((1f-smoothstep(3f,8f,ayv))*_e232)*smoothstep(.24f,.65f,ayw))*ayo;if(ayz>0f){let _e241=baj;let aza=normalize(_e241.yz);let _e245=baj.x;let _e246=b_agr(aza,_e245,axy,axr);if(_e246>0f){let _e250=baj.x;let _e252=b_ahp(aza,_e250,axy,_e68,axr,0f);let _e253=baj;let _e258=b_aji(_e253,ayd,aye,axx,ayb,ayc,axp.bs,_e252-_e246,vec2f(_e252,0f),axy,_e68,axr);let _e259=baj;baj=mix(_e259,_e258,ayz);}
}
}
let _e262=bai;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e282=b_aow(axp.bt,_e262,axy,axq,axx,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,axp.bs,mix(1f,ayu,_e88),_e104,ayq);ban=_e282;if(_e88<1f){let _e288=ban;let _e289=bag;let _e294=u.am.w;let _e297=u.az;let _e298=b_apz(axp.bt,axy,_e288,axq,axr,ayl*_e289,_e294,_e82,_e297,axs);bao=_e298;if(_e88<=0f){let _e301=bao;return _e301;}
}
let _e302=baj;let aze=normalize(_e302.yz);let _e308=u.az.y;let azf=((.05f*_e308)*ayt)*smoothstep(.55f,1.2f,ayv);let azg=max(axr,vec2(azf));let _e319=baj.x;let _e323=u.an.x;let _e326=u.bc;let _e329=u.ao;let _e334=u.ba.w;let _e336=b_avf(aze,_e319,axy,_e323,azg,_e326,vec3f(_e329.xw,_e334));if b_du{let _e346=u.az.z;baq=_e346>0f;}else{baq=false;}
let _e350=baq;if _e350{let _e356=u.az.y;bar=_e356>0f;}else{bar=false;}
let _e360=bar;if _e360{let _e364=u.az.z;let _e366=baj.x;let _e369=u.az;let _e371=b_afw(aze,_e366,axy,azg,_e369,b_dw);bap=_e364*_e371;}
let _e375=ban.ck.y;let _e379=u.ay.w;let azi=_e375*_e379;let _e382=bap.x;let _e385=b_avm(ayl,vec3f(azi,_e382,_e336.y));bas=_e385;let _e388=ban.ci;let azj=max(_e388,0f);let _e392=ban.ci;let azk=max(-(_e392),0f);let _e396=bas;let azl=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bas;let _e407=u.as_;let azm=(vec3(azl)-_e403)+_e407.xyz;let _e412=u.bh;let azn=smoothstep(-.45f,.65f,-(dot(axx,_e412.xyz)));let _e421=u.bh;let azo=saturate(.5f-(.5f*dot(axx,_e421.xyz)));let azp=azo*mix(.55f,1f,1f-smoothstep(0f,2.5f,ayr));let _e438=bas;let _e441=u.aq;let _e446=u.aq.w;let _e452=u.ar;let _e457=u.ar.w;let _e462=u.as_.w;let _e469=u.at;let _e474=u.at.w;let azq=((_e438+((_e441.xyz*_e446)*azk))+(((_e452.xyz*_e457)+(azm*_e462))*azj))+((_e469.xyz*_e474)*azp);let _e481=u.ao.x;bat=_e481*((2f*_e336.x)-1f);let _e490=ban.ci;let azr=smoothstep(-.18f,.14f,_e490);let azs=smoothstep(.015f,.003f,max(axr.x,axr.y));bau=_e336.z;let _e504=bau;let _e509=bat;let azt=vec3(1f+((.1f*ayo)*_e504))+(((_e509*mix(.28f,.62f,azr))*mix(1f,.45f,azs))*vec3f(.32f,.27f,.19f));let azu=1f-smoothstep(0f,.22f+axy,ayr);let _e530=bag;let _e532=ban.cj;let _e536=u.am.w;let _e544=u.bf.x;let _e545=b_awr(ayr,axy,axx,_e530,azk,_e532,ays,_e536,azi,axp.bv.x,aya,axp.bt.x,axr,_e544);let azw=_e545.ad;let _e549=ban.ck.z;let _e555=u.ap.y;let _e561=u.ap.x;let _e568=ban.ck.w;let azx=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=bag;let azy=saturate((((azq*azt)*_e572)*azx)*_e545.aa)*(1f-(.28f*azw));let azz=mix(azy,_e545.ab,_e545.ac);if(_e545.ac>.001f){let baa=normalize(axx+vec3f(0f,.48f,0f));let _e597=ban.ch;ban.ch=normalize(mix(_e597,baa,.52f*_e545.ac));}
let bab=max(azu,ays);let _e605=ban.cj;let _e609=u.ap.z;bav=_e605*(1f-(_e609*bab));let _e618=u.bc.x;let _e624=u.ba.w;let _e626=bau;let bac=((.018f*_e618)*_e624)*_e626;let _e631=u.az.y;let _e635=bap.y;let bad=ayo*(((-.03f*_e631)*_e635)+bac);let _e639=ban;let _e643=u.am.w;let _e647=u.an.z;let _e648=b_axg(_e639,_e643,_e647,_e68,_e67,azi,azw);baw=_e648;let _e650=baw;baw=mix(_e650,.95f,.85f*_e545.ac);let _e659=u.an.x;let _e660=b_fd(axy,_e659);let _e664=u.an.x;let bae=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,ayu));let _e675=ban;let _e676=baw;let _e677=bav;let _e679=bai.db;let _e681=bai.da;let _e682=b_ex(axz);let baf=Bcy(_e675,azz,_e676,azi,_e677,bad,_e679,bae,_e681,_e682,abs(axq.ce)+abs(axq.cf),_e545.ac);if(_e88<1f){let _e692=bao;let _e693=b_axo(_e692,baf,_e88);return _e693;}
return baf;}
fn b_bbf(bay:f32,baz:vec3f,bba:vec3f)->vec2f{let bbe=.22f*max(length(baz),length(bba));let _e8=dpdx(bay);let _e9=dpdy(bay);return clamp(vec2f(_e8,_e9),vec2(-(bbe)),vec2(bbe));}
fn b_bby(bbg:vec3f,bbh:vec3f,bbi:vec3f,bbj:vec3f,bbk:f32,bbl:f32)->vec3f{let bbs=cross(bbj,bbg);let bbt=cross(bbg,bbi);let bbu=dot(bbi,bbs);let _e11=u.bg;let bbv=abs(dot(bbg,normalize(_e11.xyz-bbh)));let bbw=(bbk*bbs)+(bbl*bbt);let bbx=normalize(bbg-((bbw*sign(bbu))/vec3(max(abs(bbu),.0000000001f))));return normalize(mix(bbg,bbx,smoothstep(0f,.6f,bbv)));}
fn b_bfk(bbz:vec3f,bca:vec3f,bcb:vec3f,bcc:Bcl,bcd:f32,bce:f32,bcf:f32,bcg:f32,bch:f32,bci:vec4f,bcj:f32,bck:vec4f,bcl:vec4f,bcm:f32,bcn:f32,bco:f32,bcp:vec2f,bcq:f32)->Bdp{var bfb:vec3f;var bfc:vec3f;var bfd:f32;var bfe:f32=1f;var bff:f32;var bfg:f32=0f;var bfh:f32;var bfi:vec3f;var bfj:bool;let _e20=u.bh;let bdj=_e20.xyz;let _e24=u.bg;let bdk=_e24.xyz-bca;let bdl=length(bdk);let bdm=normalize(bdk);let bdn=1f-smoothstep(24f,36f,bdl);bfb=bbz;bfc=bcb;bfd=bcd;bff=bce;bfh=bcg;if(bdn>0f){bfg=saturate(-2.4f*bcc.ci)*bdn;let bdo=dot(bcb,vec3f(.3f,.6f,.1f));let _e55=bfc;let _e60=bfd;let _e61=b_rp(_e55,bcc.ci,bcc.cj,bcc.ck.w,bch,bdn,_e60,bcl,bcm);bfc=_e61.xyz;bfd=_e61.w;let _e70=bfb;let bdq=(((((bch*(1f-smoothstep(5.5f,8.5f,bdl)))*smoothstep(.24f,.56f,abs(dot(_e70,bdm))))*smoothstep(.008f,.095f,bcc.ci))*smoothstep(.55f,.88f,bcc.cj))*(1f-(.85f*bcn)))*bdn;if(bdq>.005f){let _e95=b_gv(bco);let _e98=b_oa(bci,bcj,bck,bcc.ck.w,_e95,bcp,bcq);let bdt=_e98.x*bdq;if(bdt>.001f){let bdu=vec3f(.26f,.29f,.23f)*clamp((bdo*2f)+.42f,.48f,1.25f);let _e115=bfc;bfc=mix(_e115,bdu,.6f*bdt);let _e119=bfh;bfh=max(_e119,bdt);let _e130=bfb.y;let bdv=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=bfb;let bdw=normalize(cross(bdv,_e135));let _e138=bfb;let bdx=cross(_e138,bdw);let bdy=(.22f*bdq)*(1f-smoothstep(2f,5f,bdl));let _e148=bfb;bfb=normalize(_e148-(bdy*((bdw*_e98.y)+(bdx*_e98.z))));}
}
let bdz=clamp(bcl.w*smoothstep(.01f,.25f,-(bcc.ci)),0f,1f);let _e167=bfg;let bea=(_e167*smoothstep(.58f,.84f,bcd))*(1f-(.75f*bdz));let _e177=bfg;let beb=_e177*(1f-smoothstep(.58f,.8f,bcd));let _e184=bfd;let _e185=bfh;bfd=saturate(_e184+(bdn*(((.14f*_e185)-(.1f*bcc.ck.z))-(.08f*bcc.ck.w))));let _e201=bfd;let _e202=bfh;bfd=mix(_e201,.96f,saturate(.8f*_e202));let _e208=bfd;bfd=mix(_e208,.95f,saturate(.85f*bcn));let _e214=bfd;bfd=mix(_e214,.94f,bea);let _e217=bfd;bfd=mix(_e217,.55f,.65f*beb);let _e222=bff;bff=max(_e222,.03f*beb);let _e226=bff;let _e231=bfh;bff=_e226*(((1f-(.86f*bea))*(1f-(.82f*_e231)))*(1f-(.88f*bcn)));let _e243=bfb;let _e244=bfd;let _e245=b_lv(_e243,bdm,bdj,_e244);bfe=mix(1f,_e245,bdn);}
let _e248=bfc;let _e249=bfe;bfi=_e248*_e249;let _e252=bfb;let bec=dot(_e252,bdj);let _e254=bfb;let bed=dot(_e254,bdm);let bee=1f-saturate(bed);let _e259=bfd;let _e265=bfg;let bef=((smoothstep(.62f,.94f,_e259)*bcc.cj)*(1f-(.85f*_e265)))*bdn;let beg=(bcn*.92f)*bdn;let beh=max(bef,beg);let _e276=bfc;let bei=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bej=vec3f(.18f,.24f,.06f);let bek=mix(bei,bej,saturate(bcn*1.15f));let bel=mix(.11f,.24f,bcn);let bem=bek*((pow(bee,mix(4.2f,3f,bcn))*beh)*bel);if(min(bec,bed)>0f){bfj=bcf>0f;}else{bfj=false;}
let _e314=bfj;if _e314{let ben=normalize(bdj+bdm);let _e317=bfb;let beo=saturate(dot(_e317,ben));let _e320=bff;if(_e320>0f){let bep=1f-saturate(dot(ben,bdm));let beq=((((bep*bep)*bep)*bep)*bep)*smoothstep(0f,.02f,bce);let _e335=bff;let ber=mix(_e335,1f,beq)*(1f-((bdn*saturate(-3f*bcc.ci))*.7f));let _e348=bfd;let _e349=bfd;let bes=max(.08f,_e348*_e349);let bet=1f-((beo*beo)*(1f-(bes*bes)));let beu=bes*bes;let bev=vec2f(bec,bed)*sqrt(vec2(beu)+((1f-beu)*vec2f(bed*bed,bec*bec)));let bew=.5f/max(bev.x+bev.y,.000001f);let bex=((bes*bes)*bew)/(bet*bet);let _e383=bfi;bfi=mix(_e383,vec3(bex),ber);}
if(beh>.001f){let _e391=b_mc(mix(.55f,.72f,bcn),beo);let bez=.25f/max((bec+bed)-(bec*bed),.12f);let bfa=(((pow(bee,mix(3f,2.4f,bcn))*_e391)*bez)*beh)*mix(.14f,.26f,bcn);let _e410=bfi;bfi=_e410+(bek*bfa);}
}
let _e413=bfc;let _e414=bfi;let _e415=bfd;let _e416=bff;let _e417=bfb;return Bdp(_e413,_e414,_e415,_e416,bem,_e417);}
fn b_bfp(bfl:f32,bfm:f32)->f32{return min(1f,bfl*(2.1f-(1.45f*bfm)));}
fn tree_bark(bfq:vec3f,bfr:vec4f,bfs:vec3f,bft:vec3f,bfu:vec3f,bfv:mat4x4f,bfw:mat4x4f,bfx:mat4x4f,bfy:mat4x4f,bfz:mat4x4f)->mat4x4f{var bgy:vec3f;var bgz:bool;var bha:bool;let bgk=vec4(0f);u=Bbq(bfv[0],bfv[1],bfv[2],bfv[3],bfw[0],bfw[1],bfw[2],bfw[3],bfx[0],bfx[1],bfx[2],bfx[3],bfy[0],bfy[1],bfy[2],bfy[3],bfz[0],bfz[1],bfz[2],bfz[3],vec4f(bft,1f),vec4f(bfu,0f),vec4(0u),bgk,bgk,bgk,bgk,bgk,bgk,bgk);let bgl=bfr.w;let bgm=normalize(bfr.yz);let bgn=bgm*bgl;let bgo=Bbw(bfs,bfq,vec3f(bfr.x,bgm),vec4f(bgl,bfq.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bgn);let _e57=dpdy(bgn);let _e61=fwidth(bfr.x);let bgp=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_wx(_e66);let _e68=b_wz();let bgq=_e67*_e68;let _e74=u.an.x;let _e78=u.an.x;let _e79=b_fd(bgl,_e78);let _e81=b_xm(bfq,bgo.bt,bgl,_e74,_e79*bgq);let _e83=b_bax(bgo,_e81,bgp,0f);let _e85=dpdx(bfq);let _e86=dpdy(bfq);let _e87=b_bbf(_e83.cr,_e85,_e86);bgy=_e83.cm.ch;if b_du{let _e97=u.az.z;if!(_e97>0f){let _e106=u.ba.w;bha=_e106>0f;}else{bha=true;}
let _e110=bha;bgz=_e110;}else{bgz=false;}
let _e112=bgz;if _e112{let _e113=bgy;let _e114=dpdx(bfq);let _e115=dpdy(bfq);let _e118=b_bby(_e113,bfq,_e114,_e115,_e87.x,_e87.y);bgy=_e118;}
let _e119=bgy;let _e126=u.bb.x;let _e135=u.ax;let _e139=u.as_.w;let _e144=u.an.x;let _e146=b_bfk(_e119,bfq,_e83.cn,_e83.cm,_e83.co,_e126,0f,_e83.cp,_e83.ct,_e83.cu,_e83.cv,_e83.cw,_e135,_e139,_e83.cx,_e144,bgn,bfr.x);let bgv=max(-(_e83.cm.ci),0f);let bgw=max(dot(_e146.do_,bfu),0f);let _e159=u.ao.y;let _e160=b_bfp(bgv,bgw);let bgx=1f-(_e159*_e160);return mat4x4f(vec4f(_e146.dj,_e146.dl),vec4f(_e146.do_,_e83.cq),vec4f(_e83.cs*bgx,_e146.dm,0f,0f),bgk);}`;
