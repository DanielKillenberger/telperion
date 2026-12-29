/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_cone.wgsl`):
 * change that, never this. */
export const CONE_GLSL: string = `struct Kac{vec4 aa;vec4 ab;};const float k_ad=1040.0;const float k_ae=-1048.0;const float k_af=.8;const uint k_ag=8u;const uint k_ah=6u;const float k_ai=8.0;const float k_aj=6.2831855;Kac k_u=Kac(vec4(.0),vec4(.0));vec3 k_as(vec3 ak,vec3 al,float am,float an){return mix(mix(vec3(.052,.078,.022),ak,am),al,an);}
float k_bh(vec2 at,float au,float av,bool aw){vec2 bb=clamp(at,vec2(.0,-1.0),vec2(1.0));float bc=mix(mix(.4,.55,av),1.0,smoothstep(.36,.97,bb.x))*(aw?.8:1.0);float bd=bb.x+((bb.y*bb.y)/6.0);float be=max(au,.012);float bf=smoothstep(.945-be,.945+be,bd);float bg=smoothstep(.8,.93,bd)*(1.0-bf);return bc*(1.0+(((.55*bf)-(.38*bg))*clamp(1.0-(4.0*(be-.012)),.0,1.0)));}
float k_bk(float bi){float _dw=k_u.aa.z;return _dw*min(10.0*bi,1.0);}
vec3 k_bv(uint bl,float bm){float bt=.0;float bu=2.8;float _dx=k_bk(bm);float _dy=k_u.aa.w;float bq=_dy*bm;float br=1.0-(min(15.0*_dx,bq)/max(bq,1e-9));if(bl<8u){return vec3(min(float(bl)/k_ai,br),1.0,.0);}
switch(bl){case 8u:{bu=1.0;break;}
case 9u:{bt=15.0;bu=1.0;break;}
case 10u:{bt=11.0;bu=2.3;break;}
case 11u:{bt=5.0;bu=3.0;break;}
case 14u:{bu=.0;break;}
default:{break;}
}
float _dz=bt;float bs=1.0-(min(_dz*_dx,bq)/max(bq,1e-9));float _ea=bu;return vec3(bs,_ea,(bl>12u)?1.0:.0);}
vec3 k_cj(mat3x3 bw,uint bx,uint by,float bz){if(bx<8u){return vec3(.0,.0,.0);}
float ce=(k_aj*float(by))/6.0;vec3 cf=(bw[0]*cos(ce))+(bw[2]*sin(ce));float cg=float(min(bx-8u,6u))/6.0;float ch=5.0*smoothstep(.6,1.0,cg);vec3 _eb=k_bv(bx,bz);float ci=(1.0+((1.6*cg)*cg))-_eb.y;float _ec=k_bk(bz);return((cf*ci)+(bw[1]*ch))*_ec;}
vec3 tree_shut(vec3 ck,vec3 cl,float cm){float cq=length(cl);float cr=(.5*cq)*(1.0-cm);vec4 cs=vec4(cl*(sin(cr)/max(cq,1e-9)),cos(cr));return ck+(2.0*cross(cs.xyz,cross(cs.xyz,ck)+(cs.w*ck)));}
vec3 tree_scale(vec3 cu,vec3 cv,float cw,float cx,vec2 cy,float cz,float da,bool db){vec3 _ed=k_as(cu,cv,cw,cx);float _ee=k_bh(cy,cz,da,db);return _ed*mix(_ee,1.0,cw);}
vec3 tree_cone_stalk(vec2 dl,mat4x4 dm,float dn,vec4 do_){if(dl.x<-1.5){return vec3(.0);}
k_u=Kac(do_,vec4(.0));mat3x3 dt=mat3x3(normalize(dm[0].xyz),normalize(dm[1].xyz),normalize(dm[2].xyz));uint du=uint(max(dl.y,.0)+.5);vec3 _ef=k_cj(dt,du/k_ah,du%k_ah,dn);return _ef;}`;
export const CONE_WGSL: string = `struct Kac{aa:vec4f,
ab:vec4f,
}
const k_ad:f32=1040f;const k_ae:f32=-1048f;const k_af:f32=.8f;const k_ag:u32=8u;const k_ah:u32=6u;const k_ai:f32=8f;const k_aj:f32=6.2831855f;var<private>k_u:Kac;fn k_as(ak:vec3f,al:vec3f,am:f32,an:f32)->vec3f{return mix(mix(vec3f(.052f,.078f,.022f),ak,am),al,an);}
fn k_bh(at:vec2f,au:f32,av:f32,aw:bool)->f32{let bb=clamp(at,vec2f(0f,-1f),vec2(1f));let bc=mix(mix(.4f,.55f,av),1f,smoothstep(.36f,.97f,bb.x))*select(1f,.8f,aw);let bd=bb.x+((bb.y*bb.y)/6f);let be=max(au,.012f);let bf=smoothstep(.945f-be,.945f+be,bd);let bg=smoothstep(.8f,.93f,bd)*(1f-bf);return bc*(1f+(((.55f*bf)-(.38f*bg))*saturate(1f-(4f*(be-.012f)))));}
fn k_bk(bi:f32)->f32{let _dw=k_u.aa.z;return _dw*min(10f*bi,1f);}
fn k_bv(bl:u32,bm:f32)->vec3f{var bt:f32=0f;var bu:f32=2.8f;let _dx=k_bk(bm);let _dy=k_u.aa.w;let bq=_dy*bm;let br=1f-(min(15f*_dx,bq)/max(bq,.000000001f));if(bl<8u){return vec3f(min(f32(bl)/k_ai,br),1f,0f);}
switch bl{case 8u:{bu=1f;}
case 9u:{bt=15f;bu=1f;}
case 10u:{bt=11f;bu=2.3f;}
case 11u:{bt=5f;bu=3f;}
case 14u:{bu=0f;}
default:{}
}
let _dz=bt;let bs=1f-(min(_dz*_dx,bq)/max(bq,.000000001f));let _ea=bu;return vec3f(bs,_ea,select(0f,1f,bl>12u));}
fn k_cj(bw:mat3x3f,bx:u32,by:u32,bz:f32)->vec3f{if(bx<8u){return vec3f(0f,0f,0f);}
let ce=(k_aj*f32(by))/6f;let cf=(bw[0]*cos(ce))+(bw[2]*sin(ce));let cg=f32(min(bx-8u,6u))/6f;let ch=5f*smoothstep(.6f,1f,cg);let _eb=k_bv(bx,bz);let ci=(1f+((1.6f*cg)*cg))-_eb.y;let _ec=k_bk(bz);return((cf*ci)+(bw[1]*ch))*_ec;}
fn tree_shut(ck:vec3f,cl:vec3f,cm:f32)->vec3f{let cq=length(cl);let cr=(.5f*cq)*(1f-cm);let cs=vec4f(cl*(sin(cr)/max(cq,.000000001f)),cos(cr));return ck+(2f*cross(cs.xyz,cross(cs.xyz,ck)+(cs.w*ck)));}
fn tree_scale(cu:vec3f,cv:vec3f,cw:f32,cx:f32,cy:vec2f,cz:f32,da:f32,db:bool)->vec3f{let _ed=k_as(cu,cv,cw,cx);let _ee=k_bh(cy,cz,da,db);return _ed*mix(_ee,1f,cw);}
fn tree_cone_stalk(dl:vec2f,dm:mat4x4f,dn:f32,do_:vec4f)->vec3f{if(dl.x<-1.5f){return vec3(0f);}
k_u=Kac(do_,vec4(0f));let dt=mat3x3f(normalize(dm[0].xyz),normalize(dm[1].xyz),normalize(dm[2].xyz));let du=u32(max(dl.y,0f)+.5f);let _ef=k_cj(dt,du/k_ah,du%k_ah,dn);return _ef;}`;
