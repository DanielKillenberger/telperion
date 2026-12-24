/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float LEAF_BLADE=1040.0;const float LEAF_BLADE_UNDER=-1048.0;const float LEAF_ROUND=.8;const vec3 LEAF_TISSUE=vec3(.86,1.0,.46);vec3 t_aj(vec3 ak,float al){vec3 ao=vec3(.5773503);float ap=al*6.2831855;return((ak*cos(ap))+(cross(ao,ak)*sin(ap)))+((ao*dot(ao,ak))*(1.0-cos(ap)));}
float t_aq(float ar,float as){if(as<=.0){return max(ar,.0);}
return max(ar+as,.0)/(1.0+as);}
vec3 t_av(vec4 aw,float ax,float ay,bool az,float ba){float bg=ax/max(1.0-ax,.001);float bh=az?1.0:smoothstep(.0,.02,ay);float bi=max(aw.x,max(aw.y,aw.z));float bj=.12*(1.0-bi);vec3 bk=aw.xyz*inversesqrt((bi*bi)+(bj*bj));float bl=clamp((aw.x-max(aw.y,aw.z))/max(.06,aw.x),.0,1.0);vec3 bm=bk*vec3(1.0,1.0-(.8*bl),1.0);return bm*(((aw.w*exp(-(bg)))*bh)*(1.0-(.75*clamp(ba,.0,1.0))));}
float t_bn(float bo){return abs((2.0*fract(bo))-1.0);}
vec3 t_bq(vec3 br,vec2 bs,vec2 bt,vec2 bu,float bv,vec2 bw,float bx,float by){vec3 col=vec3(.0);float ch=bx*(1.0-clamp(by,.0,1.0));float ci=(clamp(bv,.0,1.0)-.5)*2.0;float cj=mix(bt.x,bt.y,bs.x)+(ch*((.018*((bs.x*2.0)-1.0))+(.013*bw.x)));float ck=max(.42,(1.0+mix(bu.x,bu.y,bs.y))+(ch*(((.46*((bs.y*2.0)-1.0))+(.24*bw.y))+(.16*ci))));vec3 cl=vec3(1.0)+(ch*((vec3(.28,.09,-.18)*bw.x)+(vec3(.08,.09,-.05)*ci)));vec3 _e76=t_aj(br,cj);col=(_e76*ck)*cl;vec3 _e80=col;float cm=dot(_e80,vec3(.213,.715,.072));float _e95=t_bn((bs.x*3.7)+(bs.y*2.3));float cn=(ch*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(cm))*cn);vec3 _e107=col;return max(_e107,vec3(.0));}
vec3 t_co(float cp,float cq,vec3 cr,vec3 cs){float cx=clamp(cp,.0,1.0);float cy=clamp(1.0-cq,.0,1.0);float cz=.05+((.62*cx)*sqrt(cx));vec3 da=mix(cr,max(cs,cr),.68);return(cy*cz)*(vec3(.01)+(.36*da));}
float t_db(float dc,float dd,float de,float df){float dk=clamp(1.0-dc,.0,1.0);return max(1.0-((clamp(dd,.0,1.0)*de)*dk),df);}
vec3 t_dl(vec3 dm,vec3 dn,vec3 do_,vec3 dp,vec3 dq,vec3 dr,float ds){float ea=dot(-(dm),do_);float eb=clamp((ea+.5)/2.25,.0,1.0);float ec=clamp(-(dot(dn,do_)),.0,1.0);float ed=1.0-((.64*ec)*ec);float ee=(eb*.36)/(ed*ed);return dr*((dp*mix(ee,clamp(ea,.0,1.0),ds))+(dq*ds));}
Taa t_ef(float eg,float eh,vec2 ei,float ej){float eo=1.0-eg;float ep=1.0-(ei.y*eo);float eq=((1.0-(ei.x*eo))*ep)*eh;float er=clamp(ej*2.4,.0,1.0);float es=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,eg)),er);return Taa(eg,ep,eq,es);}
vec3 t_et(vec3 eu,float ev,vec3 ew){return min(vec3(.88),(.45*eu)+(ew*ev));}
Taf t_fa(vec3 fb,vec3 fc,vec3 fd,float fe,float ff){vec3 fl=(fc*(1.0-ff))*(vec3(.07)+fd);vec3 fm=fb*((.5*fe)+(.5*ff));return Taf((fc*ff)+fl,fm+fl,ff);}
vec3 t_fn(Taa fo,Taf fp,vec3 fq,vec3 fr,float fs,float ft,float fu){vec3 gc=((fp.ah*(1.0-fo.ad))*(.5-(.5*fs)))*(.76+(.24*fo.ab));vec3 gd=fr*(((ft*(.28+(1.1*fu)))*(1.0-(.5*fs)))*fo.ad);return(((fq*fo.ad)+gd)*fo.ae)+gc;}
vec3 t_ge(Taa gf,vec3 gg,vec3 gh,vec3 gi){float gn=(1.0-gf.ab)*(1.0-gf.ab);vec3 _e13=t_co(gf.ab,gf.ad,gh,gi);return gg*(_e13+(((1.0-gf.ad)*gn)*(vec3(.066)+(.68*gh))));}
vec3 t_go(vec3 gp,vec3 gq,float gr,vec3 gs,vec3 gt,float gu,vec3 gv,float gw){vec3 hf=gq*gu;vec3 hg=gt*(hf+(.5*gs));float hh=gw+(((1.0-gw)*smoothstep(.0,.04,gw))/21.0);return mix(gv*(gp+hg),gp+(.5*((gq*gr)+hf)),hh);}
float t_hi(Taa hj){return mix(.28*hj.ac,1.0,hj.ad);}
float t_hl(float hm,float hn){float _e4=t_db(hm,hn,1.72,.1);return 1.0-_e4;}
vec3 t_hq(float hr,float hs,vec3 ht,vec3 hu,vec3 hv,float hw){float id=.5+(.5*hr);float ie=1.0-(hs*mix(.45,1.0,id));vec3 if_=mix(hu,hv,.35+(.48*id));float ig=1.0-(.5*hs);vec3 ih=((if_*vec3(.24,.17,.12))*(1.0-hw))*ig;return(ht*(.72*ie))+ih;}
float t_ii(float ij,float ik,float il,float im){float ir=.5*max(max(im,il*min(.21,ik)),1e-6);float is=max(ij-ir,.0);float it=min(ij+ir,1.0);return max(min(it,ik)-is,.0)/max(it-is,1e-12);}
vec3 tree_pigment(float iu,bool iv,vec3 iw,vec3 ix,vec3 iy,vec3 iz,vec4 ja,float jb,float jc,vec2 jd,vec4 je){vec3 face=vec3(.0);face=iv?iw:ix;if(iu<.75){float _e23=t_ii(jb,ja.w,(jb>.0)?1.0:.0,jc);face=mix(iv?iy:iz,ja.xyz,_e23);}
vec3 _e25=face;vec3 _e33=t_bq(_e25,jd,je.xy,je.zw,.5,vec2(.0),.0,.0);return min(_e33,vec3(1.0));}
vec3 tree_tissue(float jr,vec4 js,vec4 jt,float ju){if(jr<.25){return vec3(.0);}
bool jz=jr<.75;vec3 _e16=t_av(jz?jt:js,ju/(1.0+ju),1.0,jz,.0);return _e16;}
vec3 tree_through(float ka,vec3 kb,vec3 kc,vec3 kd,vec3 ke,vec3 kf,float kg,float kh){if(ka<.25){return vec3(.0);}
float kq=dot(kd,kf);float _e13=t_aq(kq,kg);vec3 _e21=t_dl(kd,ke,kf,vec3(1.0),vec3(.0),kc,kh);return(kb*(_e13-clamp(kq,.0,1.0)))+_e21;}
Taa tree_shade(float kr,vec4 ks){float kv=1.0-kr;float _e7=t_db(kv,ks.z,1.65,.12);Taa _e10=t_ef(kv,_e7,ks.xy,ks.z);return _e10;}
vec3 tree_ambient(float kw,float kx,float ky,vec3 kz,vec3 la,vec3 lb,vec4 lc,float ld,float le,vec3 lf,vec3 lg,vec3 lh,vec3 li,float lj){if(kw<.25){float _e19=t_hl(1.0-kx,lc.x);vec3 _e21=t_hq(ky,_e19,lf,lh,li*lb,lj);return kz*_e21;}
Taa _e23=tree_shade(kx,lc);vec3 lz=lg*_e23.ae;vec3 _e31=t_et(lb,lc.w,(kw<.75)?lb:LEAF_TISSUE);Taf _e34=t_fa(lh,lz,_e31,_e23.ac,_e23.ad);vec3 _e37=t_fn(_e23,_e34,lf,lz,ky,lc.w,.0);vec3 _e38=t_ge(_e23,lz,_e31,la);vec3 mc=_e37+_e38;vec3 md=mix(_e34.ag,_e34.ah,.5+(.5*ky));vec3 _e53=t_go(lh,lz,1.0,li,_e31,_e23.ad,kz,le);return((kz*mc)+((la*md)*ld))+_e53;}
float tree_reflected(float me,float mf,vec4 mg,float mh){if(me<.25){float _e9=t_hl(1.0-mf,mg.x);return 1.0-_e9;}
Taa _e12=tree_shade(mf,mg);float _e13=t_hi(_e12);return(_e13*mh)/.04;}`;
export const LIGHT_WGSL = `struct Taa{ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{ag:vec3f,
ah:vec3f,
ai:f32,
}
const LEAF_BLADE:f32=1040f;const LEAF_BLADE_UNDER:f32=-1048f;const LEAF_ROUND:f32=.8f;const LEAF_TISSUE:vec3f=vec3f(.86f,1f,.46f);fn t_aj(ak:vec3f,al:f32)->vec3f{let ao=vec3(.5773503f);let ap=al*6.2831855f;return((ak*cos(ap))+(cross(ao,ak)*sin(ap)))+((ao*dot(ao,ak))*(1f-cos(ap)));}
fn t_aq(ar:f32,as_:f32)->f32{if(as_<=0f){return max(ar,0f);}
return max(ar+as_,0f)/(1f+as_);}
fn t_av(aw:vec4f,ax:f32,ay:f32,az:bool,ba:f32)->vec3f{let bg=ax/max(1f-ax,.001f);let bh=select(smoothstep(0f,.02f,ay),1f,az);let bi=max(aw.x,max(aw.y,aw.z));let bj=.12f*(1f-bi);let bk=aw.xyz*inverseSqrt((bi*bi)+(bj*bj));let bl=saturate((aw.x-max(aw.y,aw.z))/max(.06f,aw.x));let bm=bk*vec3f(1f,1f-(.8f*bl),1f);return bm*(((aw.w*exp(-(bg)))*bh)*(1f-(.75f*saturate(ba))));}
fn t_bn(bo:f32)->f32{return abs((2f*fract(bo))-1f);}
fn t_bq(br:vec3f,bs:vec2f,bt:vec2f,bu:vec2f,bv:f32,bw:vec2f,bx:f32,by:f32)->vec3f{var col:vec3f;let ch=bx*(1f-saturate(by));let ci=(clamp(bv,0f,1f)-.5f)*2f;let cj=mix(bt.x,bt.y,bs.x)+(ch*((.018f*((bs.x*2f)-1f))+(.013f*bw.x)));let ck=max(.42f,(1f+mix(bu.x,bu.y,bs.y))+(ch*(((.46f*((bs.y*2f)-1f))+(.24f*bw.y))+(.16f*ci))));let cl=vec3(1f)+(ch*((vec3f(.28f,.09f,-.18f)*bw.x)+(vec3f(.08f,.09f,-.05f)*ci)));let _e76=t_aj(br,cj);col=(_e76*ck)*cl;let _e80=col;let cm=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_bn((bs.x*3.7f)+(bs.y*2.3f));let cn=(ch*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(cm))*cn);let _e107=col;return max(_e107,vec3(0f));}
fn t_co(cp:f32,cq:f32,cr:vec3f,cs:vec3f)->vec3f{let cx=clamp(cp,0f,1f);let cy=clamp(1f-cq,0f,1f);let cz=.05f+((.62f*cx)*sqrt(cx));let da=mix(cr,max(cs,cr),.68f);return(cy*cz)*(vec3(.01f)+(.36f*da));}
fn t_db(dc:f32,dd:f32,de:f32,df:f32)->f32{let dk=clamp(1f-dc,0f,1f);return max(1f-((clamp(dd,0f,1f)*de)*dk),df);}
fn t_dl(dm:vec3f,dn:vec3f,do_:vec3f,dp:vec3f,dq:vec3f,dr:vec3f,ds:f32)->vec3f{let ea=dot(-(dm),do_);let eb=saturate((ea+.5f)/2.25f);let ec=saturate(-(dot(dn,do_)));let ed=1f-((.64f*ec)*ec);let ee=(eb*.36f)/(ed*ed);return dr*((dp*mix(ee,saturate(ea),ds))+(dq*ds));}
fn t_ef(eg:f32,eh:f32,ei:vec2f,ej:f32)->Taa{let eo=1f-eg;let ep=1f-(ei.y*eo);let eq=((1f-(ei.x*eo))*ep)*eh;let er=clamp(ej*2.4f,0f,1f);let es=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,eg)),er);return Taa(eg,ep,eq,es);}
fn t_et(eu:vec3f,ev:f32,ew:vec3f)->vec3f{return min(vec3(.88f),(.45f*eu)+(ew*ev));}
fn t_fa(fb:vec3f,fc:vec3f,fd:vec3f,fe:f32,ff:f32)->Taf{let fl=(fc*(1f-ff))*(vec3(.07f)+fd);let fm=fb*((.5f*fe)+(.5f*ff));return Taf((fc*ff)+fl,fm+fl,ff);}
fn t_fn(fo:Taa,fp:Taf,fq:vec3f,fr:vec3f,fs:f32,ft:f32,fu:f32)->vec3f{let gc=((fp.ah*(1f-fo.ad))*(.5f-(.5f*fs)))*(.76f+(.24f*fo.ab));let gd=fr*(((ft*(.28f+(1.1f*fu)))*(1f-(.5f*fs)))*fo.ad);return(((fq*fo.ad)+gd)*fo.ae)+gc;}
fn t_ge(gf:Taa,gg:vec3f,gh:vec3f,gi:vec3f)->vec3f{let gn=(1f-gf.ab)*(1f-gf.ab);let _e13=t_co(gf.ab,gf.ad,gh,gi);return gg*(_e13+(((1f-gf.ad)*gn)*(vec3(.066f)+(.68f*gh))));}
fn t_go(gp:vec3f,gq:vec3f,gr:f32,gs:vec3f,gt:vec3f,gu:f32,gv:vec3f,gw:f32)->vec3f{let hf=gq*gu;let hg=gt*(hf+(.5f*gs));let hh=gw+(((1f-gw)*smoothstep(0f,.04f,gw))/21f);return mix(gv*(gp+hg),gp+(.5f*((gq*gr)+hf)),hh);}
fn t_hi(hj:Taa)->f32{return mix(.28f*hj.ac,1f,hj.ad);}
fn t_hl(hm:f32,hn:f32)->f32{let _e4=t_db(hm,hn,1.72f,.1f);return 1f-_e4;}
fn t_hq(hr:f32,hs:f32,ht:vec3f,hu:vec3f,hv:vec3f,hw:f32)->vec3f{let id=.5f+(.5f*hr);let ie=1f-(hs*mix(.45f,1f,id));let if_=mix(hu,hv,.35f+(.48f*id));let ig=1f-(.5f*hs);let ih=((if_*vec3f(.24f,.17f,.12f))*(1f-hw))*ig;return(ht*(.72f*ie))+ih;}
fn t_ii(ij:f32,ik:f32,il:f32,im:f32)->f32{let ir=.5f*max(max(im,il*min(.21f,ik)),.000001f);let is=max(ij-ir,0f);let it=min(ij+ir,1f);return max(min(it,ik)-is,0f)/max(it-is,.000000000001f);}
fn tree_pigment(iu:f32,iv:bool,iw:vec3f,ix:vec3f,iy:vec3f,iz:vec3f,ja:vec4f,jb:f32,jc:f32,jd:vec2f,je:vec4f)->vec3f{var face:vec3f;face=select(ix,iw,iv);if(iu<.75f){let _e23=t_ii(jb,ja.w,select(0f,1f,jb>0f),jc);face=mix(select(iz,iy,iv),ja.xyz,_e23);}
let _e25=face;let _e33=t_bq(_e25,jd,je.xy,je.zw,.5f,vec2(0f),0f,0f);return min(_e33,vec3(1f));}
fn tree_tissue(jr:f32,js:vec4f,jt:vec4f,ju:f32)->vec3f{if(jr<.25f){return vec3(0f);}
let jz=jr<.75f;let _e16=t_av(select(js,jt,jz),ju/(1f+ju),1f,jz,0f);return _e16;}
fn tree_through(ka:f32,kb:vec3f,kc:vec3f,kd:vec3f,ke:vec3f,kf:vec3f,kg:f32,kh:f32)->vec3f{if(ka<.25f){return vec3(0f);}
let kq=dot(kd,kf);let _e13=t_aq(kq,kg);let _e21=t_dl(kd,ke,kf,vec3(1f),vec3(0f),kc,kh);return(kb*(_e13-saturate(kq)))+_e21;}
fn tree_shade(kr:f32,ks:vec4f)->Taa{let kv=1f-kr;let _e7=t_db(kv,ks.z,1.65f,.12f);let _e10=t_ef(kv,_e7,ks.xy,ks.z);return _e10;}
fn tree_ambient(kw:f32,kx:f32,ky:f32,kz:vec3f,la:vec3f,lb:vec3f,lc:vec4f,ld:f32,le:f32,lf:vec3f,lg:vec3f,lh:vec3f,li:vec3f,lj:f32)->vec3f{if(kw<.25f){let _e19=t_hl(1f-kx,lc.x);let _e21=t_hq(ky,_e19,lf,lh,li*lb,lj);return kz*_e21;}
let _e23=tree_shade(kx,lc);let lz=lg*_e23.ae;let _e31=t_et(lb,lc.w,select(LEAF_TISSUE,lb,kw<.75f));let _e34=t_fa(lh,lz,_e31,_e23.ac,_e23.ad);let _e37=t_fn(_e23,_e34,lf,lz,ky,lc.w,0f);let _e38=t_ge(_e23,lz,_e31,la);let mc=_e37+_e38;let md=mix(_e34.ag,_e34.ah,.5f+(.5f*ky));let _e53=t_go(lh,lz,1f,li,_e31,_e23.ad,kz,le);return((kz*mc)+((la*md)*ld))+_e53;}
fn tree_reflected(me:f32,mf:f32,mg:vec4f,mh:f32)->f32{if(me<.25f){let _e9=t_hl(1f-mf,mg.x);return 1f-_e9;}
let _e12=tree_shade(mf,mg);let _e13=t_hi(_e12);return(_e13*mh)/.04f;}`;
