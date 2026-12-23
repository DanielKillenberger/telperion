/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;vec3 t_am(vec3 an,float ao){vec3 ar=vec3(.5773503);float as=ao*6.2831855;return((an*cos(as))+(cross(ar,an)*sin(as)))+((ar*dot(ar,an))*(1.0-cos(as)));}
float t_at(float au,float av){if(av<=.0){return max(au,.0);}
return max(au+av,.0)/(1.0+av);}
vec2 t_ay(vec4 az){return(az.xy-vec2(.5019608))/vec2(.49);}
float t_bb(float bc,vec2 bd,float be){return((1.0+(.36*bc))+(.6*bd.x))+((be*bd.y)*1.48);}
float t_bi(float bj,vec2 bk){return(bj-.5)*(bk.y-bk.x);}
float t_bn(float bo,float bp,float bq){return mix(bo,bp,smoothstep(.5,2.0,bq));}
vec3 t_bu(vec3 bv,float bw,vec3 bx){return clamp((bv*bw)+bx,vec3(.0),vec3(1.0));}
float t_cb(float cc,float cd){return 1.0-((1.0-cc)*smoothstep(.06,.42,cd));}
float t_cg(float ch,float ci){return smoothstep(.06,.6,ch*(1.0+ci));}
float t_cl(float cm,float cn,float co){float cs=.5+((.5*co)/(co+.025));float ct=max(cn,.002);return(1.0-smoothstep(cs-ct,cs+ct,cm))*min(1.0,1024.0*co);}
vec3 t_cu(bool cv,vec3 cw,float cx,float cy,float cz){vec3 df=vec3(1.0,.78,.32);vec3 dg=cw*(vec3(1.0)+(vec3(.75,.12,-.36)*(cy+(.45*cz))));return mix(dg,df*(.08+max(cw.y,cw.x)),(cv?.52:.65)*cx);}
float t_dh(float di,float dj,float dk,float dl,float dm){float ds=clamp(((1.0-(.83*sqrt(di)))+(.12*dj))+(.16*dk),.24,1.0);float dt=min(1.0,(ds*ds)+dl);return sqrt(mix(dt,1.0,dm));}
vec3 t_du(vec4 dv,float dw,float dx,bool dy,float dz){float ef=dw/max(1.0-dw,.001);float eg=dy?1.0:smoothstep(.0,.02,dx);float eh=max(dv.x,max(dv.y,dv.z));float ei=.12*(1.0-eh);vec3 ej=dv.xyz*inversesqrt((eh*eh)+(ei*ei));float ek=clamp((dv.x-max(dv.y,dv.z))/max(.06,dv.x),.0,1.0);vec3 el=ej*vec3(1.0,1.0-(.8*ek),1.0);return el*(((dv.w*exp(-(ef)))*eg)*(1.0-(.75*clamp(dz,.0,1.0))));}
vec3 t_em(vec3 en,float eo,float ep,float eq,float er){if(eo==.0){return en;}
float ex=1.0-clamp(ep,.0,1.0);vec3 ey=vec3(.68,.7,.63)+vec3((.21*ex)*ex);return mix(en,ey,eo*(.8+((.09*eq)*(1.0-er))));}
vec3 t_ez(bool fa,float fb,float fc,float fd,float fe,float ff){bool local=false;if(fe>.0){local=!(fa);}else{local=false;}
bool _e12=local;if(_e12){vec3 fm=vec3(.12*fb,.94+(.05*ff),.0);return mix(vec3(.48*fb,mix(fc,1.0,.54),.35*fd),fm,fe);}
return fa?vec3(fb,fc,fd):vec3(.48*fb,mix(fc,1.0,.54),.35*fd);}
float t_fn(float fo){return abs((2.0*fract(fo))-1.0);}
vec2 t_fq(vec2 fr,vec2 fs){float _e9=t_fn((fr.x*3.1)+(fs.y*5.7));float _e17=t_fn((fr.y*4.3)+(fs.x*2.9));return vec2(_e9,_e17);}
vec3 t_fv(vec3 fw,vec2 fx,vec2 fy,vec2 fz,float ga,vec2 gb,float gc,float gd){vec3 col=vec3(.0);float gm=gc*(1.0-clamp(gd,.0,1.0));float gn=(clamp(ga,.0,1.0)-.5)*2.0;float go=mix(fy.x,fy.y,fx.x)+(gm*((.018*((fx.x*2.0)-1.0))+(.013*gb.x)));float gp=max(.42,(1.0+mix(fz.x,fz.y,fx.y))+(gm*(((.46*((fx.y*2.0)-1.0))+(.24*gb.y))+(.16*gn))));vec3 gq=vec3(1.0)+(gm*((vec3(.28,.09,-.18)*gb.x)+(vec3(.08,.09,-.05)*gn)));vec3 _e76=t_am(fw,go);col=(_e76*gp)*gq;vec3 _e80=col;float gr=dot(_e80,vec3(.213,.715,.072));float _e95=t_fn((fx.x*3.7)+(fx.y*2.3));float gs=(gm*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(gr))*gs);vec3 _e107=col;return max(_e107,vec3(.0));}
vec2 t_gt(float gu,float gv,vec2 gw,float gx){if(gx<=.001){return vec2(gu,1.0);}
float hc=clamp(gv,.0,1.0);float hd=clamp(gu+(gx*(((.5-hc)*.14)+(((gw.x*2.0)-1.0)*.13))),.18,1.0);float he=clamp(1.0+(gx*(((.5-hc)*.32)+(((gw.y*2.0)-1.0)*.14))),.55,1.45);return vec2(hd,he);}
vec3 t_hf(vec3 hg,vec2 hh,vec2 hi,float hj,float hk){if(hk==.0){return hg;}
float _e11=t_fn(dot(hi,vec2(4.91,7.13)));float hq=(2.0*_e11)-1.0;float hr=(.66*hq)+(.34*((2.0*hj)-1.0));vec2 hs=hh-vec2(hi.x,(hi.y*2.0)-1.0);float ht=.085*(max(.0,1.0-(6.0*dot(hs,hs)))-.12);float hu=dot(hg,vec3(.213,.715,.072));vec3 hv=(hg-vec3(hu))*((.13*((hi.y*2.0)-1.0))+(.05*hq));float hw=(ht+(.24*max(hq,.0)))+(.06*hj);vec3 hx=(vec3(.52,.21,-.15)*hr)+vec3(hw);return clamp(hg+(hk*((hg*hx)+hv)),vec3(.0),vec3(1.0));}
vec3 t_hy(vec3 hz,vec3 ia,vec3 ib,vec2 ic,vec2 id,vec2 ie,vec2 if_,float ig,float ih){float ir=(ic.x*id.y)-(id.x*ic.y);if(abs(ir)<=1e-12){return hz;}
float is=sign(ir)*ig;vec2 it=(ih>=1.0)?vec2(.0):((ie-vec2(.5019608))*((1.0-ih)/.49));vec2 iu=(it-if_)*is;vec3 iv=(ia*id.y)-(ib*ic.y);vec3 iw=(ib*ic.x)-(ia*id.x);vec3 ix=iv-(hz*dot(hz,iv));vec3 iy=iw-(hz*dot(hz,iw));vec3 iz=ix*inversesqrt(max(dot(ix,ix),1e-24));vec3 ja=iy*inversesqrt(max(dot(iy,iy),1e-24));return normalize((hz+(iu.x*iz))+(iu.y*ja));}
vec3 t_jb(float jc,float jd,vec3 je,vec3 jf){float jk=clamp(jc,.0,1.0);float jl=clamp(1.0-jd,.0,1.0);float jm=.05+((.62*jk)*sqrt(jk));vec3 jn=mix(je,max(jf,je),.68);return(jl*jm)*(vec3(.01)+(.36*jn));}
float t_jo(float jp,float jq,float jr,float js){float jx=clamp(1.0-jp,.0,1.0);return max(1.0-((clamp(jq,.0,1.0)*jr)*jx),js);}
vec3 t_jy(vec3 jz,vec3 ka,vec3 kb,vec3 kc,vec3 kd,vec3 ke,float kf){float kn=dot(-(jz),kb);float ko=clamp((kn+.5)/2.25,.0,1.0);float kp=clamp(-(dot(ka,kb)),.0,1.0);float kq=1.0-((.64*kp)*kp);float kr=(ko*.36)/(kq*kq);return ke*((kc*mix(kr,clamp(kn,.0,1.0),kf))+(kd*kf));}
Taa t_ks(float kt,float ku,vec2 kv,float kw){float lb=1.0-kt;float lc=1.0-(kv.y*lb);float ld=((1.0-(kv.x*lb))*lc)*ku;float le=clamp(kw*2.4,.0,1.0);float lf=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,kt)),le);return Taa(kt,lc,ld,lf);}
vec3 t_lg(vec3 lh,float li){return min(vec3(.88),(.45*lh)+(vec3(.86,1.0,.46)*li));}
Taf t_ll(vec3 lm,vec3 ln,vec3 lo,float lp,float lq){vec3 lw=(ln*(1.0-lq))*(vec3(.07)+lo);vec3 lx=lm*((.5*lp)+(.5*lq));return Taf((ln*lq)+lw,lx+lw,lq);}
vec3 t_ly(Taa lz,Taf ma,vec3 mb,vec3 mc,float md,float me,float mf){vec3 mn=((ma.ah*(1.0-lz.ad))*(.5-(.5*md)))*(.76+(.24*lz.ab));vec3 mo=mc*(((me*(.28+(1.1*mf)))*(1.0-(.5*md)))*lz.ad);return(((mb*lz.ad)+mo)*lz.ae)+mn;}
vec3 t_mp(Taa mq,vec3 mr,vec3 ms,vec3 mt){float my=(1.0-mq.ab)*(1.0-mq.ab);vec3 _e13=t_jb(mq.ab,mq.ad,ms,mt);return mr*(_e13+(((1.0-mq.ad)*my)*(vec3(.066)+(.68*ms))));}
vec3 t_mz(vec3 na,vec3 nb,vec3 nc,vec3 nd,float ne,vec3 nf,float ng){vec3 no=nb*ne;vec3 np=nd*(no+(.5*nc));float nq=ng+(((1.0-ng)*smoothstep(.0,.04,ng))/21.0);return mix(nf*(na+np),na+(.5*(nb+no)),nq);}
float t_nr(Taa ns){return mix(.28*ns.ac,1.0,ns.ad);}
float t_nu(float nv,float nw){float _e4=t_jo(nv,nw,1.72,.1);return 1.0-_e4;}
float t_nz(float oa,float ob){float _e4=t_jo(oa,ob,1.65,.12);return _e4;}
vec3 t_oe(float of,float og,vec3 oh,vec3 oi,vec3 oj,float ok){float or=.5+(.5*of);float os=1.0-(og*mix(.45,1.0,or));vec3 ot=mix(oi,oj,.35+(.48*or));float ou=1.0-(.5*og);vec3 ov=((ot*vec3(.24,.17,.12))*(1.0-ok))*ou;return(oh*(.72*os))+ov;}
float t_ow(float ox,float oy,float oz,float pa){float pf=.5*max(max(pa,oz*min(.21,oy)),1e-6);float pg=max(ox-pf,.0);float ph=min(ox+pf,1.0);return max(min(ph,oy)-pg,.0)/max(ph-pg,1e-12);}
vec3 t_pi(vec3 pj,vec2 pk,vec2 pl,float pm,float pn){vec2 _e5=t_fq(pl,pl);vec3 _e8=t_hf(pj,pk,_e5,1.0-pn,pm);return _e8;}
vec3 tree_pigment(float pt,bool pu,vec3 pv,vec3 pw,vec3 px,vec3 py,vec4 pz,float qa,float qb,vec2 qc,vec4 qd,float qe,float qf){vec3 face=vec3(.0);vec3 _e17=t_pi(pu?pv:pw,vec2(.5,.0),qc,qe,qf);face=_e17;if(pt<.75){float _e29=t_ow(qa,pz.w,(qa>.0)?1.0:.0,qb);face=mix(pu?px:py,pz.xyz,_e29);}
vec3 _e31=face;vec3 _e42=t_fv(_e31,qc,qd.xy,qd.zw,.5,vec2(.0),(pt<.75)?.0:qe,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool qu,vec2 qv,vec4 qw,vec4 qx,vec3 qy,vec3 qz,vec3 ra,vec3 rb,vec3 rc,vec2 rd,vec4 re,vec4 rf,vec4 rg,float rh,vec2 ri,float rj){vec3 pigment=vec3(.0);vec3 coat=vec3(.0);bool local_1=false;vec3 sa=dFdx(qz);vec3 sb=dFdy(qz);vec2 sc=dFdx(qv);vec2 sd=dFdy(qv);vec2 se=abs(sc)+abs(sd);float sf=((se.x+se.y)==.0)?1.0:max(se.x,se.y);float _e34=t_cg(sf,qx.w);float sh=clamp(abs(dot(qy,ra)),.0,1.0);vec2 _e38=t_ay(qx);float _e41=t_bb(qw.z,_e38,rf.x);float _e44=t_bi(rd.x,re.zw);vec3 _e49=t_cu(qu,qu?rb:rc,qw.z,_e44,_e41-1.0);pigment=_e49;vec3 _e51=pigment;vec3 _e53=t_pi(_e51,qv,rd,rg.w,rj);pigment=_e53;float _e58=t_dh(rf.y,qw.z,_e38.x,qx.w,_e34);vec2 _e61=t_fq(rd,rd);vec2 _e63=t_gt(_e58,1.0-rj,_e61,rg.w);float sl=_e63.x;vec3 _e69=t_ez(qu,ri.x,sl,ri.y,.0,.0);coat=_e69;if(rf.z>.0){local_1=!(qu);}else{local_1=false;}
bool _e78=local_1;if(_e78){vec3 _e79=pigment;vec3 _e82=t_em(_e79,rf.z,sh,_e38.y,_e34);pigment=_e82;vec3 _e91=t_ez(false,ri.x,sl,ri.y,rf.z,_e38.y*(1.0-_e34));coat=_e91;}
vec3 _e92=pigment;vec3 _e100=t_fv(_e92,rd,re.xy,re.zw,.5,vec2(.0),rg.w,.0);float _e103=fwidth(qx.z);float _e105=t_cl(qx.z,_e103,rf.w);float _e106=t_bn(_e105,rh,sf);vec3 _e109=t_bu(_e100,_e41,_e106*rg.xyz);float _e110=t_cb(_e34,sh);vec3 _e117=t_hy(qy,sa,sb,sc,sd,qw.xy,vec2(.0),qu?1.0:-1.0,_e110);float _e119=coat.y;float _e122=coat.x;float _e125=coat.z;return mat4x4(vec4(_e109,_e119),vec4(_e117,_e122),vec4(_e125),vec4(.0));}
vec3 tree_tissue(float sr,vec4 ss,vec4 st,float su){if(sr<.25){return vec3(.0);}
bool sz=sr<.75;vec3 _e16=t_du(sz?st:ss,su/(1.0+su),1.0,sz,.0);return _e16;}
vec3 tree_through(float ta,vec3 tb,vec3 tc,vec3 td,vec3 te,vec3 tf,float tg,float th){if(ta<.25){return vec3(.0);}
float tq=dot(td,tf);float _e13=t_at(tq,tg);vec3 _e21=t_jy(td,te,tf,vec3(1.0),vec3(.0),tc,th);return(tb*(_e13-clamp(tq,.0,1.0)))+_e21;}
Taa tree_shade(float tr,vec4 ts){float tv=1.0-tr;float _e5=t_nz(tv,ts.z);Taa _e8=t_ks(tv,_e5,ts.xy,ts.z);return _e8;}
vec3 tree_ambient(float tw,float tx,float ty,vec3 tz,vec3 ua,vec3 ub,vec4 uc,float ud,float ue,vec3 uf,vec3 ug,vec3 uh,vec3 ui,float uj){if(tw<.25){float _e19=t_nu(1.0-tx,uc.x);vec3 _e21=t_oe(ty,_e19,uf,uh,ui*ub,uj);return tz*_e21;}
Taa _e23=tree_shade(tx,uc);vec3 uz=ug*_e23.ae;vec3 _e27=t_lg(ub,uc.w);Taf _e30=t_ll(uh,uz,_e27,_e23.ac,_e23.ad);vec3 _e33=t_ly(_e23,_e30,uf,uz,ty,uc.w,.0);vec3 _e34=t_mp(_e23,uz,_e27,ua);vec3 vc=_e33+_e34;vec3 vd=mix(_e30.ag,_e30.ah,.5+(.5*ty));vec3 _e48=t_mz(uh,uz,ui,_e27,_e23.ad,tz,ue);return((tz*vc)+((ua*vd)*ud))+_e48;}
float tree_reflected(float ve,float vf,vec4 vg,float vh){if(ve<.25){float _e9=t_nu(1.0-vf,vg.x);return 1.0-_e9;}
Taa _e12=tree_shade(vf,vg);float _e13=t_nr(_e12);return(_e13*vh)/.04;}`;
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
fn t_bi(bj:f32,bk:vec2f)->f32{return(bj-.5f)*(bk.y-bk.x);}
fn t_bn(bo:f32,bp:f32,bq:f32)->f32{return mix(bo,bp,smoothstep(.5f,2f,bq));}
fn t_bu(bv:vec3f,bw:f32,bx:vec3f)->vec3f{return clamp((bv*bw)+bx,vec3(0f),vec3(1f));}
fn t_cb(cc:f32,cd:f32)->f32{return 1f-((1f-cc)*smoothstep(.06f,.42f,cd));}
fn t_cg(ch:f32,ci:f32)->f32{return smoothstep(.06f,.6f,ch*(1f+ci));}
fn t_cl(cm:f32,cn:f32,co:f32)->f32{let cs=.5f+((.5f*co)/(co+.025f));let ct=max(cn,.002f);return(1f-smoothstep(cs-ct,cs+ct,cm))*min(1f,1024f*co);}
fn t_cu(cv:bool,cw:vec3f,cx:f32,cy:f32,cz:f32)->vec3f{let df=vec3f(1f,.78f,.32f);let dg=cw*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(cy+(.45f*cz))));return mix(dg,df*(.08f+max(cw.y,cw.x)),select(.65f,.52f,cv)*cx);}
fn t_dh(di:f32,dj:f32,dk:f32,dl:f32,dm:f32)->f32{let ds=clamp(((1f-(.83f*sqrt(di)))+(.12f*dj))+(.16f*dk),.24f,1f);let dt=min(1f,(ds*ds)+dl);return sqrt(mix(dt,1f,dm));}
fn t_du(dv:vec4f,dw:f32,dx:f32,dy:bool,dz:f32)->vec3f{let ef=dw/max(1f-dw,.001f);let eg=select(smoothstep(0f,.02f,dx),1f,dy);let eh=max(dv.x,max(dv.y,dv.z));let ei=.12f*(1f-eh);let ej=dv.xyz*inverseSqrt((eh*eh)+(ei*ei));let ek=saturate((dv.x-max(dv.y,dv.z))/max(.06f,dv.x));let el=ej*vec3f(1f,1f-(.8f*ek),1f);return el*(((dv.w*exp(-(ef)))*eg)*(1f-(.75f*saturate(dz))));}
fn t_em(en:vec3f,eo:f32,ep:f32,eq:f32,er:f32)->vec3f{if(eo==0f){return en;}
let ex=1f-saturate(ep);let ey=vec3f(.68f,.7f,.63f)+vec3((.21f*ex)*ex);return mix(en,ey,eo*(.8f+((.09f*eq)*(1f-er))));}
fn t_ez(fa:bool,fb:f32,fc:f32,fd:f32,fe:f32,ff:f32)->vec3f{var local:bool;if(fe>0f){local=!(fa);}else{local=false;}
let _e12=local;if _e12{let fm=vec3f(.12f*fb,.94f+(.05f*ff),0f);return mix(vec3f(.48f*fb,mix(fc,1f,.54f),.35f*fd),fm,fe);}
return select(vec3f(.48f*fb,mix(fc,1f,.54f),.35f*fd),vec3f(fb,fc,fd),fa);}
fn t_fn(fo:f32)->f32{return abs((2f*fract(fo))-1f);}
fn t_fq(fr:vec2f,fs:vec2f)->vec2f{let _e9=t_fn((fr.x*3.1f)+(fs.y*5.7f));let _e17=t_fn((fr.y*4.3f)+(fs.x*2.9f));return vec2f(_e9,_e17);}
fn t_fv(fw:vec3f,fx:vec2f,fy:vec2f,fz:vec2f,ga:f32,gb:vec2f,gc:f32,gd:f32)->vec3f{var col:vec3f;let gm=gc*(1f-saturate(gd));let gn=(clamp(ga,0f,1f)-.5f)*2f;let go=mix(fy.x,fy.y,fx.x)+(gm*((.018f*((fx.x*2f)-1f))+(.013f*gb.x)));let gp=max(.42f,(1f+mix(fz.x,fz.y,fx.y))+(gm*(((.46f*((fx.y*2f)-1f))+(.24f*gb.y))+(.16f*gn))));let gq=vec3(1f)+(gm*((vec3f(.28f,.09f,-.18f)*gb.x)+(vec3f(.08f,.09f,-.05f)*gn)));let _e76=t_am(fw,go);col=(_e76*gp)*gq;let _e80=col;let gr=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_fn((fx.x*3.7f)+(fx.y*2.3f));let gs=(gm*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(gr))*gs);let _e107=col;return max(_e107,vec3(0f));}
fn t_gt(gu:f32,gv:f32,gw:vec2f,gx:f32)->vec2f{if(gx<=.001f){return vec2f(gu,1f);}
let hc=clamp(gv,0f,1f);let hd=clamp(gu+(gx*(((.5f-hc)*.14f)+(((gw.x*2f)-1f)*.13f))),.18f,1f);let he=clamp(1f+(gx*(((.5f-hc)*.32f)+(((gw.y*2f)-1f)*.14f))),.55f,1.45f);return vec2f(hd,he);}
fn t_hf(hg:vec3f,hh:vec2f,hi:vec2f,hj:f32,hk:f32)->vec3f{if(hk==0f){return hg;}
let _e11=t_fn(dot(hi,vec2f(4.91f,7.13f)));let hq=(2f*_e11)-1f;let hr=(.66f*hq)+(.34f*((2f*hj)-1f));let hs=hh-vec2f(hi.x,(hi.y*2f)-1f);let ht=.085f*(max(0f,1f-(6f*dot(hs,hs)))-.12f);let hu=dot(hg,vec3f(.213f,.715f,.072f));let hv=(hg-vec3(hu))*((.13f*((hi.y*2f)-1f))+(.05f*hq));let hw=(ht+(.24f*max(hq,0f)))+(.06f*hj);let hx=(vec3f(.52f,.21f,-.15f)*hr)+vec3(hw);return saturate(hg+(hk*((hg*hx)+hv)));}
fn t_hy(hz:vec3f,ia:vec3f,ib:vec3f,ic:vec2f,id:vec2f,ie:vec2f,if_:vec2f,ig:f32,ih:f32)->vec3f{let ir=(ic.x*id.y)-(id.x*ic.y);if(abs(ir)<=.000000000001f){return hz;}
let is=sign(ir)*ig;let it=select((ie-vec2(.5019608f))*((1f-ih)/.49f),vec2(0f),ih>=1f);let iu=(it-if_)*is;let iv=(ia*id.y)-(ib*ic.y);let iw=(ib*ic.x)-(ia*id.x);let ix=iv-(hz*dot(hz,iv));let iy=iw-(hz*dot(hz,iw));let iz=ix*inverseSqrt(max(dot(ix,ix),.000000000000000000000001f));let ja=iy*inverseSqrt(max(dot(iy,iy),.000000000000000000000001f));return normalize((hz+(iu.x*iz))+(iu.y*ja));}
fn t_jb(jc:f32,jd:f32,je:vec3f,jf:vec3f)->vec3f{let jk=clamp(jc,0f,1f);let jl=clamp(1f-jd,0f,1f);let jm=.05f+((.62f*jk)*sqrt(jk));let jn=mix(je,max(jf,je),.68f);return(jl*jm)*(vec3(.01f)+(.36f*jn));}
fn t_jo(jp:f32,jq:f32,jr:f32,js:f32)->f32{let jx=clamp(1f-jp,0f,1f);return max(1f-((clamp(jq,0f,1f)*jr)*jx),js);}
fn t_jy(jz:vec3f,ka:vec3f,kb:vec3f,kc:vec3f,kd:vec3f,ke:vec3f,kf:f32)->vec3f{let kn=dot(-(jz),kb);let ko=saturate((kn+.5f)/2.25f);let kp=saturate(-(dot(ka,kb)));let kq=1f-((.64f*kp)*kp);let kr=(ko*.36f)/(kq*kq);return ke*((kc*mix(kr,saturate(kn),kf))+(kd*kf));}
fn t_ks(kt:f32,ku:f32,kv:vec2f,kw:f32)->Taa{let lb=1f-kt;let lc=1f-(kv.y*lb);let ld=((1f-(kv.x*lb))*lc)*ku;let le=clamp(kw*2.4f,0f,1f);let lf=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,kt)),le);return Taa(kt,lc,ld,lf);}
fn t_lg(lh:vec3f,li:f32)->vec3f{return min(vec3(.88f),(.45f*lh)+(vec3f(.86f,1f,.46f)*li));}
fn t_ll(lm:vec3f,ln:vec3f,lo:vec3f,lp:f32,lq:f32)->Taf{let lw=(ln*(1f-lq))*(vec3(.07f)+lo);let lx=lm*((.5f*lp)+(.5f*lq));return Taf((ln*lq)+lw,lx+lw,lq);}
fn t_ly(lz:Taa,ma:Taf,mb:vec3f,mc:vec3f,md:f32,me:f32,mf:f32)->vec3f{let mn=((ma.ah*(1f-lz.ad))*(.5f-(.5f*md)))*(.76f+(.24f*lz.ab));let mo=mc*(((me*(.28f+(1.1f*mf)))*(1f-(.5f*md)))*lz.ad);return(((mb*lz.ad)+mo)*lz.ae)+mn;}
fn t_mp(mq:Taa,mr:vec3f,ms:vec3f,mt:vec3f)->vec3f{let my=(1f-mq.ab)*(1f-mq.ab);let _e13=t_jb(mq.ab,mq.ad,ms,mt);return mr*(_e13+(((1f-mq.ad)*my)*(vec3(.066f)+(.68f*ms))));}
fn t_mz(na:vec3f,nb:vec3f,nc:vec3f,nd:vec3f,ne:f32,nf:vec3f,ng:f32)->vec3f{let no=nb*ne;let np=nd*(no+(.5f*nc));let nq=ng+(((1f-ng)*smoothstep(0f,.04f,ng))/21f);return mix(nf*(na+np),na+(.5f*(nb+no)),nq);}
fn t_nr(ns:Taa)->f32{return mix(.28f*ns.ac,1f,ns.ad);}
fn t_nu(nv:f32,nw:f32)->f32{let _e4=t_jo(nv,nw,1.72f,.1f);return 1f-_e4;}
fn t_nz(oa:f32,ob:f32)->f32{let _e4=t_jo(oa,ob,1.65f,.12f);return _e4;}
fn t_oe(of_:f32,og:f32,oh:vec3f,oi:vec3f,oj:vec3f,ok:f32)->vec3f{let or=.5f+(.5f*of_);let os=1f-(og*mix(.45f,1f,or));let ot=mix(oi,oj,.35f+(.48f*or));let ou=1f-(.5f*og);let ov=((ot*vec3f(.24f,.17f,.12f))*(1f-ok))*ou;return(oh*(.72f*os))+ov;}
fn t_ow(ox:f32,oy:f32,oz:f32,pa:f32)->f32{let pf=.5f*max(max(pa,oz*min(.21f,oy)),.000001f);let pg=max(ox-pf,0f);let ph=min(ox+pf,1f);return max(min(ph,oy)-pg,0f)/max(ph-pg,.000000000001f);}
fn t_pi(pj:vec3f,pk:vec2f,pl:vec2f,pm:f32,pn:f32)->vec3f{let _e5=t_fq(pl,pl);let _e8=t_hf(pj,pk,_e5,1f-pn,pm);return _e8;}
fn tree_pigment(pt:f32,pu:bool,pv:vec3f,pw:vec3f,px:vec3f,py:vec3f,pz:vec4f,qa:f32,qb:f32,qc:vec2f,qd:vec4f,qe:f32,qf:f32)->vec3f{var face:vec3f;let _e17=t_pi(select(pw,pv,pu),vec2f(.5f,0f),qc,qe,qf);face=_e17;if(pt<.75f){let _e29=t_ow(qa,pz.w,select(0f,1f,qa>0f),qb);face=mix(select(py,px,pu),pz.xyz,_e29);}
let _e31=face;let _e42=t_fv(_e31,qc,qd.xy,qd.zw,.5f,vec2(0f),select(qe,0f,pt<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(qu:bool,qv:vec2f,qw:vec4f,qx:vec4f,qy:vec3f,qz:vec3f,ra:vec3f,rb:vec3f,rc:vec3f,rd:vec2f,re:vec4f,rf:vec4f,rg:vec4f,rh:f32,ri:vec2f,rj:f32)->mat4x4f{var pigment:vec3f;var coat:vec3f;var local_1:bool;let sa=dpdx(qz);let sb=dpdy(qz);let sc=dpdx(qv);let sd=dpdy(qv);let se=abs(sc)+abs(sd);let sf=select(max(se.x,se.y),1f,(se.x+se.y)==0f);let _e34=t_cg(sf,qx.w);let sh=saturate(abs(dot(qy,ra)));let _e38=t_ay(qx);let _e41=t_bb(qw.z,_e38,rf.x);let _e44=t_bi(rd.x,re.zw);let _e49=t_cu(qu,select(rc,rb,qu),qw.z,_e44,_e41-1f);pigment=_e49;let _e51=pigment;let _e53=t_pi(_e51,qv,rd,rg.w,rj);pigment=_e53;let _e58=t_dh(rf.y,qw.z,_e38.x,qx.w,_e34);let _e61=t_fq(rd,rd);let _e63=t_gt(_e58,1f-rj,_e61,rg.w);let sl=_e63.x;let _e69=t_ez(qu,ri.x,sl,ri.y,0f,0f);coat=_e69;if(rf.z>0f){local_1=!(qu);}else{local_1=false;}
let _e78=local_1;if _e78{let _e79=pigment;let _e82=t_em(_e79,rf.z,sh,_e38.y,_e34);pigment=_e82;let _e91=t_ez(false,ri.x,sl,ri.y,rf.z,_e38.y*(1f-_e34));coat=_e91;}
let _e92=pigment;let _e100=t_fv(_e92,rd,re.xy,re.zw,.5f,vec2(0f),rg.w,0f);let _e103=fwidth(qx.z);let _e105=t_cl(qx.z,_e103,rf.w);let _e106=t_bn(_e105,rh,sf);let _e109=t_bu(_e100,_e41,_e106*rg.xyz);let _e110=t_cb(_e34,sh);let _e117=t_hy(qy,sa,sb,sc,sd,qw.xy,vec2(0f),select(-1f,1f,qu),_e110);let _e119=coat.y;let _e122=coat.x;let _e125=coat.z;return mat4x4f(vec4f(_e109,_e119),vec4f(_e117,_e122),vec4(_e125),vec4(0f));}
fn tree_tissue(sr:f32,ss:vec4f,st:vec4f,su:f32)->vec3f{if(sr<.25f){return vec3(0f);}
let sz=sr<.75f;let _e16=t_du(select(ss,st,sz),su/(1f+su),1f,sz,0f);return _e16;}
fn tree_through(ta:f32,tb:vec3f,tc:vec3f,td:vec3f,te:vec3f,tf:vec3f,tg:f32,th:f32)->vec3f{if(ta<.25f){return vec3(0f);}
let tq=dot(td,tf);let _e13=t_at(tq,tg);let _e21=t_jy(td,te,tf,vec3(1f),vec3(0f),tc,th);return(tb*(_e13-saturate(tq)))+_e21;}
fn tree_shade(tr:f32,ts:vec4f)->Taa{let tv=1f-tr;let _e5=t_nz(tv,ts.z);let _e8=t_ks(tv,_e5,ts.xy,ts.z);return _e8;}
fn tree_ambient(tw:f32,tx:f32,ty:f32,tz:vec3f,ua:vec3f,ub:vec3f,uc:vec4f,ud:f32,ue:f32,uf:vec3f,ug:vec3f,uh:vec3f,ui:vec3f,uj:f32)->vec3f{if(tw<.25f){let _e19=t_nu(1f-tx,uc.x);let _e21=t_oe(ty,_e19,uf,uh,ui*ub,uj);return tz*_e21;}
let _e23=tree_shade(tx,uc);let uz=ug*_e23.ae;let _e27=t_lg(ub,uc.w);let _e30=t_ll(uh,uz,_e27,_e23.ac,_e23.ad);let _e33=t_ly(_e23,_e30,uf,uz,ty,uc.w,0f);let _e34=t_mp(_e23,uz,_e27,ua);let vc=_e33+_e34;let vd=mix(_e30.ag,_e30.ah,.5f+(.5f*ty));let _e48=t_mz(uh,uz,ui,_e27,_e23.ad,tz,ue);return((tz*vc)+((ua*vd)*ud))+_e48;}
fn tree_reflected(ve:f32,vf:f32,vg:vec4f,vh:f32)->f32{if(ve<.25f){let _e9=t_nu(1f-vf,vg.x);return 1f-_e9;}
let _e12=tree_shade(vf,vg);let _e13=t_nr(_e12);return(_e13*vh)/.04f;}`;
