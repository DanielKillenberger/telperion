/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_stalk.wgsl`):
 * change that, never this. */
export const STALK_GLSL: string = `struct Sac{vec3 aa;vec3 ab;};struct Saf{vec4 ad;vec4 ae;};const uint s_ag=8u;const uint s_ah=6u;const float s_ai=8.0;const float s_aj=6.2831855;Saf u=Saf(vec4(.0),vec4(.0));vec3 s_ap(vec3 ak){vec3 an=vec3(.0,.0,1.0);bool ao=false;vec3 am=abs(ak);if(am.x<=am.y){ao=am.x<=am.z;}else{ao=false;}
bool _gu=ao;if(_gu){an=vec3(1.0,.0,.0);}else{if(am.y<=am.z){an=vec3(.0,1.0,.0);}
}
vec3 _gv=an;return normalize(cross(_gv,ak));}
vec3 s_au(vec3 aq,vec3 ar){if(dot(aq,aq)>1e-24){return normalize(aq);}
return ar;}
vec3 s_ax(float av){if(av>=.0){return vec3(.0,-1.0,.0);}
return vec3(.0,1.0,.0);}
vec3 s_bh(vec3 ay,float az,uint ba){vec3 _gw=s_ax(az);float bf=1.0-((float(ba)+.5)/8.0);float bg=abs(az)*(1.0-((bf*bf)*bf));vec3 _gx=s_au(ay+((_gw-ay)*bg),_gw);return _gx;}
vec3 s_bu(vec3 bi,vec3 bj,float bk,float bl,uint bm){vec3 bs=vec3(.0);uint bt=0u;bs=bi;bool loop_init=true;while(true){if(!loop_init){uint _gy=bt;bt=_gy+1u;}
loop_init=false;uint _gz=bt;if(_gz<bm){}else{break;}
{vec3 _ha=bs;uint _hb=bt;vec3 _hc=s_bh(bj,bl,_hb);bs=_ha+(_hc*(bk/8.0));}
}
vec3 _hd=bs;return _hd;}
Sac s_cu(vec3 bv,vec3 bw,float bx,uint by,uint bz,bool ca){vec3 cr=vec3(.0);vec3 cs=vec3(.0);vec3 ct=vec3(.0);float _he=u.ad.y;vec3 _hf=s_ax(_he);float _hg=u.ad.x;float _hh=u.ad.y;vec3 _hi=s_bu(bv,bw,_hg,_hh,by);float _hj=u.ad.y;vec3 _hk=s_bh(bw,_hj,max(by,1u)-1u);float _hl=u.ad.y;vec3 _hm=s_bh(bw,_hl,min(by,7u));vec3 _hn=s_au(_hk+_hm,_hm);vec3 _ho=s_ap(_hn);vec3 _hp=s_au(cross(bw,_hf),_ho);vec3 cn=normalize(cross(_hn,_hp));float co=(s_aj*float(bz))/6.0;cr=(_hp*cos(co))+(cn*sin(co));vec3 _hq=cr;cs=_hq;if(ca){vec4 _hr=u.ae;vec3 cp=_hr.xyz-_hi;vec3 _hs=s_au(cross(_hn,cp),_hp);cr=_hs*((bz==0u)?1.0:-1.0);vec3 _ht=cr;vec3 _hu=s_au(cp,_ht);cs=_hu;}
float cq=float(by)/s_ai;vec3 _hv=cr;float _hw=u.ad.z;ct=_hi+(_hv*mix(bx,_hw,cq));float _hx=ct.y;ct.y=max(_hx,.0);vec3 _hy=ct;vec3 _hz=cs;return Sac(_hy,_hz);}
float s_cx(float cv){float _ia=u.ad.z;return _ia*min(10.0*cv,1.0);}
vec3 s_di(uint cy,float cz){float dg=.0;float dh=2.8;float _ib=s_cx(cz);float _ic=u.ad.w;float dd=_ic*cz;float de=1.0-(min(15.0*_ib,dd)/max(dd,1e-9));if(cy<8u){return vec3(min(float(cy)/s_ai,de),1.0,.0);}
switch(cy){case 8u:{dh=1.0;break;}
case 9u:{dg=15.0;dh=1.0;break;}
case 10u:{dg=11.0;dh=2.3;break;}
case 11u:{dg=5.0;dh=3.0;break;}
case 14u:{dh=.0;break;}
default:{break;}
}
float _id=dg;float df=1.0-(min(_id*_ib,dd)/max(dd,1e-9));float _ie=dh;return vec3(df,_ie,(cy>12u)?1.0:.0);}
vec3 s_dw(mat3x3 dj,uint dk,uint dl,float dm){if(dk<8u){return vec3(.0,.0,.0);}
float dr=(s_aj*float(dl))/6.0;vec3 ds=(dj[0]*cos(dr))+(dj[2]*sin(dr));float dt=float(min(dk-8u,6u))/6.0;float du=5.0*smoothstep(.6,1.0,dt);vec3 _if=s_di(dk,dm);float dv=(1.0+((1.6*dt)*dt))-_if.y;float _ig=s_cx(dm);return((ds*dv)+(dj[1]*du))*_ig;}
Sac s_em(vec3 dx,mat3x3 dy,uint dz,uint ea,float eb){float eh=(s_aj*float(ea))/6.0;vec3 ei=(dy[0]*cos(eh))+(dy[2]*sin(eh));vec3 _ih=s_di(dz,eb);float _ii=u.ad.w;vec3 ek=dx-(dy[1]*((_ii*eb)*(1.0-_ih.x)));float _ij=s_cx(eb);float el=_ij*_ih.y;return Sac(ek+(ei*el),mix(ei,dy[1],_ih.z));}
vec3 s_ff(vec3 en,vec3 eo,float ep,vec2 eq,float er,float es){float ez=(((er*es)*es)*es)*eq.y;float fa=ez/(ez+.025);vec3 fb=vec3(.0,1.0,.0)-(en*en.y);vec3 fc=fb*inversesqrt(max(dot(fb,fb),.0001));vec3 fd=fc*(((.58*ep)*(1.0-ep))*eq.y);vec3 fe=eo*((1.6*smoothstep(.72,1.0,ep))*eq.x);return(fd+fe)*fa;}
Sac s_fz(vec2 fg,vec3 fh,mat3x3 fi,float fj,float fk,float fl,float fm){Sac fy=Sac(vec3(.0),vec3(.0));uint fu=uint(max(fg.y,.0)+.5);uint fv=fu/s_ah;uint fw=fu%s_ah;if(fg.x<-1.5){Sac _ik=s_cu(fh,fi[1],fj,fv,fw,fg.x<-2.5);return Sac(mix(fh,_ik.aa,fk),_ik.ab);}
Sac _il=s_em(fh,fi,fv,fw,fk);fy=_il;vec3 _im=fy.aa;vec3 _in=fy.ab;vec3 _io=s_di(fv,fk);vec4 _ip=u.ad;vec3 _iq=s_ff(fi[1],_in,_io.x,_ip.zw,fm,fl*fj);fy.aa=_im+(fk*_iq);Sac _ir=fy;return _ir;}
mat4x4 tree_stalk(vec2 ga,mat4x4 gb,vec3 gc,vec4 gd,float ge){Sac gp=Sac(vec3(.0),vec3(.0));bool gq=false;bool gr=false;bool gs=false;u=Saf(gd,vec4(.0));float gk=length(gb[0].xyz);mat3x3 gl=mat3x3(gb[0].xyz/vec3(gk),gb[1].xyz/vec3(gk),gb[2].xyz/vec3(gk));Sac _is=s_fz(ga,gb[3].xyz,gl,gk,gc.y,gc.x,ge);gp=_is;bool gm=ga.x>-1.5;if(gc.z>.0){gq=gm;}else{gq=false;}
bool _it=gq;if(_it){uint gn=uint(max(ga.y,.0)+.5);vec3 _iu=gp.aa;vec3 _iv=s_dw(gl,gn/s_ah,gn%s_ah,gc.y);gp.aa=_iu+(_iv*gc.z);}
if(gm){gr=gc.z<.5;}else{gr=false;}
bool _iw=gr;if(_iw){gs=ga.y>=60.0;}else{gs=false;}
bool go=gs;float _ix=gp.aa.x;float _iy=gp.aa.y;float _iz=gp.aa.z;vec3 _ja=gp.ab;return mat4x4(vec4(_ix,max(_iy,.0),_iz,1.0),vec4(_ja,.0),vec4(go?2.0:1.0),vec4(.0));}`;
export const STALK_WGSL: string = `struct Sac{aa:vec3f,
ab:vec3f,
}
struct Saf{ad:vec4f,
ae:vec4f,
}
const s_ag:u32=8u;const s_ah:u32=6u;const s_ai:f32=8f;const s_aj:f32=6.2831855f;var<private>u:Saf;fn s_ap(ak:vec3f)->vec3f{var an:vec3f=vec3f(0f,0f,1f);var ao:bool;let am=abs(ak);if(am.x<=am.y){ao=am.x<=am.z;}else{ao=false;}
let _gu=ao;if _gu{an=vec3f(1f,0f,0f);}else{if(am.y<=am.z){an=vec3f(0f,1f,0f);}
}
let _gv=an;return normalize(cross(_gv,ak));}
fn s_au(aq:vec3f,ar:vec3f)->vec3f{if(dot(aq,aq)>.000000000000000000000001f){return normalize(aq);}
return ar;}
fn s_ax(av:f32)->vec3f{if(av>=0f){return vec3f(0f,-1f,0f);}
return vec3f(0f,1f,0f);}
fn s_bh(ay:vec3f,az:f32,ba:u32)->vec3f{let _gw=s_ax(az);let bf=1f-((f32(ba)+.5f)/8f);let bg=abs(az)*(1f-((bf*bf)*bf));let _gx=s_au(ay+((_gw-ay)*bg),_gw);return _gx;}
fn s_bu(bi:vec3f,bj:vec3f,bk:f32,bl:f32,bm:u32)->vec3f{var bs:vec3f;var bt:u32=0u;bs=bi;loop{let _gy=bt;if(_gy<bm){}else{break;}
{let _ha=bs;let _gz=bt;let _jb=s_bh(bj,bl,_gz);bs=_ha+(_jb*(bk/8f));}
continuing{let _hb=bt;bt=_hb+1u;}
}
let _hd=bs;return _hd;}
fn s_cu(bv:vec3f,bw:vec3f,bx:f32,by:u32,bz:u32,ca:bool)->Sac{var cr:vec3f;var cs:vec3f;var ct:vec3f;let _he=u.ad.y;let _hf=s_ax(_he);let _hg=u.ad.x;let _hh=u.ad.y;let _hi=s_bu(bv,bw,_hg,_hh,by);let _hj=u.ad.y;let _hk=s_bh(bw,_hj,max(by,1u)-1u);let _hl=u.ad.y;let _hm=s_bh(bw,_hl,min(by,7u));let _hn=s_au(_hk+_hm,_hm);let _ho=s_ap(_hn);let _hp=s_au(cross(bw,_hf),_ho);let cn=normalize(cross(_hn,_hp));let co=(s_aj*f32(bz))/6f;cr=(_hp*cos(co))+(cn*sin(co));let _hq=cr;cs=_hq;if ca{let _hr=u.ae;let cp=_hr.xyz-_hi;let _hs=s_au(cross(_hn,cp),_hp);cr=_hs*select(-1f,1f,bz==0u);let _ht=cr;let _hu=s_au(cp,_ht);cs=_hu;}
let cq=f32(by)/s_ai;let _hv=cr;let _hw=u.ad.z;ct=_hi+(_hv*mix(bx,_hw,cq));let _hx=ct.y;ct.y=max(_hx,0f);let _hy=ct;let _hz=cs;return Sac(_hy,_hz);}
fn s_cx(cv:f32)->f32{let _ia=u.ad.z;return _ia*min(10f*cv,1f);}
fn s_di(cy:u32,cz:f32)->vec3f{var dg:f32=0f;var dh:f32=2.8f;let _ib=s_cx(cz);let _ic=u.ad.w;let dd=_ic*cz;let de=1f-(min(15f*_ib,dd)/max(dd,.000000001f));if(cy<8u){return vec3f(min(f32(cy)/s_ai,de),1f,0f);}
switch cy{case 8u:{dh=1f;}
case 9u:{dg=15f;dh=1f;}
case 10u:{dg=11f;dh=2.3f;}
case 11u:{dg=5f;dh=3f;}
case 14u:{dh=0f;}
default:{}
}
let _id=dg;let df=1f-(min(_id*_ib,dd)/max(dd,.000000001f));let _ie=dh;return vec3f(df,_ie,select(0f,1f,cy>12u));}
fn s_dw(dj:mat3x3f,dk:u32,dl:u32,dm:f32)->vec3f{if(dk<8u){return vec3f(0f,0f,0f);}
let dr=(s_aj*f32(dl))/6f;let ds=(dj[0]*cos(dr))+(dj[2]*sin(dr));let dt=f32(min(dk-8u,6u))/6f;let du=5f*smoothstep(.6f,1f,dt);let _if=s_di(dk,dm);let dv=(1f+((1.6f*dt)*dt))-_if.y;let _ig=s_cx(dm);return((ds*dv)+(dj[1]*du))*_ig;}
fn s_em(dx:vec3f,dy:mat3x3f,dz:u32,ea:u32,eb:f32)->Sac{let eh=(s_aj*f32(ea))/6f;let ei=(dy[0]*cos(eh))+(dy[2]*sin(eh));let _ih=s_di(dz,eb);let _ii=u.ad.w;let ek=dx-(dy[1]*((_ii*eb)*(1f-_ih.x)));let _ij=s_cx(eb);let el=_ij*_ih.y;return Sac(ek+(ei*el),mix(ei,dy[1],_ih.z));}
fn s_ff(en:vec3f,eo:vec3f,ep:f32,eq:vec2f,er:f32,es:f32)->vec3f{let ez=(((er*es)*es)*es)*eq.y;let fa=ez/(ez+.025f);let fb=vec3f(0f,1f,0f)-(en*en.y);let fc=fb*inverseSqrt(max(dot(fb,fb),.0001f));let fd=fc*(((.58f*ep)*(1f-ep))*eq.y);let fe=eo*((1.6f*smoothstep(.72f,1f,ep))*eq.x);return(fd+fe)*fa;}
fn s_fz(fg:vec2f,fh:vec3f,fi:mat3x3f,fj:f32,fk:f32,fl:f32,fm:f32)->Sac{var fy:Sac;let fu=u32(max(fg.y,0f)+.5f);let fv=fu/s_ah;let fw=fu%s_ah;if(fg.x<-1.5f){let _jc=s_cu(fh,fi[1],fj,fv,fw,fg.x<-2.5f);return Sac(mix(fh,_jc.aa,fk),_jc.ab);}
let _il=s_em(fh,fi,fv,fw,fk);fy=_il;let _im=fy.aa;let _in=fy.ab;let _io=s_di(fv,fk);let _ip=u.ad;let _iq=s_ff(fi[1],_in,_io.x,_ip.zw,fm,fl*fj);fy.aa=_im+(fk*_iq);let _ir=fy;return _ir;}
fn tree_stalk(ga:vec2f,gb:mat4x4f,gc:vec3f,gd:vec4f,ge:f32)->mat4x4f{var gp:Sac;var gq:bool;var gr:bool;var gs:bool;u=Saf(gd,vec4(0f));let gk=length(gb[0].xyz);let gl=mat3x3f(gb[0].xyz/vec3(gk),gb[1].xyz/vec3(gk),gb[2].xyz/vec3(gk));let _is=s_fz(ga,gb[3].xyz,gl,gk,gc.y,gc.x,ge);gp=_is;let gm=ga.x>-1.5f;if(gc.z>0f){gq=gm;}else{gq=false;}
let _it=gq;if _it{let gn=u32(max(ga.y,0f)+.5f);let _iu=gp.aa;let _iv=s_dw(gl,gn/s_ah,gn%s_ah,gc.y);gp.aa=_iu+(_iv*gc.z);}
if gm{gr=gc.z<.5f;}else{gr=false;}
let _iw=gr;if _iw{gs=ga.y>=60f;}else{gs=false;}
let go=gs;let _ix=gp.aa.x;let _iy=gp.aa.y;let _iz=gp.aa.z;let _ja=gp.ab;return mat4x4f(vec4f(_ix,max(_iy,0f),_iz,1f),vec4f(_ja,0f),vec4(select(1f,2f,go)),vec4(0f));}`;
