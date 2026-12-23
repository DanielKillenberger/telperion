/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{
float ab;
float ac;
float ad;
float ae;
};
struct Taf{
vec3 ag;
vec3 ah;
float ai;
};
float t_aj(float ak,float al){
if((al<=.0)){
return max(ak,.0);
}
return max((ak+al),.0)/(1.0+al);
}
vec3 t_ao(vec4 ap,float aq,float ar,bool as,float at){
float az=aq/max((1.0-aq),.001);
float ba=as?1.0:smoothstep(.0,.02,ar);
float bb=max(ap.x,max(ap.y,ap.z));
float bc=.12*(1.0-bb);
vec3 bd=ap.xyz*inversesqrt(((bb*bb)+(bc*bc)));
float be=clamp(((ap.x-max(ap.y,ap.z))/max(.06,ap.x)),.0,1.0);
vec3 bf=bd*vec3(1.0,(1.0-(.8*be)),1.0);
return bf*(((ap.w*exp(-(az)))*ba)*(1.0-(.75*clamp(at,.0,1.0))));
}
vec3 t_bg(float bh,float bi,vec3 bj,vec3 bk){
float bp=clamp(bh,.0,1.0);
float bq=clamp((1.0-bi),.0,1.0);
float br=.05+((.62*bp)*sqrt(bp));
vec3 bs=mix(bj,max(bk,bj),.68);
return(bq*br)*(vec3(.01)+(.36*bs));
}
float t_bt(float bu,float bv,float bw,float bx){
float cc=clamp((1.0-bu),.0,1.0);
return max((1.0-((clamp(bv,.0,1.0)*bw)*cc)),bx);
}
vec3 t_cd(vec3 ce,vec3 cf,vec3 cg,vec3 ch,vec3 ci,vec3 cj,float ck){
float cs=dot(-(ce),cg);
float ct=clamp(((cs+.5)/2.25),.0,1.0);
float cu=clamp(-(dot(cf,cg)),.0,1.0);
float cv=1.0-((.64*cu)*cu);
float cw=(ct*.36)/(cv*cv);
return cj*((ch*mix(cw,clamp(cs,.0,1.0),ck))+(ci*ck));
}
Taa t_cx(float cy,float cz,vec2 da,float db){
float dg=1.0-cy;
float dh=1.0-(da.y*dg);
float di=((1.0-(da.x*dg))*dh)*cz;
float dj=clamp((db*2.4),.0,1.0);
float dk=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,cy)),dj);
return Taa(cy,dh,di,dk);
}
vec3 t_dl(vec3 dm,float dn){
return min(vec3(.88),((.45*dm)+(vec3(.86,1.0,.46)*dn)));
}
Taf t_dq(vec3 dr,vec3 ds,vec3 dt,float du,float dv){
vec3 eb=(ds*(1.0-dv))*(vec3(.07)+dt);
vec3 ec=dr*((.5*du)+(.5*dv));
return Taf(((ds*dv)+eb),(ec+eb),dv);
}
vec3 t_ed(Taa ee,Taf ef,vec3 eg,vec3 eh,float ei,float ej,float ek){
vec3 es=((ef.ah*(1.0-ee.ad))*(.5-(.5*ei)))*(.76+(.24*ee.ab));
vec3 et=eh*(((ej*(.28+(1.1*ek)))*(1.0-(.5*ei)))*ee.ad);
return(((eg*ee.ad)+et)*ee.ae)+es;
}
vec3 t_eu(Taa ev,vec3 ew,vec3 ex,vec3 ey){
float fd=(1.0-ev.ab)*(1.0-ev.ab);
vec3 _e13=t_bg(ev.ab,ev.ad,ex,ey);
return ew*(_e13+(((1.0-ev.ad)*fd)*(vec3(.066)+(.68*ex))));
}
vec3 t_fe(vec3 ff,vec3 fg,vec3 fh,vec3 fi,float fj,vec3 fk,float fl){
vec3 ft=fg*fj;
vec3 fu=fi*(ft+(.5*fh));
float fv=fl+(((1.0-fl)*smoothstep(.0,.04,fl))/21.0);
return mix((fk*(ff+fu)),(ff+(.5*(fg+ft))),fv);
}
float t_fw(Taa fx){
return mix((.28*fx.ac),1.0,fx.ad);
}
float t_fz(float ga,float gb){
float _e4=t_bt(ga,gb,1.72,.1);
return 1.0-_e4;
}
vec3 t_ge(float gf,float gg,vec3 gh,vec3 gi,vec3 gj,float gk){
float gr=.5+(.5*gf);
float gs=1.0-(gg*mix(.45,1.0,gr));
vec3 gt=mix(gi,gj,(.35+(.48*gr)));
float gu=1.0-(.5*gg);
vec3 gv=((gt*vec3(.24,.17,.12))*(1.0-gk))*gu;
return(gh*(.72*gs))+gv;
}
vec3 tree_tissue(float gw,vec4 gx,vec4 gy,float gz){
if((gw<.25)){
return vec3(.0);
}
bool he=gw<.75;
vec3 _e16=t_ao((he?gy:gx),(gz/(1.0+gz)),1.0,he,.0);
return _e16;
}
vec3 tree_through(float hf,vec3 hg,vec3 hh,vec3 hi,vec3 hj,vec3 hk,float hl,float hm){
if((hf<.25)){
return vec3(.0);
}
float hv=dot(hi,hk);
float _e13=t_aj(hv,hl);
vec3 _e21=t_cd(hi,hj,hk,vec3(1.0),vec3(.0),hh,hm);
return(hg*(_e13-clamp(hv,.0,1.0)))+_e21;
}
Taa tree_shade(float hw,vec4 hx){
float ia=1.0-hw;
float _e7=t_bt(ia,hx.z,1.65,.12);
Taa _e10=t_cx(ia,_e7,hx.xy,hx.z);
return _e10;
}
vec3 tree_ambient(float ib,float ic,float id,vec3 ie,vec3 if_,vec3 ig,vec4 ih,float ii,float ij,vec3 ik,vec3 il,vec3 im,vec3 in_,float io){
if((ib<.25)){
float _e19=t_fz((1.0-ic),ih.x);
vec3 _e21=t_ge(id,_e19,ik,im,(in_*ig),io);
return ie*_e21;
}
Taa _e23=tree_shade(ic,ih);
vec3 je=il*_e23.ae;
vec3 _e27=t_dl(ig,ih.w);
Taf _e30=t_dq(im,je,_e27,_e23.ac,_e23.ad);
vec3 _e33=t_ed(_e23,_e30,ik,je,id,ih.w,.0);
vec3 _e34=t_eu(_e23,je,_e27,if_);
vec3 jh=_e33+_e34;
vec3 ji=mix(_e30.ag,_e30.ah,(.5+(.5*id)));
vec3 _e48=t_fe(im,je,in_,_e27,_e23.ad,ie,ij);
return((ie*jh)+((if_*ji)*ii))+_e48;
}
float tree_reflected(float jj,float jk,vec4 jl,float jm){
if((jj<.25)){
float _e9=t_fz((1.0-jk),jl.x);
return 1.0-_e9;
}
Taa _e12=tree_shade(jk,jl);
float _e13=t_fw(_e12);
return(_e13*jm)/.04;
}`;
export const LIGHT_WGSL = `struct Taa{
ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{
ag:vec3f,
ah:vec3f,
ai:f32,
}
fn t_aj(ak:f32,al:f32)->f32{
if(al<=0f){
return max(ak,0f);
}
return max((ak+al),0f)/(1f+al);
}
fn t_ao(ap:vec4f,aq:f32,ar:f32,as_:bool,at:f32)->vec3f{
let az=aq/max((1f-aq),.001f);
let ba=select(smoothstep(0f,.02f,ar),1f,as_);
let bb=max(ap.x,max(ap.y,ap.z));
let bc=.12f*(1f-bb);
let bd=ap.xyz*inverseSqrt(((bb*bb)+(bc*bc)));
let be=saturate(((ap.x-max(ap.y,ap.z))/max(.06f,ap.x)));
let bf=bd*vec3f(1f,(1f-(.8f*be)),1f);
return bf*(((ap.w*exp(-(az)))*ba)*(1f-(.75f*saturate(at))));
}
fn t_bg(bh:f32,bi:f32,bj:vec3f,bk:vec3f)->vec3f{
let bp=clamp(bh,0f,1f);
let bq=clamp((1f-bi),0f,1f);
let br=.05f+((.62f*bp)*sqrt(bp));
let bs=mix(bj,max(bk,bj),.68f);
return(bq*br)*(vec3(.01f)+(.36f*bs));
}
fn t_bt(bu:f32,bv:f32,bw:f32,bx:f32)->f32{
let cc=clamp((1f-bu),0f,1f);
return max((1f-((clamp(bv,0f,1f)*bw)*cc)),bx);
}
fn t_cd(ce:vec3f,cf:vec3f,cg:vec3f,ch:vec3f,ci:vec3f,cj:vec3f,ck:f32)->vec3f{
let cs=dot(-(ce),cg);
let ct=saturate(((cs+.5f)/2.25f));
let cu=saturate(-(dot(cf,cg)));
let cv=1f-((.64f*cu)*cu);
let cw=(ct*.36f)/(cv*cv);
return cj*((ch*mix(cw,saturate(cs),ck))+(ci*ck));
}
fn t_cx(cy:f32,cz:f32,da:vec2f,db:f32)->Taa{
let dg=1f-cy;
let dh=1f-(da.y*dg);
let di=((1f-(da.x*dg))*dh)*cz;
let dj=clamp((db*2.4f),0f,1f);
let dk=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,cy)),dj);
return Taa(cy,dh,di,dk);
}
fn t_dl(dm:vec3f,dn:f32)->vec3f{
return min(vec3(.88f),((.45f*dm)+(vec3f(.86f,1f,.46f)*dn)));
}
fn t_dq(dr:vec3f,ds:vec3f,dt:vec3f,du:f32,dv:f32)->Taf{
let eb=(ds*(1f-dv))*(vec3(.07f)+dt);
let ec=dr*((.5f*du)+(.5f*dv));
return Taf(((ds*dv)+eb),(ec+eb),dv);
}
fn t_ed(ee:Taa,ef:Taf,eg:vec3f,eh:vec3f,ei:f32,ej:f32,ek:f32)->vec3f{
let es=((ef.ah*(1f-ee.ad))*(.5f-(.5f*ei)))*(.76f+(.24f*ee.ab));
let et=eh*(((ej*(.28f+(1.1f*ek)))*(1f-(.5f*ei)))*ee.ad);
return(((eg*ee.ad)+et)*ee.ae)+es;
}
fn t_eu(ev:Taa,ew:vec3f,ex:vec3f,ey:vec3f)->vec3f{
let fd=(1f-ev.ab)*(1f-ev.ab);
let _e13=t_bg(ev.ab,ev.ad,ex,ey);
return ew*(_e13+(((1f-ev.ad)*fd)*(vec3(.066f)+(.68f*ex))));
}
fn t_fe(ff:vec3f,fg:vec3f,fh:vec3f,fi:vec3f,fj:f32,fk:vec3f,fl:f32)->vec3f{
let ft=fg*fj;
let fu=fi*(ft+(.5f*fh));
let fv=fl+(((1f-fl)*smoothstep(0f,.04f,fl))/21f);
return mix((fk*(ff+fu)),(ff+(.5f*(fg+ft))),fv);
}
fn t_fw(fx:Taa)->f32{
return mix((.28f*fx.ac),1f,fx.ad);
}
fn t_fz(ga:f32,gb:f32)->f32{
let _e4=t_bt(ga,gb,1.72f,.1f);
return 1f-_e4;
}
fn t_ge(gf:f32,gg:f32,gh:vec3f,gi:vec3f,gj:vec3f,gk:f32)->vec3f{
let gr=.5f+(.5f*gf);
let gs=1f-(gg*mix(.45f,1f,gr));
let gt=mix(gi,gj,(.35f+(.48f*gr)));
let gu=1f-(.5f*gg);
let gv=((gt*vec3f(.24f,.17f,.12f))*(1f-gk))*gu;
return(gh*(.72f*gs))+gv;
}
fn tree_tissue(gw:f32,gx:vec4f,gy:vec4f,gz:f32)->vec3f{
if(gw<.25f){
return vec3(0f);
}
let he=gw<.75f;
let _e16=t_ao(select(gx,gy,he),(gz/(1f+gz)),1f,he,0f);
return _e16;
}
fn tree_through(hf:f32,hg:vec3f,hh:vec3f,hi:vec3f,hj:vec3f,hk:vec3f,hl:f32,hm:f32)->vec3f{
if(hf<.25f){
return vec3(0f);
}
let hv=dot(hi,hk);
let _e13=t_aj(hv,hl);
let _e21=t_cd(hi,hj,hk,vec3(1f),vec3(0f),hh,hm);
return(hg*(_e13-saturate(hv)))+_e21;
}
fn tree_shade(hw:f32,hx:vec4f)->Taa{
let ia=1f-hw;
let _e7=t_bt(ia,hx.z,1.65f,.12f);
let _e10=t_cx(ia,_e7,hx.xy,hx.z);
return _e10;
}
fn tree_ambient(ib:f32,ic:f32,id:f32,ie:vec3f,if_:vec3f,ig:vec3f,ih:vec4f,ii:f32,ij:f32,ik:vec3f,il:vec3f,im:vec3f,in:vec3f,io:f32)->vec3f{
if(ib<.25f){
let _e19=t_fz((1f-ic),ih.x);
let _e21=t_ge(id,_e19,ik,im,(in*ig),io);
return ie*_e21;
}
let _e23=tree_shade(ic,ih);
let je=il*_e23.ae;
let _e27=t_dl(ig,ih.w);
let _e30=t_dq(im,je,_e27,_e23.ac,_e23.ad);
let _e33=t_ed(_e23,_e30,ik,je,id,ih.w,0f);
let _e34=t_eu(_e23,je,_e27,if_);
let jh=_e33+_e34;
let ji=mix(_e30.ag,_e30.ah,(.5f+(.5f*id)));
let _e48=t_fe(im,je,in,_e27,_e23.ad,ie,ij);
return((ie*jh)+((if_*ji)*ii))+_e48;
}
fn tree_reflected(jj:f32,jk:f32,jl:vec4f,jm:f32)->f32{
if(jj<.25f){
let _e9=t_fz((1f-jk),jl.x);
return 1f-_e9;
}
let _e12=tree_shade(jk,jl);
let _e13=t_fw(_e12);
return(_e13*jm)/.04f;
}`;
