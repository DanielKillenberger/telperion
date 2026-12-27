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
fn b_eg(eb:vec2f)->f32{let ed=floor(eb);let ee=fract(eb);let ef=(ee*ee)*(vec2(3f)-(2f*ee));let _e10=b_ea(ed);let _e15=b_ea(ed+vec2f(1f,0f));let _e22=b_ea(ed+vec2f(0f,1f));let _e27=b_ea(ed+vec2f(1f,1f));return mix(mix(_e10,_e15,ef.x),mix(_e22,_e27,ef.x),ef.y);}
fn b_ej(eh:f32)->f32{return 1f-smoothstep(.5f,1f,eh);}
fn b_ep(ek:vec2f,el:vec2f)->f32{let _e7=b_ej(max(el.x,el.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_eg(ek);return .5f+((_e11-.5f)*_e7);}
fn b_es(eq:vec2f)->f32{return smoothstep(.36f,.64f,eq.x*eq.x);}
fn b_ey(et:f32,eu:f32)->f32{let ex=et/max(eu,.0001f);return(smoothstep(0f,.0001f,eu)*smoothstep(1f,2.5f,ex))*(.67f+(.33f*smoothstep(2.5f,20f,ex)));}
fn b_fh(ez:f32,fa:f32,fb:f32)->f32{let ff=smoothstep(.032f,.085f,fa)*smoothstep(.08f,.28f,ez);let fg=min(.003f+((.031f+(.021f*ff))*fb),.055f);let _e19=b_ey(ez,fa);return(_e19*smoothstep(0f,.02f,fa))*fg;}
fn b_fy(fi:f32,fj:f32,fk:f32,fl:f32,fm:f32,fn_:f32)->f32{let fu=clamp((fi-fk)/max(fl,.000001f),0f,1f);let fv=(fu*fu)*(3f-(2f*fu));if(fm>0f){let fw=clamp((max(fj,0f)-fm)/max(fn_,.000001f),0f,1f);let fx=1f-((fw*fw)*(3f-(2f*fw)));return select(fx,fv*fx,fk>0f);}
return select(0f,fv,fk>0f);}
fn b_gd(fz:f32,ga:f32)->f32{return select(0f,1f-smoothstep(ga,max(2f*ga,.000001f),fz),ga>0f);}
fn b_gm(ge:f32,gf:f32)->f32{let gi=clamp(gf,0f,1f);let gj=max(ge,0f);let gk=max(.0066f,.45f*gj);let gl=max(.0066f*(.32f+(.75f*gi)),(.45f*gj)*(.04f+(1.03f*gi)));return gl/gk;}
fn b_gq(gn:f32)->vec2f{let gp=clamp(gn*12f,.36f,1.44f);return vec2f(gp,gp*1.3333334f);}
fn b_hj(gr:vec2f,gs:f32,gt:f32,gu:f32)->vec4f{let _e4=b_gq(gu);let ha=gr*gt;let hb=smoothstep(.08f,.28f,gt);let _e18=b_eg(vec2f(dot(ha,vec2f(.62f,-.48f)),(gs*.58f)+11.3f));let hc=_e18-.5f;let _e30=b_eg(vec2f(dot(ha,vec2f(-.44f,.66f))+7.1f,gs*.52f));let hd=_e30-.5f;let he=vec2f(.24f*hc,.22f*hd)*hb;let _e46=b_eg(vec2f(dot(ha,vec2f(5.1f,3.7f)),gs*2.3f));let hf=_e46-.5f;let hg=((ha/vec2(_e4.x))+vec2(.114f*hf))+vec2(he.x);let hh=((gs/_e4.y)+(.19f*hf))+he.y;let hi=.32f*(.36f/_e4.x);return vec4f(hg.x,hh+(hi*ha.y),hg.y+.37f,(hh-(hi*ha.x))+.57f);}
fn b_if(hk:vec2f,hl:f32,hm:f32,hn:f32,ho:f32)->vec4f{var ie:vec4f;let _e5=b_hj(hk,hl,hm,hn);ie=_e5;let hu=clamp(ho,0f,1f)*smoothstep(.035f,.12f,hm);if(hu>.001f){let hv=hk*hm;let hw=dot(hv,vec2f(3.4f,-2.6f))+(hl*1.9f);let hx=dot(hv,vec2f(2.1f,3.1f))-(hl*1.35f);let hy=smoothstep(.28f,.92f,sin(hx)*sin((hw*.65f)+1.1f));let hz=((.105f*hu)*hy)*cos(hw);let ia=((-.072f*hu)*hy)*sin(hx);let ib=dot(hv,vec2f(-2.8f,3.6f))+(hl*1.15f);let ic=smoothstep(.42f,.96f,cos(ib)*sin((hl*2.4f)-(hw*.4f)));let id=((.068f*hu)*ic)*sin(ib);let _e74=ie;ie=_e74+vec4f(hz+id,ia,-(hz+id),ia);}
let _e80=ie;return _e80;}
fn b_iy(ig:vec2f,ih:vec2f)->vec3f{let ik=floor(ig);let il=fract(ig);let _e4=b_ea(ik);let _e9=b_ea(ik+vec2f(1f,0f));let _e14=b_ea(ik+vec2f(0f,1f));let _e19=b_ea(ik+vec2f(1f,1f));let iq=(il*il)*(vec2(3f)-(2f*il));let ir=(6f*il)*(vec2(1f)-il);let is=mix(vec2f(_e4,_e14),vec2f(_e9,_e19),iq.x);let it=mix(is.x,is.y,iq.y);let iu=ir*vec2f(mix(_e9-_e4,_e19-_e14,iq.y),is.y-is.x);let iv=ih*ih;let iw=vec2(1f)/(vec2(1f)+(.13461539f*iv));let ix=vec2(1f)/(vec2(1f)+(.41666666f*iv));return vec3f(.5f+(((it-.5f)*iw.x)*iw.y),(iu*ix)*iw.yx);}
fn b_jv(iz:vec2f,ja:f32,jb:vec2f,jc:vec2f)->vec3f{var ju:vec3f;let jh=jc/vec2(ja);let ji=jh*vec2f(1.65f,.23f);let jj=jb*ji;let _e16=b_ej(.5f*max(jj.x,jj.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_iy(iz*ji,jj);ju=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let jm=jb*(2.7f*jh);let _e41=b_ej(.5f*max(jm.x,jm.y));if(_e41>0f){let _e47=b_iy(iz*(2.7f*jh),jm);let _e48=ju;ju=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let jp=jh*vec2f(13f,4f);let jq=jb*jp;let _e69=b_ej(max(jq.x,jq.y));if(_e69>0f){let js=(iz*jp)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_iy(js,jq);let _e80=ju;ju=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=ju;return _e93;}
fn b_lb(jw:vec2f,jx:vec2f,jy:f32,jz:f32,ka:f32,kb:vec2f)->vec3f{var la:vec3f=vec3(0f);let ki=jz*(1f-(.92f*ka));let kj=kb/vec2f(.36f,.48f);let kk=mix(vec2f(42f,290f),vec2f(225f,38f),ki)*kj;let kl=jx*kk;let _e29=b_ej(.85f*max(kl.x,kl.y));if(_e29>0f){let _e36=b_iy(jw*kk,kl);let _e42=b_ej(1.6f*max(kl.x,kl.y));let kp=_e36.x-.5f;let kq=mix(kp,(.19f-abs(kp))*1.4f,.55f*_e42);let kr=mix(1f,1.35f*clamp(-(kp)*6f,-1f,1f),.45f*_e42);let _e66=la;la=_e66+(_e29*vec3f(kq,(_e36.y*kr)*mix(.3f,.82f,ki),(_e36.z*kr)*mix(.72f,.26f,ki)));}
let ks=mix(vec2f(175f,620f),vec2f(620f,230f),ki)*kj;let kt=jx*ks;let _e96=b_ej(.95f*max(kt.x,kt.y));let ku=_e96*(1f-smoothstep(.00035f,.0014f,jy));if(ku>0f){let _e110=b_iy((jw*ks)+vec2f(7.3f,13.1f),kt);let _e111=la;la=_e111+(ku*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let kw=mix(vec2f(460f,1420f),vec2f(1480f,520f),ki)*kj;let kx=jx*kw;let _e140=b_ej(.95f*max(kx.x,kx.y));let ky=_e140*(1f-smoothstep(.00018f,.00072f,jy));if(ky>0f){let _e154=b_iy((jw*kw)+vec2f(-19.4f,27.8f),kx);let _e155=la;la=_e155+(ky*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,ki),_e154.z*mix(1.2f,.48f,ki)));}
let _e174=la;return _e174;}
fn b_lq(lc:vec3f,ld:vec3f,le:vec3f,lf:f32)->f32{let lk=saturate(dot(lc,le));let ll=saturate(dot(lc,ld));let lm=max(0f,dot(ld,le)-(lk*ll));let ln=(.36f*lf)*lf;let lo=1f-((.5f*ln)/(ln+.33f));let lp=(.45f*ln)/(ln+.09f);return lo+((lp*lm)/max(.22f,max(lk,ll)));}
fn b_lx(lr:f32,ls:f32)->f32{let lv=1f/max(lr,.18f);let lw=max(1f-(ls*ls),.0001f);return((2f+lv)*pow(lw,.5f*lv))/6.2831855f;}
fn b_nc(ly:vec2f,lz:vec2f,ma:f32,mb:vec2f)->vec3f{let mg=vec2f(11f,14f)*(mb/vec2f(.36f,.48f));let mh=max(lz.x*mg.x,lz.y*mg.y);let _e21=b_ej(mh*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let mk=ly*mg;let ml=floor(mk);let _e34=b_ea(ml+vec2f(89.2f,23.4f));let mm=smoothstep(.68f,.82f,_e34);if(mm<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_ea(ml+vec2f(17.3f,41.9f));let _e54=b_ea(ml+vec2f(53.1f,11.7f));let mp=((mk-ml)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let mq=dot(mp,mp);if(mq>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let mr=sqrt(mq);let ms=atan2(mp.y,mp.x);let mt=_e49*6.2831855f;let mu=((1f+(.18f*cos((5f*ms)+mt)))+(.12f*sin((9f*ms)-mt)))+(.1f*clamp(ma,-.5f,.5f));let mv=(.16f+(.13f*_e54))*mu;let mw=max(mh*.95f,mv*.22f);let mx=1f-smoothstep(mv-mw,mv+(.4f*mw),mr);let my=smoothstep(mv*.55f,mv*.88f,mr)*mx;let mz=mx*((.72f+(.35f*my))+(.22f*clamp(ma,-.4f,.4f)));let na=mp/vec2(max(mr,.02f));let nb=((my*(1f-smoothstep(mv*.84f,mv+(.35f*mw),mr)))*mm)*_e21;return vec3f(mix(.038f,saturate(mz)*mm,_e21),na.x*nb,na.y*nb);}
fn b_nv(nd:vec4f,ne:f32,nf:vec4f,ng:f32,nh:vec2f,ni:vec2f,nj:f32)->vec3f{var nu:vec3f=vec3(0f);let _e16=b_eg(vec2f(dot(ni,vec2f(.72f,-.54f)),(nj*.65f)+4.3f));let _e26=b_eg(vec2f(dot(ni,vec2f(-.48f,.86f))+13.7f,nj*1.35f));let nt=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(nt<=.005f){return vec3(0f);}
if(ne<1f){let _e46=b_nc(nd.xy,nf.xy,ng,nh);nu=_e46;}
if(ne>0f){let _e49=nu;let _e52=b_nc(nd.zw,nf.zw,ng,nh);nu=mix(_e49,_e52,ne);}
let _e54=nu;return _e54*nt;}
fn b_qa(nw:f32,nx:f32,ny:f32,nz:f32,oa:f32,ob:f32,oc:f32,od:f32,oe:f32,of_:f32,og:f32,oh:vec2f,oi:f32,oj:vec2f)->Baf{var px:bool;var py:bool;var pz:bool;let oy=clamp(og,0f,1f);let oz=smoothstep(-.42f,.65f,-(nz));let pa=(smoothstep(.1f,.82f,nz)*smoothstep(.45f,2.8f,nw))*oe;let pb=smoothstep(.12f,.7f,ny);let pc=smoothstep(.018f,.095f,nx);let pd=pc*(1f-smoothstep(.2f,(2.6f+nx)+(1.5f*oy),nw));if(pd<=0f){px=od<=.001f;}else{px=false;}
let _e52=px;if _e52{py=nw>.36f;}else{py=false;}
let _e58=py;if _e58{pz=pa<=.01f;}else{pz=false;}
let _e64=pz;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let pe=vec2f(dot(oh,vec2f(.76f,-.65f)),oi)*4.4f;let _e84=b_ep(pe,oj*4.4f);let pg=vec2f(dot(oh,vec2f(-.55f,.83f))+3.7f,oi)*14f;let _e96=b_ep(pg,oj*14f);let _e113=b_ep(vec2f(dot(oh,vec2f(.82f,.57f))*12f,oi*1.15f),vec2f(oj.x*12f,oj.y*1.15f));let pj=clamp(((.46f*oz)+(.86f*pb))+(.8f*oy),0f,1f);let pk=((((_e84+(.24f*(_e96-.5f)))+(.34f*ob))+(.32f*(1f-oc)))+(.2f*of_))+(.42f*oy);let pl=smoothstep(.32f,.78f,pk);let pm=clamp((((pd*pj)*oe)*pl)*(((.44f+(.38f*(1f-oa)))+(.36f*pb))+(.48f*oy)),0f,.84f);let pn=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pb),0f,1f));let po=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,nx);let pp=clamp((((.62f*od)*(.5f+(.5f*_e113)))+((((pd*(1f-oc))*.28f)*po)*(.55f+(.45f*oz))))+((((pc*oz)*.14f)*po)*(1f-smoothstep(1.2f,6f,nw))),0f,.56f);let pq=(.23f+(.12f*_e84))+(.16f*oy);let pr=smoothstep(.015f,.085f,nx)*(1f-smoothstep(.01f,pq,nw));let ps=(smoothstep(.01f,.1f,nx)*(1f-smoothstep(.12f,(.85f+nx)+(.5f*oy),nw)))*saturate(((.65f+ob)+(1f-oa))+(.45f*oy));let pt=clamp(max(ps,max(.76f*pr,.52f*pp)),0f,1f);let pu=vec3(1f)+((pa*((.09f*smoothstep(.35f,.85f,_e84))*(1f-ob)))*vec3f(1.05f,1f,.92f));let pv=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*pr);let pw=vec3(1f-(.4f*pp));return Baf((pu*pv)*pw,pn,pm,pt,pp);}
fn b_qf(qb:f32,qc:f32)->f32{return 1f-pow(1f-qb,(4f*qc)*qc);}
fn b_rk(qg:vec3f,qh:f32,qi:f32,qj:f32,qk:f32,ql:f32,qm:f32,qn:vec4f,qo:f32)->vec4f{var ri:vec3f;var rj:f32;ri=qg;rj=qm;if(ql>0f){let qy=saturate(-2.4f*qh)*ql;let qz=saturate(2.8f*qh)*ql;let ra=dot(qg,vec3f(.3f,.6f,.1f));let rb=(qy*smoothstep(.94f,.3f,qi))*qk;let rc=vec3f(.3f,.135f,.055f)*clamp((ra*3.4f)+.26f,.3f,1.45f);let _e43=ri;ri=mix(_e43,rc,.54f*rb);let rd=clamp(qn.w,0f,1f);let re=1f-(.55f*clamp(qo,0f,1f));let rf=clamp(((rd*rb)*re)*1.15f,0f,.92f);let _e65=ri;ri=mix(_e65,qn.xyz,rf);let _e68=rj;let _e69=rj;rj=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*rf);let _e78=ri;ri=_e78*(vec3(1f)-(qy*vec3f(.11f,.2f,.28f)));let rg=1f+(.45f*clamp(qo,0f,1f));let rh=(vec3(ra*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=ri;ri=mix(_e108,rh,clamp((.28f*rg)*qz,0f,.52f));let _e116=rj;rj=mix(_e116,clamp(.9f+(.06f*clamp(qo,0f,1f)),.9f,.97f),qz);let _e128=ri;ri=_e128*(1f+((ql*qk)*clamp(.2f*qj,-.18f,.22f)));}
let _e139=ri;let _e140=rj;return vec4f(_e139,_e140);}
fn b_sf(rl:f32,rm:f32,rn:f32,ro:f32,rp:f32,rq:f32,rr:f32,rs:f32,rt:f32)->f32{let sd=saturate(-1.85f*rl);let se=ro+(rp*(((sd*(.5f+(.5f*rq)))-(1.4f*rl))+(.36f*rn)));return saturate((mix(se,rm,rr)+((.55f*rp)*rs))-(.28f*rt));}
fn b_so(sg:f32,sh:f32,si:f32,sj:f32)->f32{let _e6=b_fh(sg,sh,si);return(1.8f*sj)*_e6;}
fn b_sr(sp:f32)->f32{return smoothstep(.14f,.24f,sp);}
fn b_sy(ss:f32,st:f32,su:f32)->f32{let _e3=b_sr(su);return(_e3*smoothstep(.025f,.065f,ss))*smoothstep(.005f,.01f,st);}
fn b_tb(sz:f32)->f32{return max(4f*sz,.005f);}
fn b_ti(tc:f32,td:f32,te:f32)->f32{let _e6=b_gq(td);return log2(max(((.75f*tc)*te)/_e6.x,1f));}
fn b_tn(tj:f32,tk:f32)->f32{return tj/max(.0066f,.45f*tk);}
fn b_uf(to:f32,tp:f32,tq:f32,tr:f32,ts:f32,tt:f32,tu:f32)->f32{let uc=min(ts,.085f)*smoothstep(.015f,.11f,tr);let ud=smoothstep(.6f,2f,tp/max(tq,.000001f));let ue=mix(1f-smoothstep(3.5f,8f,to),ud,tu);let _e30=b_ej(tq/max(.0001f,.84f*uc));return(ue*_e30)*smoothstep(.32f,.88f,tt);}
fn b_uo(ug:f32,uh:f32,ui:f32,uj:f32)->f32{return mix(ui,uj,ug/max(ug-uh,.000001f));}
fn b_uy(up:f32,uq:f32,ur:f32,us:f32)->f32{let ux=(up-uq)-(ur*us);return smoothstep(.025f,.12f+(ur*.13f),ux);}
fn b_vi(uz:f32,va:f32,vb:f32,vc:f32)->f32{let vh=((uz*va)*smoothstep(0f,.22f,vb))*vc;return 1f-(.72f*vh);}
fn b_vn(vj:vec3f)->vec2f{var vm:u32;let vl=bitcast<vec3<u32>>(vec3<i32>(vj));vm=(((vl.x*2654435769u)+(vl.y*2246822507u))+(vl.z*3266489909u))+1757159915u;let _e17=vm;let _e18=vm;vm=(_e17^(_e18>>16u))*2146121005u;let _e24=vm;let _e25=vm;vm=(_e24^(_e25>>15u))*2221713035u;let _e31=vm;let _e32=vm;vm=_e31^(_e32>>16u);let _e36=vm;let _e40=vm;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_vq(vo:vec2f)->f32{return fract((vo.x*91.6875f)+(vo.y*13.875f));}
fn b_wp(vr:vec3f,vs:vec3f,vt:bool)->Bal{var we:f32=4096f;var wf:f32=4096f;var wg:vec3f=vec3(0f);var wh:vec3f=vec3(0f);var wi:f32=0f;var wj:i32=-1i;var wk:i32;var wl:i32;var wm:vec3f;var wn:f32;var wo:f32;let vx=floor(vr);loop{let _e18=wj;if(_e18<=1i){}else{break;}
{wk=-1i;loop{let _e23=wk;if(_e23<=1i){}else{break;}
{wl=-1i;loop{let _e28=wl;if(_e28<=1i){}else{break;}
{let _e31=wl;let _e33=wk;let _e35=wj;let vy=vx+vec3f(f32(_e31),f32(_e33),f32(_e35));wm=vec3f();wn=f32();wo=f32();if vt{let _e45=b_vn(vy);wm=vec3f(_e45,fract((_e45.x*43.6875f)+(_e45.y*71.3125f)));wn=mix(.72f,1.28f,fract((_e45.x*17.3125f)+(_e45.y*31.125f)));let _e66=b_vq(_e45);wo=_e66;}else{let _e74=b_ea(vy.xy+(vec2f(37f,17f)*vy.z));let _e86=b_ea((vy.xy+(vec2f(11f,29f)*vy.z))+vec2f(53.1f,91.7f));wm=vec3f(_e74,_e86,fract((_e74*43.7f)+(_e86*71.3f)));wn=mix(.72f,1.28f,fract((_e74*17.3f)+(_e86*31.1f)));wo=fract((_e74*91.7f)+(_e86*13.9f));}
let _e112=wm;let wc=(((vy+vec3(.15f))+(.7f*_e112))-vr)*vs;let _e119=wn;let _e120=wn;let wd=dot(wc,wc)/(_e119*_e120);let _e123=we;if(wd<_e123){let _e125=we;wf=_e125;let _e126=wg;wh=_e126;we=wd;wg=wc;let _e127=wo;wi=_e127;}else{let _e128=wf;if(wd<_e128){wf=wd;wh=wc;}
}
}
continuing{let _e131=wl;wl=_e131+1i;}
}
}
continuing{let _e134=wk;wk=_e134+1i;}
}
}
continuing{let _e137=wj;wj=_e137+1i;}
}
let _e139=wf;let _e141=we;let _e146=wh;let _e147=wg;let _e153=wi;let _e155=wg.z;let _e160=wh;let _e161=wg;let _e162=wh;return Bal((.5f*(sqrt(_e139)-sqrt(_e141)))/max(length(_e146-_e147),.001f),_e153,_e155/max(vs.z,.001f),_e160,_e161-_e162);}
fn b_ws(wq:f32)->f32{return smoothstep(.012f,.032f,wq);}
fn b_wu()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let wt=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(wt+_e23));}
fn b_xh(wv:vec3f,ww:vec3f,wx:f32,wy:f32,wz:f32)->Bcg{let xf=normalize(ww.yz);let _e8=b_if(xf,ww.x,wx,wy,wz);let _e9=dpdx(wv);let _e10=dpdy(wv);let _e11=dpdx(ww);let _e12=dpdy(ww);let _e13=dpdx(xf);let _e14=dpdy(xf);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bcg(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_xm(xi:f32,xj:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_fy(xi,xj,_e5,_e9,_e13,_e17);return _e18;}
fn b_xq(xn:f32)->f32{var xp:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;xp=_e26>0f;}else{xp=true;}
let _e30=xp;return select(_e4,mix(_e8,_e12,xn),_e30);}
fn b_xt(xr:f32)->f32{return smoothstep(.004f,.015f,xr);}
fn b_xy(xu:f32,xv:f32)->f32{let _e5=u.an.x;let _e6=b_wu();let _e8=b_sy(xu,_e5,xv*_e6);return _e8;}
fn b_xz()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_yg(ya:f32,yb:f32,yc:f32)->f32{let _e6=u.an.x;let _e10=u.ao.z;let _e11=b_xz();let _e18=b_so(ya,_e6,yb,_e10*(1f+(_e11*(1f-yc))));return _e18;}
fn b_yq(yh:vec4f,yi:f32,yj:i32,yk:f32)->f32{var yp:f32=0f;if(yi<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,yh.xy,yk);yp=_e11.z;}
if(yi>0f){let _e15=yp;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,yh.zw,yk);yp=mix(_e15,_e19.z,yi);}
let _e22=yp;return _e22-.5019608f;}
fn b_zj(yr:vec4f,ys:vec4f,yt:f32,yu:i32,yv:f32,yw:f32)->f32{var zg:f32;var zh:f32=0f;var zi:i32=1i;let _e7=b_yq(yr,yt,yu,yv);zg=.49803922f-_e7;loop{let _e14=zh;if(_e14<1f){}else{break;}
{let _e17=zi;let ze=min(1f,f32(_e17)*yw);let _e25=b_yq(yr-(ze*ys),yt,yu,yv);let zf=(.49803922f-ze)-_e25;if(zf<=0f){let _e29=zg;let _e30=zh;let _e31=b_uo(_e29,zf,_e30,ze);zh=_e31;break;}
zg=zf;zh=ze;}
continuing{let _e33=zi;zi=_e33+1i;}
}
let _e35=zh;return _e35;}
fn b_aad(zk:vec4f,zl:vec4f,zm:f32,zn:i32,zo:f32,zp:f32,zq:f32)->f32{var aab:f32=0f;var aac:i32=1i;let zy=.49803922f-zp;loop{let _e13=aac;if(_e13<=3i){}else{break;}
{let _e16=aac;let _e17=aac;let zz=.075f*f32(_e16*_e17);let _e24=b_yq(zk+(zz*zl),zm,zn,zo);let _e25=aab;let _e26=b_uy(_e24,zy,zz,zq);aab=max(_e25,_e26);}
continuing{let _e29=aac;aac=_e29+1i;}
}
let _e31=aab;return _e31;}
fn b_acr(aae:vec3f,aaf:f32,aag:vec3f,aah:vec3f,aai:vec2f,aaj:f32,aak:f32,aal:f32,aam:f32,aan:i32,aao:f32,aap:Bcg)->Bdc{var aco:f32=0f;var acp:f32=0f;var acq:bool;let abc=aap.bx;let abd=aap.by;let abe=normalize(aae.yz);let abf=aap.cd;let abg=aap.ce;let abh=aap.cf;let _e21=u.bg;let abi=_e21.xyz-aag;let abj=normalize(abi);let abk=dot(abj,aah);let abl=max(aai.x,aai.y);let abm=length(abi);let _e30=b_sy(aaf,aam,aak);let _e36=b_sr(aak);let _e37=b_uf(abm,aaj,abl,aaf,aam,abk,_e36);let abo=(1f-(_e30*(1f-aal)))*_e37;let _e44=b_ej(abl/max(.84f*aam,.0001f));let abp=mix(abo,_e44,_e30);if((aaj*max(abo,abp))<=0f){return Bdc(aae,abf,1f);}
let abq=cross(abd,aah);let abr=cross(aah,abc);let abs_=dot(abc,abq);let abt=sign(abs_)/max(abs(abs_),.0000000001f);let abu=vec2f(dot(abj,abq),dot(abj,abr))*((abt*aaj)/max(abk,.38f));let abv=((abg*abu.x)+(abh*abu.y))*abo;let _e74=b_es(abe);let abx=1f-smoothstep(2.8f,4.5f,abm);let _e80=b_gq(aam);let _e90=textureDimensions(bark_atlas_a,0i);let abz=max(aai.x/_e80.x,aai.y/_e80.y)*f32(_e90.x);let aca=log2(max(max(1f,aaj/.006f),4f*abm));let acb=log2(max(1f,2f*abm));let acc=max(mix(aca,acb,abx),log2(max(1f,abz)));let acd=mix(8f,12f,smoothstep(.012f,.042f,aaj));let ace=mix(4f,acd,abx);let acf=1f/ace;if(abo>0f){let _e129=b_zj(abf+(.49803922f*abv),abv,_e74,aan,acc,acf);aco=_e129;}else{let _e130=b_yq(abf,_e74,aan,acc);aco=.49803922f-_e130;}
let _e132=aco;let ach=select(0f,_e132-.49803922f,abo>0f);let aci=abf-(ach*abv);let _e142=u.bh;let acj=_e142.xyz;let ack=dot(aah,acj);if(ack>0f){acq=aao>0f;}else{acq=false;}
let _e154=acq;if _e154{let acl=vec2f(dot(acj,abq),dot(acj,abr))*(abt*aaj);let acm=(abg*acl.x)+(abh*acl.y);let _e165=aco;let _e166=b_aad(aci,acm,_e74,aan,acc,_e165,ack);acp=_e166;}
let acn=aae-(((aap.bz*abu.x)+(aap.ca*abu.y))*(ach*abo));let _e177=acp;let _e178=b_vi(aao,abp,ack,_e177);return Bdc(acn,aci,_e178);}
fn b_acw(acs:f32)->f32{let acu=1.1f*acs;if(acu<.1f){return(5f*acu)*acu;}
let acv=max(acu-1f,0f);return(acu-.05f)-((5f*acv)*acv);}
fn b_adb(acx:f32,acy:f32)->f32{return clamp(((1.1f*acx)-acy)/.1f,0f,1f);}
fn b_adf(adc:f32)->f32{let ade=clamp(adc,0f,1f);return(((ade*ade)*ade)*(1f-(.5f*ade)))+max(adc-1f,0f);}
fn b_adr(adg:f32,adh:f32,adi:f32)->f32{let adm=max(adi,.001f);if(adh<.001f){return smoothstep(-1f-adm,-1f+adm,adg)*(1f-smoothstep(1f-adm,1f+adm,adg));}
let adn=adg+(.5f*adh);let ado=adg-(.5f*adh);let _e32=b_adf(((adn+1f)+adm)/(2f*adm));let _e39=b_adf(((ado+1f)+adm)/(2f*adm));let adp=_e32-_e39;let _e47=b_adf(((adn-1f)+adm)/(2f*adm));let _e54=b_adf(((ado-1f)+adm)/(2f*adm));let adq=_e47-_e54;return((2f*adm)*(adp-adq))/adh;}
fn b_afr(ads:vec2f,adt:f32,adu:f32,adv:vec2f,adw:vec4f,adx:vec2<i32>)->vec2f{var afn:vec2f=vec2(1f);var afo:i32;var afp:i32;var afq:i32;let aee=.5f*adw.y;let aef=.06f*adw.y;let aeg=aee/.8f;let aeh=max(1f/max(adw.x,.001f),aef/.3f);let _e24=b_acw(.8f);let aej=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aef/aeh);let aek=vec2(1f-exp(-(aej)));let _e48=b_ej(max(adv.x/min(.5f*adu,adw.y),adv.y/aeh));if(_e48<=0f){return aek;}
let aem=vec3f((ads*adu)/vec2(aeg),adt/aeh);let aen=floor(aem);let aeo=vec2f(-(ads.y),ads.x);let aep=min(i32(ceil(((.5f*adv.x)/aeg)+.8f)),adx.x);let aeq=fract(aem.z);let aer=(((.5f*adv.y)/aeh)+.15f)+((1.15f*aef)/aeh);let aes=vec2<i32>(max(i32(ceil((aeq-aer)-.5f)),-(adx.y)),min(i32(floor((aeq+aer)-.5f)),adx.y));if(aes.x>aes.y){return aek*(1f-_e48);}
let aet=adu/aeg;afo=-(aep);loop{let _e111=afo;if(_e111<=aep){}else{break;}
{afp=-(aep);loop{let _e115=afp;if(_e115<=aep){}else{break;}
{let _e118=afp;let _e120=afo;let aeu=aen.xy+vec2f(f32(_e118),f32(_e120));if(abs(length(aeu+vec2(.5f))-aet)>1.5f){continue;}
afq=aes.x;loop{let _e134=afq;if(_e134<=aes.y){}else{break;}
{let _e138=afq;let aev=vec3f(aeu,aen.z+f32(_e138));let _e153=b_ea((aev.xy+(vec2f(29f,13f)*aev.z))+vec2f(3.1f,47.9f));let _e165=b_ea((aev.xy+(vec2f(17f,37f)*aev.z))+vec2f(71.3f,23.7f));let _e173=b_adb(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let aez=aev+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let afa=(aez-aem)*vec3f(aeg,aeg,aeh);let afb=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let afc=dot(afa.xy,ads)/(aee*afb);let afd=sqrt(max(1f-(afc*afc),0f));if(afd<=0f){continue;}
let afe=(aee*afb)*afd;let aff=(aef*afb)*afd;let afg=dot(afa.xy,aeo)/afe;let afh=afa.z/aff;let afi=adv.x/afe;let afj=smoothstep(.58f,1f,abs(afg));let afk=1f+(((.21f-afj)*.7f)*(1f-smoothstep(.1f,.7f,afi)));let _e242=b_adr(afg,afi,.065f);let _e248=b_adr(afh/afk,adv.y/(aff*afk),.15f);let afl=_e242*_e248;let _e251=b_adr(afg,afi,.38f);let _e255=b_adr(afh,adv.y/aff,1f);let afm=_e251*_e255;let _e257=afn;afn=_e257*(vec2(1f)-(vec2f(afl,afm)*_e173));}
continuing{let _e265=afq;afq=_e265+1i;}
}
}
continuing{let _e268=afp;afp=_e268+1i;}
}
}
continuing{let _e271=afo;afo=_e271+1i;}
}
let _e273=afn;return mix(aek,vec2(1f)-_e273,_e48);}
fn b_agb(afs:vec2f,aft:f32,afu:f32,afv:vec2f)->f32{let _e6=u.az;let _e8=b_afr(afs,aft,afu,afv,_e6,b_dv);let aga=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*aga;}
fn b_agm(agc:vec2f,agd:f32,age:f32,agf:vec2f)->f32{var agk:bool;var agl:bool;if false{let _e10=u.az.z;agk=_e10<=0f;}else{agk=true;}
let _e14=agk;if!(_e14){let _e21=u.az.y;agl=_e21<=0f;}else{agl=true;}
let _e25=agl;if _e25{return 0f;}
let _e27=b_agb(agc,agd,age,agf);return _e27;}
fn b_agr(agn:f32,ago:f32)->f32{let _e5=u.an.x;let _e6=b_fh(agn,_e5,ago);let _e7=b_xz();return _e6*(1f+_e7);}
fn b_ahk(ags:vec2f,agt:f32,agu:f32,agv:f32,agw:vec2f,agx:f32)->f32{let _e9=u.an.x;let _e10=b_gq(_e9);let _e14=u.an.x;let _e15=b_hj(ags,agt,agu,_e14);let _e16=b_agr(agu,agv);let _e26=textureDimensions(bark_atlas_a,0i);let ahh=max(agw.x/_e10.x,agw.y/_e10.y)*f32(_e26.x);let ahi=log2(max(max(1f,_e16/.006f),ahh));let _e36=b_es(ags);let _e40=u.bi.x;let _e42=b_yq(_e15,_e36,i32(_e40),ahi);return(_e16*_e42)-agx;}
fn b_ajd(ahl:vec3f,ahm:vec3f,ahn:vec3f,aho:vec3f,ahp:vec3f,ahq:vec3f,ahr:vec3f,ahs:f32,aht:vec2f,ahu:f32,ahv:f32,ahw:vec2f)->vec3f{var aja:bool;var ajb:f32;var ajc:u32=0u;let _e14=u.bg;let aij=normalize(_e14.xyz-ahr);let aik=dot(aho,aij);let ail=aij-(aho*aik);let aim=length(ail);if!(aim<.0001f){aja=aik<=0f;}else{aja=true;}
let _e30=aja;if _e30{return ahl;}
let ain=cross(ahq,aho);let aio=cross(aho,ahp);let aip=dot(ahp,ain);let aiq=sign(aip)/max(abs(aip),.0000000001f);let air=ail/vec3(aim);let ais=vec2f(dot(air,ain),dot(air,aio))*aiq;let ait=max((aht.x+aht.y)-ahs,0f);let _e54=u.ao.z;ajb=((_e54*ait)*aim)/max(aik,.3f);loop{let _e63=ajc;if(_e63<2u){}else{break;}
{let _e66=ajb;let aiu=ais*_e66;let aiv=(ahl-(aiu.x*ahm))-(aiu.y*ahn);let aiw=normalize(aiv.yz);let _e78=b_agm(aiw,aiv.x,ahu,ahw);let _e79=b_ahk(aiw,aiv.x,ahu,ahv,ahw,_e78);let aiy=max((aht.x+aht.y)-_e79,0f);let _e86=ajb;let _e90=u.ao.z;ajb=mix(_e86,((_e90*aiy)*aim)/max(aik,.3f),.5f);}
continuing{let _e98=ajc;ajc=_e98+1u;}
}
let _e101=ajb;let aiz=ais*_e101;return(ahl-(aiz.x*ahm))-(aiz.y*ahn);}
fn b_ajr(aje:vec2f,ajf:vec2f,ajg:vec2f,ajh:i32,aji:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ajo=f32(_e7.x);let ajp=log2(ajo)+(.25f*log2(max(dot(ajf,ajf)*dot(ajg,ajg),.000000000000000000000001f)));let _e21=b_tb(0f);let _e22=b_ti(_e21,aji,ajo);let ajq=max(_e22,ajp);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,aje,ajq);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_akn(ajs:vec2f,ajt:vec2f)->vec4f{var akm:vec4f;let ajw=vec2f(830f,510f);let _e7=b_iy(ajs*ajw,ajt*ajw);let ajy=_e7.x-.5f;let ajz=vec2f(1460f,215f);let aka=ajt*ajz;let _e21=b_iy((ajs*ajz)+(vec2f(.58f,.09f)*ajy),aka);let _e25=b_ej(max(aka.x,aka.y));let akd=_e25*(_e21.x-.5f);let _e37=b_ej(max(ajt.x*ajw.x,ajt.y*ajw.y));let akf=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);akm=vec4f((.78f*akd)+((.72f*ajy)*_e37),akf,0f);let akg=vec2f(1930f,2990f);let akh=ajt*akg;let _e67=b_ej(max(akh.x,akh.y));if(_e67>0f){let akj=vec2f(.72f*ajy,.85f*akd);let _e81=b_iy(((ajs*akg)+akj)+vec2f(37.1f,16.3f),akh);let akl=smoothstep(.68f,.95f,_e81.x);let _e86=akm;akm=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*akl));}
let _e102=akm;return _e102;}
fn b_alk(ako:vec2f,akp:f32,akq:f32,akr:vec2f,aks:f32)->vec4f{var alj:vec4f=vec4(0f);let aky=ako*akq;let _e17=b_ep(vec2f(dot(aky,vec2f(319f,248f)),akp*81f),akr*vec2f(405f,81f));let akz=_e17-.5f;if(aks<1f){let _e27=b_akn(vec2f(aky.x,akp),akr);alj=_e27*vec4f(1f,-(ako.y),1f,1f);}
if(aks>0f){let _e43=b_akn(vec2f(aky.y,akp)+vec2f(.031f,.113f),akr);let _e44=alj;alj=mix(_e44,_e43*vec4f(1f,ako.x,1f,1f),aks);}
let alb=akp*37f;let _e57=b_ea(vec2f(floor(alb),17f));let ald=dot(ako,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ale=(fract(alb)-(.23f+(.54f*_e57)))+(.032f*ald);let _e78=alj.x;let alf=(ale*38f)+(.46f*_e78);let _e88=b_ej(akr.y*1600f);let _e91=alj.x;let alg=(smoothstep(-.32f,.84f,ald)*_e88)*smoothstep(-.5f,.1f,akz+_e91);let alh=1f-smoothstep(0f,1f,abs(alf));let ali=1f-smoothstep(0f,1f,abs(alf-.85f));let _e111=alj;return _e111+vec4f((.56f*akz)+(alg*((.39f*ali)-(.57f*alh))),0f,(alg*.18f)*(alh-ali),0f);}
fn b_aor(all_:vec3f,alm:Bdc,aln:f32,alo:Bcg,alp:vec3f,alq:f32,alr:f32,als:i32,alt:vec2f,alu:vec3f,alv:f32,alw:f32,alx:f32)->Bcl{var aoi:vec4f=vec4(0f);var aoj:vec4f=vec4(0f);var aok:vec4f=vec4(0f);var aol:vec2f;var aom:vec2f=vec2(0f);var aon:vec3f;var aoo:vec3f=vec3(0f);var aop:vec3f=vec3(0f);var aoq:vec2f;let aml=normalize(all_.yz);let amm=alm.da;let _e16=b_es(aml);let amo=vec2f(-(aml.y),aml.x);let amp=vec2f(dot(alo.cb,amo),dot(alo.cc,amo));let amq=vec2f(alo.bz.x,alo.ca.x);let amr=((alo.bx*amq.y)-(alo.by*amq.x))*sign((amp.x*amq.y)-(amp.y*amq.x));let ams=alo.ce;let amt=alo.cf;let amu=(alo.bx*amq.x)+(alo.by*amq.y);let amv=max(length(alo.bx),length(alo.by));let amw=smoothstep(.0005f,.002f,amv);let amx=1f-(.82f*amw);let amy=max(length(alo.cb),length(alo.cc));let amz=1f-smoothstep(.24f,.85f,amy);let _e79=textureDimensions(bark_atlas_b);let ana=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(amz<=0f){let anb=textureLoad(bark_atlas_b,vec2(0i),ana);return Bcl(alp,0f,1f,vec4f(anb.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,amm.xy,ams.xy,amt.xy);aoi=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,amm.xy,ams.xy,amt.xy);aok=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,amm.zw,ams.zw,amt.zw);aoj=_e133;let _e134=aok;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,amm.zw,ams.zw,amt.zw);aok=mix(_e134,_e140,_e16);}
if(amz<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),ana);let _e148=aok;aok=mix(_e147,_e148,amz);}
let _e151=aoi;let _e152=aoj;let and=mix(_e151,_e152,_e16);let _e154=b_xt(aln);let anf=mix((.45f*amz)*(1f-amw),1f,_e154);let _e163=b_ey(aln,alq);let ang=(amz*_e154)*_e163;let anh=and.z-.5019608f;let _e170=aoi.x;let _e175=aoj.x;let ani=vec2f(mix(-(aml.y)*(_e170-.5019608f),aml.x*(_e175-.5019608f),_e16),and.y-.5019608f)*2.007874f;let anj=amr-(alp*dot(alp,amr));let ank=anj*inverseSqrt(max(dot(anj,anj),.000000000000000000000001f));let anl=cross(alp,ank);let anm=anl*sign(dot(anl,amu));let ann=sqrt(max(.02f,1f-dot(ani,ani)));let ano=(amz*anf)*(.32f+(.24f*smoothstep(.01f,.05f,aln)));let anp=smoothstep(0f,.002f,alq);let _e216=u.bg;let anq=abs(dot(alp,normalize(_e216.xyz-alu)));let anr=mix(.18f,1f,smoothstep(.1f,.58f,anq));let ans=mix(.32f,1f,smoothstep(.1f,.54f,anq));let ant=max(ang,ano)*mix(.32f,alr,anp);aol=ani*(ant*anr);if(alw>0f){let _e244=b_tn(alx,alq);let anu=(alw*amz)*max(_e244-ant,0f);if(_e16<1f){let _e257=b_ajr(amm.xy,ams.xy,amt.xy,als,alq);aom=_e257*vec2f(-(aml.y),1f);}
if(_e16>0f){let _e265=aom;let _e269=b_ajr(amm.zw,ams.zw,amt.zw,als,alq);aom=mix(_e265,_e269*vec2f(aml.x,1f),_e16);}
let _e275=aol;let _e276=aom;aol=_e275+(_e276*anu);}
let _e281=aol.x;let _e285=aol.y;aon=normalize(((alp*ann)+(ank*_e281))+(anm*_e285));let _e290=b_gq(alq);let anw=abs(ams)+abs(amt);let anx=max(1.15f*alt.x,.00001f);let _e308=b_ej(amv/anx);let any_=(((alt.y*amz)*anf)*smoothstep(0f,.001f,alt.x))*_e308;if(any_>0f){if(_e16<1f){let _e319=b_jv(amm.xy,anx,anw.xy,_e290);aoo=_e319*vec3f(1f,-(aml.y),1f);}
if(_e16>0f){let _e330=b_jv(amm.zw,anx,anw.zw,_e290);let anz=_e330*vec3f(1f,aml.x,1f);let _e336=aoo;aoo=mix(_e336,anz,_e16);}
let _e338=aoo;aoo=_e338*any_;let _e341=aok.z;let _e343=aoo.x;aok.z=_e341+(.28f*_e343);let _e347=aon;let _e349=aoo.y;let _e352=aoo.z;aon=normalize(_e347-(.3f*((ank*_e349)+(anm*_e352))));}
let _e361=u.bg;let aoa=length(_e361.xyz-alu);let aob=((((1f-smoothstep(1.4f,2.35f,aoa))*(1f-smoothstep(.0007f,.0016f,amv)))*smoothstep(.18f,.55f,anq))*amz)*anf;if(aob>0f){if(_e16<1f){let _e391=b_lb(amm.xy,anw.xy,amv,anp,alv,_e290);aop=_e391*vec3f(1f,-(aml.y),1f);}
if(_e16>0f){let _e402=b_lb(amm.zw,anw.zw,amv,anp,alv,_e290);let aoc=_e402*vec3f(1f,aml.x,1f);let _e408=aop;aop=mix(_e408,aoc,_e16);}
let aod=smoothstep(.004f,.02f,alq);let aoe=((aob*mix(.24f,.56f,ang))*mix(.32f,1f,aod))*(1f-(.44f*alv));let _e427=aok.z;let _e431=aop.x;aok.z=_e427+((.42f*aoe)*_e431);let _e435=aok.w;let _e441=aop.x;aok.w=_e435+((mix(.26f,.64f,aod)*aoe)*_e441);let _e444=aon;let _e448=aop.y;let _e451=aop.z;aon=normalize(_e444-((.86f*aoe)*((ank*_e448)+(anm*_e451))));}
let _e459=aok;aoq=(2f*anf)*(_e459.zw-vec2(.5019608f));let _e470=b_ej(amv*880f);let aof=((1f-_e154)*amz)*_e470;if(aof>0f){let aog=vec2f(aln*(length(alo.cb)+length(alo.cc)),abs(amq.x)+abs(amq.y));let _e487=b_alk(aml,all_.x,aln,aog,_e16);let _e488=aon;aon=normalize(_e488-((aof*anr)*((ank*_e487.y)+(anm*_e487.z))));let _e499=aoq.x;aoq.x=_e499+(aof*(_e487.x+_e487.w));}
let _e505=aon;let _e513=aok;let _e516=aoq.x;let _e518=aoq.y;return Bcl(_e505,((anh*ant)*anp)*ans,mix(1f,and.w,ant*ans),vec4f(_e513.xy,_e516,_e518*amx));}
fn b_apu(aos:vec3f,aot:f32,aou:Bcl,aov:Bcg,aow:vec2f,aox:vec3f,aoy:f32,aoz:f32,apa:vec4f,apb:f32)->Bcy{var aps:vec2f=vec2(0f);var apt:bool;let apm=normalize(aos.yz);if(apa.z>0f){apt=apa.y>0f;}else{apt=false;}
let _e24=apt;if _e24{let _e28=b_afr(apm,aos.x,aot,aow,apa,b_dw);aps=apa.z*_e28;}
let apn=1f-smoothstep(.24f,.85f,max(length(aov.cb),length(aov.cc)));let apo=mix(1f,.89f,aoz*apn)-(.12f*aou.ck.z);let app=vec3f(1.16f,1f,.76f)*aou.ck.z;let _e65=aps.x;let apq=(aox*max(vec3(.16f),vec3(1f)+app))*(1f+(apa.w*_e65));let _e74=aps.y;let apr=(-.03f*apa.y)*_e74;let _e87=b_es(apm);return Bcy(aou,apq,clamp(aoy*apo,.04f,1f),0f,aou.cj*(1f-(.12f*apb)),apr,1f,0f,aov.cd,_e87,abs(aov.ce)+abs(aov.cf),0f);}
fn b_aqe(apv:f32,apw:f32,apx:f32)->f32{let aqb=max(apx,0f);let aqc=((.5208f*exp(-1.744f*aqb))+((apv*.2839f)*exp(-2.376f*aqb)))+((apw*.3891f)*exp(-1.619f*aqb));let aqd=((.754f*exp(-1.64f*aqb))+((apv*.5795f)*exp(-2.4f*aqb)))+((apw*.3038f)*exp(-1.44f*aqb));let _e46=u.bd.x;return mix(aqc,aqd,_e46);}
fn b_aqj(aqf:f32,aqg:f32)->f32{return select(aqf,aqf+(.5f*aqg),b_du);}
fn b_aqo(aqk:f32,aql:f32)->f32{return aqk*aql;}
fn b_aqr(aqp:f32)->f32{let _e8=b_ea(vec2f(aqp*53f,(aqp*131f)+11f));return _e8;}
fn b_ard(aqs:f32,aqt:f32,aqu:f32,aqv:f32)->f32{let ara=aqt-aqs;let arb=sqrt(max((aqv*aqv)-((.6f*ara)*ara),0f))/ara;if(arb<.001f){return smoothstep(aqs,aqt,aqu);}
let arc=(aqu-aqs)/ara;let _e22=b_adf(arc+(.5f*arb));let _e26=b_adf(arc-(.5f*arb));return(_e22-_e26)/arb;}
fn b_arv(are:f32,arf:f32,arg:f32,arh:f32,ari:vec3f,arj:f32,ark:f32)->f32{let _e8=b_ard(arg,arg+arh,are,arf);let art=clamp((are-arg)/(arg+(2f*arh)),0f,1f);let _e21=b_ard(arg+arh,arg+(2.2f*arh),are,arf);let aru=_e8*(1f-_e21);return(((_e8*arj)+((ari.x*art)*_e8))+((ari.y*aru)*arj))+(((ari.z*1f)*aru)*smoothstep(0f,.25f,ark));}
fn b_atr(arw:vec2f,arx:f32,ary:f32,arz:f32,asa:vec2f,asb:vec2f,asc:vec4f,asd:vec3f)->Bdi{var atp:f32;var atq:f32;let asm_=asd.x;let asn=asc.z;let aso=asc.w;let asp=select(0f,asd.z,b_du);let _e15=b_aqj(aso,asp);let _e17=b_aqe(asn,_e15,asd.y);let _e19=b_aqo(asc.x,arz);let ass=Bdi(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return ass;}
let ast=_e19*(1f+max(asc.y,0f));let asu=1f+(3f*asp);let asv=_e19*asu;let asw=max(asa.x,asa.y)/_e19;let asx=1f+max(asc.y,0f);let asy=vec3f((arw*ary)/vec2(asv),arx/ast);let _e71=b_ep(vec2f(dot(asy.xy,vec2f(.9f,-.7f)),asy.z*1.3f),vec2f((asa.x*1.14f)/asv,(asa.y*1.3f)/ast));let _e90=b_ep(vec2f(dot(asy.xy,vec2f(-.6f,1.1f)),asy.z*1.1f),vec2f((asa.x*1.3f)/asv,(asa.y*1.1f)/ast));let asz=vec2f(_e71,_e90);let ata=(asy+vec3f(.9f*(asb-vec2(.5f)),.45f*((asb.x+asb.y)-1f)))+(.55f*vec3f(asz.x-.5f,asz.y-.5f,.5f*(asz.x-asz.y)));let atb=vec3f(asu,asu,asx);let _e123=b_wp(ata,atb,false);let _e125=b_aqr(_e123.ah);let ate=(2f*_e125)-1f;let atf=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let atg=1f+(asm_*((.4f*ate)+(.75f*atf)));let ath=.2f*max(asd.y,0f);let ati=vec3f(asn,aso,asp);atp=_e123.ag;let _e158=atp;let _e163=b_arv(_e158,asw,ath+.012f,.14f,ati,atg,_e123.ai);atq=_e163;let _e168=u.bd.x;if(_e168>0f){let atj=vec2f(asa.x/asv,asa.y/_e19)*8f;let _e188=b_ep(vec2f(dot(asy.xy,vec2f(.8f,-.6f)),asy.z*asx)*8f,atj);let _e203=b_ep((vec2f(dot(asy.xy,vec2f(-.6f,.8f)),asy.z*asx)*8f)+vec2f(17.3f,29.1f),atj);let _e204=atp;let atm=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_arv(atm,asw,ath+.006f,.06f,ati,atg,_e123.ai);let _e216=atq;let _e220=u.bd.x;atq=mix(_e216,_e215,_e220);let _e222=atp;let _e226=u.bd.x;atp=mix(_e222,atm,_e226);}
let _e228=atp;let ato=clamp(_e228/max(asw,.00001f),0f,1f);let _e235=atq;let _e245=atp;return Bdi(_e235,mix(.5f,_e125,ato),_e125,select(vec3(.5f),ata+(_e123.aj/atb),b_du),clamp(.5f+(_e245/max(asw,.15f)),.5f,1f));}
fn b_atx(ats:vec3f)->f32{let atu=floor(ats);let _e9=b_ea(atu.xy+(vec2f(37f,17f)*atu.z));let _e21=b_ea((atu.xy+(vec2f(11f,29f)*atu.z))+vec2f(53.1f,91.7f));let _e28=b_aqr(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_ava(aty:vec2f,atz:f32,aua:f32,aub:f32,auc:vec2f,aud:vec4f,aue:vec3f)->vec3f{var aux:bool;var auy:bool;var auz:bool;if!(aud.x<=0f){aux=aub<=0f;}else{aux=true;}
let _e16=aux;if!(_e16){auy=aua<=aub;}else{auy=true;}
let _e22=auy;if _e22{return vec3f(.5f,0f,0f);}
let aum=.3f+(.7f*smoothstep(2.5f,20f,aua/aub));let _e41=b_ej(max(auc.x,auc.y)/(aud.x*aum));let auo=smoothstep(1f,2.5f,aua/aub)*smoothstep(0f,.002f,min(aud.x,aub));let aup=aue.z*auo;if(_e41<=0f){let _e56=b_acw(aup);return vec3f(.5f,_e56,0f);}
let auq=(aty*aua)/vec2(aub);let _e65=b_atr(auq,atz,aub,aum,auc,vec2(.5f),aud,aue);let _e69=b_aqj(aud.w,aue.z);let _e71=b_aqe(aud.z,_e69,aue.y);let aut=mix(.5f,_e65.de,auo*_e41);let auu=(_e65.dd-_e71)*_e41;if false{auz=aue.z<=0f;}else{auz=true;}
let _e86=auz;if _e86{return vec3f(aut,0f,auu);}
let _e90=b_atx(_e65.dg);let _e91=b_adb(aup,_e90);let _e93=b_adb(aup,_e65.df);let auw=mix(_e91,_e93,_e65.dh);let _e96=b_acw(aup);return vec3f(aut,mix(_e96,auw,_e41),auu);}
fn b_avh(avb:vec3f,avc:vec3f)->vec3f{let _e4=u.ba;let avf=mix(avb,_e4.xyz,avc.z);let _e11=u.az.w;let avg=avf*(1f+(_e11*avc.y));let _e19=u.ay;return mix(avg,_e19.xyz,avc.x);}
fn b_awm(avi:f32,avj:f32,avk:vec3f,avl:f32,avm:f32,avn:f32,avo:f32,avp:f32,avq:f32,avr:f32,avs:vec2f,avt:f32,avu:vec2f,avv:f32)->Baf{var awl:Baf;let _e16=u.bh;let awk=dot(avk,_e16.xyz);let _e20=b_qa(avi,avj,avk.y,awk,avl,avm,avn,avo,avp,avq,avr,avs,avt,avu);awl=_e20;let _e24=awl.ac;let _e25=b_qf(_e24,avv);awl.ac=_e25;let _e26=awl;return _e26;}
fn b_axb(awn:Bcl,awo:f32,awp:f32,awq:f32,awr:f32,aws:f32,awt:f32)->f32{let _e12=b_sf(awn.ci,awn.ck.x,awn.ck.z,awo,awp,awq,awr,aws,awt);return _e12;}
fn b_axj(axc:Bcy,axd:Bcy,axe:f32)->Bcy{let axi=Bcl(normalize(mix(axc.cm.ch,axd.cm.ch,axe)),mix(axc.cm.ci,axd.cm.ci,axe),mix(axc.cm.cj,axd.cm.cj,axe),mix(axc.cm.ck,axd.cm.ck,axe));return Bcy(axi,mix(axc.cn,axd.cn,axe),mix(axc.co,axd.co,axe),mix(axc.cp,axd.cp,axe),mix(axc.cq,axd.cq,axe),mix(axc.cr,axd.cr,axe),mix(axc.cs,axd.cs,axe),mix(axc.ct,axd.ct,axe),mix(axc.cu,axd.cu,axe),mix(axc.cv,axd.cv,axe),mix(axc.cw,axd.cw,axe),mix(axc.cx,axd.cx,axe));}
fn b_bas(axk:Bbw,axl:Bcg,axm:vec2f,axn:f32)->Bcy{var bab:f32=1f;var bac:bool;var bad:Bdc;var bae:vec3f;var baf:bool;var bag:bool;var bah:bool;var bai:Bcl;var baj:Bcy;var bak:vec2f=vec2(0f);var bal:bool;var bam:bool;var ban:vec3f;var bao:f32;var bap:f32;var baq:f32;var bar:f32;let axs=normalize(axk.br);let axt=axk.bu.x;let axu=normalize(axk.bt.yz);let axv=axu*axt;let axw=axl.bx;let axx=axl.by;let axy=axl.bz;let axz=axl.ca;let _e19=u.ap.x;let aya=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bac=_e35>0f;}else{bac=false;}
let _e39=bac;if _e39{let _e51=b_ep(vec2f(dot(axv,vec2f(.8f,.6f)),axk.bt.x)/vec2(aya),axm/vec2(aya));let _e52=bab;let _e56=u.ap.y;bab=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_xm(axt,max(axk.bu.y,0f));let _e68=b_xq(_e67);let _e71=u.am;let _e75=u.av;let aye=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gd(axt,_e81);let _e85=u.au;let ayg=mix(aye,_e85.xyz,_e82);let _e88=b_xt(axt);let _e92=u.an.x;let _e93=b_gm(_e92,_e68);let _e97=u.an.x;let ayj=smoothstep(1f,2.5f,axt/max(_e97,.0001f));let _e104=b_xy(axt,_e68);let _e105=b_yg(axt,_e68,_e104);let ayl=_e88*_e105;let aym=max(axk.bs.y,0f);let ayn=axn*smoothstep(1.8f,3.5f,aym/max(axt,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let ayo=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let ayp=saturate(ayo+_e141);let _e146=b_wu();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_acr(axk.bt,axt,axk.bs,axs,axm,ayl,_e68*_e146,axk.bv.z,_e153,i32(_e157),_e162,axl);bad=_e163;let _e166=bad.cz;bae=mix(_e166,axk.bt,ayp*.9f);let _e174=u.bg;let ayq=distance(_e174.xyz,axk.bs);if b_du{baf=_e88>0f;}else{baf=false;}
let _e184=baf;if _e184{bag=ayo>0f;}else{bag=false;}
let _e190=bag;if _e190{let _e196=u.ao.z;bah=_e196>0f;}else{bah=false;}
let _e200=bah;if _e200{let _e203=u.bg;let ayr=dot(axs,normalize(_e203.xyz-axk.bs));let ays=max(axm.x,axm.y);let _e215=u.az.y;let _e222=u.ao.z;let ayt=((.03f*_e215)*ayo)*_e222;let _e232=b_ej(ays/max(ayt,.00000001f));let ayu=(((1f-smoothstep(3f,8f,ayq))*_e232)*smoothstep(.24f,.65f,ayr))*ayj;if(ayu>0f){let _e241=bae;let ayv=normalize(_e241.yz);let _e245=bae.x;let _e246=b_agm(ayv,_e245,axt,axm);if(_e246>0f){let _e250=bae.x;let _e252=b_ahk(ayv,_e250,axt,_e68,axm,0f);let _e253=bae;let _e258=b_ajd(_e253,axy,axz,axs,axw,axx,axk.bs,_e252-_e246,vec2f(_e252,0f),axt,_e68,axm);let _e259=bae;bae=mix(_e259,_e258,ayu);}
}
}
let _e262=bad;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e282=b_aor(axk.bt,_e262,axt,axl,axs,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,axk.bs,mix(1f,ayp,_e88),_e104,ayl);bai=_e282;if(_e88<1f){let _e288=bai;let _e289=bab;let _e294=u.am.w;let _e297=u.az;let _e298=b_apu(axk.bt,axt,_e288,axl,axm,ayg*_e289,_e294,_e82,_e297,axn);baj=_e298;if(_e88<=0f){let _e301=baj;return _e301;}
}
let _e302=bae;let ayz=normalize(_e302.yz);let _e308=u.az.y;let aza=((.05f*_e308)*ayo)*smoothstep(.55f,1.2f,ayq);let azb=max(axm,vec2(aza));let _e319=bae.x;let _e323=u.an.x;let _e326=u.bc;let _e329=u.ao;let _e334=u.ba.w;let _e336=b_ava(ayz,_e319,axt,_e323,azb,_e326,vec3f(_e329.xw,_e334));if b_du{let _e346=u.az.z;bal=_e346>0f;}else{bal=false;}
let _e350=bal;if _e350{let _e356=u.az.y;bam=_e356>0f;}else{bam=false;}
let _e360=bam;if _e360{let _e364=u.az.z;let _e366=bae.x;let _e369=u.az;let _e371=b_afr(ayz,_e366,axt,azb,_e369,b_dw);bak=_e364*_e371;}
let _e375=bai.ck.y;let _e379=u.ay.w;let azd=_e375*_e379;let _e382=bak.x;let _e385=b_avh(ayg,vec3f(azd,_e382,_e336.y));ban=_e385;let _e388=bai.ci;let aze=max(_e388,0f);let _e392=bai.ci;let azf=max(-(_e392),0f);let _e396=ban;let azg=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=ban;let _e407=u.as_;let azh=(vec3(azg)-_e403)+_e407.xyz;let _e412=u.bh;let azi=smoothstep(-.45f,.65f,-(dot(axs,_e412.xyz)));let _e421=u.bh;let azj=saturate(.5f-(.5f*dot(axs,_e421.xyz)));let azk=azj*mix(.55f,1f,1f-smoothstep(0f,2.5f,aym));let _e438=ban;let _e441=u.aq;let _e446=u.aq.w;let _e452=u.ar;let _e457=u.ar.w;let _e462=u.as_.w;let _e469=u.at;let _e474=u.at.w;let azl=((_e438+((_e441.xyz*_e446)*azf))+(((_e452.xyz*_e457)+(azh*_e462))*aze))+((_e469.xyz*_e474)*azk);let _e481=u.ao.x;bao=_e481*((2f*_e336.x)-1f);let _e490=bai.ci;let azm=smoothstep(-.18f,.14f,_e490);let azn=smoothstep(.015f,.003f,max(axm.x,axm.y));bap=_e336.z;let _e504=bap;let _e509=bao;let azo=vec3(1f+((.1f*ayj)*_e504))+(((_e509*mix(.28f,.62f,azm))*mix(1f,.45f,azn))*vec3f(.32f,.27f,.19f));let azp=1f-smoothstep(0f,.22f+axt,aym);let _e530=bab;let _e532=bai.cj;let _e536=u.am.w;let _e544=u.bf.x;let _e545=b_awm(aym,axt,axs,_e530,azf,_e532,ayn,_e536,azd,axk.bv.x,axv,axk.bt.x,axm,_e544);let azr=_e545.ad;let _e549=bai.ck.z;let _e555=u.ap.y;let _e561=u.ap.x;let _e568=bai.ck.w;let azs=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=bab;let azt=saturate((((azl*azo)*_e572)*azs)*_e545.aa)*(1f-(.28f*azr));let azu=mix(azt,_e545.ab,_e545.ac);if(_e545.ac>.001f){let azv=normalize(axs+vec3f(0f,.48f,0f));let _e597=bai.ch;bai.ch=normalize(mix(_e597,azv,.52f*_e545.ac));}
let azw=max(azp,ayn);let _e605=bai.cj;let _e609=u.ap.z;baq=_e605*(1f-(_e609*azw));let _e618=u.bc.x;let _e624=u.ba.w;let _e626=bap;let azx=((.018f*_e618)*_e624)*_e626;let _e631=u.az.y;let _e635=bak.y;let azy=ayj*(((-.03f*_e631)*_e635)+azx);let _e639=bai;let _e643=u.am.w;let _e647=u.an.z;let _e648=b_axb(_e639,_e643,_e647,_e68,_e67,azd,azr);bar=_e648;let _e650=bar;bar=mix(_e650,.95f,.85f*_e545.ac);let _e659=u.an.x;let _e660=b_ey(axt,_e659);let _e664=u.an.x;let azz=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,ayp));let _e675=bai;let _e676=bar;let _e677=baq;let _e679=bad.db;let _e681=bad.da;let _e682=b_es(axu);let baa=Bcy(_e675,azu,_e676,azd,_e677,azy,_e679,azz,_e681,_e682,abs(axl.ce)+abs(axl.cf),_e545.ac);if(_e88<1f){let _e692=baj;let _e693=b_axj(_e692,baa,_e88);return _e693;}
return baa;}
fn b_bba(bat:f32,bau:vec3f,bav:vec3f)->vec2f{let baz=.22f*max(length(bau),length(bav));let _e8=dpdx(bat);let _e9=dpdy(bat);return clamp(vec2f(_e8,_e9),vec2(-(baz)),vec2(baz));}
fn b_bbt(bbb:vec3f,bbc:vec3f,bbd:vec3f,bbe:vec3f,bbf:f32,bbg:f32)->vec3f{let bbn=cross(bbe,bbb);let bbo=cross(bbb,bbd);let bbp=dot(bbd,bbn);let _e11=u.bg;let bbq=abs(dot(bbb,normalize(_e11.xyz-bbc)));let bbr=(bbf*bbn)+(bbg*bbo);let bbs=normalize(bbb-((bbr*sign(bbp))/vec3(max(abs(bbp),.0000000001f))));return normalize(mix(bbb,bbs,smoothstep(0f,.6f,bbq)));}
fn b_bff(bbu:vec3f,bbv:vec3f,bbw:vec3f,bbx:Bcl,bby:f32,bbz:f32,bca:f32,bcb:f32,bcc:f32,bcd:vec4f,bce:f32,bcf:vec4f,bcg:vec4f,bch:f32,bci:f32,bcj:f32,bck:vec2f,bcl:f32)->Bdp{var bew:vec3f;var bex:vec3f;var bey:f32;var bez:f32=1f;var bfa:f32;var bfb:f32=0f;var bfc:f32;var bfd:vec3f;var bfe:bool;let _e20=u.bh;let bde=_e20.xyz;let _e24=u.bg;let bdf=_e24.xyz-bbv;let bdg=length(bdf);let bdh=normalize(bdf);let bdi=1f-smoothstep(24f,36f,bdg);bew=bbu;bex=bbw;bey=bby;bfa=bbz;bfc=bcb;if(bdi>0f){bfb=saturate(-2.4f*bbx.ci)*bdi;let bdj=dot(bbw,vec3f(.3f,.6f,.1f));let _e55=bex;let _e60=bey;let _e61=b_rk(_e55,bbx.ci,bbx.cj,bbx.ck.w,bcc,bdi,_e60,bcg,bch);bex=_e61.xyz;bey=_e61.w;let _e70=bew;let bdl=(((((bcc*(1f-smoothstep(5.5f,8.5f,bdg)))*smoothstep(.24f,.56f,abs(dot(_e70,bdh))))*smoothstep(.008f,.095f,bbx.ci))*smoothstep(.55f,.88f,bbx.cj))*(1f-(.85f*bci)))*bdi;if(bdl>.005f){let _e95=b_gq(bcj);let _e98=b_nv(bcd,bce,bcf,bbx.ck.w,_e95,bck,bcl);let bdo=_e98.x*bdl;if(bdo>.001f){let bdp=vec3f(.26f,.29f,.23f)*clamp((bdj*2f)+.42f,.48f,1.25f);let _e115=bex;bex=mix(_e115,bdp,.6f*bdo);let _e119=bfc;bfc=max(_e119,bdo);let _e130=bew.y;let bdq=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=bew;let bdr=normalize(cross(bdq,_e135));let _e138=bew;let bds=cross(_e138,bdr);let bdt=(.22f*bdl)*(1f-smoothstep(2f,5f,bdg));let _e148=bew;bew=normalize(_e148-(bdt*((bdr*_e98.y)+(bds*_e98.z))));}
}
let bdu=clamp(bcg.w*smoothstep(.01f,.25f,-(bbx.ci)),0f,1f);let _e167=bfb;let bdv=(_e167*smoothstep(.58f,.84f,bby))*(1f-(.75f*bdu));let _e177=bfb;let bdw=_e177*(1f-smoothstep(.58f,.8f,bby));let _e184=bey;let _e185=bfc;bey=saturate(_e184+(bdi*(((.14f*_e185)-(.1f*bbx.ck.z))-(.08f*bbx.ck.w))));let _e201=bey;let _e202=bfc;bey=mix(_e201,.96f,saturate(.8f*_e202));let _e208=bey;bey=mix(_e208,.95f,saturate(.85f*bci));let _e214=bey;bey=mix(_e214,.94f,bdv);let _e217=bey;bey=mix(_e217,.55f,.65f*bdw);let _e222=bfa;bfa=max(_e222,.03f*bdw);let _e226=bfa;let _e231=bfc;bfa=_e226*(((1f-(.86f*bdv))*(1f-(.82f*_e231)))*(1f-(.88f*bci)));let _e243=bew;let _e244=bey;let _e245=b_lq(_e243,bdh,bde,_e244);bez=mix(1f,_e245,bdi);}
let _e248=bex;let _e249=bez;bfd=_e248*_e249;let _e252=bew;let bdx=dot(_e252,bde);let _e254=bew;let bdy=dot(_e254,bdh);let bdz=1f-saturate(bdy);let _e259=bey;let _e265=bfb;let bea=((smoothstep(.62f,.94f,_e259)*bbx.cj)*(1f-(.85f*_e265)))*bdi;let beb=(bci*.92f)*bdi;let bec=max(bea,beb);let _e276=bex;let bed=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bee=vec3f(.18f,.24f,.06f);let bef=mix(bed,bee,saturate(bci*1.15f));let beg=mix(.11f,.24f,bci);let beh=bef*((pow(bdz,mix(4.2f,3f,bci))*bec)*beg);if(min(bdx,bdy)>0f){bfe=bca>0f;}else{bfe=false;}
let _e314=bfe;if _e314{let bei=normalize(bde+bdh);let _e317=bew;let bej=saturate(dot(_e317,bei));let _e320=bfa;if(_e320>0f){let bek=1f-saturate(dot(bei,bdh));let bel=((((bek*bek)*bek)*bek)*bek)*smoothstep(0f,.02f,bbz);let _e335=bfa;let bem=mix(_e335,1f,bel)*(1f-((bdi*saturate(-3f*bbx.ci))*.7f));let _e348=bey;let _e349=bey;let ben=max(.08f,_e348*_e349);let beo=1f-((bej*bej)*(1f-(ben*ben)));let bep=ben*ben;let beq=vec2f(bdx,bdy)*sqrt(vec2(bep)+((1f-bep)*vec2f(bdy*bdy,bdx*bdx)));let ber=.5f/max(beq.x+beq.y,.000001f);let bes=((ben*ben)*ber)/(beo*beo);let _e383=bfd;bfd=mix(_e383,vec3(bes),bem);}
if(bec>.001f){let _e391=b_lx(mix(.55f,.72f,bci),bej);let beu=.25f/max((bdx+bdy)-(bdx*bdy),.12f);let bev=(((pow(bdz,mix(3f,2.4f,bci))*_e391)*beu)*bec)*mix(.14f,.26f,bci);let _e410=bfd;bfd=_e410+(bef*bev);}
}
let _e413=bex;let _e414=bfd;let _e415=bey;let _e416=bfa;let _e417=bew;return Bdp(_e413,_e414,_e415,_e416,beh,_e417);}
fn b_bfk(bfg:f32,bfh:f32)->f32{return min(1f,bfg*(2.1f-(1.45f*bfh)));}
fn tree_bark(bfl:vec3f,bfm:vec4f,bfn:vec3f,bfo:vec3f,bfp:vec3f,bfq:mat4x4f,bfr:mat4x4f,bfs:mat4x4f,bft:mat4x4f,bfu:mat4x4f)->mat4x4f{var bgt:vec3f;var bgu:bool;var bgv:bool;let bgf=vec4(0f);u=Bbq(bfq[0],bfq[1],bfq[2],bfq[3],bfr[0],bfr[1],bfr[2],bfr[3],bfs[0],bfs[1],bfs[2],bfs[3],bft[0],bft[1],bft[2],bft[3],bfu[0],bfu[1],bfu[2],bfu[3],vec4f(bfo,1f),vec4f(bfp,0f),vec4(0u),bgf,bgf,bgf,bgf,bgf,bgf,bgf);let bgg=bfm.w;let bgh=normalize(bfm.yz);let bgi=bgh*bgg;let bgj=Bbw(bfn,bfl,vec3f(bfm.x,bgh),vec4f(bgg,bfl.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bgi);let _e57=dpdy(bgi);let _e61=fwidth(bfm.x);let bgk=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_ws(_e66);let _e68=b_wu();let bgl=_e67*_e68;let _e74=u.an.x;let _e78=u.an.x;let _e79=b_ey(bgg,_e78);let _e81=b_xh(bfl,bgj.bt,bgg,_e74,_e79*bgl);let _e83=b_bas(bgj,_e81,bgk,0f);let _e85=dpdx(bfl);let _e86=dpdy(bfl);let _e87=b_bba(_e83.cr,_e85,_e86);bgt=_e83.cm.ch;if b_du{let _e97=u.az.z;if!(_e97>0f){let _e106=u.ba.w;bgv=_e106>0f;}else{bgv=true;}
let _e110=bgv;bgu=_e110;}else{bgu=false;}
let _e112=bgu;if _e112{let _e113=bgt;let _e114=dpdx(bfl);let _e115=dpdy(bfl);let _e118=b_bbt(_e113,bfl,_e114,_e115,_e87.x,_e87.y);bgt=_e118;}
let _e119=bgt;let _e126=u.bb.x;let _e135=u.ax;let _e139=u.as_.w;let _e144=u.an.x;let _e146=b_bff(_e119,bfl,_e83.cn,_e83.cm,_e83.co,_e126,0f,_e83.cp,_e83.ct,_e83.cu,_e83.cv,_e83.cw,_e135,_e139,_e83.cx,_e144,bgi,bfm.x);let bgq=max(-(_e83.cm.ci),0f);let bgr=max(dot(_e146.do_,bfp),0f);let _e159=u.ao.y;let _e160=b_bfk(bgq,bgr);let bgs=1f-(_e159*_e160);return mat4x4f(vec4f(_e146.dj,_e146.dl),vec4f(_e146.do_,_e83.cq),vec4f(_e83.cs*bgs,_e146.dm,0f,0f),bgf);}`;
