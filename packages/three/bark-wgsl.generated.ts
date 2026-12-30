/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const BARK: string = `struct Baf{aa:vec3f,
ab:vec3f,
ac:f32,
ad:f32,
ae:f32,
}
struct Bal{ag:f32,
ah:f32,
ai:f32,
aj:vec3f,
ak:vec3f,
}
struct Bbq{am:vec4f,
an:vec4f,
ao:vec4f,
ap:vec4f,
aq:vec4f,
ar:vec4f,
as_:vec4f,
at:vec4f,
au:vec4f,
av:vec4f,
aw:vec4f,
ax:vec4f,
ay:vec4f,
az:vec4f,
ba:vec4f,
bb:vec4f,
bc:vec4f,
bd:vec4f,
be:vec4f,
bf:vec4f,
bg:vec4f,
bh:vec4f,
bi:vec4<u32>,
bj:vec4f,
bk:vec4f,
bl:vec4f,
bm:vec4f,
bn:vec4f,
bo:vec4f,
bp:vec4f,
}
struct Bbw{br:vec3f,
bs:vec3f,
bt:vec3f,
bu:vec4f,
bv:vec3f,
}
struct Bch{bx:vec3f,
by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec2f,
cc:vec2f,
cd:vec4f,
ce:vec4f,
cf:vec4f,
cg:f32,
}
struct Bcm{ci:vec3f,
cj:f32,
ck:f32,
cl:vec4f,
}
struct Bcz{cn:Bcm,
co:vec3f,
cp:f32,
cq:f32,
cr:f32,
cs:f32,
ct:f32,
cu:f32,
cv:vec4f,
cw:f32,
cx:vec4f,
cy:f32,
}
struct Bdd{da:vec3f,
db:vec4f,
dc:f32,
}
struct Bdj{de:f32,
df:f32,
dg:f32,
dh:vec3f,
di:f32,
}
struct Bdq{dk:vec3f,
dl:vec3f,
dm:f32,
dn:f32,
do_:vec3f,
dp:vec3f,
}
const b_dr:f32=1040f;const b_ds:f32=-1048f;const b_dt:f32=.8f;const b_du:vec3f=vec3f(.86f,1f,.46f);const b_dv:bool=false;const b_dw:vec2<i32>=vec2<i32>(1i,0i);const b_dx:vec2<i32>=vec2<i32>(5i,5i);var<private>b_u:Bbq;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_eb(dy:vec2f)->f32{var ea:vec3f;ea=fract(vec3f(dy.x,dy.y,dy.x)*.1031f);let _bkc=ea;let _bkd=ea;let _bke=ea;ea=_bkc+vec3(dot(_bkd,_bke.yzx+vec3(33.33f)));let _bkf=ea.x;let _bkg=ea.y;let _bkh=ea.z;return fract((_bkf+_bkg)*_bkh);}
fn b_eg(ec:vec2f,ed:vec2<i32>)->vec2f{return vec2f(vec2<i32>(ec)+ed);}
fn b_em(eh:vec2f)->f32{let ej=floor(eh);let ek=fract(eh);let el=(ek*ek)*(vec2(3f)-(2f*ek));let _cjc=b_eg(ej,vec2<i32>(0i,0i));let _cjd=b_eb(_cjc);let _cje=b_eg(ej,vec2<i32>(1i,0i));let _cjf=b_eb(_cje);let _cjg=b_eg(ej,vec2<i32>(0i,1i));let _cjh=b_eb(_cjg);let _cji=b_eg(ej,vec2<i32>(1i,1i));let _cjj=b_eb(_cji);return mix(mix(_cjd,_cjf,el.x),mix(_cjh,_cjj,el.x),el.y);}
fn b_ep(en:f32)->f32{return 1f-smoothstep(.5f,1f,en);}
fn b_ev(eq:vec2f,er:vec2f)->f32{let _cjk=b_ep(max(er.x,er.y)*.5f);if(_cjk<=0f){return .5f;}
let _bkr=b_em(eq);return .5f+((_bkr-.5f)*_cjk);}
fn b_ez(ew:vec2f)->f32{let ey=smoothstep(.36f,.64f,ew.x*ew.x);return ey;}
fn b_ff(fa:f32,fb:f32)->f32{let fe=fa/max(fb,.0001f);return(smoothstep(0f,.0001f,fb)*smoothstep(1f,2.5f,fe))*(.67f+(.33f*smoothstep(2.5f,20f,fe)));}
fn b_fk(fg:f32,fh:f32)->f32{return fg*(1f+(2.5f*fh));}
fn b_ft(fl:f32,fm:f32,fn_:f32)->f32{let fr=smoothstep(.032f,.085f,fm)*smoothstep(.08f,.28f,fl);let fs=min(.003f+((.031f+(.021f*fr))*fn_),.055f);let _bks=b_ff(fl,fm);return(_bks*smoothstep(0f,.02f,fm))*fs;}
fn b_gk(fu:f32,fv:f32,fw:f32,fx:f32,fy:f32,fz:f32)->f32{let gg=clamp((fu-fw)/max(fx,.000001f),0f,1f);let gh=(gg*gg)*(3f-(2f*gg));if(fy>0f){let gi=clamp((max(fv,0f)-fy)/max(fz,.000001f),0f,1f);let gj=1f-((gi*gi)*(3f-(2f*gi)));return select(gj,gh*gj,fw>0f);}
return select(0f,gh,fw>0f);}
fn b_gp(gl:f32,gm:f32)->f32{return select(0f,1f-smoothstep(gm,max(2f*gm,.000001f),gl),gm>0f);}
fn b_gy(gq:f32,gr:f32)->f32{let gu=clamp(gr,0f,1f);let gv=max(gq,0f);let gw=max(.0066f,.45f*gv);let gx=max(.0066f*(.32f+(.75f*gu)),(.45f*gv)*(.04f+(1.03f*gu)));return gx/gw;}
fn b_he(gz:f32,ha:f32)->vec2f{let hd=clamp(gz*12f,.36f,1.44f);return vec2f(hd,(hd*1.3333334f)*((1f+ha)/4.44f));}
fn b_hh(hf:vec4f)->vec4f{return hf+(.38f*vec4f(0f,hf.x,0f,hf.z));}
fn b_hq(hi:vec4f)->vec4f{let hl=hi.xz;let hm=hi.yw;let hn=vec2f(.3f,2.1f);let ho=.02f*sin((8.377581f*(hm+(.31f*hl)))+hn);let hp=-.015f*sin((8.377581f*(hl-(.41f*hm)))+hn);return hi+vec4f(ho.x,hp.x,ho.y,hp.y);}
fn b_ht(hr:vec2f)->vec2f{return vec2f((.8f*hr.x)-(.6f*hr.y),(.6f*hr.x)+(.8f*hr.y));}
fn b_hw(hu:vec2f)->f32{return min(.48f/hu.y,1f);}
fn b_io(hx:vec2f,hy:f32,hz:f32,ia:vec2f)->vec4f{let if_=hx*hz;let ig=smoothstep(.08f,.28f,hz);let _cjl=b_ht(vec2f(dot(if_,vec2f(.62f,-.48f)),(hy*.58f)+11.3f));let _cjm=b_em(_cjl);let ih=_cjm-.5f;let _cjn=b_ht(vec2f(dot(if_,vec2f(-.44f,.66f))+7.1f,hy*.52f));let _cjo=b_em(_cjn);let ii=_cjo-.5f;let ij=vec2f(.24f*ih,.22f*ii)*ig;let _cjp=b_ht(vec2f(dot(if_,vec2f(5.1f,3.7f)),hy*2.3f));let _cjq=b_em(_cjp);let ik=_cjq-.5f;let il=((if_/vec2(ia.x))+vec2(.114f*ik))+vec2(ij.x);let _bkz=b_hw(ia);let im=(hy/ia.y)+(((.19f*ik)+ij.y)*_bkz);let in=.32f*(.36f/ia.x);let _cjr=b_hq(vec4f(il.x,im+(in*if_.y),il.y+.37f,(im-(in*if_.x))+.57f));return _cjr;}
fn b_jk(ip:vec2f,iq:f32,ir:f32,is:vec2f,it:f32)->vec4f{var jj:vec4f;let _blb=b_io(ip,iq,ir,is);jj=_blb;let iz=clamp(it,0f,1f)*smoothstep(.035f,.12f,ir);if(iz>.001f){let ja=ip*ir;let jb=dot(ja,vec2f(3.4f,-2.6f))+(iq*1.9f);let jc=dot(ja,vec2f(2.1f,3.1f))-(iq*1.35f);let jd=smoothstep(.28f,.92f,sin(jc)*sin((jb*.65f)+1.1f));let je=((.105f*iz)*jd)*cos(jb);let _blc=b_hw(is);let jf=(((-.072f*_blc)*iz)*jd)*sin(jc);let jg=dot(ja,vec2f(-2.8f,3.6f))+(iq*1.15f);let jh=smoothstep(.42f,.96f,cos(jg)*sin((iq*2.4f)-(jb*.4f)));let ji=((.068f*iz)*jh)*sin(jg);let _bld=jj;jj=_bld+vec4f(je+ji,jf,-(je+ji),jf);}
let _ble=jj;return _ble;}
fn b_kd(jl:vec2f,jm:vec2f)->vec3f{let jp=floor(jl);let jq=fract(jl);let _cjs=b_eg(jp,vec2<i32>(0i,0i));let _cjt=b_eb(_cjs);let _cju=b_eg(jp,vec2<i32>(1i,0i));let _cjv=b_eb(_cju);let _cjw=b_eg(jp,vec2<i32>(0i,1i));let _cjx=b_eb(_cjw);let _cjy=b_eg(jp,vec2<i32>(1i,1i));let _cjz=b_eb(_cjy);let jv=(jq*jq)*(vec2(3f)-(2f*jq));let jw=(6f*jq)*(vec2(1f)-jq);let jx=mix(vec2f(_cjt,_cjx),vec2f(_cjv,_cjz),jv.x);let jy=mix(jx.x,jx.y,jv.y);let jz=jw*vec2f(mix(_cjv-_cjt,_cjz-_cjx,jv.y),jx.y-jx.x);let ka=jm*jm;let kb=vec2(1f)/(vec2(1f)+(.13461539f*ka));let kc=vec2(1f)/(vec2(1f)+(.41666666f*ka));return vec3f(.5f+(((jy-.5f)*kb.x)*kb.y),(jz*kc)*kb.yx);}
fn b_la(ke:vec2f,kf:f32,kg:vec2f,kh:vec2f)->vec3f{var kz:vec3f;let km=kh/vec2(kf);let kn=km*vec2f(1.65f,.23f);let ko=kg*kn;let _cka=b_ep(.5f*max(ko.x,ko.y));if(_cka<=0f){return vec3(0f);}
let _blo=b_kd(ke*kn,ko);kz=_cka*vec3f(_blo.x-.5f,_blo.y,.14f*_blo.z);let kr=kg*(2.7f*km);let _ckb=b_ep(.5f*max(kr.x,kr.y));if(_ckb>0f){let _ckc=b_kd(ke*(2.7f*km),kr);let _blr=kz;kz=_blr+(_ckb*vec3f(.21f-smoothstep(.62f,.92f,_ckc.x),-.55f*_ckc.yz));let ku=km*vec2f(13f,4f);let kv=kg*ku;let _bls=b_ep(max(kv.x,kv.y));if(_bls>0f){let kx=(ke*ku)+vec2f(1.8f*_ckc.x,_blo.x);let _blt=b_kd(kx,kv);let _blu=kz;kz=_blu+(_bls*vec3f(1.8f*(_blt.x-.5f),_blt.y,.31f*_blt.z));}
}
let _blv=kz;return _blv;}
fn b_mg(lb:vec2f,lc:vec2f,ld:f32,le:f32,lf:f32,lg:vec2f)->vec3f{var mf:vec3f=vec3(0f);let ln=le*(1f-(.92f*lf));let lo=lg/vec2f(.36f,.48f);let lp=mix(vec2f(42f,290f),vec2f(225f,38f),ln)*lo;let lq=lc*lp;let _ckd=b_ep(.85f*max(lq.x,lq.y));if(_ckd>0f){let _blx=b_kd(lb*lp,lq);let _cke=b_ep(1.6f*max(lq.x,lq.y));let lu=_blx.x-.5f;let lv=mix(lu,(.19f-abs(lu))*1.4f,.55f*_cke);let lw=mix(1f,1.35f*clamp(-(lu)*6f,-1f,1f),.45f*_cke);let _blz=mf;mf=_blz+(_ckd*vec3f(lv,(_blx.y*lw)*mix(.3f,.82f,ln),(_blx.z*lw)*mix(.72f,.26f,ln)));}
let lx=mix(vec2f(175f,620f),vec2f(620f,230f),ln)*lo;let ly=lc*lx;let _ckf=b_ep(.95f*max(ly.x,ly.y));let lz=_ckf*(1f-smoothstep(.00035f,.0014f,ld));if(lz>0f){let _ckg=b_kd((lb*lx)+vec2f(7.3f,13.1f),ly);let _bmc=mf;mf=_bmc+(lz*vec3f(2.15f*(_ckg.x-.5f),1.15f*_ckg.y,.82f*_ckg.z));}
let mb=mix(vec2f(460f,1420f),vec2f(1480f,520f),ln)*lo;let mc=lc*mb;let _ckh=b_ep(.95f*max(mc.x,mc.y));let md=_ckh*(1f-smoothstep(.00018f,.00072f,ld));if(md>0f){let _cki=b_kd((lb*mb)+vec2f(-19.4f,27.8f),mc);let _bmf=mf;mf=_bmf+(md*vec3f(1.95f*(_cki.x-.5f),_cki.y*mix(.55f,1.32f,ln),_cki.z*mix(1.2f,.48f,ln)));}
let _bmg=mf;return _bmg;}
fn b_mv(mh:vec3f,mi:vec3f,mj:vec3f,mk:f32)->f32{let mp=saturate(dot(mh,mj));let mq=saturate(dot(mh,mi));let mr=max(0f,dot(mi,mj)-(mp*mq));let ms=(.36f*mk)*mk;let mt=1f-((.5f*ms)/(ms+.33f));let mu=(.45f*ms)/(ms+.09f);return mt+((mu*mr)/max(.22f,max(mp,mq)));}
fn b_nc(mw:f32,mx:f32)->f32{let na=1f/max(mw,.18f);let nb=max(1f-(mx*mx),.0001f);return((2f+na)*pow(nb,.5f*na))/6.2831855f;}
fn b_oh(nd:vec2f,ne:vec2f,nf:f32,ng:vec2f)->vec3f{let nl=vec2f(11f,14f)*(ng/vec2f(.36f,.48f));let nm=max(ne.x*nl.x,ne.y*nl.y);let _ckj=b_ep(nm*1.15f);if(_ckj<=0f){return vec3f(.038f,0f,0f);}
let np=nd*nl;let nq=floor(np);let _ckk=b_eb(nq+vec2f(89.2f,23.4f));let nr=smoothstep(.68f,.82f,_ckk);if(nr<=0f){return vec3f(mix(.038f,0f,_ckj),0f,0f);}
let _ckl=b_eb(nq+vec2f(17.3f,41.9f));let _ckm=b_eb(nq+vec2f(53.1f,11.7f));let nu=((np-nq)-vec2(.5f))-(.16f*(vec2f(_ckl,_ckm)-vec2(.5f)));let nv=dot(nu,nu);if(nv>.17f){return vec3f(mix(.038f,0f,_ckj),0f,0f);}
let nw=sqrt(nv);let nx=atan2(nu.y,nu.x);let ny=_ckl*6.2831855f;let nz=((1f+(.18f*cos((5f*nx)+ny)))+(.12f*sin((9f*nx)-ny)))+(.1f*clamp(nf,-.5f,.5f));let oa=(.16f+(.13f*_ckm))*nz;let ob=max(nm*.95f,oa*.22f);let oc=1f-smoothstep(oa-ob,oa+(.4f*ob),nw);let od=smoothstep(oa*.55f,oa*.88f,nw)*oc;let oe=oc*((.72f+(.35f*od))+(.22f*clamp(nf,-.4f,.4f)));let of_=nu/vec2(max(nw,.02f));let og=((od*(1f-smoothstep(oa*.84f,oa+(.35f*ob),nw)))*nr)*_ckj;return vec3f(mix(.038f,saturate(oe)*nr,_ckj),of_.x*og,of_.y*og);}
fn b_pa(oi:vec4f,oj:f32,ok:vec4f,ol:f32,om:vec2f,on:vec2f,oo:f32)->vec3f{var oz:vec3f=vec3(0f);let _ckn=b_em(vec2f(dot(on,vec2f(.72f,-.54f)),(oo*.65f)+4.3f));let _cko=b_em(vec2f(dot(on,vec2f(-.48f,.86f))+13.7f,oo*1.35f));let oy=smoothstep(.32f,.78f,(.65f*_ckn)+(.35f*_cko));if(oy<=.005f){return vec3(0f);}
if(oj<1f){let _bmn=b_oh(oi.xy,ok.xy,ol,om);oz=_bmn;}
if(oj>0f){let _bmo=oz;let _bmp=b_oh(oi.zw,ok.zw,ol,om);oz=mix(_bmo,_bmp,oj);}
let _bmq=oz;return _bmq*oy;}
fn b_rf(pb:f32,pc:f32,pd:f32,pe:f32,pf:f32,pg:f32,ph:f32,pi:f32,pj:f32,pk:f32,pl:f32,pm:vec2f,pn:f32,po:vec2f)->Baf{var rc:bool;var rd:bool;var re:bool;let qd=clamp(pl,0f,1f);let qe=smoothstep(-.42f,.65f,-(pe));let qf=(smoothstep(.1f,.82f,pe)*smoothstep(.45f,2.8f,pb))*pj;let qg=smoothstep(.12f,.7f,pd);let qh=smoothstep(.018f,.095f,pc);let qi=qh*(1f-smoothstep(.2f,(2.6f+pc)+(1.5f*qd),pb));if(qi<=0f){rc=pi<=.001f;}else{rc=false;}
let _bmr=rc;if _bmr{rd=pb>.36f;}else{rd=false;}
let _bms=rd;if _bms{re=qf<=.01f;}else{re=false;}
let _bmt=re;if _bmt{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let qj=vec2f(dot(pm,vec2f(.76f,-.65f)),pn)*4.4f;let _ckp=b_ev(qj,po*4.4f);let ql=vec2f(dot(pm,vec2f(-.55f,.83f))+3.7f,pn)*14f;let _ckq=b_ev(ql,po*14f);let _ckr=b_ev(vec2f(dot(pm,vec2f(.82f,.57f))*12f,pn*1.15f),vec2f(po.x*12f,po.y*1.15f));let qo=clamp(((.46f*qe)+(.86f*qg))+(.8f*qd),0f,1f);let qp=((((_ckp+(.24f*(_ckq-.5f)))+(.34f*pg))+(.32f*(1f-ph)))+(.2f*pk))+(.42f*qd);let qq=smoothstep(.32f,.78f,qp);let qr=clamp((((qi*qo)*pj)*qq)*(((.44f+(.38f*(1f-pf)))+(.36f*qg))+(.48f*qd)),0f,.84f);let qs=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_ckp)+(.3f*_ckq))+(.25f*qg),0f,1f));let qt=smoothstep(.26f,.84f,_ckr)*smoothstep(.02f,.14f,pc);let qu=clamp((((.62f*pi)*(.5f+(.5f*_ckr)))+((((qi*(1f-ph))*.28f)*qt)*(.55f+(.45f*qe))))+((((qh*qe)*.14f)*qt)*(1f-smoothstep(1.2f,6f,pb))),0f,.56f);let qv=(.23f+(.12f*_ckp))+(.16f*qd);let qw=smoothstep(.015f,.085f,pc)*(1f-smoothstep(.01f,qv,pb));let qx=(smoothstep(.01f,.1f,pc)*(1f-smoothstep(.12f,(.85f+pc)+(.5f*qd),pb)))*saturate(((.65f+pg)+(1f-pf))+(.45f*qd));let qy=clamp(max(qx,max(.76f*qw,.52f*qu)),0f,1f);let qz=vec3(1f)+((qf*((.09f*smoothstep(.35f,.85f,_ckp))*(1f-pg)))*vec3f(1.05f,1f,.92f));let ra=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qw);let rb=vec3(1f-(.4f*qu));return Baf((qz*ra)*rb,qs,qr,qy,qu);}
fn b_rk(rg:f32,rh:f32)->f32{return 1f-pow(1f-rg,(4f*rh)*rh);}
fn b_sp(rl:vec3f,rm:f32,rn:f32,ro:f32,rp:f32,rq:f32,rr:f32,rs:vec4f,rt:f32)->vec4f{var sn:vec3f;var so:f32;sn=rl;so=rr;if(rq>0f){let sd=saturate(-2.4f*rm)*rq;let se=saturate(2.8f*rm)*rq;let sf=dot(rl,vec3f(.3f,.6f,.1f));let sg=(sd*smoothstep(.94f,.3f,rn))*rp;let sh=vec3f(.3f,.135f,.055f)*clamp((sf*3.4f)+.26f,.3f,1.45f);let _bmx=sn;sn=mix(_bmx,sh,.54f*sg);let si=clamp(rs.w,0f,1f);let sj=1f-(.55f*clamp(rt,0f,1f));let sk=clamp(((si*sg)*sj)*1.15f,0f,.92f);let _bmy=sn;sn=mix(_bmy,rs.xyz,sk);let _bmz=so;let _bna=so;so=mix(_bmz,clamp(_bna-.22f,.54f,.8f),.78f*sk);let _bnb=sn;sn=_bnb*(vec3(1f)-(sd*vec3f(.11f,.2f,.28f)));let sl=1f+(.45f*clamp(rt,0f,1f));let sm=(vec3(sf*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _bnc=sn;sn=mix(_bnc,sm,clamp((.28f*sl)*se,0f,.52f));let _bnd=so;so=mix(_bnd,clamp(.9f+(.06f*clamp(rt,0f,1f)),.9f,.97f),se);let _bne=sn;sn=_bne*(1f+((rq*rp)*clamp(.2f*ro,-.18f,.22f)));}
let _bnf=sn;let _bng=so;return vec4f(_bnf,_bng);}
fn b_tk(sq:f32,sr:f32,ss:f32,st:f32,su:f32,sv:f32,sw:f32,sx:f32,sy:f32)->f32{let ti=saturate(-1.85f*sq);let tj=st+(su*(((ti*(.5f+(.5f*sv)))-(1.4f*sq))+(.36f*ss)));return saturate((mix(tj,sr,sw)+((.55f*su)*sx))-(.28f*sy));}
fn b_tt(tl:f32,tm:f32,tn:f32,to:f32)->f32{let _bnh=b_ft(tl,tm,tn);return(1.8f*to)*_bnh;}
fn b_tw(tu:f32)->f32{return smoothstep(.14f,.24f,tu);}
fn b_ue(tx:f32,ty:f32,tz:f32)->f32{var ud:f32;let _bni=b_tw(tz);ud=_bni;let _bnj=ud;return(_bnj*smoothstep(.025f,.065f,tx))*smoothstep(.005f,.01f,ty);}
fn b_uh(uf:f32)->f32{return max(4f*uf,.005f);}
fn b_uo(ui:f32,uj:vec2f,uk:f32)->f32{return log2(max(((.75f*ui)*uk)/min(uj.x,uj.y),1f));}
fn b_ut(up:f32,uq:f32)->f32{return up/max(.0066f,.45f*uq);}
fn b_vl(uu:f32,uv:f32,uw:f32,ux:f32,uy:f32,uz:f32,va:f32)->f32{let vi=min(uy,.085f)*smoothstep(.015f,.11f,ux);let vj=smoothstep(.6f,2f,uv/max(uw,.000001f));let vk=mix(1f-smoothstep(3.5f,8f,uu),vj,va);let _cks=b_ep(uw/max(.0001f,.84f*vi));return(vk*_cks)*smoothstep(.32f,.88f,uz);}
fn b_vu(vm:f32,vn:f32,vo:f32,vp:f32)->f32{return mix(vo,vp,vm/max(vm-vn,.000001f));}
fn b_we(vv:f32,vw:f32,vx:f32,vy:f32)->f32{let wd=(vv-vw)-(vx*vy);return smoothstep(.025f,.12f+(vx*.13f),wd);}
fn b_wo(wf:f32,wg:f32,wh:f32,wi:f32)->f32{let wn=((wf*wg)*smoothstep(0f,.22f,wh))*wi;return 1f-(.72f*wn);}
fn b_wt(wp:vec3f)->vec2f{var ws:u32;let wr=bitcast<vec3<u32>>(vec3<i32>(wp));ws=(((wr.x*2654435769u)+(wr.y*2246822507u))+(wr.z*3266489909u))+1757159915u;let _bnl=ws;let _bnm=ws;ws=(_bnl^(_bnm>>16u))*2146121005u;let _bnn=ws;let _bno=ws;ws=(_bnn^(_bno>>15u))*2221713035u;let _bnp=ws;let _bnq=ws;ws=_bnp^(_bnq>>16u);let _bnr=ws;let _bns=ws;return vec2f(f32(_bnr&4095u),f32(_bns>>20u))/vec2(4096f);}
fn b_ww(wu:vec2f)->f32{return fract((wu.x*91.6875f)+(wu.y*13.875f));}
fn b_xv(wx:vec3f,wy:vec3f,wz:bool)->Bal{var xk:f32=4096f;var xl:f32=4096f;var xm:vec3f=vec3(0f);var xn:vec3f=vec3(0f);var xo:f32=0f;var xp:i32=-1i;var xq:i32;var xr:i32;var xs:vec3f;var xt:f32;var xu:f32;let xd=vec3<i32>(floor(wx));loop{let _bnt=xp;if(_bnt<=1i){}else{break;}
{xq=-1i;loop{let _bnv=xq;if(_bnv<=1i){}else{break;}
{xr=-1i;loop{let _bnx=xr;if(_bnx<=1i){}else{break;}
{let _bny=xr;let _bnw=xq;let _bnu=xp;let xe=vec3f(xd+vec3<i32>(_bny,_bnw,_bnu));xs=vec3f();xt=f32();xu=f32();if wz{let _boc=b_wt(xe);xs=vec3f(_boc,fract((_boc.x*43.6875f)+(_boc.y*71.3125f)));xt=mix(.72f,1.28f,fract((_boc.x*17.3125f)+(_boc.y*31.125f)));let _bod=b_ww(_boc);xu=_bod;}else{let _ckt=b_eb(xe.xy+(vec2f(37f,17f)*xe.z));let _cku=b_eb((xe.xy+(vec2f(11f,29f)*xe.z))+vec2f(53.1f,91.7f));xs=vec3f(_ckt,_cku,fract((_ckt*43.7f)+(_cku*71.3f)));xt=mix(.72f,1.28f,fract((_ckt*17.3f)+(_cku*31.1f)));xu=fract((_ckt*91.7f)+(_cku*13.9f));}
let _bog=xs;let xi=(((xe+vec3(.15f))+(.7f*_bog))-wx)*wy;let _boh=xt;let _boi=xt;let xj=dot(xi,xi)/(_boh*_boi);let _boj=xk;if(xj<_boj){let _bok=xk;xl=_bok;let _bol=xm;xn=_bol;xk=xj;xm=xi;let _bom=xu;xo=_bom;}else{let _bon=xl;if(xj<_bon){xl=xj;xn=xi;}
}
}
continuing{let _bnz=xr;xr=_bnz+1i;}
}
}
continuing{let _boa=xq;xq=_boa+1i;}
}
}
continuing{let _bob=xp;xp=_bob+1i;}
}
let _boo=xl;let _bop=xk;let _boq=xn;let _bor=xm;let _bos=xo;let _bot=xm.z;let _bou=xn;let _bov=xm;let _bow=xn;return Bal((.5f*(sqrt(_boo)-sqrt(_bop)))/max(length(_boq-_bor),.001f),_bos,_bot/max(wy.z,.001f),_bou,_bov-_bow);}
fn b_ya(xw:f32,xx:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xw))*(1f-smoothstep(0f,.35f,xx)));}
fn b_yf(yb:f32,yc:f32)->f32{return smoothstep(.012f,.032f,yb)*(1f-(.8f*yc));}
fn b_yh()->f32{let _box=b_u.az.z;let _boy=b_u.az.y;let _boz=b_u.az.x;let yg=(_box*smoothstep(0f,.001f,_boy))*smoothstep(0f,1f,_boz);let _bpa=b_u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(yg+_bpa));}
fn b_yw(yi:vec3f,yj:vec3f,yk:f32,yl:f32,ym:f32,yn:f32)->Bch{let yu=normalize(yj.yz);let _bpb=b_he(yl,ym);let _bpc=b_jk(yu,yj.x,yk,_bpb,yn);let _ckv=dpdx(yi);let _ckw=dpdy(yi);let _ckx=dpdx(yj);let _cky=dpdy(yj);let _ckz=dpdx(yu);let _cla=dpdy(yu);let _clb=dpdx(_bpc);let _clc=dpdy(_bpc);return Bch(_ckv,_ckw,_ckx,_cky,_ckz,_cla,_bpc,_clb,_clc,ym);}
fn b_zb(yx:f32,yy:f32)->f32{let _bpl=b_u.aw.x;let _bpm=b_u.aw.y;let _bpn=b_u.aw.z;let _bpo=b_u.aw.w;let _bpp=b_gk(yx,yy,_bpl,_bpm,_bpn,_bpo);return _bpp;}
fn b_zf(zc:f32)->f32{var ze:bool;let _bpq=b_u.an.w;let _bpr=b_u.an.w;let _bps=b_u.av.w;let _bpt=b_u.aw.x;if!(_bpt>0f){let _bpu=b_u.aw.z;ze=_bpu>0f;}else{ze=true;}
let _bpv=ze;return select(_bpq,mix(_bpr,_bps,zc),_bpv);}
fn b_zi(zg:f32)->f32{return smoothstep(.004f,.015f,zg);}
fn b_zn(zj:f32,zk:f32)->f32{let _bpw=b_u.an.x;let _bpx=b_yh();let _bpy=b_ue(zj,_bpw,zk*_bpx);return _bpy;}
fn b_zo()->f32{let _bpz=b_u.bc.x;let _bqa=b_u.bc.z;let _bqb=b_u.bc.w;return(.2f*smoothstep(0f,.01f,_bpz))*(_bqa+_bqb);}
fn b_zv(zp:f32,zq:f32,zr:f32)->f32{let _bqc=b_u.bf.w;let _bqd=b_fk(zp,_bqc);let _bqe=b_u.an.x;let _bqf=b_u.ao.z;let _bqg=b_zo();let _cld=b_tt(_bqd,_bqe,zq,_bqf*(1f+(_bqg*(1f-zr))));return _cld;}
fn b_zz(zw:f32)->f32{var zy:f32=0f;let _bqi=zy;return _bqi;}
fn b_aai(aaa:f32,aab:f32,aac:f32,aad:f32)->vec2f{return vec2f(mix(aaa,aab,aac),aac);}
fn b_aau(aaj:vec4f,aak:f32,aal:i32,aam:f32)->f32{var aat:f32=0f;let _bqj=b_hh(aaj);if(aak<1f){let _cle=textureSampleLevel(bark_atlas_a,bark_repeat,_bqj.xy,aam);aat=_cle.z;}
if(aak>0f){let _clf=textureSampleLevel(bark_atlas_a,bark_repeat,_bqj.zw,aam);let aas=_clf.z;let _bqm=aat;let _bqn=b_aai(_bqm,aas,aak,aaj.y);aat=_bqn.x;}
let _bqo=aat;return _bqo-.5019608f;}
fn b_abn(aav:vec4f,aaw:vec4f,aax:f32,aay:i32,aaz:f32,aba:f32)->f32{var abk:f32;var abl:f32=0f;var abm:i32=1i;let _bqp=b_aau(aav,aax,aay,aaz);abk=.49803922f-_bqp;loop{let _bqr=abl;if(_bqr<1f){}else{break;}
{let _bqq=abm;let abi=min(1f,f32(_bqq)*aba);let _bqt=b_aau(aav-(abi*aaw),aax,aay,aaz);let abj=(.49803922f-abi)-_bqt;if(abj<=0f){let _bqu=abk;let _bqv=abl;let _bqw=b_vu(_bqu,abj,_bqv,abi);abl=_bqw;break;}
abk=abj;abl=abi;}
continuing{let _bqs=abm;abm=_bqs+1i;}
}
let _bqx=abl;return _bqx;}
fn b_ach(abo:vec4f,abp:vec4f,abq:f32,abr:i32,abs_:f32,abt:f32,abu:f32)->f32{var acf:f32=0f;var acg:i32=1i;let acc=.49803922f-abt;loop{let _bqy=acg;if(_bqy<=3i){}else{break;}
{let _bqz=acg;let _bra=acg;let acd=.075f*f32(_bqz*_bra);let _brc=b_aau(abo+(acd*abp),abq,abr,abs_);let _brd=acf;let _bre=b_we(_brc,acc,acd,abu);acf=max(_brd,_bre);}
continuing{let _brb=acg;acg=_brb+1i;}
}
let _brf=acf;return _brf;}
fn b_aev(aci:vec3f,acj:f32,ack:vec3f,acl:vec3f,acm:vec2f,acn:f32,aco:f32,acp:f32,acq:f32,acr:i32,acs:f32,act:Bch)->Bdd{var aes:f32=0f;var aet:f32=0f;var aeu:bool;let adg=act.bx;let adh=act.by;let adi=normalize(aci.yz);let adj=act.cd;let adk=act.ce;let adl=act.cf;let _brg=b_u.bg;let adm=_brg.xyz-ack;let adn=normalize(adm);let ado=dot(adn,acl);let adp=max(acm.x,acm.y);let adq=length(adm);let _brh=b_ue(acj,acq,aco);let _bri=b_tw(aco);let _brj=b_vl(adq,acn,adp,acj,acq,ado,_bri);let ads=(1f-(_brh*(1f-acp)))*_brj;let _clg=b_ep(adp/max(.84f*acq,.0001f));let adt=mix(ads,_clg,_brh);if((acn*max(ads,adt))<=0f){return Bdd(aci,adj,1f);}
let adu=cross(adh,acl);let adv=cross(acl,adg);let adw=dot(adg,adu);let adx=sign(adw)/max(abs(adw),.0000000001f);let ady=vec2f(dot(adn,adu),dot(adn,adv))*((adx*acn)/max(ado,.38f));let adz=((adk*ady.x)+(adl*ady.y))*ads;let _brl=b_ez(adi);let aeb=1f-smoothstep(2.8f,4.5f,adq);let _brm=b_he(acq,act.cg);let _clh=textureDimensions(bark_atlas_a,0i);let aed=max(acm.x/_brm.x,acm.y/_brm.y)*f32(_clh.x);let aee=log2(max(max(1f,acn/.006f),4f*adq));let aef=log2(max(1f,2f*adq));let aeg=max(mix(aee,aef,aeb),log2(max(1f,aed)));let aeh=mix(8f,12f,smoothstep(.012f,.042f,acn));let aei=mix(4f,aeh,aeb);let aej=1f/aei;if(ads>0f){let _cli=b_abn(adj+(.49803922f*adz),adz,_brl,acr,aeg,aej);aes=_cli;}else{let _bro=b_aau(adj,_brl,acr,aeg);aes=.49803922f-_bro;}
let _brp=aes;let ael=select(0f,_brp-.49803922f,ads>0f);let aem=adj-(ael*adz);let _brq=b_u.bh;let aen=_brq.xyz;let aeo=dot(acl,aen);if(aeo>0f){aeu=acs>0f;}else{aeu=false;}
let _brr=aeu;if _brr{let aep=vec2f(dot(aen,adu),dot(aen,adv))*(adx*acn);let aeq=(adk*aep.x)+(adl*aep.y);let _brs=aes;let _brt=b_ach(aem,aeq,_brl,acr,aeg,_brs,aeo);aet=_brt;}
let aer=aci-(((act.bz*ady.x)+(act.ca*ady.y))*(ael*ads));let _bru=aet;let _brv=b_wo(acs,adt,aeo,_bru);return Bdd(aer,aem,_brv);}
fn b_afa(aew:f32)->f32{let aey=1.1f*aew;if(aey<.1f){return(5f*aey)*aey;}
let aez=max(aey-1f,0f);return(aey-.05f)-((5f*aez)*aez);}
fn b_aff(afb:f32,afc:f32)->f32{return clamp(((1.1f*afb)-afc)/.1f,0f,1f);}
fn b_afj(afg:f32)->f32{let afi=clamp(afg,0f,1f);return(((afi*afi)*afi)*(1f-(.5f*afi)))+max(afg-1f,0f);}
fn b_afv(afk:f32,afl:f32,afm:f32)->f32{let afq=max(afm,.001f);if(afl<.001f){return smoothstep(-1f-afq,-1f+afq,afk)*(1f-smoothstep(1f-afq,1f+afq,afk));}
let afr=afk+(.5f*afl);let afs=afk-(.5f*afl);let _clj=b_afj(((afr+1f)+afq)/(2f*afq));let _clk=b_afj(((afs+1f)+afq)/(2f*afq));let aft=_clj-_clk;let _cll=b_afj(((afr-1f)+afq)/(2f*afq));let _clm=b_afj(((afs-1f)+afq)/(2f*afq));let afu=_cll-_clm;return((2f*afq)*(aft-afu))/afl;}
fn b_ahv(afw:vec2f,afx:f32,afy:f32,afz:vec2f,aga:vec4f,agb:vec2<i32>)->vec2f{var ahr:vec2f=vec2(1f);var ahs:i32;var aht:i32;var ahu:i32;let agi=.5f*aga.y;let agj=.06f*aga.y;let agk=agi/.8f;let agl=max(1f/max(aga.x,.001f),agj/.3f);let _cln=b_afa(.8f);let agn=((((_cln*.406f)*5.3333335f)*.8f)*.8f)*(agj/agl);let ago=vec2(1f-exp(-(agn)));let _clo=b_ep(max(afz.x/min(.5f*afy,aga.y),afz.y/agl));if(_clo<=0f){return ago;}
let agq=vec3f((afw*afy)/vec2(agk),afx/agl);let agr=vec3<i32>(floor(agq));let ags=vec2f(-(afw.y),afw.x);let agt=min(i32(ceil(((.5f*afz.x)/agk)+.8f)),agb.x);let agu=fract(agq.z);let agv=(((.5f*afz.y)/agl)+.15f)+((1.15f*agj)/agl);let agw=vec2<i32>(max(i32(ceil((agu-agv)-.5f)),-(agb.y)),min(i32(floor((agu+agv)-.5f)),agb.y));if(agw.x>agw.y){return ago*(1f-_clo);}
let agx=afy/agk;ahs=-(agt);loop{let _bsc=ahs;if(_bsc<=agt){}else{break;}
{aht=-(agt);loop{let _bse=aht;if(_bse<=agt){}else{break;}
{let _bsf=aht;let _bsd=ahs;let agy=vec2f(agr.xy+vec2<i32>(_bsf,_bsd));if(abs(length(agy+vec2(.5f))-agx)>1.5f){continue;}
ahu=agw.x;loop{let _bsi=ahu;if(_bsi<=agw.y){}else{break;}
{let _bsj=ahu;let agz=vec3f(agy,f32(agr.z+_bsj));let _clp=b_eb((agz.xy+(vec2f(29f,13f)*agz.z))+vec2f(3.1f,47.9f));let _clq=b_eb((agz.xy+(vec2f(17f,37f)*agz.z))+vec2f(71.3f,23.7f));let _clr=b_aff(.8f,fract((_clp*91.7f)+(_clq*13.9f)));if(_clr<=0f){continue;}
let ahd=agz+vec3f(_clp,_clq,.5f+(.3f*(fract((_clp*43.7f)+(_clq*71.3f))-.5f)));let ahe=(ahd-agq)*vec3f(agk,agk,agl);let ahf=mix(.4f,1f,fract((_clp*17.3f)+(_clq*31.1f)));let ahg=dot(ahe.xy,afw)/(agi*ahf);let ahh=sqrt(max(1f-(ahg*ahg),0f));if(ahh<=0f){continue;}
let ahi=(agi*ahf)*ahh;let ahj=(agj*ahf)*ahh;let ahk=dot(ahe.xy,ags)/ahi;let ahl=ahe.z/ahj;let ahm=afz.x/ahi;let ahn=smoothstep(.58f,1f,abs(ahk));let aho=1f+(((.21f-ahn)*.7f)*(1f-smoothstep(.1f,.7f,ahm)));let _cls=b_afv(ahk,ahm,.065f);let _clt=b_afv(ahl/aho,afz.y/(ahj*aho),.15f);let ahp=_cls*_clt;let _clu=b_afv(ahk,ahm,.38f);let _clv=b_afv(ahl,afz.y/ahj,1f);let ahq=_clu*_clv;let _bss=ahr;ahr=_bss*(vec2(1f)-(vec2f(ahp,ahq)*_clr));}
continuing{let _bsk=ahu;ahu=_bsk+1i;}
}
}
continuing{let _bsg=aht;aht=_bsg+1i;}
}
}
continuing{let _bsh=ahs;ahs=_bsh+1i;}
}
let _bst=ahr;return mix(ago,vec2(1f)-_bst,_clo);}
fn b_aif(ahw:vec2f,ahx:f32,ahy:f32,ahz:vec2f)->f32{let _bsu=b_u.az;let _bsv=b_ahv(ahw,ahx,ahy,ahz,_bsu,b_dw);let aie=_bsv.y;let _bsw=b_u.az.y;let _bsx=b_u.az.z;return((.03f*_bsw)*_bsx)*aie;}
fn b_aiq(aig:vec2f,aih:f32,aii:f32,aij:vec2f)->f32{var aio:bool;var aip:bool;if false{let _bsy=b_u.az.z;aio=_bsy<=0f;}else{aio=true;}
let _bsz=aio;if!(_bsz){let _bta=b_u.az.y;aip=_bta<=0f;}else{aip=true;}
let _btb=aip;if _btb{return 0f;}
let _btc=b_aif(aig,aih,aii,aij);return _btc;}
fn b_aiv(air:f32,ais:f32)->f32{let _btd=b_u.bf.w;let _bte=b_fk(air,_btd);let _btf=b_u.an.x;let _btg=b_ft(_bte,_btf,ais);let _bth=b_zo();return _btg*(1f+_bth);}
fn b_ajo(aiw:vec2f,aix:f32,aiy:f32,aiz:f32,aja:vec2f,ajb:f32)->f32{let _bti=b_u.an.x;let _btj=b_u.bc.y;let _btk=b_he(_bti,_btj);let _btl=b_io(aiw,aix,aiy,_btk);let _btm=b_aiv(aiy,aiz);let _clw=textureDimensions(bark_atlas_a,0i);let ajl=max(aja.x/_btk.x,aja.y/_btk.y)*f32(_clw.x);let ajm=log2(max(max(1f,_btm/.006f),ajl));let _btn=b_ez(aiw);let _bto=b_u.bi.x;let _clx=b_aau(_btl,_btn,i32(_bto),ajm);return(_btm*_clx)-ajb;}
fn b_alh(ajp:vec3f,ajq:vec3f,ajr:vec3f,ajs:vec3f,ajt:vec3f,aju:vec3f,ajv:vec3f,ajw:f32,ajx:vec2f,ajy:f32,ajz:f32,aka:vec2f)->vec3f{var ale:bool;var alf:f32;var alg:u32=0u;let _btq=b_u.bg;let akn=normalize(_btq.xyz-ajv);let ako=dot(ajs,akn);let akp=akn-(ajs*ako);let akq=length(akp);if!(akq<.0001f){ale=ako<=0f;}else{ale=true;}
let _btr=ale;if _btr{return ajp;}
let akr=cross(aju,ajs);let aks=cross(ajs,ajt);let akt=dot(ajt,akr);let aku=sign(akt)/max(abs(akt),.0000000001f);let akv=akp/vec3(akq);let akw=vec2f(dot(akv,akr),dot(akv,aks))*aku;let akx=max((ajx.x+ajx.y)-ajw,0f);let _bts=b_u.ao.z;alf=((_bts*akx)*akq)/max(ako,.3f);loop{let _btt=alg;if(_btt<2u){}else{break;}
{let _btv=alf;let aky=akw*_btv;let akz=(ajp-(aky.x*ajq))-(aky.y*ajr);let ala=normalize(akz.yz);let _btw=b_aiq(ala,akz.x,ajy,aka);let _btx=b_ajo(ala,akz.x,ajy,ajz,aka,_btw);let alc=max((ajx.x+ajx.y)-_btx,0f);let _bty=alf;let _btz=b_u.ao.z;alf=mix(_bty,((_btz*alc)*akq)/max(ako,.3f),.5f);}
continuing{let _btu=alg;alg=_btu+1u;}
}
let _bua=alf;let ald=akw*_bua;return(ajp-(ald.x*ajq))-(ald.y*ajr);}
fn b_alp(ali:f32,alj:f32,alk:f32)->f32{let alo=mix(.15f,1f,smoothstep(1f,2.5f,ali/max(alj,.0001f)));return(alk*alo)*(.32f+(.24f*smoothstep(.01f,.05f,ali)));}
fn b_amd(alq:vec2f,alr:vec2f,als:vec2f,alt:i32,alu:vec2f)->vec2f{let _cly=textureDimensions(bark_atlas_a,0i);let ama=f32(_cly.x);let amb=log2(ama)+(.25f*log2(max(dot(alr,alr)*dot(als,als),.000000000000000000000001f)));let _clz=b_uh(0f);let _cma=b_uo(_clz,alu,ama);let amc=max(_cma,amb);let _cmb=textureSampleLevel(bark_atlas_a,bark_repeat,alq,amc);return(_cmb.xy-vec2(.5019608f))*2.007874f;}
fn b_amz(ame:vec2f,amf:vec2f)->vec4f{var amy:vec4f;let ami=vec2f(830f,510f);let _bue=b_kd(ame*ami,amf*ami);let amk=_bue.x-.5f;let aml=vec2f(1460f,215f);let amm=amf*aml;let _cmc=b_kd((ame*aml)+(vec2f(.58f,.09f)*amk),amm);let _bug=b_ep(max(amm.x,amm.y));let amp=_bug*(_cmc.x-.5f);let _buh=b_ep(max(amf.x*ami.x,amf.y*ami.y));let amr=((_bug*vec2f(.36f,.053f))*_cmc.yz)+((_buh*vec2f(.15f,.092f))*_bue.yz);amy=vec4f((.78f*amp)+((.72f*amk)*_buh),amr,0f);let ams=vec2f(1930f,2990f);let amt=amf*ams;let _bui=b_ep(max(amt.x,amt.y));if(_bui>0f){let amv=vec2f(.72f*amk,.85f*amp);let _cmd=b_kd(((ame*ams)+amv)+vec2f(37.1f,16.3f),amt);let amx=smoothstep(.68f,.95f,_cmd.x);let _buk=amy;amy=_buk+(_bui*vec4f(.59f*(_cmd.x-.5f),vec2f(-.11f,-.17f)*_cmd.yz,1.08f*amx));}
let _bul=amy;return _bul;}
fn b_anw(ana:vec2f,anb:f32,anc:f32,and:vec2f,ane:f32)->vec4f{var anv:vec4f=vec4(0f);let ank=ana*anc;let _cme=b_ev(vec2f(dot(ank,vec2f(319f,248f)),anb*81f),and*vec2f(405f,81f));let anl=_cme-.5f;if(ane<1f){let _cmf=b_amz(vec2f(ank.x,anb),and);anv=_cmf*vec4f(1f,-(ana.y),1f,1f);}
if(ane>0f){let _cmg=b_amz(vec2f(ank.y,anb)+vec2f(.031f,.113f),and);let _bup=anv;anv=mix(_bup,_cmg*vec4f(1f,ana.x,1f,1f),ane);}
let ann=anb*37f;let _cmh=b_eb(vec2f(floor(ann),17f));let anp=dot(ana,vec2f(cos(6.283185f*_cmh),sin(6.283185f*_cmh)));let anq=(fract(ann)-(.23f+(.54f*_cmh)))+(.032f*anp);let _bur=anv.x;let anr=(anq*38f)+(.46f*_bur);let _cmi=b_ep(and.y*1600f);let _but=anv.x;let ans=(smoothstep(-.32f,.84f,anp)*_cmi)*smoothstep(-.5f,.1f,anl+_but);let ant=1f-smoothstep(0f,1f,abs(anr));let anu=1f-smoothstep(0f,1f,abs(anr-.85f));let _buu=anv;return _buu+vec4f((.56f*anl)+(ans*((.39f*anu)-(.57f*ant))),0f,(ans*.18f)*(ant-anu),0f);}
fn b_arm(anx:vec3f,any_:Bdd,anz:f32,aoa:Bch,aob:vec3f,aoc:f32,aod:f32,aoe:i32,aof:vec2f,aog:vec3f,aoh:f32,aoi:f32,aoj:f32,aok:f32,aol:f32)->Bcm{var arb:f32;var arc:vec4f=vec4(0f);var ard:vec4f=vec4(0f);var are:vec4f=vec4(0f);var arf:f32;var arg:vec2f;var arh:vec2f=vec2(0f);var ari:vec3f;var arj:vec3f=vec3(0f);var ark:vec3f=vec3(0f);var arl:vec2f;let apb=normalize(anx.yz);let apc=any_.db;let _buv=b_ez(apb);arb=_buv;let apd=arb;let ape=vec2f(-(apb.y),apb.x);let apf=vec2f(dot(aoa.cb,ape),dot(aoa.cc,ape));let apg=vec2f(aoa.bz.x,aoa.ca.x);let aph=((aoa.bx*apg.y)-(aoa.by*apg.x))*sign((apf.x*apg.y)-(apf.y*apg.x));let api=aoa.ce;let apj=aoa.cf;let apk=(aoa.bx*apg.x)+(aoa.by*apg.y);let apl=max(length(aoa.bx),length(aoa.by));let apm=smoothstep(.0005f,.002f,apl);let apn=1f-(.82f*apm);let apo=max(length(aoa.cb),length(aoa.cc));let app=1f-smoothstep(.24f,.85f,apo);let _cmj=textureDimensions(bark_atlas_b);let apq=i32(u32(round(log2(f32(_cmj.x))))+1u)-1i;if(app<=0f){let apr=textureLoad(bark_atlas_b,vec2(0i),apq);return Bcm(aob,0f,1f,vec4f(apr.xy,0f,0f));}
let _buw=b_hh(apc);let _bux=b_hh(api);let _buy=b_hh(apj);let _buz=arb;if(_buz<1f){let _cmk=textureSampleGrad(bark_atlas_a,bark_repeat,_buw.xy,_bux.xy,_buy.xy);arc=_cmk;let _cml=textureSampleGrad(bark_atlas_b,bark_repeat,_buw.xy,_bux.xy,_buy.xy);are=_cml;}
let _bvc=arc.z;arf=_bvc;let _bvd=arb;if(_bvd>0f){let _cmm=textureSampleGrad(bark_atlas_a,bark_repeat,_buw.zw,_bux.zw,_buy.zw);ard=_cmm;let _bvf=arc.z;let _bvg=ard.z;let _bvh=arb;let _bvi=b_aai(_bvf,_bvg,_bvh,apc.y);arb=_bvi.y;arf=_bvi.x;let _bvj=are;let _cmn=textureSampleGrad(bark_atlas_b,bark_repeat,_buw.zw,_bux.zw,_buy.zw);let _bvl=arb;are=mix(_bvj,_cmn,_bvl);}
if(app<1f){let _cmo=textureLoad(bark_atlas_b,vec2(0i),apq);let _bvn=are;are=mix(_cmo,_bvn,app);}
let _bvo=arc;let _bvp=ard;let _bvq=arb;let apx=mix(_bvo,_bvp,_bvq);let _bvr=b_zi(anz);let apz=mix((.45f*app)*(1f-apm),1f,_bvr);let _bvs=b_fk(anz,aol);let _bvt=b_ff(_bvs,aok);let aqa=(app*_bvr)*_bvt;let _bvu=arf;let aqb=_bvu-.5019608f;let _bvv=arc.x;let _bvw=ard.x;let _bvx=arb;let aqc=vec2f(mix(-(apb.y)*(_bvv-.5019608f),apb.x*(_bvw-.5019608f),_bvx),apx.y-.5019608f)*2.007874f;let aqd=aph-(aob*dot(aob,aph));let aqe=aqd*inverseSqrt(max(dot(aqd,aqd),.000000000000000000000001f));let aqf=cross(aob,aqe);let aqg=aqf*sign(dot(aqf,apk));let aqh=sqrt(max(.02f,1f-dot(aqc,aqc)));let aqi=smoothstep(0f,.002f,aoc);let _bvy=b_he(aoc,aoa.cg);let _bvz=b_u.bg;let aqk=abs(dot(aob,normalize(_bvz.xyz-aog)));let aql=mix(.18f,1f,smoothstep(.1f,.58f,aqk));let aqm=mix(.32f,1f,smoothstep(.1f,.54f,aqk));let _bwa=b_alp(anz,aok,apz);let aqn=max(aqa,app*_bwa)*mix(.32f,aod,aqi);arg=aqc*(aqn*aql);if(aoi>0f){let _bwb=b_ut(aoj,aoc);let aqo=(aoi*app)*max(_bwb-aqn,0f);let _bwc=arb;if(_bwc<1f){let _bwd=b_amd(_buw.xy,api.xy,apj.xy,aoe,_bvy);arh=_bwd*vec2f(-(apb.y),1f);}
let _bwe=arb;if(_bwe>0f){let _bwf=arh;let _bwg=b_amd(_buw.zw,api.zw,apj.zw,aoe,_bvy);let _bwh=arb;arh=mix(_bwf,_bwg*vec2f(apb.x,1f),_bwh);}
let _bwi=arg;let _bwj=arh;arg=_bwi+(_bwj*aqo);}
let _bwk=arg.x;let _bwl=arg.y;ari=normalize(((aob*aqh)+(aqe*_bwk))+(aqg*_bwl));let aqp=abs(api)+abs(apj);let aqq=max(1.15f*aof.x,.00001f);let _bwm=b_ep(apl/aqq);let aqr=(((aof.y*app)*apz)*smoothstep(0f,.001f,aof.x))*_bwm;if(aqr>0f){let _bwn=arb;if(_bwn<1f){let _bwo=b_la(apc.xy,aqq,aqp.xy,_bvy);arj=_bwo*vec3f(1f,-(apb.y),1f);}
let _bwp=arb;if(_bwp>0f){let _bwq=b_la(apc.zw,aqq,aqp.zw,_bvy);let aqs=_bwq*vec3f(1f,apb.x,1f);let _bwr=arj;let _bws=arb;arj=mix(_bwr,aqs,_bws);}
let _bwt=arj;arj=_bwt*aqr;let _bwu=are.z;let _bwv=arj.x;are.z=_bwu+(.28f*_bwv);let _bww=ari;let _bwx=arj.y;let _bwy=arj.z;ari=normalize(_bww-(.3f*((aqe*_bwx)+(aqg*_bwy))));}
let _bwz=b_u.bg;let aqt=length(_bwz.xyz-aog);let aqu=((((1f-smoothstep(1.4f,2.35f,aqt))*(1f-smoothstep(.0007f,.0016f,apl)))*smoothstep(.18f,.55f,aqk))*app)*apz;if(aqu>0f){let _bxa=arb;if(_bxa<1f){let _bxb=b_mg(apc.xy,aqp.xy,apl,aqi,aoh,_bvy);ark=_bxb*vec3f(1f,-(apb.y),1f);}
let _bxc=arb;if(_bxc>0f){let _bxd=b_mg(apc.zw,aqp.zw,apl,aqi,aoh,_bvy);let aqv=_bxd*vec3f(1f,apb.x,1f);let _bxe=ark;let _bxf=arb;ark=mix(_bxe,aqv,_bxf);}
let aqw=smoothstep(.004f,.02f,aoc);let aqx=((aqu*mix(.24f,.56f,aqa))*mix(.32f,1f,aqw))*(1f-(.44f*aoh));let _bxg=are.z;let _bxh=ark.x;are.z=_bxg+((.42f*aqx)*_bxh);let _bxi=are.w;let _bxj=ark.x;are.w=_bxi+((mix(.26f,.64f,aqw)*aqx)*_bxj);let _bxk=ari;let _bxl=ark.y;let _bxm=ark.z;ari=normalize(_bxk-((.86f*aqx)*((aqe*_bxl)+(aqg*_bxm))));}
let _bxn=are;arl=(2f*apz)*(_bxn.zw-vec2(.5019608f));let _cmp=b_ep(apl*880f);let aqy=((1f-_bvr)*app)*_cmp;if(aqy>0f){let aqz=vec2f(anz*(length(aoa.cb)+length(aoa.cc)),abs(apg.x)+abs(apg.y));let _bxp=b_anw(apb,anx.x,anz,aqz,apd);let _bxq=ari;ari=normalize(_bxq-((aqy*aql)*((aqe*_bxp.y)+(aqg*_bxp.z))));let _bxr=arl.x;arl.x=_bxr+(aqy*(_bxp.x+_bxp.w));}
let _bxs=ari;let _bxt=are;let _bxu=arl.x;let _bxv=arl.y;return Bcm(_bxs,((aqb*aqn)*aqi)*aqm,mix(1f,apx.w,aqn*aqm),vec4f(_bxt.xy,_bxu,_bxv*apn));}
fn b_asp(arn:vec3f,aro:f32,arp:Bcm,arq:Bch,arr:vec2f,ars:vec3f,art:f32,aru:f32,arv:vec4f,arw:f32)->Bcz{var asn:vec2f=vec2(0f);var aso:bool;let ash=normalize(arn.yz);if(arv.z>0f){aso=arv.y>0f;}else{aso=false;}
let _bxw=aso;if _bxw{let _bxx=b_ahv(ash,arn.x,aro,arr,arv,b_dx);asn=arv.z*_bxx;}
let asi=1f-smoothstep(.24f,.85f,max(length(arq.cb),length(arq.cc)));let asj=mix(1f,.89f,aru*asi)-(.12f*arp.cl.z);let ask=vec3f(1.16f,1f,.76f)*arp.cl.z;let _bxy=asn.x;let asl=(ars*max(vec3(.16f),vec3(1f)+ask))*(1f+(arv.w*_bxy));let _bxz=asn.y;let asm_=(-.03f*arv.y)*_bxz;let _bya=b_ez(ash);return Bcz(arp,asl,clamp(art*asj,.04f,1f),0f,arp.ck*(1f-(.12f*arw)),asm_,1f,0f,arq.cd,_bya,abs(arq.ce)+abs(arq.cf),0f);}
fn b_asx(asq:f32,asr:f32,ass:f32)->f32{let asw=smoothstep(0f,.1f,asr)*(1f-smoothstep(0f,.05f*max(asr,.01f),ass));return asq*(1f-asw);}
fn b_ath(asy:f32,asz:f32,ata:f32)->f32{let ate=max(ata,0f);let atf=((.5208f*exp(-1.744f*ate))+((asy*.2839f)*exp(-2.376f*ate)))+((asz*.3891f)*exp(-1.619f*ate));let atg=((.754f*exp(-1.62f*ate))+((asy*.5795f)*exp(-2.34f*ate)))+((asz*.3038f)*exp(-1.44f*ate));let _byb=b_u.bd.x;return mix(atf,atg,_byb);}
fn b_atm(ati:f32,atj:f32)->f32{return select(ati,ati+(.5f*atj),b_dv);}
fn b_atr(atn:f32,ato:f32)->f32{return atn*ato;}
fn b_atu(ats:f32)->f32{let _cmq=b_eb(vec2f(ats*53f,(ats*131f)+11f));return _cmq;}
fn b_aug(atv:f32,atw:f32,atx:f32,aty:f32)->f32{let aud=atw-atv;let aue=sqrt(max((aty*aty)-((.6f*aud)*aud),0f))/aud;if(aue<.001f){return smoothstep(atv,atw,atx);}
let auf=(atx-atv)/aud;let _cmr=b_afj(auf+(.5f*aue));let _cms=b_afj(auf-(.5f*aue));return(_cmr-_cms)/aue;}
fn b_auy(auh:f32,aui:f32,auj:f32,auk:f32,aul:vec3f,aum:f32,aun:f32)->f32{let _byf=b_aug(auj,auj+auk,auh,aui);let auw=clamp((auh-auj)/(auj+(2f*auk)),0f,1f);let _cmt=b_aug(auj+auk,auj+(2.2f*auk),auh,aui);let aux=_byf*(1f-_cmt);return(((_byf*aum)+((aul.x*auw)*_byf))+((aul.y*aux)*aum))+(((aul.z*1f)*aux)*smoothstep(0f,.25f,aun));}
fn b_awu(auz:vec2f,ava:f32,avb:f32,avc:f32,avd:vec2f,ave:vec2f,avf:vec4f,avg:vec3f)->Bdj{var aws:f32;var awt:f32;let avp=avg.x;let avq=avf.z;let avr=avf.w;let avs=select(0f,avg.z,b_dv);let _byh=b_atm(avr,avs);let _byi=b_ath(avq,_byh,avg.y);let _byj=b_atr(avf.x,avc);let avv=Bdj(_byi,.5f,.5f,vec3(.5f),1f);if(_byj<=0f){return avv;}
let avw=_byj*(1f+max(avf.y,0f));let avx=1f+(3f*avs);let avy=_byj*avx;let avz=max(avd.x,avd.y)/_byj;let awa=1f+max(avf.y,0f);let awb=vec3f((auz*avb)/vec2(avy),ava/avw);let _cmu=b_ev(vec2f(dot(awb.xy,vec2f(.9f,-.7f)),awb.z*1.3f),vec2f((avd.x*1.14f)/avy,(avd.y*1.3f)/avw));let _cmv=b_ev(vec2f(dot(awb.xy,vec2f(-.6f,1.1f)),awb.z*1.1f),vec2f((avd.x*1.3f)/avy,(avd.y*1.1f)/avw));let awc=vec2f(_cmu,_cmv);let awd=(awb+vec3f(.9f*(ave-vec2(.5f)),.45f*((ave.x+ave.y)-1f)))+(.55f*vec3f(awc.x-.5f,awc.y-.5f,.5f*(awc.x-awc.y)));let awe=vec3f(avx,avx,awa);let _bym=b_xv(awd,awe,false);let _byn=b_atu(_bym.ah);let awh=(2f*_byn)-1f;let awi=((2f*fract(_byn*71.7f))-1f)*clamp(_bym.ai,-1f,1f);let awj=1f+(avp*((.4f*awh)+(.75f*awi)));let awk=.2f*max(avg.y,0f);let awl=vec3f(avq,avr,avs);aws=_bym.ag;let _byo=aws;let _cmw=b_auy(_byo,avz,awk+.012f,.14f,awl,awj,_bym.ai);awt=_cmw;let _byq=b_u.bd.x;if(_byq>0f){let awm=vec2f(avd.x/avy,avd.y/_byj)*8f;let _cmx=b_ev(vec2f(dot(awb.xy,vec2f(.8f,-.6f)),awb.z*awa)*8f,awm);let _cmy=b_ev((vec2f(dot(awb.xy,vec2f(-.6f,.8f)),awb.z*awa)*8f)+vec2f(17.3f,29.1f),awm);let _byt=aws;let awp=_byt+(.1f*((_cmx+_cmy)-1f));let _cmz=b_auy(awp,avz,awk+.006f,.06f,awl,awj,_bym.ai);let _byv=awt;let _byw=b_u.bd.x;awt=mix(_byv,_cmz,_byw);let _byx=aws;let _byy=b_u.bd.x;aws=mix(_byx,awp,_byy);}
let _byz=aws;let awr=clamp(_byz/max(avz,.00001f),0f,1f);let _bza=awt;let _bzb=aws;return Bdj(_bza,mix(.5f,_byn,awr),_byn,select(vec3(.5f),awd+(_bym.aj/awe),b_dv),clamp(.5f+(_bzb/max(avz,.15f)),.5f,1f));}
fn b_axa(awv:vec3f)->f32{let awx=floor(awv);let _cna=b_eb(awx.xy+(vec2f(37f,17f)*awx.z));let _cnb=b_eb((awx.xy+(vec2f(11f,29f)*awx.z))+vec2f(53.1f,91.7f));let _cnc=b_atu(fract((_cna*91.7f)+(_cnb*13.9f)));return _cnc;}
fn b_ayd(axb:vec2f,axc:f32,axd:f32,axe:f32,axf:vec2f,axg:vec4f,axh:vec3f)->vec3f{var aya:bool;var ayb:bool;var ayc:bool;if!(axg.x<=0f){aya=axe<=0f;}else{aya=true;}
let _bzf=aya;if!(_bzf){ayb=axd<=axe;}else{ayb=true;}
let _bzg=ayb;if _bzg{return vec3f(.5f,0f,0f);}
let axp=.3f+(.7f*smoothstep(2.5f,20f,axd/axe));let _bzh=b_ep(max(axf.x,axf.y)/(axg.x*axp));let axr=smoothstep(1f,2.5f,axd/axe)*smoothstep(0f,.002f,min(axg.x,axe));let axs=axh.z*axr;if(_bzh<=0f){let _bzi=b_afa(axs);return vec3f(.5f,_bzi,0f);}
let axt=(axb*axd)/vec2(axe);let _cnd=b_awu(axt,axc,axe,axp,axf,vec2(.5f),axg,axh);let _bzk=b_atm(axg.w,axh.z);let _bzl=b_ath(axg.z,_bzk,axh.y);let axw=mix(.5f,_cnd.df,axr*_bzh);let axx=(_cnd.de-_bzl)*_bzh;if false{ayc=axh.z<=0f;}else{ayc=true;}
let _bzm=ayc;if _bzm{return vec3f(axw,0f,axx);}
let _cne=b_axa(_cnd.dh);let _cnf=b_aff(axs,_cne);let _cng=b_aff(axs,_cnd.dg);let axz=mix(_cnf,_cng,_cnd.di);let _bzq=b_afa(axs);return vec3f(axw,mix(_bzq,axz,_bzh),axx);}
fn b_ayk(aye:vec3f,ayf:vec3f)->vec3f{let _bzr=b_u.ba;let ayi=mix(aye,_bzr.xyz,ayf.z);let _bzs=b_u.az.w;let ayj=ayi*(1f+(_bzs*ayf.y));let _bzt=b_u.ay;return mix(ayj,_bzt.xyz,ayf.x);}
fn b_azp(ayl:f32,aym:f32,ayn:vec3f,ayo:f32,ayp:f32,ayq:f32,ayr:f32,ays:f32,ayt:f32,ayu:f32,ayv:vec2f,ayw:f32,ayx:vec2f,ayy:f32)->Baf{var azo:Baf;let _bzu=b_u.bh;let azn=dot(ayn,_bzu.xyz);let _bzv=b_rf(ayl,aym,ayn.y,azn,ayo,ayp,ayq,ayr,ays,ayt,ayu,ayv,ayw,ayx);azo=_bzv;let _bzw=azo.ac;let _bzx=b_rk(_bzw,ayy);azo.ac=_bzx;let _bzy=azo;return _bzy;}
fn b_bae(azq:Bcm,azr:f32,azs:f32,azt:f32,azu:f32,azv:f32,azw:f32)->f32{let _bzz=b_tk(azq.cj,azq.cl.x,azq.cl.z,azr,azs,azt,azu,azv,azw);return _bzz;}
fn b_bam(baf:Bcz,bag:Bcz,bah:f32)->Bcz{let bal=Bcm(normalize(mix(baf.cn.ci,bag.cn.ci,bah)),mix(baf.cn.cj,bag.cn.cj,bah),mix(baf.cn.ck,bag.cn.ck,bah),mix(baf.cn.cl,bag.cn.cl,bah));return Bcz(bal,mix(baf.co,bag.co,bah),mix(baf.cp,bag.cp,bah),mix(baf.cq,bag.cq,bah),mix(baf.cr,bag.cr,bah),mix(baf.cs,bag.cs,bah),mix(baf.ct,bag.ct,bah),mix(baf.cu,bag.cu,bah),mix(baf.cv,bag.cv,bah),mix(baf.cw,bag.cw,bah),mix(baf.cx,bag.cx,bah),mix(baf.cy,bag.cy,bah));}
fn b_bdy(ban:Bbw,bao:Bch,bap:vec2f,baq:f32)->Bcz{var bdg:f32=1f;var bdh:bool;var bdi:Bdd;var bdj:vec3f;var bdk:bool;var bdl:bool;var bdm:bool;var bdn:Bcm;var bdo:Bcz;var bdp:f32=0f;var bdq:vec2f=vec2(0f);var bdr:bool;var bds:bool;var bdt:vec3f;var bdu:f32;var bdv:f32;var bdw:f32;var bdx:f32;let bav=normalize(ban.br);let baw=ban.bu.x;let bax=normalize(ban.bt.yz);let bay=bax*baw;let baz=bao.bx;let bba=bao.by;let bbb=bao.bz;let bbc=bao.ca;let _caa=b_u.ap.x;let bbd=max(_caa,.0001f);let _cab=b_u.ap.x;if(_cab>0f){let _cac=b_u.ap.y;bdh=_cac>0f;}else{bdh=false;}
let _cad=bdh;if _cad{let _cnh=b_ev(vec2f(dot(bay,vec2f(.8f,.6f)),ban.bt.x)/vec2(bbd),bap/vec2(bbd));let _caf=bdg;let _cag=b_u.ap.y;bdg=_caf+(_cag*((2f*_cnh)-1f));}
let _cni=b_zb(baw,max(ban.bu.y,0f));let _cnj=b_zf(_cni);let _caj=b_u.am;let _cak=b_u.av;let bbh=mix(_caj.xyz,_cak.xyz,_cni);let _cal=b_u.au.w;let _cam=b_gp(baw,_cal);let _can=b_u.au;let bbj=mix(bbh,_can.xyz,_cam);let _cao=b_zi(baw);let _cap=b_u.an.x;let _cnk=b_gy(_cap,_cnj);let _car=b_u.bf.w;let _cas=b_fk(baw,_car);let _cat=b_u.an.x;let bbm=smoothstep(1f,2.5f,_cas/max(_cat,.0001f));let _cnl=b_zn(baw,_cnj);let _cnm=b_zv(baw,_cnj,_cnl);let bbo=_cao*_cnm;let bbp=max(ban.bs.y,0f);let bbq=baq*smoothstep(1.8f,3.5f,bbp/max(baw,.000001f));let _caw=b_u.az.z;let _cax=b_u.az.y;let _cay=b_u.az.x;let bbr=(_caw*smoothstep(0f,.001f,_cax))*smoothstep(0f,1f,_cay);let _caz=b_u.ba.w;let bbs=saturate(bbr+_caz);let _cnn=b_zz(_cnj);let _cbb=b_yh();let _cbc=b_u.an.x;let _cbd=b_u.bi.x;let _cbe=b_u.ao.y;let _cno=b_aev(ban.bt,baw,ban.bs,bav,bap,bbo,_cnj*_cbb,ban.bv.z,_cbc,i32(_cbd),_cbe,bao);bdi=_cno;let _cbg=bdi.da;bdj=mix(_cbg,ban.bt,bbs*.9f);let _cbh=b_u.bg;let bbu=distance(_cbh.xyz,ban.bs);if b_dv{bdk=_cao>0f;}else{bdk=false;}
let _cbi=bdk;if _cbi{bdl=bbr>0f;}else{bdl=false;}
let _cbj=bdl;if _cbj{let _cbk=b_u.ao.z;bdm=_cbk>0f;}else{bdm=false;}
let _cbl=bdm;if _cbl{let _cbm=b_u.bg;let bbv=dot(bav,normalize(_cbm.xyz-ban.bs));let bbw=max(bap.x,bap.y);let _cbn=b_u.az.y;let _cbo=b_u.ao.z;let bbx=((.03f*_cbn)*bbr)*_cbo;let _cnp=b_ep(bbw/max(bbx,.00000001f));let bby=(((1f-smoothstep(3f,8f,bbu))*_cnp)*smoothstep(.24f,.65f,bbv))*bbm;if(bby>0f){let _cbq=bdj;let bbz=normalize(_cbq.yz);let _cbr=bdj.x;let _cbs=b_aiq(bbz,_cbr,baw,bap);if(_cbs>0f){let _cbt=bdj.x;let _cnq=b_ajo(bbz,_cbt,baw,_cnj,bap,0f);let _cbv=bdj;let _cnr=b_alh(_cbv,bbb,bbc,bav,baz,bba,ban.bs,_cnq-_cbs,vec2f(_cnq,0f),baw,_cnj,bap);let _cbx=bdj;bdj=mix(_cbx,_cnr,bby);}
}
}
let _cby=bdi;let _cbz=b_u.an.x;let _cca=b_u.bi.x;let _ccb=b_u.be;let _ccc=b_u.an.x;let _ccd=b_u.bf.w;let _cns=b_arm(ban.bt,_cby,baw,bao,bav,_cao*_cbz,mix(.32f,_cnk,_cao),i32(_cca),_ccb.xy,ban.bs,mix(1f,bbs,_cao),_cnl,bbo,_ccc,_ccd);bdn=_cns;if(_cao<1f){let _ccf=bdn;let _ccg=bdg;let _cch=b_u.am.w;let _cci=b_u.az;let _ccj=b_asp(ban.bt,baw,_ccf,bao,bap,bbj*_ccg,_cch,_cam,_cci,baq);bdo=_ccj;if(_cao<=0f){let _cck=bdo;return _cck;}
}
let _ccl=bdj;let bcd=normalize(_ccl.yz);let _ccm=b_u.az.y;let bce=((.05f*_ccm)*bbr)*smoothstep(.55f,1.2f,bbu);let bcf=max(bap,vec2(bce));let _ccn=b_u.bc.x;let _cco=b_u.bc.y;let _ccp=b_u.ba.w;let _ccq=bdp;let _ccr=b_asx(_cco,_ccp,_ccq);let _ccs=b_u.bc;let bcg=vec4f(_ccn,_ccr,_ccs.zw);let _cct=bdj.x;let _ccu=b_u.an.x;let _ccv=b_u.ao;let _ccw=b_u.ba.w;let _cnt=b_ayd(bcd,_cct,baw,_ccu,bcf,bcg,vec3f(_ccv.xw,_ccw));if b_dv{let _ccy=b_u.az.z;bdr=_ccy>0f;}else{bdr=false;}
let _ccz=bdr;if _ccz{let _cda=b_u.az.y;bds=_cda>0f;}else{bds=false;}
let _cdb=bds;if _cdb{let _cdc=b_u.az.z;let _cdd=bdj.x;let _cde=b_u.az;let _cdf=b_ahv(bcd,_cdd,baw,bcf,_cde,b_dx);bdq=_cdc*_cdf;}
let _cdg=bdn.cl.y;let _cdh=b_u.ay.w;let bci=_cdg*_cdh;let _cdi=bdq.x;let _cnu=b_ayk(bbj,vec3f(bci,_cdi,_cnt.y));bdt=_cnu;let _cdk=bdn.cj;let bcj=max(_cdk,0f);let _cdl=bdn.cj;let bck=max(-(_cdl),0f);let _cdm=bdt;let bcl=dot(_cdm,vec3f(.2126f,.7152f,.0722f));let _cdn=bdt;let _cnv=b_u.as_;let bcm=(vec3(bcl)-_cdn)+_cnv.xyz;let _cdp=b_u.bh;let bcn=smoothstep(-.45f,.65f,-(dot(bav,_cdp.xyz)));let _cdq=b_u.bh;let bco=saturate(.5f-(.5f*dot(bav,_cdq.xyz)));let bcp=bco*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbp));let _cdr=bdt;let _cds=b_u.aq;let _cdt=b_u.aq.w;let _cdu=b_u.ar;let _cdv=b_u.ar.w;let _cnw=b_u.as_.w;let _cdx=b_u.at;let _cdy=b_u.at.w;let bcq=((_cdr+((_cds.xyz*_cdt)*bck))+(((_cdu.xyz*_cdv)+(bcm*_cnw))*bcj))+((_cdx.xyz*_cdy)*bcp);let _cdz=b_u.ao.x;bdu=_cdz*((2f*_cnt.x)-1f);let _cea=bdn.cj;let bcr=smoothstep(-.18f,.14f,_cea);let bcs=smoothstep(.015f,.003f,max(bap.x,bap.y));bdv=_cnt.z;let _ceb=bdv;let _cec=bdu;let bct=vec3(1f+((.1f*bbm)*_ceb))+(((_cec*mix(.28f,.62f,bcr))*mix(1f,.45f,bcs))*vec3f(.32f,.27f,.19f));let bcu=1f-smoothstep(0f,.22f+baw,bbp);let _ced=bdg;let _cee=bdn.ck;let _cef=b_u.am.w;let _ceg=b_u.bf.x;let _ceh=b_azp(bbp,baw,bav,_ced,bck,_cee,bbq,_cef,bci,ban.bv.x,bay,ban.bt.x,bap,_ceg);let bcw=_ceh.ad;let _cei=bdn.cl.z;let _cej=b_u.ap.y;let _cek=b_u.ap.x;let _cel=bdn.cl.w;let bcx=(1f+_cei)+(((.6f*_cej)*smoothstep(0f,.02f,_cek))*_cel);let _cem=bdg;let bcy=saturate((((bcq*bct)*_cem)*bcx)*_ceh.aa)*(1f-(.28f*bcw));let bcz=mix(bcy,_ceh.ab,_ceh.ac);if(_ceh.ac>.001f){let bda=normalize(bav+vec3f(0f,.48f,0f));let _cen=bdn.ci;bdn.ci=normalize(mix(_cen,bda,.52f*_ceh.ac));}
let bdb=max(bcu,bbq);let _ceo=bdn.ck;let _cep=b_u.ap.z;bdw=_ceo*(1f-(_cep*bdb));let _ceq=b_u.bc.x;let _cer=b_u.ba.w;let _ces=bdv;let bdc=((.018f*_ceq)*_cer)*_ces;let _cet=b_u.az.y;let _ceu=bdq.y;let bdd=bbm*(((-.03f*_cet)*_ceu)+bdc);let _cev=bdn;let _cew=b_u.am.w;let _cex=b_u.an.z;let _cnx=b_bae(_cev,_cew,_cex,_cnj,_cni,bci,bcw);bdx=_cnx;let _cez=bdx;bdx=mix(_cez,.95f,.85f*_ceh.ac);let _cfa=b_u.bf.w;let _cfb=b_fk(baw,_cfa);let _cfc=b_u.an.x;let _cfd=b_ff(_cfb,_cfc);let _cfe=b_u.an.x;let bde=(_cfd*smoothstep(.015f,.032f,_cfe))*(1f-smoothstep(.08f,.35f,bbs));let _cff=bdn;let _cfg=bdx;let _cfh=bdw;let _cfi=bdi.dc;let _cfj=bdi.db;let _cfk=b_ez(bax);let bdf=Bcz(_cff,bcz,_cfg,bci,_cfh,bdd,_cfi,bde,_cfj,_cfk,abs(bao.ce)+abs(bao.cf),_ceh.ac);if(_cao<1f){let _cfl=bdo;let _cfm=b_bam(_cfl,bdf,_cao);return _cfm;}
return bdf;}
fn b_beg(bdz:f32,bea:vec3f,beb:vec3f)->vec2f{let bef=.22f*max(length(bea),length(beb));let _cny=dpdx(bdz);let _cnz=dpdy(bdz);return clamp(vec2f(_cny,_cnz),vec2(-(bef)),vec2(bef));}
fn b_bez(beh:vec3f,bei:vec3f,bej:vec3f,bek:vec3f,bel:f32,bem:f32)->vec3f{let bet=cross(bek,beh);let beu=cross(beh,bej);let bev=dot(bej,bet);let _cfp=b_u.bg;let bew=abs(dot(beh,normalize(_cfp.xyz-bei)));let bex=(bel*bet)+(bem*beu);let bey=normalize(beh-((bex*sign(bev))/vec3(max(abs(bev),.0000000001f))));return normalize(mix(beh,bey,smoothstep(0f,.6f,bew)));}
fn b_bik(bfa:vec3f,bfb:vec3f,bfc:vec3f,bfd:Bcm,bfe:f32,bff:f32,bfg:f32,bfh:f32,bfi:f32,bfj:vec4f,bfk:f32,bfl:vec4f,bfm:vec4f,bfn:f32,bfo:f32,bfp:vec2f,bfq:vec2f,bfr:f32)->Bdq{var bib:vec3f;var bic:vec3f;var bid:f32;var bie:f32=1f;var bif:f32;var big:f32=0f;var bih:f32;var bii:vec3f;var bij:bool;let _cfq=b_u.bh;let bgk=_cfq.xyz;let _cfr=b_u.bg;let bgl=_cfr.xyz-bfb;let bgm=length(bgl);let bgn=normalize(bgl);let bgo=1f-smoothstep(24f,36f,bgm);bib=bfa;bic=bfc;bid=bfe;bif=bff;bih=bfh;if(bgo>0f){big=saturate(-2.4f*bfd.cj)*bgo;let bgp=dot(bfc,vec3f(.3f,.6f,.1f));let _cfs=bic;let _cft=bid;let _cfu=b_sp(_cfs,bfd.cj,bfd.ck,bfd.cl.w,bfi,bgo,_cft,bfm,bfn);bic=_cfu.xyz;bid=_cfu.w;let _cfv=bib;let bgr=(((((bfi*(1f-smoothstep(5.5f,8.5f,bgm)))*smoothstep(.24f,.56f,abs(dot(_cfv,bgn))))*smoothstep(.008f,.095f,bfd.cj))*smoothstep(.55f,.88f,bfd.ck))*(1f-(.85f*bfo)))*bgo;if(bgr>.005f){let _cfw=b_pa(bfj,bfk,bfl,bfd.cl.w,bfp,bfq,bfr);let bgt=_cfw.x*bgr;if(bgt>.001f){let bgu=vec3f(.26f,.29f,.23f)*clamp((bgp*2f)+.42f,.48f,1.25f);let _cfx=bic;bic=mix(_cfx,bgu,.6f*bgt);let _cfy=bih;bih=max(_cfy,bgt);let _cfz=bib.y;let bgv=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_cfz)>.92f);let _cga=bib;let bgw=normalize(cross(bgv,_cga));let _cgb=bib;let bgx=cross(_cgb,bgw);let bgy=(.22f*bgr)*(1f-smoothstep(2f,5f,bgm));let _cgc=bib;bib=normalize(_cgc-(bgy*((bgw*_cfw.y)+(bgx*_cfw.z))));}
}
let bgz=clamp(bfm.w*smoothstep(.01f,.25f,-(bfd.cj)),0f,1f);let _cgd=big;let bha=(_cgd*smoothstep(.58f,.84f,bfe))*(1f-(.75f*bgz));let _cge=big;let bhb=_cge*(1f-smoothstep(.58f,.8f,bfe));let _cgf=bid;let _cgg=bih;bid=saturate(_cgf+(bgo*(((.14f*_cgg)-(.1f*bfd.cl.z))-(.08f*bfd.cl.w))));let _cgh=bid;let _cgi=bih;bid=mix(_cgh,.96f,saturate(.8f*_cgi));let _cgj=bid;bid=mix(_cgj,.95f,saturate(.85f*bfo));let _cgk=bid;bid=mix(_cgk,.94f,bha);let _cgl=bid;bid=mix(_cgl,.55f,.65f*bhb);let _cgm=bif;bif=max(_cgm,.03f*bhb);let _cgn=bif;let _cgo=bih;bif=_cgn*(((1f-(.86f*bha))*(1f-(.82f*_cgo)))*(1f-(.88f*bfo)));let _cgp=bib;let _cgq=bid;let _cgr=b_mv(_cgp,bgn,bgk,_cgq);bie=mix(1f,_cgr,bgo);}
let _cgs=bic;let _cgt=bie;bii=_cgs*_cgt;let _cgu=bib;let bhc=dot(_cgu,bgk);let _cgv=bib;let bhd=dot(_cgv,bgn);let bhe=1f-saturate(bhd);let _cgw=bid;let _cgx=big;let bhf=((smoothstep(.62f,.94f,_cgw)*bfd.ck)*(1f-(.85f*_cgx)))*bgo;let bhg=(bfo*.92f)*bgo;let bhh=max(bhf,bhg);let _cgy=bic;let bhi=mix((_cgy*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bhj=vec3f(.18f,.24f,.06f);let bhk=mix(bhi,bhj,saturate(bfo*1.15f));let bhl=mix(.11f,.24f,bfo);let bhm=bhk*((pow(bhe,mix(4.2f,3f,bfo))*bhh)*bhl);if(min(bhc,bhd)>0f){bij=bfg>0f;}else{bij=false;}
let _cgz=bij;if _cgz{let bhn=normalize(bgk+bgn);let _cha=bib;let bho=saturate(dot(_cha,bhn));let _chb=bif;if(_chb>0f){let bhp=1f-saturate(dot(bhn,bgn));let bhq=((((bhp*bhp)*bhp)*bhp)*bhp)*smoothstep(0f,.02f,bff);let _chc=bif;let bhr=mix(_chc,1f,bhq)*(1f-((bgo*saturate(-3f*bfd.cj))*.7f));let _chd=bid;let _che=bid;let bhs=max(.08f,_chd*_che);let bht=1f-((bho*bho)*(1f-(bhs*bhs)));let bhu=bhs*bhs;let bhv=vec2f(bhc,bhd)*sqrt(vec2(bhu)+((1f-bhu)*vec2f(bhd*bhd,bhc*bhc)));let bhw=.5f/max(bhv.x+bhv.y,.000001f);let bhx=((bhs*bhs)*bhw)/(bht*bht);let _chf=bii;bii=mix(_chf,vec3(bhx),bhr);}
if(bhh>.001f){let _coa=b_nc(mix(.55f,.72f,bfo),bho);let bhz=.25f/max((bhc+bhd)-(bhc*bhd),.12f);let bia=(((pow(bhe,mix(3f,2.4f,bfo))*_coa)*bhz)*bhh)*mix(.14f,.26f,bfo);let _chh=bii;bii=_chh+(bhk*bia);}
}
let _chi=bic;let _chj=bii;let _chk=bid;let _chl=bif;let _chm=bib;return Bdq(_chi,_chj,_chk,_chl,bhm,_chm);}
fn b_bip(bil:f32,bim:f32)->f32{return min(1f,bil*(2.1f-(1.45f*bim)));}
fn tree_bark(biq:vec3f,bir:vec4f,bis:vec3f,bit:vec3f,biu:vec3f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f,biz:mat4x4f)->mat4x4f{var bjy:vec3f;var bjz:bool;var bka:bool;let bjk=vec4(0f);b_u=Bbq(biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],biz[0],biz[1],biz[2],biz[3],vec4f(bit,1f),vec4f(biu,0f),vec4(0u),bjk,bjk,bjk,bjk,bjk,bjk,bjk);let _chn=b_u.bf.w;let _cho=b_u.ba.w;let _chp=b_u.an.x;let _chq=b_u.az.z;let _chr=b_u.az.x;let _chs=b_u.az.y;let _cob=b_ya(_cho*min(_chp/.002f,1f),_chq*min(_chr*_chs,1f));b_u.bf.w=_chn*(1f-_cob);let bjl=bir.w;let bjm=normalize(bir.yz);let bjn=bjm*bjl;let bjo=Bbw(bis,biq,vec3f(bir.x,bjm),vec4f(bjl,biq.y,1f,0f),vec3f(0f,0f,1f));let _coc=dpdx(bjn);let _cod=dpdy(bjn);let _chw=fwidth(bir.x);let bjp=vec2f(length(_coc)+length(_cod),_chw);let _chx=b_u.an.x;let _chy=b_u.bf.w;let _chz=b_yf(_chx,_chy);let _cia=b_yh();let bjq=_chz*_cia;let _cib=b_u.an.x;let _cic=b_u.bc.y;let _cid=b_u.an.x;let _cie=b_ff(bjl,_cid);let _cif=b_yw(biq,bjo.bt,bjl,_cib,_cic,_cie*bjq);let _coe=b_bdy(bjo,_cif,bjp,0f);let _cof=dpdx(biq);let _cog=dpdy(biq);let _coh=b_beg(_coe.cs,_cof,_cog);bjy=_coe.cn.ci;if b_dv{let _cik=b_u.az.z;if!(_cik>0f){let _cil=b_u.ba.w;bka=_cil>0f;}else{bka=true;}
let _cim=bka;bjz=_cim;}else{bjz=false;}
let _cin=bjz;if _cin{let _cio=bjy;let _coi=dpdx(biq);let _coj=dpdy(biq);let _cok=b_bez(_cio,biq,_coi,_coj,_coh.x,_coh.y);bjy=_cok;}
let _cis=bjy;let _cit=b_u.bb.x;let _ciu=b_u.ax;let _col=b_u.as_.w;let _ciw=b_u.an.x;let _cix=b_u.bc.y;let _ciy=b_he(_ciw,_cix);let _com=b_bik(_cis,biq,_coe.co,_coe.cn,_coe.cp,_cit,0f,_coe.cq,_coe.cu,_coe.cv,_coe.cw,_coe.cx,_ciu,_col,_coe.cy,_ciy,bjn,bir.x);let bjv=max(-(_coe.cn.cj),0f);let bjw=max(dot(_com.dp,biu),0f);let _cja=b_u.ao.y;let _cjb=b_bip(bjv,bjw);let bjx=1f-(_cja*_cjb);return mat4x4f(vec4f(_com.dk,_com.dm),vec4f(_com.dp,_coe.cr),vec4f(_coe.ct*bjx,_com.dn,0f,0f),bjk);}`;
