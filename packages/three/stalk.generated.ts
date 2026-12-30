/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_stalk.wgsl`):
 * change that, never this. */
export const STALK_GLSL: string = `struct Sac{vec3 aa;vec3 ab;};struct Saf{vec4 ad;vec4 ae;};const uint s_ag=8u;const uint s_ah=6u;const float s_ai=8.0;const float s_aj=6.2831855;Saf s_u=Saf(vec4(.0),vec4(.0));vec3 s_ap(vec3 ak){vec3 an=vec3(.0,.0,1.0);bool ao=false;vec3 am=abs(ak);if(am.x<=am.y){ao=am.x<=am.z;}else{ao=false;}
bool _gc=ao;if(_gc){an=vec3(1.0,.0,.0);}else{if(am.y<=am.z){an=vec3(.0,1.0,.0);}
}
vec3 _gd=an;return normalize(cross(_gd,ak));}
vec3 s_au(vec3 aq,vec3 ar){if(dot(aq,aq)>1e-24){return normalize(aq);}
return ar;}
vec3 s_ax(float av){if(av>=.0){return vec3(.0,-1.0,.0);}
return vec3(.0,1.0,.0);}
vec3 s_bh(vec3 ay,float az,uint ba){vec3 _ge=s_ax(az);float bf=1.0-((float(ba)+.5)/8.0);float bg=abs(az)*(1.0-((bf*bf)*bf));vec3 _gf=s_au(ay+((_ge-ay)*bg),_ge);return _gf;}
vec3 s_bu(vec3 bi,vec3 bj,float bk,float bl,uint bm){vec3 bs=vec3(.0);uint bt=0u;bs=bi;bool loop_init=true;while(true){if(!loop_init){uint _gg=bt;bt=_gg+1u;}
loop_init=false;uint _gh=bt;if(_gh<bm){}else{break;}
{vec3 _gi=bs;uint _gj=bt;vec3 _gk=s_bh(bj,bl,_gj);bs=_gi+(_gk*(bk/8.0));}
}
vec3 _gl=bs;return _gl;}
Sac s_cu(vec3 bv,vec3 bw,float bx,uint by,uint bz,bool ca){vec3 cr=vec3(.0);vec3 cs=vec3(.0);vec3 ct=vec3(.0);float _gm=s_u.ad.y;vec3 _gn=s_ax(_gm);float _go=s_u.ad.x;float _gp=s_u.ad.y;vec3 _gq=s_bu(bv,bw,_go,_gp,by);float _gr=s_u.ad.y;vec3 _gs=s_bh(bw,_gr,max(by,1u)-1u);float _gt=s_u.ad.y;vec3 _gu=s_bh(bw,_gt,min(by,7u));vec3 _gv=s_au(_gs+_gu,_gu);vec3 _gw=s_ap(_gv);vec3 _gx=s_au(cross(bw,_gn),_gw);vec3 cn=normalize(cross(_gv,_gx));float co=(s_aj*float(bz))/6.0;cr=(_gx*cos(co))+(cn*sin(co));vec3 _gy=cr;cs=_gy;if(ca){vec4 _gz=s_u.ae;vec3 cp=_gz.xyz-_gq;vec3 _ha=s_au(cross(_gv,cp),_gx);cr=_ha*((bz==0u)?1.0:-1.0);vec3 _hb=cr;vec3 _hc=s_au(cp,_hb);cs=_hc;}
float cq=float(by)/s_ai;vec3 _hd=cr;float _he=s_u.ad.z;ct=_gq+(_hd*mix(bx,_he,cq));float _hf=ct.y;ct.y=max(_hf,.0);vec3 _hg=ct;vec3 _hh=cs;return Sac(_hg,_hh);}
float s_cx(float cv){float _hi=s_u.ad.z;return _hi*min(10.0*cv,1.0);}
vec3 s_di(uint cy,float cz){float dg=.0;float dh=2.8;float _hj=s_cx(cz);float _hk=s_u.ad.w;float dd=_hk*cz;float de=1.0-(min(15.0*_hj,dd)/max(dd,1e-9));if(cy<8u){return vec3(min(float(cy)/s_ai,de),1.0,.0);}
switch(cy){case 8u:{dh=1.0;break;}
case 9u:{dg=15.0;dh=1.0;break;}
case 10u:{dg=11.0;dh=2.3;break;}
case 11u:{dg=5.0;dh=3.0;break;}
case 14u:{dh=.0;break;}
default:{break;}
}
float _hl=dg;float df=1.0-(min(_hl*_hj,dd)/max(dd,1e-9));float _hm=dh;return vec3(df,_hm,(cy>12u)?1.0:.0);}
Sac s_dy(vec3 dj,mat3x3 dk,uint dl,uint dm,float dn){float dt=(s_aj*float(dm))/6.0;vec3 du=(dk[0]*cos(dt))+(dk[2]*sin(dt));vec3 _hn=s_di(dl,dn);float _ho=s_u.ad.w;vec3 dw=dj-(dk[1]*((_ho*dn)*(1.0-_hn.x)));float _hp=s_cx(dn);float dx=_hp*_hn.y;return Sac(dw+(du*dx),mix(du,dk[1],_hn.z));}
vec3 s_er(vec3 dz,vec3 ea,float eb,vec2 ec,float ed,float ee){float el=(((ed*ee)*ee)*ee)*ec.y;float em=el/(el+.025);vec3 en=vec3(.0,1.0,.0)-(dz*dz.y);vec3 eo=en*inversesqrt(max(dot(en,en),.0001));vec3 ep=eo*(((.58*eb)*(1.0-eb))*ec.y);vec3 eq=ea*((1.6*smoothstep(.72,1.0,eb))*ec.x);return(ep+eq)*em;}
Sac s_fl(vec2 es,vec3 et,mat3x3 eu,float ev,float ew,float ex,float ey){Sac fk=Sac(vec3(.0),vec3(.0));uint fg=uint(max(es.y,.0)+.5);uint fh=fg/s_ah;uint fi=fg%s_ah;if(es.x<-1.5){Sac _hq=s_cu(et,eu[1],ev,fh,fi,es.x<-2.5);return Sac(mix(et,_hq.aa,ew),_hq.ab);}
Sac _hr=s_dy(et,eu,fh,fi,ew);fk=_hr;vec3 _hs=fk.aa;vec3 _ht=fk.ab;vec3 _hu=s_di(fh,ew);vec4 _hv=s_u.ad;vec3 _hw=s_er(eu[1],_ht,_hu.x,_hv.zw,ey,ex*ev);fk.aa=_hs+(ew*_hw);Sac _hx=fk;return _hx;}
mat4x4 tree_stalk(vec2 fm,mat4x4 fn,vec2 fo,vec4 fp,float fq){bool ga=false;s_u=Saf(fp,vec4(.0));float fw=length(fn[0].xyz);mat3x3 fx=mat3x3(fn[0].xyz/vec3(fw),fn[1].xyz/vec3(fw),fn[2].xyz/vec3(fw));Sac _hy=s_fl(fm,fn[3].xyz,fx,fw,fo.y,fo.x,fq);if(fm.x>-1.5){ga=fm.y>=60.0;}else{ga=false;}
bool fz=ga;return mat4x4(vec4(_hy.aa.x,max(_hy.aa.y,.0),_hy.aa.z,1.0),vec4(_hy.ab,.0),vec4(fz?2.0:1.0),vec4(.0));}`;
export const STALK_WGSL: string = `struct Sac{aa:vec3f,
ab:vec3f,
}
struct Saf{ad:vec4f,
ae:vec4f,
}
const s_ag:u32=8u;const s_ah:u32=6u;const s_ai:f32=8f;const s_aj:f32=6.2831855f;var<private>s_u:Saf;fn s_ap(ak:vec3f)->vec3f{var an:vec3f=vec3f(0f,0f,1f);var ao:bool;let am=abs(ak);if(am.x<=am.y){ao=am.x<=am.z;}else{ao=false;}
let _gc=ao;if _gc{an=vec3f(1f,0f,0f);}else{if(am.y<=am.z){an=vec3f(0f,1f,0f);}
}
let _gd=an;return normalize(cross(_gd,ak));}
fn s_au(aq:vec3f,ar:vec3f)->vec3f{if(dot(aq,aq)>.000000000000000000000001f){return normalize(aq);}
return ar;}
fn s_ax(av:f32)->vec3f{if(av>=0f){return vec3f(0f,-1f,0f);}
return vec3f(0f,1f,0f);}
fn s_bh(ay:vec3f,az:f32,ba:u32)->vec3f{let _ge=s_ax(az);let bf=1f-((f32(ba)+.5f)/8f);let bg=abs(az)*(1f-((bf*bf)*bf));let _gf=s_au(ay+((_ge-ay)*bg),_ge);return _gf;}
fn s_bu(bi:vec3f,bj:vec3f,bk:f32,bl:f32,bm:u32)->vec3f{var bs:vec3f;var bt:u32=0u;bs=bi;loop{let _gg=bt;if(_gg<bm){}else{break;}
{let _gi=bs;let _gh=bt;let _hz=s_bh(bj,bl,_gh);bs=_gi+(_hz*(bk/8f));}
continuing{let _gj=bt;bt=_gj+1u;}
}
let _gl=bs;return _gl;}
fn s_cu(bv:vec3f,bw:vec3f,bx:f32,by:u32,bz:u32,ca:bool)->Sac{var cr:vec3f;var cs:vec3f;var ct:vec3f;let _gm=s_u.ad.y;let _gn=s_ax(_gm);let _go=s_u.ad.x;let _gp=s_u.ad.y;let _gq=s_bu(bv,bw,_go,_gp,by);let _gr=s_u.ad.y;let _gs=s_bh(bw,_gr,max(by,1u)-1u);let _gt=s_u.ad.y;let _gu=s_bh(bw,_gt,min(by,7u));let _gv=s_au(_gs+_gu,_gu);let _gw=s_ap(_gv);let _gx=s_au(cross(bw,_gn),_gw);let cn=normalize(cross(_gv,_gx));let co=(s_aj*f32(bz))/6f;cr=(_gx*cos(co))+(cn*sin(co));let _gy=cr;cs=_gy;if ca{let _gz=s_u.ae;let cp=_gz.xyz-_gq;let _ha=s_au(cross(_gv,cp),_gx);cr=_ha*select(-1f,1f,bz==0u);let _hb=cr;let _hc=s_au(cp,_hb);cs=_hc;}
let cq=f32(by)/s_ai;let _hd=cr;let _he=s_u.ad.z;ct=_gq+(_hd*mix(bx,_he,cq));let _hf=ct.y;ct.y=max(_hf,0f);let _hg=ct;let _hh=cs;return Sac(_hg,_hh);}
fn s_cx(cv:f32)->f32{let _hi=s_u.ad.z;return _hi*min(10f*cv,1f);}
fn s_di(cy:u32,cz:f32)->vec3f{var dg:f32=0f;var dh:f32=2.8f;let _hj=s_cx(cz);let _hk=s_u.ad.w;let dd=_hk*cz;let de=1f-(min(15f*_hj,dd)/max(dd,.000000001f));if(cy<8u){return vec3f(min(f32(cy)/s_ai,de),1f,0f);}
switch cy{case 8u:{dh=1f;}
case 9u:{dg=15f;dh=1f;}
case 10u:{dg=11f;dh=2.3f;}
case 11u:{dg=5f;dh=3f;}
case 14u:{dh=0f;}
default:{}
}
let _hl=dg;let df=1f-(min(_hl*_hj,dd)/max(dd,.000000001f));let _hm=dh;return vec3f(df,_hm,select(0f,1f,cy>12u));}
fn s_dy(dj:vec3f,dk:mat3x3f,dl:u32,dm:u32,dn:f32)->Sac{let dt=(s_aj*f32(dm))/6f;let du=(dk[0]*cos(dt))+(dk[2]*sin(dt));let _hn=s_di(dl,dn);let _ho=s_u.ad.w;let dw=dj-(dk[1]*((_ho*dn)*(1f-_hn.x)));let _hp=s_cx(dn);let dx=_hp*_hn.y;return Sac(dw+(du*dx),mix(du,dk[1],_hn.z));}
fn s_er(dz:vec3f,ea:vec3f,eb:f32,ec:vec2f,ed:f32,ee:f32)->vec3f{let el=(((ed*ee)*ee)*ee)*ec.y;let em=el/(el+.025f);let en=vec3f(0f,1f,0f)-(dz*dz.y);let eo=en*inverseSqrt(max(dot(en,en),.0001f));let ep=eo*(((.58f*eb)*(1f-eb))*ec.y);let eq=ea*((1.6f*smoothstep(.72f,1f,eb))*ec.x);return(ep+eq)*em;}
fn s_fl(es:vec2f,et:vec3f,eu:mat3x3f,ev:f32,ew:f32,ex:f32,ey:f32)->Sac{var fk:Sac;let fg=u32(max(es.y,0f)+.5f);let fh=fg/s_ah;let fi=fg%s_ah;if(es.x<-1.5f){let _ia=s_cu(et,eu[1],ev,fh,fi,es.x<-2.5f);return Sac(mix(et,_ia.aa,ew),_ia.ab);}
let _hr=s_dy(et,eu,fh,fi,ew);fk=_hr;let _hs=fk.aa;let _ht=fk.ab;let _hu=s_di(fh,ew);let _hv=s_u.ad;let _hw=s_er(eu[1],_ht,_hu.x,_hv.zw,ey,ex*ev);fk.aa=_hs+(ew*_hw);let _hx=fk;return _hx;}
fn tree_stalk(fm:vec2f,fn_:mat4x4f,fo:vec2f,fp:vec4f,fq:f32)->mat4x4f{var ga:bool;s_u=Saf(fp,vec4(0f));let fw=length(fn_[0].xyz);let fx=mat3x3f(fn_[0].xyz/vec3(fw),fn_[1].xyz/vec3(fw),fn_[2].xyz/vec3(fw));let _ib=s_fl(fm,fn_[3].xyz,fx,fw,fo.y,fo.x,fq);if(fm.x>-1.5f){ga=fm.y>=60f;}else{ga=false;}
let fz=ga;return mat4x4f(vec4f(_ib.aa.x,max(_ib.aa.y,0f),_ib.aa.z,1f),vec4f(_ib.ab,0f),vec4(select(1f,2f,fz)),vec4(0f));}`;
