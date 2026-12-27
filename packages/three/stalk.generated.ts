/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_stalk.wgsl`):
 * change that, never this. */
export const STALK_GLSL: string = `struct Sac{vec3 aa;vec3 ab;};struct Saf{vec4 ad;vec4 ae;};const uint s_ag=8u;const uint s_ah=6u;const float s_ai=8.0;const float s_aj=6.2831855;Saf u=Saf(vec4(.0),vec4(.0));vec3 s_ap(vec3 ak){vec3 an=vec3(.0,.0,1.0);bool ao=false;vec3 am=abs(ak);if(am.x<=am.y){ao=am.x<=am.z;}else{ao=false;}
bool _e16=ao;if(_e16){an=vec3(1.0,.0,.0);}else{if(am.y<=am.z){an=vec3(.0,1.0,.0);}
}
vec3 _e28=an;return normalize(cross(_e28,ak));}
vec3 s_au(vec3 aq,vec3 ar){if(dot(aq,aq)>1e-24){return normalize(aq);}
return ar;}
vec3 s_ax(float av){if(av>=.0){return vec3(.0,-1.0,.0);}
return vec3(.0,1.0,.0);}
vec3 s_bh(vec3 ay,float az,uint ba){vec3 _e3=s_ax(az);float bf=1.0-((float(ba)+.5)/8.0);float bg=abs(az)*(1.0-((bf*bf)*bf));vec3 _e20=s_au(ay+((_e3-ay)*bg),_e3);return _e20;}
vec3 s_bu(vec3 bi,vec3 bj,float bk,float bl,uint bm){vec3 bs=vec3(.0);uint bt=0u;bs=bi;bool loop_init=true;while(true){if(!loop_init){uint _e18=bt;bt=_e18+1u;}
loop_init=false;uint _e8=bt;if(_e8<bm){}else{break;}
{vec3 _e10=bs;uint _e11=bt;vec3 _e12=s_bh(bj,bl,_e11);bs=_e10+(_e12*(bk/8.0));}
}
vec3 _e20=bs;return _e20;}
Sac s_cu(vec3 bv,vec3 bw,float bx,uint by,uint bz,bool ca){vec3 cr=vec3(.0);vec3 cs=vec3(.0);vec3 ct=vec3(.0);float _e9=u.ad.y;vec3 _e10=s_ax(_e9);float _e14=u.ad.x;float _e18=u.ad.y;vec3 _e19=s_bu(bv,bw,_e14,_e18,by);float _e23=u.ad.y;vec3 _e28=s_bh(bw,_e23,max(by,1u)-1u);float _e32=u.ad.y;vec3 _e35=s_bh(bw,_e32,min(by,7u));vec3 _e37=s_au(_e28+_e35,_e35);vec3 _e39=s_ap(_e37);vec3 _e40=s_au(cross(bw,_e10),_e39);vec3 cn=normalize(cross(_e37,_e40));float co=(s_aj*float(bz))/6.0;cr=(_e40*cos(co))+(cn*sin(co));vec3 _e54=cr;cs=_e54;if(ca){vec4 _e58=u.ae;vec3 cp=_e58.xyz-_e19;vec3 _e62=s_au(cross(_e37,cp),_e40);cr=_e62*((bz==0u)?1.0:-1.0);vec3 _e69=cr;vec3 _e70=s_au(cp,_e69);cs=_e70;}
float cq=float(by)/s_ai;vec3 _e74=cr;float _e78=u.ad.z;ct=_e19+(_e74*mix(bx,_e78,cq));float _e85=ct.y;ct.y=max(_e85,.0);vec3 _e88=ct;vec3 _e89=cs;return Sac(_e88,_e89);}
float s_cx(float cv){float _e4=u.ad.z;return _e4*min(10.0*cv,1.0);}
vec3 s_di(uint cy,float cz){float dg=.0;float dh=2.8;float _e2=s_cx(cz);float _e6=u.ad.w;float dd=_e6*cz;float de=1.0-(min(15.0*_e2,dd)/max(dd,1e-9));if(cy<8u){return vec3(min(float(cy)/s_ai,de),1.0,.0);}
switch(cy){case 8u:{dh=1.0;break;}
case 9u:{dg=15.0;dh=1.0;break;}
case 10u:{dg=11.0;dh=2.3;break;}
case 11u:{dg=5.0;dh=3.0;break;}
case 14u:{dh=.0;break;}
default:{break;}
}
float _e37=dg;float df=1.0-(min(_e37*_e2,dd)/max(dd,1e-9));float _e45=dh;return vec3(df,_e45,(cy>12u)?1.0:.0);}
Sac s_dy(vec3 dj,mat3x3 dk,uint dl,uint dm,float dn){float dt=(s_aj*float(dm))/6.0;vec3 du=(dk[0]*cos(dt))+(dk[2]*sin(dt));vec3 _e17=s_di(dl,dn);float _e22=u.ad.w;vec3 dw=dj-(dk[1]*((_e22*dn)*(1.0-_e17.x)));float _e30=s_cx(dn);float dx=_e30*_e17.y;return Sac(dw+(du*dx),mix(du,dk[1],_e17.z));}
vec3 s_er(vec3 dz,vec3 ea,float eb,vec2 ec,float ed,float ee){float el=(((ed*ee)*ee)*ee)*ec.y;float em=el/(el+.025);vec3 en=vec3(.0,1.0,.0)-(dz*dz.y);vec3 eo=en*inversesqrt(max(dot(en,en),.0001));vec3 ep=eo*(((.58*eb)*(1.0-eb))*ec.y);vec3 eq=ea*((1.6*smoothstep(.72,1.0,eb))*ec.x);return(ep+eq)*em;}
Sac s_fl(vec2 es,vec3 et,mat3x3 eu,float ev,float ew,float ex,float ey){Sac fk=Sac(vec3(.0),vec3(.0));uint fg=uint(max(es.y,.0)+.5);uint fh=fg/s_ah;uint fi=fg%s_ah;if(es.x<-1.5){Sac _e24=s_cu(et,eu[1],ev,fh,fi,es.x<-2.5);return Sac(mix(et,_e24.aa,ew),_e24.ab);}
Sac _e29=s_dy(et,eu,fh,fi,ew);fk=_e29;vec3 _e32=fk.aa;vec3 _e35=fk.ab;vec3 _e36=s_di(fh,ew);vec4 _e40=u.ad;vec3 _e43=s_er(eu[1],_e35,_e36.x,_e40.zw,ey,ex*ev);fk.aa=_e32+(ew*_e43);Sac _e46=fk;return _e46;}
mat4x4 tree_stalk(vec2 fm,mat4x4 fn,vec2 fo,vec4 fp,float fq){bool ga=false;u=Saf(fp,vec4(.0));float fw=length(fn[0].xyz);mat3x3 fx=mat3x3(fn[0].xyz/vec3(fw),fn[1].xyz/vec3(fw),fn[2].xyz/vec3(fw));Sac _e29=s_fl(fm,fn[3].xyz,fx,fw,fo.y,fo.x,fq);if(fm.x>-1.5){ga=fm.y>=60.0;}else{ga=false;}
bool fz=ga;return mat4x4(vec4(_e29.aa.x,max(_e29.aa.y,.0),_e29.aa.z,1.0),vec4(_e29.ab,.0),vec4(fz?2.0:1.0),vec4(.0));}`;
export const STALK_WGSL: string = `struct Sac{aa:vec3f,
ab:vec3f,
}
struct Saf{ad:vec4f,
ae:vec4f,
}
const s_ag:u32=8u;const s_ah:u32=6u;const s_ai:f32=8f;const s_aj:f32=6.2831855f;var<private>u:Saf;fn s_ap(ak:vec3f)->vec3f{var an:vec3f=vec3f(0f,0f,1f);var ao:bool;let am=abs(ak);if(am.x<=am.y){ao=am.x<=am.z;}else{ao=false;}
let _e16=ao;if _e16{an=vec3f(1f,0f,0f);}else{if(am.y<=am.z){an=vec3f(0f,1f,0f);}
}
let _e28=an;return normalize(cross(_e28,ak));}
fn s_au(aq:vec3f,ar:vec3f)->vec3f{if(dot(aq,aq)>.000000000000000000000001f){return normalize(aq);}
return ar;}
fn s_ax(av:f32)->vec3f{if(av>=0f){return vec3f(0f,-1f,0f);}
return vec3f(0f,1f,0f);}
fn s_bh(ay:vec3f,az:f32,ba:u32)->vec3f{let _e3=s_ax(az);let bf=1f-((f32(ba)+.5f)/8f);let bg=abs(az)*(1f-((bf*bf)*bf));let _e20=s_au(ay+((_e3-ay)*bg),_e3);return _e20;}
fn s_bu(bi:vec3f,bj:vec3f,bk:f32,bl:f32,bm:u32)->vec3f{var bs:vec3f;var bt:u32=0u;bs=bi;loop{let _e8=bt;if(_e8<bm){}else{break;}
{let _e10=bs;let _e11=bt;let _e12=s_bh(bj,bl,_e11);bs=_e10+(_e12*(bk/8f));}
continuing{let _e18=bt;bt=_e18+1u;}
}
let _e20=bs;return _e20;}
fn s_cu(bv:vec3f,bw:vec3f,bx:f32,by:u32,bz:u32,ca:bool)->Sac{var cr:vec3f;var cs:vec3f;var ct:vec3f;let _e9=u.ad.y;let _e10=s_ax(_e9);let _e14=u.ad.x;let _e18=u.ad.y;let _e19=s_bu(bv,bw,_e14,_e18,by);let _e23=u.ad.y;let _e28=s_bh(bw,_e23,max(by,1u)-1u);let _e32=u.ad.y;let _e35=s_bh(bw,_e32,min(by,7u));let _e37=s_au(_e28+_e35,_e35);let _e39=s_ap(_e37);let _e40=s_au(cross(bw,_e10),_e39);let cn=normalize(cross(_e37,_e40));let co=(s_aj*f32(bz))/6f;cr=(_e40*cos(co))+(cn*sin(co));let _e54=cr;cs=_e54;if ca{let _e58=u.ae;let cp=_e58.xyz-_e19;let _e62=s_au(cross(_e37,cp),_e40);cr=_e62*select(-1f,1f,bz==0u);let _e69=cr;let _e70=s_au(cp,_e69);cs=_e70;}
let cq=f32(by)/s_ai;let _e74=cr;let _e78=u.ad.z;ct=_e19+(_e74*mix(bx,_e78,cq));let _e85=ct.y;ct.y=max(_e85,0f);let _e88=ct;let _e89=cs;return Sac(_e88,_e89);}
fn s_cx(cv:f32)->f32{let _e4=u.ad.z;return _e4*min(10f*cv,1f);}
fn s_di(cy:u32,cz:f32)->vec3f{var dg:f32=0f;var dh:f32=2.8f;let _e2=s_cx(cz);let _e6=u.ad.w;let dd=_e6*cz;let de=1f-(min(15f*_e2,dd)/max(dd,.000000001f));if(cy<8u){return vec3f(min(f32(cy)/s_ai,de),1f,0f);}
switch cy{case 8u:{dh=1f;}
case 9u:{dg=15f;dh=1f;}
case 10u:{dg=11f;dh=2.3f;}
case 11u:{dg=5f;dh=3f;}
case 14u:{dh=0f;}
default:{}
}
let _e37=dg;let df=1f-(min(_e37*_e2,dd)/max(dd,.000000001f));let _e45=dh;return vec3f(df,_e45,select(0f,1f,cy>12u));}
fn s_dy(dj:vec3f,dk:mat3x3f,dl:u32,dm:u32,dn:f32)->Sac{let dt=(s_aj*f32(dm))/6f;let du=(dk[0]*cos(dt))+(dk[2]*sin(dt));let _e17=s_di(dl,dn);let _e22=u.ad.w;let dw=dj-(dk[1]*((_e22*dn)*(1f-_e17.x)));let _e30=s_cx(dn);let dx=_e30*_e17.y;return Sac(dw+(du*dx),mix(du,dk[1],_e17.z));}
fn s_er(dz:vec3f,ea:vec3f,eb:f32,ec:vec2f,ed:f32,ee:f32)->vec3f{let el=(((ed*ee)*ee)*ee)*ec.y;let em=el/(el+.025f);let en=vec3f(0f,1f,0f)-(dz*dz.y);let eo=en*inverseSqrt(max(dot(en,en),.0001f));let ep=eo*(((.58f*eb)*(1f-eb))*ec.y);let eq=ea*((1.6f*smoothstep(.72f,1f,eb))*ec.x);return(ep+eq)*em;}
fn s_fl(es:vec2f,et:vec3f,eu:mat3x3f,ev:f32,ew:f32,ex:f32,ey:f32)->Sac{var fk:Sac;let fg=u32(max(es.y,0f)+.5f);let fh=fg/s_ah;let fi=fg%s_ah;if(es.x<-1.5f){let _e24=s_cu(et,eu[1],ev,fh,fi,es.x<-2.5f);return Sac(mix(et,_e24.aa,ew),_e24.ab);}
let _e29=s_dy(et,eu,fh,fi,ew);fk=_e29;let _e32=fk.aa;let _e35=fk.ab;let _e36=s_di(fh,ew);let _e40=u.ad;let _e43=s_er(eu[1],_e35,_e36.x,_e40.zw,ey,ex*ev);fk.aa=_e32+(ew*_e43);let _e46=fk;return _e46;}
fn tree_stalk(fm:vec2f,fn_:mat4x4f,fo:vec2f,fp:vec4f,fq:f32)->mat4x4f{var ga:bool;u=Saf(fp,vec4(0f));let fw=length(fn_[0].xyz);let fx=mat3x3f(fn_[0].xyz/vec3(fw),fn_[1].xyz/vec3(fw),fn_[2].xyz/vec3(fw));let _e29=s_fl(fm,fn_[3].xyz,fx,fw,fo.y,fo.x,fq);if(fm.x>-1.5f){ga=fm.y>=60f;}else{ga=false;}
let fz=ga;return mat4x4f(vec4f(_e29.aa.x,max(_e29.aa.y,0f),_e29.aa.z,1f),vec4f(_e29.ab,0f),vec4(select(1f,2f,fz)),vec4(0f));}`;
