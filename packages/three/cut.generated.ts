/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_cut.wgsl`):
 * change that, never this. */
export const CUT_GLSL: string = `struct Caj{vec3 aa;float ab;vec3 ac;float ad;vec2 ae;float af;float ag;float ah;uint ai;};struct Cax{vec3 ak;float al;vec3 am;float an;uint ao;uint ap;uint aq;float ar;uint as;vec4 at;vec4 au;vec4 av;vec4 aw;};struct Cbc{vec3 ay;vec3 az;float ba;float bb;};const float c_bd=1040.0;const float c_be=-1048.0;const float c_bf=.8;const float c_bg=.16;const float c_bh=.3;const uint c_bi=256u;const float c_bj=.03124;const float c_bk=.82;uniform highp sampler2D cut_rows;float c_bn(float bl){return 1.0-smoothstep(.5,1.0,bl);}
vec3 c_bt(vec2 bo,uint bp){uvec3 bs=uvec3(0u);bs=uvec3(uvec2(ivec2(bo)),bp);uvec3 _nt=bs;bs=(_nt*1664525u)+uvec3(1013904223u);uint _nu=bs.x;uint _nv=bs.y;uint _nw=bs.z;bs.x=_nu+(_nv*_nw);uint _nx=bs.y;uint _ny=bs.z;uint _nz=bs.x;bs.y=_nx+(_ny*_nz);uint _oa=bs.z;uint _ob=bs.x;uint _oc=bs.y;bs.z=_oa+(_ob*_oc);uvec3 _od=bs;uvec3 _oe=bs;bs=_od^(_oe>>uvec3(16u));uint _of=bs.x;uint _og=bs.y;uint _oh=bs.z;bs.x=_of+(_og*_oh);uint _oi=bs.y;uint _oj=bs.z;uint _ok=bs.x;bs.y=_oi+(_oj*_ok);uint _ol=bs.z;uint _om=bs.x;uint _on=bs.y;bs.z=_ol+(_om*_on);uvec3 _oo=bs;return vec3(_oo>>uvec3(8u))/vec3(16777216.0);}
float c_cf(vec2 bu,uint bv){vec2 by=floor(bu);vec2 bz=bu-by;vec2 ca=(bz*bz)*(vec2(3.0)-(2.0*bz));vec3 _op=c_bt(by,bv);float cb=_op.x;vec3 _oq=c_bt(by+vec2(1.0,.0),bv);float cc=_oq.x;vec3 _or=c_bt(by+vec2(.0,1.0),bv);float cd=_or.x;vec3 _os=c_bt(by+vec2(1.0),bv);float ce=_os.x;return mix(mix(cb,cc,ca.x),mix(cd,ce,ca.x),ca.y)-.5;}
vec2 c_ck(uint cg){vec3 _ot=c_bt(vec2(1.0,7.0),cg);float cj=6.2831855*_ot.x;return(c_bg*mix(.35,1.0,_ot.y))*vec2(cos(cj),sin(cj));}
float c_ct(vec2 cl,uint cm){vec2 _ou=c_ck(cm);vec2 cq=cl-_ou;float cr=dot(cq,_ou);float cs=1.0-dot(_ou,_ou);return(cr+sqrt((cr*cr)+(dot(cq,cq)*cs)))/cs;}
vec3 c_da(vec3 cu,vec3 cv,float cw){return((cu*cos(cw))+(cross(cv,cu)*sin(cw)))+((cv*dot(cv,cu))*(1.0-cos(cw)));}
vec3 c_dm(Caj db,vec3 dc,vec3 dd,float de){vec3 dj=dd-db.aa;vec3 dk=dc*dot(dj,dc);float dl=max(de,.0);vec3 _ov=c_da(dj-dk,dc,-(db.ag)*dl);return(db.aa+dk)+(_ov/vec3(1.0+((db.ah*dl)*dl)));}
float c_dr(float dn,float do_){return 1.0-smoothstep(.3,.7,dn/do_);}
float c_ej(Caj ds,vec2 dt,float du,float dv){float ei=.0;vec2 ea=vec2(dot(dt,ds.ae),(dt.y*ds.ae.x)-(dt.x*ds.ae.y));float eb=ds.ab;if(ds.ac.x>.0){vec2 ec=vec2(mix(-1.0,1.0,du)*(eb+ds.ac.z),ds.af);float _ow=c_cf(((ea/vec2(eb))*2.3)+vec2(5.0),ds.ai);float ed=(length(ea-ec)/ds.ac.y)+(1.6*_ow);float _ox=c_cf((ea/vec2(eb))*3.1,ds.ai+9u);float ee=.35+(1.3*smoothstep(-.25,.3,_ox));float _oy=c_cf(vec2(ed,5.0+(9.0*du)),ds.ai);float _oz=c_dr(dv,.3*ds.ac.y);float _pa=c_cf(vec2(ed*2.3,6.0+(9.0*du)),ds.ai);float ef=_oy+((.5*_oz)*_pa);vec3 _pb=c_bt(vec2(floor(ed*.5),7.0+du),ds.ai);float _pc=c_cf((ea/vec2(eb))*2.0,ds.ai+11u);float eh=(step(.82,_pb.x)*(1.0-smoothstep(.0,.09,abs(fract(ed*.5)-.5))))*smoothstep(-.1,.2,_pc);float _pd=ei;float _pe=c_dr(dv,.6*ds.ac.y);float _pf=c_dr(dv,.3*ds.ac.y);ei=_pd+((ds.ac.x*_pe)*((ee*ef)-((.6*eh)*_pf)));float _pg=ei;float _ph=c_dr(dv,.0018);float _pi=c_cf(ea*1100.0,ds.ai+2u);ei=_pg+((((.22*ee)*ds.ac.x)*_ph)*_pi);}
float _pj=ei;float _pk=c_dr(dv,.0028);float _pl=c_cf(vec2(ea.y*700.0,ea.x*12.0),ds.ai+3u);return _pj+((ds.ad*_pk)*_pl);}
vec2 c_eu(Caj ek,vec2 el,float em,float en){float es=max(.7*en,.0003);float _pm=c_ej(ek,el,em,en);float _pn=c_ej(ek,el+vec2(es,.0),em,en);float _po=c_ej(ek,el+vec2(.0,es),em,en);return vec2(_pn-_pm,_po-_pm)/vec2(es);}
mat2x3 c_ez(vec3 ev){vec3 ex=(abs(ev.y)>.7)?vec3(1.0,.0,.0):vec3(.0,1.0,.0);vec3 ey=normalize(cross(ex,ev));return mat2x3(ey,cross(ev,ey));}
vec2 c_fk(Caj fa,vec3 fb,vec3 fc,vec3 fd){vec3 fi=fd-fa.aa;vec3 fj=fi-(fc*(dot(fi,fb)/dot(fc,fb)));mat2x3 _pp=c_ez(fb);return fj*_pp;}
float c_fo(vec3 fl){uvec3 fn=uvec3(0u);fn=uvec3(ivec3(fl));uvec3 _pq=fn;fn=(_pq*1664525u)+uvec3(1013904223u);uint _pr=fn.x;uint _ps=fn.y;uint _pt=fn.z;fn.x=_pr+(_ps*_pt);uint _pu=fn.y;uint _pv=fn.z;uint _pw=fn.x;fn.y=_pu+(_pv*_pw);uint _px=fn.z;uint _py=fn.x;uint _pz=fn.y;fn.z=_px+(_py*_pz);uvec3 _qa=fn;uvec3 _qb=fn;fn=_qa^(_qb>>uvec3(16u));uint _qc=fn.x;uint _qd=fn.y;uint _qe=fn.z;fn.x=_qc+(_qd*_qe);uint _qf=fn.x;return float(_qf>>8u)/16777216.0;}
float c_fy(vec3 fp){float fw=.0;int fx=0;vec3 fr=floor(fp);vec3 fs=fp-fr;vec3 ft=(fs*fs)*(vec3(3.0)-(2.0*fs));bool loop_init=true;while(true){if(!loop_init){int _qg=fx;fx=_qg+1;}
loop_init=false;int _qh=fx;if(_qh<8){}else{break;}
{int _qi=fx;int _qj=fx;int _qk=fx;vec3 fu=vec3(float(_qi&1),float((_qj>>1u)&1),float(_qk>>2u));vec3 fv=mix(vec3(1.0)-ft,ft,fu);float _ql=fw;float _qm=c_fo(fr+fu);fw=_ql+(((fv.x*fv.y)*fv.z)*_qm);}
}
float _qn=fw;return _qn-.5;}
vec4 c_gc(uint fz){uint gb=fz/4u;vec4 _qo=texelFetch(cut_rows,ivec2(uvec2(gb%c_bi,gb/c_bi)),0);return _qo;}
float c_gf(uint gd){vec4 _qp=c_gc(gd);return _qp[(gd%4u)];}
vec2 c_gt(Cax gg,float gh,float gi){uint gq=0u;uint gr=0u;float gs=.0;gr=gg.ap;while(true){uint _qq=gq;uint _qr=gr;if(_qq<_qr){}else{break;}
{uint _qs=gq;uint _qt=gr;uint gm=(_qs+_qt)>>1u;float _qu=c_gf(gg.ao+gm);if(_qu<=gh){gq=gm+1u;}else{gr=gm;}
}
}
uint _qv=gq;if(_qv>0u){uint _qw=gq;float _qx=c_gf((gg.ao+_qw)-1u);gs=_qx;}
uint _qy=gq;if(_qy>=gg.ap){float _qz=gs;return _qz*vec2(gi/3.0,c_bh);}
uint _ra=gq;float _rb=c_gf(gg.ao+_ra);float _rc=gs;float gn=max(_rb-_rc,1e-7);float _rd=gs;float go=clamp((gh-_rd)/gn,.0,1.0);float gp=max(go-(1.0-gi),.0)/gi;float _re=gs;return(_re*vec2(gi/3.0,c_bh))+(gn*vec2((((gi*gp)*gp)*gp)/3.0,min(go,c_bh)));}
float c_hw(Cax gu,vec2 gv,float gw,float gx,float gy,float gz){float hu=.0;int hv=0;float hg=(atan(gv.y,gv.x)/6.2831855)+.5;float hh=log2(max(gw,.0001)/.0025);bool loop_init_1=true;while(true){if(!loop_init_1){int _rf=hv;hv=_rf+1;}
loop_init_1=false;int _rg=hv;if(_rg<3){}else{break;}
{int _rh=hv;float hi=floor(hh)-float(_rh);float hj=3.0*exp2(clamp(hi,2.0,9.0));float hk=hg*hj;float hl=floor(hk)+(hj*7.0);vec3 _ri=c_bt(vec2(hl,3.0),gu.as);float hn=(gx/.03)+(7.0*_ri.x);vec3 _rj=c_bt(vec2(hl,floor(hn)),gu.as+1u);float ho=_rj.x;float hp=.00012+(.00016*fract(ho*17.0));float hq=((abs((fract(hk)-.25)-(.5*ho))*gw)*6.2831855)/hj;float hr=clamp(((hp+(.5*gy))-hq)/gy,.0,1.0)*min(1.0,(2.0*hp)/gy);float hs=(.5*abs(fract(hn)-.5))*2.0;float _rk=c_bn(gz/.03);float ht=1.0-(smoothstep(.38,.5,hs)*_rk);float _rl=hu;hu=max(_rl,((hr*ht)*smoothstep(.0,.35,hh-hi))*step(.3,fract(ho*29.0)));}
}
float _rm=hu;return _rm;}
vec3 c_ko(Cax hx,vec3 hy,vec3 hz,vec3 ia,vec3 ib,float ic,float id,vec3 ie){vec3 ki[6]=vec3[6](vec3(.0),vec3(.0),vec3(.0),vec3(.0),vec3(.0),vec3(.0));float kj[6]=float[6](.0,.0,.0,.0,.0,.0);float kk[6]=float[6](.0,.0,.0,.0,.0,.0);int kl=0;vec3 km=vec3(.0);int kn=0;vec3 in_=hy-hx.ak;float io=dot(in_,hx.am);vec3 ip=in_-(hx.am*io);float iq=max(length(ip),1e-6);float ir=iq+(id*smoothstep(.85,1.0,iq/ic));vec3 is=ip/vec3(iq);mat2x3 _rn=c_ez(hx.am);vec2 iu=is*_rn;vec3 iv=cross(hx.am,is);vec3 iw=max(vec3(abs(dot(ia,is))+abs(dot(ib,is)),abs(dot(ia,iv))+abs(dot(ib,iv)),abs(dot(ia,hx.am))+abs(dot(ib,hx.am))),vec3(1e-6));float ix=max(iw.x,iw.y);float iy=abs(dot(hz,hx.am));vec3 iz=vec3(iu*ir,io);vec3 _ro=c_bt(vec2(5.0,9.0),hx.as);vec3 ja=700.0*_ro;ki=vec3[6](iz*vec3(1700.0,1700.0,70.0),iz*vec3(420.0,420.0,11.0),vec3(iu*(2.1+((1.4*ir)/hx.al)),io*5.0)+ja,(iz*vec3(46.0,46.0,6.0))-ja,(iz*vec3(9.0,9.0,3.0))+ja.zxy,(iz*vec3(150.0,150.0,5.0))+ja.yzx);float _rp=c_bn(max(ix*850.0,iw.z*35.0));float _rq=c_bn(max(ix*210.0,iw.z*6.0));float _rr=c_bn(ix*23.0);float _rs=c_bn(ix*75.0);kj=float[6](_rp,_rq,1.0,_rr,1.0,_rs);bool loop_init_2=true;while(true){if(!loop_init_2){int _rt=kl;kl=_rt+1;}
loop_init_2=false;int _ru=kl;if(_ru<6){}else{break;}
{int _rv=kl;int _rw=kl;vec3 _rx=ki[_rw];float _ry=c_fy(_rx);int _rz=kl;float _sa=kj[_rz];kk[_rv]=_ry*_sa;}
}
float jb=1.0-hx.av.w;float jc=ir/ic;float jd=clamp(jc/jb,.0,1.0);float _sb=c_ct(iu*jd,hx.as);float jf=_sb*(1.0-_sb);float _sc=kk[2];float _sd=kk[3];float _se=kk[5];float jg=clamp((_sb+((.2*_sc)*jf))+((((.004*_sd)+(.0012*_se))/hx.al)*min(8.0*jf,1.0)),.0,1.0);float _sf=c_gf((hx.ao+hx.aq)-1u);float ji=clamp((jg*_sf)+((hx.an*io)*jg),.0,_sf);float jj=max(((.72*iw.x)*_sf)/(jb*ic),1e-6);float jk=max(hx.au.w,.02);float jl=max(ji-jj,.0);vec2 _sg=c_gt(hx,ji+jj,jk);vec2 _sh=c_gt(hx,jl,jk);vec2 jm=(_sg-_sh)/vec2((ji+jj)-jl);float _si=kk[2];float _sj=kk[4];float _sk=kk[3];float jn=(hx.ar*((1.0+(.24*_si))+(.1*_sj)))+(.005*_sk);float jo=(1.0-smoothstep((jn*.92)-jj,(jn*1.03)+jj,ji))*step(1e-5,hx.ar);km=mix(hx.at.xyz,hx.au.xyz,jo);vec3 _sl=km;float _sm=kk[3];km=_sl*mix(vec3(1.0),vec3(.56,.4,.27),clamp((hx.at.w*jm.x)*(1.35+(1.2*_sm)),.0,1.0));float _sn=kk[0];float _so=kk[1];float _sp=kj[0];float jp=mix(.5,smoothstep(-.14,.16,_sn+(.6*_so)),_sp);vec3 _sq=km;km=_sq*(1.0-(((.8*hx.aw.x)*jm.y)*jp));float _sr=c_hw(hx,iu,ir,io,iw.y,iw.z);vec3 _ss=km;km=_ss*mix(vec3(1.0),vec3(1.22,1.25,1.3),(hx.aw.y*_sr)*step(hx.aw.z,ji));vec3 _st=km;km=_st*mix(vec3(1.0),vec3(.55,.42,.33),.8*(1.0-smoothstep(hx.aw.z-(1.5*jj),hx.aw.z+(1.5*jj),ji)));vec3 _su=km;float _sv=kk[0];float _sw=kk[1];km=_su*((mix(1.1,1.0,iy)+(mix(.34,.2,iy)*_sv))+(mix(.22,.1,iy)*_sw));vec3 _sx=km;float _sy=kk[4];km=_sx*(vec3(1.0)+(vec3(.24,.34,.46)*_sy));bool loop_init_3=true;while(true){if(!loop_init_3){int _sz=kn;kn=_sz+1;}
loop_init_3=false;int _ta=kn;if(_ta<3){}else{break;}
{int _tb=kn;vec3 _tc=c_bt(vec2(float(_tb),21.0),hx.as);vec2 jr=_tc.xy;float _td=kk[3];float js=(6.2831855*jr.x)+((5.0*_td)*jd);vec2 jt=vec2(cos(js),sin(js));float ju=dot(iu,jt)*jd;float jv=(.26*jr.y)*jr.y;float jw=.0005*(1.0-clamp(ju/max(jv,.001),.0,1.0));float jx=abs((iu.x*jt.y)-(iu.y*jt.x))*ir;vec3 _te=km;km=_te*(1.0-(((.8*step(.0,ju))*clamp(((jw+(.5*ix))-jx)/ix,.0,1.0))*min(1.0,(2.0*jw)/ix)));}
}
float _tf=kk[0];float _tg=kk[5];float jy=(((jc-jb)/max(hx.av.w,.0001))+(.5*_tf))+(.7*_tg);float jz=iw.x/ic;float ka=jz/max(hx.av.w,.0001);float _th=kk[0];float _ti=kk[5];float _tj=kk[5];float _tk=kk[3];vec3 kb=mix(hx.av.xyz*((.86+(.6*_th))+(.5*_ti)),ie*((.62+(.7*_tj))+(.5*_tk)),smoothstep(.12-ka,.55+ka,jy));float kc=(1.0-smoothstep(.0,.0007+ix,abs(jc-jb)*hx.al))*min(1.0,.0007/ix);vec3 _tl=km;vec3 kd=mix(_tl,kb,smoothstep(jb-(.5*jz),jb+(.5*jz),jc))*(1.0-(.45*kc));float _tm=c_gf((hx.ao+hx.ap)-1u);float ke=_sf-_tm;float kf=_sf-(2.0*ke);float kg=clamp((ji-kf)/max(2.0*ke,1e-6),.0,1.0);vec3 kh=mix(hx.av.xyz,ie,smoothstep(.1,.7,kg))*(.55+(.45*smoothstep(.0,.2,kg)));return mix(kd,kh,smoothstep(.0,jj,ji-kf)*step(1e-6,ke));}
uint c_kt(float kp,float kq){return uint(kp)|(uint(kq)<<16u);}
Caj c_la(uint ku){vec4 _tn=c_gc(ku+12u);vec4 _to=c_gc(ku+16u);vec4 _tp=c_gc(ku+20u);vec4 _tq=c_gc(ku+24u);uint _tr=c_kt(_tq.y,_tq.z);return Caj(_tn.xyz,_tn.w,_to.xyz,_to.w,_tp.xy,_tp.z,_tp.w,_tq.x,_tr);}
vec4 c_ld(uint lb){vec4 _ts=c_gc(lb);return _ts;}
Cax c_ll(uint le){vec4 _tt=c_gc(le+4u);vec4 _tu=c_gc(le+8u);vec4 _tv=c_gc(le+24u);vec4 _tw=c_gc(le+28u);vec4 _tx=c_gc(le+32u);uint _ty=c_kt(_tv.w,_tw.x);vec4 _tz=c_gc(0u);vec4 _ua=c_gc(4u);vec4 _ub=c_gc(8u);vec4 _uc=c_gc(12u);return Cax(_tu.xyz,_tu.w,_tt.xyz,_tw.y,uint(_tw.z),uint(_tw.w),uint(_tx.x),_tx.y,_ty,_tz,_ua,_ub,_uc);}
Cbc c_mm(uint lm,vec3 ln,vec3 lo,vec3 lp,float lq,vec3 lr,float ls){Caj _ud=c_la(lm);vec4 _ue=c_ld(lm);Cax _uf=c_ll(lm);vec3 mc=_uf.am;mat2x3 _ug=c_ez(_ue.xyz);float me=(dot(_ue.xyz,ln)-_ue.w)/dot(mc,_ue.xyz);float mf=_ud.ag*max(me,.0);vec3 _uh=c_dm(_ud,mc,ln,me);vec2 _ui=c_fk(_ud,_ue.xyz,mc,_uh);vec2 _uj=c_eu(_ud,_ui,ls,max(length(lo*_ug),length(lp*_ug)));vec3 _uk=c_da(_ug*_uj,mc,mf);vec3 mj=cross(lo,lp)*((dot(cross(lo,lp),_ue.xyz)>.0)?1.0:-1.0);vec3 mk=normalize((lq>.96876)?mj:lr);vec3 ml=normalize((mk*(1.0+dot(_uk,mk)))-_uk);return Cbc(_uh,ml,lq,mf);}
vec3 c_nc(uint mn,Cbc mo,vec3 mp,vec3 mq,float mr,vec3 ms){Cax _ul=c_ll(mn);vec3 na=mo.ay-_ul.ak;float nb=length(na-(_ul.am*dot(na,_ul.am)))/max(mo.ba,.001);vec3 _um=c_da(mp,_ul.am,-(mo.bb));vec3 _un=c_da(mq,_ul.am,-(mo.bb));vec3 _uo=c_ko(_ul,mo.ay,mo.az,_um,_un,max(nb,.3*_ul.al),mr,ms);return _uo;}
mat4x4 tree_cut(vec3 nd,vec3 ne,vec3 nf,vec3 ng,vec3 nh,vec3 ni){uint np=uint(nd.x+.5);Cbc _up=c_mm(np,ne,ng,nh,nd.y,normalize(nf),clamp(nd.z,.0,1.0));vec3 _uq=c_nc(np,_up,ng,nh,.0,ni*step(.96876,nd.y));return mat4x4(vec4(_uq,c_bk),vec4(_up.az,.0),vec4(.0),vec4(.0));}`;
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
fn c_bt(bo:vec2f,bp:u32)->vec3f{var bs:vec3<u32>;bs=vec3<u32>(bitcast<vec2<u32>>(vec2<i32>(bo)),bp);let _nt=bs;bs=(_nt*1664525u)+vec3(1013904223u);let _nu=bs.x;let _nv=bs.y;let _nw=bs.z;bs.x=_nu+(_nv*_nw);let _nx=bs.y;let _ny=bs.z;let _nz=bs.x;bs.y=_nx+(_ny*_nz);let _oa=bs.z;let _ob=bs.x;let _oc=bs.y;bs.z=_oa+(_ob*_oc);let _od=bs;let _oe=bs;bs=_od^(_oe>>vec3(16u));let _of=bs.x;let _og=bs.y;let _oh=bs.z;bs.x=_of+(_og*_oh);let _oi=bs.y;let _oj=bs.z;let _ok=bs.x;bs.y=_oi+(_oj*_ok);let _ol=bs.z;let _om=bs.x;let _on=bs.y;bs.z=_ol+(_om*_on);let _oo=bs;return vec3f(_oo>>vec3(8u))/vec3(16777216f);}
fn c_cf(bu:vec2f,bv:u32)->f32{let by=floor(bu);let bz=bu-by;let ca=(bz*bz)*(vec2(3f)-(2f*bz));let _op=c_bt(by,bv);let cb=_op.x;let _ur=c_bt(by+vec2f(1f,0f),bv);let cc=_ur.x;let _us=c_bt(by+vec2f(0f,1f),bv);let cd=_us.x;let _ut=c_bt(by+vec2(1f),bv);let ce=_ut.x;return mix(mix(cb,cc,ca.x),mix(cd,ce,ca.x),ca.y)-.5f;}
fn c_ck(cg:u32)->vec2f{let _uu=c_bt(vec2f(1f,7f),cg);let cj=6.2831855f*_uu.x;return(c_bg*mix(.35f,1f,_uu.y))*vec2f(cos(cj),sin(cj));}
fn c_ct(cl:vec2f,cm:u32)->f32{let _ou=c_ck(cm);let cq=cl-_ou;let cr=dot(cq,_ou);let cs=1f-dot(_ou,_ou);return(cr+sqrt((cr*cr)+(dot(cq,cq)*cs)))/cs;}
fn c_da(cu:vec3f,cv:vec3f,cw:f32)->vec3f{return((cu*cos(cw))+(cross(cv,cu)*sin(cw)))+((cv*dot(cv,cu))*(1f-cos(cw)));}
fn c_dm(db:Caj,dc:vec3f,dd:vec3f,de:f32)->vec3f{let dj=dd-db.aa;let dk=dc*dot(dj,dc);let dl=max(de,0f);let _ov=c_da(dj-dk,dc,-(db.ag)*dl);return(db.aa+dk)+(_ov/vec3(1f+((db.ah*dl)*dl)));}
fn c_dr(dn:f32,do_:f32)->f32{return 1f-smoothstep(.3f,.7f,dn/do_);}
fn c_ej(ds:Caj,dt:vec2f,du:f32,dv:f32)->f32{var ei:f32=0f;let ea=vec2f(dot(dt,ds.ae),(dt.y*ds.ae.x)-(dt.x*ds.ae.y));let eb=ds.ab;if(ds.ac.x>0f){let ec=vec2f(mix(-1f,1f,du)*(eb+ds.ac.z),ds.af);let _uv=c_cf(((ea/vec2(eb))*2.3f)+vec2(5f),ds.ai);let ed=(length(ea-ec)/ds.ac.y)+(1.6f*_uv);let _uw=c_cf((ea/vec2(eb))*3.1f,ds.ai+9u);let ee=.35f+(1.3f*smoothstep(-.25f,.3f,_uw));let _ux=c_cf(vec2f(ed,5f+(9f*du)),ds.ai);let _uy=c_dr(dv,.3f*ds.ac.y);let _uz=c_cf(vec2f(ed*2.3f,6f+(9f*du)),ds.ai);let ef=_ux+((.5f*_uy)*_uz);let _va=c_bt(vec2f(floor(ed*.5f),7f+du),ds.ai);let _vb=c_cf((ea/vec2(eb))*2f,ds.ai+11u);let eh=(step(.82f,_va.x)*(1f-smoothstep(0f,.09f,abs(fract(ed*.5f)-.5f))))*smoothstep(-.1f,.2f,_vb);let _pd=ei;let _vc=c_dr(dv,.6f*ds.ac.y);let _vd=c_dr(dv,.3f*ds.ac.y);ei=_pd+((ds.ac.x*_vc)*((ee*ef)-((.6f*eh)*_vd)));let _pg=ei;let _ve=c_dr(dv,.0018f);let _vf=c_cf(ea*1100f,ds.ai+2u);ei=_pg+((((.22f*ee)*ds.ac.x)*_ve)*_vf);}
let _pj=ei;let _vg=c_dr(dv,.0028f);let _vh=c_cf(vec2f(ea.y*700f,ea.x*12f),ds.ai+3u);return _pj+((ds.ad*_vg)*_vh);}
fn c_eu(ek:Caj,el:vec2f,em:f32,en:f32)->vec2f{let es=max(.7f*en,.0003f);let _pm=c_ej(ek,el,em,en);let _vi=c_ej(ek,el+vec2f(es,0f),em,en);let _vj=c_ej(ek,el+vec2f(0f,es),em,en);return vec2f(_vi-_pm,_vj-_pm)/vec2(es);}
fn c_ez(ev:vec3f)->mat2x3f{let ex=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(ev.y)>.7f);let ey=normalize(cross(ex,ev));return mat2x3f(ey,cross(ev,ey));}
fn c_fk(fa:Caj,fb:vec3f,fc:vec3f,fd:vec3f)->vec2f{let fi=fd-fa.aa;let fj=fi-(fc*(dot(fi,fb)/dot(fc,fb)));let _pp=c_ez(fb);return fj*_pp;}
fn c_fo(fl:vec3f)->f32{var fn_:vec3<u32>;fn_=bitcast<vec3<u32>>(vec3<i32>(fl));let _vk=fn_;fn_=(_vk*1664525u)+vec3(1013904223u);let _vl=fn_.x;let _vm=fn_.y;let _vn=fn_.z;fn_.x=_vl+(_vm*_vn);let _vo=fn_.y;let _vp=fn_.z;let _vq=fn_.x;fn_.y=_vo+(_vp*_vq);let _vr=fn_.z;let _vs=fn_.x;let _vt=fn_.y;fn_.z=_vr+(_vs*_vt);let _vu=fn_;let _vv=fn_;fn_=_vu^(_vv>>vec3(16u));let _vw=fn_.x;let _vx=fn_.y;let _vy=fn_.z;fn_.x=_vw+(_vx*_vy);let _vz=fn_.x;return f32(_vz>>8u)/16777216f;}
fn c_fy(fp:vec3f)->f32{var fw:f32=0f;var fx:i32=0i;let fr=floor(fp);let fs=fp-fr;let ft=(fs*fs)*(vec3(3f)-(2f*fs));loop{let _qg=fx;if(_qg<8i){}else{break;}
{let _qh=fx;let _qi=fx;let _qj=fx;let fu=vec3f(f32(_qh&1i),f32((_qi>>1u)&1i),f32(_qj>>2u));let fv=mix(vec3(1f)-ft,ft,fu);let _ql=fw;let _qm=c_fo(fr+fu);fw=_ql+(((fv.x*fv.y)*fv.z)*_qm);}
continuing{let _qk=fx;fx=_qk+1i;}
}
let _qn=fw;return _qn-.5f;}
fn c_gc(fz:u32)->vec4f{let gb=fz/4u;let _wa=textureLoad(cut_rows,vec2<u32>(gb%c_bi,gb/c_bi),0i);return _wa;}
fn c_gf(gd:u32)->f32{let _qp=c_gc(gd);return _qp[(gd%4u)];}
fn c_gt(gg:Cax,gh:f32,gi:f32)->vec2f{var gq:u32=0u;var gr:u32;var gs:f32=0f;gr=gg.ap;loop{let _qq=gq;let _qr=gr;if(_qq<_qr){}else{break;}
{let _qs=gq;let _qt=gr;let gm=(_qs+_qt)>>1u;let _qu=c_gf(gg.ao+gm);if(_qu<=gh){gq=gm+1u;}else{gr=gm;}
}
}
let _qv=gq;if(_qv>0u){let _qw=gq;let _qx=c_gf((gg.ao+_qw)-1u);gs=_qx;}
let _qy=gq;if(_qy>=gg.ap){let _qz=gs;return _qz*vec2f(gi/3f,c_bh);}
let _ra=gq;let _rb=c_gf(gg.ao+_ra);let _rc=gs;let gn=max(_rb-_rc,.0000001f);let _rd=gs;let go=saturate((gh-_rd)/gn);let gp=max(go-(1f-gi),0f)/gi;let _re=gs;return(_re*vec2f(gi/3f,c_bh))+(gn*vec2f((((gi*gp)*gp)*gp)/3f,min(go,c_bh)));}
fn c_hw(gu:Cax,gv:vec2f,gw:f32,gx:f32,gy:f32,gz:f32)->f32{var hu:f32=0f;var hv:i32=0i;let hg=(atan2(gv.y,gv.x)/6.2831855f)+.5f;let hh=log2(max(gw,.0001f)/.0025f);loop{let _rf=hv;if(_rf<3i){}else{break;}
{let _rg=hv;let hi=floor(hh)-f32(_rg);let hj=3f*exp2(clamp(hi,2f,9f));let hk=hg*hj;let hl=floor(hk)+(hj*7f);let _wb=c_bt(vec2f(hl,3f),gu.as_);let hn=(gx/.03f)+(7f*_wb.x);let _wc=c_bt(vec2f(hl,floor(hn)),gu.as_+1u);let ho=_wc.x;let hp=.00012f+(.00016f*fract(ho*17f));let hq=((abs((fract(hk)-.25f)-(.5f*ho))*gw)*6.2831855f)/hj;let hr=saturate(((hp+(.5f*gy))-hq)/gy)*min(1f,(2f*hp)/gy);let hs=(.5f*abs(fract(hn)-.5f))*2f;let _wd=c_bn(gz/.03f);let ht=1f-(smoothstep(.38f,.5f,hs)*_wd);let _rl=hu;hu=max(_rl,((hr*ht)*smoothstep(0f,.35f,hh-hi))*step(.3f,fract(ho*29f)));}
continuing{let _rh=hv;hv=_rh+1i;}
}
let _rm=hu;return _rm;}
fn c_ko(hx:Cax,hy:vec3f,hz:vec3f,ia:vec3f,ib:vec3f,ic:f32,id:f32,ie:vec3f)->vec3f{var ki:array<vec3f,6>;var kj:array<f32,6>;var kk:array<f32,6>;var kl:i32=0i;var km:vec3f;var kn:i32=0i;let in=hy-hx.ak;let io=dot(in,hx.am);let ip=in-(hx.am*io);let iq=max(length(ip),.000001f);let ir=iq+(id*smoothstep(.85f,1f,iq/ic));let is=ip/vec3(iq);let _rn=c_ez(hx.am);let iu=is*_rn;let iv=cross(hx.am,is);let iw=max(vec3f(abs(dot(ia,is))+abs(dot(ib,is)),abs(dot(ia,iv))+abs(dot(ib,iv)),abs(dot(ia,hx.am))+abs(dot(ib,hx.am))),vec3(.000001f));let ix=max(iw.x,iw.y);let iy=abs(dot(hz,hx.am));let iz=vec3f(iu*ir,io);let _we=c_bt(vec2f(5f,9f),hx.as_);let ja=700f*_we;ki=array<vec3f,6>(iz*vec3f(1700f,1700f,70f),iz*vec3f(420f,420f,11f),vec3f(iu*(2.1f+((1.4f*ir)/hx.al)),io*5f)+ja,(iz*vec3f(46f,46f,6f))-ja,(iz*vec3f(9f,9f,3f))+ja.zxy,(iz*vec3f(150f,150f,5f))+ja.yzx);let _wf=c_bn(max(ix*850f,iw.z*35f));let _wg=c_bn(max(ix*210f,iw.z*6f));let _wh=c_bn(ix*23f);let _wi=c_bn(ix*75f);kj=array<f32,6>(_wf,_wg,1f,_wh,1f,_wi);loop{let _rt=kl;if(_rt<6i){}else{break;}
{let _ru=kl;let _rv=kl;let _wj=ki[_rv];let _wk=c_fy(_wj);let _rw=kl;let _wl=kj[_rw];kk[_ru]=_wk*_wl;}
continuing{let _rz=kl;kl=_rz+1i;}
}
let jb=1f-hx.av.w;let jc=ir/ic;let jd=saturate(jc/jb);let _wm=c_ct(iu*jd,hx.as_);let jf=_wm*(1f-_wm);let _sc=kk[2];let _sd=kk[3];let _se=kk[5];let jg=saturate((_wm+((.2f*_sc)*jf))+((((.004f*_sd)+(.0012f*_se))/hx.al)*min(8f*jf,1f)));let _sf=c_gf((hx.ao+hx.aq)-1u);let ji=clamp((jg*_sf)+((hx.an*io)*jg),0f,_sf);let jj=max(((.72f*iw.x)*_sf)/(jb*ic),.000001f);let jk=max(hx.au.w,.02f);let jl=max(ji-jj,0f);let _sg=c_gt(hx,ji+jj,jk);let _sh=c_gt(hx,jl,jk);let jm=(_sg-_sh)/vec2((ji+jj)-jl);let _si=kk[2];let _sj=kk[4];let _sk=kk[3];let jn=(hx.ar*((1f+(.24f*_si))+(.1f*_sj)))+(.005f*_sk);let jo=(1f-smoothstep((jn*.92f)-jj,(jn*1.03f)+jj,ji))*step(.00001f,hx.ar);km=mix(hx.at.xyz,hx.au.xyz,jo);let _sl=km;let _sm=kk[3];km=_sl*mix(vec3(1f),vec3f(.56f,.4f,.27f),saturate((hx.at.w*jm.x)*(1.35f+(1.2f*_sm))));let _sn=kk[0];let _so=kk[1];let _sp=kj[0];let jp=mix(.5f,smoothstep(-.14f,.16f,_sn+(.6f*_so)),_sp);let _sq=km;km=_sq*(1f-(((.8f*hx.aw.x)*jm.y)*jp));let _sr=c_hw(hx,iu,ir,io,iw.y,iw.z);let _ss=km;km=_ss*mix(vec3(1f),vec3f(1.22f,1.25f,1.3f),(hx.aw.y*_sr)*step(hx.aw.z,ji));let _st=km;km=_st*mix(vec3(1f),vec3f(.55f,.42f,.33f),.8f*(1f-smoothstep(hx.aw.z-(1.5f*jj),hx.aw.z+(1.5f*jj),ji)));let _su=km;let _sv=kk[0];let _sw=kk[1];km=_su*((mix(1.1f,1f,iy)+(mix(.34f,.2f,iy)*_sv))+(mix(.22f,.1f,iy)*_sw));let _sx=km;let _sy=kk[4];km=_sx*(vec3(1f)+(vec3f(.24f,.34f,.46f)*_sy));loop{let _sz=kn;if(_sz<3i){}else{break;}
{let _ta=kn;let _wn=c_bt(vec2f(f32(_ta),21f),hx.as_);let jr=_wn.xy;let _td=kk[3];let js=(6.2831855f*jr.x)+((5f*_td)*jd);let jt=vec2f(cos(js),sin(js));let ju=dot(iu,jt)*jd;let jv=(.26f*jr.y)*jr.y;let jw=.0005f*(1f-saturate(ju/max(jv,.001f)));let jx=abs((iu.x*jt.y)-(iu.y*jt.x))*ir;let _te=km;km=_te*(1f-(((.8f*step(0f,ju))*saturate(((jw+(.5f*ix))-jx)/ix))*min(1f,(2f*jw)/ix)));}
continuing{let _tb=kn;kn=_tb+1i;}
}
let _tf=kk[0];let _tg=kk[5];let jy=(((jc-jb)/max(hx.av.w,.0001f))+(.5f*_tf))+(.7f*_tg);let jz=iw.x/ic;let ka=jz/max(hx.av.w,.0001f);let _th=kk[0];let _ti=kk[5];let _tj=kk[5];let _tk=kk[3];let kb=mix(hx.av.xyz*((.86f+(.6f*_th))+(.5f*_ti)),ie*((.62f+(.7f*_tj))+(.5f*_tk)),smoothstep(.12f-ka,.55f+ka,jy));let kc=(1f-smoothstep(0f,.0007f+ix,abs(jc-jb)*hx.al))*min(1f,.0007f/ix);let _tl=km;let kd=mix(_tl,kb,smoothstep(jb-(.5f*jz),jb+(.5f*jz),jc))*(1f-(.45f*kc));let _tm=c_gf((hx.ao+hx.ap)-1u);let ke=_sf-_tm;let kf=_sf-(2f*ke);let kg=saturate((ji-kf)/max(2f*ke,.000001f));let kh=mix(hx.av.xyz,ie,smoothstep(.1f,.7f,kg))*(.55f+(.45f*smoothstep(0f,.2f,kg)));return mix(kd,kh,smoothstep(0f,jj,ji-kf)*step(.000001f,ke));}
fn c_kt(kp:f32,kq:f32)->u32{return u32(kp)|(u32(kq)<<16u);}
fn c_la(ku:u32)->Caj{let _tn=c_gc(ku+12u);let _to=c_gc(ku+16u);let _tp=c_gc(ku+20u);let _tq=c_gc(ku+24u);let _tr=c_kt(_tq.y,_tq.z);return Caj(_tn.xyz,_tn.w,_to.xyz,_to.w,_tp.xy,_tp.z,_tp.w,_tq.x,_tr);}
fn c_ld(lb:u32)->vec4f{let _ts=c_gc(lb);return _ts;}
fn c_ll(le:u32)->Cax{let _tt=c_gc(le+4u);let _tu=c_gc(le+8u);let _tv=c_gc(le+24u);let _tw=c_gc(le+28u);let _tx=c_gc(le+32u);let _ty=c_kt(_tv.w,_tw.x);let _tz=c_gc(0u);let _ua=c_gc(4u);let _ub=c_gc(8u);let _uc=c_gc(12u);return Cax(_tu.xyz,_tu.w,_tt.xyz,_tw.y,u32(_tw.z),u32(_tw.w),u32(_tx.x),_tx.y,_ty,_tz,_ua,_ub,_uc);}
fn c_mm(lm:u32,ln:vec3f,lo:vec3f,lp:vec3f,lq:f32,lr:vec3f,ls:f32)->Cbc{let _ud=c_la(lm);let _ue=c_ld(lm);let _uf=c_ll(lm);let mc=_uf.am;let _ug=c_ez(_ue.xyz);let me=(dot(_ue.xyz,ln)-_ue.w)/dot(mc,_ue.xyz);let mf=_ud.ag*max(me,0f);let _uh=c_dm(_ud,mc,ln,me);let _ui=c_fk(_ud,_ue.xyz,mc,_uh);let _uj=c_eu(_ud,_ui,ls,max(length(lo*_ug),length(lp*_ug)));let _uk=c_da(_ug*_uj,mc,mf);let mj=cross(lo,lp)*select(-1f,1f,dot(cross(lo,lp),_ue.xyz)>0f);let mk=normalize(select(lr,mj,lq>.96876f));let ml=normalize((mk*(1f+dot(_uk,mk)))-_uk);return Cbc(_uh,ml,lq,mf);}
fn c_nc(mn:u32,mo:Cbc,mp:vec3f,mq:vec3f,mr:f32,ms:vec3f)->vec3f{let _ul=c_ll(mn);let na=mo.ay-_ul.ak;let nb=length(na-(_ul.am*dot(na,_ul.am)))/max(mo.ba,.001f);let _um=c_da(mp,_ul.am,-(mo.bb));let _un=c_da(mq,_ul.am,-(mo.bb));let _wo=c_ko(_ul,mo.ay,mo.az,_um,_un,max(nb,.3f*_ul.al),mr,ms);return _wo;}
fn tree_cut(nd:vec3f,ne:vec3f,nf:vec3f,ng:vec3f,nh:vec3f,ni:vec3f)->mat4x4f{let np=u32(nd.x+.5f);let _wp=c_mm(np,ne,ng,nh,nd.y,normalize(nf),saturate(nd.z));let _wq=c_nc(np,_wp,ng,nh,0f,ni*step(.96876f,nd.y));return mat4x4f(vec4f(_wq,c_bk),vec4f(_wp.az,0f),vec4(0f),vec4(0f));}`;
