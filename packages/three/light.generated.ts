/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;vec3 t_am(vec3 an,float ao){vec3 ar=vec3(.5773503);float as=ao*6.2831855;return((an*cos(as))+(cross(ar,an)*sin(as)))+((ar*dot(ar,an))*(1.0-cos(as)));}
float t_at(float au,float av){if(av<=.0){return max(au,.0);}
return max(au+av,.0)/(1.0+av);}
vec2 t_ay(vec4 az){return(az.xy-vec2(.5019608))/vec2(.49);}
float t_bb(float bc,float bd){return smoothstep(.06,.6,bc*(1.0+bd));}
float t_bg(float bh,float bi,float bj){float bn=.5+((.5*bj)/(bj+.025));float bo=max(bi,.002);return(1.0-smoothstep(bn-bo,bn+bo,bh))*min(1.0,1024.0*bj);}
vec3 t_bp(bool bq,vec3 br,float bs,float bt,float bu){vec3 ca=vec3(1.0,.78,.32);vec3 cb=br*(vec3(1.0)+(vec3(.75,.12,-.36)*(bt+(.45*bu))));return mix(cb,ca*(.08+max(br.y,br.x)),(bq?.52:.65)*bs);}
float t_cc(float cd,float ce,float cf,float cg,float ch){float cn=clamp(((1.0-(.83*sqrt(cd)))+(.12*ce))+(.16*cf),.24,1.0);float co=min(1.0,(cn*cn)+cg);return sqrt(mix(co,1.0,ch));}
vec3 t_cp(vec4 cq,float cr,float cs,bool ct,float cu){float da=cr/max(1.0-cr,.001);float db=ct?1.0:smoothstep(.0,.02,cs);float dc=max(cq.x,max(cq.y,cq.z));float dd=.12*(1.0-dc);vec3 de=cq.xyz*inversesqrt((dc*dc)+(dd*dd));float df=clamp((cq.x-max(cq.y,cq.z))/max(.06,cq.x),.0,1.0);vec3 dg=de*vec3(1.0,1.0-(.8*df),1.0);return dg*(((cq.w*exp(-(da)))*db)*(1.0-(.75*clamp(cu,.0,1.0))));}
vec3 t_dh(vec3 di,float dj,float dk,float dl,float dm){if(dj==.0){return di;}
float ds=1.0-clamp(dk,.0,1.0);vec3 dt=vec3(.68,.7,.63)+vec3((.21*ds)*ds);return mix(di,dt,dj*(.8+((.09*dl)*(1.0-dm))));}
vec3 t_du(bool dv,float dw,float dx,float dy,float dz,float ea){bool local=false;if(dz>.0){local=!(dv);}else{local=false;}
bool _e12=local;if(_e12){vec3 eh=vec3(.12*dw,.94+(.05*ea),.0);return mix(vec3(.48*dw,mix(dx,1.0,.54),.35*dy),eh,dz);}
return dv?vec3(dw,dx,dy):vec3(.48*dw,mix(dx,1.0,.54),.35*dy);}
float t_ei(float ej){return abs((2.0*fract(ej))-1.0);}
vec2 t_el(vec2 em,vec2 en){float _e9=t_ei((em.x*3.1)+(en.y*5.7));float _e17=t_ei((em.y*4.3)+(en.x*2.9));return vec2(_e9,_e17);}
vec3 t_eq(vec3 er,vec2 es,vec2 et,vec2 eu,float ev,vec2 ew,float ex,float ey){vec3 col=vec3(.0);float fh=ex*(1.0-clamp(ey,.0,1.0));float fi=(clamp(ev,.0,1.0)-.5)*2.0;float fj=mix(et.x,et.y,es.x)+(fh*((.018*((es.x*2.0)-1.0))+(.013*ew.x)));float fk=max(.42,(1.0+mix(eu.x,eu.y,es.y))+(fh*(((.46*((es.y*2.0)-1.0))+(.24*ew.y))+(.16*fi))));vec3 fl=vec3(1.0)+(fh*((vec3(.28,.09,-.18)*ew.x)+(vec3(.08,.09,-.05)*fi)));vec3 _e76=t_am(er,fj);col=(_e76*fk)*fl;vec3 _e80=col;float fm=dot(_e80,vec3(.213,.715,.072));float _e95=t_ei((es.x*3.7)+(es.y*2.3));float fn=(fh*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(fm))*fn);vec3 _e107=col;return max(_e107,vec3(.0));}
vec2 t_fo(float fp,float fq,vec2 fr,float fs){if(fs<=.001){return vec2(fp,1.0);}
float fx=clamp(fq,.0,1.0);float fy=clamp(fp+(fs*(((.5-fx)*.14)+(((fr.x*2.0)-1.0)*.13))),.18,1.0);float fz=clamp(1.0+(fs*(((.5-fx)*.32)+(((fr.y*2.0)-1.0)*.14))),.55,1.45);return vec2(fy,fz);}
vec3 t_ga(vec3 gb,vec2 gc,vec2 gd,float ge,float gf){if(gf==.0){return gb;}
float _e11=t_ei(dot(gd,vec2(4.91,7.13)));float gl=(2.0*_e11)-1.0;float gm=(.66*gl)+(.34*((2.0*ge)-1.0));vec2 gn=gc-vec2(gd.x,(gd.y*2.0)-1.0);float go=.085*(max(.0,1.0-(6.0*dot(gn,gn)))-.12);float gp=dot(gb,vec3(.213,.715,.072));vec3 gq=(gb-vec3(gp))*((.13*((gd.y*2.0)-1.0))+(.05*gl));float gr=(go+(.24*max(gl,.0)))+(.06*ge);vec3 gs=(vec3(.52,.21,-.15)*gm)+vec3(gr);return clamp(gb+(gf*((gb*gs)+gq)),vec3(.0),vec3(1.0));}
vec3 t_gt(vec3 gu,vec3 gv,vec3 gw,vec2 gx,vec2 gy,vec2 gz,vec2 ha,float hb,float hc){float hm=(gx.x*gy.y)-(gy.x*gx.y);if(abs(hm)<=1e-12){return gu;}
float hn=sign(hm)*hb;vec2 ho=(hc>=1.0)?vec2(.0):((gz-vec2(.5019608))*((1.0-hc)/.49));vec2 hp=(ho-ha)*hn;vec3 hq=(gv*gy.y)-(gw*gx.y);vec3 hr=(gw*gx.x)-(gv*gy.x);vec3 hs=hq-(gu*dot(gu,hq));vec3 ht=hr-(gu*dot(gu,hr));vec3 hu=hs*inversesqrt(max(dot(hs,hs),1e-24));vec3 hv=ht*inversesqrt(max(dot(ht,ht),1e-24));return normalize((gu+(hp.x*hu))+(hp.y*hv));}
vec3 t_hw(float hx,float hy,vec3 hz,vec3 ia){float if_=clamp(hx,.0,1.0);float ig=clamp(1.0-hy,.0,1.0);float ih=.05+((.62*if_)*sqrt(if_));vec3 ii=mix(hz,max(ia,hz),.68);return(ig*ih)*(vec3(.01)+(.36*ii));}
float t_ij(float ik,float il,float im,float in_){float is=clamp(1.0-ik,.0,1.0);return max(1.0-((clamp(il,.0,1.0)*im)*is),in_);}
vec3 t_it(vec3 iu,vec3 iv,vec3 iw,vec3 ix,vec3 iy,vec3 iz,float ja){float ji=dot(-(iu),iw);float jj=clamp((ji+.5)/2.25,.0,1.0);float jk=clamp(-(dot(iv,iw)),.0,1.0);float jl=1.0-((.64*jk)*jk);float jm=(jj*.36)/(jl*jl);return iz*((ix*mix(jm,clamp(ji,.0,1.0),ja))+(iy*ja));}
Taa t_jn(float jo,float jp,vec2 jq,float jr){float jw=1.0-jo;float jx=1.0-(jq.y*jw);float jy=((1.0-(jq.x*jw))*jx)*jp;float jz=clamp(jr*2.4,.0,1.0);float ka=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,jo)),jz);return Taa(jo,jx,jy,ka);}
vec3 t_kb(vec3 kc,float kd){return min(vec3(.88),(.45*kc)+(vec3(.86,1.0,.46)*kd));}
Taf t_kg(vec3 kh,vec3 ki,vec3 kj,float kk,float kl){vec3 kr=(ki*(1.0-kl))*(vec3(.07)+kj);vec3 ks=kh*((.5*kk)+(.5*kl));return Taf((ki*kl)+kr,ks+kr,kl);}
vec3 t_kt(Taa ku,Taf kv,vec3 kw,vec3 kx,float ky,float kz,float la){vec3 li=((kv.ah*(1.0-ku.ad))*(.5-(.5*ky)))*(.76+(.24*ku.ab));vec3 lj=kx*(((kz*(.28+(1.1*la)))*(1.0-(.5*ky)))*ku.ad);return(((kw*ku.ad)+lj)*ku.ae)+li;}
vec3 t_lk(Taa ll,vec3 lm,vec3 ln,vec3 lo){float lt=(1.0-ll.ab)*(1.0-ll.ab);vec3 _e13=t_hw(ll.ab,ll.ad,ln,lo);return lm*(_e13+(((1.0-ll.ad)*lt)*(vec3(.066)+(.68*ln))));}
vec3 t_lu(vec3 lv,vec3 lw,vec3 lx,vec3 ly,float lz,vec3 ma,float mb){vec3 mj=lw*lz;vec3 mk=ly*(mj+(.5*lx));float ml=mb+(((1.0-mb)*smoothstep(.0,.04,mb))/21.0);return mix(ma*(lv+mk),lv+(.5*(lw+mj)),ml);}
float t_mm(Taa mn){return mix(.28*mn.ac,1.0,mn.ad);}
float t_mp(float mq,float mr){float _e4=t_ij(mq,mr,1.72,.1);return 1.0-_e4;}
vec3 t_mu(float mv,float mw,vec3 mx,vec3 my,vec3 mz,float na){float nh=.5+(.5*mv);float ni=1.0-(mw*mix(.45,1.0,nh));vec3 nj=mix(my,mz,.35+(.48*nh));float nk=1.0-(.5*mw);vec3 nl=((nj*vec3(.24,.17,.12))*(1.0-na))*nk;return(mx*(.72*ni))+nl;}
float t_nm(float nn,float no,float np,float nq){float nv=.5*max(max(nq,np*min(.21,no)),1e-6);float nw=max(nn-nv,.0);float nx=min(nn+nv,1.0);return max(min(nx,no)-nw,.0)/max(nx-nw,1e-12);}
vec3 t_ny(vec3 nz,vec2 oa,vec2 ob,float oc,float od){vec2 _e5=t_el(ob,ob);vec3 _e8=t_ga(nz,oa,_e5,1.0-od,oc);return _e8;}
vec3 tree_pigment(float oj,bool ok,vec3 ol,vec3 om,vec3 on,vec3 oo,vec4 op,float oq,float or,vec2 os,vec4 ot,float ou,float ov){vec3 face=vec3(.0);vec3 _e17=t_ny(ok?ol:om,vec2(.5,.0),os,ou,ov);face=_e17;if(oj<.75){float _e29=t_nm(oq,op.w,(oq>.0)?1.0:.0,or);face=mix(ok?on:oo,op.xyz,_e29);}
vec3 _e31=face;vec3 _e42=t_eq(_e31,os,ot.xy,ot.zw,.5,vec2(.0),(oj<.75)?.0:ou,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool pk,vec2 pl,vec4 pm,vec4 pn,vec3 po,vec3 pp,vec3 pq,vec3 pr,vec3 ps,vec2 pt,vec4 pu,vec4 pv,vec4 pw,vec2 px,float py){vec3 pigment=vec3(.0);vec3 coat=vec3(.0);bool local_1=false;vec3 qo=dFdx(pp);vec3 qp=dFdy(pp);vec2 qq=dFdx(pl);vec2 qr=dFdy(pl);vec2 qs=abs(qq)+abs(qr);float qt=((qs.x+qs.y)==.0)?1.0:max(qs.x,qs.y);float _e33=t_bb(qt,pn.w);float qv=clamp(abs(dot(po,pq)),.0,1.0);vec2 _e37=t_ay(pn);float qx=((.36*pm.z)+(.6*_e37.x))+((pv.x*_e37.y)*1.48);float qy=(pt.x-.5)*(pu.w-pu.z);vec3 _e60=t_bp(pk,pk?pr:ps,pm.z,qy,qx);pigment=_e60;vec3 _e62=pigment;vec3 _e64=t_ny(_e62,pl,pt,pw.w,py);pigment=_e64;float _e69=t_cc(pv.y,pm.z,_e37.x,pn.w,_e33);vec2 _e72=t_el(pt,pt);vec2 _e74=t_fo(_e69,1.0-py,_e72,pw.w);float qz=_e74.x;vec3 _e80=t_du(pk,px.x,qz,px.y,.0,.0);coat=_e80;if(pv.z>.0){local_1=!(pk);}else{local_1=false;}
bool _e89=local_1;if(_e89){vec3 _e90=pigment;vec3 _e93=t_dh(_e90,pv.z,qv,_e37.y,_e33);pigment=_e93;vec3 _e102=t_du(false,px.x,qz,px.y,pv.z,_e37.y*(1.0-_e33));coat=_e102;}
vec3 _e103=pigment;vec3 _e111=t_eq(_e103,pt,pu.xy,pu.zw,.5,vec2(.0),pw.w,.0);float rb=1.0-pv.w;float _e117=fwidth(pn.z);float _e119=t_bg(pn.z,_e117,pv.w);float rc=mix(_e119,1.0-(rb*rb),smoothstep(.5,2.0,qt));vec3 rd=clamp((_e111*(1.0+qx))+(rc*pw.xyz),vec3(.0),vec3(1.0));float re=1.0-((1.0-_e33)*smoothstep(.06,.42,qv));vec3 _e152=t_gt(po,qo,qp,qq,qr,pm.xy,vec2(.0),pk?1.0:-1.0,re);float _e154=coat.y;float _e157=coat.x;float _e160=coat.z;return mat4x4(vec4(rd,_e154),vec4(_e152,_e157),vec4(_e160),vec4(.0));}
vec3 tree_tissue(float rg,vec4 rh,vec4 ri,float rj){if(rg<.25){return vec3(.0);}
bool ro=rg<.75;vec3 _e16=t_cp(ro?ri:rh,rj/(1.0+rj),1.0,ro,.0);return _e16;}
vec3 tree_through(float rp,vec3 rq,vec3 rr,vec3 rs,vec3 rt,vec3 ru,float rv,float rw){if(rp<.25){return vec3(.0);}
float sf=dot(rs,ru);float _e13=t_at(sf,rv);vec3 _e21=t_it(rs,rt,ru,vec3(1.0),vec3(.0),rr,rw);return(rq*(_e13-clamp(sf,.0,1.0)))+_e21;}
Taa tree_shade(float sg,vec4 sh){float sk=1.0-sg;float _e7=t_ij(sk,sh.z,1.65,.12);Taa _e10=t_jn(sk,_e7,sh.xy,sh.z);return _e10;}
vec3 tree_ambient(float sl,float sm,float sn,vec3 so,vec3 sp,vec3 sq,vec4 sr,float ss,float st,vec3 su,vec3 sv,vec3 sw,vec3 sx,float sy){if(sl<.25){float _e19=t_mp(1.0-sm,sr.x);vec3 _e21=t_mu(sn,_e19,su,sw,sx*sq,sy);return so*_e21;}
Taa _e23=tree_shade(sm,sr);vec3 to=sv*_e23.ae;vec3 _e27=t_kb(sq,sr.w);Taf _e30=t_kg(sw,to,_e27,_e23.ac,_e23.ad);vec3 _e33=t_kt(_e23,_e30,su,to,sn,sr.w,.0);vec3 _e34=t_lk(_e23,to,_e27,sp);vec3 tr=_e33+_e34;vec3 ts=mix(_e30.ag,_e30.ah,.5+(.5*sn));vec3 _e48=t_lu(sw,to,sx,_e27,_e23.ad,so,st);return((so*tr)+((sp*ts)*ss))+_e48;}
float tree_reflected(float tt,float tu,vec4 tv,float tw){if(tt<.25){float _e9=t_mp(1.0-tu,tv.x);return 1.0-_e9;}
Taa _e12=tree_shade(tu,tv);float _e13=t_mm(_e12);return(_e13*tw)/.04;}`;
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
fn t_bb(bc:f32,bd:f32)->f32{return smoothstep(.06f,.6f,bc*(1f+bd));}
fn t_bg(bh:f32,bi:f32,bj:f32)->f32{let bn=.5f+((.5f*bj)/(bj+.025f));let bo=max(bi,.002f);return(1f-smoothstep(bn-bo,bn+bo,bh))*min(1f,1024f*bj);}
fn t_bp(bq:bool,br:vec3f,bs:f32,bt:f32,bu:f32)->vec3f{let ca=vec3f(1f,.78f,.32f);let cb=br*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(bt+(.45f*bu))));return mix(cb,ca*(.08f+max(br.y,br.x)),select(.65f,.52f,bq)*bs);}
fn t_cc(cd:f32,ce:f32,cf:f32,cg:f32,ch:f32)->f32{let cn=clamp(((1f-(.83f*sqrt(cd)))+(.12f*ce))+(.16f*cf),.24f,1f);let co=min(1f,(cn*cn)+cg);return sqrt(mix(co,1f,ch));}
fn t_cp(cq:vec4f,cr:f32,cs:f32,ct:bool,cu:f32)->vec3f{let da=cr/max(1f-cr,.001f);let db=select(smoothstep(0f,.02f,cs),1f,ct);let dc=max(cq.x,max(cq.y,cq.z));let dd=.12f*(1f-dc);let de=cq.xyz*inverseSqrt((dc*dc)+(dd*dd));let df=saturate((cq.x-max(cq.y,cq.z))/max(.06f,cq.x));let dg=de*vec3f(1f,1f-(.8f*df),1f);return dg*(((cq.w*exp(-(da)))*db)*(1f-(.75f*saturate(cu))));}
fn t_dh(di:vec3f,dj:f32,dk:f32,dl:f32,dm:f32)->vec3f{if(dj==0f){return di;}
let ds=1f-saturate(dk);let dt=vec3f(.68f,.7f,.63f)+vec3((.21f*ds)*ds);return mix(di,dt,dj*(.8f+((.09f*dl)*(1f-dm))));}
fn t_du(dv:bool,dw:f32,dx:f32,dy:f32,dz:f32,ea:f32)->vec3f{var local:bool;if(dz>0f){local=!(dv);}else{local=false;}
let _e12=local;if _e12{let eh=vec3f(.12f*dw,.94f+(.05f*ea),0f);return mix(vec3f(.48f*dw,mix(dx,1f,.54f),.35f*dy),eh,dz);}
return select(vec3f(.48f*dw,mix(dx,1f,.54f),.35f*dy),vec3f(dw,dx,dy),dv);}
fn t_ei(ej:f32)->f32{return abs((2f*fract(ej))-1f);}
fn t_el(em:vec2f,en:vec2f)->vec2f{let _e9=t_ei((em.x*3.1f)+(en.y*5.7f));let _e17=t_ei((em.y*4.3f)+(en.x*2.9f));return vec2f(_e9,_e17);}
fn t_eq(er:vec3f,es:vec2f,et:vec2f,eu:vec2f,ev:f32,ew:vec2f,ex:f32,ey:f32)->vec3f{var col:vec3f;let fh=ex*(1f-saturate(ey));let fi=(clamp(ev,0f,1f)-.5f)*2f;let fj=mix(et.x,et.y,es.x)+(fh*((.018f*((es.x*2f)-1f))+(.013f*ew.x)));let fk=max(.42f,(1f+mix(eu.x,eu.y,es.y))+(fh*(((.46f*((es.y*2f)-1f))+(.24f*ew.y))+(.16f*fi))));let fl=vec3(1f)+(fh*((vec3f(.28f,.09f,-.18f)*ew.x)+(vec3f(.08f,.09f,-.05f)*fi)));let _e76=t_am(er,fj);col=(_e76*fk)*fl;let _e80=col;let fm=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_ei((es.x*3.7f)+(es.y*2.3f));let fn_=(fh*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(fm))*fn_);let _e107=col;return max(_e107,vec3(0f));}
fn t_fo(fp:f32,fq:f32,fr:vec2f,fs:f32)->vec2f{if(fs<=.001f){return vec2f(fp,1f);}
let fx=clamp(fq,0f,1f);let fy=clamp(fp+(fs*(((.5f-fx)*.14f)+(((fr.x*2f)-1f)*.13f))),.18f,1f);let fz=clamp(1f+(fs*(((.5f-fx)*.32f)+(((fr.y*2f)-1f)*.14f))),.55f,1.45f);return vec2f(fy,fz);}
fn t_ga(gb:vec3f,gc:vec2f,gd:vec2f,ge:f32,gf:f32)->vec3f{if(gf==0f){return gb;}
let _e11=t_ei(dot(gd,vec2f(4.91f,7.13f)));let gl=(2f*_e11)-1f;let gm=(.66f*gl)+(.34f*((2f*ge)-1f));let gn=gc-vec2f(gd.x,(gd.y*2f)-1f);let go=.085f*(max(0f,1f-(6f*dot(gn,gn)))-.12f);let gp=dot(gb,vec3f(.213f,.715f,.072f));let gq=(gb-vec3(gp))*((.13f*((gd.y*2f)-1f))+(.05f*gl));let gr=(go+(.24f*max(gl,0f)))+(.06f*ge);let gs=(vec3f(.52f,.21f,-.15f)*gm)+vec3(gr);return saturate(gb+(gf*((gb*gs)+gq)));}
fn t_gt(gu:vec3f,gv:vec3f,gw:vec3f,gx:vec2f,gy:vec2f,gz:vec2f,ha:vec2f,hb:f32,hc:f32)->vec3f{let hm=(gx.x*gy.y)-(gy.x*gx.y);if(abs(hm)<=.000000000001f){return gu;}
let hn=sign(hm)*hb;let ho=select((gz-vec2(.5019608f))*((1f-hc)/.49f),vec2(0f),hc>=1f);let hp=(ho-ha)*hn;let hq=(gv*gy.y)-(gw*gx.y);let hr=(gw*gx.x)-(gv*gy.x);let hs=hq-(gu*dot(gu,hq));let ht=hr-(gu*dot(gu,hr));let hu=hs*inverseSqrt(max(dot(hs,hs),.000000000000000000000001f));let hv=ht*inverseSqrt(max(dot(ht,ht),.000000000000000000000001f));return normalize((gu+(hp.x*hu))+(hp.y*hv));}
fn t_hw(hx:f32,hy:f32,hz:vec3f,ia:vec3f)->vec3f{let if_=clamp(hx,0f,1f);let ig=clamp(1f-hy,0f,1f);let ih=.05f+((.62f*if_)*sqrt(if_));let ii=mix(hz,max(ia,hz),.68f);return(ig*ih)*(vec3(.01f)+(.36f*ii));}
fn t_ij(ik:f32,il:f32,im:f32,in:f32)->f32{let is=clamp(1f-ik,0f,1f);return max(1f-((clamp(il,0f,1f)*im)*is),in);}
fn t_it(iu:vec3f,iv:vec3f,iw:vec3f,ix:vec3f,iy:vec3f,iz:vec3f,ja:f32)->vec3f{let ji=dot(-(iu),iw);let jj=saturate((ji+.5f)/2.25f);let jk=saturate(-(dot(iv,iw)));let jl=1f-((.64f*jk)*jk);let jm=(jj*.36f)/(jl*jl);return iz*((ix*mix(jm,saturate(ji),ja))+(iy*ja));}
fn t_jn(jo:f32,jp:f32,jq:vec2f,jr:f32)->Taa{let jw=1f-jo;let jx=1f-(jq.y*jw);let jy=((1f-(jq.x*jw))*jx)*jp;let jz=clamp(jr*2.4f,0f,1f);let ka=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,jo)),jz);return Taa(jo,jx,jy,ka);}
fn t_kb(kc:vec3f,kd:f32)->vec3f{return min(vec3(.88f),(.45f*kc)+(vec3f(.86f,1f,.46f)*kd));}
fn t_kg(kh:vec3f,ki:vec3f,kj:vec3f,kk:f32,kl:f32)->Taf{let kr=(ki*(1f-kl))*(vec3(.07f)+kj);let ks=kh*((.5f*kk)+(.5f*kl));return Taf((ki*kl)+kr,ks+kr,kl);}
fn t_kt(ku:Taa,kv:Taf,kw:vec3f,kx:vec3f,ky:f32,kz:f32,la:f32)->vec3f{let li=((kv.ah*(1f-ku.ad))*(.5f-(.5f*ky)))*(.76f+(.24f*ku.ab));let lj=kx*(((kz*(.28f+(1.1f*la)))*(1f-(.5f*ky)))*ku.ad);return(((kw*ku.ad)+lj)*ku.ae)+li;}
fn t_lk(ll:Taa,lm:vec3f,ln:vec3f,lo:vec3f)->vec3f{let lt=(1f-ll.ab)*(1f-ll.ab);let _e13=t_hw(ll.ab,ll.ad,ln,lo);return lm*(_e13+(((1f-ll.ad)*lt)*(vec3(.066f)+(.68f*ln))));}
fn t_lu(lv:vec3f,lw:vec3f,lx:vec3f,ly:vec3f,lz:f32,ma:vec3f,mb:f32)->vec3f{let mj=lw*lz;let mk=ly*(mj+(.5f*lx));let ml=mb+(((1f-mb)*smoothstep(0f,.04f,mb))/21f);return mix(ma*(lv+mk),lv+(.5f*(lw+mj)),ml);}
fn t_mm(mn:Taa)->f32{return mix(.28f*mn.ac,1f,mn.ad);}
fn t_mp(mq:f32,mr:f32)->f32{let _e4=t_ij(mq,mr,1.72f,.1f);return 1f-_e4;}
fn t_mu(mv:f32,mw:f32,mx:vec3f,my:vec3f,mz:vec3f,na:f32)->vec3f{let nh=.5f+(.5f*mv);let ni=1f-(mw*mix(.45f,1f,nh));let nj=mix(my,mz,.35f+(.48f*nh));let nk=1f-(.5f*mw);let nl=((nj*vec3f(.24f,.17f,.12f))*(1f-na))*nk;return(mx*(.72f*ni))+nl;}
fn t_nm(nn:f32,no:f32,np:f32,nq:f32)->f32{let nv=.5f*max(max(nq,np*min(.21f,no)),.000001f);let nw=max(nn-nv,0f);let nx=min(nn+nv,1f);return max(min(nx,no)-nw,0f)/max(nx-nw,.000000000001f);}
fn t_ny(nz:vec3f,oa:vec2f,ob:vec2f,oc:f32,od:f32)->vec3f{let _e5=t_el(ob,ob);let _e8=t_ga(nz,oa,_e5,1f-od,oc);return _e8;}
fn tree_pigment(oj:f32,ok:bool,ol:vec3f,om:vec3f,on:vec3f,oo:vec3f,op:vec4f,oq:f32,or:f32,os:vec2f,ot:vec4f,ou:f32,ov:f32)->vec3f{var face:vec3f;let _e17=t_ny(select(om,ol,ok),vec2f(.5f,0f),os,ou,ov);face=_e17;if(oj<.75f){let _e29=t_nm(oq,op.w,select(0f,1f,oq>0f),or);face=mix(select(oo,on,ok),op.xyz,_e29);}
let _e31=face;let _e42=t_eq(_e31,os,ot.xy,ot.zw,.5f,vec2(0f),select(ou,0f,oj<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(pk:bool,pl:vec2f,pm:vec4f,pn:vec4f,po:vec3f,pp:vec3f,pq:vec3f,pr:vec3f,ps:vec3f,pt:vec2f,pu:vec4f,pv:vec4f,pw:vec4f,px:vec2f,py:f32)->mat4x4f{var pigment:vec3f;var coat:vec3f;var local_1:bool;let qo=dpdx(pp);let qp=dpdy(pp);let qq=dpdx(pl);let qr=dpdy(pl);let qs=abs(qq)+abs(qr);let qt=select(max(qs.x,qs.y),1f,(qs.x+qs.y)==0f);let _e33=t_bb(qt,pn.w);let qv=saturate(abs(dot(po,pq)));let _e37=t_ay(pn);let qx=((.36f*pm.z)+(.6f*_e37.x))+((pv.x*_e37.y)*1.48f);let qy=(pt.x-.5f)*(pu.w-pu.z);let _e60=t_bp(pk,select(ps,pr,pk),pm.z,qy,qx);pigment=_e60;let _e62=pigment;let _e64=t_ny(_e62,pl,pt,pw.w,py);pigment=_e64;let _e69=t_cc(pv.y,pm.z,_e37.x,pn.w,_e33);let _e72=t_el(pt,pt);let _e74=t_fo(_e69,1f-py,_e72,pw.w);let qz=_e74.x;let _e80=t_du(pk,px.x,qz,px.y,0f,0f);coat=_e80;if(pv.z>0f){local_1=!(pk);}else{local_1=false;}
let _e89=local_1;if _e89{let _e90=pigment;let _e93=t_dh(_e90,pv.z,qv,_e37.y,_e33);pigment=_e93;let _e102=t_du(false,px.x,qz,px.y,pv.z,_e37.y*(1f-_e33));coat=_e102;}
let _e103=pigment;let _e111=t_eq(_e103,pt,pu.xy,pu.zw,.5f,vec2(0f),pw.w,0f);let rb=1f-pv.w;let _e117=fwidth(pn.z);let _e119=t_bg(pn.z,_e117,pv.w);let rc=mix(_e119,1f-(rb*rb),smoothstep(.5f,2f,qt));let rd=clamp((_e111*(1f+qx))+(rc*pw.xyz),vec3(0f),vec3(1f));let re=1f-((1f-_e33)*smoothstep(.06f,.42f,qv));let _e152=t_gt(po,qo,qp,qq,qr,pm.xy,vec2(0f),select(-1f,1f,pk),re);let _e154=coat.y;let _e157=coat.x;let _e160=coat.z;return mat4x4f(vec4f(rd,_e154),vec4f(_e152,_e157),vec4(_e160),vec4(0f));}
fn tree_tissue(rg:f32,rh:vec4f,ri:vec4f,rj:f32)->vec3f{if(rg<.25f){return vec3(0f);}
let ro=rg<.75f;let _e16=t_cp(select(rh,ri,ro),rj/(1f+rj),1f,ro,0f);return _e16;}
fn tree_through(rp:f32,rq:vec3f,rr:vec3f,rs:vec3f,rt:vec3f,ru:vec3f,rv:f32,rw:f32)->vec3f{if(rp<.25f){return vec3(0f);}
let sf=dot(rs,ru);let _e13=t_at(sf,rv);let _e21=t_it(rs,rt,ru,vec3(1f),vec3(0f),rr,rw);return(rq*(_e13-saturate(sf)))+_e21;}
fn tree_shade(sg:f32,sh:vec4f)->Taa{let sk=1f-sg;let _e7=t_ij(sk,sh.z,1.65f,.12f);let _e10=t_jn(sk,_e7,sh.xy,sh.z);return _e10;}
fn tree_ambient(sl:f32,sm:f32,sn:f32,so:vec3f,sp:vec3f,sq:vec3f,sr:vec4f,ss:f32,st:f32,su:vec3f,sv:vec3f,sw:vec3f,sx:vec3f,sy:f32)->vec3f{if(sl<.25f){let _e19=t_mp(1f-sm,sr.x);let _e21=t_mu(sn,_e19,su,sw,sx*sq,sy);return so*_e21;}
let _e23=tree_shade(sm,sr);let to=sv*_e23.ae;let _e27=t_kb(sq,sr.w);let _e30=t_kg(sw,to,_e27,_e23.ac,_e23.ad);let _e33=t_kt(_e23,_e30,su,to,sn,sr.w,0f);let _e34=t_lk(_e23,to,_e27,sp);let tr=_e33+_e34;let ts=mix(_e30.ag,_e30.ah,.5f+(.5f*sn));let _e48=t_lu(sw,to,sx,_e27,_e23.ad,so,st);return((so*tr)+((sp*ts)*ss))+_e48;}
fn tree_reflected(tt:f32,tu:f32,tv:vec4f,tw:f32)->f32{if(tt<.25f){let _e9=t_mp(1f-tu,tv.x);return 1f-_e9;}
let _e12=tree_shade(tu,tv);let _e13=t_mm(_e12);return(_e13*tw)/.04f;}`;
