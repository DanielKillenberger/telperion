/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Tae{float aa;float ab;float ac;float ad;};struct Tai{vec3 af;vec3 ag;float ah;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;vec3 t_as(vec3 am,float an){vec3 aq=vec3(.5773503);float ar=an*6.2831855;return((am*cos(ar))+(cross(aq,am)*sin(ar)))+((aq*dot(aq,am))*(1.0-cos(ar)));}
float t_ax(float at,float au){if(au<=.0){return max(at,.0);}
return max(at+au,.0)/(1.0+au);}
vec2 t_ba(vec4 ay){return(ay.xy-vec2(.5019608))/vec2(.49);}
float t_bh(float bb,vec2 bc,float bd){return((1.0+(.36*bb))+(.6*bc.x))+((bd*bc.y)*1.48);}
float t_bm(float bi,vec2 bj){return(bi-.5)*(bj.y-bj.x);}
float t_bt(float bn,float bo,float bp){return mix(bn,bo,smoothstep(.5,2.0,bp));}
vec3 t_ca(vec3 bu,float bv,vec3 bw){return clamp((bu*bv)+bw,vec3(.0),vec3(1.0));}
float t_cf(float cb,float cc){return 1.0-((1.0-cb)*smoothstep(.06,.42,cc));}
float t_ck(float cg,float ch){return smoothstep(.06,.6,cg*(1.0+ch));}
float t_ct(float cl,float cm,float cn){float cr=.5+((.5*cn)/(cn+.025));float cs=max(cm,.002);return(1.0-smoothstep(cr-cs,cr+cs,cl))*min(1.0,1024.0*cn);}
vec3 t_dg(bool cu,vec3 cv,float cw,float cx,float cy){vec3 de=vec3(1.0,.78,.32);vec3 df=cv*(vec3(1.0)+(vec3(.75,.12,-.36)*(cx+(.45*cy))));return mix(df,de*(.08+max(cv.y,cv.x)),(cu?.52:.65)*cw);}
float t_dt(float dh,float di,float dj,float dk,float dl){float dr=clamp(((1.0-(.83*sqrt(dh)))+(.12*di))+(.16*dj),.24,1.0);float ds=min(1.0,(dr*dr)+dk);return sqrt(mix(ds,1.0,dl));}
vec3 t_el(vec4 du,float dv,float dw,bool dx,float dy){float ee=dv/max(1.0-dv,.001);float ef=dx?1.0:smoothstep(.0,.02,dw);float eg=max(du.x,max(du.y,du.z));float eh=.12*(1.0-eg);vec3 ei=du.xyz*inversesqrt((eg*eg)+(eh*eh));float ej=clamp((du.x-max(du.y,du.z))/max(.06,du.x),.0,1.0);vec3 ek=ei*vec3(1.0,1.0-(.8*ej),1.0);return ek*(((du.w*exp(-(ee)))*ef)*(1.0-(.75*clamp(dy,.0,1.0))));}
vec3 t_ey(vec3 em,float en,float eo,float ep,float eq){if(en==.0){return em;}
float ew=1.0-clamp(eo,.0,1.0);vec3 ex=vec3(.68,.7,.63)+vec3((.21*ew)*ew);return mix(em,ex,en*(.8+((.09*ep)*(1.0-eq))));}
vec3 t_fn(bool ez,float fa,float fb,float fc,float fd,float fe){bool fm=false;if(fd>.0){fm=!(ez);}else{fm=false;}
bool _e12=fm;if(_e12){vec3 fl=vec3(.12*fa,.94+(.05*fe),.0);return mix(vec3(.48*fa,mix(fb,1.0,.54),.35*fc),fl,fd);}
return ez?vec3(fa,fb,fc):vec3(.48*fa,mix(fb,1.0,.54),.35*fc);}
float t_fq(float fo){return abs((2.0*fract(fo))-1.0);}
vec2 t_fv(vec2 fr,vec2 fs){float _e9=t_fq((fr.x*3.1)+(fs.y*5.7));float _e17=t_fq((fr.y*4.3)+(fs.x*2.9));return vec2(_e9,_e17);}
vec3 t_gu(vec3 fw,vec2 fx,vec2 fy,vec2 fz,float ga,vec2 gb,float gc,float gd){vec3 gt=vec3(.0);float gm=gc*(1.0-clamp(gd,.0,1.0));float gn=(clamp(ga,.0,1.0)-.5)*2.0;float go=mix(fy.x,fy.y,fx.x)+(gm*((.018*((fx.x*2.0)-1.0))+(.013*gb.x)));float gp=max(.42,(1.0+mix(fz.x,fz.y,fx.y))+(gm*(((.46*((fx.y*2.0)-1.0))+(.24*gb.y))+(.16*gn))));vec3 gq=vec3(1.0)+(gm*((vec3(.28,.09,-.18)*gb.x)+(vec3(.08,.09,-.05)*gn)));vec3 _e76=t_as(fw,go);gt=(_e76*gp)*gq;vec3 _e80=gt;float gr=dot(_e80,vec3(.213,.715,.072));float _e95=t_fq((fx.x*3.7)+(fx.y*2.3));float gs=(gm*.14)*((_e95*2.0)-1.0);vec3 _e101=gt;vec3 _e102=gt;gt=_e101+((_e102-vec3(gr))*gs);vec3 _e107=gt;return max(_e107,vec3(.0));}
vec2 t_hg(float gv,float gw,vec2 gx,float gy){if(gy<=.001){return vec2(gv,1.0);}
float hd=clamp(gw,.0,1.0);float he=clamp(gv+(gy*(((.5-hd)*.14)+(((gx.x*2.0)-1.0)*.13))),.18,1.0);float hf=clamp(1.0+(gy*(((.5-hd)*.32)+(((gx.y*2.0)-1.0)*.14))),.55,1.45);return vec2(he,hf);}
vec3 t_hz(vec3 hh,vec2 hi,vec2 hj,float hk,float hl){if(hl==.0){return hh;}
float _e11=t_fq(dot(hj,vec2(4.91,7.13)));float hr=(2.0*_e11)-1.0;float hs=(.66*hr)+(.34*((2.0*hk)-1.0));vec2 ht=hi-vec2(hj.x,(hj.y*2.0)-1.0);float hu=.085*(max(.0,1.0-(6.0*dot(ht,ht)))-.12);float hv=dot(hh,vec3(.213,.715,.072));vec3 hw=(hh-vec3(hv))*((.13*((hj.y*2.0)-1.0))+(.05*hr));float hx=(hu+(.24*max(hr,.0)))+(.06*hk);vec3 hy=(vec3(.52,.21,-.15)*hs)+vec3(hx);return clamp(hh+(hl*((hh*hy)+hw)),vec3(.0),vec3(1.0));}
vec3 t_jc(vec3 ia,vec3 ib,vec3 ic,vec2 id,vec2 ie,vec2 if_,vec2 ig,float ih,float ii){float is=(id.x*ie.y)-(ie.x*id.y);if(abs(is)<=1e-12){return ia;}
float it=sign(is)*ih;vec2 iu=(ii>=1.0)?vec2(.0):((if_-vec2(.5019608))*((1.0-ii)/.49));vec2 iv=(iu-ig)*it;vec3 iw=(ib*ie.y)-(ic*id.y);vec3 ix=(ic*id.x)-(ib*ie.x);vec3 iy=iw-(ia*dot(ia,iw));vec3 iz=ix-(ia*dot(ia,ix));vec3 ja=iy*inversesqrt(max(dot(iy,iy),1e-24));vec3 jb=iz*inversesqrt(max(dot(iz,iz),1e-24));return normalize((ia+(iv.x*ja))+(iv.y*jb));}
vec3 t_jp(float jd,float je,vec3 jf,vec3 jg){float jl=clamp(jd,.0,1.0);float jm=clamp(1.0-je,.0,1.0);float jn=.05+((.62*jl)*sqrt(jl));vec3 jo=mix(jf,max(jg,jf),.68);return(jm*jn)*(vec3(.01)+(.36*jo));}
float t_jz(float jq,float jr,float js,float jt){float jy=clamp(1.0-jq,.0,1.0);return max(1.0-((clamp(jr,.0,1.0)*js)*jy),jt);}
vec3 t_kt(vec3 ka,vec3 kb,vec3 kc,vec3 kd,vec3 ke,vec3 kf,float kg){float ko=dot(-(ka),kc);float kp=clamp((ko+.5)/2.25,.0,1.0);float kq=clamp(-(dot(kb,kc)),.0,1.0);float kr=1.0-((.64*kq)*kq);float ks=(kp*.36)/(kr*kr);return kf*((kd*mix(ks,clamp(ko,.0,1.0),kg))+(ke*kg));}
Tae t_lh(float ku,float kv,vec2 kw,float kx){float lc=1.0-ku;float ld=1.0-(kw.y*lc);float le=((1.0-(kw.x*lc))*ld)*kv;float lf=clamp(kx*2.4,.0,1.0);float lg=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,ku)),lf);return Tae(ku,ld,le,lg);}
vec3 t_lm(vec3 li,float lj){return min(vec3(.88),(.45*li)+(vec3(.86,1.0,.46)*lj));}
Tai t_lz(vec3 ln,vec3 lo,vec3 lp,float lq,float lr){vec3 lx=(lo*(1.0-lr))*(vec3(.07)+lp);vec3 ly=ln*((.5*lq)+(.5*lr));return Tai((lo*lr)+lx,ly+lx,lr);}
vec3 t_mq(Tae ma,Tai mb,vec3 mc,vec3 md,float me,float mf,float mg){vec3 mo=((mb.ag*(1.0-ma.ac))*(.5-(.5*me)))*(.76+(.24*ma.aa));vec3 mp=md*(((mf*(.28+(1.1*mg)))*(1.0-(.5*me)))*ma.ac);return(((mc*ma.ac)+mp)*ma.ad)+mo;}
vec3 t_na(Tae mr,vec3 ms,vec3 mt,vec3 mu){float mz=(1.0-mr.aa)*(1.0-mr.aa);vec3 _e13=t_jp(mr.aa,mr.ac,mt,mu);return ms*(_e13+(((1.0-mr.ac)*mz)*(vec3(.066)+(.68*mt))));}
vec3 t_ns(vec3 nb,vec3 nc,vec3 nd,vec3 ne,float nf,vec3 ng,float nh){vec3 np=nc*nf;vec3 nq=ne*(np+(.5*nd));float nr=nh+(((1.0-nh)*smoothstep(.0,.04,nh))/21.0);return mix(ng*(nb+nq),nb+(.5*(nc+np)),nr);}
float t_nv(Tae nt){return mix(.28*nt.ab,1.0,nt.ac);}
float t_oa(float nw,float nx){float _e4=t_jz(nw,nx,1.72,.1);return 1.0-_e4;}
float t_of(float ob,float oc){float _e4=t_jz(ob,oc,1.65,.12);return _e4;}
vec3 t_ox(float og,float oh,vec3 oi,vec3 oj,vec3 ok,float ol){float os=.5+(.5*og);float ot=1.0-(oh*mix(.45,1.0,os));vec3 ou=mix(oj,ok,.35+(.48*os));float ov=1.0-(.5*oh);vec3 ow=((ou*vec3(.24,.17,.12))*(1.0-ol))*ov;return(oi*(.72*ot))+ow;}
float t_pj(float oy,float oz,float pa,float pb){float pg=.5*max(max(pb,pa*min(.21,oz)),1e-6);float ph=max(oy-pg,.0);float pi=min(oy+pg,1.0);return max(min(pi,oz)-ph,.0)/max(pi-ph,1e-12);}
vec3 t_pu(vec3 pk,vec2 pl,vec2 pm,float pn,float po){vec2 _e5=t_fv(pm,pm);vec3 _e8=t_hz(pk,pl,_e5,1.0-po,pn);return _e8;}
vec3 tree_pigment(float pv,bool pw,vec3 px,vec3 py,vec3 pz,vec3 qa,vec4 qb,float qc,float qd,vec2 qe,vec4 qf,float qg,float qh){vec3 qw=vec3(.0);vec3 _e17=t_pu(pw?px:py,vec2(.5,.0),qe,qg,qh);qw=_e17;if(pv<.75){float _e29=t_pj(qc,qb.w,(qc>.0)?1.0:.0,qd);qw=mix(pw?pz:qa,qb.xyz,_e29);}
vec3 _e31=qw;vec3 _e42=t_gu(_e31,qe,qf.xy,qf.zw,.5,vec2(.0),(pv<.75)?.0:qg,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool qy,vec2 qz,vec4 ra,vec4 rb,vec3 rc,vec3 rd,vec3 re,vec3 rf,vec3 rg,vec2 rh,vec4 ri,vec4 rj,vec4 rk,float rl,vec2 rm,float rn){vec3 sv=vec3(.0);vec3 sw=vec3(.0);bool sx=false;vec3 se=dFdx(rd);vec3 sf=dFdy(rd);vec2 sg=dFdx(qz);vec2 sh=dFdy(qz);vec2 si=abs(sg)+abs(sh);float sj=((si.x+si.y)==.0)?1.0:max(si.x,si.y);float _e34=t_ck(sj,rb.w);float sl=clamp(abs(dot(rc,re)),.0,1.0);vec2 _e38=t_ba(rb);float _e41=t_bh(ra.z,_e38,rj.x);float _e44=t_bm(rh.x,ri.zw);vec3 _e49=t_dg(qy,qy?rf:rg,ra.z,_e44,_e41-1.0);sv=_e49;vec3 _e51=sv;vec3 _e53=t_pu(_e51,qz,rh,rk.w,rn);sv=_e53;float _e58=t_dt(rj.y,ra.z,_e38.x,rb.w,_e34);vec2 _e61=t_fv(rh,rh);vec2 _e63=t_hg(_e58,1.0-rn,_e61,rk.w);float sp=_e63.x;vec3 _e69=t_fn(qy,rm.x,sp,rm.y,.0,.0);sw=_e69;if(rj.z>.0){sx=!(qy);}else{sx=false;}
bool _e78=sx;if(_e78){vec3 _e79=sv;vec3 _e82=t_ey(_e79,rj.z,sl,_e38.y,_e34);sv=_e82;vec3 _e91=t_fn(false,rm.x,sp,rm.y,rj.z,_e38.y*(1.0-_e34));sw=_e91;}
vec3 _e92=sv;vec3 _e100=t_gu(_e92,rh,ri.xy,ri.zw,.5,vec2(.0),rk.w,.0);float _e103=fwidth(rb.z);float _e105=t_ct(rb.z,_e103,rj.w);float _e106=t_bt(_e105,rl,sj);vec3 _e109=t_ca(_e100,_e41,_e106*rk.xyz);float _e110=t_cf(_e34,sl);vec3 _e117=t_jc(rc,se,sf,sg,sh,ra.xy,vec2(.0),qy?1.0:-1.0,_e110);float _e119=sw.y;float _e122=sw.x;float _e125=sw.z;return mat4x4(vec4(_e109,_e119),vec4(_e117,_e122),vec4(_e125),vec4(.0));}
vec3 tree_tissue(float sz,vec4 ta,vec4 tb,float tc){if(sz<.25){return vec3(.0);}
bool th=sz<.75;vec3 _e16=t_el(th?tb:ta,tc/(1.0+tc),1.0,th,.0);return _e16;}
vec3 tree_through(float tj,vec3 tk,vec3 tl,vec3 tm,vec3 tn,vec3 to,float tp,float tq){if(tj<.25){return vec3(.0);}
float tz=dot(tm,to);float _e13=t_ax(tz,tp);vec3 _e21=t_kt(tm,tn,to,vec3(1.0),vec3(.0),tl,tq);return(tk*(_e13-clamp(tz,.0,1.0)))+_e21;}
Tae tree_shade(float ub,vec4 uc){float uf=1.0-ub;float _e5=t_of(uf,uc.z);Tae _e8=t_lh(uf,_e5,uc.xy,uc.z);return _e8;}
vec3 tree_ambient(float uh,float ui,float uj,vec3 uk,vec3 ul,vec3 um,vec4 un,float uo,float up,vec3 uq,vec3 ur,vec3 us,vec3 ut,float uu){if(uh<.25){float _e19=t_oa(1.0-ui,un.x);vec3 _e21=t_ox(uj,_e19,uq,us,ut*um,uu);return uk*_e21;}
Tae _e23=tree_shade(ui,un);vec3 vk=ur*_e23.ad;vec3 _e27=t_lm(um,un.w);Tai _e30=t_lz(us,vk,_e27,_e23.ab,_e23.ac);vec3 _e33=t_mq(_e23,_e30,uq,vk,uj,un.w,.0);vec3 _e34=t_na(_e23,vk,_e27,ul);vec3 vn=_e33+_e34;vec3 vo=mix(_e30.af,_e30.ag,.5+(.5*uj));vec3 _e48=t_ns(us,vk,ut,_e27,_e23.ac,uk,up);return((uk*vn)+((ul*vo)*uo))+_e48;}
float tree_reflected(float vq,float vr,vec4 vs,float vt){if(vq<.25){float _e9=t_oa(1.0-vr,vs.x);return 1.0-_e9;}
Tae _e12=tree_shade(vr,vs);float _e13=t_nv(_e12);return(_e13*vt)/.04;}`;
export const LIGHT_WGSL = `struct Tae{aa:f32,
ab:f32,
ac:f32,
ad:f32,
}
struct Tai{af:vec3f,
ag:vec3f,
ah:f32,
}
const t_aj:f32=1040f;const t_ak:f32=-1048f;const t_al:f32=.8f;fn t_as(am:vec3f,an:f32)->vec3f{let aq=vec3(.5773503f);let ar=an*6.2831855f;return((am*cos(ar))+(cross(aq,am)*sin(ar)))+((aq*dot(aq,am))*(1f-cos(ar)));}
fn t_ax(at:f32,au:f32)->f32{if(au<=0f){return max(at,0f);}
return max(at+au,0f)/(1f+au);}
fn t_ba(ay:vec4f)->vec2f{return(ay.xy-vec2(.5019608f))/vec2(.49f);}
fn t_bh(bb:f32,bc:vec2f,bd:f32)->f32{return((1f+(.36f*bb))+(.6f*bc.x))+((bd*bc.y)*1.48f);}
fn t_bm(bi:f32,bj:vec2f)->f32{return(bi-.5f)*(bj.y-bj.x);}
fn t_bt(bn:f32,bo:f32,bp:f32)->f32{return mix(bn,bo,smoothstep(.5f,2f,bp));}
fn t_ca(bu:vec3f,bv:f32,bw:vec3f)->vec3f{return clamp((bu*bv)+bw,vec3(0f),vec3(1f));}
fn t_cf(cb:f32,cc:f32)->f32{return 1f-((1f-cb)*smoothstep(.06f,.42f,cc));}
fn t_ck(cg:f32,ch:f32)->f32{return smoothstep(.06f,.6f,cg*(1f+ch));}
fn t_ct(cl:f32,cm:f32,cn:f32)->f32{let cr=.5f+((.5f*cn)/(cn+.025f));let cs=max(cm,.002f);return(1f-smoothstep(cr-cs,cr+cs,cl))*min(1f,1024f*cn);}
fn t_dg(cu:bool,cv:vec3f,cw:f32,cx:f32,cy:f32)->vec3f{let de=vec3f(1f,.78f,.32f);let df=cv*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(cx+(.45f*cy))));return mix(df,de*(.08f+max(cv.y,cv.x)),select(.65f,.52f,cu)*cw);}
fn t_dt(dh:f32,di:f32,dj:f32,dk:f32,dl:f32)->f32{let dr=clamp(((1f-(.83f*sqrt(dh)))+(.12f*di))+(.16f*dj),.24f,1f);let ds=min(1f,(dr*dr)+dk);return sqrt(mix(ds,1f,dl));}
fn t_el(du:vec4f,dv:f32,dw:f32,dx:bool,dy:f32)->vec3f{let ee=dv/max(1f-dv,.001f);let ef=select(smoothstep(0f,.02f,dw),1f,dx);let eg=max(du.x,max(du.y,du.z));let eh=.12f*(1f-eg);let ei=du.xyz*inverseSqrt((eg*eg)+(eh*eh));let ej=saturate((du.x-max(du.y,du.z))/max(.06f,du.x));let ek=ei*vec3f(1f,1f-(.8f*ej),1f);return ek*(((du.w*exp(-(ee)))*ef)*(1f-(.75f*saturate(dy))));}
fn t_ey(em:vec3f,en:f32,eo:f32,ep:f32,eq:f32)->vec3f{if(en==0f){return em;}
let ew=1f-saturate(eo);let ex=vec3f(.68f,.7f,.63f)+vec3((.21f*ew)*ew);return mix(em,ex,en*(.8f+((.09f*ep)*(1f-eq))));}
fn t_fn(ez:bool,fa:f32,fb:f32,fc:f32,fd:f32,fe:f32)->vec3f{var fm:bool;if(fd>0f){fm=!(ez);}else{fm=false;}
let _e12=fm;if _e12{let fl=vec3f(.12f*fa,.94f+(.05f*fe),0f);return mix(vec3f(.48f*fa,mix(fb,1f,.54f),.35f*fc),fl,fd);}
return select(vec3f(.48f*fa,mix(fb,1f,.54f),.35f*fc),vec3f(fa,fb,fc),ez);}
fn t_fq(fo:f32)->f32{return abs((2f*fract(fo))-1f);}
fn t_fv(fr:vec2f,fs:vec2f)->vec2f{let _e9=t_fq((fr.x*3.1f)+(fs.y*5.7f));let _e17=t_fq((fr.y*4.3f)+(fs.x*2.9f));return vec2f(_e9,_e17);}
fn t_gu(fw:vec3f,fx:vec2f,fy:vec2f,fz:vec2f,ga:f32,gb:vec2f,gc:f32,gd:f32)->vec3f{var gt:vec3f;let gm=gc*(1f-saturate(gd));let gn=(clamp(ga,0f,1f)-.5f)*2f;let go=mix(fy.x,fy.y,fx.x)+(gm*((.018f*((fx.x*2f)-1f))+(.013f*gb.x)));let gp=max(.42f,(1f+mix(fz.x,fz.y,fx.y))+(gm*(((.46f*((fx.y*2f)-1f))+(.24f*gb.y))+(.16f*gn))));let gq=vec3(1f)+(gm*((vec3f(.28f,.09f,-.18f)*gb.x)+(vec3f(.08f,.09f,-.05f)*gn)));let _e76=t_as(fw,go);gt=(_e76*gp)*gq;let _e80=gt;let gr=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_fq((fx.x*3.7f)+(fx.y*2.3f));let gs=(gm*.14f)*((_e95*2f)-1f);let _e101=gt;let _e102=gt;gt=_e101+((_e102-vec3(gr))*gs);let _e107=gt;return max(_e107,vec3(0f));}
fn t_hg(gv:f32,gw:f32,gx:vec2f,gy:f32)->vec2f{if(gy<=.001f){return vec2f(gv,1f);}
let hd=clamp(gw,0f,1f);let he=clamp(gv+(gy*(((.5f-hd)*.14f)+(((gx.x*2f)-1f)*.13f))),.18f,1f);let hf=clamp(1f+(gy*(((.5f-hd)*.32f)+(((gx.y*2f)-1f)*.14f))),.55f,1.45f);return vec2f(he,hf);}
fn t_hz(hh:vec3f,hi:vec2f,hj:vec2f,hk:f32,hl:f32)->vec3f{if(hl==0f){return hh;}
let _e11=t_fq(dot(hj,vec2f(4.91f,7.13f)));let hr=(2f*_e11)-1f;let hs=(.66f*hr)+(.34f*((2f*hk)-1f));let ht=hi-vec2f(hj.x,(hj.y*2f)-1f);let hu=.085f*(max(0f,1f-(6f*dot(ht,ht)))-.12f);let hv=dot(hh,vec3f(.213f,.715f,.072f));let hw=(hh-vec3(hv))*((.13f*((hj.y*2f)-1f))+(.05f*hr));let hx=(hu+(.24f*max(hr,0f)))+(.06f*hk);let hy=(vec3f(.52f,.21f,-.15f)*hs)+vec3(hx);return saturate(hh+(hl*((hh*hy)+hw)));}
fn t_jc(ia:vec3f,ib:vec3f,ic:vec3f,id:vec2f,ie:vec2f,if_:vec2f,ig:vec2f,ih:f32,ii:f32)->vec3f{let is=(id.x*ie.y)-(ie.x*id.y);if(abs(is)<=.000000000001f){return ia;}
let it=sign(is)*ih;let iu=select((if_-vec2(.5019608f))*((1f-ii)/.49f),vec2(0f),ii>=1f);let iv=(iu-ig)*it;let iw=(ib*ie.y)-(ic*id.y);let ix=(ic*id.x)-(ib*ie.x);let iy=iw-(ia*dot(ia,iw));let iz=ix-(ia*dot(ia,ix));let ja=iy*inverseSqrt(max(dot(iy,iy),.000000000000000000000001f));let jb=iz*inverseSqrt(max(dot(iz,iz),.000000000000000000000001f));return normalize((ia+(iv.x*ja))+(iv.y*jb));}
fn t_jp(jd:f32,je:f32,jf:vec3f,jg:vec3f)->vec3f{let jl=clamp(jd,0f,1f);let jm=clamp(1f-je,0f,1f);let jn=.05f+((.62f*jl)*sqrt(jl));let jo=mix(jf,max(jg,jf),.68f);return(jm*jn)*(vec3(.01f)+(.36f*jo));}
fn t_jz(jq:f32,jr:f32,js:f32,jt:f32)->f32{let jy=clamp(1f-jq,0f,1f);return max(1f-((clamp(jr,0f,1f)*js)*jy),jt);}
fn t_kt(ka:vec3f,kb:vec3f,kc:vec3f,kd:vec3f,ke:vec3f,kf:vec3f,kg:f32)->vec3f{let ko=dot(-(ka),kc);let kp=saturate((ko+.5f)/2.25f);let kq=saturate(-(dot(kb,kc)));let kr=1f-((.64f*kq)*kq);let ks=(kp*.36f)/(kr*kr);return kf*((kd*mix(ks,saturate(ko),kg))+(ke*kg));}
fn t_lh(ku:f32,kv:f32,kw:vec2f,kx:f32)->Tae{let lc=1f-ku;let ld=1f-(kw.y*lc);let le=((1f-(kw.x*lc))*ld)*kv;let lf=clamp(kx*2.4f,0f,1f);let lg=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,ku)),lf);return Tae(ku,ld,le,lg);}
fn t_lm(li:vec3f,lj:f32)->vec3f{return min(vec3(.88f),(.45f*li)+(vec3f(.86f,1f,.46f)*lj));}
fn t_lz(ln:vec3f,lo:vec3f,lp:vec3f,lq:f32,lr:f32)->Tai{let lx=(lo*(1f-lr))*(vec3(.07f)+lp);let ly=ln*((.5f*lq)+(.5f*lr));return Tai((lo*lr)+lx,ly+lx,lr);}
fn t_mq(ma:Tae,mb:Tai,mc:vec3f,md:vec3f,me:f32,mf:f32,mg:f32)->vec3f{let mo=((mb.ag*(1f-ma.ac))*(.5f-(.5f*me)))*(.76f+(.24f*ma.aa));let mp=md*(((mf*(.28f+(1.1f*mg)))*(1f-(.5f*me)))*ma.ac);return(((mc*ma.ac)+mp)*ma.ad)+mo;}
fn t_na(mr:Tae,ms:vec3f,mt:vec3f,mu:vec3f)->vec3f{let mz=(1f-mr.aa)*(1f-mr.aa);let _e13=t_jp(mr.aa,mr.ac,mt,mu);return ms*(_e13+(((1f-mr.ac)*mz)*(vec3(.066f)+(.68f*mt))));}
fn t_ns(nb:vec3f,nc:vec3f,nd:vec3f,ne:vec3f,nf:f32,ng:vec3f,nh:f32)->vec3f{let np=nc*nf;let nq=ne*(np+(.5f*nd));let nr=nh+(((1f-nh)*smoothstep(0f,.04f,nh))/21f);return mix(ng*(nb+nq),nb+(.5f*(nc+np)),nr);}
fn t_nv(nt:Tae)->f32{return mix(.28f*nt.ab,1f,nt.ac);}
fn t_oa(nw:f32,nx:f32)->f32{let _e4=t_jz(nw,nx,1.72f,.1f);return 1f-_e4;}
fn t_of(ob:f32,oc:f32)->f32{let _e4=t_jz(ob,oc,1.65f,.12f);return _e4;}
fn t_ox(og:f32,oh:f32,oi:vec3f,oj:vec3f,ok:vec3f,ol:f32)->vec3f{let os=.5f+(.5f*og);let ot=1f-(oh*mix(.45f,1f,os));let ou=mix(oj,ok,.35f+(.48f*os));let ov=1f-(.5f*oh);let ow=((ou*vec3f(.24f,.17f,.12f))*(1f-ol))*ov;return(oi*(.72f*ot))+ow;}
fn t_pj(oy:f32,oz:f32,pa:f32,pb:f32)->f32{let pg=.5f*max(max(pb,pa*min(.21f,oz)),.000001f);let ph=max(oy-pg,0f);let pi=min(oy+pg,1f);return max(min(pi,oz)-ph,0f)/max(pi-ph,.000000000001f);}
fn t_pu(pk:vec3f,pl:vec2f,pm:vec2f,pn:f32,po:f32)->vec3f{let _e5=t_fv(pm,pm);let _e8=t_hz(pk,pl,_e5,1f-po,pn);return _e8;}
fn tree_pigment(pv:f32,pw:bool,px:vec3f,py:vec3f,pz:vec3f,qa:vec3f,qb:vec4f,qc:f32,qd:f32,qe:vec2f,qf:vec4f,qg:f32,qh:f32)->vec3f{var qw:vec3f;let _e17=t_pu(select(py,px,pw),vec2f(.5f,0f),qe,qg,qh);qw=_e17;if(pv<.75f){let _e29=t_pj(qc,qb.w,select(0f,1f,qc>0f),qd);qw=mix(select(qa,pz,pw),qb.xyz,_e29);}
let _e31=qw;let _e42=t_gu(_e31,qe,qf.xy,qf.zw,.5f,vec2(0f),select(qg,0f,pv<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(qy:bool,qz:vec2f,ra:vec4f,rb:vec4f,rc:vec3f,rd:vec3f,re:vec3f,rf:vec3f,rg:vec3f,rh:vec2f,ri:vec4f,rj:vec4f,rk:vec4f,rl:f32,rm:vec2f,rn:f32)->mat4x4f{var sv:vec3f;var sw:vec3f;var sx:bool;let se=dpdx(rd);let sf=dpdy(rd);let sg=dpdx(qz);let sh=dpdy(qz);let si=abs(sg)+abs(sh);let sj=select(max(si.x,si.y),1f,(si.x+si.y)==0f);let _e34=t_ck(sj,rb.w);let sl=saturate(abs(dot(rc,re)));let _e38=t_ba(rb);let _e41=t_bh(ra.z,_e38,rj.x);let _e44=t_bm(rh.x,ri.zw);let _e49=t_dg(qy,select(rg,rf,qy),ra.z,_e44,_e41-1f);sv=_e49;let _e51=sv;let _e53=t_pu(_e51,qz,rh,rk.w,rn);sv=_e53;let _e58=t_dt(rj.y,ra.z,_e38.x,rb.w,_e34);let _e61=t_fv(rh,rh);let _e63=t_hg(_e58,1f-rn,_e61,rk.w);let sp=_e63.x;let _e69=t_fn(qy,rm.x,sp,rm.y,0f,0f);sw=_e69;if(rj.z>0f){sx=!(qy);}else{sx=false;}
let _e78=sx;if _e78{let _e79=sv;let _e82=t_ey(_e79,rj.z,sl,_e38.y,_e34);sv=_e82;let _e91=t_fn(false,rm.x,sp,rm.y,rj.z,_e38.y*(1f-_e34));sw=_e91;}
let _e92=sv;let _e100=t_gu(_e92,rh,ri.xy,ri.zw,.5f,vec2(0f),rk.w,0f);let _e103=fwidth(rb.z);let _e105=t_ct(rb.z,_e103,rj.w);let _e106=t_bt(_e105,rl,sj);let _e109=t_ca(_e100,_e41,_e106*rk.xyz);let _e110=t_cf(_e34,sl);let _e117=t_jc(rc,se,sf,sg,sh,ra.xy,vec2(0f),select(-1f,1f,qy),_e110);let _e119=sw.y;let _e122=sw.x;let _e125=sw.z;return mat4x4f(vec4f(_e109,_e119),vec4f(_e117,_e122),vec4(_e125),vec4(0f));}
fn tree_tissue(sz:f32,ta:vec4f,tb:vec4f,tc:f32)->vec3f{if(sz<.25f){return vec3(0f);}
let th=sz<.75f;let _e16=t_el(select(ta,tb,th),tc/(1f+tc),1f,th,0f);return _e16;}
fn tree_through(tj:f32,tk:vec3f,tl:vec3f,tm:vec3f,tn:vec3f,to:vec3f,tp:f32,tq:f32)->vec3f{if(tj<.25f){return vec3(0f);}
let tz=dot(tm,to);let _e13=t_ax(tz,tp);let _e21=t_kt(tm,tn,to,vec3(1f),vec3(0f),tl,tq);return(tk*(_e13-saturate(tz)))+_e21;}
fn tree_shade(ub:f32,uc:vec4f)->Tae{let uf=1f-ub;let _e5=t_of(uf,uc.z);let _e8=t_lh(uf,_e5,uc.xy,uc.z);return _e8;}
fn tree_ambient(uh:f32,ui:f32,uj:f32,uk:vec3f,ul:vec3f,um:vec3f,un:vec4f,uo:f32,up:f32,uq:vec3f,ur:vec3f,us:vec3f,ut:vec3f,uu:f32)->vec3f{if(uh<.25f){let _e19=t_oa(1f-ui,un.x);let _e21=t_ox(uj,_e19,uq,us,ut*um,uu);return uk*_e21;}
let _e23=tree_shade(ui,un);let vk=ur*_e23.ad;let _e27=t_lm(um,un.w);let _e30=t_lz(us,vk,_e27,_e23.ab,_e23.ac);let _e33=t_mq(_e23,_e30,uq,vk,uj,un.w,0f);let _e34=t_na(_e23,vk,_e27,ul);let vn=_e33+_e34;let vo=mix(_e30.af,_e30.ag,.5f+(.5f*uj));let _e48=t_ns(us,vk,ut,_e27,_e23.ac,uk,up);return((uk*vn)+((ul*vo)*uo))+_e48;}
fn tree_reflected(vq:f32,vr:f32,vs:vec4f,vt:f32)->f32{if(vq<.25f){let _e9=t_oa(1f-vr,vs.x);return 1f-_e9;}
let _e12=tree_shade(vr,vs);let _e13=t_nv(_e12);return(_e13*vt)/.04f;}`;
