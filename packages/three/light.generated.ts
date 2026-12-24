/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float LEAF_BLADE=1040.0;const float LEAF_BLADE_UNDER=-1048.0;const float LEAF_ROUND=.8;vec3 t_aj(vec3 ak,float al){vec3 ao=vec3(.5773503);float ap=al*6.2831855;return((ak*cos(ap))+(cross(ao,ak)*sin(ap)))+((ao*dot(ao,ak))*(1.0-cos(ap)));}
float t_aq(float ar,float as){if(as<=.0){return max(ar,.0);}
return max(ar+as,.0)/(1.0+as);}
vec3 t_av(vec4 aw,float ax,float ay,bool az,float ba){float bg=ax/max(1.0-ax,.001);float bh=az?1.0:smoothstep(.0,.02,ay);float bi=max(aw.x,max(aw.y,aw.z));float bj=.12*(1.0-bi);vec3 bk=aw.xyz*inversesqrt((bi*bi)+(bj*bj));float bl=clamp((aw.x-max(aw.y,aw.z))/max(.06,aw.x),.0,1.0);vec3 bm=bk*vec3(1.0,1.0-(.8*bl),1.0);return bm*(((aw.w*exp(-(bg)))*bh)*(1.0-(.75*clamp(ba,.0,1.0))));}
float t_bn(float bo){return abs((2.0*fract(bo))-1.0);}
vec3 t_bq(vec3 br,vec2 bs,vec2 bt,vec2 bu,float bv,vec2 bw,float bx,float by){vec3 col=vec3(.0);float ch=bx*(1.0-clamp(by,.0,1.0));float ci=(clamp(bv,.0,1.0)-.5)*2.0;float cj=mix(bt.x,bt.y,bs.x)+(ch*((.018*((bs.x*2.0)-1.0))+(.013*bw.x)));float ck=max(.42,(1.0+mix(bu.x,bu.y,bs.y))+(ch*(((.46*((bs.y*2.0)-1.0))+(.24*bw.y))+(.16*ci))));vec3 cl=vec3(1.0)+(ch*((vec3(.28,.09,-.18)*bw.x)+(vec3(.08,.09,-.05)*ci)));vec3 _e76=t_aj(br,cj);col=(_e76*ck)*cl;vec3 _e80=col;float cm=dot(_e80,vec3(.213,.715,.072));float _e95=t_bn((bs.x*3.7)+(bs.y*2.3));float cn=(ch*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(cm))*cn);vec3 _e107=col;return max(_e107,vec3(.0));}
vec3 t_co(float cp,float cq,vec3 cr,vec3 cs){float cx=clamp(cp,.0,1.0);float cy=clamp(1.0-cq,.0,1.0);float cz=.05+((.62*cx)*sqrt(cx));vec3 da=mix(cr,max(cs,cr),.68);return(cy*cz)*(vec3(.01)+(.36*da));}
float t_db(float dc,float dd,float de,float df){float dk=clamp(1.0-dc,.0,1.0);return max(1.0-((clamp(dd,.0,1.0)*de)*dk),df);}
vec3 t_dl(vec3 dm,vec3 dn,vec3 do_,vec3 dp,vec3 dq,vec3 dr,float ds){float ea=dot(-(dm),do_);float eb=clamp((ea+.5)/2.25,.0,1.0);float ec=clamp(-(dot(dn,do_)),.0,1.0);float ed=1.0-((.64*ec)*ec);float ee=(eb*.36)/(ed*ed);return dr*((dp*mix(ee,clamp(ea,.0,1.0),ds))+(dq*ds));}
Taa t_ef(float eg,float eh,vec2 ei,float ej){float eo=1.0-eg;float ep=1.0-(ei.y*eo);float eq=((1.0-(ei.x*eo))*ep)*eh;float er=clamp(ej*2.4,.0,1.0);float es=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,eg)),er);return Taa(eg,ep,eq,es);}
vec3 t_et(vec3 eu,float ev){return min(vec3(.88),(.45*eu)+(vec3(.86,1.0,.46)*ev));}
Taf t_ey(vec3 ez,vec3 fa,vec3 fb,float fc,float fd){vec3 fj=(fa*(1.0-fd))*(vec3(.07)+fb);vec3 fk=ez*((.5*fc)+(.5*fd));return Taf((fa*fd)+fj,fk+fj,fd);}
vec3 t_fl(Taa fm,Taf fn,vec3 fo,vec3 fp,float fq,float fr,float fs){vec3 ga=((fn.ah*(1.0-fm.ad))*(.5-(.5*fq)))*(.76+(.24*fm.ab));vec3 gb=fp*(((fr*(.28+(1.1*fs)))*(1.0-(.5*fq)))*fm.ad);return(((fo*fm.ad)+gb)*fm.ae)+ga;}
vec3 t_gc(Taa gd,vec3 ge,vec3 gf,vec3 gg){float gl=(1.0-gd.ab)*(1.0-gd.ab);vec3 _e13=t_co(gd.ab,gd.ad,gf,gg);return ge*(_e13+(((1.0-gd.ad)*gl)*(vec3(.066)+(.68*gf))));}
vec3 t_gm(vec3 gn,vec3 go,vec3 gp,vec3 gq,float gr,vec3 gs,float gt){vec3 hb=go*gr;vec3 hc=gq*(hb+(.5*gp));float hd=gt+(((1.0-gt)*smoothstep(.0,.04,gt))/21.0);return mix(gs*(gn+hc),gn+(.5*(go+hb)),hd);}
float t_he(Taa hf){return mix(.28*hf.ac,1.0,hf.ad);}
float t_hh(float hi,float hj){float _e4=t_db(hi,hj,1.72,.1);return 1.0-_e4;}
vec3 t_hm(float hn,float ho,vec3 hp,vec3 hq,vec3 hr,float hs){float hz=.5+(.5*hn);float ia=1.0-(ho*mix(.45,1.0,hz));vec3 ib=mix(hq,hr,.35+(.48*hz));float ic=1.0-(.5*ho);vec3 id=((ib*vec3(.24,.17,.12))*(1.0-hs))*ic;return(hp*(.72*ia))+id;}
float t_ie(float if_,float ig,float ih,float ii){float in_=.5*max(max(ii,ih*min(.21,ig)),1e-6);float io=max(if_-in_,.0);float ip=min(if_+in_,1.0);return max(min(ip,ig)-io,.0)/max(ip-io,1e-12);}
vec3 tree_pigment(float iq,bool ir,vec3 is,vec3 it,vec3 iu,vec3 iv,vec4 iw,float ix,float iy,vec2 iz,vec4 ja){vec3 face=vec3(.0);face=ir?is:it;if(iq<.75){float _e23=t_ie(ix,iw.w,(ix>.0)?1.0:.0,iy);face=mix(ir?iu:iv,iw.xyz,_e23);}
vec3 _e25=face;vec3 _e33=t_bq(_e25,iz,ja.xy,ja.zw,.5,vec2(.0),.0,.0);return min(_e33,vec3(1.0));}
vec3 tree_tissue(float jn,vec4 jo,vec4 jp,float jq){if(jn<.25){return vec3(.0);}
bool jv=jn<.75;vec3 _e16=t_av(jv?jp:jo,jq/(1.0+jq),1.0,jv,.0);return _e16;}
vec3 tree_through(float jw,vec3 jx,vec3 jy,vec3 jz,vec3 ka,vec3 kb,float kc,float kd){if(jw<.25){return vec3(.0);}
float km=dot(jz,kb);float _e13=t_aq(km,kc);vec3 _e21=t_dl(jz,ka,kb,vec3(1.0),vec3(.0),jy,kd);return(jx*(_e13-clamp(km,.0,1.0)))+_e21;}
Taa tree_shade(float kn,vec4 ko){float kr=1.0-kn;float _e7=t_db(kr,ko.z,1.65,.12);Taa _e10=t_ef(kr,_e7,ko.xy,ko.z);return _e10;}
vec3 tree_ambient(float ks,float kt,float ku,vec3 kv,vec3 kw,vec3 kx,vec4 ky,float kz,float la,vec3 lb,vec3 lc,vec3 ld,vec3 le,float lf){if(ks<.25){float _e19=t_hh(1.0-kt,ky.x);vec3 _e21=t_hm(ku,_e19,lb,ld,le*kx,lf);return kv*_e21;}
Taa _e23=tree_shade(kt,ky);vec3 lv=lc*_e23.ae;vec3 _e27=t_et(kx,ky.w);Taf _e30=t_ey(ld,lv,_e27,_e23.ac,_e23.ad);vec3 _e33=t_fl(_e23,_e30,lb,lv,ku,ky.w,.0);vec3 _e34=t_gc(_e23,lv,_e27,kw);vec3 ly=_e33+_e34;vec3 lz=mix(_e30.ag,_e30.ah,.5+(.5*ku));vec3 _e48=t_gm(ld,lv,le,_e27,_e23.ad,kv,la);return((kv*ly)+((kw*lz)*kz))+_e48;}
float tree_reflected(float ma,float mb,vec4 mc,float md){if(ma<.25){float _e9=t_hh(1.0-mb,mc.x);return 1.0-_e9;}
Taa _e12=tree_shade(mb,mc);float _e13=t_he(_e12);return(_e13*md)/.04;}`;
export const LIGHT_WGSL = `struct Taa{ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{ag:vec3f,
ah:vec3f,
ai:f32,
}
const LEAF_BLADE:f32=1040f;const LEAF_BLADE_UNDER:f32=-1048f;const LEAF_ROUND:f32=.8f;fn t_aj(ak:vec3f,al:f32)->vec3f{let ao=vec3(.5773503f);let ap=al*6.2831855f;return((ak*cos(ap))+(cross(ao,ak)*sin(ap)))+((ao*dot(ao,ak))*(1f-cos(ap)));}
fn t_aq(ar:f32,as_:f32)->f32{if(as_<=0f){return max(ar,0f);}
return max(ar+as_,0f)/(1f+as_);}
fn t_av(aw:vec4f,ax:f32,ay:f32,az:bool,ba:f32)->vec3f{let bg=ax/max(1f-ax,.001f);let bh=select(smoothstep(0f,.02f,ay),1f,az);let bi=max(aw.x,max(aw.y,aw.z));let bj=.12f*(1f-bi);let bk=aw.xyz*inverseSqrt((bi*bi)+(bj*bj));let bl=saturate((aw.x-max(aw.y,aw.z))/max(.06f,aw.x));let bm=bk*vec3f(1f,1f-(.8f*bl),1f);return bm*(((aw.w*exp(-(bg)))*bh)*(1f-(.75f*saturate(ba))));}
fn t_bn(bo:f32)->f32{return abs((2f*fract(bo))-1f);}
fn t_bq(br:vec3f,bs:vec2f,bt:vec2f,bu:vec2f,bv:f32,bw:vec2f,bx:f32,by:f32)->vec3f{var col:vec3f;let ch=bx*(1f-saturate(by));let ci=(clamp(bv,0f,1f)-.5f)*2f;let cj=mix(bt.x,bt.y,bs.x)+(ch*((.018f*((bs.x*2f)-1f))+(.013f*bw.x)));let ck=max(.42f,(1f+mix(bu.x,bu.y,bs.y))+(ch*(((.46f*((bs.y*2f)-1f))+(.24f*bw.y))+(.16f*ci))));let cl=vec3(1f)+(ch*((vec3f(.28f,.09f,-.18f)*bw.x)+(vec3f(.08f,.09f,-.05f)*ci)));let _e76=t_aj(br,cj);col=(_e76*ck)*cl;let _e80=col;let cm=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_bn((bs.x*3.7f)+(bs.y*2.3f));let cn=(ch*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(cm))*cn);let _e107=col;return max(_e107,vec3(0f));}
fn t_co(cp:f32,cq:f32,cr:vec3f,cs:vec3f)->vec3f{let cx=clamp(cp,0f,1f);let cy=clamp(1f-cq,0f,1f);let cz=.05f+((.62f*cx)*sqrt(cx));let da=mix(cr,max(cs,cr),.68f);return(cy*cz)*(vec3(.01f)+(.36f*da));}
fn t_db(dc:f32,dd:f32,de:f32,df:f32)->f32{let dk=clamp(1f-dc,0f,1f);return max(1f-((clamp(dd,0f,1f)*de)*dk),df);}
fn t_dl(dm:vec3f,dn:vec3f,do_:vec3f,dp:vec3f,dq:vec3f,dr:vec3f,ds:f32)->vec3f{let ea=dot(-(dm),do_);let eb=saturate((ea+.5f)/2.25f);let ec=saturate(-(dot(dn,do_)));let ed=1f-((.64f*ec)*ec);let ee=(eb*.36f)/(ed*ed);return dr*((dp*mix(ee,saturate(ea),ds))+(dq*ds));}
fn t_ef(eg:f32,eh:f32,ei:vec2f,ej:f32)->Taa{let eo=1f-eg;let ep=1f-(ei.y*eo);let eq=((1f-(ei.x*eo))*ep)*eh;let er=clamp(ej*2.4f,0f,1f);let es=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,eg)),er);return Taa(eg,ep,eq,es);}
fn t_et(eu:vec3f,ev:f32)->vec3f{return min(vec3(.88f),(.45f*eu)+(vec3f(.86f,1f,.46f)*ev));}
fn t_ey(ez:vec3f,fa:vec3f,fb:vec3f,fc:f32,fd:f32)->Taf{let fj=(fa*(1f-fd))*(vec3(.07f)+fb);let fk=ez*((.5f*fc)+(.5f*fd));return Taf((fa*fd)+fj,fk+fj,fd);}
fn t_fl(fm:Taa,fn_:Taf,fo:vec3f,fp:vec3f,fq:f32,fr:f32,fs:f32)->vec3f{let ga=((fn_.ah*(1f-fm.ad))*(.5f-(.5f*fq)))*(.76f+(.24f*fm.ab));let gb=fp*(((fr*(.28f+(1.1f*fs)))*(1f-(.5f*fq)))*fm.ad);return(((fo*fm.ad)+gb)*fm.ae)+ga;}
fn t_gc(gd:Taa,ge:vec3f,gf:vec3f,gg:vec3f)->vec3f{let gl=(1f-gd.ab)*(1f-gd.ab);let _e13=t_co(gd.ab,gd.ad,gf,gg);return ge*(_e13+(((1f-gd.ad)*gl)*(vec3(.066f)+(.68f*gf))));}
fn t_gm(gn:vec3f,go:vec3f,gp:vec3f,gq:vec3f,gr:f32,gs:vec3f,gt:f32)->vec3f{let hb=go*gr;let hc=gq*(hb+(.5f*gp));let hd=gt+(((1f-gt)*smoothstep(0f,.04f,gt))/21f);return mix(gs*(gn+hc),gn+(.5f*(go+hb)),hd);}
fn t_he(hf:Taa)->f32{return mix(.28f*hf.ac,1f,hf.ad);}
fn t_hh(hi:f32,hj:f32)->f32{let _e4=t_db(hi,hj,1.72f,.1f);return 1f-_e4;}
fn t_hm(hn:f32,ho:f32,hp:vec3f,hq:vec3f,hr:vec3f,hs:f32)->vec3f{let hz=.5f+(.5f*hn);let ia=1f-(ho*mix(.45f,1f,hz));let ib=mix(hq,hr,.35f+(.48f*hz));let ic=1f-(.5f*ho);let id=((ib*vec3f(.24f,.17f,.12f))*(1f-hs))*ic;return(hp*(.72f*ia))+id;}
fn t_ie(if_:f32,ig:f32,ih:f32,ii:f32)->f32{let in=.5f*max(max(ii,ih*min(.21f,ig)),.000001f);let io=max(if_-in,0f);let ip=min(if_+in,1f);return max(min(ip,ig)-io,0f)/max(ip-io,.000000000001f);}
fn tree_pigment(iq:f32,ir:bool,is:vec3f,it:vec3f,iu:vec3f,iv:vec3f,iw:vec4f,ix:f32,iy:f32,iz:vec2f,ja:vec4f)->vec3f{var face:vec3f;face=select(it,is,ir);if(iq<.75f){let _e23=t_ie(ix,iw.w,select(0f,1f,ix>0f),iy);face=mix(select(iv,iu,ir),iw.xyz,_e23);}
let _e25=face;let _e33=t_bq(_e25,iz,ja.xy,ja.zw,.5f,vec2(0f),0f,0f);return min(_e33,vec3(1f));}
fn tree_tissue(jn:f32,jo:vec4f,jp:vec4f,jq:f32)->vec3f{if(jn<.25f){return vec3(0f);}
let jv=jn<.75f;let _e16=t_av(select(jo,jp,jv),jq/(1f+jq),1f,jv,0f);return _e16;}
fn tree_through(jw:f32,jx:vec3f,jy:vec3f,jz:vec3f,ka:vec3f,kb:vec3f,kc:f32,kd:f32)->vec3f{if(jw<.25f){return vec3(0f);}
let km=dot(jz,kb);let _e13=t_aq(km,kc);let _e21=t_dl(jz,ka,kb,vec3(1f),vec3(0f),jy,kd);return(jx*(_e13-saturate(km)))+_e21;}
fn tree_shade(kn:f32,ko:vec4f)->Taa{let kr=1f-kn;let _e7=t_db(kr,ko.z,1.65f,.12f);let _e10=t_ef(kr,_e7,ko.xy,ko.z);return _e10;}
fn tree_ambient(ks:f32,kt:f32,ku:f32,kv:vec3f,kw:vec3f,kx:vec3f,ky:vec4f,kz:f32,la:f32,lb:vec3f,lc:vec3f,ld:vec3f,le:vec3f,lf:f32)->vec3f{if(ks<.25f){let _e19=t_hh(1f-kt,ky.x);let _e21=t_hm(ku,_e19,lb,ld,le*kx,lf);return kv*_e21;}
let _e23=tree_shade(kt,ky);let lv=lc*_e23.ae;let _e27=t_et(kx,ky.w);let _e30=t_ey(ld,lv,_e27,_e23.ac,_e23.ad);let _e33=t_fl(_e23,_e30,lb,lv,ku,ky.w,0f);let _e34=t_gc(_e23,lv,_e27,kw);let ly=_e33+_e34;let lz=mix(_e30.ag,_e30.ah,.5f+(.5f*ku));let _e48=t_gm(ld,lv,le,_e27,_e23.ad,kv,la);return((kv*ly)+((kw*lz)*kz))+_e48;}
fn tree_reflected(ma:f32,mb:f32,mc:vec4f,md:f32)->f32{if(ma<.25f){let _e9=t_hh(1f-mb,mc.x);return 1f-_e9;}
let _e12=tree_shade(mb,mc);let _e13=t_he(_e12);return(_e13*md)/.04f;}`;
