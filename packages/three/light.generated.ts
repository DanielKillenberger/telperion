/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL: string = `struct Tae{float aa;float ab;float ac;float ad;};struct Tai{vec3 af;vec3 ag;float ah;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;const vec3 t_am=vec3(.86,1.0,.46);vec3 t_at(vec3 an,float ao){vec3 ar=vec3(.5773503);float as=ao*6.2831855;return((an*cos(as))+(cross(ar,an)*sin(as)))+((ar*dot(ar,an))*(1.0-cos(as)));}
float t_ay(float au,float av){if(av<=.0){return max(au,.0);}
return max(au+av,.0)/(1.0+av);}
vec2 t_bb(vec4 az){return(az.xy-vec2(.5019608))/vec2(.49);}
float t_bi(float bc,vec2 bd,float be){return((1.0+(.36*bc))+(.6*bd.x))+((be*bd.y)*1.48);}
float t_bn(float bj,vec2 bk){return(bj-.5)*(bk.y-bk.x);}
float t_bu(float bo,float bp,float bq){return mix(bo,bp,smoothstep(.5,2.0,bq));}
vec3 t_cb(vec3 bv,float bw,vec3 bx){return clamp((bv*bw)+bx,vec3(.0),vec3(1.0));}
float t_cg(float cc,float cd){return 1.0-((1.0-cc)*smoothstep(.06,.42,cd));}
float t_cl(float ch,float ci){return smoothstep(.06,.6,ch*(1.0+ci));}
float t_cu(float cm,float cn,float co){float cs=.5+((.5*co)/(co+.025));float ct=max(cn,.002);return(1.0-smoothstep(cs-ct,cs+ct,cm))*min(1.0,1024.0*co);}
vec3 t_dh(bool cv,vec3 cw,float cx,float cy,float cz){vec3 df=vec3(1.0,.78,.32);vec3 dg=cw*(vec3(1.0)+(vec3(.75,.12,-.36)*(cy+(.45*cz))));return mix(dg,df*(.08+max(cw.y,cw.x)),(cv?.52:.65)*cx);}
float t_du(float di,float dj,float dk,float dl,float dm){float ds=clamp(((1.0-(.83*sqrt(di)))+(.12*dj))+(.16*dk),.24,1.0);float dt=min(1.0,(ds*ds)+dl);return sqrt(mix(dt,1.0,dm));}
vec3 t_em(vec4 dv,float dw,float dx,bool dy,float dz){float ef=dw/max(1.0-dw,.001);float eg=dy?1.0:smoothstep(.0,.02,dx);float eh=max(dv.x,max(dv.y,dv.z));float ei=.12*(1.0-eh);vec3 ej=dv.xyz*inversesqrt((eh*eh)+(ei*ei));float ek=clamp((dv.x-max(dv.y,dv.z))/max(.06,dv.x),.0,1.0);vec3 el=ej*vec3(1.0,1.0-(.8*ek),1.0);return el*(((dv.w*exp(-(ef)))*eg)*(1.0-(.75*clamp(dz,.0,1.0))));}
vec3 t_ez(vec3 en,float eo,float ep,float eq,float er){if(eo==.0){return en;}
float ex=1.0-clamp(ep,.0,1.0);vec3 ey=vec3(.68,.7,.63)+vec3((.21*ex)*ex);return mix(en,ey,eo*(.8+((.09*eq)*(1.0-er))));}
vec3 t_fo(bool fa,float fb,float fc,float fd,float fe,float ff){bool fn=false;if(fe>.0){fn=!(fa);}else{fn=false;}
bool _e12=fn;if(_e12){vec3 fm=vec3(.12*fb,.94+(.05*ff),.0);return mix(vec3(.48*fb,mix(fc,1.0,.54),.35*fd),fm,fe);}
return fa?vec3(fb,fc,fd):vec3(.48*fb,mix(fc,1.0,.54),.35*fd);}
float t_fr(float fp){return abs((2.0*fract(fp))-1.0);}
vec2 t_fw(vec2 fs,vec2 ft){float _e9=t_fr((fs.x*3.1)+(ft.y*5.7));float _e17=t_fr((fs.y*4.3)+(ft.x*2.9));return vec2(_e9,_e17);}
vec3 t_gv(vec3 fx,vec2 fy,vec2 fz,vec2 ga,float gb,vec2 gc,float gd,float ge){vec3 gu=vec3(.0);float gn=gd*(1.0-clamp(ge,.0,1.0));float go=(clamp(gb,.0,1.0)-.5)*2.0;float gp=mix(fz.x,fz.y,fy.x)+(gn*((.018*((fy.x*2.0)-1.0))+(.013*gc.x)));float gq=max(.42,(1.0+mix(ga.x,ga.y,fy.y))+(gn*(((.46*((fy.y*2.0)-1.0))+(.24*gc.y))+(.16*go))));vec3 gr=vec3(1.0)+(gn*((vec3(.28,.09,-.18)*gc.x)+(vec3(.08,.09,-.05)*go)));vec3 _e76=t_at(fx,gp);gu=(_e76*gq)*gr;vec3 _e80=gu;float gs=dot(_e80,vec3(.213,.715,.072));float _e95=t_fr((fy.x*3.7)+(fy.y*2.3));float gt=(gn*.14)*((_e95*2.0)-1.0);vec3 _e101=gu;vec3 _e102=gu;gu=_e101+((_e102-vec3(gs))*gt);vec3 _e107=gu;return max(_e107,vec3(.0));}
vec2 t_hh(float gw,float gx,vec2 gy,float gz){if(gz<=.001){return vec2(gw,1.0);}
float he=clamp(gx,.0,1.0);float hf=clamp(gw+(gz*(((.5-he)*.14)+(((gy.x*2.0)-1.0)*.13))),.18,1.0);float hg=clamp(1.0+(gz*(((.5-he)*.32)+(((gy.y*2.0)-1.0)*.14))),.55,1.45);return vec2(hf,hg);}
vec3 t_ia(vec3 hi,vec2 hj,vec2 hk,float hl,float hm){if(hm==.0){return hi;}
float _e11=t_fr(dot(hk,vec2(4.91,7.13)));float hs=(2.0*_e11)-1.0;float ht=(.66*hs)+(.34*((2.0*hl)-1.0));vec2 hu=hj-vec2(hk.x,(hk.y*2.0)-1.0);float hv=.085*(max(.0,1.0-(6.0*dot(hu,hu)))-.12);float hw=dot(hi,vec3(.213,.715,.072));vec3 hx=(hi-vec3(hw))*((.13*((hk.y*2.0)-1.0))+(.05*hs));float hy=(hv+(.24*max(hs,.0)))+(.06*hl);vec3 hz=(vec3(.52,.21,-.15)*ht)+vec3(hy);return clamp(hi+(hm*((hi*hz)+hx)),vec3(.0),vec3(1.0));}
vec3 t_jd(vec3 ib,vec3 ic,vec3 id,vec2 ie,vec2 if_,vec2 ig,vec2 ih,float ii,float ij){float it=(ie.x*if_.y)-(if_.x*ie.y);if(abs(it)<=1e-12){return ib;}
float iu=sign(it)*ii;vec2 iv=(ij>=1.0)?vec2(.0):((ig-vec2(.5019608))*((1.0-ij)/.49));vec2 iw=(iv-ih)*iu;vec3 ix=(ic*if_.y)-(id*ie.y);vec3 iy=(id*ie.x)-(ic*if_.x);vec3 iz=ix-(ib*dot(ib,ix));vec3 ja=iy-(ib*dot(ib,iy));vec3 jb=iz*inversesqrt(max(dot(iz,iz),1e-24));vec3 jc=ja*inversesqrt(max(dot(ja,ja),1e-24));return normalize((ib+(iw.x*jb))+(iw.y*jc));}
vec3 t_jz(vec3 je,vec3 jf,float jg,vec3 jh,vec3 ji,vec2 jj,vec2 jk){bool jy=false;float js=(jj.x*jk.y)-(jk.x*jj.y);vec3 jt=((jh*jk.y)-(ji*jj.y))*sign(js);vec3 ju=((ji*jj.x)-(jh*jk.x))*sign(js);vec3 jv=cross(jt,jf);vec3 jw=cross(jv,jt);if(!(dot(jv,jv)<=1e-24)){jy=dot(jw,jw)<=1e-30;}else{jy=true;}
bool _e40=jy;if(_e40){return je;}
float jx=clamp(t_al*jg,-1.0,1.0)*((dot(jv,ju)>=.0)?1.0:-1.0);return(normalize(jv)*jx)+(normalize(jw)*sqrt(1.0-(jx*jx)));}
vec3 t_km(float ka,float kb,vec3 kc,vec3 kd){float ki=clamp(ka,.0,1.0);float kj=clamp(1.0-kb,.0,1.0);float kk=.05+((.62*ki)*sqrt(ki));vec3 kl=mix(kc,max(kd,kc),.68);return(kj*kk)*(vec3(.01)+(.36*kl));}
float t_kw(float kn,float ko,float kp,float kq){float kv=clamp(1.0-kn,.0,1.0);return max(1.0-((clamp(ko,.0,1.0)*kp)*kv),kq);}
vec3 t_lq(vec3 kx,vec3 ky,vec3 kz,vec3 la,vec3 lb,vec3 lc,float ld){float ll=dot(-(kx),kz);float lm=clamp((ll+.5)/2.25,.0,1.0);float ln=clamp(-(dot(ky,kz)),.0,1.0);float lo=1.0-((.64*ln)*ln);float lp=(lm*.36)/(lo*lo);return lc*((la*mix(lp,clamp(ll,.0,1.0),ld))+(lb*ld));}
Tae t_me(float lr,float ls,vec2 lt,float lu){float lz=1.0-lr;float ma=1.0-(lt.y*lz);float mb=((1.0-(lt.x*lz))*ma)*ls;float mc=clamp(lu*2.4,.0,1.0);float md=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,lr)),mc);return Tae(lr,ma,mb,md);}
vec3 t_ml(vec3 mf,float mg,vec3 mh){return min(vec3(.88),(.45*mf)+(mh*mg));}
Tai t_my(vec3 mm,vec3 mn,vec3 mo,float mp,float mq){vec3 mw=(mn*(1.0-mq))*(vec3(.07)+mo);vec3 mx=mm*((.5*mp)+(.5*mq));return Tai((mn*mq)+mw,mx+mw,mq);}
vec3 t_np(Tae mz,Tai na,vec3 nb,vec3 nc,float nd,float ne,float nf){vec3 nn=((na.ag*(1.0-mz.ac))*(.5-(.5*nd)))*(.76+(.24*mz.aa));vec3 no=nc*(((ne*(.28+(1.1*nf)))*(1.0-(.5*nd)))*mz.ac);return(((nb*mz.ac)+no)*mz.ad)+nn;}
vec3 t_nz(Tae nq,vec3 nr,vec3 ns,vec3 nt){float ny=(1.0-nq.aa)*(1.0-nq.aa);vec3 _e13=t_km(nq.aa,nq.ac,ns,nt);return nr*(_e13+(((1.0-nq.ac)*ny)*(vec3(.066)+(.68*ns))));}
vec3 t_ot(vec3 oa,vec3 ob,float oc,vec3 od,vec3 oe,float of,vec3 og,float oh){vec3 oq=ob*of;vec3 or=oe*(oq+(.5*od));float os=oh+(((1.0-oh)*smoothstep(.0,.04,oh))/21.0);return mix(og*(oa+or),oa+(.5*((ob*oc)+oq)),os);}
float t_ow(Tae ou){return mix(.28*ou.ab,1.0,ou.ac);}
float t_pb(float ox,float oy){float _e4=t_kw(ox,oy,1.72,.1);return 1.0-_e4;}
float t_pe(float pc){return smoothstep(.55,1.5,pc);}
vec4 t_pr(vec3 pf,vec3 pg,vec3 ph){vec3 pl=pf*inversesqrt(max(dot(pf,pf),1e-30));vec3 pm=pg-(pl*dot(pl,pg));vec3 pn=pm*inversesqrt(max(dot(pm,pm),1e-12));vec2 po=vec2(dot(ph,pn),dot(ph,cross(pl,pn)));float pp=length(po);float pq=clamp(po.x/max(pp,1e-6),-1.0,1.0);return vec4(pn,(.25*pp)*(((3.1415927-acos(pq))*pq)+sqrt(1.0-(pq*pq))));}
float tree_within(float ps,vec3 pt,vec3 pu){return mix(1.0,ps,.5*distance(pt,pu));}
float t_qd(float pz,float qa){float _e4=t_kw(pz,qa,1.65,.12);return _e4;}
vec3 t_qv(float qe,float qf,vec3 qg,vec3 qh,vec3 qi,float qj){float qq=.5+(.5*qe);float qr=1.0-(qf*mix(.45,1.0,qq));vec3 qs=mix(qh,qi,.35+(.48*qq));float qt=1.0-(.5*qf);vec3 qu=((qs*vec3(.24,.17,.12))*(1.0-qj))*qt;return(qg*(.72*qr))+qu;}
float t_rh(float qw,float qx,float qy,float qz){float re=.5*max(max(qz,qy*min(.21,qx)),1e-6);float rf=max(qw-re,.0);float rg=min(qw+re,1.0);return max(min(rg,qx)-rf,.0)/max(rg-rf,1e-12);}
vec3 t_rs(vec3 ri,vec2 rj,vec2 rk,float rl,float rm){vec2 _e5=t_fw(rk,rk);vec3 _e8=t_ia(ri,rj,_e5,1.0-rm,rl);return _e8;}
vec3 tree_pigment(float rt,bool ru,vec3 rv,vec3 rw,vec3 rx,vec3 ry,vec4 rz,float sa,float sb,vec2 sc,vec4 sd,float se,float sf){vec3 su=vec3(.0);vec3 _e17=t_rs(ru?rv:rw,vec2(.5,.0),sc,se,sf);su=_e17;if(rt<.75){float _e29=t_rh(sa,rz.w,(sa>.0)?1.0:.0,sb);su=mix(ru?rx:ry,rz.xyz,_e29);}
vec3 _e31=su;vec3 _e42=t_gv(_e31,sc,sd.xy,sd.zw,.5,vec2(.0),(rt<.75)?.0:se,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool sw,vec2 sx,vec4 sy,vec4 sz,vec3 ta,vec3 tb,vec3 tc,vec3 td,vec3 te,vec2 tf,vec4 tg,vec4 th,vec4 ti,float tj,vec2 tk,float tl){vec3 ut=vec3(.0);vec3 uu=vec3(.0);bool uv=false;vec3 uc=dFdx(tb);vec3 ud=dFdy(tb);vec2 ue=dFdx(sx);vec2 uf=dFdy(sx);vec2 ug=abs(ue)+abs(uf);float uh=((ug.x+ug.y)==.0)?2.0:max(ug.x,ug.y);float _e34=t_cl(uh,sz.w);float uj=clamp(abs(dot(ta,tc)),.0,1.0);vec2 _e38=t_bb(sz);float _e41=t_bi(sy.z,_e38,th.x);float _e44=t_bn(tf.x,tg.zw);vec3 _e49=t_dh(sw,sw?td:te,sy.z,_e44,_e41-1.0);ut=_e49;vec3 _e51=ut;vec3 _e53=t_rs(_e51,sx,tf,ti.w,tl);ut=_e53;float _e58=t_du(th.y,sy.z,_e38.x,sz.w,_e34);vec2 _e61=t_fw(tf,tf);vec2 _e63=t_hh(_e58,1.0-tl,_e61,ti.w);float un=_e63.x;vec3 _e69=t_fo(sw,tk.x,un,tk.y,.0,.0);uu=_e69;if(th.z>.0){uv=!(sw);}else{uv=false;}
bool _e78=uv;if(_e78){vec3 _e79=ut;vec3 _e82=t_ez(_e79,th.z,uj,_e38.y,_e34);ut=_e82;vec3 _e91=t_fo(false,tk.x,un,tk.y,th.z,_e38.y*(1.0-_e34));uu=_e91;}
vec3 _e92=ut;vec3 _e100=t_gv(_e92,tf,tg.xy,tg.zw,.5,vec2(.0),ti.w,.0);float _e103=fwidth(sz.z);float _e105=t_cu(sz.z,_e103,th.w);float _e106=t_bu(_e105,tj,uh);vec3 _e109=t_cb(_e100,_e41,_e106*ti.xyz);float _e110=t_cg(_e34,uj);vec3 _e117=t_jd(ta,uc,ud,ue,uf,sy.xy,vec2(.0),sw?1.0:-1.0,_e110);float _e119=uu.y;float _e122=uu.x;float _e125=uu.z;return mat4x4(vec4(_e109,_e119),vec4(_e117,_e122),vec4(_e125),vec4(.0));}
vec3 tree_round(vec3 ux,vec3 uy,vec3 uz,vec2 va){vec3 _e5=dFdx(uy);vec3 _e6=dFdy(uy);vec2 _e7=dFdx(va);vec2 _e8=dFdy(va);vec3 _e9=t_jz(ux,uz,va.y,_e5,_e6,_e7,_e8);return _e9;}
vec4 tree_shoot(float vg,vec3 vh,vec3 vi){vec3 vm=dFdx(vh);vec3 vn=dFdy(vh);vec3 vo=(dot(vn,vn)>dot(vm,vm))?vn:vm;if(vg>.25){return vec4(.0,.0,.0,1.0);}
float _e25=t_pe(1.0/max(length(vo)*abs(dot(vh,vi)),1e-6));return vec4(cross(vh,vo),_e25);}
vec3 tree_facing(vec3 vq,vec3 vr,vec4 vs){if(vs.w>=1.0){return vq;}
vec4 _e7=t_pr(vs.xyz,vr,vr);return normalize(mix(_e7.xyz,vq,vs.w));}
vec3 tree_tissue(float vx,vec4 vy,vec4 vz,float wa){if(vx<.25){return vec3(.0);}
bool wf=vx<.75;vec3 _e16=t_em(wf?vz:vy,wa/(1.0+wa),1.0,wf,.0);return _e16;}
vec3 tree_through(float wh,vec3 wi,vec3 wj,vec3 wk,vec3 wl,vec3 wm,float wn,float wo,vec4 wp){float wz=dot(wk,wm);if(wh<.25){vec4 _e13=t_pr(wp.xyz,wl,wm);return wi*((_e13.w-clamp(wz,.0,1.0))*(1.0-wp.w));}
float _e22=t_ay(wz,wn);vec3 _e30=t_lq(wk,wl,wm,vec3(1.0),vec3(.0),wj,wo);return(wi*(_e22-clamp(wz,.0,1.0)))+_e30;}
Tae tree_shade(float xb,vec4 xc){float xf=1.0-xb;float _e5=t_qd(xf,xc.z);Tae _e8=t_me(xf,_e5,xc.xy,xc.z);return _e8;}
vec3 tree_ambient(float xh,float xi,float xj,vec3 xk,vec3 xl,vec3 xm,vec4 xn,float xo,float xp,vec3 xq,vec3 xr,vec3 xs,vec3 xt,float xu){if(xh<.25){float _e19=t_pb(1.0-xi,xn.x);vec3 _e21=t_qv(xj,_e19,xq,xs,xt*xm,xu);return xk*_e21;}
Tae _e23=tree_shade(xi,xn);vec3 yk=xr*_e23.ad;vec3 _e31=t_ml(xm,xn.w,(xh<.75)?xm:t_am);Tai _e34=t_my(xs,yk,_e31,_e23.ab,_e23.ac);vec3 _e37=t_np(_e23,_e34,xq,yk,xj,xn.w,.0);vec3 _e38=t_nz(_e23,yk,_e31,xl);vec3 yn=_e37+_e38;vec3 yo=mix(_e34.af,_e34.ag,.5+(.5*xj));vec3 _e53=t_ot(xs,yk,1.0,xt,_e31,_e23.ac,xk,xp);return((xk*yn)+((xl*yo)*xo))+_e53;}
float tree_reflected(float yq,float yr,vec4 ys,float yt){if(yq<.25){float _e9=t_pb(1.0-yr,ys.x);return 1.0-_e9;}
Tae _e12=tree_shade(yr,ys);float _e13=t_ow(_e12);return(_e13*yt)/.04;}`;
export const LIGHT_WGSL: string = `struct Tae{aa:f32,
ab:f32,
ac:f32,
ad:f32,
}
struct Tai{af:vec3f,
ag:vec3f,
ah:f32,
}
const t_aj:f32=1040f;const t_ak:f32=-1048f;const t_al:f32=.8f;const t_am:vec3f=vec3f(.86f,1f,.46f);fn t_at(an:vec3f,ao:f32)->vec3f{let ar=vec3(.5773503f);let as_=ao*6.2831855f;return((an*cos(as_))+(cross(ar,an)*sin(as_)))+((ar*dot(ar,an))*(1f-cos(as_)));}
fn t_ay(au:f32,av:f32)->f32{if(av<=0f){return max(au,0f);}
return max(au+av,0f)/(1f+av);}
fn t_bb(az:vec4f)->vec2f{return(az.xy-vec2(.5019608f))/vec2(.49f);}
fn t_bi(bc:f32,bd:vec2f,be:f32)->f32{return((1f+(.36f*bc))+(.6f*bd.x))+((be*bd.y)*1.48f);}
fn t_bn(bj:f32,bk:vec2f)->f32{return(bj-.5f)*(bk.y-bk.x);}
fn t_bu(bo:f32,bp:f32,bq:f32)->f32{return mix(bo,bp,smoothstep(.5f,2f,bq));}
fn t_cb(bv:vec3f,bw:f32,bx:vec3f)->vec3f{return clamp((bv*bw)+bx,vec3(0f),vec3(1f));}
fn t_cg(cc:f32,cd:f32)->f32{return 1f-((1f-cc)*smoothstep(.06f,.42f,cd));}
fn t_cl(ch:f32,ci:f32)->f32{return smoothstep(.06f,.6f,ch*(1f+ci));}
fn t_cu(cm:f32,cn:f32,co:f32)->f32{let cs=.5f+((.5f*co)/(co+.025f));let ct=max(cn,.002f);return(1f-smoothstep(cs-ct,cs+ct,cm))*min(1f,1024f*co);}
fn t_dh(cv:bool,cw:vec3f,cx:f32,cy:f32,cz:f32)->vec3f{let df=vec3f(1f,.78f,.32f);let dg=cw*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(cy+(.45f*cz))));return mix(dg,df*(.08f+max(cw.y,cw.x)),select(.65f,.52f,cv)*cx);}
fn t_du(di:f32,dj:f32,dk:f32,dl:f32,dm:f32)->f32{let ds=clamp(((1f-(.83f*sqrt(di)))+(.12f*dj))+(.16f*dk),.24f,1f);let dt=min(1f,(ds*ds)+dl);return sqrt(mix(dt,1f,dm));}
fn t_em(dv:vec4f,dw:f32,dx:f32,dy:bool,dz:f32)->vec3f{let ef=dw/max(1f-dw,.001f);let eg=select(smoothstep(0f,.02f,dx),1f,dy);let eh=max(dv.x,max(dv.y,dv.z));let ei=.12f*(1f-eh);let ej=dv.xyz*inverseSqrt((eh*eh)+(ei*ei));let ek=saturate((dv.x-max(dv.y,dv.z))/max(.06f,dv.x));let el=ej*vec3f(1f,1f-(.8f*ek),1f);return el*(((dv.w*exp(-(ef)))*eg)*(1f-(.75f*saturate(dz))));}
fn t_ez(en:vec3f,eo:f32,ep:f32,eq:f32,er:f32)->vec3f{if(eo==0f){return en;}
let ex=1f-saturate(ep);let ey=vec3f(.68f,.7f,.63f)+vec3((.21f*ex)*ex);return mix(en,ey,eo*(.8f+((.09f*eq)*(1f-er))));}
fn t_fo(fa:bool,fb:f32,fc:f32,fd:f32,fe:f32,ff:f32)->vec3f{var fn_:bool;if(fe>0f){fn_=!(fa);}else{fn_=false;}
let _e12=fn_;if _e12{let fm=vec3f(.12f*fb,.94f+(.05f*ff),0f);return mix(vec3f(.48f*fb,mix(fc,1f,.54f),.35f*fd),fm,fe);}
return select(vec3f(.48f*fb,mix(fc,1f,.54f),.35f*fd),vec3f(fb,fc,fd),fa);}
fn t_fr(fp:f32)->f32{return abs((2f*fract(fp))-1f);}
fn t_fw(fs:vec2f,ft:vec2f)->vec2f{let _e9=t_fr((fs.x*3.1f)+(ft.y*5.7f));let _e17=t_fr((fs.y*4.3f)+(ft.x*2.9f));return vec2f(_e9,_e17);}
fn t_gv(fx:vec3f,fy:vec2f,fz:vec2f,ga:vec2f,gb:f32,gc:vec2f,gd:f32,ge:f32)->vec3f{var gu:vec3f;let gn=gd*(1f-saturate(ge));let go=(clamp(gb,0f,1f)-.5f)*2f;let gp=mix(fz.x,fz.y,fy.x)+(gn*((.018f*((fy.x*2f)-1f))+(.013f*gc.x)));let gq=max(.42f,(1f+mix(ga.x,ga.y,fy.y))+(gn*(((.46f*((fy.y*2f)-1f))+(.24f*gc.y))+(.16f*go))));let gr=vec3(1f)+(gn*((vec3f(.28f,.09f,-.18f)*gc.x)+(vec3f(.08f,.09f,-.05f)*go)));let _e76=t_at(fx,gp);gu=(_e76*gq)*gr;let _e80=gu;let gs=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_fr((fy.x*3.7f)+(fy.y*2.3f));let gt=(gn*.14f)*((_e95*2f)-1f);let _e101=gu;let _e102=gu;gu=_e101+((_e102-vec3(gs))*gt);let _e107=gu;return max(_e107,vec3(0f));}
fn t_hh(gw:f32,gx:f32,gy:vec2f,gz:f32)->vec2f{if(gz<=.001f){return vec2f(gw,1f);}
let he=clamp(gx,0f,1f);let hf=clamp(gw+(gz*(((.5f-he)*.14f)+(((gy.x*2f)-1f)*.13f))),.18f,1f);let hg=clamp(1f+(gz*(((.5f-he)*.32f)+(((gy.y*2f)-1f)*.14f))),.55f,1.45f);return vec2f(hf,hg);}
fn t_ia(hi:vec3f,hj:vec2f,hk:vec2f,hl:f32,hm:f32)->vec3f{if(hm==0f){return hi;}
let _e11=t_fr(dot(hk,vec2f(4.91f,7.13f)));let hs=(2f*_e11)-1f;let ht=(.66f*hs)+(.34f*((2f*hl)-1f));let hu=hj-vec2f(hk.x,(hk.y*2f)-1f);let hv=.085f*(max(0f,1f-(6f*dot(hu,hu)))-.12f);let hw=dot(hi,vec3f(.213f,.715f,.072f));let hx=(hi-vec3(hw))*((.13f*((hk.y*2f)-1f))+(.05f*hs));let hy=(hv+(.24f*max(hs,0f)))+(.06f*hl);let hz=(vec3f(.52f,.21f,-.15f)*ht)+vec3(hy);return saturate(hi+(hm*((hi*hz)+hx)));}
fn t_jd(ib:vec3f,ic:vec3f,id:vec3f,ie:vec2f,if_:vec2f,ig:vec2f,ih:vec2f,ii:f32,ij:f32)->vec3f{let it=(ie.x*if_.y)-(if_.x*ie.y);if(abs(it)<=.000000000001f){return ib;}
let iu=sign(it)*ii;let iv=select((ig-vec2(.5019608f))*((1f-ij)/.49f),vec2(0f),ij>=1f);let iw=(iv-ih)*iu;let ix=(ic*if_.y)-(id*ie.y);let iy=(id*ie.x)-(ic*if_.x);let iz=ix-(ib*dot(ib,ix));let ja=iy-(ib*dot(ib,iy));let jb=iz*inverseSqrt(max(dot(iz,iz),.000000000000000000000001f));let jc=ja*inverseSqrt(max(dot(ja,ja),.000000000000000000000001f));return normalize((ib+(iw.x*jb))+(iw.y*jc));}
fn t_jz(je:vec3f,jf:vec3f,jg:f32,jh:vec3f,ji:vec3f,jj:vec2f,jk:vec2f)->vec3f{var jy:bool;let js=(jj.x*jk.y)-(jk.x*jj.y);let jt=((jh*jk.y)-(ji*jj.y))*sign(js);let ju=((ji*jj.x)-(jh*jk.x))*sign(js);let jv=cross(jt,jf);let jw=cross(jv,jt);if!(dot(jv,jv)<=.000000000000000000000001f){jy=dot(jw,jw)<=.000000000000000000000000000001f;}else{jy=true;}
let _e40=jy;if _e40{return je;}
let jx=clamp(t_al*jg,-1f,1f)*select(-1f,1f,dot(jv,ju)>=0f);return(normalize(jv)*jx)+(normalize(jw)*sqrt(1f-(jx*jx)));}
fn t_km(ka:f32,kb:f32,kc:vec3f,kd:vec3f)->vec3f{let ki=clamp(ka,0f,1f);let kj=clamp(1f-kb,0f,1f);let kk=.05f+((.62f*ki)*sqrt(ki));let kl=mix(kc,max(kd,kc),.68f);return(kj*kk)*(vec3(.01f)+(.36f*kl));}
fn t_kw(kn:f32,ko:f32,kp:f32,kq:f32)->f32{let kv=clamp(1f-kn,0f,1f);return max(1f-((clamp(ko,0f,1f)*kp)*kv),kq);}
fn t_lq(kx:vec3f,ky:vec3f,kz:vec3f,la:vec3f,lb:vec3f,lc:vec3f,ld:f32)->vec3f{let ll=dot(-(kx),kz);let lm=saturate((ll+.5f)/2.25f);let ln=saturate(-(dot(ky,kz)));let lo=1f-((.64f*ln)*ln);let lp=(lm*.36f)/(lo*lo);return lc*((la*mix(lp,saturate(ll),ld))+(lb*ld));}
fn t_me(lr:f32,ls:f32,lt:vec2f,lu:f32)->Tae{let lz=1f-lr;let ma=1f-(lt.y*lz);let mb=((1f-(lt.x*lz))*ma)*ls;let mc=clamp(lu*2.4f,0f,1f);let md=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,lr)),mc);return Tae(lr,ma,mb,md);}
fn t_ml(mf:vec3f,mg:f32,mh:vec3f)->vec3f{return min(vec3(.88f),(.45f*mf)+(mh*mg));}
fn t_my(mm:vec3f,mn:vec3f,mo:vec3f,mp:f32,mq:f32)->Tai{let mw=(mn*(1f-mq))*(vec3(.07f)+mo);let mx=mm*((.5f*mp)+(.5f*mq));return Tai((mn*mq)+mw,mx+mw,mq);}
fn t_np(mz:Tae,na:Tai,nb:vec3f,nc:vec3f,nd:f32,ne:f32,nf:f32)->vec3f{let nn=((na.ag*(1f-mz.ac))*(.5f-(.5f*nd)))*(.76f+(.24f*mz.aa));let no=nc*(((ne*(.28f+(1.1f*nf)))*(1f-(.5f*nd)))*mz.ac);return(((nb*mz.ac)+no)*mz.ad)+nn;}
fn t_nz(nq:Tae,nr:vec3f,ns:vec3f,nt:vec3f)->vec3f{let ny=(1f-nq.aa)*(1f-nq.aa);let _e13=t_km(nq.aa,nq.ac,ns,nt);return nr*(_e13+(((1f-nq.ac)*ny)*(vec3(.066f)+(.68f*ns))));}
fn t_ot(oa:vec3f,ob:vec3f,oc:f32,od:vec3f,oe:vec3f,of_:f32,og:vec3f,oh:f32)->vec3f{let oq=ob*of_;let or=oe*(oq+(.5f*od));let os=oh+(((1f-oh)*smoothstep(0f,.04f,oh))/21f);return mix(og*(oa+or),oa+(.5f*((ob*oc)+oq)),os);}
fn t_ow(ou:Tae)->f32{return mix(.28f*ou.ab,1f,ou.ac);}
fn t_pb(ox:f32,oy:f32)->f32{let _e4=t_kw(ox,oy,1.72f,.1f);return 1f-_e4;}
fn t_pe(pc:f32)->f32{return smoothstep(.55f,1.5f,pc);}
fn t_pr(pf:vec3f,pg:vec3f,ph:vec3f)->vec4f{let pl=pf*inverseSqrt(max(dot(pf,pf),.000000000000000000000000000001f));let pm=pg-(pl*dot(pl,pg));let pn=pm*inverseSqrt(max(dot(pm,pm),.000000000001f));let po=vec2f(dot(ph,pn),dot(ph,cross(pl,pn)));let pp=length(po);let pq=clamp(po.x/max(pp,.000001f),-1f,1f);return vec4f(pn,(.25f*pp)*(((3.1415927f-acos(pq))*pq)+sqrt(1f-(pq*pq))));}
fn tree_within(ps:f32,pt:vec3f,pu:vec3f)->f32{return mix(1f,ps,.5f*distance(pt,pu));}
fn t_qd(pz:f32,qa:f32)->f32{let _e4=t_kw(pz,qa,1.65f,.12f);return _e4;}
fn t_qv(qe:f32,qf:f32,qg:vec3f,qh:vec3f,qi:vec3f,qj:f32)->vec3f{let qq=.5f+(.5f*qe);let qr=1f-(qf*mix(.45f,1f,qq));let qs=mix(qh,qi,.35f+(.48f*qq));let qt=1f-(.5f*qf);let qu=((qs*vec3f(.24f,.17f,.12f))*(1f-qj))*qt;return(qg*(.72f*qr))+qu;}
fn t_rh(qw:f32,qx:f32,qy:f32,qz:f32)->f32{let re=.5f*max(max(qz,qy*min(.21f,qx)),.000001f);let rf=max(qw-re,0f);let rg=min(qw+re,1f);return max(min(rg,qx)-rf,0f)/max(rg-rf,.000000000001f);}
fn t_rs(ri:vec3f,rj:vec2f,rk:vec2f,rl:f32,rm:f32)->vec3f{let _e5=t_fw(rk,rk);let _e8=t_ia(ri,rj,_e5,1f-rm,rl);return _e8;}
fn tree_pigment(rt:f32,ru:bool,rv:vec3f,rw:vec3f,rx:vec3f,ry:vec3f,rz:vec4f,sa:f32,sb:f32,sc:vec2f,sd:vec4f,se:f32,sf:f32)->vec3f{var su:vec3f;let _e17=t_rs(select(rw,rv,ru),vec2f(.5f,0f),sc,se,sf);su=_e17;if(rt<.75f){let _e29=t_rh(sa,rz.w,select(0f,1f,sa>0f),sb);su=mix(select(ry,rx,ru),rz.xyz,_e29);}
let _e31=su;let _e42=t_gv(_e31,sc,sd.xy,sd.zw,.5f,vec2(0f),select(se,0f,rt<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(sw:bool,sx:vec2f,sy:vec4f,sz:vec4f,ta:vec3f,tb:vec3f,tc:vec3f,td:vec3f,te:vec3f,tf:vec2f,tg:vec4f,th:vec4f,ti:vec4f,tj:f32,tk:vec2f,tl:f32)->mat4x4f{var ut:vec3f;var uu:vec3f;var uv:bool;let uc=dpdx(tb);let ud=dpdy(tb);let ue=dpdx(sx);let uf=dpdy(sx);let ug=abs(ue)+abs(uf);let uh=select(max(ug.x,ug.y),2f,(ug.x+ug.y)==0f);let _e34=t_cl(uh,sz.w);let uj=saturate(abs(dot(ta,tc)));let _e38=t_bb(sz);let _e41=t_bi(sy.z,_e38,th.x);let _e44=t_bn(tf.x,tg.zw);let _e49=t_dh(sw,select(te,td,sw),sy.z,_e44,_e41-1f);ut=_e49;let _e51=ut;let _e53=t_rs(_e51,sx,tf,ti.w,tl);ut=_e53;let _e58=t_du(th.y,sy.z,_e38.x,sz.w,_e34);let _e61=t_fw(tf,tf);let _e63=t_hh(_e58,1f-tl,_e61,ti.w);let un=_e63.x;let _e69=t_fo(sw,tk.x,un,tk.y,0f,0f);uu=_e69;if(th.z>0f){uv=!(sw);}else{uv=false;}
let _e78=uv;if _e78{let _e79=ut;let _e82=t_ez(_e79,th.z,uj,_e38.y,_e34);ut=_e82;let _e91=t_fo(false,tk.x,un,tk.y,th.z,_e38.y*(1f-_e34));uu=_e91;}
let _e92=ut;let _e100=t_gv(_e92,tf,tg.xy,tg.zw,.5f,vec2(0f),ti.w,0f);let _e103=fwidth(sz.z);let _e105=t_cu(sz.z,_e103,th.w);let _e106=t_bu(_e105,tj,uh);let _e109=t_cb(_e100,_e41,_e106*ti.xyz);let _e110=t_cg(_e34,uj);let _e117=t_jd(ta,uc,ud,ue,uf,sy.xy,vec2(0f),select(-1f,1f,sw),_e110);let _e119=uu.y;let _e122=uu.x;let _e125=uu.z;return mat4x4f(vec4f(_e109,_e119),vec4f(_e117,_e122),vec4(_e125),vec4(0f));}
fn tree_round(ux:vec3f,uy:vec3f,uz:vec3f,va:vec2f)->vec3f{let _e5=dpdx(uy);let _e6=dpdy(uy);let _e7=dpdx(va);let _e8=dpdy(va);let _e9=t_jz(ux,uz,va.y,_e5,_e6,_e7,_e8);return _e9;}
fn tree_shoot(vg:f32,vh:vec3f,vi:vec3f)->vec4f{let vm=dpdx(vh);let vn=dpdy(vh);let vo=select(vm,vn,dot(vn,vn)>dot(vm,vm));if(vg>.25f){return vec4f(0f,0f,0f,1f);}
let _e25=t_pe(1f/max(length(vo)*abs(dot(vh,vi)),.000001f));return vec4f(cross(vh,vo),_e25);}
fn tree_facing(vq:vec3f,vr:vec3f,vs:vec4f)->vec3f{if(vs.w>=1f){return vq;}
let _e7=t_pr(vs.xyz,vr,vr);return normalize(mix(_e7.xyz,vq,vs.w));}
fn tree_tissue(vx:f32,vy:vec4f,vz:vec4f,wa:f32)->vec3f{if(vx<.25f){return vec3(0f);}
let wf=vx<.75f;let _e16=t_em(select(vy,vz,wf),wa/(1f+wa),1f,wf,0f);return _e16;}
fn tree_through(wh:f32,wi:vec3f,wj:vec3f,wk:vec3f,wl:vec3f,wm:vec3f,wn:f32,wo:f32,wp:vec4f)->vec3f{let wz=dot(wk,wm);if(wh<.25f){let _e13=t_pr(wp.xyz,wl,wm);return wi*((_e13.w-saturate(wz))*(1f-wp.w));}
let _e22=t_ay(wz,wn);let _e30=t_lq(wk,wl,wm,vec3(1f),vec3(0f),wj,wo);return(wi*(_e22-saturate(wz)))+_e30;}
fn tree_shade(xb:f32,xc:vec4f)->Tae{let xf=1f-xb;let _e5=t_qd(xf,xc.z);let _e8=t_me(xf,_e5,xc.xy,xc.z);return _e8;}
fn tree_ambient(xh:f32,xi:f32,xj:f32,xk:vec3f,xl:vec3f,xm:vec3f,xn:vec4f,xo:f32,xp:f32,xq:vec3f,xr:vec3f,xs:vec3f,xt:vec3f,xu:f32)->vec3f{if(xh<.25f){let _e19=t_pb(1f-xi,xn.x);let _e21=t_qv(xj,_e19,xq,xs,xt*xm,xu);return xk*_e21;}
let _e23=tree_shade(xi,xn);let yk=xr*_e23.ad;let _e31=t_ml(xm,xn.w,select(t_am,xm,xh<.75f));let _e34=t_my(xs,yk,_e31,_e23.ab,_e23.ac);let _e37=t_np(_e23,_e34,xq,yk,xj,xn.w,0f);let _e38=t_nz(_e23,yk,_e31,xl);let yn=_e37+_e38;let yo=mix(_e34.af,_e34.ag,.5f+(.5f*xj));let _e53=t_ot(xs,yk,1f,xt,_e31,_e23.ac,xk,xp);return((xk*yn)+((xl*yo)*xo))+_e53;}
fn tree_reflected(yq:f32,yr:f32,ys:vec4f,yt:f32)->f32{if(yq<.25f){let _e9=t_pb(1f-yr,ys.x);return 1f-_e9;}
let _e12=tree_shade(yr,ys);let _e13=t_ow(_e12);return(_e13*yt)/.04f;}`;
