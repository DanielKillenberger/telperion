/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Tae{float aa;float ab;float ac;float ad;};struct Tai{vec3 af;vec3 ag;float ah;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;const vec3 t_am=vec3(.86,1.0,.46);vec3 t_at(vec3 an,float ao){vec3 ar=vec3(.5773503);float as=ao*6.2831855;return((an*cos(as))+(cross(ar,an)*sin(as)))+((ar*dot(ar,an))*(1.0-cos(as)));}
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
vec3 t_jq(float je,float jf,vec3 jg,vec3 jh){float jm=clamp(je,.0,1.0);float jn=clamp(1.0-jf,.0,1.0);float jo=.05+((.62*jm)*sqrt(jm));vec3 jp=mix(jg,max(jh,jg),.68);return(jn*jo)*(vec3(.01)+(.36*jp));}
float t_ka(float jr,float js,float jt,float ju){float jz=clamp(1.0-jr,.0,1.0);return max(1.0-((clamp(js,.0,1.0)*jt)*jz),ju);}
vec3 t_ku(vec3 kb,vec3 kc,vec3 kd,vec3 ke,vec3 kf,vec3 kg,float kh){float kp=dot(-(kb),kd);float kq=clamp((kp+.5)/2.25,.0,1.0);float kr=clamp(-(dot(kc,kd)),.0,1.0);float ks=1.0-((.64*kr)*kr);float kt=(kq*.36)/(ks*ks);return kg*((ke*mix(kt,clamp(kp,.0,1.0),kh))+(kf*kh));}
Tae t_li(float kv,float kw,vec2 kx,float ky){float ld=1.0-kv;float le=1.0-(kx.y*ld);float lf=((1.0-(kx.x*ld))*le)*kw;float lg=clamp(ky*2.4,.0,1.0);float lh=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,kv)),lg);return Tae(kv,le,lf,lh);}
vec3 t_lp(vec3 lj,float lk,vec3 ll){return min(vec3(.88),(.45*lj)+(ll*lk));}
Tai t_mc(vec3 lq,vec3 lr,vec3 ls,float lt,float lu){vec3 ma=(lr*(1.0-lu))*(vec3(.07)+ls);vec3 mb=lq*((.5*lt)+(.5*lu));return Tai((lr*lu)+ma,mb+ma,lu);}
vec3 t_mt(Tae md,Tai me,vec3 mf,vec3 mg,float mh,float mi,float mj){vec3 mr=((me.ag*(1.0-md.ac))*(.5-(.5*mh)))*(.76+(.24*md.aa));vec3 ms=mg*(((mi*(.28+(1.1*mj)))*(1.0-(.5*mh)))*md.ac);return(((mf*md.ac)+ms)*md.ad)+mr;}
vec3 t_nd(Tae mu,vec3 mv,vec3 mw,vec3 mx){float nc=(1.0-mu.aa)*(1.0-mu.aa);vec3 _e13=t_jq(mu.aa,mu.ac,mw,mx);return mv*(_e13+(((1.0-mu.ac)*nc)*(vec3(.066)+(.68*mw))));}
vec3 t_nx(vec3 ne,vec3 nf,float ng,vec3 nh,vec3 ni,float nj,vec3 nk,float nl){vec3 nu=nf*nj;vec3 nv=ni*(nu+(.5*nh));float nw=nl+(((1.0-nl)*smoothstep(.0,.04,nl))/21.0);return mix(nk*(ne+nv),ne+(.5*((nf*ng)+nu)),nw);}
float t_oa(Tae ny){return mix(.28*ny.ab,1.0,ny.ac);}
float t_of(float ob,float oc){float _e4=t_ka(ob,oc,1.72,.1);return 1.0-_e4;}
float t_ok(float og,float oh){float _e4=t_ka(og,oh,1.65,.12);return _e4;}
vec3 t_pc(float ol,float om,vec3 on,vec3 oo,vec3 op,float oq){float ox=.5+(.5*ol);float oy=1.0-(om*mix(.45,1.0,ox));vec3 oz=mix(oo,op,.35+(.48*ox));float pa=1.0-(.5*om);vec3 pb=((oz*vec3(.24,.17,.12))*(1.0-oq))*pa;return(on*(.72*oy))+pb;}
float t_po(float pd,float pe,float pf,float pg){float pl=.5*max(max(pg,pf*min(.21,pe)),1e-6);float pm=max(pd-pl,.0);float pn=min(pd+pl,1.0);return max(min(pn,pe)-pm,.0)/max(pn-pm,1e-12);}
vec3 t_pz(vec3 pp,vec2 pq,vec2 pr,float ps,float pt){vec2 _e5=t_fw(pr,pr);vec3 _e8=t_ia(pp,pq,_e5,1.0-pt,ps);return _e8;}
vec3 tree_pigment(float qa,bool qb,vec3 qc,vec3 qd,vec3 qe,vec3 qf,vec4 qg,float qh,float qi,vec2 qj,vec4 qk,float ql,float qm){vec3 rb=vec3(.0);vec3 _e17=t_pz(qb?qc:qd,vec2(.5,.0),qj,ql,qm);rb=_e17;if(qa<.75){float _e29=t_po(qh,qg.w,(qh>.0)?1.0:.0,qi);rb=mix(qb?qe:qf,qg.xyz,_e29);}
vec3 _e31=rb;vec3 _e42=t_gv(_e31,qj,qk.xy,qk.zw,.5,vec2(.0),(qa<.75)?.0:ql,.0);return min(_e42,vec3(1.0));}
mat4x4 tree_leaf(bool rd,vec2 re,vec4 rf,vec4 rg,vec3 rh,vec3 ri,vec3 rj,vec3 rk,vec3 rl,vec2 rm,vec4 rn,vec4 ro,vec4 rp,float rq,vec2 rr,float rs){vec3 ta=vec3(.0);vec3 tb=vec3(.0);bool tc=false;vec3 sj=dFdx(ri);vec3 sk=dFdy(ri);vec2 sl=dFdx(re);vec2 sm=dFdy(re);vec2 sn=abs(sl)+abs(sm);float so=((sn.x+sn.y)==.0)?1.0:max(sn.x,sn.y);float _e34=t_cl(so,rg.w);float sq=clamp(abs(dot(rh,rj)),.0,1.0);vec2 _e38=t_bb(rg);float _e41=t_bi(rf.z,_e38,ro.x);float _e44=t_bn(rm.x,rn.zw);vec3 _e49=t_dh(rd,rd?rk:rl,rf.z,_e44,_e41-1.0);ta=_e49;vec3 _e51=ta;vec3 _e53=t_pz(_e51,re,rm,rp.w,rs);ta=_e53;float _e58=t_du(ro.y,rf.z,_e38.x,rg.w,_e34);vec2 _e61=t_fw(rm,rm);vec2 _e63=t_hh(_e58,1.0-rs,_e61,rp.w);float su=_e63.x;vec3 _e69=t_fo(rd,rr.x,su,rr.y,.0,.0);tb=_e69;if(ro.z>.0){tc=!(rd);}else{tc=false;}
bool _e78=tc;if(_e78){vec3 _e79=ta;vec3 _e82=t_ez(_e79,ro.z,sq,_e38.y,_e34);ta=_e82;vec3 _e91=t_fo(false,rr.x,su,rr.y,ro.z,_e38.y*(1.0-_e34));tb=_e91;}
vec3 _e92=ta;vec3 _e100=t_gv(_e92,rm,rn.xy,rn.zw,.5,vec2(.0),rp.w,.0);float _e103=fwidth(rg.z);float _e105=t_cu(rg.z,_e103,ro.w);float _e106=t_bu(_e105,rq,so);vec3 _e109=t_cb(_e100,_e41,_e106*rp.xyz);float _e110=t_cg(_e34,sq);vec3 _e117=t_jd(rh,sj,sk,sl,sm,rf.xy,vec2(.0),rd?1.0:-1.0,_e110);float _e119=tb.y;float _e122=tb.x;float _e125=tb.z;return mat4x4(vec4(_e109,_e119),vec4(_e117,_e122),vec4(_e125),vec4(.0));}
vec3 tree_tissue(float te,vec4 tf,vec4 tg,float th){if(te<.25){return vec3(.0);}
bool tm=te<.75;vec3 _e16=t_em(tm?tg:tf,th/(1.0+th),1.0,tm,.0);return _e16;}
vec3 tree_through(float to,vec3 tp,vec3 tq,vec3 tr,vec3 ts,vec3 tt,float tu,float tv){if(to<.25){return vec3(.0);}
float ue=dot(tr,tt);float _e13=t_ay(ue,tu);vec3 _e21=t_ku(tr,ts,tt,vec3(1.0),vec3(.0),tq,tv);return(tp*(_e13-clamp(ue,.0,1.0)))+_e21;}
Tae tree_shade(float ug,vec4 uh){float uk=1.0-ug;float _e5=t_ok(uk,uh.z);Tae _e8=t_li(uk,_e5,uh.xy,uh.z);return _e8;}
vec3 tree_ambient(float um,float un,float uo,vec3 up,vec3 uq,vec3 ur,vec4 us,float ut,float uu,vec3 uv,vec3 uw,vec3 ux,vec3 uy,float uz){if(um<.25){float _e19=t_of(1.0-un,us.x);vec3 _e21=t_pc(uo,_e19,uv,ux,uy*ur,uz);return up*_e21;}
Tae _e23=tree_shade(un,us);vec3 vp=uw*_e23.ad;vec3 _e31=t_lp(ur,us.w,(um<.75)?ur:t_am);Tai _e34=t_mc(ux,vp,_e31,_e23.ab,_e23.ac);vec3 _e37=t_mt(_e23,_e34,uv,vp,uo,us.w,.0);vec3 _e38=t_nd(_e23,vp,_e31,uq);vec3 vs=_e37+_e38;vec3 vt=mix(_e34.af,_e34.ag,.5+(.5*uo));vec3 _e53=t_nx(ux,vp,1.0,uy,_e31,_e23.ac,up,uu);return((up*vs)+((uq*vt)*ut))+_e53;}
float tree_reflected(float vv,float vw,vec4 vx,float vy){if(vv<.25){float _e9=t_of(1.0-vw,vx.x);return 1.0-_e9;}
Tae _e12=tree_shade(vw,vx);float _e13=t_oa(_e12);return(_e13*vy)/.04;}`;
export const LIGHT_WGSL = `struct Tae{aa:f32,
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
fn t_jq(je:f32,jf:f32,jg:vec3f,jh:vec3f)->vec3f{let jm=clamp(je,0f,1f);let jn=clamp(1f-jf,0f,1f);let jo=.05f+((.62f*jm)*sqrt(jm));let jp=mix(jg,max(jh,jg),.68f);return(jn*jo)*(vec3(.01f)+(.36f*jp));}
fn t_ka(jr:f32,js:f32,jt:f32,ju:f32)->f32{let jz=clamp(1f-jr,0f,1f);return max(1f-((clamp(js,0f,1f)*jt)*jz),ju);}
fn t_ku(kb:vec3f,kc:vec3f,kd:vec3f,ke:vec3f,kf:vec3f,kg:vec3f,kh:f32)->vec3f{let kp=dot(-(kb),kd);let kq=saturate((kp+.5f)/2.25f);let kr=saturate(-(dot(kc,kd)));let ks=1f-((.64f*kr)*kr);let kt=(kq*.36f)/(ks*ks);return kg*((ke*mix(kt,saturate(kp),kh))+(kf*kh));}
fn t_li(kv:f32,kw:f32,kx:vec2f,ky:f32)->Tae{let ld=1f-kv;let le=1f-(kx.y*ld);let lf=((1f-(kx.x*ld))*le)*kw;let lg=clamp(ky*2.4f,0f,1f);let lh=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,kv)),lg);return Tae(kv,le,lf,lh);}
fn t_lp(lj:vec3f,lk:f32,ll:vec3f)->vec3f{return min(vec3(.88f),(.45f*lj)+(ll*lk));}
fn t_mc(lq:vec3f,lr:vec3f,ls:vec3f,lt:f32,lu:f32)->Tai{let ma=(lr*(1f-lu))*(vec3(.07f)+ls);let mb=lq*((.5f*lt)+(.5f*lu));return Tai((lr*lu)+ma,mb+ma,lu);}
fn t_mt(md:Tae,me:Tai,mf:vec3f,mg:vec3f,mh:f32,mi:f32,mj:f32)->vec3f{let mr=((me.ag*(1f-md.ac))*(.5f-(.5f*mh)))*(.76f+(.24f*md.aa));let ms=mg*(((mi*(.28f+(1.1f*mj)))*(1f-(.5f*mh)))*md.ac);return(((mf*md.ac)+ms)*md.ad)+mr;}
fn t_nd(mu:Tae,mv:vec3f,mw:vec3f,mx:vec3f)->vec3f{let nc=(1f-mu.aa)*(1f-mu.aa);let _e13=t_jq(mu.aa,mu.ac,mw,mx);return mv*(_e13+(((1f-mu.ac)*nc)*(vec3(.066f)+(.68f*mw))));}
fn t_nx(ne:vec3f,nf:vec3f,ng:f32,nh:vec3f,ni:vec3f,nj:f32,nk:vec3f,nl:f32)->vec3f{let nu=nf*nj;let nv=ni*(nu+(.5f*nh));let nw=nl+(((1f-nl)*smoothstep(0f,.04f,nl))/21f);return mix(nk*(ne+nv),ne+(.5f*((nf*ng)+nu)),nw);}
fn t_oa(ny:Tae)->f32{return mix(.28f*ny.ab,1f,ny.ac);}
fn t_of(ob:f32,oc:f32)->f32{let _e4=t_ka(ob,oc,1.72f,.1f);return 1f-_e4;}
fn t_ok(og:f32,oh:f32)->f32{let _e4=t_ka(og,oh,1.65f,.12f);return _e4;}
fn t_pc(ol:f32,om:f32,on:vec3f,oo:vec3f,op:vec3f,oq:f32)->vec3f{let ox=.5f+(.5f*ol);let oy=1f-(om*mix(.45f,1f,ox));let oz=mix(oo,op,.35f+(.48f*ox));let pa=1f-(.5f*om);let pb=((oz*vec3f(.24f,.17f,.12f))*(1f-oq))*pa;return(on*(.72f*oy))+pb;}
fn t_po(pd:f32,pe:f32,pf:f32,pg:f32)->f32{let pl=.5f*max(max(pg,pf*min(.21f,pe)),.000001f);let pm=max(pd-pl,0f);let pn=min(pd+pl,1f);return max(min(pn,pe)-pm,0f)/max(pn-pm,.000000000001f);}
fn t_pz(pp:vec3f,pq:vec2f,pr:vec2f,ps:f32,pt:f32)->vec3f{let _e5=t_fw(pr,pr);let _e8=t_ia(pp,pq,_e5,1f-pt,ps);return _e8;}
fn tree_pigment(qa:f32,qb:bool,qc:vec3f,qd:vec3f,qe:vec3f,qf:vec3f,qg:vec4f,qh:f32,qi:f32,qj:vec2f,qk:vec4f,ql:f32,qm:f32)->vec3f{var rb:vec3f;let _e17=t_pz(select(qd,qc,qb),vec2f(.5f,0f),qj,ql,qm);rb=_e17;if(qa<.75f){let _e29=t_po(qh,qg.w,select(0f,1f,qh>0f),qi);rb=mix(select(qf,qe,qb),qg.xyz,_e29);}
let _e31=rb;let _e42=t_gv(_e31,qj,qk.xy,qk.zw,.5f,vec2(0f),select(ql,0f,qa<.75f),0f);return min(_e42,vec3(1f));}
fn tree_leaf(rd:bool,re:vec2f,rf:vec4f,rg:vec4f,rh:vec3f,ri:vec3f,rj:vec3f,rk:vec3f,rl:vec3f,rm:vec2f,rn:vec4f,ro:vec4f,rp:vec4f,rq:f32,rr:vec2f,rs:f32)->mat4x4f{var ta:vec3f;var tb:vec3f;var tc:bool;let sj=dpdx(ri);let sk=dpdy(ri);let sl=dpdx(re);let sm=dpdy(re);let sn=abs(sl)+abs(sm);let so=select(max(sn.x,sn.y),1f,(sn.x+sn.y)==0f);let _e34=t_cl(so,rg.w);let sq=saturate(abs(dot(rh,rj)));let _e38=t_bb(rg);let _e41=t_bi(rf.z,_e38,ro.x);let _e44=t_bn(rm.x,rn.zw);let _e49=t_dh(rd,select(rl,rk,rd),rf.z,_e44,_e41-1f);ta=_e49;let _e51=ta;let _e53=t_pz(_e51,re,rm,rp.w,rs);ta=_e53;let _e58=t_du(ro.y,rf.z,_e38.x,rg.w,_e34);let _e61=t_fw(rm,rm);let _e63=t_hh(_e58,1f-rs,_e61,rp.w);let su=_e63.x;let _e69=t_fo(rd,rr.x,su,rr.y,0f,0f);tb=_e69;if(ro.z>0f){tc=!(rd);}else{tc=false;}
let _e78=tc;if _e78{let _e79=ta;let _e82=t_ez(_e79,ro.z,sq,_e38.y,_e34);ta=_e82;let _e91=t_fo(false,rr.x,su,rr.y,ro.z,_e38.y*(1f-_e34));tb=_e91;}
let _e92=ta;let _e100=t_gv(_e92,rm,rn.xy,rn.zw,.5f,vec2(0f),rp.w,0f);let _e103=fwidth(rg.z);let _e105=t_cu(rg.z,_e103,ro.w);let _e106=t_bu(_e105,rq,so);let _e109=t_cb(_e100,_e41,_e106*rp.xyz);let _e110=t_cg(_e34,sq);let _e117=t_jd(rh,sj,sk,sl,sm,rf.xy,vec2(0f),select(-1f,1f,rd),_e110);let _e119=tb.y;let _e122=tb.x;let _e125=tb.z;return mat4x4f(vec4f(_e109,_e119),vec4f(_e117,_e122),vec4(_e125),vec4(0f));}
fn tree_tissue(te:f32,tf:vec4f,tg:vec4f,th:f32)->vec3f{if(te<.25f){return vec3(0f);}
let tm=te<.75f;let _e16=t_em(select(tf,tg,tm),th/(1f+th),1f,tm,0f);return _e16;}
fn tree_through(to:f32,tp:vec3f,tq:vec3f,tr:vec3f,ts:vec3f,tt:vec3f,tu:f32,tv:f32)->vec3f{if(to<.25f){return vec3(0f);}
let ue=dot(tr,tt);let _e13=t_ay(ue,tu);let _e21=t_ku(tr,ts,tt,vec3(1f),vec3(0f),tq,tv);return(tp*(_e13-saturate(ue)))+_e21;}
fn tree_shade(ug:f32,uh:vec4f)->Tae{let uk=1f-ug;let _e5=t_ok(uk,uh.z);let _e8=t_li(uk,_e5,uh.xy,uh.z);return _e8;}
fn tree_ambient(um:f32,un:f32,uo:f32,up:vec3f,uq:vec3f,ur:vec3f,us:vec4f,ut:f32,uu:f32,uv:vec3f,uw:vec3f,ux:vec3f,uy:vec3f,uz:f32)->vec3f{if(um<.25f){let _e19=t_of(1f-un,us.x);let _e21=t_pc(uo,_e19,uv,ux,uy*ur,uz);return up*_e21;}
let _e23=tree_shade(un,us);let vp=uw*_e23.ad;let _e31=t_lp(ur,us.w,select(t_am,ur,um<.75f));let _e34=t_mc(ux,vp,_e31,_e23.ab,_e23.ac);let _e37=t_mt(_e23,_e34,uv,vp,uo,us.w,0f);let _e38=t_nd(_e23,vp,_e31,uq);let vs=_e37+_e38;let vt=mix(_e34.af,_e34.ag,.5f+(.5f*uo));let _e53=t_nx(ux,vp,1f,uy,_e31,_e23.ac,up,uu);return((up*vs)+((uq*vt)*ut))+_e53;}
fn tree_reflected(vv:f32,vw:f32,vx:vec4f,vy:f32)->f32{if(vv<.25f){let _e9=t_of(1f-vw,vx.x);return 1f-_e9;}
let _e12=tree_shade(vw,vx);let _e13=t_oa(_e12);return(_e13*vy)/.04f;}`;
