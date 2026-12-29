/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_cut.wgsl`):
 * change that, never this. */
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
