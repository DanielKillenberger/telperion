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
vec3 t_jc(vec3 jd,vec3 je,float jf,vec3 jg,vec3 jh,vec2 ji,vec2 jj){bool local_1=false;float jr=(ji.x*jj.y)-(jj.x*ji.y);vec3 js=((jg*jj.y)-(jh*ji.y))*sign(jr);vec3 jt=((jh*ji.x)-(jg*jj.x))*sign(jr);vec3 ju=cross(js,je);vec3 jv=cross(ju,js);if(!(dot(ju,ju)<=1e-24)){local_1=dot(jv,jv)<=1e-30;}else{local_1=true;}
bool _e40=local_1;if(_e40){return jd;}
float jw=clamp(t_al*jf,-1.0,1.0)*((dot(ju,jt)>=.0)?1.0:-1.0);return(normalize(ju)*jw)+(normalize(jv)*sqrt(1.0-(jw*jw)));}
vec3 t_jx(float jy,float jz,vec3 ka,vec3 kb){float kg=clamp(jy,.0,1.0);float kh=clamp(1.0-jz,.0,1.0);float ki=.05+((.62*kg)*sqrt(kg));vec3 kj=mix(ka,max(kb,ka),.68);return(kh*ki)*(vec3(.01)+(.36*kj));}
float t_kk(float kl,float km,float kn,float ko){float kt=clamp(1.0-kl,.0,1.0);return max(1.0-((clamp(km,.0,1.0)*kn)*kt),ko);}
vec3 t_ku(vec3 kv,vec3 kw,vec3 kx,vec3 ky,vec3 kz,vec3 la,float lb){float lj=dot(-(kv),kx);float lk=clamp((lj+.5)/2.25,.0,1.0);float ll=clamp(-(dot(kw,kx)),.0,1.0);float lm=1.0-((.64*ll)*ll);float ln=(lk*.36)/(lm*lm);return la*((ky*mix(ln,clamp(lj,.0,1.0),lb))+(kz*lb));}
Taa t_lo(float lp,float lq,vec2 lr,float ls){float lx=1.0-lp;float ly=1.0-(lr.y*lx);float lz=((1.0-(lr.x*lx))*ly)*lq;float ma=clamp(ls*2.4,.0,1.0);float mb=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,lp)),ma);return Taa(lp,ly,lz,mb);}
vec3 t_mc(vec3 md,float me,vec3 mf){return min(vec3(.88),(.45*md)+(mf*me));}
Taf t_mj(vec3 mk,vec3 ml,vec3 mm,float mn,float mo){vec3 mu=(ml*(1.0-mo))*(vec3(.07)+mm);vec3 mv=mk*((.5*mn)+(.5*mo));return Taf((ml*mo)+mu,mv+mu,mo);}
vec3 t_mw(Taa mx,Taf my,vec3 mz,vec3 na,float nb,float nc,float nd){vec3 nl=((my.ah*(1.0-mx.ad))*(.5-(.5*nb)))*(.76+(.24*mx.ab));vec3 nm=na*(((nc*(.28+(1.1*nd)))*(1.0-(.5*nb)))*mx.ad);return(((mz*mx.ad)+nm)*mx.ae)+nl;}
vec3 t_nn(Taa no,vec3 np,vec3 nq,vec3 nr){float nw=(1.0-no.ab)*(1.0-no.ab);vec3 _e13=t_jx(no.ab,no.ad,nq,nr);return np*(_e13+(((1.0-no.ad)*nw)*(vec3(.066)+(.68*nq))));}
vec3 t_nx(vec3 ny,vec3 nz,float oa,vec3 ob,vec3 oc,float od,vec3 oe,float of){vec3 oo=nz*od;vec3 op=oc*(oo+(.5*ob));float oq=of+(((1.0-of)*smoothstep(.0,.04,of))/21.0);return mix(oe*(ny+op),ny+(.5*((nz*oa)+oo)),oq);}
float t_or(Taa os){return mix(.28*os.ac,1.0,os.ad);}
float t_ou(float ov,float ow){float _e4=t_kk(ov,ow,1.72,.1);return 1.0-_e4;}
float t_oz(float pa,float pb){float _e4=t_kk(pa,pb,1.65,.12);return _e4;}
vec3 t_pe(float pf,float pg,vec3 ph,vec3 pi,vec3 pj,float pk){float pr=.5+(.5*pf);float ps=1.0-(pg*mix(.45,1.0,pr));vec3 pt=mix(pi,pj,.35+(.48*pr));float pu=1.0-(.5*pg);vec3 pv=((pt*vec3(.24,.17,.12))*(1.0-pk))*pu;return(ph*(.72*ps))+pv;}
float t_pw(float px,float py,float pz,float qa){float qf=.5*max(max(qa,pz*min(.21,py)),1e-6);float qg=max(px-qf,.0);float qh=min(px+qf,1.0);return max(min(qh,py)-qg,.0)/max(qh-qg,1e-12);}
vec3 t_qi(vec3 qj,vec2 qk,vec2 ql,float qm,float qn){vec2 _e5=t_fr(ql,ql);vec3 _e8=t_hg(qj,qk,_e5,1.0-qn,qm);return _e8;}
vec3 tree_pigment(float qt,bool qu,vec3 qv,vec3 qw,vec3 qx,vec3 qy,vec4 qz,float ra,float rb,vec2 rc,vec4 rd,float re,float rf){vec3 face=vec3(.0);vec3 _e17=t_qi(qu?qv:qw,vec2(.5,.0),rc,re,rf);face=_e17;if(qt<.75){float _e29=t_pw(ra,qz.w,(ra>.0)?1.0:.0,rb);face=mix(qu?qx:qy,qz.xyz,_e29);}
vec3 _e31=face;vec3 _e42=t_fw(_e31,rc,rd.xy,rd.zw,.5,vec2(.0),(qt<.75)?.0:re,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool ru,vec2 rv,vec4 rw,vec4 rx,vec3 ry,vec3 rz,vec3 sa,vec3 sb,vec3 sc,vec2 sd,vec4 se,vec4 sf,vec4 sg,float sh,vec2 si,float sj){vec3 pigment=vec3(.0);vec3 coat=vec3(.0);bool local_2=false;vec3 ta=dFdx(rz);vec3 tb=dFdy(rz);vec2 tc=dFdx(rv);vec2 td=dFdy(rv);vec2 te=abs(tc)+abs(td);float tf=((te.x+te.y)==.0)?1.0:max(te.x,te.y);float _e34=t_ch(tf,rx.w);float th=clamp(abs(dot(ry,sa)),.0,1.0);vec2 _e38=t_az(rx);float _e41=t_bc(rw.z,_e38,sf.x);float _e44=t_bj(sd.x,se.zw);vec3 _e49=t_cv(ru,ru?sb:sc,rw.z,_e44,_e41-1.0);pigment=_e49;vec3 _e51=pigment;vec3 _e53=t_qi(_e51,rv,sd,sg.w,sj);pigment=_e53;float _e58=t_di(sf.y,rw.z,_e38.x,rx.w,_e34);vec2 _e61=t_fr(sd,sd);vec2 _e63=t_gu(_e58,1.0-sj,_e61,sg.w);float tl=_e63.x;vec3 _e69=t_fa(ru,si.x,tl,si.y,.0,.0);coat=_e69;if(sf.z>.0){local_2=!(ru);}else{local_2=false;}
bool _e78=local_2;if(_e78){vec3 _e79=pigment;vec3 _e82=t_en(_e79,sf.z,th,_e38.y,_e34);pigment=_e82;vec3 _e91=t_fa(false,si.x,tl,si.y,sf.z,_e38.y*(1.0-_e34));coat=_e91;}
vec3 _e92=pigment;vec3 _e100=t_fw(_e92,sd,se.xy,se.zw,.5,vec2(.0),sg.w,.0);float _e103=fwidth(rx.z);float _e105=t_cm(rx.z,_e103,sf.w);float _e106=t_bo(_e105,sh,tf);vec3 _e109=t_bv(_e100,_e41,_e106*sg.xyz);float _e110=t_cc(_e34,th);vec3 _e117=t_hz(ry,ta,tb,tc,td,rw.xy,vec2(.0),ru?1.0:-1.0,_e110);float _e119=coat.y;float _e122=coat.x;float _e125=coat.z;return mat4x4(vec4(_e109,_e119),vec4(_e117,_e122),vec4(_e125),vec4(.0));}
vec3 tree_round(vec3 tr,vec3 ts,vec3 tt,vec2 tu){vec3 _e5=dFdx(ts);vec3 _e6=dFdy(ts);vec2 _e7=dFdx(tu);vec2 _e8=dFdy(tu);vec3 _e9=t_jc(tr,tt,tu.y,_e5,_e6,_e7,_e8);return _e9;}
vec3 tree_tissue(float tz,vec4 ua,vec4 ub,float uc){if(tz<.25){return vec3(.0);}
bool uh=tz<.75;vec3 _e16=t_dv(uh?ub:ua,uc/(1.0+uc),1.0,uh,.0);return _e16;}
vec3 tree_through(float ui,vec3 uj,vec3 uk,vec3 ul,vec3 um,vec3 un,float uo,float up){if(ui<.25){return vec3(.0);}
float uy=dot(ul,un);float _e13=t_au(uy,uo);vec3 _e21=t_ku(ul,um,un,vec3(1.0),vec3(.0),uk,up);return(uj*(_e13-clamp(uy,.0,1.0)))+_e21;}
Taa tree_shade(float uz,vec4 va){float vd=1.0-uz;float _e5=t_oz(vd,va.z);Taa _e8=t_lo(vd,_e5,va.xy,va.z);return _e8;}
vec3 tree_ambient(float ve,float vf,float vg,vec3 vh,vec3 vi,vec3 vj,vec4 vk,float vl,float vm,vec3 vn,vec3 vo,vec3 vp,vec3 vq,float vr){if(ve<.25){float _e19=t_ou(1.0-vf,vk.x);vec3 _e21=t_pe(vg,_e19,vn,vp,vq*vj,vr);return vh*_e21;}
Taa _e23=tree_shade(vf,vk);vec3 wh=vo*_e23.ae;vec3 _e31=t_mc(vj,vk.w,(ve<.75)?vj:t_am);Taf _e34=t_mj(vp,wh,_e31,_e23.ac,_e23.ad);vec3 _e37=t_mw(_e23,_e34,vn,wh,vg,vk.w,.0);vec3 _e38=t_nn(_e23,wh,_e31,vi);vec3 wk=_e37+_e38;vec3 wl=mix(_e34.ag,_e34.ah,.5+(.5*vg));vec3 _e53=t_nx(vp,wh,1.0,vq,_e31,_e23.ad,vh,vm);return((vh*wk)+((vi*wl)*vl))+_e53;}
float tree_reflected(float wm,float wn,vec4 wo,float wp){if(wm<.25){float _e9=t_ou(1.0-wn,wo.x);return 1.0-_e9;}
Taa _e12=tree_shade(wn,wo);float _e13=t_or(_e12);return(_e13*wp)/.04;}`;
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
fn t_jc(jd:vec3f,je:vec3f,jf:f32,jg:vec3f,jh:vec3f,ji:vec2f,jj:vec2f)->vec3f{var local_1:bool;let jr=(ji.x*jj.y)-(jj.x*ji.y);let js=((jg*jj.y)-(jh*ji.y))*sign(jr);let jt=((jh*ji.x)-(jg*jj.x))*sign(jr);let ju=cross(js,je);let jv=cross(ju,js);if!(dot(ju,ju)<=.000000000000000000000001f){local_1=dot(jv,jv)<=.000000000000000000000000000001f;}else{local_1=true;}
let _e40=local_1;if _e40{return jd;}
let jw=clamp(t_al*jf,-1f,1f)*select(-1f,1f,dot(ju,jt)>=0f);return(normalize(ju)*jw)+(normalize(jv)*sqrt(1f-(jw*jw)));}
fn t_jx(jy:f32,jz:f32,ka:vec3f,kb:vec3f)->vec3f{let kg=clamp(jy,0f,1f);let kh=clamp(1f-jz,0f,1f);let ki=.05f+((.62f*kg)*sqrt(kg));let kj=mix(ka,max(kb,ka),.68f);return(kh*ki)*(vec3(.01f)+(.36f*kj));}
fn t_kk(kl:f32,km:f32,kn:f32,ko:f32)->f32{let kt=clamp(1f-kl,0f,1f);return max(1f-((clamp(km,0f,1f)*kn)*kt),ko);}
fn t_ku(kv:vec3f,kw:vec3f,kx:vec3f,ky:vec3f,kz:vec3f,la:vec3f,lb:f32)->vec3f{let lj=dot(-(kv),kx);let lk=saturate((lj+.5f)/2.25f);let ll=saturate(-(dot(kw,kx)));let lm=1f-((.64f*ll)*ll);let ln=(lk*.36f)/(lm*lm);return la*((ky*mix(ln,saturate(lj),lb))+(kz*lb));}
fn t_lo(lp:f32,lq:f32,lr:vec2f,ls:f32)->Taa{let lx=1f-lp;let ly=1f-(lr.y*lx);let lz=((1f-(lr.x*lx))*ly)*lq;let ma=clamp(ls*2.4f,0f,1f);let mb=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,lp)),ma);return Taa(lp,ly,lz,mb);}
fn t_mc(md:vec3f,me:f32,mf:vec3f)->vec3f{return min(vec3(.88f),(.45f*md)+(mf*me));}
fn t_mj(mk:vec3f,ml:vec3f,mm:vec3f,mn:f32,mo:f32)->Taf{let mu=(ml*(1f-mo))*(vec3(.07f)+mm);let mv=mk*((.5f*mn)+(.5f*mo));return Taf((ml*mo)+mu,mv+mu,mo);}
fn t_mw(mx:Taa,my:Taf,mz:vec3f,na:vec3f,nb:f32,nc:f32,nd:f32)->vec3f{let nl=((my.ah*(1f-mx.ad))*(.5f-(.5f*nb)))*(.76f+(.24f*mx.ab));let nm=na*(((nc*(.28f+(1.1f*nd)))*(1f-(.5f*nb)))*mx.ad);return(((mz*mx.ad)+nm)*mx.ae)+nl;}
fn t_nn(no:Taa,np:vec3f,nq:vec3f,nr:vec3f)->vec3f{let nw=(1f-no.ab)*(1f-no.ab);let _e13=t_jx(no.ab,no.ad,nq,nr);return np*(_e13+(((1f-no.ad)*nw)*(vec3(.066f)+(.68f*nq))));}
fn t_nx(ny:vec3f,nz:vec3f,oa:f32,ob:vec3f,oc:vec3f,od:f32,oe:vec3f,of_:f32)->vec3f{let oo=nz*od;let op=oc*(oo+(.5f*ob));let oq=of_+(((1f-of_)*smoothstep(0f,.04f,of_))/21f);return mix(oe*(ny+op),ny+(.5f*((nz*oa)+oo)),oq);}
fn t_or(os:Taa)->f32{return mix(.28f*os.ac,1f,os.ad);}
fn t_ou(ov:f32,ow:f32)->f32{let _e4=t_kk(ov,ow,1.72f,.1f);return 1f-_e4;}
fn t_oz(pa:f32,pb:f32)->f32{let _e4=t_kk(pa,pb,1.65f,.12f);return _e4;}
fn t_pe(pf:f32,pg:f32,ph:vec3f,pi:vec3f,pj:vec3f,pk:f32)->vec3f{let pr=.5f+(.5f*pf);let ps=1f-(pg*mix(.45f,1f,pr));let pt=mix(pi,pj,.35f+(.48f*pr));let pu=1f-(.5f*pg);let pv=((pt*vec3f(.24f,.17f,.12f))*(1f-pk))*pu;return(ph*(.72f*ps))+pv;}
fn t_pw(px:f32,py:f32,pz:f32,qa:f32)->f32{let qf=.5f*max(max(qa,pz*min(.21f,py)),.000001f);let qg=max(px-qf,0f);let qh=min(px+qf,1f);return max(min(qh,py)-qg,0f)/max(qh-qg,.000000000001f);}
fn t_qi(qj:vec3f,qk:vec2f,ql:vec2f,qm:f32,qn:f32)->vec3f{let _e5=t_fr(ql,ql);let _e8=t_hg(qj,qk,_e5,1f-qn,qm);return _e8;}
fn tree_pigment(qt:f32,qu:bool,qv:vec3f,qw:vec3f,qx:vec3f,qy:vec3f,qz:vec4f,ra:f32,rb:f32,rc:vec2f,rd:vec4f,re:f32,rf:f32)->vec3f{var face:vec3f;let _e17=t_qi(select(qw,qv,qu),vec2f(.5f,0f),rc,re,rf);face=_e17;if(qt<.75f){let _e29=t_pw(ra,qz.w,select(0f,1f,ra>0f),rb);face=mix(select(qy,qx,qu),qz.xyz,_e29);}
let _e31=face;let _e42=t_fw(_e31,rc,rd.xy,rd.zw,.5f,vec2(0f),select(re,0f,qt<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(ru:bool,rv:vec2f,rw:vec4f,rx:vec4f,ry:vec3f,rz:vec3f,sa:vec3f,sb:vec3f,sc:vec3f,sd:vec2f,se:vec4f,sf:vec4f,sg:vec4f,sh:f32,si:vec2f,sj:f32)->mat4x4f{var pigment:vec3f;var coat:vec3f;var local_2:bool;let ta=dpdx(rz);let tb=dpdy(rz);let tc=dpdx(rv);let td=dpdy(rv);let te=abs(tc)+abs(td);let tf=select(max(te.x,te.y),1f,(te.x+te.y)==0f);let _e34=t_ch(tf,rx.w);let th=saturate(abs(dot(ry,sa)));let _e38=t_az(rx);let _e41=t_bc(rw.z,_e38,sf.x);let _e44=t_bj(sd.x,se.zw);let _e49=t_cv(ru,select(sc,sb,ru),rw.z,_e44,_e41-1f);pigment=_e49;let _e51=pigment;let _e53=t_qi(_e51,rv,sd,sg.w,sj);pigment=_e53;let _e58=t_di(sf.y,rw.z,_e38.x,rx.w,_e34);let _e61=t_fr(sd,sd);let _e63=t_gu(_e58,1f-sj,_e61,sg.w);let tl=_e63.x;let _e69=t_fa(ru,si.x,tl,si.y,0f,0f);coat=_e69;if(sf.z>0f){local_2=!(ru);}else{local_2=false;}
let _e78=local_2;if _e78{let _e79=pigment;let _e82=t_en(_e79,sf.z,th,_e38.y,_e34);pigment=_e82;let _e91=t_fa(false,si.x,tl,si.y,sf.z,_e38.y*(1f-_e34));coat=_e91;}
let _e92=pigment;let _e100=t_fw(_e92,sd,se.xy,se.zw,.5f,vec2(0f),sg.w,0f);let _e103=fwidth(rx.z);let _e105=t_cm(rx.z,_e103,sf.w);let _e106=t_bo(_e105,sh,tf);let _e109=t_bv(_e100,_e41,_e106*sg.xyz);let _e110=t_cc(_e34,th);let _e117=t_hz(ry,ta,tb,tc,td,rw.xy,vec2(0f),select(-1f,1f,ru),_e110);let _e119=coat.y;let _e122=coat.x;let _e125=coat.z;return mat4x4f(vec4f(_e109,_e119),vec4f(_e117,_e122),vec4(_e125),vec4(0f));}
fn tree_round(tr:vec3f,ts:vec3f,tt:vec3f,tu:vec2f)->vec3f{let _e5=dpdx(ts);let _e6=dpdy(ts);let _e7=dpdx(tu);let _e8=dpdy(tu);let _e9=t_jc(tr,tt,tu.y,_e5,_e6,_e7,_e8);return _e9;}
fn tree_tissue(tz:f32,ua:vec4f,ub:vec4f,uc:f32)->vec3f{if(tz<.25f){return vec3(0f);}
let uh=tz<.75f;let _e16=t_dv(select(ua,ub,uh),uc/(1f+uc),1f,uh,0f);return _e16;}
fn tree_through(ui:f32,uj:vec3f,uk:vec3f,ul:vec3f,um:vec3f,un:vec3f,uo:f32,up:f32)->vec3f{if(ui<.25f){return vec3(0f);}
let uy=dot(ul,un);let _e13=t_au(uy,uo);let _e21=t_ku(ul,um,un,vec3(1f),vec3(0f),uk,up);return(uj*(_e13-saturate(uy)))+_e21;}
fn tree_shade(uz:f32,va:vec4f)->Taa{let vd=1f-uz;let _e5=t_oz(vd,va.z);let _e8=t_lo(vd,_e5,va.xy,va.z);return _e8;}
fn tree_ambient(ve:f32,vf:f32,vg:f32,vh:vec3f,vi:vec3f,vj:vec3f,vk:vec4f,vl:f32,vm:f32,vn:vec3f,vo:vec3f,vp:vec3f,vq:vec3f,vr:f32)->vec3f{if(ve<.25f){let _e19=t_ou(1f-vf,vk.x);let _e21=t_pe(vg,_e19,vn,vp,vq*vj,vr);return vh*_e21;}
let _e23=tree_shade(vf,vk);let wh=vo*_e23.ae;let _e31=t_mc(vj,vk.w,select(t_am,vj,ve<.75f));let _e34=t_mj(vp,wh,_e31,_e23.ac,_e23.ad);let _e37=t_mw(_e23,_e34,vn,wh,vg,vk.w,0f);let _e38=t_nn(_e23,wh,_e31,vi);let wk=_e37+_e38;let wl=mix(_e34.ag,_e34.ah,.5f+(.5f*vg));let _e53=t_nx(vp,wh,1f,vq,_e31,_e23.ad,vh,vm);return((vh*wk)+((vi*wl)*vl))+_e53;}
fn tree_reflected(wm:f32,wn:f32,wo:vec4f,wp:f32)->f32{if(wm<.25f){let _e9=t_ou(1f-wn,wo.x);return 1f-_e9;}
let _e12=tree_shade(wn,wo);let _e13=t_or(_e12);return(_e13*wp)/.04f;}`;
