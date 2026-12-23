/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):
 * change that, never this. */
export const LIGHT_GLSL = `struct Taa{float ab;float ac;float ad;float ae;};struct Taf{vec3 ag;vec3 ah;float ai;};const float t_aj=1040.0;const float t_ak=-1048.0;const float t_al=.8;vec3 t_am(vec3 an,float ao){vec3 ar=vec3(.5773503);float as=ao*6.2831855;return((an*cos(as))+(cross(ar,an)*sin(as)))+((ar*dot(ar,an))*(1.0-cos(as)));}
float t_at(float au,float av){if(av<=.0){return max(au,.0);}
return max(au+av,.0)/(1.0+av);}
vec2 t_ay(vec4 az){return(az.xy-vec2(.5019608))/vec2(.49);}
float t_bb(float bc,float bd){return smoothstep(.06,.6,bc*(1.0+bd));}
float t_bg(float bh,float bi,float bj){float bn=.5+((.5*bj)/(bj+.025));float bo=max(bi,.002);return(1.0-smoothstep(bn-bo,bn+bo,bh))*min(1.0,1024.0*bj);}
vec3 t_bp(bool bq,vec3 br,float bs,float bt,float bu){vec3 ca=vec3(1.0,.78,.32);vec3 cb=br*(vec3(1.0)+(vec3(.75,.12,-.36)*(bt+(.45*bu))));return mix(cb,ca*(.08+max(br.y,br.x)),(bq?.52:.65)*bs);}
float t_cc(float cd,float ce,float cf,float cg,float ch){float cn=clamp(((1.0-(.83*sqrt(cd)))+(.12*ce))+(.16*cf),.24,1.0);float co=min(1.0,(cn*cn)+cg);return sqrt(mix(co,1.0,ch));}
vec3 t_cp(vec4 cq,float cr,float cs,bool ct,float cu){float da=cr/max(1.0-cr,.001);float db=ct?1.0:smoothstep(.0,.02,cs);float dc=max(cq.x,max(cq.y,cq.z));float dd=.12*(1.0-dc);vec3 de=cq.xyz*inversesqrt((dc*dc)+(dd*dd));float df=clamp((cq.x-max(cq.y,cq.z))/max(.06,cq.x),.0,1.0);vec3 dg=de*vec3(1.0,1.0-(.8*df),1.0);return dg*(((cq.w*exp(-(da)))*db)*(1.0-(.75*clamp(cu,.0,1.0))));}
vec3 t_dh(vec3 di,float dj,float dk,float dl,float dm){if(dj==.0){return di;}
float ds=1.0-clamp(dk,.0,1.0);vec3 dt=vec3(.68,.7,.63)+vec3((.21*ds)*ds);return mix(di,dt,dj*(.8+((.09*dl)*(1.0-dm))));}
vec3 t_du(bool dv,float dw,float dx,float dy,float dz,float ea){bool local=false;if(dz>.0){local=!(dv);}else{local=false;}
bool _e12=local;if(_e12){vec3 eh=vec3(.12*dw,.94+(.05*ea),.0);return mix(vec3(.48*dw,mix(dx,1.0,.54),.35*dy),eh,dz);}
return dv?vec3(dw,dx,dy):vec3(.48*dw,mix(dx,1.0,.54),.35*dy);}
float t_ei(float ej){return abs((2.0*fract(ej))-1.0);}
vec3 t_el(vec3 em,vec2 en,vec2 eo,vec2 ep,float eq,vec2 er,float es,float et){vec3 col=vec3(.0);float fc=es*(1.0-clamp(et,.0,1.0));float fd=(clamp(eq,.0,1.0)-.5)*2.0;float fe=mix(eo.x,eo.y,en.x)+(fc*((.018*((en.x*2.0)-1.0))+(.013*er.x)));float ff=max(.42,(1.0+mix(ep.x,ep.y,en.y))+(fc*(((.46*((en.y*2.0)-1.0))+(.24*er.y))+(.16*fd))));vec3 fg=vec3(1.0)+(fc*((vec3(.28,.09,-.18)*er.x)+(vec3(.08,.09,-.05)*fd)));vec3 _e76=t_am(em,fe);col=(_e76*ff)*fg;vec3 _e80=col;float fh=dot(_e80,vec3(.213,.715,.072));float _e95=t_ei((en.x*3.7)+(en.y*2.3));float fi=(fc*.14)*((_e95*2.0)-1.0);vec3 _e101=col;vec3 _e102=col;col=_e101+((_e102-vec3(fh))*fi);vec3 _e107=col;return max(_e107,vec3(.0));}
vec3 t_fj(vec3 fk,vec3 fl,vec3 fm,vec2 fn,vec2 fo,vec2 fp,vec2 fq,float fr,float fs){float gc=(fn.x*fo.y)-(fo.x*fn.y);if(abs(gc)<=1e-12){return fk;}
float gd=sign(gc)*fr;vec2 ge=(fs>=1.0)?vec2(.0):((fp-vec2(.5019608))*((1.0-fs)/.49));vec2 gf=(ge-fq)*gd;vec3 gg=(fl*fo.y)-(fm*fn.y);vec3 gh=(fm*fn.x)-(fl*fo.x);vec3 gi=gg-(fk*dot(fk,gg));vec3 gj=gh-(fk*dot(fk,gh));vec3 gk=gi*inversesqrt(max(dot(gi,gi),1e-24));vec3 gl=gj*inversesqrt(max(dot(gj,gj),1e-24));return normalize((fk+(gf.x*gk))+(gf.y*gl));}
vec3 t_gm(float gn,float go,vec3 gp,vec3 gq){float gv=clamp(gn,.0,1.0);float gw=clamp(1.0-go,.0,1.0);float gx=.05+((.62*gv)*sqrt(gv));vec3 gy=mix(gp,max(gq,gp),.68);return(gw*gx)*(vec3(.01)+(.36*gy));}
float t_gz(float ha,float hb,float hc,float hd){float hi=clamp(1.0-ha,.0,1.0);return max(1.0-((clamp(hb,.0,1.0)*hc)*hi),hd);}
vec3 t_hj(vec3 hk,vec3 hl,vec3 hm,vec3 hn,vec3 ho,vec3 hp,float hq){float hy=dot(-(hk),hm);float hz=clamp((hy+.5)/2.25,.0,1.0);float ia=clamp(-(dot(hl,hm)),.0,1.0);float ib=1.0-((.64*ia)*ia);float ic=(hz*.36)/(ib*ib);return hp*((hn*mix(ic,clamp(hy,.0,1.0),hq))+(ho*hq));}
Taa t_id(float ie,float if_,vec2 ig,float ih){float im=1.0-ie;float in_=1.0-(ig.y*im);float io=((1.0-(ig.x*im))*in_)*if_;float ip=clamp(ih*2.4,.0,1.0);float iq=mix(1.0,mix(.48,1.0,smoothstep(.04,.86,ie)),ip);return Taa(ie,in_,io,iq);}
vec3 t_ir(vec3 is,float it){return min(vec3(.88),(.45*is)+(vec3(.86,1.0,.46)*it));}
Taf t_iw(vec3 ix,vec3 iy,vec3 iz,float ja,float jb){vec3 jh=(iy*(1.0-jb))*(vec3(.07)+iz);vec3 ji=ix*((.5*ja)+(.5*jb));return Taf((iy*jb)+jh,ji+jh,jb);}
vec3 t_jj(Taa jk,Taf jl,vec3 jm,vec3 jn,float jo,float jp,float jq){vec3 jy=((jl.ah*(1.0-jk.ad))*(.5-(.5*jo)))*(.76+(.24*jk.ab));vec3 jz=jn*(((jp*(.28+(1.1*jq)))*(1.0-(.5*jo)))*jk.ad);return(((jm*jk.ad)+jz)*jk.ae)+jy;}
vec3 t_ka(Taa kb,vec3 kc,vec3 kd,vec3 ke){float kj=(1.0-kb.ab)*(1.0-kb.ab);vec3 _e13=t_gm(kb.ab,kb.ad,kd,ke);return kc*(_e13+(((1.0-kb.ad)*kj)*(vec3(.066)+(.68*kd))));}
vec3 t_kk(vec3 kl,vec3 km,vec3 kn,vec3 ko,float kp,vec3 kq,float kr){vec3 kz=km*kp;vec3 la=ko*(kz+(.5*kn));float lb=kr+(((1.0-kr)*smoothstep(.0,.04,kr))/21.0);return mix(kq*(kl+la),kl+(.5*(km+kz)),lb);}
float t_lc(Taa ld){return mix(.28*ld.ac,1.0,ld.ad);}
float t_lf(float lg,float lh){float _e4=t_gz(lg,lh,1.72,.1);return 1.0-_e4;}
vec3 t_lk(float ll,float lm,vec3 ln,vec3 lo,vec3 lp,float lq){float lx=.5+(.5*ll);float ly=1.0-(lm*mix(.45,1.0,lx));vec3 lz=mix(lo,lp,.35+(.48*lx));float ma=1.0-(.5*lm);vec3 mb=((lz*vec3(.24,.17,.12))*(1.0-lq))*ma;return(ln*(.72*ly))+mb;}
float t_mc(float md,float me,float mf,float mg){float ml=.5*max(max(mg,mf*min(.21,me)),1e-6);float mm=max(md-ml,.0);float mn=min(md+ml,1.0);return max(min(mn,me)-mm,.0)/max(mn-mm,1e-12);}
vec3 tree_pigment(float mo,bool mp,vec3 mq,vec3 mr,vec3 ms,vec3 mt,vec4 mu,float mv,float mw,vec2 mx,vec4 my,float mz){vec3 face=vec3(.0);face=mp?mq:mr;if(mo<.75){float _e24=t_mc(mv,mu.w,(mv>.0)?1.0:.0,mw);face=mix(mp?ms:mt,mu.xyz,_e24);}
vec3 _e26=face;vec3 _e37=t_el(_e26,mx,my.xy,my.zw,.5,vec2(.0),(mo<.75)?.0:mz,.0);return min(_e37,vec3(1.0));}
mat4x4 tree_leaf(bool nn,vec2 no,vec4 np,vec4 nq,vec3 nr,vec3 ns,vec3 nt,vec3 nu,vec3 nv,vec2 nw,vec4 nx,vec4 ny,vec4 nz,vec2 oa){vec3 pigment=vec3(.0);vec3 coat=vec3(.0);bool local_1=false;vec3 op=dFdx(ns);vec3 oq=dFdy(ns);vec2 or=dFdx(no);vec2 os=dFdy(no);vec2 ot=abs(or)+abs(os);float ou=((ot.x+ot.y)==.0)?1.0:max(ot.x,ot.y);float _e32=t_bb(ou,nq.w);float ow=clamp(abs(dot(nr,nt)),.0,1.0);vec2 _e36=t_ay(nq);float oy=((.36*np.z)+(.6*_e36.x))+((ny.x*_e36.y)*1.48);float oz=(nw.x-.5)*(nx.w-nx.z);vec3 _e59=t_bp(nn,nn?nu:nv,np.z,oz,oy);pigment=_e59;float _e65=t_cc(ny.y,np.z,_e36.x,nq.w,_e32);vec3 _e70=t_du(nn,oa.x,_e65,oa.y,.0,.0);coat=_e70;if(ny.z>.0){local_1=!(nn);}else{local_1=false;}
bool _e79=local_1;if(_e79){vec3 _e80=pigment;vec3 _e83=t_dh(_e80,ny.z,ow,_e36.y,_e32);pigment=_e83;vec3 _e92=t_du(false,oa.x,_e65,oa.y,ny.z,_e36.y*(1.0-_e32));coat=_e92;}
vec3 _e93=pigment;vec3 _e101=t_el(_e93,nw,nx.xy,nx.zw,.5,vec2(.0),nz.w,.0);float pc=1.0-ny.w;float _e107=fwidth(nq.z);float _e109=t_bg(nq.z,_e107,ny.w);float pd=mix(_e109,1.0-(pc*pc),smoothstep(.5,2.0,ou));vec3 pe=clamp((_e101*(1.0+oy))+(pd*nz.xyz),vec3(.0),vec3(1.0));float pf=1.0-((1.0-_e32)*smoothstep(.06,.42,ow));vec3 _e142=t_fj(nr,op,oq,or,os,np.xy,vec2(.0),nn?1.0:-1.0,pf);float _e144=coat.y;float _e147=coat.x;float _e150=coat.z;return mat4x4(vec4(pe,_e144),vec4(_e142,_e147),vec4(_e150),vec4(.0));}
vec3 tree_tissue(float ph,vec4 pi,vec4 pj,float pk){if(ph<.25){return vec3(.0);}
bool pp=ph<.75;vec3 _e16=t_cp(pp?pj:pi,pk/(1.0+pk),1.0,pp,.0);return _e16;}
vec3 tree_through(float pq,vec3 pr,vec3 ps,vec3 pt,vec3 pu,vec3 pv,float pw,float px){if(pq<.25){return vec3(.0);}
float qg=dot(pt,pv);float _e13=t_at(qg,pw);vec3 _e21=t_hj(pt,pu,pv,vec3(1.0),vec3(.0),ps,px);return(pr*(_e13-clamp(qg,.0,1.0)))+_e21;}
Taa tree_shade(float qh,vec4 qi){float ql=1.0-qh;float _e7=t_gz(ql,qi.z,1.65,.12);Taa _e10=t_id(ql,_e7,qi.xy,qi.z);return _e10;}
vec3 tree_ambient(float qm,float qn,float qo,vec3 qp,vec3 qq,vec3 qr,vec4 qs,float qt,float qu,vec3 qv,vec3 qw,vec3 qx,vec3 qy,float qz){if(qm<.25){float _e19=t_lf(1.0-qn,qs.x);vec3 _e21=t_lk(qo,_e19,qv,qx,qy*qr,qz);return qp*_e21;}
Taa _e23=tree_shade(qn,qs);vec3 rp=qw*_e23.ae;vec3 _e27=t_ir(qr,qs.w);Taf _e30=t_iw(qx,rp,_e27,_e23.ac,_e23.ad);vec3 _e33=t_jj(_e23,_e30,qv,rp,qo,qs.w,.0);vec3 _e34=t_ka(_e23,rp,_e27,qq);vec3 rs=_e33+_e34;vec3 rt=mix(_e30.ag,_e30.ah,.5+(.5*qo));vec3 _e48=t_kk(qx,rp,qy,_e27,_e23.ad,qp,qu);return((qp*rs)+((qq*rt)*qt))+_e48;}
float tree_reflected(float ru,float rv,vec4 rw,float rx){if(ru<.25){float _e9=t_lf(1.0-rv,rw.x);return 1.0-_e9;}
Taa _e12=tree_shade(rv,rw);float _e13=t_lc(_e12);return(_e13*rx)/.04;}`;
export const LIGHT_WGSL = `struct Taa{ab:f32,
ac:f32,
ad:f32,
ae:f32,
}
struct Taf{ag:vec3f,
ah:vec3f,
ai:f32,
}
const t_aj:f32=1040f;const t_ak:f32=-1048f;const t_al:f32=.8f;fn t_am(an:vec3f,ao:f32)->vec3f{let ar=vec3(.5773503f);let as_=ao*6.2831855f;return((an*cos(as_))+(cross(ar,an)*sin(as_)))+((ar*dot(ar,an))*(1f-cos(as_)));}
fn t_at(au:f32,av:f32)->f32{if(av<=0f){return max(au,0f);}
return max(au+av,0f)/(1f+av);}
fn t_ay(az:vec4f)->vec2f{return(az.xy-vec2(.5019608f))/vec2(.49f);}
fn t_bb(bc:f32,bd:f32)->f32{return smoothstep(.06f,.6f,bc*(1f+bd));}
fn t_bg(bh:f32,bi:f32,bj:f32)->f32{let bn=.5f+((.5f*bj)/(bj+.025f));let bo=max(bi,.002f);return(1f-smoothstep(bn-bo,bn+bo,bh))*min(1f,1024f*bj);}
fn t_bp(bq:bool,br:vec3f,bs:f32,bt:f32,bu:f32)->vec3f{let ca=vec3f(1f,.78f,.32f);let cb=br*(vec3(1f)+(vec3f(.75f,.12f,-.36f)*(bt+(.45f*bu))));return mix(cb,ca*(.08f+max(br.y,br.x)),select(.65f,.52f,bq)*bs);}
fn t_cc(cd:f32,ce:f32,cf:f32,cg:f32,ch:f32)->f32{let cn=clamp(((1f-(.83f*sqrt(cd)))+(.12f*ce))+(.16f*cf),.24f,1f);let co=min(1f,(cn*cn)+cg);return sqrt(mix(co,1f,ch));}
fn t_cp(cq:vec4f,cr:f32,cs:f32,ct:bool,cu:f32)->vec3f{let da=cr/max(1f-cr,.001f);let db=select(smoothstep(0f,.02f,cs),1f,ct);let dc=max(cq.x,max(cq.y,cq.z));let dd=.12f*(1f-dc);let de=cq.xyz*inverseSqrt((dc*dc)+(dd*dd));let df=saturate((cq.x-max(cq.y,cq.z))/max(.06f,cq.x));let dg=de*vec3f(1f,1f-(.8f*df),1f);return dg*(((cq.w*exp(-(da)))*db)*(1f-(.75f*saturate(cu))));}
fn t_dh(di:vec3f,dj:f32,dk:f32,dl:f32,dm:f32)->vec3f{if(dj==0f){return di;}
let ds=1f-saturate(dk);let dt=vec3f(.68f,.7f,.63f)+vec3((.21f*ds)*ds);return mix(di,dt,dj*(.8f+((.09f*dl)*(1f-dm))));}
fn t_du(dv:bool,dw:f32,dx:f32,dy:f32,dz:f32,ea:f32)->vec3f{var local:bool;if(dz>0f){local=!(dv);}else{local=false;}
let _e12=local;if _e12{let eh=vec3f(.12f*dw,.94f+(.05f*ea),0f);return mix(vec3f(.48f*dw,mix(dx,1f,.54f),.35f*dy),eh,dz);}
return select(vec3f(.48f*dw,mix(dx,1f,.54f),.35f*dy),vec3f(dw,dx,dy),dv);}
fn t_ei(ej:f32)->f32{return abs((2f*fract(ej))-1f);}
fn t_el(em:vec3f,en:vec2f,eo:vec2f,ep:vec2f,eq:f32,er:vec2f,es:f32,et:f32)->vec3f{var col:vec3f;let fc=es*(1f-saturate(et));let fd=(clamp(eq,0f,1f)-.5f)*2f;let fe=mix(eo.x,eo.y,en.x)+(fc*((.018f*((en.x*2f)-1f))+(.013f*er.x)));let ff=max(.42f,(1f+mix(ep.x,ep.y,en.y))+(fc*(((.46f*((en.y*2f)-1f))+(.24f*er.y))+(.16f*fd))));let fg=vec3(1f)+(fc*((vec3f(.28f,.09f,-.18f)*er.x)+(vec3f(.08f,.09f,-.05f)*fd)));let _e76=t_am(em,fe);col=(_e76*ff)*fg;let _e80=col;let fh=dot(_e80,vec3f(.213f,.715f,.072f));let _e95=t_ei((en.x*3.7f)+(en.y*2.3f));let fi=(fc*.14f)*((_e95*2f)-1f);let _e101=col;let _e102=col;col=_e101+((_e102-vec3(fh))*fi);let _e107=col;return max(_e107,vec3(0f));}
fn t_fj(fk:vec3f,fl:vec3f,fm:vec3f,fn_:vec2f,fo:vec2f,fp:vec2f,fq:vec2f,fr:f32,fs:f32)->vec3f{let gc=(fn_.x*fo.y)-(fo.x*fn_.y);if(abs(gc)<=.000000000001f){return fk;}
let gd=sign(gc)*fr;let ge=select((fp-vec2(.5019608f))*((1f-fs)/.49f),vec2(0f),fs>=1f);let gf=(ge-fq)*gd;let gg=(fl*fo.y)-(fm*fn_.y);let gh=(fm*fn_.x)-(fl*fo.x);let gi=gg-(fk*dot(fk,gg));let gj=gh-(fk*dot(fk,gh));let gk=gi*inverseSqrt(max(dot(gi,gi),.000000000000000000000001f));let gl=gj*inverseSqrt(max(dot(gj,gj),.000000000000000000000001f));return normalize((fk+(gf.x*gk))+(gf.y*gl));}
fn t_gm(gn:f32,go:f32,gp:vec3f,gq:vec3f)->vec3f{let gv=clamp(gn,0f,1f);let gw=clamp(1f-go,0f,1f);let gx=.05f+((.62f*gv)*sqrt(gv));let gy=mix(gp,max(gq,gp),.68f);return(gw*gx)*(vec3(.01f)+(.36f*gy));}
fn t_gz(ha:f32,hb:f32,hc:f32,hd:f32)->f32{let hi=clamp(1f-ha,0f,1f);return max(1f-((clamp(hb,0f,1f)*hc)*hi),hd);}
fn t_hj(hk:vec3f,hl:vec3f,hm:vec3f,hn:vec3f,ho:vec3f,hp:vec3f,hq:f32)->vec3f{let hy=dot(-(hk),hm);let hz=saturate((hy+.5f)/2.25f);let ia=saturate(-(dot(hl,hm)));let ib=1f-((.64f*ia)*ia);let ic=(hz*.36f)/(ib*ib);return hp*((hn*mix(ic,saturate(hy),hq))+(ho*hq));}
fn t_id(ie:f32,if_:f32,ig:vec2f,ih:f32)->Taa{let im=1f-ie;let in=1f-(ig.y*im);let io=((1f-(ig.x*im))*in)*if_;let ip=clamp(ih*2.4f,0f,1f);let iq=mix(1f,mix(.48f,1f,smoothstep(.04f,.86f,ie)),ip);return Taa(ie,in,io,iq);}
fn t_ir(is:vec3f,it:f32)->vec3f{return min(vec3(.88f),(.45f*is)+(vec3f(.86f,1f,.46f)*it));}
fn t_iw(ix:vec3f,iy:vec3f,iz:vec3f,ja:f32,jb:f32)->Taf{let jh=(iy*(1f-jb))*(vec3(.07f)+iz);let ji=ix*((.5f*ja)+(.5f*jb));return Taf((iy*jb)+jh,ji+jh,jb);}
fn t_jj(jk:Taa,jl:Taf,jm:vec3f,jn:vec3f,jo:f32,jp:f32,jq:f32)->vec3f{let jy=((jl.ah*(1f-jk.ad))*(.5f-(.5f*jo)))*(.76f+(.24f*jk.ab));let jz=jn*(((jp*(.28f+(1.1f*jq)))*(1f-(.5f*jo)))*jk.ad);return(((jm*jk.ad)+jz)*jk.ae)+jy;}
fn t_ka(kb:Taa,kc:vec3f,kd:vec3f,ke:vec3f)->vec3f{let kj=(1f-kb.ab)*(1f-kb.ab);let _e13=t_gm(kb.ab,kb.ad,kd,ke);return kc*(_e13+(((1f-kb.ad)*kj)*(vec3(.066f)+(.68f*kd))));}
fn t_kk(kl:vec3f,km:vec3f,kn:vec3f,ko:vec3f,kp:f32,kq:vec3f,kr:f32)->vec3f{let kz=km*kp;let la=ko*(kz+(.5f*kn));let lb=kr+(((1f-kr)*smoothstep(0f,.04f,kr))/21f);return mix(kq*(kl+la),kl+(.5f*(km+kz)),lb);}
fn t_lc(ld:Taa)->f32{return mix(.28f*ld.ac,1f,ld.ad);}
fn t_lf(lg:f32,lh:f32)->f32{let _e4=t_gz(lg,lh,1.72f,.1f);return 1f-_e4;}
fn t_lk(ll:f32,lm:f32,ln:vec3f,lo:vec3f,lp:vec3f,lq:f32)->vec3f{let lx=.5f+(.5f*ll);let ly=1f-(lm*mix(.45f,1f,lx));let lz=mix(lo,lp,.35f+(.48f*lx));let ma=1f-(.5f*lm);let mb=((lz*vec3f(.24f,.17f,.12f))*(1f-lq))*ma;return(ln*(.72f*ly))+mb;}
fn t_mc(md:f32,me:f32,mf:f32,mg:f32)->f32{let ml=.5f*max(max(mg,mf*min(.21f,me)),.000001f);let mm=max(md-ml,0f);let mn=min(md+ml,1f);return max(min(mn,me)-mm,0f)/max(mn-mm,.000000000001f);}
fn tree_pigment(mo:f32,mp:bool,mq:vec3f,mr:vec3f,ms:vec3f,mt:vec3f,mu:vec4f,mv:f32,mw:f32,mx:vec2f,my:vec4f,mz:f32)->vec3f{var face:vec3f;face=select(mr,mq,mp);if(mo<.75f){let _e24=t_mc(mv,mu.w,select(0f,1f,mv>0f),mw);face=mix(select(mt,ms,mp),mu.xyz,_e24);}
let _e26=face;let _e37=t_el(_e26,mx,my.xy,my.zw,.5f,vec2(0f),select(mz,0f,mo<.75f),0f);return min(_e37,vec3(1f));}
fn tree_leaf(nn:bool,no:vec2f,np:vec4f,nq:vec4f,nr:vec3f,ns:vec3f,nt:vec3f,nu:vec3f,nv:vec3f,nw:vec2f,nx:vec4f,ny:vec4f,nz:vec4f,oa:vec2f)->mat4x4f{var pigment:vec3f;var coat:vec3f;var local_1:bool;let op=dpdx(ns);let oq=dpdy(ns);let or=dpdx(no);let os=dpdy(no);let ot=abs(or)+abs(os);let ou=select(max(ot.x,ot.y),1f,(ot.x+ot.y)==0f);let _e32=t_bb(ou,nq.w);let ow=saturate(abs(dot(nr,nt)));let _e36=t_ay(nq);let oy=((.36f*np.z)+(.6f*_e36.x))+((ny.x*_e36.y)*1.48f);let oz=(nw.x-.5f)*(nx.w-nx.z);let _e59=t_bp(nn,select(nv,nu,nn),np.z,oz,oy);pigment=_e59;let _e65=t_cc(ny.y,np.z,_e36.x,nq.w,_e32);let _e70=t_du(nn,oa.x,_e65,oa.y,0f,0f);coat=_e70;if(ny.z>0f){local_1=!(nn);}else{local_1=false;}
let _e79=local_1;if _e79{let _e80=pigment;let _e83=t_dh(_e80,ny.z,ow,_e36.y,_e32);pigment=_e83;let _e92=t_du(false,oa.x,_e65,oa.y,ny.z,_e36.y*(1f-_e32));coat=_e92;}
let _e93=pigment;let _e101=t_el(_e93,nw,nx.xy,nx.zw,.5f,vec2(0f),nz.w,0f);let pc=1f-ny.w;let _e107=fwidth(nq.z);let _e109=t_bg(nq.z,_e107,ny.w);let pd=mix(_e109,1f-(pc*pc),smoothstep(.5f,2f,ou));let pe=clamp((_e101*(1f+oy))+(pd*nz.xyz),vec3(0f),vec3(1f));let pf=1f-((1f-_e32)*smoothstep(.06f,.42f,ow));let _e142=t_fj(nr,op,oq,or,os,np.xy,vec2(0f),select(-1f,1f,nn),pf);let _e144=coat.y;let _e147=coat.x;let _e150=coat.z;return mat4x4f(vec4f(pe,_e144),vec4f(_e142,_e147),vec4(_e150),vec4(0f));}
fn tree_tissue(ph:f32,pi:vec4f,pj:vec4f,pk:f32)->vec3f{if(ph<.25f){return vec3(0f);}
let pp=ph<.75f;let _e16=t_cp(select(pi,pj,pp),pk/(1f+pk),1f,pp,0f);return _e16;}
fn tree_through(pq:f32,pr:vec3f,ps:vec3f,pt:vec3f,pu:vec3f,pv:vec3f,pw:f32,px:f32)->vec3f{if(pq<.25f){return vec3(0f);}
let qg=dot(pt,pv);let _e13=t_at(qg,pw);let _e21=t_hj(pt,pu,pv,vec3(1f),vec3(0f),ps,px);return(pr*(_e13-saturate(qg)))+_e21;}
fn tree_shade(qh:f32,qi:vec4f)->Taa{let ql=1f-qh;let _e7=t_gz(ql,qi.z,1.65f,.12f);let _e10=t_id(ql,_e7,qi.xy,qi.z);return _e10;}
fn tree_ambient(qm:f32,qn:f32,qo:f32,qp:vec3f,qq:vec3f,qr:vec3f,qs:vec4f,qt:f32,qu:f32,qv:vec3f,qw:vec3f,qx:vec3f,qy:vec3f,qz:f32)->vec3f{if(qm<.25f){let _e19=t_lf(1f-qn,qs.x);let _e21=t_lk(qo,_e19,qv,qx,qy*qr,qz);return qp*_e21;}
let _e23=tree_shade(qn,qs);let rp=qw*_e23.ae;let _e27=t_ir(qr,qs.w);let _e30=t_iw(qx,rp,_e27,_e23.ac,_e23.ad);let _e33=t_jj(_e23,_e30,qv,rp,qo,qs.w,0f);let _e34=t_ka(_e23,rp,_e27,qq);let rs=_e33+_e34;let rt=mix(_e30.ag,_e30.ah,.5f+(.5f*qo));let _e48=t_kk(qx,rp,qy,_e27,_e23.ad,qp,qu);return((qp*rs)+((qq*rt)*qt))+_e48;}
fn tree_reflected(ru:f32,rv:f32,rw:vec4f,rx:f32)->f32{if(ru<.25f){let _e9=t_lf(1f-rv,rw.x);return 1f-_e9;}
let _e12=tree_shade(rv,rw);let _e13=t_lc(_e12);return(_e13*rx)/.04f;}`;
