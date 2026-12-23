/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;vec3 t_am(vec3 an,float ao){vec3 ar=vec3(.5773503);float as=ao*6.2831855;return((an*cos(as))+(cross(ar,an)*sin(as)))+((ar*dot(ar,an))*(1.0-cos(as)));}
float t_at(float au,float av){if(av<=.0){return max(au,.0);}
return max(au+av,.0)/(1.0+av);}
vec2 t_ay(vec4 az){return(az.xy-vec2(.5019608))/vec2(.49);}
float t_bb(float bc,vec2 bd,float be){return((1.0+(.36*bc))+(.6*bd.x))+((be*bd.y)*1.48);}
float t_bi(float bj,float bk){return 1.0-((1.0-bj)*smoothstep(.06,.42,bk));}
float t_bn(float bo,float bp){return smoothstep(.06,.6,bo*(1.0+bp));}
float t_bs(float bt,float bu,float bv){float bz=.5+((.5*bv)/(bv+.025));float ca=max(bu,.002);return(1.0-smoothstep(bz-ca,bz+ca,bt))*min(1.0,1024.0*bv);}
vec3 t_cb(bool cc,vec3 cd,float ce,float cf,float cg){vec3 cm=vec3(1.0,.78,.32);vec3 cn=cd*(vec3(1.0)+(vec3(.75,.12,-.36)*(cf+(.45*cg))));return mix(cn,cm*(.08+max(cd.y,cd.x)),(cc?.52:.65)*ce);}
float t_co(float cp,float cq,float cr,float cs,float ct){float cz=clamp(((1.0-(.83*sqrt(cp)))+(.12*cq))+(.16*cr),.24,1.0);float da=min(1.0,(cz*cz)+cs);return sqrt(mix(da,1.0,ct));}
vec3 t_db(vec4 dc,float dd,float de,bool df,float dg){float dm=dd/max(1.0-dd,.001);float dn=df?1.0:smoothstep(.0,.02,de);float do_=max(dc.x,max(dc.y,dc.z));float dp=.12*(1.0-do_);vec3 dq=dc.xyz*inversesqrt((do_*do_)+(dp*dp));float dr=clamp((dc.x-max(dc.y,dc.z))/max(.06,dc.x),.0,1.0);vec3 ds=dq*vec3(1.0,1.0-(.8*dr),1.0);return ds*(((dc.w*exp(-(dm)))*dn)*(1.0-(.75*clamp(dg,.0,1.0))));}
vec3 t_dt(vec3 du,float dv,float dw,float dx,float dy){if(dv==.0){return du;}
float ee=1.0-clamp(dw,.0,1.0);vec3 ef=vec3(.68,.7,.63)+vec3((.21*ee)*ee);return mix(du,ef,dv*(.8+((.09*dx)*(1.0-dy))));}
vec3 t_eg(bool eh,float ei,float ej,float ek,float el,float em){bool local=false;if(el>.0){local=!(eh);}else{local=false;}
bool _e12=local;if(_e12){vec3 et=vec3(.12*ei,.94+(.05*em),.0);return mix(vec3(.48*ei,mix(ej,1.0,.54),.35*ek),et,el);}
return eh?vec3(ei,ej,ek):vec3(.48*ei,mix(ej,1.0,.54),.35*ek);}
float t_eu(float ev){return abs((2.0*fract(ev))-1.0);}
vec2 t_ex(vec2 ey,vec2 ez){float _e9=t_eu((ey.x*3.1)+(ez.y*5.7));float _e17=t_eu((ey.y*4.3)+(ez.x*2.9));return vec2(_e9,_e17);}
vec3 t_fc(vec3 fd,vec2 fe,vec2 ff,vec2 fg,float fh,vec2 fi,float fj,float fk){vec3 col=vec3(.0);float ft=fj*(1.0-clamp(fk,.0,1.0));float fu=(clamp(fh,.0,1.0)-.5)*2.0;float fv=mix(ff.x,ff.y,fe.x)+(ft*((.018*((fe.x*2.0)-1.0))+(.013*fi.x)));float fw=max(.42,(1.0+mix(fg.x,fg.y,fe.y))+(ft*(((.46*((fe.y*2.0)-1.0))+(.24*fi.y))+(.16*fu))));vec3 fx=vec3(1.0)+(ft*((vec3(.28,.09,-.18)*fi.x)+(vec3(.08,.09,-.05)*fu)));vec3 _e76=t_am(fd,fv);col=(_e76*fw)*fx;vec3 _e80=col;float fy=dot(_e80,vec3(.213,.715,.072));float _e95=t_eu((fe.x*3.7)+(fe.y*2.3));float fz=(ft*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(fy))*fz);vec3 _e107=col;return max(_e107,vec3(.0));}
vec2 t_ga(float gb,float gc,vec2 gd,float ge){if(ge<=.001){return vec2(gb,1.0);}
float gj=clamp(gc,.0,1.0);float gk=clamp(gb+(ge*(((.5-gj)*.14)+(((gd.x*2.0)-1.0)*.13))),.18,1.0);float gl=clamp(1.0+(ge*(((.5-gj)*.32)+(((gd.y*2.0)-1.0)*.14))),.55,1.45);return vec2(gk,gl);}
vec3 t_gm(vec3 gn,vec2 go,vec2 gp,float gq,float gr){if(gr==.0){return gn;}
float _e11=t_eu(dot(gp,vec2(4.91,7.13)));float gx=(2.0*_e11)-1.0;float gy=(.66*gx)+(.34*((2.0*gq)-1.0));vec2 gz=go-vec2(gp.x,(gp.y*2.0)-1.0);float ha=.085*(max(.0,1.0-(6.0*dot(gz,gz)))-.12);float hb=dot(gn,vec3(.213,.715,.072));vec3 hc=(gn-vec3(hb))*((.13*((gp.y*2.0)-1.0))+(.05*gx));float hd=(ha+(.24*max(gx,.0)))+(.06*gq);vec3 he=(vec3(.52,.21,-.15)*gy)+vec3(hd);return clamp(gn+(gr*((gn*he)+hc)),vec3(.0),vec3(1.0));}
vec3 t_hf(vec3 hg,vec3 hh,vec3 hi,vec2 hj,vec2 hk,vec2 hl,vec2 hm,float hn,float ho){float hy=(hj.x*hk.y)-(hk.x*hj.y);if(abs(hy)<=1e-12){return hg;}
float hz=sign(hy)*hn;vec2 ia=(ho>=1.0)?vec2(.0):((hl-vec2(.5019608))*((1.0-ho)/.49));vec2 ib=(ia-hm)*hz;vec3 ic=(hh*hk.y)-(hi*hj.y);vec3 id=(hi*hj.x)-(hh*hk.x);vec3 ie=ic-(hg*dot(hg,ic));vec3 if_=id-(hg*dot(hg,id));vec3 ig=ie*inversesqrt(max(dot(ie,ie),1e-24));vec3 ih=if_*inversesqrt(max(dot(if_,if_),1e-24));return normalize((hg+(ib.x*ig))+(ib.y*ih));}
vec3 t_ii(float ij,float ik,vec3 il,vec3 im){float ir=clamp(ij,.0,1.0);float is=clamp(1.0-ik,.0,1.0);float it=.05+((.62*ir)*sqrt(ir));vec3 iu=mix(il,max(im,il),.68);return(is*it)*(vec3(.01)+(.36*iu));}
float t_iv(float iw,float ix,float iy,float iz){float je=clamp(1.0-iw,.0,1.0);return max(1.0-((clamp(ix,.0,1.0)*iy)*je),iz);}
vec3 t_jf(vec3 jg,vec3 jh,vec3 ji,vec3 jj,vec3 jk,vec3 jl,float jm){float ju=dot(-(jg),ji);float jv=clamp((ju+.5)/2.25,.0,1.0);float jw=clamp(-(dot(jh,ji)),.0,1.0);float jx=1.0-((.64*jw)*jw);float jy=(jv*.36)/(jx*jx);return jl*((jj*mix(jy,clamp(ju,.0,1.0),jm))+(jk*jm));}
Taa t_jz(float ka,float kb,vec2 kc,float kd){float ki=1.0-ka;float kj=1.0-(kc.y*ki);float kk=((1.0-(kc.x*ki))*kj)*kb;float kl=clamp(kd*2.4,.0,1.0);float km=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,ka)),kl);return Taa(ka,kj,kk,km);}
vec3 t_kn(vec3 ko,float kp){return min(vec3(.88),(.45*ko)+(vec3(.86,1.0,.46)*kp));}
Taf t_ks(vec3 kt,vec3 ku,vec3 kv,float kw,float kx){vec3 ld=(ku*(1.0-kx))*(vec3(.07)+kv);vec3 le=kt*((.5*kw)+(.5*kx));return Taf((ku*kx)+ld,le+ld,kx);}
vec3 t_lf(Taa lg,Taf lh,vec3 li,vec3 lj,float lk,float ll,float lm){vec3 lu=((lh.ah*(1.0-lg.ad))*(.5-(.5*lk)))*(.76+(.24*lg.ab));vec3 lv=lj*(((ll*(.28+(1.1*lm)))*(1.0-(.5*lk)))*lg.ad);return(((li*lg.ad)+lv)*lg.ae)+lu;}
vec3 t_lw(Taa lx,vec3 ly,vec3 lz,vec3 ma){float mf=(1.0-lx.ab)*(1.0-lx.ab);vec3 _e13=t_ii(lx.ab,lx.ad,lz,ma);return ly*(_e13+(((1.0-lx.ad)*mf)*(vec3(.066)+(.68*lz))));}
vec3 t_mg(vec3 mh,vec3 mi,vec3 mj,vec3 mk,float ml,vec3 mm,float mn){vec3 mv=mi*ml;vec3 mw=mk*(mv+(.5*mj));float mx=mn+(((1.0-mn)*smoothstep(.0,.04,mn))/21.0);return mix(mm*(mh+mw),mh+(.5*(mi+mv)),mx);}
float t_my(Taa mz){return mix(.28*mz.ac,1.0,mz.ad);}
float t_nb(float nc,float nd){float _e4=t_iv(nc,nd,1.72,.1);return 1.0-_e4;}
vec3 t_ng(float nh,float ni,vec3 nj,vec3 nk,vec3 nl,float nm){float nt=.5+(.5*nh);float nu=1.0-(ni*mix(.45,1.0,nt));vec3 nv=mix(nk,nl,.35+(.48*nt));float nw=1.0-(.5*ni);vec3 nx=((nv*vec3(.24,.17,.12))*(1.0-nm))*nw;return(nj*(.72*nu))+nx;}
float t_ny(float nz,float oa,float ob,float oc){float oh=.5*max(max(oc,ob*min(.21,oa)),1e-6);float oi=max(nz-oh,.0);float oj=min(nz+oh,1.0);return max(min(oj,oa)-oi,.0)/max(oj-oi,1e-12);}
vec3 t_ok(vec3 ol,vec2 om,vec2 on,float oo,float op){vec2 _e5=t_ex(on,on);vec3 _e8=t_gm(ol,om,_e5,1.0-op,oo);return _e8;}
vec3 tree_pigment(float ov,bool ow,vec3 ox,vec3 oy,vec3 oz,vec3 pa,vec4 pb,float pc,float pd,vec2 pe,vec4 pf,float pg,float ph){vec3 face=vec3(.0);vec3 _e17=t_ok(ow?ox:oy,vec2(.5,.0),pe,pg,ph);face=_e17;if(ov<.75){float _e29=t_ny(pc,pb.w,(pc>.0)?1.0:.0,pd);face=mix(ow?oz:pa,pb.xyz,_e29);}
vec3 _e31=face;vec3 _e42=t_fc(_e31,pe,pf.xy,pf.zw,.5,vec2(.0),(ov<.75)?.0:pg,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool pw,vec2 px,vec4 py,vec4 pz,vec3 qa,vec3 qb,vec3 qc,vec3 qd,vec3 qe,vec2 qf,vec4 qg,vec4 qh,vec4 qi,float qj,vec2 qk,float ql){vec3 pigment=vec3(.0);vec3 coat=vec3(.0);bool local_1=false;vec3 rc=dFdx(qb);vec3 rd=dFdy(qb);vec2 re=dFdx(px);vec2 rf=dFdy(px);vec2 rg=abs(re)+abs(rf);float rh=((rg.x+rg.y)==.0)?1.0:max(rg.x,rg.y);float _e34=t_bn(rh,pz.w);float rj=clamp(abs(dot(qa,qc)),.0,1.0);vec2 _e38=t_ay(pz);float _e41=t_bb(py.z,_e38,qh.x);float rm=(qf.x-.5)*(qg.w-qg.z);vec3 _e53=t_cb(pw,pw?qd:qe,py.z,rm,_e41-1.0);pigment=_e53;vec3 _e55=pigment;vec3 _e57=t_ok(_e55,px,qf,qi.w,ql);pigment=_e57;float _e62=t_co(qh.y,py.z,_e38.x,pz.w,_e34);vec2 _e65=t_ex(qf,qf);vec2 _e67=t_ga(_e62,1.0-ql,_e65,qi.w);float rn=_e67.x;vec3 _e73=t_eg(pw,qk.x,rn,qk.y,.0,.0);coat=_e73;if(qh.z>.0){local_1=!(pw);}else{local_1=false;}
bool _e82=local_1;if(_e82){vec3 _e83=pigment;vec3 _e86=t_dt(_e83,qh.z,rj,_e38.y,_e34);pigment=_e86;vec3 _e95=t_eg(false,qk.x,rn,qk.y,qh.z,_e38.y*(1.0-_e34));coat=_e95;}
vec3 _e96=pigment;vec3 _e104=t_fc(_e96,qf,qg.xy,qg.zw,.5,vec2(.0),qi.w,.0);float _e107=fwidth(pz.z);float _e109=t_bs(pz.z,_e107,qh.w);float rp=mix(_e109,qj,smoothstep(.5,2.0,rh));vec3 rq=clamp((_e104*_e41)+(rp*qi.xyz),vec3(.0),vec3(1.0));float _e123=t_bi(_e34,rj);vec3 _e130=t_hf(qa,rc,rd,re,rf,py.xy,vec2(.0),pw?1.0:-1.0,_e123);float _e132=coat.y;float _e135=coat.x;float _e138=coat.z;return mat4x4(vec4(rq,_e132),vec4(_e130,_e135),vec4(_e138),vec4(.0));}
vec3 tree_tissue(float rt,vec4 ru,vec4 rv,float rw){if(rt<.25){return vec3(.0);}
bool sb=rt<.75;vec3 _e16=t_db(sb?rv:ru,rw/(1.0+rw),1.0,sb,.0);return _e16;}
vec3 tree_through(float sc,vec3 sd,vec3 se,vec3 sf,vec3 sg,vec3 sh,float si,float sj){if(sc<.25){return vec3(.0);}
float ss=dot(sf,sh);float _e13=t_at(ss,si);vec3 _e21=t_jf(sf,sg,sh,vec3(1.0),vec3(.0),se,sj);return(sd*(_e13-clamp(ss,.0,1.0)))+_e21;}
Taa tree_shade(float st,vec4 su){float sx=1.0-st;float _e7=t_iv(sx,su.z,1.65,.12);Taa _e10=t_jz(sx,_e7,su.xy,su.z);return _e10;}
vec3 tree_ambient(float sy,float sz,float ta,vec3 tb,vec3 tc,vec3 td,vec4 te,float tf,float tg,vec3 th,vec3 ti,vec3 tj,vec3 tk,float tl){if(sy<.25){float _e19=t_nb(1.0-sz,te.x);vec3 _e21=t_ng(ta,_e19,th,tj,tk*td,tl);return tb*_e21;}
Taa _e23=tree_shade(sz,te);vec3 ub=ti*_e23.ae;vec3 _e27=t_kn(td,te.w);Taf _e30=t_ks(tj,ub,_e27,_e23.ac,_e23.ad);vec3 _e33=t_lf(_e23,_e30,th,ub,ta,te.w,.0);vec3 _e34=t_lw(_e23,ub,_e27,tc);vec3 ue=_e33+_e34;vec3 uf=mix(_e30.ag,_e30.ah,.5+(.5*ta));vec3 _e48=t_mg(tj,ub,tk,_e27,_e23.ad,tb,tg);return((tb*ue)+((tc*uf)*tf))+_e48;}
float tree_reflected(float ug,float uh,vec4 ui,float uj){if(ug<.25){float _e9=t_nb(1.0-uh,ui.x);return 1.0-_e9;}
Taa _e12=tree_shade(uh,ui);float _e13=t_my(_e12);return(_e13*uj)/.04;}`;
export const LIGHT_WGSL = `struct Taa{ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{ag:vec3f,
ah:vec3f,
ai:f32,
}
const t_aj:f32=1040f;const t_ak:f32=-1048f;const t_al:f32=.8f;fn t_am(an:vec3f,ao:f32)->vec3f{let ar=vec3(.5773503f);let as_=ao*6.2831855f;return((an*cos(as_))+(cross(ar,an)*sin(as_)))+((ar*dot(ar,an))*(1f-cos(as_)));}
fn t_at(au:f32,av:f32)->f32{if(av<=0f){return max(au,0f);}
return max(au+av,0f)/(1f+av);}
fn t_ay(az:vec4f)->vec2f{return(az.xy-vec2(.5019608f))/vec2(.49f);}
fn t_bb(bc:f32,bd:vec2f,be:f32)->f32{return((1f+(.36f*bc))+(.6f*bd.x))+((be*bd.y)*1.48f);}
fn t_bi(bj:f32,bk:f32)->f32{return 1f-((1f-bj)*smoothstep(.06f,.42f,bk));}
fn t_bn(bo:f32,bp:f32)->f32{return smoothstep(.06f,.6f,bo*(1f+bp));}
fn t_bs(bt:f32,bu:f32,bv:f32)->f32{let bz=.5f+((.5f*bv)/(bv+.025f));let ca=max(bu,.002f);return(1f-smoothstep(bz-ca,bz+ca,bt))*min(1f,1024f*bv);}
fn t_cb(cc:bool,cd:vec3f,ce:f32,cf:f32,cg:f32)->vec3f{let cm=vec3f(1f,.78f,.32f);let cn=cd*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(cf+(.45f*cg))));return mix(cn,cm*(.08f+max(cd.y,cd.x)),select(.65f,.52f,cc)*ce);}
fn t_co(cp:f32,cq:f32,cr:f32,cs:f32,ct:f32)->f32{let cz=clamp(((1f-(.83f*sqrt(cp)))+(.12f*cq))+(.16f*cr),.24f,1f);let da=min(1f,(cz*cz)+cs);return sqrt(mix(da,1f,ct));}
fn t_db(dc:vec4f,dd:f32,de:f32,df:bool,dg:f32)->vec3f{let dm=dd/max(1f-dd,.001f);let dn=select(smoothstep(0f,.02f,de),1f,df);let do_=max(dc.x,max(dc.y,dc.z));let dp=.12f*(1f-do_);let dq=dc.xyz*inverseSqrt((do_*do_)+(dp*dp));let dr=saturate((dc.x-max(dc.y,dc.z))/max(.06f,dc.x));let ds=dq*vec3f(1f,1f-(.8f*dr),1f);return ds*(((dc.w*exp(-(dm)))*dn)*(1f-(.75f*saturate(dg))));}
fn t_dt(du:vec3f,dv:f32,dw:f32,dx:f32,dy:f32)->vec3f{if(dv==0f){return du;}
let ee=1f-saturate(dw);let ef=vec3f(.68f,.7f,.63f)+vec3((.21f*ee)*ee);return mix(du,ef,dv*(.8f+((.09f*dx)*(1f-dy))));}
fn t_eg(eh:bool,ei:f32,ej:f32,ek:f32,el:f32,em:f32)->vec3f{var local:bool;if(el>0f){local=!(eh);}else{local=false;}
let _e12=local;if _e12{let et=vec3f(.12f*ei,.94f+(.05f*em),0f);return mix(vec3f(.48f*ei,mix(ej,1f,.54f),.35f*ek),et,el);}
return select(vec3f(.48f*ei,mix(ej,1f,.54f),.35f*ek),vec3f(ei,ej,ek),eh);}
fn t_eu(ev:f32)->f32{return abs((2f*fract(ev))-1f);}
fn t_ex(ey:vec2f,ez:vec2f)->vec2f{let _e9=t_eu((ey.x*3.1f)+(ez.y*5.7f));let _e17=t_eu((ey.y*4.3f)+(ez.x*2.9f));return vec2f(_e9,_e17);}
fn t_fc(fd:vec3f,fe:vec2f,ff:vec2f,fg:vec2f,fh:f32,fi:vec2f,fj:f32,fk:f32)->vec3f{var col:vec3f;let ft=fj*(1f-saturate(fk));let fu=(clamp(fh,0f,1f)-.5f)*2f;let fv=mix(ff.x,ff.y,fe.x)+(ft*((.018f*((fe.x*2f)-1f))+(.013f*fi.x)));let fw=max(.42f,(1f+mix(fg.x,fg.y,fe.y))+(ft*(((.46f*((fe.y*2f)-1f))+(.24f*fi.y))+(.16f*fu))));let fx=vec3(1f)+(ft*((vec3f(.28f,.09f,-.18f)*fi.x)+(vec3f(.08f,.09f,-.05f)*fu)));let _e76=t_am(fd,fv);col=(_e76*fw)*fx;let _e80=col;let fy=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_eu((fe.x*3.7f)+(fe.y*2.3f));let fz=(ft*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(fy))*fz);let _e107=col;return max(_e107,vec3(0f));}
fn t_ga(gb:f32,gc:f32,gd:vec2f,ge:f32)->vec2f{if(ge<=.001f){return vec2f(gb,1f);}
let gj=clamp(gc,0f,1f);let gk=clamp(gb+(ge*(((.5f-gj)*.14f)+(((gd.x*2f)-1f)*.13f))),.18f,1f);let gl=clamp(1f+(ge*(((.5f-gj)*.32f)+(((gd.y*2f)-1f)*.14f))),.55f,1.45f);return vec2f(gk,gl);}
fn t_gm(gn:vec3f,go:vec2f,gp:vec2f,gq:f32,gr:f32)->vec3f{if(gr==0f){return gn;}
let _e11=t_eu(dot(gp,vec2f(4.91f,7.13f)));let gx=(2f*_e11)-1f;let gy=(.66f*gx)+(.34f*((2f*gq)-1f));let gz=go-vec2f(gp.x,(gp.y*2f)-1f);let ha=.085f*(max(0f,1f-(6f*dot(gz,gz)))-.12f);let hb=dot(gn,vec3f(.213f,.715f,.072f));let hc=(gn-vec3(hb))*((.13f*((gp.y*2f)-1f))+(.05f*gx));let hd=(ha+(.24f*max(gx,0f)))+(.06f*gq);let he=(vec3f(.52f,.21f,-.15f)*gy)+vec3(hd);return saturate(gn+(gr*((gn*he)+hc)));}
fn t_hf(hg:vec3f,hh:vec3f,hi:vec3f,hj:vec2f,hk:vec2f,hl:vec2f,hm:vec2f,hn:f32,ho:f32)->vec3f{let hy=(hj.x*hk.y)-(hk.x*hj.y);if(abs(hy)<=.000000000001f){return hg;}
let hz=sign(hy)*hn;let ia=select((hl-vec2(.5019608f))*((1f-ho)/.49f),vec2(0f),ho>=1f);let ib=(ia-hm)*hz;let ic=(hh*hk.y)-(hi*hj.y);let id=(hi*hj.x)-(hh*hk.x);let ie=ic-(hg*dot(hg,ic));let if_=id-(hg*dot(hg,id));let ig=ie*inverseSqrt(max(dot(ie,ie),.000000000000000000000001f));let ih=if_*inverseSqrt(max(dot(if_,if_),.000000000000000000000001f));return normalize((hg+(ib.x*ig))+(ib.y*ih));}
fn t_ii(ij:f32,ik:f32,il:vec3f,im:vec3f)->vec3f{let ir=clamp(ij,0f,1f);let is=clamp(1f-ik,0f,1f);let it=.05f+((.62f*ir)*sqrt(ir));let iu=mix(il,max(im,il),.68f);return(is*it)*(vec3(.01f)+(.36f*iu));}
fn t_iv(iw:f32,ix:f32,iy:f32,iz:f32)->f32{let je=clamp(1f-iw,0f,1f);return max(1f-((clamp(ix,0f,1f)*iy)*je),iz);}
fn t_jf(jg:vec3f,jh:vec3f,ji:vec3f,jj:vec3f,jk:vec3f,jl:vec3f,jm:f32)->vec3f{let ju=dot(-(jg),ji);let jv=saturate((ju+.5f)/2.25f);let jw=saturate(-(dot(jh,ji)));let jx=1f-((.64f*jw)*jw);let jy=(jv*.36f)/(jx*jx);return jl*((jj*mix(jy,saturate(ju),jm))+(jk*jm));}
fn t_jz(ka:f32,kb:f32,kc:vec2f,kd:f32)->Taa{let ki=1f-ka;let kj=1f-(kc.y*ki);let kk=((1f-(kc.x*ki))*kj)*kb;let kl=clamp(kd*2.4f,0f,1f);let km=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,ka)),kl);return Taa(ka,kj,kk,km);}
fn t_kn(ko:vec3f,kp:f32)->vec3f{return min(vec3(.88f),(.45f*ko)+(vec3f(.86f,1f,.46f)*kp));}
fn t_ks(kt:vec3f,ku:vec3f,kv:vec3f,kw:f32,kx:f32)->Taf{let ld=(ku*(1f-kx))*(vec3(.07f)+kv);let le=kt*((.5f*kw)+(.5f*kx));return Taf((ku*kx)+ld,le+ld,kx);}
fn t_lf(lg:Taa,lh:Taf,li:vec3f,lj:vec3f,lk:f32,ll:f32,lm:f32)->vec3f{let lu=((lh.ah*(1f-lg.ad))*(.5f-(.5f*lk)))*(.76f+(.24f*lg.ab));let lv=lj*(((ll*(.28f+(1.1f*lm)))*(1f-(.5f*lk)))*lg.ad);return(((li*lg.ad)+lv)*lg.ae)+lu;}
fn t_lw(lx:Taa,ly:vec3f,lz:vec3f,ma:vec3f)->vec3f{let mf=(1f-lx.ab)*(1f-lx.ab);let _e13=t_ii(lx.ab,lx.ad,lz,ma);return ly*(_e13+(((1f-lx.ad)*mf)*(vec3(.066f)+(.68f*lz))));}
fn t_mg(mh:vec3f,mi:vec3f,mj:vec3f,mk:vec3f,ml:f32,mm:vec3f,mn:f32)->vec3f{let mv=mi*ml;let mw=mk*(mv+(.5f*mj));let mx=mn+(((1f-mn)*smoothstep(0f,.04f,mn))/21f);return mix(mm*(mh+mw),mh+(.5f*(mi+mv)),mx);}
fn t_my(mz:Taa)->f32{return mix(.28f*mz.ac,1f,mz.ad);}
fn t_nb(nc:f32,nd:f32)->f32{let _e4=t_iv(nc,nd,1.72f,.1f);return 1f-_e4;}
fn t_ng(nh:f32,ni:f32,nj:vec3f,nk:vec3f,nl:vec3f,nm:f32)->vec3f{let nt=.5f+(.5f*nh);let nu=1f-(ni*mix(.45f,1f,nt));let nv=mix(nk,nl,.35f+(.48f*nt));let nw=1f-(.5f*ni);let nx=((nv*vec3f(.24f,.17f,.12f))*(1f-nm))*nw;return(nj*(.72f*nu))+nx;}
fn t_ny(nz:f32,oa:f32,ob:f32,oc:f32)->f32{let oh=.5f*max(max(oc,ob*min(.21f,oa)),.000001f);let oi=max(nz-oh,0f);let oj=min(nz+oh,1f);return max(min(oj,oa)-oi,0f)/max(oj-oi,.000000000001f);}
fn t_ok(ol:vec3f,om:vec2f,on:vec2f,oo:f32,op:f32)->vec3f{let _e5=t_ex(on,on);let _e8=t_gm(ol,om,_e5,1f-op,oo);return _e8;}
fn tree_pigment(ov:f32,ow:bool,ox:vec3f,oy:vec3f,oz:vec3f,pa:vec3f,pb:vec4f,pc:f32,pd:f32,pe:vec2f,pf:vec4f,pg:f32,ph:f32)->vec3f{var face:vec3f;let _e17=t_ok(select(oy,ox,ow),vec2f(.5f,0f),pe,pg,ph);face=_e17;if(ov<.75f){let _e29=t_ny(pc,pb.w,select(0f,1f,pc>0f),pd);face=mix(select(pa,oz,ow),pb.xyz,_e29);}
let _e31=face;let _e42=t_fc(_e31,pe,pf.xy,pf.zw,.5f,vec2(0f),select(pg,0f,ov<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(pw:bool,px:vec2f,py:vec4f,pz:vec4f,qa:vec3f,qb:vec3f,qc:vec3f,qd:vec3f,qe:vec3f,qf:vec2f,qg:vec4f,qh:vec4f,qi:vec4f,qj:f32,qk:vec2f,ql:f32)->mat4x4f{var pigment:vec3f;var coat:vec3f;var local_1:bool;let rc=dpdx(qb);let rd=dpdy(qb);let re=dpdx(px);let rf=dpdy(px);let rg=abs(re)+abs(rf);let rh=select(max(rg.x,rg.y),1f,(rg.x+rg.y)==0f);let _e34=t_bn(rh,pz.w);let rj=saturate(abs(dot(qa,qc)));let _e38=t_ay(pz);let _e41=t_bb(py.z,_e38,qh.x);let rm=(qf.x-.5f)*(qg.w-qg.z);let _e53=t_cb(pw,select(qe,qd,pw),py.z,rm,_e41-1f);pigment=_e53;let _e55=pigment;let _e57=t_ok(_e55,px,qf,qi.w,ql);pigment=_e57;let _e62=t_co(qh.y,py.z,_e38.x,pz.w,_e34);let _e65=t_ex(qf,qf);let _e67=t_ga(_e62,1f-ql,_e65,qi.w);let rn=_e67.x;let _e73=t_eg(pw,qk.x,rn,qk.y,0f,0f);coat=_e73;if(qh.z>0f){local_1=!(pw);}else{local_1=false;}
let _e82=local_1;if _e82{let _e83=pigment;let _e86=t_dt(_e83,qh.z,rj,_e38.y,_e34);pigment=_e86;let _e95=t_eg(false,qk.x,rn,qk.y,qh.z,_e38.y*(1f-_e34));coat=_e95;}
let _e96=pigment;let _e104=t_fc(_e96,qf,qg.xy,qg.zw,.5f,vec2(0f),qi.w,0f);let _e107=fwidth(pz.z);let _e109=t_bs(pz.z,_e107,qh.w);let rp=mix(_e109,qj,smoothstep(.5f,2f,rh));let rq=clamp((_e104*_e41)+(rp*qi.xyz),vec3(0f),vec3(1f));let _e123=t_bi(_e34,rj);let _e130=t_hf(qa,rc,rd,re,rf,py.xy,vec2(0f),select(-1f,1f,pw),_e123);let _e132=coat.y;let _e135=coat.x;let _e138=coat.z;return mat4x4f(vec4f(rq,_e132),vec4f(_e130,_e135),vec4(_e138),vec4(0f));}
fn tree_tissue(rt:f32,ru:vec4f,rv:vec4f,rw:f32)->vec3f{if(rt<.25f){return vec3(0f);}
let sb=rt<.75f;let _e16=t_db(select(ru,rv,sb),rw/(1f+rw),1f,sb,0f);return _e16;}
fn tree_through(sc:f32,sd:vec3f,se:vec3f,sf:vec3f,sg:vec3f,sh:vec3f,si:f32,sj:f32)->vec3f{if(sc<.25f){return vec3(0f);}
let ss=dot(sf,sh);let _e13=t_at(ss,si);let _e21=t_jf(sf,sg,sh,vec3(1f),vec3(0f),se,sj);return(sd*(_e13-saturate(ss)))+_e21;}
fn tree_shade(st:f32,su:vec4f)->Taa{let sx=1f-st;let _e7=t_iv(sx,su.z,1.65f,.12f);let _e10=t_jz(sx,_e7,su.xy,su.z);return _e10;}
fn tree_ambient(sy:f32,sz:f32,ta:f32,tb:vec3f,tc:vec3f,td:vec3f,te:vec4f,tf:f32,tg:f32,th:vec3f,ti:vec3f,tj:vec3f,tk:vec3f,tl:f32)->vec3f{if(sy<.25f){let _e19=t_nb(1f-sz,te.x);let _e21=t_ng(ta,_e19,th,tj,tk*td,tl);return tb*_e21;}
let _e23=tree_shade(sz,te);let ub=ti*_e23.ae;let _e27=t_kn(td,te.w);let _e30=t_ks(tj,ub,_e27,_e23.ac,_e23.ad);let _e33=t_lf(_e23,_e30,th,ub,ta,te.w,0f);let _e34=t_lw(_e23,ub,_e27,tc);let ue=_e33+_e34;let uf=mix(_e30.ag,_e30.ah,.5f+(.5f*ta));let _e48=t_mg(tj,ub,tk,_e27,_e23.ad,tb,tg);return((tb*ue)+((tc*uf)*tf))+_e48;}
fn tree_reflected(ug:f32,uh:f32,ui:vec4f,uj:f32)->f32{if(ug<.25f){let _e9=t_nb(1f-uh,ui.x);return 1f-_e9;}
let _e12=tree_shade(uh,ui);let _e13=t_my(_e12);return(_e13*uj)/.04f;}`;
