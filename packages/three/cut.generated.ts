/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_cut.wgsl`):
 * change that, never this. */
export const CUT_GLSL: string = `struct Caj{vec3 aa;float ab;vec3 ac;float ad;vec2 ae;float af;float ag;float ah;uint ai;};struct Cax{vec3 ak;float al;vec3 am;float an;uint ao;uint ap;uint aq;float ar;uint as;vec4 at;vec4 au;vec4 av;vec4 aw;};struct Cbc{vec3 ay;vec3 az;float ba;float bb;};const float c_bd=1040.0;const float c_be=-1048.0;const float c_bf=.8;const float c_bg=.16;const float c_bh=.3;const uint c_bi=256u;const float c_bj=.03124;const float c_bk=.82;uniform highp sampler2D cut_rows;float c_bn(float bl){return 1.0-smoothstep(.5,1.0,bl);}
vec3 c_bt(vec2 bo,uint bp){uvec3 bs=uvec3(0u);bs=uvec3(uvec2(ivec2(bo)),bp);uvec3 _e6=bs;bs=(_e6*1664525u)+uvec3(1013904223u);uint _e13=bs.x;uint _e15=bs.y;uint _e17=bs.z;bs.x=_e13+(_e15*_e17);uint _e21=bs.y;uint _e23=bs.z;uint _e25=bs.x;bs.y=_e21+(_e23*_e25);uint _e29=bs.z;uint _e31=bs.x;uint _e33=bs.y;bs.z=_e29+(_e31*_e33);uvec3 _e36=bs;uvec3 _e37=bs;bs=_e36^(_e37>>uvec3(16u));uint _e43=bs.x;uint _e45=bs.y;uint _e47=bs.z;bs.x=_e43+(_e45*_e47);uint _e51=bs.y;uint _e53=bs.z;uint _e55=bs.x;bs.y=_e51+(_e53*_e55);uint _e59=bs.z;uint _e61=bs.x;uint _e63=bs.y;bs.z=_e59+(_e61*_e63);uvec3 _e66=bs;return vec3(_e66>>uvec3(8u))/vec3(16777216.0);}
float c_cf(vec2 bu,uint bv){vec2 by=floor(bu);vec2 bz=bu-by;vec2 ca=(bz*bz)*(vec2(3.0)-(2.0*bz));vec3 _e11=c_bt(by,bv);float cb=_e11.x;vec3 _e17=c_bt(by+vec2(1.0,.0),bv);float cc=_e17.x;vec3 _e23=c_bt(by+vec2(.0,1.0),bv);float cd=_e23.x;vec3 _e28=c_bt(by+vec2(1.0),bv);float ce=_e28.x;return mix(mix(cb,cc,ca.x),mix(cd,ce,ca.x),ca.y)-.5;}
vec2 c_ck(uint cg){vec3 _e4=c_bt(vec2(1.0,7.0),cg);float cj=6.2831855*_e4.x;return(c_bg*mix(.35,1.0,_e4.y))*vec2(cos(cj),sin(cj));}
float c_ct(vec2 cl,uint cm){vec2 _e2=c_ck(cm);vec2 cq=cl-_e2;float cr=dot(cq,_e2);float cs=1.0-dot(_e2,_e2);return(cr+sqrt((cr*cr)+(dot(cq,cq)*cs)))/cs;}
vec3 c_da(vec3 cu,vec3 cv,float cw){return((cu*cos(cw))+(cross(cv,cu)*sin(cw)))+((cv*dot(cv,cu))*(1.0-cos(cw)));}
vec3 c_dm(Caj db,vec3 dc,vec3 dd,float de){vec3 dj=dd-db.aa;vec3 dk=dc*dot(dj,dc);float dl=max(de,.0);vec3 _e16=c_da(dj-dk,dc,-(db.ag)*dl);return(db.aa+dk)+(_e16/vec3(1.0+((db.ah*dl)*dl)));}
float c_dr(float dn,float do_){return 1.0-smoothstep(.3,.7,dn/do_);}
float c_ej(Caj ds,vec2 dt,float du,float dv){float ei=.0;vec2 ea=vec2(dot(dt,ds.ae),(dt.y*ds.ae.x)-(dt.x*ds.ae.y));float eb=ds.ab;if(ds.ac.x>.0){vec2 ec=vec2(mix(-1.0,1.0,du)*(eb+ds.ac.z),ds.af);float _e45=c_cf(((ea/vec2(eb))*2.3)+vec2(5.0),ds.ai);float ed=(length(ea-ec)/ds.ac.y)+(1.6*_e45);float _e56=c_cf((ea/vec2(eb))*3.1,ds.ai+9u);float ee=.35+(1.3*smoothstep(-.25,.3,_e56));float _e70=c_cf(vec2(ed,5.0+(9.0*du)),ds.ai);float _e75=c_dr(dv,.3*ds.ac.y);float _e86=c_cf(vec2(ed*2.3,6.0+(9.0*du)),ds.ai);float ef=_e70+((.5*_e75)*_e86);vec3 _e96=c_bt(vec2(floor(ed*.5),7.0+du),ds.ai);float _e119=c_cf((ea/vec2(eb))*2.0,ds.ai+11u);float eh=(step(.82,_e96.x)*(1.0-smoothstep(.0,.09,abs(fract(ed*.5)-.5))))*smoothstep(-.1,.2,_e119);float _e124=ei;float _e131=c_dr(dv,.6*ds.ac.y);float _e140=c_dr(dv,.3*ds.ac.y);ei=_e124+((ds.ac.x*_e131)*((ee*ef)-((.6*eh)*_e140)));float _e145=ei;float _e152=c_dr(dv,.0018);float _e159=c_cf(ea*1100.0,ds.ai+2u);ei=_e145+((((.22*ee)*ds.ac.x)*_e152)*_e159);}
float _e162=ei;float _e165=c_dr(dv,.0028);float _e177=c_cf(vec2(ea.y*700.0,ea.x*12.0),ds.ai+3u);return _e162+((ds.ad*_e165)*_e177);}
vec2 c_eu(Caj ek,vec2 el,float em,float en){float es=max(.7*en,.0003);float _e8=c_ej(ek,el,em,en);float _e12=c_ej(ek,el+vec2(es,.0),em,en);float _e17=c_ej(ek,el+vec2(.0,es),em,en);return vec2(_e12-_e8,_e17-_e8)/vec2(es);}
mat2x3 c_ez(vec3 ev){vec3 ex=(abs(ev.y)>.7)?vec3(1.0,.0,.0):vec3(.0,1.0,.0);vec3 ey=normalize(cross(ex,ev));return mat2x3(ey,cross(ev,ey));}
vec2 c_fk(Caj fa,vec3 fb,vec3 fc,vec3 fd){vec3 fi=fd-fa.aa;vec3 fj=fi-(fc*(dot(fi,fb)/dot(fc,fb)));mat2x3 _e11=c_ez(fb);return fj*_e11;}
float c_fo(vec3 fl){uvec3 fn=uvec3(0u);fn=uvec3(ivec3(fl));uvec3 _e4=fn;fn=(_e4*1664525u)+uvec3(1013904223u);uint _e11=fn.x;uint _e13=fn.y;uint _e15=fn.z;fn.x=_e11+(_e13*_e15);uint _e19=fn.y;uint _e21=fn.z;uint _e23=fn.x;fn.y=_e19+(_e21*_e23);uint _e27=fn.z;uint _e29=fn.x;uint _e31=fn.y;fn.z=_e27+(_e29*_e31);uvec3 _e34=fn;uvec3 _e35=fn;fn=_e34^(_e35>>uvec3(16u));uint _e41=fn.x;uint _e43=fn.y;uint _e45=fn.z;fn.x=_e41+(_e43*_e45);uint _e49=fn.x;return float(_e49>>8u)/16777216.0;}
float c_fy(vec3 fp){float fw=.0;int fx=0;vec3 fr=floor(fp);vec3 fs=fp-fr;vec3 ft=(fs*fs)*(vec3(3.0)-(2.0*fs));bool loop_init=true;while(true){if(!loop_init){int _e47=fx;fx=_e47+1;}
loop_init=false;int _e14=fx;if(_e14<8){}else{break;}
{int _e17=fx;int _e21=fx;int _e27=fx;vec3 fu=vec3(float(_e17&1),float((_e21>>1u)&1),float(_e27>>2u));vec3 fv=mix(vec3(1.0)-ft,ft,fu);float _e36=fw;float _e43=c_fo(fr+fu);fw=_e36+(((fv.x*fv.y)*fv.z)*_e43);}
}
float _e49=fw;return _e49-.5;}
vec4 c_gc(uint fz){uint gb=fz/4u;vec4 _e10=texelFetch(cut_rows,ivec2(uvec2(gb%c_bi,gb/c_bi)),0);return _e10;}
float c_gf(uint gd){vec4 _e1=c_gc(gd);return _e1[(gd%4u)];}
vec2 c_gt(Cax gg,float gh,float gi){uint gq=0u;uint gr=0u;float gs=.0;gr=gg.ap;while(true){uint _e7=gq;uint _e8=gr;if(_e7<_e8){}else{break;}
{uint _e10=gq;uint _e11=gr;uint gm=(_e10+_e11)>>1u;float _e17=c_gf(gg.ao+gm);if(_e17<=gh){gq=gm+1u;}else{gr=gm;}
}
}
uint _e23=gq;if(_e23>0u){uint _e27=gq;float _e31=c_gf((gg.ao+_e27)-1u);gs=_e31;}
uint _e32=gq;if(_e32>=gg.ap){float _e35=gs;return _e35*vec2(gi/3.0,c_bh);}
uint _e42=gq;float _e44=c_gf(gg.ao+_e42);float _e45=gs;float gn=max(_e44-_e45,1e-7);float _e49=gs;float go=clamp((gh-_e49)/gn,.0,1.0);float gp=max(go-(1.0-gi),.0)/gi;float _e59=gs;return(_e59*vec2(gi/3.0,c_bh))+(gn*vec2((((gi*gp)*gp)*gp)/3.0,min(go,c_bh)));}
float c_hw(Cax gu,vec2 gv,float gw,float gx,float gy,float gz){float hu=.0;int hv=0;float hg=(atan(gv.y,gv.x)/6.2831855)+.5;float hh=log2(max(gw,.0001)/.0025);bool loop_init_1=true;while(true){if(!loop_init_1){int _e118=hv;hv=_e118+1;}
loop_init_1=false;int _e22=hv;if(_e22<3){}else{break;}
{int _e26=hv;float hi=floor(hh)-float(_e26);float hj=3.0*exp2(clamp(hi,2.0,9.0));float hk=hg*hj;float hl=floor(hk)+(hj*7.0);vec3 _e45=c_bt(vec2(hl,3.0),gu.as);float hn=(gx/.03)+(7.0*_e45.x);vec3 _e55=c_bt(vec2(hl,floor(hn)),gu.as+1u);float ho=_e55.x;float hp=.00012+(.00016*fract(ho*17.0));float hq=((abs((fract(hk)-.25)-(.5*ho))*gw)*6.2831855)/hj;float hr=clamp(((hp+(.5*gy))-hq)/gy,.0,1.0)*min(1.0,(2.0*hp)/gy);float hs=(.5*abs(fract(hn)-.5))*2.0;float _e99=c_bn(gz/.03);float ht=1.0-(smoothstep(.38,.5,hs)*_e99);float _e103=hu;hu=max(_e103,((hr*ht)*smoothstep(.0,.35,hh-hi))*step(.3,fract(ho*29.0)));}
}
float _e120=hu;return _e120;}
vec3 c_ko(Cax hx,vec3 hy,vec3 hz,vec3 ia,vec3 ib,float ic,float id,vec3 ie){vec3 ki[6]=vec3[6](vec3(.0),vec3(.0),vec3(.0),vec3(.0),vec3(.0),vec3(.0));float kj[6]=float[6](.0,.0,.0,.0,.0,.0);float kk[6]=float[6](.0,.0,.0,.0,.0,.0);int kl=0;vec3 km=vec3(.0);int kn=0;vec3 in_=hy-hx.ak;float io=dot(in_,hx.am);vec3 ip=in_-(hx.am*io);float iq=max(length(ip),1e-6);float ir=iq+(id*smoothstep(.85,1.0,iq/ic));vec3 is=ip/vec3(iq);mat2x3 _e27=c_ez(hx.am);vec2 iu=is*_e27;vec3 iv=cross(hx.am,is);vec3 iw=max(vec3(abs(dot(ia,is))+abs(dot(ib,is)),abs(dot(ia,iv))+abs(dot(ib,iv)),abs(dot(ia,hx.am))+abs(dot(ib,hx.am))),vec3(1e-6));float ix=max(iw.x,iw.y);float iy=abs(dot(hz,hx.am));vec3 iz=vec3(iu*ir,io);vec3 _e64=c_bt(vec2(5.0,9.0),hx.as);vec3 ja=700.0*_e64;ki=vec3[6](iz*vec3(1700.0,1700.0,70.0),iz*vec3(420.0,420.0,11.0),vec3(iu*(2.1+((1.4*ir)/hx.al)),io*5.0)+ja,(iz*vec3(46.0,46.0,6.0))-ja,(iz*vec3(9.0,9.0,3.0))+ja.zxy,(iz*vec3(150.0,150.0,5.0))+ja.yzx);float _e116=c_bn(max(ix*850.0,iw.z*35.0));float _e123=c_bn(max(ix*210.0,iw.z*6.0));float _e126=c_bn(ix*23.0);float _e129=c_bn(ix*75.0);kj=float[6](_e116,_e123,1.0,_e126,1.0,_e129);bool loop_init_2=true;while(true){if(!loop_init_2){int _e151=kl;kl=_e151+1;}
loop_init_2=false;int _e137=kl;if(_e137<6){}else{break;}
{int _e140=kl;int _e142=kl;vec3 _e144=ki[_e142];float _e145=c_fy(_e144);int _e146=kl;float _e148=kj[_e146];kk[_e140]=_e145*_e148;}
}
float jb=1.0-hx.av.w;float jc=ir/ic;float jd=clamp(jc/jb,.0,1.0);float _e162=c_ct(iu*jd,hx.as);float jf=_e162*(1.0-_e162);float _e167=kk[2];float _e173=kk[3];float _e177=kk[5];float jg=clamp((_e162+((.2*_e167)*jf))+((((.004*_e173)+(.0012*_e177))/hx.al)*min(8.0*jf,1.0)),.0,1.0);float _e195=c_gf((hx.ao+hx.aq)-1u);float ji=clamp((jg*_e195)+((hx.an*io)*jg),.0,_e195);float jj=max(((.72*iw.x)*_e195)/(jb*ic),1e-6);float jk=max(hx.au.w,.02);float jl=max(ji-jj,.0);vec2 _e219=c_gt(hx,ji+jj,jk);vec2 _e220=c_gt(hx,jl,jk);vec2 jm=(_e219-_e220)/vec2((ji+jj)-jl);float _e228=kk[2];float _e234=kk[4];float _e240=kk[3];float jn=(hx.ar*((1.0+(.24*_e228))+(.1*_e234)))+(.005*_e240);float jo=(1.0-smoothstep((jn*.92)-jj,(jn*1.03)+jj,ji))*step(1e-5,hx.ar);km=mix(hx.at.xyz,hx.au.xyz,jo);vec3 _e263=km;float _e275=kk[3];km=_e263*mix(vec3(1.0),vec3(.56,.4,.27),clamp((hx.at.w*jm.x)*(1.35+(1.2*_e275)),.0,1.0));float _e285=kk[0];float _e287=kk[1];float _e295=kj[0];float jp=mix(.5,smoothstep(-.14,.16,_e285+(.6*_e287)),_e295);vec3 _e298=km;km=_e298*(1.0-(((.8*hx.aw.x)*jm.y)*jp));float _e311=c_hw(hx,iu,ir,io,iw.y,iw.z);vec3 _e312=km;km=_e312*mix(vec3(1.0),vec3(1.22,1.25,1.3),(hx.aw.y*_e311)*step(hx.aw.z,ji));vec3 _e328=km;km=_e328*mix(vec3(1.0),vec3(.55,.42,.33),.8*(1.0-smoothstep(hx.aw.z-(1.5*jj),hx.aw.z+(1.5*jj),ji)));vec3 _e352=km;float _e360=kk[0];float _e367=kk[1];km=_e352*((mix(1.1,1.0,iy)+(mix(.34,.2,iy)*_e360))+(mix(.22,.1,iy)*_e367));vec3 _e371=km;float _e379=kk[4];km=_e371*(vec3(1.0)+(vec3(.24,.34,.46)*_e379));bool loop_init_3=true;while(true){if(!loop_init_3){int _e453=kn;kn=_e453+1;}
loop_init_3=false;int _e385=kn;if(_e385<3){}else{break;}
{int _e388=kn;vec3 _e393=c_bt(vec2(float(_e388),21.0),hx.as);vec2 jr=_e393.xy;float _e399=kk[3];float js=(6.2831855*jr.x)+((5.0*_e399)*jd);vec2 jt=vec2(cos(js),sin(js));float ju=dot(iu,jt)*jd;float jv=(.26*jr.y)*jr.y;float jw=.0005*(1.0-clamp(ju/max(jv,.001),.0,1.0));float jx=abs((iu.x*jt.y)-(iu.y*jt.x))*ir;vec3 _e431=km;km=_e431*(1.0-(((.8*step(.0,ju))*clamp(((jw+(.5*ix))-jx)/ix,.0,1.0))*min(1.0,(2.0*jw)/ix)));}
}
float _e462=kk[0];float _e467=kk[5];float jy=(((jc-jb)/max(hx.av.w,.0001))+(.5*_e462))+(.7*_e467);float jz=iw.x/ic;float ka=jz/max(hx.av.w,.0001);float _e481=kk[0];float _e487=kk[5];float _e493=kk[5];float _e499=kk[3];vec3 kb=mix(hx.av.xyz*((.86+(.6*_e481))+(.5*_e487)),ie*((.62+(.7*_e493))+(.5*_e499)),smoothstep(.12-ka,.55+ka,jy));float kc=(1.0-smoothstep(.0,.0007+ix,abs(jc-jb)*hx.al))*min(1.0,.0007/ix);vec3 _e525=km;vec3 kd=mix(_e525,kb,smoothstep(jb-(.5*jz),jb+(.5*jz),jc))*(1.0-(.45*kc));float _e544=c_gf((hx.ao+hx.ap)-1u);float ke=_e195-_e544;float kf=_e195-(2.0*ke);float kg=clamp((ji-kf)/max(2.0*ke,1e-6),.0,1.0);vec3 kh=mix(hx.av.xyz,ie,smoothstep(.1,.7,kg))*(.55+(.45*smoothstep(.0,.2,kg)));return mix(kd,kh,smoothstep(.0,jj,ji-kf)*step(1e-6,ke));}
uint c_kt(float kp,float kq){return uint(kp)|(uint(kq)<<16u);}
Caj c_la(uint ku){vec4 _e3=c_gc(ku+12u);vec4 _e6=c_gc(ku+16u);vec4 _e9=c_gc(ku+20u);vec4 _e12=c_gc(ku+24u);uint _e23=c_kt(_e12.y,_e12.z);return Caj(_e3.xyz,_e3.w,_e6.xyz,_e6.w,_e9.xy,_e9.z,_e9.w,_e12.x,_e23);}
vec4 c_ld(uint lb){vec4 _e1=c_gc(lb);return _e1;}
Cax c_ll(uint le){vec4 _e3=c_gc(le+4u);vec4 _e6=c_gc(le+8u);vec4 _e9=c_gc(le+24u);vec4 _e12=c_gc(le+28u);vec4 _e15=c_gc(le+32u);uint _e29=c_kt(_e9.w,_e12.x);vec4 _e31=c_gc(0u);vec4 _e33=c_gc(4u);vec4 _e35=c_gc(8u);vec4 _e37=c_gc(12u);return Cax(_e6.xyz,_e6.w,_e3.xyz,_e12.y,uint(_e12.z),uint(_e12.w),uint(_e15.x),_e15.y,_e29,_e31,_e33,_e35,_e37);}
Cbc c_mm(uint lm,vec3 ln,vec3 lo,vec3 lp,float lq,vec3 lr,float ls){Caj _e7=c_la(lm);vec4 _e8=c_ld(lm);Cax _e9=c_ll(lm);vec3 mc=_e9.am;mat2x3 _e12=c_ez(_e8.xyz);float me=(dot(_e8.xyz,ln)-_e8.w)/dot(mc,_e8.xyz);float mf=_e7.ag*max(me,.0);vec3 _e24=c_dm(_e7,mc,ln,me);vec2 _e26=c_fk(_e7,_e8.xyz,mc,_e24);vec2 _e32=c_eu(_e7,_e26,ls,max(length(lo*_e12),length(lp*_e12)));vec3 _e34=c_da(_e12*_e32,mc,mf);vec3 mj=cross(lo,lp)*((dot(cross(lo,lp),_e8.xyz)>.0)?1.0:-1.0);vec3 mk=normalize((lq>.96876)?mj:lr);vec3 ml=normalize((mk*(1.0+dot(_e34,mk)))-_e34);return Cbc(_e24,ml,lq,mf);}
vec3 c_nc(uint mn,Cbc mo,vec3 mp,vec3 mq,float mr,vec3 ms){Cax _e6=c_ll(mn);vec3 na=mo.ay-_e6.ak;float nb=length(na-(_e6.am*dot(na,_e6.am)))/max(mo.ba,.001);vec3 _e25=c_da(mp,_e6.am,-(mo.bb));vec3 _e29=c_da(mq,_e6.am,-(mo.bb));vec3 _e34=c_ko(_e6,mo.ay,mo.az,_e25,_e29,max(nb,.3*_e6.al),mr,ms);return _e34;}
mat4x4 tree_cut(vec3 nd,vec3 ne,vec3 nf,vec3 ng,vec3 nh,vec3 ni){uint np=uint(nd.x+.5);Cbc _e14=c_mm(np,ne,ng,nh,nd.y,normalize(nf),clamp(nd.z,.0,1.0));vec3 _e20=c_nc(np,_e14,ng,nh,.0,ni*step(.96876,nd.y));return mat4x4(vec4(_e20,c_bk),vec4(_e14.az,.0),vec4(.0),vec4(.0));}`;
export const CUT_WGSL: string = `struct Caj{aa:vec3f,
ab:f32,
ac:vec3f,
ad:f32,
ae:vec2f,
af:f32,
ag:f32,
ah:f32,
ai:u32,
}
struct Cax{ak:vec3f,
al:f32,
am:vec3f,
an:f32,
ao:u32,
ap:u32,
aq:u32,
ar:f32,
as_:u32,
at:vec4f,
au:vec4f,
av:vec4f,
aw:vec4f,
}
struct Cbc{ay:vec3f,
az:vec3f,
ba:f32,
bb:f32,
}
const c_bd:f32=1040f;const c_be:f32=-1048f;const c_bf:f32=.8f;const c_bg:f32=.16f;const c_bh:f32=.3f;const c_bi:u32=256u;const c_bj:f32=.03124f;const c_bk:f32=.82f;@group(0)@binding(0)
var cut_rows:texture_2d<f32>;fn c_bn(bl:f32)->f32{return 1f-smoothstep(.5f,1f,bl);}
fn c_bt(bo:vec2f,bp:u32)->vec3f{var bs:vec3<u32>;bs=vec3<u32>(bitcast<vec2<u32>>(vec2<i32>(bo)),bp);let _e6=bs;bs=(_e6*1664525u)+vec3(1013904223u);let _e13=bs.x;let _e15=bs.y;let _e17=bs.z;bs.x=_e13+(_e15*_e17);let _e21=bs.y;let _e23=bs.z;let _e25=bs.x;bs.y=_e21+(_e23*_e25);let _e29=bs.z;let _e31=bs.x;let _e33=bs.y;bs.z=_e29+(_e31*_e33);let _e36=bs;let _e37=bs;bs=_e36^(_e37>>vec3(16u));let _e43=bs.x;let _e45=bs.y;let _e47=bs.z;bs.x=_e43+(_e45*_e47);let _e51=bs.y;let _e53=bs.z;let _e55=bs.x;bs.y=_e51+(_e53*_e55);let _e59=bs.z;let _e61=bs.x;let _e63=bs.y;bs.z=_e59+(_e61*_e63);let _e66=bs;return vec3f(_e66>>vec3(8u))/vec3(16777216f);}
fn c_cf(bu:vec2f,bv:u32)->f32{let by=floor(bu);let bz=bu-by;let ca=(bz*bz)*(vec2(3f)-(2f*bz));let _e11=c_bt(by,bv);let cb=_e11.x;let _e17=c_bt(by+vec2f(1f,0f),bv);let cc=_e17.x;let _e23=c_bt(by+vec2f(0f,1f),bv);let cd=_e23.x;let _e28=c_bt(by+vec2(1f),bv);let ce=_e28.x;return mix(mix(cb,cc,ca.x),mix(cd,ce,ca.x),ca.y)-.5f;}
fn c_ck(cg:u32)->vec2f{let _e4=c_bt(vec2f(1f,7f),cg);let cj=6.2831855f*_e4.x;return(c_bg*mix(.35f,1f,_e4.y))*vec2f(cos(cj),sin(cj));}
fn c_ct(cl:vec2f,cm:u32)->f32{let _e2=c_ck(cm);let cq=cl-_e2;let cr=dot(cq,_e2);let cs=1f-dot(_e2,_e2);return(cr+sqrt((cr*cr)+(dot(cq,cq)*cs)))/cs;}
fn c_da(cu:vec3f,cv:vec3f,cw:f32)->vec3f{return((cu*cos(cw))+(cross(cv,cu)*sin(cw)))+((cv*dot(cv,cu))*(1f-cos(cw)));}
fn c_dm(db:Caj,dc:vec3f,dd:vec3f,de:f32)->vec3f{let dj=dd-db.aa;let dk=dc*dot(dj,dc);let dl=max(de,0f);let _e16=c_da(dj-dk,dc,-(db.ag)*dl);return(db.aa+dk)+(_e16/vec3(1f+((db.ah*dl)*dl)));}
fn c_dr(dn:f32,do_:f32)->f32{return 1f-smoothstep(.3f,.7f,dn/do_);}
fn c_ej(ds:Caj,dt:vec2f,du:f32,dv:f32)->f32{var ei:f32=0f;let ea=vec2f(dot(dt,ds.ae),(dt.y*ds.ae.x)-(dt.x*ds.ae.y));let eb=ds.ab;if(ds.ac.x>0f){let ec=vec2f(mix(-1f,1f,du)*(eb+ds.ac.z),ds.af);let _e45=c_cf(((ea/vec2(eb))*2.3f)+vec2(5f),ds.ai);let ed=(length(ea-ec)/ds.ac.y)+(1.6f*_e45);let _e56=c_cf((ea/vec2(eb))*3.1f,ds.ai+9u);let ee=.35f+(1.3f*smoothstep(-.25f,.3f,_e56));let _e70=c_cf(vec2f(ed,5f+(9f*du)),ds.ai);let _e75=c_dr(dv,.3f*ds.ac.y);let _e86=c_cf(vec2f(ed*2.3f,6f+(9f*du)),ds.ai);let ef=_e70+((.5f*_e75)*_e86);let _e96=c_bt(vec2f(floor(ed*.5f),7f+du),ds.ai);let _e119=c_cf((ea/vec2(eb))*2f,ds.ai+11u);let eh=(step(.82f,_e96.x)*(1f-smoothstep(0f,.09f,abs(fract(ed*.5f)-.5f))))*smoothstep(-.1f,.2f,_e119);let _e124=ei;let _e131=c_dr(dv,.6f*ds.ac.y);let _e140=c_dr(dv,.3f*ds.ac.y);ei=_e124+((ds.ac.x*_e131)*((ee*ef)-((.6f*eh)*_e140)));let _e145=ei;let _e152=c_dr(dv,.0018f);let _e159=c_cf(ea*1100f,ds.ai+2u);ei=_e145+((((.22f*ee)*ds.ac.x)*_e152)*_e159);}
let _e162=ei;let _e165=c_dr(dv,.0028f);let _e177=c_cf(vec2f(ea.y*700f,ea.x*12f),ds.ai+3u);return _e162+((ds.ad*_e165)*_e177);}
fn c_eu(ek:Caj,el:vec2f,em:f32,en:f32)->vec2f{let es=max(.7f*en,.0003f);let _e8=c_ej(ek,el,em,en);let _e12=c_ej(ek,el+vec2f(es,0f),em,en);let _e17=c_ej(ek,el+vec2f(0f,es),em,en);return vec2f(_e12-_e8,_e17-_e8)/vec2(es);}
fn c_ez(ev:vec3f)->mat2x3f{let ex=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(ev.y)>.7f);let ey=normalize(cross(ex,ev));return mat2x3f(ey,cross(ev,ey));}
fn c_fk(fa:Caj,fb:vec3f,fc:vec3f,fd:vec3f)->vec2f{let fi=fd-fa.aa;let fj=fi-(fc*(dot(fi,fb)/dot(fc,fb)));let _e11=c_ez(fb);return fj*_e11;}
fn c_fo(fl:vec3f)->f32{var fn_:vec3<u32>;fn_=bitcast<vec3<u32>>(vec3<i32>(fl));let _e4=fn_;fn_=(_e4*1664525u)+vec3(1013904223u);let _e11=fn_.x;let _e13=fn_.y;let _e15=fn_.z;fn_.x=_e11+(_e13*_e15);let _e19=fn_.y;let _e21=fn_.z;let _e23=fn_.x;fn_.y=_e19+(_e21*_e23);let _e27=fn_.z;let _e29=fn_.x;let _e31=fn_.y;fn_.z=_e27+(_e29*_e31);let _e34=fn_;let _e35=fn_;fn_=_e34^(_e35>>vec3(16u));let _e41=fn_.x;let _e43=fn_.y;let _e45=fn_.z;fn_.x=_e41+(_e43*_e45);let _e49=fn_.x;return f32(_e49>>8u)/16777216f;}
fn c_fy(fp:vec3f)->f32{var fw:f32=0f;var fx:i32=0i;let fr=floor(fp);let fs=fp-fr;let ft=(fs*fs)*(vec3(3f)-(2f*fs));loop{let _e14=fx;if(_e14<8i){}else{break;}
{let _e17=fx;let _e21=fx;let _e27=fx;let fu=vec3f(f32(_e17&1i),f32((_e21>>1u)&1i),f32(_e27>>2u));let fv=mix(vec3(1f)-ft,ft,fu);let _e36=fw;let _e43=c_fo(fr+fu);fw=_e36+(((fv.x*fv.y)*fv.z)*_e43);}
continuing{let _e47=fx;fx=_e47+1i;}
}
let _e49=fw;return _e49-.5f;}
fn c_gc(fz:u32)->vec4f{let gb=fz/4u;let _e10=textureLoad(cut_rows,vec2<u32>(gb%c_bi,gb/c_bi),0i);return _e10;}
fn c_gf(gd:u32)->f32{let _e1=c_gc(gd);return _e1[(gd%4u)];}
fn c_gt(gg:Cax,gh:f32,gi:f32)->vec2f{var gq:u32=0u;var gr:u32;var gs:f32=0f;gr=gg.ap;loop{let _e7=gq;let _e8=gr;if(_e7<_e8){}else{break;}
{let _e10=gq;let _e11=gr;let gm=(_e10+_e11)>>1u;let _e17=c_gf(gg.ao+gm);if(_e17<=gh){gq=gm+1u;}else{gr=gm;}
}
}
let _e23=gq;if(_e23>0u){let _e27=gq;let _e31=c_gf((gg.ao+_e27)-1u);gs=_e31;}
let _e32=gq;if(_e32>=gg.ap){let _e35=gs;return _e35*vec2f(gi/3f,c_bh);}
let _e42=gq;let _e44=c_gf(gg.ao+_e42);let _e45=gs;let gn=max(_e44-_e45,.0000001f);let _e49=gs;let go=saturate((gh-_e49)/gn);let gp=max(go-(1f-gi),0f)/gi;let _e59=gs;return(_e59*vec2f(gi/3f,c_bh))+(gn*vec2f((((gi*gp)*gp)*gp)/3f,min(go,c_bh)));}
fn c_hw(gu:Cax,gv:vec2f,gw:f32,gx:f32,gy:f32,gz:f32)->f32{var hu:f32=0f;var hv:i32=0i;let hg=(atan2(gv.y,gv.x)/6.2831855f)+.5f;let hh=log2(max(gw,.0001f)/.0025f);loop{let _e22=hv;if(_e22<3i){}else{break;}
{let _e26=hv;let hi=floor(hh)-f32(_e26);let hj=3f*exp2(clamp(hi,2f,9f));let hk=hg*hj;let hl=floor(hk)+(hj*7f);let _e45=c_bt(vec2f(hl,3f),gu.as_);let hn=(gx/.03f)+(7f*_e45.x);let _e55=c_bt(vec2f(hl,floor(hn)),gu.as_+1u);let ho=_e55.x;let hp=.00012f+(.00016f*fract(ho*17f));let hq=((abs((fract(hk)-.25f)-(.5f*ho))*gw)*6.2831855f)/hj;let hr=saturate(((hp+(.5f*gy))-hq)/gy)*min(1f,(2f*hp)/gy);let hs=(.5f*abs(fract(hn)-.5f))*2f;let _e99=c_bn(gz/.03f);let ht=1f-(smoothstep(.38f,.5f,hs)*_e99);let _e103=hu;hu=max(_e103,((hr*ht)*smoothstep(0f,.35f,hh-hi))*step(.3f,fract(ho*29f)));}
continuing{let _e118=hv;hv=_e118+1i;}
}
let _e120=hu;return _e120;}
fn c_ko(hx:Cax,hy:vec3f,hz:vec3f,ia:vec3f,ib:vec3f,ic:f32,id:f32,ie:vec3f)->vec3f{var ki:array<vec3f,6>;var kj:array<f32,6>;var kk:array<f32,6>;var kl:i32=0i;var km:vec3f;var kn:i32=0i;let in=hy-hx.ak;let io=dot(in,hx.am);let ip=in-(hx.am*io);let iq=max(length(ip),.000001f);let ir=iq+(id*smoothstep(.85f,1f,iq/ic));let is=ip/vec3(iq);let _e27=c_ez(hx.am);let iu=is*_e27;let iv=cross(hx.am,is);let iw=max(vec3f(abs(dot(ia,is))+abs(dot(ib,is)),abs(dot(ia,iv))+abs(dot(ib,iv)),abs(dot(ia,hx.am))+abs(dot(ib,hx.am))),vec3(.000001f));let ix=max(iw.x,iw.y);let iy=abs(dot(hz,hx.am));let iz=vec3f(iu*ir,io);let _e64=c_bt(vec2f(5f,9f),hx.as_);let ja=700f*_e64;ki=array<vec3f,6>(iz*vec3f(1700f,1700f,70f),iz*vec3f(420f,420f,11f),vec3f(iu*(2.1f+((1.4f*ir)/hx.al)),io*5f)+ja,(iz*vec3f(46f,46f,6f))-ja,(iz*vec3f(9f,9f,3f))+ja.zxy,(iz*vec3f(150f,150f,5f))+ja.yzx);let _e116=c_bn(max(ix*850f,iw.z*35f));let _e123=c_bn(max(ix*210f,iw.z*6f));let _e126=c_bn(ix*23f);let _e129=c_bn(ix*75f);kj=array<f32,6>(_e116,_e123,1f,_e126,1f,_e129);loop{let _e137=kl;if(_e137<6i){}else{break;}
{let _e140=kl;let _e142=kl;let _e144=ki[_e142];let _e145=c_fy(_e144);let _e146=kl;let _e148=kj[_e146];kk[_e140]=_e145*_e148;}
continuing{let _e151=kl;kl=_e151+1i;}
}
let jb=1f-hx.av.w;let jc=ir/ic;let jd=saturate(jc/jb);let _e162=c_ct(iu*jd,hx.as_);let jf=_e162*(1f-_e162);let _e167=kk[2];let _e173=kk[3];let _e177=kk[5];let jg=saturate((_e162+((.2f*_e167)*jf))+((((.004f*_e173)+(.0012f*_e177))/hx.al)*min(8f*jf,1f)));let _e195=c_gf((hx.ao+hx.aq)-1u);let ji=clamp((jg*_e195)+((hx.an*io)*jg),0f,_e195);let jj=max(((.72f*iw.x)*_e195)/(jb*ic),.000001f);let jk=max(hx.au.w,.02f);let jl=max(ji-jj,0f);let _e219=c_gt(hx,ji+jj,jk);let _e220=c_gt(hx,jl,jk);let jm=(_e219-_e220)/vec2((ji+jj)-jl);let _e228=kk[2];let _e234=kk[4];let _e240=kk[3];let jn=(hx.ar*((1f+(.24f*_e228))+(.1f*_e234)))+(.005f*_e240);let jo=(1f-smoothstep((jn*.92f)-jj,(jn*1.03f)+jj,ji))*step(.00001f,hx.ar);km=mix(hx.at.xyz,hx.au.xyz,jo);let _e263=km;let _e275=kk[3];km=_e263*mix(vec3(1f),vec3f(.56f,.4f,.27f),saturate((hx.at.w*jm.x)*(1.35f+(1.2f*_e275))));let _e285=kk[0];let _e287=kk[1];let _e295=kj[0];let jp=mix(.5f,smoothstep(-.14f,.16f,_e285+(.6f*_e287)),_e295);let _e298=km;km=_e298*(1f-(((.8f*hx.aw.x)*jm.y)*jp));let _e311=c_hw(hx,iu,ir,io,iw.y,iw.z);let _e312=km;km=_e312*mix(vec3(1f),vec3f(1.22f,1.25f,1.3f),(hx.aw.y*_e311)*step(hx.aw.z,ji));let _e328=km;km=_e328*mix(vec3(1f),vec3f(.55f,.42f,.33f),.8f*(1f-smoothstep(hx.aw.z-(1.5f*jj),hx.aw.z+(1.5f*jj),ji)));let _e352=km;let _e360=kk[0];let _e367=kk[1];km=_e352*((mix(1.1f,1f,iy)+(mix(.34f,.2f,iy)*_e360))+(mix(.22f,.1f,iy)*_e367));let _e371=km;let _e379=kk[4];km=_e371*(vec3(1f)+(vec3f(.24f,.34f,.46f)*_e379));loop{let _e385=kn;if(_e385<3i){}else{break;}
{let _e388=kn;let _e393=c_bt(vec2f(f32(_e388),21f),hx.as_);let jr=_e393.xy;let _e399=kk[3];let js=(6.2831855f*jr.x)+((5f*_e399)*jd);let jt=vec2f(cos(js),sin(js));let ju=dot(iu,jt)*jd;let jv=(.26f*jr.y)*jr.y;let jw=.0005f*(1f-saturate(ju/max(jv,.001f)));let jx=abs((iu.x*jt.y)-(iu.y*jt.x))*ir;let _e431=km;km=_e431*(1f-(((.8f*step(0f,ju))*saturate(((jw+(.5f*ix))-jx)/ix))*min(1f,(2f*jw)/ix)));}
continuing{let _e453=kn;kn=_e453+1i;}
}
let _e462=kk[0];let _e467=kk[5];let jy=(((jc-jb)/max(hx.av.w,.0001f))+(.5f*_e462))+(.7f*_e467);let jz=iw.x/ic;let ka=jz/max(hx.av.w,.0001f);let _e481=kk[0];let _e487=kk[5];let _e493=kk[5];let _e499=kk[3];let kb=mix(hx.av.xyz*((.86f+(.6f*_e481))+(.5f*_e487)),ie*((.62f+(.7f*_e493))+(.5f*_e499)),smoothstep(.12f-ka,.55f+ka,jy));let kc=(1f-smoothstep(0f,.0007f+ix,abs(jc-jb)*hx.al))*min(1f,.0007f/ix);let _e525=km;let kd=mix(_e525,kb,smoothstep(jb-(.5f*jz),jb+(.5f*jz),jc))*(1f-(.45f*kc));let _e544=c_gf((hx.ao+hx.ap)-1u);let ke=_e195-_e544;let kf=_e195-(2f*ke);let kg=saturate((ji-kf)/max(2f*ke,.000001f));let kh=mix(hx.av.xyz,ie,smoothstep(.1f,.7f,kg))*(.55f+(.45f*smoothstep(0f,.2f,kg)));return mix(kd,kh,smoothstep(0f,jj,ji-kf)*step(.000001f,ke));}
fn c_kt(kp:f32,kq:f32)->u32{return u32(kp)|(u32(kq)<<16u);}
fn c_la(ku:u32)->Caj{let _e3=c_gc(ku+12u);let _e6=c_gc(ku+16u);let _e9=c_gc(ku+20u);let _e12=c_gc(ku+24u);let _e23=c_kt(_e12.y,_e12.z);return Caj(_e3.xyz,_e3.w,_e6.xyz,_e6.w,_e9.xy,_e9.z,_e9.w,_e12.x,_e23);}
fn c_ld(lb:u32)->vec4f{let _e1=c_gc(lb);return _e1;}
fn c_ll(le:u32)->Cax{let _e3=c_gc(le+4u);let _e6=c_gc(le+8u);let _e9=c_gc(le+24u);let _e12=c_gc(le+28u);let _e15=c_gc(le+32u);let _e29=c_kt(_e9.w,_e12.x);let _e31=c_gc(0u);let _e33=c_gc(4u);let _e35=c_gc(8u);let _e37=c_gc(12u);return Cax(_e6.xyz,_e6.w,_e3.xyz,_e12.y,u32(_e12.z),u32(_e12.w),u32(_e15.x),_e15.y,_e29,_e31,_e33,_e35,_e37);}
fn c_mm(lm:u32,ln:vec3f,lo:vec3f,lp:vec3f,lq:f32,lr:vec3f,ls:f32)->Cbc{let _e7=c_la(lm);let _e8=c_ld(lm);let _e9=c_ll(lm);let mc=_e9.am;let _e12=c_ez(_e8.xyz);let me=(dot(_e8.xyz,ln)-_e8.w)/dot(mc,_e8.xyz);let mf=_e7.ag*max(me,0f);let _e24=c_dm(_e7,mc,ln,me);let _e26=c_fk(_e7,_e8.xyz,mc,_e24);let _e32=c_eu(_e7,_e26,ls,max(length(lo*_e12),length(lp*_e12)));let _e34=c_da(_e12*_e32,mc,mf);let mj=cross(lo,lp)*select(-1f,1f,dot(cross(lo,lp),_e8.xyz)>0f);let mk=normalize(select(lr,mj,lq>.96876f));let ml=normalize((mk*(1f+dot(_e34,mk)))-_e34);return Cbc(_e24,ml,lq,mf);}
fn c_nc(mn:u32,mo:Cbc,mp:vec3f,mq:vec3f,mr:f32,ms:vec3f)->vec3f{let _e6=c_ll(mn);let na=mo.ay-_e6.ak;let nb=length(na-(_e6.am*dot(na,_e6.am)))/max(mo.ba,.001f);let _e25=c_da(mp,_e6.am,-(mo.bb));let _e29=c_da(mq,_e6.am,-(mo.bb));let _e34=c_ko(_e6,mo.ay,mo.az,_e25,_e29,max(nb,.3f*_e6.al),mr,ms);return _e34;}
fn tree_cut(nd:vec3f,ne:vec3f,nf:vec3f,ng:vec3f,nh:vec3f,ni:vec3f)->mat4x4f{let np=u32(nd.x+.5f);let _e14=c_mm(np,ne,ng,nh,nd.y,normalize(nf),saturate(nd.z));let _e20=c_nc(np,_e14,ng,nh,0f,ni*step(.96876f,nd.y));return mat4x4f(vec4f(_e20,c_bk),vec4f(_e14.az,0f),vec4(0f),vec4(0f));}`;
