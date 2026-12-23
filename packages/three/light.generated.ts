/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};float t_aj(float ak,float al){if(al<=.0){return max(ak,.0);}
return max(ak+al,.0)/(1.0+al);}
vec3 t_ao(vec4 ap,float aq,float ar,bool as,float at){float az=aq/max(1.0-aq,.001);float ba=as?1.0:smoothstep(.0,.02,ar);float bb=max(ap.x,max(ap.y,ap.z));float bc=.12*(1.0-bb);vec3 bd=ap.xyz*inversesqrt((bb*bb)+(bc*bc));float be=clamp((ap.x-max(ap.y,ap.z))/max(.06,ap.x),.0,1.0);vec3 bf=bd*vec3(1.0,1.0-(.8*be),1.0);return bf*(((ap.w*exp(-(az)))*ba)*(1.0-(.75*clamp(at,.0,1.0))));}
vec3 t_bg(float bh,float bi,vec3 bj,vec3 bk){float bp=clamp(bh,.0,1.0);float bq=clamp(1.0-bi,.0,1.0);float br=.05+((.62*bp)*sqrt(bp));vec3 bs=mix(bj,max(bk,bj),.68);return(bq*br)*(vec3(.01)+(.36*bs));}
float t_bt(float bu,float bv,float bw,float bx){float cc=clamp(1.0-bu,.0,1.0);return max(1.0-((clamp(bv,.0,1.0)*bw)*cc),bx);}
vec3 t_cd(vec3 ce,vec3 cf,vec3 cg,vec3 ch,vec3 ci,vec3 cj,float ck){float cs=dot(-(ce),cg);float ct=clamp((cs+.5)/2.25,.0,1.0);float cu=clamp(-(dot(cf,cg)),.0,1.0);float cv=1.0-((.64*cu)*cu);float cw=(ct*.36)/(cv*cv);return cj*((ch*mix(cw,clamp(cs,.0,1.0),ck))+(ci*ck));}
Taa t_cx(float cy,float cz,vec2 da,float db){float dg=1.0-cy;float dh=1.0-(da.y*dg);float di=((1.0-(da.x*dg))*dh)*cz;float dj=clamp(db*2.4,.0,1.0);float dk=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,cy)),dj);return Taa(cy,dh,di,dk);}
vec3 t_dl(vec3 dm,float dn){return min(vec3(.88),(.45*dm)+(vec3(.86,1.0,.46)*dn));}
Taf t_dq(vec3 dr,vec3 ds,vec3 dt,float du,float dv){vec3 eb=(ds*(1.0-dv))*(vec3(.07)+dt);vec3 ec=dr*((.5*du)+(.5*dv));return Taf((ds*dv)+eb,ec+eb,dv);}
vec3 t_ed(Taa ee,Taf ef,vec3 eg,vec3 eh,float ei,float ej,float ek){vec3 es=((ef.ah*(1.0-ee.ad))*(.5-(.5*ei)))*(.76+(.24*ee.ab));vec3 et=eh*(((ej*(.28+(1.1*ek)))*(1.0-(.5*ei)))*ee.ad);return(((eg*ee.ad)+et)*ee.ae)+es;}
vec3 t_eu(Taa ev,vec3 ew,vec3 ex,vec3 ey){float fd=(1.0-ev.ab)*(1.0-ev.ab);vec3 _e13=t_bg(ev.ab,ev.ad,ex,ey);return ew*(_e13+(((1.0-ev.ad)*fd)*(vec3(.066)+(.68*ex))));}
vec3 t_fe(vec3 ff,vec3 fg,vec3 fh,vec3 fi,float fj,vec3 fk,float fl){vec3 ft=fg*fj;vec3 fu=fi*(ft+(.5*fh));float fv=fl+(((1.0-fl)*smoothstep(.0,.04,fl))/21.0);return mix(fk*(ff+fu),ff+(.5*(fg+ft)),fv);}
float t_fw(Taa fx){return mix(.28*fx.ac,1.0,fx.ad);}
float t_fz(float ga,float gb){float _e4=t_bt(ga,gb,1.72,.1);return 1.0-_e4;}
vec3 t_ge(float gf,float gg,vec3 gh,vec3 gi,vec3 gj,float gk){float gr=.5+(.5*gf);float gs=1.0-(gg*mix(.45,1.0,gr));vec3 gt=mix(gi,gj,.35+(.48*gr));float gu=1.0-(.5*gg);vec3 gv=((gt*vec3(.24,.17,.12))*(1.0-gk))*gu;return(gh*(.72*gs))+gv;}
vec3 tree_back(vec3 gw,vec3 gx,vec3 gy,vec3 gz,float ha){vec3 hg=mix(gx,gz,ha);vec3 hh=mix(gy,gz,ha);vec3 hi=vec3(.33333334);float hj=dot(hg,hi);float hk=dot(gw,hi);float hl=dot(hh,hi);float hm=(hk+.0001)/(hj+.0001);vec3 hn=hg-vec3(hj);vec3 ho=gw-vec3(hk);vec3 hp=hh-vec3(hl);vec3 hq=((dot(hn,ho)+(1e-6*hm))*hp)+cross(cross(hn,ho),hp);return max(vec3(hl*hm)+(hq/vec3(dot(hn,hn)+1e-6)),vec3(.0));}
vec3 tree_tissue(float hr,vec4 hs,vec4 ht,float hu){if(hr<.25){return vec3(.0);}
bool hz=hr<.75;vec3 _e16=t_ao(hz?ht:hs,hu/(1.0+hu),1.0,hz,.0);return _e16;}
vec3 tree_through(float ia,vec3 ib,vec3 ic,vec3 id,vec3 ie,vec3 if_,float ig,float ih){if(ia<.25){return vec3(.0);}
float iq=dot(id,if_);float _e13=t_aj(iq,ig);vec3 _e21=t_cd(id,ie,if_,vec3(1.0),vec3(.0),ic,ih);return(ib*(_e13-clamp(iq,.0,1.0)))+_e21;}
Taa tree_shade(float ir,vec4 is){float iv=1.0-ir;float _e7=t_bt(iv,is.z,1.65,.12);Taa _e10=t_cx(iv,_e7,is.xy,is.z);return _e10;}
vec3 tree_ambient(float iw,float ix,float iy,vec3 iz,vec3 ja,vec3 jb,vec4 jc,float jd,float je,vec3 jf,vec3 jg,vec3 jh,vec3 ji,float jj){if(iw<.25){float _e19=t_fz(1.0-ix,jc.x);vec3 _e21=t_ge(iy,_e19,jf,jh,ji*jb,jj);return iz*_e21;}
Taa _e23=tree_shade(ix,jc);vec3 jz=jg*_e23.ae;vec3 _e27=t_dl(jb,jc.w);Taf _e30=t_dq(jh,jz,_e27,_e23.ac,_e23.ad);vec3 _e33=t_ed(_e23,_e30,jf,jz,iy,jc.w,.0);vec3 _e34=t_eu(_e23,jz,_e27,ja);vec3 kc=_e33+_e34;vec3 kd=mix(_e30.ag,_e30.ah,.5+(.5*iy));vec3 _e48=t_fe(jh,jz,ji,_e27,_e23.ad,iz,je);return((iz*kc)+((ja*kd)*jd))+_e48;}
float tree_reflected(float ke,float kf,vec4 kg,float kh){if(ke<.25){float _e9=t_fz(1.0-kf,kg.x);return 1.0-_e9;}
Taa _e12=tree_shade(kf,kg);float _e13=t_fw(_e12);return(_e13*kh)/.04;}`;
export const LIGHT_WGSL = `struct Taa{ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{ag:vec3f,
ah:vec3f,
ai:f32,
}
fn t_aj(ak:f32,al:f32)->f32{if(al<=0f){return max(ak,0f);}
return max(ak+al,0f)/(1f+al);}
fn t_ao(ap:vec4f,aq:f32,ar:f32,as_:bool,at:f32)->vec3f{let az=aq/max(1f-aq,.001f);let ba=select(smoothstep(0f,.02f,ar),1f,as_);let bb=max(ap.x,max(ap.y,ap.z));let bc=.12f*(1f-bb);let bd=ap.xyz*inverseSqrt((bb*bb)+(bc*bc));let be=saturate((ap.x-max(ap.y,ap.z))/max(.06f,ap.x));let bf=bd*vec3f(1f,1f-(.8f*be),1f);return bf*(((ap.w*exp(-(az)))*ba)*(1f-(.75f*saturate(at))));}
fn t_bg(bh:f32,bi:f32,bj:vec3f,bk:vec3f)->vec3f{let bp=clamp(bh,0f,1f);let bq=clamp(1f-bi,0f,1f);let br=.05f+((.62f*bp)*sqrt(bp));let bs=mix(bj,max(bk,bj),.68f);return(bq*br)*(vec3(.01f)+(.36f*bs));}
fn t_bt(bu:f32,bv:f32,bw:f32,bx:f32)->f32{let cc=clamp(1f-bu,0f,1f);return max(1f-((clamp(bv,0f,1f)*bw)*cc),bx);}
fn t_cd(ce:vec3f,cf:vec3f,cg:vec3f,ch:vec3f,ci:vec3f,cj:vec3f,ck:f32)->vec3f{let cs=dot(-(ce),cg);let ct=saturate((cs+.5f)/2.25f);let cu=saturate(-(dot(cf,cg)));let cv=1f-((.64f*cu)*cu);let cw=(ct*.36f)/(cv*cv);return cj*((ch*mix(cw,saturate(cs),ck))+(ci*ck));}
fn t_cx(cy:f32,cz:f32,da:vec2f,db:f32)->Taa{let dg=1f-cy;let dh=1f-(da.y*dg);let di=((1f-(da.x*dg))*dh)*cz;let dj=clamp(db*2.4f,0f,1f);let dk=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,cy)),dj);return Taa(cy,dh,di,dk);}
fn t_dl(dm:vec3f,dn:f32)->vec3f{return min(vec3(.88f),(.45f*dm)+(vec3f(.86f,1f,.46f)*dn));}
fn t_dq(dr:vec3f,ds:vec3f,dt:vec3f,du:f32,dv:f32)->Taf{let eb=(ds*(1f-dv))*(vec3(.07f)+dt);let ec=dr*((.5f*du)+(.5f*dv));return Taf((ds*dv)+eb,ec+eb,dv);}
fn t_ed(ee:Taa,ef:Taf,eg:vec3f,eh:vec3f,ei:f32,ej:f32,ek:f32)->vec3f{let es=((ef.ah*(1f-ee.ad))*(.5f-(.5f*ei)))*(.76f+(.24f*ee.ab));let et=eh*(((ej*(.28f+(1.1f*ek)))*(1f-(.5f*ei)))*ee.ad);return(((eg*ee.ad)+et)*ee.ae)+es;}
fn t_eu(ev:Taa,ew:vec3f,ex:vec3f,ey:vec3f)->vec3f{let fd=(1f-ev.ab)*(1f-ev.ab);let _e13=t_bg(ev.ab,ev.ad,ex,ey);return ew*(_e13+(((1f-ev.ad)*fd)*(vec3(.066f)+(.68f*ex))));}
fn t_fe(ff:vec3f,fg:vec3f,fh:vec3f,fi:vec3f,fj:f32,fk:vec3f,fl:f32)->vec3f{let ft=fg*fj;let fu=fi*(ft+(.5f*fh));let fv=fl+(((1f-fl)*smoothstep(0f,.04f,fl))/21f);return mix(fk*(ff+fu),ff+(.5f*(fg+ft)),fv);}
fn t_fw(fx:Taa)->f32{return mix(.28f*fx.ac,1f,fx.ad);}
fn t_fz(ga:f32,gb:f32)->f32{let _e4=t_bt(ga,gb,1.72f,.1f);return 1f-_e4;}
fn t_ge(gf:f32,gg:f32,gh:vec3f,gi:vec3f,gj:vec3f,gk:f32)->vec3f{let gr=.5f+(.5f*gf);let gs=1f-(gg*mix(.45f,1f,gr));let gt=mix(gi,gj,.35f+(.48f*gr));let gu=1f-(.5f*gg);let gv=((gt*vec3f(.24f,.17f,.12f))*(1f-gk))*gu;return(gh*(.72f*gs))+gv;}
fn tree_back(gw:vec3f,gx:vec3f,gy:vec3f,gz:vec3f,ha:f32)->vec3f{let hg=mix(gx,gz,ha);let hh=mix(gy,gz,ha);let hi=vec3(.33333334f);let hj=dot(hg,hi);let hk=dot(gw,hi);let hl=dot(hh,hi);let hm=(hk+.0001f)/(hj+.0001f);let hn=hg-vec3(hj);let ho=gw-vec3(hk);let hp=hh-vec3(hl);let hq=((dot(hn,ho)+(.000001f*hm))*hp)+cross(cross(hn,ho),hp);return max(vec3(hl*hm)+(hq/vec3(dot(hn,hn)+.000001f)),vec3(0f));}
fn tree_tissue(hr:f32,hs:vec4f,ht:vec4f,hu:f32)->vec3f{if(hr<.25f){return vec3(0f);}
let hz=hr<.75f;let _e16=t_ao(select(hs,ht,hz),hu/(1f+hu),1f,hz,0f);return _e16;}
fn tree_through(ia:f32,ib:vec3f,ic:vec3f,id:vec3f,ie:vec3f,if_:vec3f,ig:f32,ih:f32)->vec3f{if(ia<.25f){return vec3(0f);}
let iq=dot(id,if_);let _e13=t_aj(iq,ig);let _e21=t_cd(id,ie,if_,vec3(1f),vec3(0f),ic,ih);return(ib*(_e13-saturate(iq)))+_e21;}
fn tree_shade(ir:f32,is:vec4f)->Taa{let iv=1f-ir;let _e7=t_bt(iv,is.z,1.65f,.12f);let _e10=t_cx(iv,_e7,is.xy,is.z);return _e10;}
fn tree_ambient(iw:f32,ix:f32,iy:f32,iz:vec3f,ja:vec3f,jb:vec3f,jc:vec4f,jd:f32,je:f32,jf:vec3f,jg:vec3f,jh:vec3f,ji:vec3f,jj:f32)->vec3f{if(iw<.25f){let _e19=t_fz(1f-ix,jc.x);let _e21=t_ge(iy,_e19,jf,jh,ji*jb,jj);return iz*_e21;}
let _e23=tree_shade(ix,jc);let jz=jg*_e23.ae;let _e27=t_dl(jb,jc.w);let _e30=t_dq(jh,jz,_e27,_e23.ac,_e23.ad);let _e33=t_ed(_e23,_e30,jf,jz,iy,jc.w,0f);let _e34=t_eu(_e23,jz,_e27,ja);let kc=_e33+_e34;let kd=mix(_e30.ag,_e30.ah,.5f+(.5f*iy));let _e48=t_fe(jh,jz,ji,_e27,_e23.ad,iz,je);return((iz*kc)+((ja*kd)*jd))+_e48;}
fn tree_reflected(ke:f32,kf:f32,kg:vec4f,kh:f32)->f32{if(ke<.25f){let _e9=t_fz(1f-kf,kg.x);return 1f-_e9;}
let _e12=tree_shade(kf,kg);let _e13=t_fw(_e12);return(_e13*kh)/.04f;}`;
