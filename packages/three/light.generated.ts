/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;const vec3 t_am=vec3(.86,1.0,.46);vec3 t_an(vec3 ao,float ap){vec3 as=vec3(.5773503);float at=ap*6.2831855;return((ao*cos(at))+(cross(as,ao)*sin(at)))+((as*dot(as,ao))*(1.0-cos(at)));}
float t_au(float av,float aw){if(aw<=.0){return max(av,.0);}
return max(av+aw,.0)/(1.0+aw);}
vec2 t_az(vec4 ba){return(ba.xy-vec2(.5019608))/vec2(.49);}
float t_bc(float bd,vec2 be,float bf){return((1.0+(.36*bd))+(.6*be.x))+((bf*be.y)*1.48);}
float t_bj(float bk,vec2 bl){return(bk-.5)*(bl.y-bl.x);}
float t_bo(float bp,float bq,float br){return mix(bp,bq,smoothstep(.5,2.0,br));}
vec3 t_bv(vec3 bw,float bx,vec3 by){return clamp((bw*bx)+by,vec3(.0),vec3(1.0));}
float t_cc(float cd,float ce){return 1.0-((1.0-cd)*smoothstep(.06,.42,ce));}
float t_ch(float ci,float cj){return smoothstep(.06,.6,ci*(1.0+cj));}
float t_cm(float cn,float co,float cp){float ct=.5+((.5*cp)/(cp+.025));float cu=max(co,.002);return(1.0-smoothstep(ct-cu,ct+cu,cn))*min(1.0,1024.0*cp);}
vec3 t_cv(bool cw,vec3 cx,float cy,float cz,float da){vec3 dg=vec3(1.0,.78,.32);vec3 dh=cx*(vec3(1.0)+(vec3(.75,.12,-.36)*(cz+(.45*da))));return mix(dh,dg*(.08+max(cx.y,cx.x)),(cw?.52:.65)*cy);}
float t_di(float dj,float dk,float dl,float dm,float dn){float dt=clamp(((1.0-(.83*sqrt(dj)))+(.12*dk))+(.16*dl),.24,1.0);float du=min(1.0,(dt*dt)+dm);return sqrt(mix(du,1.0,dn));}
vec3 t_dv(vec4 dw,float dx,float dy,bool dz,float ea){float eg=dx/max(1.0-dx,.001);float eh=dz?1.0:smoothstep(.0,.02,dy);float ei=max(dw.x,max(dw.y,dw.z));float ej=.12*(1.0-ei);vec3 ek=dw.xyz*inversesqrt((ei*ei)+(ej*ej));float el=clamp((dw.x-max(dw.y,dw.z))/max(.06,dw.x),.0,1.0);vec3 em=ek*vec3(1.0,1.0-(.8*el),1.0);return em*(((dw.w*exp(-(eg)))*eh)*(1.0-(.75*clamp(ea,.0,1.0))));}
vec3 t_en(vec3 eo,float ep,float eq,float er,float es){if(ep==.0){return eo;}
float ey=1.0-clamp(eq,.0,1.0);vec3 ez=vec3(.68,.7,.63)+vec3((.21*ey)*ey);return mix(eo,ez,ep*(.8+((.09*er)*(1.0-es))));}
vec3 t_fa(bool fb,float fc,float fd,float fe,float ff,float fg){bool local=false;if(ff>.0){local=!(fb);}else{local=false;}
bool _e12=local;if(_e12){vec3 fn=vec3(.12*fc,.94+(.05*fg),.0);return mix(vec3(.48*fc,mix(fd,1.0,.54),.35*fe),fn,ff);}
return fb?vec3(fc,fd,fe):vec3(.48*fc,mix(fd,1.0,.54),.35*fe);}
float t_fo(float fp){return abs((2.0*fract(fp))-1.0);}
vec2 t_fr(vec2 fs,vec2 ft){float _e9=t_fo((fs.x*3.1)+(ft.y*5.7));float _e17=t_fo((fs.y*4.3)+(ft.x*2.9));return vec2(_e9,_e17);}
vec3 t_fw(vec3 fx,vec2 fy,vec2 fz,vec2 ga,float gb,vec2 gc,float gd,float ge){vec3 col=vec3(.0);float gn=gd*(1.0-clamp(ge,.0,1.0));float go=(clamp(gb,.0,1.0)-.5)*2.0;float gp=mix(fz.x,fz.y,fy.x)+(gn*((.018*((fy.x*2.0)-1.0))+(.013*gc.x)));float gq=max(.42,(1.0+mix(ga.x,ga.y,fy.y))+(gn*(((.46*((fy.y*2.0)-1.0))+(.24*gc.y))+(.16*go))));vec3 gr=vec3(1.0)+(gn*((vec3(.28,.09,-.18)*gc.x)+(vec3(.08,.09,-.05)*go)));vec3 _e76=t_an(fx,gp);col=(_e76*gq)*gr;vec3 _e80=col;float gs=dot(_e80,vec3(.213,.715,.072));float _e95=t_fo((fy.x*3.7)+(fy.y*2.3));float gt=(gn*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(gs))*gt);vec3 _e107=col;return max(_e107,vec3(.0));}
vec2 t_gu(float gv,float gw,vec2 gx,float gy){if(gy<=.001){return vec2(gv,1.0);}
float hd=clamp(gw,.0,1.0);float he=clamp(gv+(gy*(((.5-hd)*.14)+(((gx.x*2.0)-1.0)*.13))),.18,1.0);float hf=clamp(1.0+(gy*(((.5-hd)*.32)+(((gx.y*2.0)-1.0)*.14))),.55,1.45);return vec2(he,hf);}
vec3 t_hg(vec3 hh,vec2 hi,vec2 hj,float hk,float hl){if(hl==.0){return hh;}
float _e11=t_fo(dot(hj,vec2(4.91,7.13)));float hr=(2.0*_e11)-1.0;float hs=(.66*hr)+(.34*((2.0*hk)-1.0));vec2 ht=hi-vec2(hj.x,(hj.y*2.0)-1.0);float hu=.085*(max(.0,1.0-(6.0*dot(ht,ht)))-.12);float hv=dot(hh,vec3(.213,.715,.072));vec3 hw=(hh-vec3(hv))*((.13*((hj.y*2.0)-1.0))+(.05*hr));float hx=(hu+(.24*max(hr,.0)))+(.06*hk);vec3 hy=(vec3(.52,.21,-.15)*hs)+vec3(hx);return clamp(hh+(hl*((hh*hy)+hw)),vec3(.0),vec3(1.0));}
vec3 t_hz(vec3 ia,vec3 ib,vec3 ic,vec2 id,vec2 ie,vec2 if_,vec2 ig,float ih,float ii){float is=(id.x*ie.y)-(ie.x*id.y);if(abs(is)<=1e-12){return ia;}
float it=sign(is)*ih;vec2 iu=(ii>=1.0)?vec2(.0):((if_-vec2(.5019608))*((1.0-ii)/.49));vec2 iv=(iu-ig)*it;vec3 iw=(ib*ie.y)-(ic*id.y);vec3 ix=(ic*id.x)-(ib*ie.x);vec3 iy=iw-(ia*dot(ia,iw));vec3 iz=ix-(ia*dot(ia,ix));vec3 ja=iy*inversesqrt(max(dot(iy,iy),1e-24));vec3 jb=iz*inversesqrt(max(dot(iz,iz),1e-24));return normalize((ia+(iv.x*ja))+(iv.y*jb));}
vec3 t_jc(float jd,float je,vec3 jf,vec3 jg){float jl=clamp(jd,.0,1.0);float jm=clamp(1.0-je,.0,1.0);float jn=.05+((.62*jl)*sqrt(jl));vec3 jo=mix(jf,max(jg,jf),.68);return(jm*jn)*(vec3(.01)+(.36*jo));}
float t_jp(float jq,float jr,float js,float jt){float jy=clamp(1.0-jq,.0,1.0);return max(1.0-((clamp(jr,.0,1.0)*js)*jy),jt);}
vec3 t_jz(vec3 ka,vec3 kb,vec3 kc,vec3 kd,vec3 ke,vec3 kf,float kg){float ko=dot(-(ka),kc);float kp=clamp((ko+.5)/2.25,.0,1.0);float kq=clamp(-(dot(kb,kc)),.0,1.0);float kr=1.0-((.64*kq)*kq);float ks=(kp*.36)/(kr*kr);return kf*((kd*mix(ks,clamp(ko,.0,1.0),kg))+(ke*kg));}
Taa t_kt(float ku,float kv,vec2 kw,float kx){float lc=1.0-ku;float ld=1.0-(kw.y*lc);float le=((1.0-(kw.x*lc))*ld)*kv;float lf=clamp(kx*2.4,.0,1.0);float lg=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,ku)),lf);return Taa(ku,ld,le,lg);}
vec3 t_lh(vec3 li,float lj,vec3 lk){return min(vec3(.88),(.45*li)+(lk*lj));}
Taf t_lo(vec3 lp,vec3 lq,vec3 lr,float ls,float lt){vec3 lz=(lq*(1.0-lt))*(vec3(.07)+lr);vec3 ma=lp*((.5*ls)+(.5*lt));return Taf((lq*lt)+lz,ma+lz,lt);}
vec3 t_mb(Taa mc,Taf md,vec3 me,vec3 mf,float mg,float mh,float mi){vec3 mq=((md.ah*(1.0-mc.ad))*(.5-(.5*mg)))*(.76+(.24*mc.ab));vec3 mr=mf*(((mh*(.28+(1.1*mi)))*(1.0-(.5*mg)))*mc.ad);return(((me*mc.ad)+mr)*mc.ae)+mq;}
vec3 t_ms(Taa mt,vec3 mu,vec3 mv,vec3 mw){float nb=(1.0-mt.ab)*(1.0-mt.ab);vec3 _e13=t_jc(mt.ab,mt.ad,mv,mw);return mu*(_e13+(((1.0-mt.ad)*nb)*(vec3(.066)+(.68*mv))));}
vec3 t_nc(vec3 nd,vec3 ne,float nf,vec3 ng,vec3 nh,float ni,vec3 nj,float nk){vec3 nt=ne*ni;vec3 nu=nh*(nt+(.5*ng));float nv=nk+(((1.0-nk)*smoothstep(.0,.04,nk))/21.0);return mix(nj*(nd+nu),nd+(.5*((ne*nf)+nt)),nv);}
float t_nw(Taa nx){return mix(.28*nx.ac,1.0,nx.ad);}
float t_nz(float oa,float ob){float _e4=t_jp(oa,ob,1.72,.1);return 1.0-_e4;}
float t_oe(float of,float og){float _e4=t_jp(of,og,1.65,.12);return _e4;}
vec3 t_oj(float ok,float ol,vec3 om,vec3 on,vec3 oo,float op){float ow=.5+(.5*ok);float ox=1.0-(ol*mix(.45,1.0,ow));vec3 oy=mix(on,oo,.35+(.48*ow));float oz=1.0-(.5*ol);vec3 pa=((oy*vec3(.24,.17,.12))*(1.0-op))*oz;return(om*(.72*ox))+pa;}
float t_pb(float pc,float pd,float pe,float pf){float pk=.5*max(max(pf,pe*min(.21,pd)),1e-6);float pl=max(pc-pk,.0);float pm=min(pc+pk,1.0);return max(min(pm,pd)-pl,.0)/max(pm-pl,1e-12);}
vec3 t_pn(vec3 po,vec2 pp,vec2 pq,float pr,float ps){vec2 _e5=t_fr(pq,pq);vec3 _e8=t_hg(po,pp,_e5,1.0-ps,pr);return _e8;}
vec3 tree_pigment(float py,bool pz,vec3 qa,vec3 qb,vec3 qc,vec3 qd,vec4 qe,float qf,float qg,vec2 qh,vec4 qi,float qj,float qk){vec3 face=vec3(.0);vec3 _e17=t_pn(pz?qa:qb,vec2(.5,.0),qh,qj,qk);face=_e17;if(py<.75){float _e29=t_pb(qf,qe.w,(qf>.0)?1.0:.0,qg);face=mix(pz?qc:qd,qe.xyz,_e29);}
vec3 _e31=face;vec3 _e42=t_fw(_e31,qh,qi.xy,qi.zw,.5,vec2(.0),(py<.75)?.0:qj,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool qz,vec2 ra,vec4 rb,vec4 rc,vec3 rd,vec3 re,vec3 rf,vec3 rg,vec3 rh,vec2 ri,vec4 rj,vec4 rk,vec4 rl,float rm,vec2 rn,float ro){vec3 pigment=vec3(.0);vec3 coat=vec3(.0);bool local_1=false;vec3 sf=dFdx(re);vec3 sg=dFdy(re);vec2 sh=dFdx(ra);vec2 si=dFdy(ra);vec2 sj=abs(sh)+abs(si);float sk=((sj.x+sj.y)==.0)?1.0:max(sj.x,sj.y);float _e34=t_ch(sk,rc.w);float sm=clamp(abs(dot(rd,rf)),.0,1.0);vec2 _e38=t_az(rc);float _e41=t_bc(rb.z,_e38,rk.x);float _e44=t_bj(ri.x,rj.zw);vec3 _e49=t_cv(qz,qz?rg:rh,rb.z,_e44,_e41-1.0);pigment=_e49;vec3 _e51=pigment;vec3 _e53=t_pn(_e51,ra,ri,rl.w,ro);pigment=_e53;float _e58=t_di(rk.y,rb.z,_e38.x,rc.w,_e34);vec2 _e61=t_fr(ri,ri);vec2 _e63=t_gu(_e58,1.0-ro,_e61,rl.w);float sq=_e63.x;vec3 _e69=t_fa(qz,rn.x,sq,rn.y,.0,.0);coat=_e69;if(rk.z>.0){local_1=!(qz);}else{local_1=false;}
bool _e78=local_1;if(_e78){vec3 _e79=pigment;vec3 _e82=t_en(_e79,rk.z,sm,_e38.y,_e34);pigment=_e82;vec3 _e91=t_fa(false,rn.x,sq,rn.y,rk.z,_e38.y*(1.0-_e34));coat=_e91;}
vec3 _e92=pigment;vec3 _e100=t_fw(_e92,ri,rj.xy,rj.zw,.5,vec2(.0),rl.w,.0);float _e103=fwidth(rc.z);float _e105=t_cm(rc.z,_e103,rk.w);float _e106=t_bo(_e105,rm,sk);vec3 _e109=t_bv(_e100,_e41,_e106*rl.xyz);float _e110=t_cc(_e34,sm);vec3 _e117=t_hz(rd,sf,sg,sh,si,rb.xy,vec2(.0),qz?1.0:-1.0,_e110);float _e119=coat.y;float _e122=coat.x;float _e125=coat.z;return mat4x4(vec4(_e109,_e119),vec4(_e117,_e122),vec4(_e125),vec4(.0));}
vec3 tree_tissue(float sw,vec4 sx,vec4 sy,float sz){if(sw<.25){return vec3(.0);}
bool te=sw<.75;vec3 _e16=t_dv(te?sy:sx,sz/(1.0+sz),1.0,te,.0);return _e16;}
vec3 tree_through(float tf,vec3 tg,vec3 th,vec3 ti,vec3 tj,vec3 tk,float tl,float tm){if(tf<.25){return vec3(.0);}
float tv=dot(ti,tk);float _e13=t_au(tv,tl);vec3 _e21=t_jz(ti,tj,tk,vec3(1.0),vec3(.0),th,tm);return(tg*(_e13-clamp(tv,.0,1.0)))+_e21;}
Taa tree_shade(float tw,vec4 tx){float ua=1.0-tw;float _e5=t_oe(ua,tx.z);Taa _e8=t_kt(ua,_e5,tx.xy,tx.z);return _e8;}
vec3 tree_ambient(float ub,float uc,float ud,vec3 ue,vec3 uf,vec3 ug,vec4 uh,float ui,float uj,vec3 uk,vec3 ul,vec3 um,vec3 un,float uo){if(ub<.25){float _e19=t_nz(1.0-uc,uh.x);vec3 _e21=t_oj(ud,_e19,uk,um,un*ug,uo);return ue*_e21;}
Taa _e23=tree_shade(uc,uh);vec3 ve=ul*_e23.ae;vec3 _e31=t_lh(ug,uh.w,(ub<.75)?ug:t_am);Taf _e34=t_lo(um,ve,_e31,_e23.ac,_e23.ad);vec3 _e37=t_mb(_e23,_e34,uk,ve,ud,uh.w,.0);vec3 _e38=t_ms(_e23,ve,_e31,uf);vec3 vh=_e37+_e38;vec3 vi=mix(_e34.ag,_e34.ah,.5+(.5*ud));vec3 _e53=t_nc(um,ve,1.0,un,_e31,_e23.ad,ue,uj);return((ue*vh)+((uf*vi)*ui))+_e53;}
float tree_reflected(float vj,float vk,vec4 vl,float vm){if(vj<.25){float _e9=t_nz(1.0-vk,vl.x);return 1.0-_e9;}
Taa _e12=tree_shade(vk,vl);float _e13=t_nw(_e12);return(_e13*vm)/.04;}`;
export const LIGHT_WGSL = `struct Taa{ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{ag:vec3f,
ah:vec3f,
ai:f32,
}
const t_aj:f32=1040f;const t_ak:f32=-1048f;const t_al:f32=.8f;const t_am:vec3f=vec3f(.86f,1f,.46f);fn t_an(ao:vec3f,ap:f32)->vec3f{let as_=vec3(.5773503f);let at=ap*6.2831855f;return((ao*cos(at))+(cross(as_,ao)*sin(at)))+((as_*dot(as_,ao))*(1f-cos(at)));}
fn t_au(av:f32,aw:f32)->f32{if(aw<=0f){return max(av,0f);}
return max(av+aw,0f)/(1f+aw);}
fn t_az(ba:vec4f)->vec2f{return(ba.xy-vec2(.5019608f))/vec2(.49f);}
fn t_bc(bd:f32,be:vec2f,bf:f32)->f32{return((1f+(.36f*bd))+(.6f*be.x))+((bf*be.y)*1.48f);}
fn t_bj(bk:f32,bl:vec2f)->f32{return(bk-.5f)*(bl.y-bl.x);}
fn t_bo(bp:f32,bq:f32,br:f32)->f32{return mix(bp,bq,smoothstep(.5f,2f,br));}
fn t_bv(bw:vec3f,bx:f32,by:vec3f)->vec3f{return clamp((bw*bx)+by,vec3(0f),vec3(1f));}
fn t_cc(cd:f32,ce:f32)->f32{return 1f-((1f-cd)*smoothstep(.06f,.42f,ce));}
fn t_ch(ci:f32,cj:f32)->f32{return smoothstep(.06f,.6f,ci*(1f+cj));}
fn t_cm(cn:f32,co:f32,cp:f32)->f32{let ct=.5f+((.5f*cp)/(cp+.025f));let cu=max(co,.002f);return(1f-smoothstep(ct-cu,ct+cu,cn))*min(1f,1024f*cp);}
fn t_cv(cw:bool,cx:vec3f,cy:f32,cz:f32,da:f32)->vec3f{let dg=vec3f(1f,.78f,.32f);let dh=cx*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(cz+(.45f*da))));return mix(dh,dg*(.08f+max(cx.y,cx.x)),select(.65f,.52f,cw)*cy);}
fn t_di(dj:f32,dk:f32,dl:f32,dm:f32,dn:f32)->f32{let dt=clamp(((1f-(.83f*sqrt(dj)))+(.12f*dk))+(.16f*dl),.24f,1f);let du=min(1f,(dt*dt)+dm);return sqrt(mix(du,1f,dn));}
fn t_dv(dw:vec4f,dx:f32,dy:f32,dz:bool,ea:f32)->vec3f{let eg=dx/max(1f-dx,.001f);let eh=select(smoothstep(0f,.02f,dy),1f,dz);let ei=max(dw.x,max(dw.y,dw.z));let ej=.12f*(1f-ei);let ek=dw.xyz*inverseSqrt((ei*ei)+(ej*ej));let el=saturate((dw.x-max(dw.y,dw.z))/max(.06f,dw.x));let em=ek*vec3f(1f,1f-(.8f*el),1f);return em*(((dw.w*exp(-(eg)))*eh)*(1f-(.75f*saturate(ea))));}
fn t_en(eo:vec3f,ep:f32,eq:f32,er:f32,es:f32)->vec3f{if(ep==0f){return eo;}
let ey=1f-saturate(eq);let ez=vec3f(.68f,.7f,.63f)+vec3((.21f*ey)*ey);return mix(eo,ez,ep*(.8f+((.09f*er)*(1f-es))));}
fn t_fa(fb:bool,fc:f32,fd:f32,fe:f32,ff:f32,fg:f32)->vec3f{var local:bool;if(ff>0f){local=!(fb);}else{local=false;}
let _e12=local;if _e12{let fn_=vec3f(.12f*fc,.94f+(.05f*fg),0f);return mix(vec3f(.48f*fc,mix(fd,1f,.54f),.35f*fe),fn_,ff);}
return select(vec3f(.48f*fc,mix(fd,1f,.54f),.35f*fe),vec3f(fc,fd,fe),fb);}
fn t_fo(fp:f32)->f32{return abs((2f*fract(fp))-1f);}
fn t_fr(fs:vec2f,ft:vec2f)->vec2f{let _e9=t_fo((fs.x*3.1f)+(ft.y*5.7f));let _e17=t_fo((fs.y*4.3f)+(ft.x*2.9f));return vec2f(_e9,_e17);}
fn t_fw(fx:vec3f,fy:vec2f,fz:vec2f,ga:vec2f,gb:f32,gc:vec2f,gd:f32,ge:f32)->vec3f{var col:vec3f;let gn=gd*(1f-saturate(ge));let go=(clamp(gb,0f,1f)-.5f)*2f;let gp=mix(fz.x,fz.y,fy.x)+(gn*((.018f*((fy.x*2f)-1f))+(.013f*gc.x)));let gq=max(.42f,(1f+mix(ga.x,ga.y,fy.y))+(gn*(((.46f*((fy.y*2f)-1f))+(.24f*gc.y))+(.16f*go))));let gr=vec3(1f)+(gn*((vec3f(.28f,.09f,-.18f)*gc.x)+(vec3f(.08f,.09f,-.05f)*go)));let _e76=t_an(fx,gp);col=(_e76*gq)*gr;let _e80=col;let gs=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_fo((fy.x*3.7f)+(fy.y*2.3f));let gt=(gn*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(gs))*gt);let _e107=col;return max(_e107,vec3(0f));}
fn t_gu(gv:f32,gw:f32,gx:vec2f,gy:f32)->vec2f{if(gy<=.001f){return vec2f(gv,1f);}
let hd=clamp(gw,0f,1f);let he=clamp(gv+(gy*(((.5f-hd)*.14f)+(((gx.x*2f)-1f)*.13f))),.18f,1f);let hf=clamp(1f+(gy*(((.5f-hd)*.32f)+(((gx.y*2f)-1f)*.14f))),.55f,1.45f);return vec2f(he,hf);}
fn t_hg(hh:vec3f,hi:vec2f,hj:vec2f,hk:f32,hl:f32)->vec3f{if(hl==0f){return hh;}
let _e11=t_fo(dot(hj,vec2f(4.91f,7.13f)));let hr=(2f*_e11)-1f;let hs=(.66f*hr)+(.34f*((2f*hk)-1f));let ht=hi-vec2f(hj.x,(hj.y*2f)-1f);let hu=.085f*(max(0f,1f-(6f*dot(ht,ht)))-.12f);let hv=dot(hh,vec3f(.213f,.715f,.072f));let hw=(hh-vec3(hv))*((.13f*((hj.y*2f)-1f))+(.05f*hr));let hx=(hu+(.24f*max(hr,0f)))+(.06f*hk);let hy=(vec3f(.52f,.21f,-.15f)*hs)+vec3(hx);return saturate(hh+(hl*((hh*hy)+hw)));}
fn t_hz(ia:vec3f,ib:vec3f,ic:vec3f,id:vec2f,ie:vec2f,if_:vec2f,ig:vec2f,ih:f32,ii:f32)->vec3f{let is=(id.x*ie.y)-(ie.x*id.y);if(abs(is)<=.000000000001f){return ia;}
let it=sign(is)*ih;let iu=select((if_-vec2(.5019608f))*((1f-ii)/.49f),vec2(0f),ii>=1f);let iv=(iu-ig)*it;let iw=(ib*ie.y)-(ic*id.y);let ix=(ic*id.x)-(ib*ie.x);let iy=iw-(ia*dot(ia,iw));let iz=ix-(ia*dot(ia,ix));let ja=iy*inverseSqrt(max(dot(iy,iy),.000000000000000000000001f));let jb=iz*inverseSqrt(max(dot(iz,iz),.000000000000000000000001f));return normalize((ia+(iv.x*ja))+(iv.y*jb));}
fn t_jc(jd:f32,je:f32,jf:vec3f,jg:vec3f)->vec3f{let jl=clamp(jd,0f,1f);let jm=clamp(1f-je,0f,1f);let jn=.05f+((.62f*jl)*sqrt(jl));let jo=mix(jf,max(jg,jf),.68f);return(jm*jn)*(vec3(.01f)+(.36f*jo));}
fn t_jp(jq:f32,jr:f32,js:f32,jt:f32)->f32{let jy=clamp(1f-jq,0f,1f);return max(1f-((clamp(jr,0f,1f)*js)*jy),jt);}
fn t_jz(ka:vec3f,kb:vec3f,kc:vec3f,kd:vec3f,ke:vec3f,kf:vec3f,kg:f32)->vec3f{let ko=dot(-(ka),kc);let kp=saturate((ko+.5f)/2.25f);let kq=saturate(-(dot(kb,kc)));let kr=1f-((.64f*kq)*kq);let ks=(kp*.36f)/(kr*kr);return kf*((kd*mix(ks,saturate(ko),kg))+(ke*kg));}
fn t_kt(ku:f32,kv:f32,kw:vec2f,kx:f32)->Taa{let lc=1f-ku;let ld=1f-(kw.y*lc);let le=((1f-(kw.x*lc))*ld)*kv;let lf=clamp(kx*2.4f,0f,1f);let lg=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,ku)),lf);return Taa(ku,ld,le,lg);}
fn t_lh(li:vec3f,lj:f32,lk:vec3f)->vec3f{return min(vec3(.88f),(.45f*li)+(lk*lj));}
fn t_lo(lp:vec3f,lq:vec3f,lr:vec3f,ls:f32,lt:f32)->Taf{let lz=(lq*(1f-lt))*(vec3(.07f)+lr);let ma=lp*((.5f*ls)+(.5f*lt));return Taf((lq*lt)+lz,ma+lz,lt);}
fn t_mb(mc:Taa,md:Taf,me:vec3f,mf:vec3f,mg:f32,mh:f32,mi:f32)->vec3f{let mq=((md.ah*(1f-mc.ad))*(.5f-(.5f*mg)))*(.76f+(.24f*mc.ab));let mr=mf*(((mh*(.28f+(1.1f*mi)))*(1f-(.5f*mg)))*mc.ad);return(((me*mc.ad)+mr)*mc.ae)+mq;}
fn t_ms(mt:Taa,mu:vec3f,mv:vec3f,mw:vec3f)->vec3f{let nb=(1f-mt.ab)*(1f-mt.ab);let _e13=t_jc(mt.ab,mt.ad,mv,mw);return mu*(_e13+(((1f-mt.ad)*nb)*(vec3(.066f)+(.68f*mv))));}
fn t_nc(nd:vec3f,ne:vec3f,nf:f32,ng:vec3f,nh:vec3f,ni:f32,nj:vec3f,nk:f32)->vec3f{let nt=ne*ni;let nu=nh*(nt+(.5f*ng));let nv=nk+(((1f-nk)*smoothstep(0f,.04f,nk))/21f);return mix(nj*(nd+nu),nd+(.5f*((ne*nf)+nt)),nv);}
fn t_nw(nx:Taa)->f32{return mix(.28f*nx.ac,1f,nx.ad);}
fn t_nz(oa:f32,ob:f32)->f32{let _e4=t_jp(oa,ob,1.72f,.1f);return 1f-_e4;}
fn t_oe(of_:f32,og:f32)->f32{let _e4=t_jp(of_,og,1.65f,.12f);return _e4;}
fn t_oj(ok:f32,ol:f32,om:vec3f,on:vec3f,oo:vec3f,op:f32)->vec3f{let ow=.5f+(.5f*ok);let ox=1f-(ol*mix(.45f,1f,ow));let oy=mix(on,oo,.35f+(.48f*ow));let oz=1f-(.5f*ol);let pa=((oy*vec3f(.24f,.17f,.12f))*(1f-op))*oz;return(om*(.72f*ox))+pa;}
fn t_pb(pc:f32,pd:f32,pe:f32,pf:f32)->f32{let pk=.5f*max(max(pf,pe*min(.21f,pd)),.000001f);let pl=max(pc-pk,0f);let pm=min(pc+pk,1f);return max(min(pm,pd)-pl,0f)/max(pm-pl,.000000000001f);}
fn t_pn(po:vec3f,pp:vec2f,pq:vec2f,pr:f32,ps:f32)->vec3f{let _e5=t_fr(pq,pq);let _e8=t_hg(po,pp,_e5,1f-ps,pr);return _e8;}
fn tree_pigment(py:f32,pz:bool,qa:vec3f,qb:vec3f,qc:vec3f,qd:vec3f,qe:vec4f,qf:f32,qg:f32,qh:vec2f,qi:vec4f,qj:f32,qk:f32)->vec3f{var face:vec3f;let _e17=t_pn(select(qb,qa,pz),vec2f(.5f,0f),qh,qj,qk);face=_e17;if(py<.75f){let _e29=t_pb(qf,qe.w,select(0f,1f,qf>0f),qg);face=mix(select(qd,qc,pz),qe.xyz,_e29);}
let _e31=face;let _e42=t_fw(_e31,qh,qi.xy,qi.zw,.5f,vec2(0f),select(qj,0f,py<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(qz:bool,ra:vec2f,rb:vec4f,rc:vec4f,rd:vec3f,re:vec3f,rf:vec3f,rg:vec3f,rh:vec3f,ri:vec2f,rj:vec4f,rk:vec4f,rl:vec4f,rm:f32,rn:vec2f,ro:f32)->mat4x4f{var pigment:vec3f;var coat:vec3f;var local_1:bool;let sf=dpdx(re);let sg=dpdy(re);let sh=dpdx(ra);let si=dpdy(ra);let sj=abs(sh)+abs(si);let sk=select(max(sj.x,sj.y),1f,(sj.x+sj.y)==0f);let _e34=t_ch(sk,rc.w);let sm=saturate(abs(dot(rd,rf)));let _e38=t_az(rc);let _e41=t_bc(rb.z,_e38,rk.x);let _e44=t_bj(ri.x,rj.zw);let _e49=t_cv(qz,select(rh,rg,qz),rb.z,_e44,_e41-1f);pigment=_e49;let _e51=pigment;let _e53=t_pn(_e51,ra,ri,rl.w,ro);pigment=_e53;let _e58=t_di(rk.y,rb.z,_e38.x,rc.w,_e34);let _e61=t_fr(ri,ri);let _e63=t_gu(_e58,1f-ro,_e61,rl.w);let sq=_e63.x;let _e69=t_fa(qz,rn.x,sq,rn.y,0f,0f);coat=_e69;if(rk.z>0f){local_1=!(qz);}else{local_1=false;}
let _e78=local_1;if _e78{let _e79=pigment;let _e82=t_en(_e79,rk.z,sm,_e38.y,_e34);pigment=_e82;let _e91=t_fa(false,rn.x,sq,rn.y,rk.z,_e38.y*(1f-_e34));coat=_e91;}
let _e92=pigment;let _e100=t_fw(_e92,ri,rj.xy,rj.zw,.5f,vec2(0f),rl.w,0f);let _e103=fwidth(rc.z);let _e105=t_cm(rc.z,_e103,rk.w);let _e106=t_bo(_e105,rm,sk);let _e109=t_bv(_e100,_e41,_e106*rl.xyz);let _e110=t_cc(_e34,sm);let _e117=t_hz(rd,sf,sg,sh,si,rb.xy,vec2(0f),select(-1f,1f,qz),_e110);let _e119=coat.y;let _e122=coat.x;let _e125=coat.z;return mat4x4f(vec4f(_e109,_e119),vec4f(_e117,_e122),vec4(_e125),vec4(0f));}
fn tree_tissue(sw:f32,sx:vec4f,sy:vec4f,sz:f32)->vec3f{if(sw<.25f){return vec3(0f);}
let te=sw<.75f;let _e16=t_dv(select(sx,sy,te),sz/(1f+sz),1f,te,0f);return _e16;}
fn tree_through(tf:f32,tg:vec3f,th:vec3f,ti:vec3f,tj:vec3f,tk:vec3f,tl:f32,tm:f32)->vec3f{if(tf<.25f){return vec3(0f);}
let tv=dot(ti,tk);let _e13=t_au(tv,tl);let _e21=t_jz(ti,tj,tk,vec3(1f),vec3(0f),th,tm);return(tg*(_e13-saturate(tv)))+_e21;}
fn tree_shade(tw:f32,tx:vec4f)->Taa{let ua=1f-tw;let _e5=t_oe(ua,tx.z);let _e8=t_kt(ua,_e5,tx.xy,tx.z);return _e8;}
fn tree_ambient(ub:f32,uc:f32,ud:f32,ue:vec3f,uf:vec3f,ug:vec3f,uh:vec4f,ui:f32,uj:f32,uk:vec3f,ul:vec3f,um:vec3f,un:vec3f,uo:f32)->vec3f{if(ub<.25f){let _e19=t_nz(1f-uc,uh.x);let _e21=t_oj(ud,_e19,uk,um,un*ug,uo);return ue*_e21;}
let _e23=tree_shade(uc,uh);let ve=ul*_e23.ae;let _e31=t_lh(ug,uh.w,select(t_am,ug,ub<.75f));let _e34=t_lo(um,ve,_e31,_e23.ac,_e23.ad);let _e37=t_mb(_e23,_e34,uk,ve,ud,uh.w,0f);let _e38=t_ms(_e23,ve,_e31,uf);let vh=_e37+_e38;let vi=mix(_e34.ag,_e34.ah,.5f+(.5f*ud));let _e53=t_nc(um,ve,1f,un,_e31,_e23.ad,ue,uj);return((ue*vh)+((uf*vi)*ui))+_e53;}
fn tree_reflected(vj:f32,vk:f32,vl:vec4f,vm:f32)->f32{if(vj<.25f){let _e9=t_nz(1f-vk,vl.x);return 1f-_e9;}
let _e12=tree_shade(vk,vl);let _e13=t_nw(_e12);return(_e13*vm)/.04f;}`;
