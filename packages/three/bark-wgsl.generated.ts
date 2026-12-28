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
const b_dr:f32=1040f;const b_ds:f32=-1048f;const b_dt:f32=.8f;const b_du:vec3f=vec3f(.86f,1f,.46f);const b_dv:bool=false;const b_dw:vec2<i32>=vec2<i32>(1i,0i);const b_dx:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bbq;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_eb(dy:vec2f)->f32{var ea:vec3f;ea=fract(vec3f(dy.x,dy.y,dy.x)*.1031f);let _bkb=ea;let _bkc=ea;let _bkd=ea;ea=_bkb+vec3(dot(_bkc,_bkd.yzx+vec3(33.33f)));let _bke=ea.x;let _bkf=ea.y;let _bkg=ea.z;return fract((_bke+_bkf)*_bkg);}
fn b_eg(ec:vec2f,ed:vec2<i32>)->vec2f{return vec2f(vec2<i32>(ec)+ed);}
fn b_em(eh:vec2f)->f32{let ej=floor(eh);let ek=fract(eh);let el=(ek*ek)*(vec2(3f)-(2f*ek));let _cja=b_eg(ej,vec2<i32>(0i,0i));let _cjb=b_eb(_cja);let _cjc=b_eg(ej,vec2<i32>(1i,0i));let _cjd=b_eb(_cjc);let _cje=b_eg(ej,vec2<i32>(0i,1i));let _cjf=b_eb(_cje);let _cjg=b_eg(ej,vec2<i32>(1i,1i));let _cjh=b_eb(_cjg);return mix(mix(_cjb,_cjd,el.x),mix(_cjf,_cjh,el.x),el.y);}
fn b_ep(en:f32)->f32{return 1f-smoothstep(.5f,1f,en);}
fn b_ev(eq:vec2f,er:vec2f)->f32{let _cji=b_ep(max(er.x,er.y)*.5f);if(_cji<=0f){return .5f;}
let _bkq=b_em(eq);return .5f+((_bkq-.5f)*_cji);}
fn b_ez(ew:vec2f)->f32{let ey=smoothstep(.36f,.64f,ew.x*ew.x);return ey;}
fn b_ff(fa:f32,fb:f32)->f32{let fe=fa/max(fb,.0001f);return(smoothstep(0f,.0001f,fb)*smoothstep(1f,2.5f,fe))*(.67f+(.33f*smoothstep(2.5f,20f,fe)));}
fn b_fk(fg:f32,fh:f32)->f32{return fg*(1f+(2.5f*fh));}
fn b_ft(fl:f32,fm:f32,fn_:f32)->f32{let fr=smoothstep(.032f,.085f,fm)*smoothstep(.08f,.28f,fl);let fs=min(.003f+((.031f+(.021f*fr))*fn_),.055f);let _bkr=b_ff(fl,fm);return(_bkr*smoothstep(0f,.02f,fm))*fs;}
fn b_gk(fu:f32,fv:f32,fw:f32,fx:f32,fy:f32,fz:f32)->f32{let gg=clamp((fu-fw)/max(fx,.000001f),0f,1f);let gh=(gg*gg)*(3f-(2f*gg));if(fy>0f){let gi=clamp((max(fv,0f)-fy)/max(fz,.000001f),0f,1f);let gj=1f-((gi*gi)*(3f-(2f*gi)));return select(gj,gh*gj,fw>0f);}
return select(0f,gh,fw>0f);}
fn b_gp(gl:f32,gm:f32)->f32{return select(0f,1f-smoothstep(gm,max(2f*gm,.000001f),gl),gm>0f);}
fn b_gy(gq:f32,gr:f32)->f32{let gu=clamp(gr,0f,1f);let gv=max(gq,0f);let gw=max(.0066f,.45f*gv);let gx=max(.0066f*(.32f+(.75f*gu)),(.45f*gv)*(.04f+(1.03f*gu)));return gx/gw;}
fn b_he(gz:f32,ha:f32)->vec2f{let hd=clamp(gz*12f,.36f,1.44f);return vec2f(hd,(hd*1.3333334f)*((1f+ha)/4.44f));}
fn b_hh(hf:vec4f)->vec4f{return hf+(.38f*vec4f(0f,hf.x,0f,hf.z));}
fn b_hq(hi:vec4f)->vec4f{let hl=hi.xz;let hm=hi.yw;let hn=vec2f(.3f,2.1f);let ho=.02f*sin((8.377581f*(hm+(.31f*hl)))+hn);let hp=-.015f*sin((8.377581f*(hl-(.41f*hm)))+hn);return hi+vec4f(ho.x,hp.x,ho.y,hp.y);}
fn b_ht(hr:vec2f)->vec2f{return vec2f((.8f*hr.x)-(.6f*hr.y),(.6f*hr.x)+(.8f*hr.y));}
fn b_hw(hu:vec2f)->f32{return min(.48f/hu.y,1f);}
fn b_io(hx:vec2f,hy:f32,hz:f32,ia:vec2f)->vec4f{let if_=hx*hz;let ig=smoothstep(.08f,.28f,hz);let _cjj=b_ht(vec2f(dot(if_,vec2f(.62f,-.48f)),(hy*.58f)+11.3f));let _cjk=b_em(_cjj);let ih=_cjk-.5f;let _cjl=b_ht(vec2f(dot(if_,vec2f(-.44f,.66f))+7.1f,hy*.52f));let _cjm=b_em(_cjl);let ii=_cjm-.5f;let ij=vec2f(.24f*ih,.22f*ii)*ig;let _cjn=b_ht(vec2f(dot(if_,vec2f(5.1f,3.7f)),hy*2.3f));let _cjo=b_em(_cjn);let ik=_cjo-.5f;let il=((if_/vec2(ia.x))+vec2(.114f*ik))+vec2(ij.x);let _bky=b_hw(ia);let im=(hy/ia.y)+(((.19f*ik)+ij.y)*_bky);let in=.32f*(.36f/ia.x);let _cjp=b_hq(vec4f(il.x,im+(in*if_.y),il.y+.37f,(im-(in*if_.x))+.57f));return _cjp;}
fn b_jk(ip:vec2f,iq:f32,ir:f32,is:vec2f,it:f32)->vec4f{var jj:vec4f;let _bla=b_io(ip,iq,ir,is);jj=_bla;let iz=clamp(it,0f,1f)*smoothstep(.035f,.12f,ir);if(iz>.001f){let ja=ip*ir;let jb=dot(ja,vec2f(3.4f,-2.6f))+(iq*1.9f);let jc=dot(ja,vec2f(2.1f,3.1f))-(iq*1.35f);let jd=smoothstep(.28f,.92f,sin(jc)*sin((jb*.65f)+1.1f));let je=((.105f*iz)*jd)*cos(jb);let _blb=b_hw(is);let jf=(((-.072f*_blb)*iz)*jd)*sin(jc);let jg=dot(ja,vec2f(-2.8f,3.6f))+(iq*1.15f);let jh=smoothstep(.42f,.96f,cos(jg)*sin((iq*2.4f)-(jb*.4f)));let ji=((.068f*iz)*jh)*sin(jg);let _blc=jj;jj=_blc+vec4f(je+ji,jf,-(je+ji),jf);}
let _bld=jj;return _bld;}
fn b_kd(jl:vec2f,jm:vec2f)->vec3f{let jp=floor(jl);let jq=fract(jl);let _cjq=b_eg(jp,vec2<i32>(0i,0i));let _cjr=b_eb(_cjq);let _cjs=b_eg(jp,vec2<i32>(1i,0i));let _cjt=b_eb(_cjs);let _cju=b_eg(jp,vec2<i32>(0i,1i));let _cjv=b_eb(_cju);let _cjw=b_eg(jp,vec2<i32>(1i,1i));let _cjx=b_eb(_cjw);let jv=(jq*jq)*(vec2(3f)-(2f*jq));let jw=(6f*jq)*(vec2(1f)-jq);let jx=mix(vec2f(_cjr,_cjv),vec2f(_cjt,_cjx),jv.x);let jy=mix(jx.x,jx.y,jv.y);let jz=jw*vec2f(mix(_cjt-_cjr,_cjx-_cjv,jv.y),jx.y-jx.x);let ka=jm*jm;let kb=vec2(1f)/(vec2(1f)+(.13461539f*ka));let kc=vec2(1f)/(vec2(1f)+(.41666666f*ka));return vec3f(.5f+(((jy-.5f)*kb.x)*kb.y),(jz*kc)*kb.yx);}
fn b_la(ke:vec2f,kf:f32,kg:vec2f,kh:vec2f)->vec3f{var kz:vec3f;let km=kh/vec2(kf);let kn=km*vec2f(1.65f,.23f);let ko=kg*kn;let _cjy=b_ep(.5f*max(ko.x,ko.y));if(_cjy<=0f){return vec3(0f);}
let _bln=b_kd(ke*kn,ko);kz=_cjy*vec3f(_bln.x-.5f,_bln.y,.14f*_bln.z);let kr=kg*(2.7f*km);let _cjz=b_ep(.5f*max(kr.x,kr.y));if(_cjz>0f){let _cka=b_kd(ke*(2.7f*km),kr);let _blq=kz;kz=_blq+(_cjz*vec3f(.21f-smoothstep(.62f,.92f,_cka.x),-.55f*_cka.yz));let ku=km*vec2f(13f,4f);let kv=kg*ku;let _blr=b_ep(max(kv.x,kv.y));if(_blr>0f){let kx=(ke*ku)+vec2f(1.8f*_cka.x,_bln.x);let _bls=b_kd(kx,kv);let _blt=kz;kz=_blt+(_blr*vec3f(1.8f*(_bls.x-.5f),_bls.y,.31f*_bls.z));}
}
let _blu=kz;return _blu;}
fn b_mg(lb:vec2f,lc:vec2f,ld:f32,le:f32,lf:f32,lg:vec2f)->vec3f{var mf:vec3f=vec3(0f);let ln=le*(1f-(.92f*lf));let lo=lg/vec2f(.36f,.48f);let lp=mix(vec2f(42f,290f),vec2f(225f,38f),ln)*lo;let lq=lc*lp;let _ckb=b_ep(.85f*max(lq.x,lq.y));if(_ckb>0f){let _blw=b_kd(lb*lp,lq);let _ckc=b_ep(1.6f*max(lq.x,lq.y));let lu=_blw.x-.5f;let lv=mix(lu,(.19f-abs(lu))*1.4f,.55f*_ckc);let lw=mix(1f,1.35f*clamp(-(lu)*6f,-1f,1f),.45f*_ckc);let _bly=mf;mf=_bly+(_ckb*vec3f(lv,(_blw.y*lw)*mix(.3f,.82f,ln),(_blw.z*lw)*mix(.72f,.26f,ln)));}
let lx=mix(vec2f(175f,620f),vec2f(620f,230f),ln)*lo;let ly=lc*lx;let _ckd=b_ep(.95f*max(ly.x,ly.y));let lz=_ckd*(1f-smoothstep(.00035f,.0014f,ld));if(lz>0f){let _cke=b_kd((lb*lx)+vec2f(7.3f,13.1f),ly);let _bmb=mf;mf=_bmb+(lz*vec3f(2.15f*(_cke.x-.5f),1.15f*_cke.y,.82f*_cke.z));}
let mb=mix(vec2f(460f,1420f),vec2f(1480f,520f),ln)*lo;let mc=lc*mb;let _ckf=b_ep(.95f*max(mc.x,mc.y));let md=_ckf*(1f-smoothstep(.00018f,.00072f,ld));if(md>0f){let _ckg=b_kd((lb*mb)+vec2f(-19.4f,27.8f),mc);let _bme=mf;mf=_bme+(md*vec3f(1.95f*(_ckg.x-.5f),_ckg.y*mix(.55f,1.32f,ln),_ckg.z*mix(1.2f,.48f,ln)));}
let _bmf=mf;return _bmf;}
fn b_mv(mh:vec3f,mi:vec3f,mj:vec3f,mk:f32)->f32{let mp=saturate(dot(mh,mj));let mq=saturate(dot(mh,mi));let mr=max(0f,dot(mi,mj)-(mp*mq));let ms=(.36f*mk)*mk;let mt=1f-((.5f*ms)/(ms+.33f));let mu=(.45f*ms)/(ms+.09f);return mt+((mu*mr)/max(.22f,max(mp,mq)));}
fn b_nc(mw:f32,mx:f32)->f32{let na=1f/max(mw,.18f);let nb=max(1f-(mx*mx),.0001f);return((2f+na)*pow(nb,.5f*na))/6.2831855f;}
fn b_oh(nd:vec2f,ne:vec2f,nf:f32,ng:vec2f)->vec3f{let nl=vec2f(11f,14f)*(ng/vec2f(.36f,.48f));let nm=max(ne.x*nl.x,ne.y*nl.y);let _ckh=b_ep(nm*1.15f);if(_ckh<=0f){return vec3f(.038f,0f,0f);}
let np=nd*nl;let nq=floor(np);let _cki=b_eb(nq+vec2f(89.2f,23.4f));let nr=smoothstep(.68f,.82f,_cki);if(nr<=0f){return vec3f(mix(.038f,0f,_ckh),0f,0f);}
let _ckj=b_eb(nq+vec2f(17.3f,41.9f));let _ckk=b_eb(nq+vec2f(53.1f,11.7f));let nu=((np-nq)-vec2(.5f))-(.16f*(vec2f(_ckj,_ckk)-vec2(.5f)));let nv=dot(nu,nu);if(nv>.17f){return vec3f(mix(.038f,0f,_ckh),0f,0f);}
let nw=sqrt(nv);let nx=atan2(nu.y,nu.x);let ny=_ckj*6.2831855f;let nz=((1f+(.18f*cos((5f*nx)+ny)))+(.12f*sin((9f*nx)-ny)))+(.1f*clamp(nf,-.5f,.5f));let oa=(.16f+(.13f*_ckk))*nz;let ob=max(nm*.95f,oa*.22f);let oc=1f-smoothstep(oa-ob,oa+(.4f*ob),nw);let od=smoothstep(oa*.55f,oa*.88f,nw)*oc;let oe=oc*((.72f+(.35f*od))+(.22f*clamp(nf,-.4f,.4f)));let of_=nu/vec2(max(nw,.02f));let og=((od*(1f-smoothstep(oa*.84f,oa+(.35f*ob),nw)))*nr)*_ckh;return vec3f(mix(.038f,saturate(oe)*nr,_ckh),of_.x*og,of_.y*og);}
fn b_pa(oi:vec4f,oj:f32,ok:vec4f,ol:f32,om:vec2f,on:vec2f,oo:f32)->vec3f{var oz:vec3f=vec3(0f);let _ckl=b_em(vec2f(dot(on,vec2f(.72f,-.54f)),(oo*.65f)+4.3f));let _ckm=b_em(vec2f(dot(on,vec2f(-.48f,.86f))+13.7f,oo*1.35f));let oy=smoothstep(.32f,.78f,(.65f*_ckl)+(.35f*_ckm));if(oy<=.005f){return vec3(0f);}
if(oj<1f){let _bmm=b_oh(oi.xy,ok.xy,ol,om);oz=_bmm;}
if(oj>0f){let _bmn=oz;let _bmo=b_oh(oi.zw,ok.zw,ol,om);oz=mix(_bmn,_bmo,oj);}
let _bmp=oz;return _bmp*oy;}
fn b_rf(pb:f32,pc:f32,pd:f32,pe:f32,pf:f32,pg:f32,ph:f32,pi:f32,pj:f32,pk:f32,pl:f32,pm:vec2f,pn:f32,po:vec2f)->Baf{var rc:bool;var rd:bool;var re:bool;let qd=clamp(pl,0f,1f);let qe=smoothstep(-.42f,.65f,-(pe));let qf=(smoothstep(.1f,.82f,pe)*smoothstep(.45f,2.8f,pb))*pj;let qg=smoothstep(.12f,.7f,pd);let qh=smoothstep(.018f,.095f,pc);let qi=qh*(1f-smoothstep(.2f,(2.6f+pc)+(1.5f*qd),pb));if(qi<=0f){rc=pi<=.001f;}else{rc=false;}
let _bmq=rc;if _bmq{rd=pb>.36f;}else{rd=false;}
let _bmr=rd;if _bmr{re=qf<=.01f;}else{re=false;}
let _bms=re;if _bms{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let qj=vec2f(dot(pm,vec2f(.76f,-.65f)),pn)*4.4f;let _ckn=b_ev(qj,po*4.4f);let ql=vec2f(dot(pm,vec2f(-.55f,.83f))+3.7f,pn)*14f;let _cko=b_ev(ql,po*14f);let _ckp=b_ev(vec2f(dot(pm,vec2f(.82f,.57f))*12f,pn*1.15f),vec2f(po.x*12f,po.y*1.15f));let qo=clamp(((.46f*qe)+(.86f*qg))+(.8f*qd),0f,1f);let qp=((((_ckn+(.24f*(_cko-.5f)))+(.34f*pg))+(.32f*(1f-ph)))+(.2f*pk))+(.42f*qd);let qq=smoothstep(.32f,.78f,qp);let qr=clamp((((qi*qo)*pj)*qq)*(((.44f+(.38f*(1f-pf)))+(.36f*qg))+(.48f*qd)),0f,.84f);let qs=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_ckn)+(.3f*_cko))+(.25f*qg),0f,1f));let qt=smoothstep(.26f,.84f,_ckp)*smoothstep(.02f,.14f,pc);let qu=clamp((((.62f*pi)*(.5f+(.5f*_ckp)))+((((qi*(1f-ph))*.28f)*qt)*(.55f+(.45f*qe))))+((((qh*qe)*.14f)*qt)*(1f-smoothstep(1.2f,6f,pb))),0f,.56f);let qv=(.23f+(.12f*_ckn))+(.16f*qd);let qw=smoothstep(.015f,.085f,pc)*(1f-smoothstep(.01f,qv,pb));let qx=(smoothstep(.01f,.1f,pc)*(1f-smoothstep(.12f,(.85f+pc)+(.5f*qd),pb)))*saturate(((.65f+pg)+(1f-pf))+(.45f*qd));let qy=clamp(max(qx,max(.76f*qw,.52f*qu)),0f,1f);let qz=vec3(1f)+((qf*((.09f*smoothstep(.35f,.85f,_ckn))*(1f-pg)))*vec3f(1.05f,1f,.92f));let ra=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qw);let rb=vec3(1f-(.4f*qu));return Baf((qz*ra)*rb,qs,qr,qy,qu);}
fn b_rk(rg:f32,rh:f32)->f32{return 1f-pow(1f-rg,(4f*rh)*rh);}
fn b_sp(rl:vec3f,rm:f32,rn:f32,ro:f32,rp:f32,rq:f32,rr:f32,rs:vec4f,rt:f32)->vec4f{var sn:vec3f;var so:f32;sn=rl;so=rr;if(rq>0f){let sd=saturate(-2.4f*rm)*rq;let se=saturate(2.8f*rm)*rq;let sf=dot(rl,vec3f(.3f,.6f,.1f));let sg=(sd*smoothstep(.94f,.3f,rn))*rp;let sh=vec3f(.3f,.135f,.055f)*clamp((sf*3.4f)+.26f,.3f,1.45f);let _bmw=sn;sn=mix(_bmw,sh,.54f*sg);let si=clamp(rs.w,0f,1f);let sj=1f-(.55f*clamp(rt,0f,1f));let sk=clamp(((si*sg)*sj)*1.15f,0f,.92f);let _bmx=sn;sn=mix(_bmx,rs.xyz,sk);let _bmy=so;let _bmz=so;so=mix(_bmy,clamp(_bmz-.22f,.54f,.8f),.78f*sk);let _bna=sn;sn=_bna*(vec3(1f)-(sd*vec3f(.11f,.2f,.28f)));let sl=1f+(.45f*clamp(rt,0f,1f));let sm=(vec3(sf*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _bnb=sn;sn=mix(_bnb,sm,clamp((.28f*sl)*se,0f,.52f));let _bnc=so;so=mix(_bnc,clamp(.9f+(.06f*clamp(rt,0f,1f)),.9f,.97f),se);let _bnd=sn;sn=_bnd*(1f+((rq*rp)*clamp(.2f*ro,-.18f,.22f)));}
let _bne=sn;let _bnf=so;return vec4f(_bne,_bnf);}
fn b_tk(sq:f32,sr:f32,ss:f32,st:f32,su:f32,sv:f32,sw:f32,sx:f32,sy:f32)->f32{let ti=saturate(-1.85f*sq);let tj=st+(su*(((ti*(.5f+(.5f*sv)))-(1.4f*sq))+(.36f*ss)));return saturate((mix(tj,sr,sw)+((.55f*su)*sx))-(.28f*sy));}
fn b_tt(tl:f32,tm:f32,tn:f32,to:f32)->f32{let _bng=b_ft(tl,tm,tn);return(1.8f*to)*_bng;}
fn b_tw(tu:f32)->f32{return smoothstep(.14f,.24f,tu);}
fn b_ud(tx:f32,ty:f32,tz:f32)->f32{let _bnh=b_tw(tz);return(_bnh*smoothstep(.025f,.065f,tx))*smoothstep(.005f,.01f,ty);}
fn b_ug(ue:f32)->f32{return max(4f*ue,.005f);}
fn b_un(uh:f32,ui:vec2f,uj:f32)->f32{return log2(max(((.75f*uh)*uj)/min(ui.x,ui.y),1f));}
fn b_us(uo:f32,up:f32)->f32{return uo/max(.0066f,.45f*up);}
fn b_vk(ut:f32,uu:f32,uv:f32,uw:f32,ux:f32,uy:f32,uz:f32)->f32{let vh=min(ux,.085f)*smoothstep(.015f,.11f,uw);let vi=smoothstep(.6f,2f,uu/max(uv,.000001f));let vj=mix(1f-smoothstep(3.5f,8f,ut),vi,uz);let _ckq=b_ep(uv/max(.0001f,.84f*vh));return(vj*_ckq)*smoothstep(.32f,.88f,uy);}
fn b_vt(vl:f32,vm:f32,vn:f32,vo:f32)->f32{return mix(vn,vo,vl/max(vl-vm,.000001f));}
fn b_wd(vu:f32,vv:f32,vw:f32,vx:f32)->f32{let wc=(vu-vv)-(vw*vx);return smoothstep(.025f,.12f+(vw*.13f),wc);}
fn b_wn(we:f32,wf:f32,wg:f32,wh:f32)->f32{let wm=((we*wf)*smoothstep(0f,.22f,wg))*wh;return 1f-(.72f*wm);}
fn b_ws(wo:vec3f)->vec2f{var wr:u32;let wq=bitcast<vec3<u32>>(vec3<i32>(wo));wr=(((wq.x*2654435769u)+(wq.y*2246822507u))+(wq.z*3266489909u))+1757159915u;let _bnj=wr;let _bnk=wr;wr=(_bnj^(_bnk>>16u))*2146121005u;let _bnl=wr;let _bnm=wr;wr=(_bnl^(_bnm>>15u))*2221713035u;let _bnn=wr;let _bno=wr;wr=_bnn^(_bno>>16u);let _bnp=wr;let _bnq=wr;return vec2f(f32(_bnp&4095u),f32(_bnq>>20u))/vec2(4096f);}
fn b_wv(wt:vec2f)->f32{return fract((wt.x*91.6875f)+(wt.y*13.875f));}
fn b_xu(ww:vec3f,wx:vec3f,wy:bool)->Bal{var xj:f32=4096f;var xk:f32=4096f;var xl:vec3f=vec3(0f);var xm:vec3f=vec3(0f);var xn:f32=0f;var xo:i32=-1i;var xp:i32;var xq:i32;var xr:vec3f;var xs:f32;var xt:f32;let xc=vec3<i32>(floor(ww));loop{let _bnr=xo;if(_bnr<=1i){}else{break;}
{xp=-1i;loop{let _bnt=xp;if(_bnt<=1i){}else{break;}
{xq=-1i;loop{let _bnv=xq;if(_bnv<=1i){}else{break;}
{let _bnw=xq;let _bnu=xp;let _bns=xo;let xd=vec3f(xc+vec3<i32>(_bnw,_bnu,_bns));xr=vec3f();xs=f32();xt=f32();if wy{let _boa=b_ws(xd);xr=vec3f(_boa,fract((_boa.x*43.6875f)+(_boa.y*71.3125f)));xs=mix(.72f,1.28f,fract((_boa.x*17.3125f)+(_boa.y*31.125f)));let _bob=b_wv(_boa);xt=_bob;}else{let _ckr=b_eb(xd.xy+(vec2f(37f,17f)*xd.z));let _cks=b_eb((xd.xy+(vec2f(11f,29f)*xd.z))+vec2f(53.1f,91.7f));xr=vec3f(_ckr,_cks,fract((_ckr*43.7f)+(_cks*71.3f)));xs=mix(.72f,1.28f,fract((_ckr*17.3f)+(_cks*31.1f)));xt=fract((_ckr*91.7f)+(_cks*13.9f));}
let _boe=xr;let xh=(((xd+vec3(.15f))+(.7f*_boe))-ww)*wx;let _bof=xs;let _bog=xs;let xi=dot(xh,xh)/(_bof*_bog);let _boh=xj;if(xi<_boh){let _boi=xj;xk=_boi;let _boj=xl;xm=_boj;xj=xi;xl=xh;let _bok=xt;xn=_bok;}else{let _bol=xk;if(xi<_bol){xk=xi;xm=xh;}
}
}
continuing{let _bnx=xq;xq=_bnx+1i;}
}
}
continuing{let _bny=xp;xp=_bny+1i;}
}
}
continuing{let _bnz=xo;xo=_bnz+1i;}
}
let _bom=xk;let _bon=xj;let _boo=xm;let _bop=xl;let _boq=xn;let _bor=xl.z;let _bos=xm;let _bot=xl;let _bou=xm;return Bal((.5f*(sqrt(_bom)-sqrt(_bon)))/max(length(_boo-_bop),.001f),_boq,_bor/max(wx.z,.001f),_bos,_bot-_bou);}
fn b_xz(xv:f32,xw:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xv))*(1f-smoothstep(0f,.35f,xw)));}
fn b_ye(ya:f32,yb:f32)->f32{return smoothstep(.012f,.032f,ya)*(1f-(.8f*yb));}
fn b_yg()->f32{let _bov=u.az.z;let _bow=u.az.y;let _box=u.az.x;let yf=(_bov*smoothstep(0f,.001f,_bow))*smoothstep(0f,1f,_box);let _boy=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(yf+_boy));}
fn b_yv(yh:vec3f,yi:vec3f,yj:f32,yk:f32,yl:f32,ym:f32)->Bch{let yt=normalize(yi.yz);let _boz=b_he(yk,yl);let _bpa=b_jk(yt,yi.x,yj,_boz,ym);let _ckt=dpdx(yh);let _cku=dpdy(yh);let _ckv=dpdx(yi);let _ckw=dpdy(yi);let _ckx=dpdx(yt);let _cky=dpdy(yt);let _ckz=dpdx(_bpa);let _cla=dpdy(_bpa);return Bch(_ckt,_cku,_ckv,_ckw,_ckx,_cky,_bpa,_ckz,_cla,yl);}
fn b_za(yw:f32,yx:f32)->f32{let _bpj=u.aw.x;let _bpk=u.aw.y;let _bpl=u.aw.z;let _bpm=u.aw.w;let _bpn=b_gk(yw,yx,_bpj,_bpk,_bpl,_bpm);return _bpn;}
fn b_ze(zb:f32)->f32{var zd:bool;let _bpo=u.an.w;let _bpp=u.an.w;let _bpq=u.av.w;let _bpr=u.aw.x;if!(_bpr>0f){let _bps=u.aw.z;zd=_bps>0f;}else{zd=true;}
let _bpt=zd;return select(_bpo,mix(_bpp,_bpq,zb),_bpt);}
fn b_zh(zf:f32)->f32{return smoothstep(.004f,.015f,zf);}
fn b_zm(zi:f32,zj:f32)->f32{let _bpu=u.an.x;let _bpv=b_yg();let _bpw=b_ud(zi,_bpu,zj*_bpv);return _bpw;}
fn b_zn()->f32{let _bpx=u.bc.x;let _bpy=u.bc.z;let _bpz=u.bc.w;return(.2f*smoothstep(0f,.01f,_bpx))*(_bpy+_bpz);}
fn b_zu(zo:f32,zp:f32,zq:f32)->f32{let _bqa=u.bf.w;let _bqb=b_fk(zo,_bqa);let _bqc=u.an.x;let _bqd=u.ao.z;let _bqe=b_zn();let _clb=b_tt(_bqb,_bqc,zp,_bqd*(1f+(_bqe*(1f-zq))));return _clb;}
fn b_zy(zv:f32)->f32{var zx:f32=0f;let _bqg=zx;return _bqg;}
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->vec2f{return vec2f(mix(zz,aaa,aab),aab);}
fn b_aat(aai:vec4f,aaj:f32,aak:i32,aal:f32)->f32{var aas:f32=0f;let _bqh=b_hh(aai);if(aaj<1f){let _clc=textureSampleLevel(bark_atlas_a,bark_repeat,_bqh.xy,aal);aas=_clc.z;}
if(aaj>0f){let _cld=textureSampleLevel(bark_atlas_a,bark_repeat,_bqh.zw,aal);let aar=_cld.z;let _bqk=aas;let _bql=b_aah(_bqk,aar,aaj,aai.y);aas=_bql.x;}
let _bqm=aas;return _bqm-.5019608f;}
fn b_abm(aau:vec4f,aav:vec4f,aaw:f32,aax:i32,aay:f32,aaz:f32)->f32{var abj:f32;var abk:f32=0f;var abl:i32=1i;let _bqn=b_aat(aau,aaw,aax,aay);abj=.49803922f-_bqn;loop{let _bqp=abk;if(_bqp<1f){}else{break;}
{let _bqo=abl;let abh=min(1f,f32(_bqo)*aaz);let _bqr=b_aat(aau-(abh*aav),aaw,aax,aay);let abi=(.49803922f-abh)-_bqr;if(abi<=0f){let _bqs=abj;let _bqt=abk;let _bqu=b_vt(_bqs,abi,_bqt,abh);abk=_bqu;break;}
abj=abi;abk=abh;}
continuing{let _bqq=abl;abl=_bqq+1i;}
}
let _bqv=abk;return _bqv;}
fn b_acg(abn:vec4f,abo:vec4f,abp:f32,abq:i32,abr:f32,abs_:f32,abt:f32)->f32{var ace:f32=0f;var acf:i32=1i;let acb=.49803922f-abs_;loop{let _bqw=acf;if(_bqw<=3i){}else{break;}
{let _bqx=acf;let _bqy=acf;let acc=.075f*f32(_bqx*_bqy);let _bra=b_aat(abn+(acc*abo),abp,abq,abr);let _brb=ace;let _brc=b_wd(_bra,acb,acc,abt);ace=max(_brb,_brc);}
continuing{let _bqz=acf;acf=_bqz+1i;}
}
let _brd=ace;return _brd;}
fn b_aeu(ach:vec3f,aci:f32,acj:vec3f,ack:vec3f,acl:vec2f,acm:f32,acn:f32,aco:f32,acp:f32,acq:i32,acr:f32,acs:Bch)->Bdd{var aer:f32=0f;var aes:f32=0f;var aet:bool;let adf=acs.bx;let adg=acs.by;let adh=normalize(ach.yz);let adi=acs.cd;let adj=acs.ce;let adk=acs.cf;let _bre=u.bg;let adl=_bre.xyz-acj;let adm=normalize(adl);let adn=dot(adm,ack);let ado=max(acl.x,acl.y);let adp=length(adl);let _brf=b_ud(aci,acp,acn);let _brg=b_tw(acn);let _brh=b_vk(adp,acm,ado,aci,acp,adn,_brg);let adr=(1f-(_brf*(1f-aco)))*_brh;let _cle=b_ep(ado/max(.84f*acp,.0001f));let ads=mix(adr,_cle,_brf);if((acm*max(adr,ads))<=0f){return Bdd(ach,adi,1f);}
let adt=cross(adg,ack);let adu=cross(ack,adf);let adv=dot(adf,adt);let adw=sign(adv)/max(abs(adv),.0000000001f);let adx=vec2f(dot(adm,adt),dot(adm,adu))*((adw*acm)/max(adn,.38f));let ady=((adj*adx.x)+(adk*adx.y))*adr;let _brj=b_ez(adh);let aea=1f-smoothstep(2.8f,4.5f,adp);let _brk=b_he(acp,acs.cg);let _clf=textureDimensions(bark_atlas_a,0i);let aec=max(acl.x/_brk.x,acl.y/_brk.y)*f32(_clf.x);let aed=log2(max(max(1f,acm/.006f),4f*adp));let aee=log2(max(1f,2f*adp));let aef=max(mix(aed,aee,aea),log2(max(1f,aec)));let aeg=mix(8f,12f,smoothstep(.012f,.042f,acm));let aeh=mix(4f,aeg,aea);let aei=1f/aeh;if(adr>0f){let _clg=b_abm(adi+(.49803922f*ady),ady,_brj,acq,aef,aei);aer=_clg;}else{let _brm=b_aat(adi,_brj,acq,aef);aer=.49803922f-_brm;}
let _brn=aer;let aek=select(0f,_brn-.49803922f,adr>0f);let ael=adi-(aek*ady);let _bro=u.bh;let aem=_bro.xyz;let aen=dot(ack,aem);if(aen>0f){aet=acr>0f;}else{aet=false;}
let _brp=aet;if _brp{let aeo=vec2f(dot(aem,adt),dot(aem,adu))*(adw*acm);let aep=(adj*aeo.x)+(adk*aeo.y);let _brq=aer;let _brr=b_acg(ael,aep,_brj,acq,aef,_brq,aen);aes=_brr;}
let aeq=ach-(((acs.bz*adx.x)+(acs.ca*adx.y))*(aek*adr));let _brs=aes;let _brt=b_wn(acr,ads,aen,_brs);return Bdd(aeq,ael,_brt);}
fn b_aez(aev:f32)->f32{let aex=1.1f*aev;if(aex<.1f){return(5f*aex)*aex;}
let aey=max(aex-1f,0f);return(aex-.05f)-((5f*aey)*aey);}
fn b_afe(afa:f32,afb:f32)->f32{return clamp(((1.1f*afa)-afb)/.1f,0f,1f);}
fn b_afi(aff:f32)->f32{let afh=clamp(aff,0f,1f);return(((afh*afh)*afh)*(1f-(.5f*afh)))+max(aff-1f,0f);}
fn b_afu(afj:f32,afk:f32,afl:f32)->f32{let afp=max(afl,.001f);if(afk<.001f){return smoothstep(-1f-afp,-1f+afp,afj)*(1f-smoothstep(1f-afp,1f+afp,afj));}
let afq=afj+(.5f*afk);let afr=afj-(.5f*afk);let _clh=b_afi(((afq+1f)+afp)/(2f*afp));let _cli=b_afi(((afr+1f)+afp)/(2f*afp));let afs=_clh-_cli;let _clj=b_afi(((afq-1f)+afp)/(2f*afp));let _clk=b_afi(((afr-1f)+afp)/(2f*afp));let aft=_clj-_clk;return((2f*afp)*(afs-aft))/afk;}
fn b_ahu(afv:vec2f,afw:f32,afx:f32,afy:vec2f,afz:vec4f,aga:vec2<i32>)->vec2f{var ahq:vec2f=vec2(1f);var ahr:i32;var ahs:i32;var aht:i32;let agh=.5f*afz.y;let agi=.06f*afz.y;let agj=agh/.8f;let agk=max(1f/max(afz.x,.001f),agi/.3f);let _cll=b_aez(.8f);let agm=((((_cll*.406f)*5.3333335f)*.8f)*.8f)*(agi/agk);let agn=vec2(1f-exp(-(agm)));let _clm=b_ep(max(afy.x/min(.5f*afx,afz.y),afy.y/agk));if(_clm<=0f){return agn;}
let agp=vec3f((afv*afx)/vec2(agj),afw/agk);let agq=vec3<i32>(floor(agp));let agr=vec2f(-(afv.y),afv.x);let ags=min(i32(ceil(((.5f*afy.x)/agj)+.8f)),aga.x);let agt=fract(agp.z);let agu=(((.5f*afy.y)/agk)+.15f)+((1.15f*agi)/agk);let agv=vec2<i32>(max(i32(ceil((agt-agu)-.5f)),-(aga.y)),min(i32(floor((agt+agu)-.5f)),aga.y));if(agv.x>agv.y){return agn*(1f-_clm);}
let agw=afx/agj;ahr=-(ags);loop{let _bsa=ahr;if(_bsa<=ags){}else{break;}
{ahs=-(ags);loop{let _bsc=ahs;if(_bsc<=ags){}else{break;}
{let _bsd=ahs;let _bsb=ahr;let agx=vec2f(agq.xy+vec2<i32>(_bsd,_bsb));if(abs(length(agx+vec2(.5f))-agw)>1.5f){continue;}
aht=agv.x;loop{let _bsg=aht;if(_bsg<=agv.y){}else{break;}
{let _bsh=aht;let agy=vec3f(agx,f32(agq.z+_bsh));let _cln=b_eb((agy.xy+(vec2f(29f,13f)*agy.z))+vec2f(3.1f,47.9f));let _clo=b_eb((agy.xy+(vec2f(17f,37f)*agy.z))+vec2f(71.3f,23.7f));let _clp=b_afe(.8f,fract((_cln*91.7f)+(_clo*13.9f)));if(_clp<=0f){continue;}
let ahc=agy+vec3f(_cln,_clo,.5f+(.3f*(fract((_cln*43.7f)+(_clo*71.3f))-.5f)));let ahd=(ahc-agp)*vec3f(agj,agj,agk);let ahe=mix(.4f,1f,fract((_cln*17.3f)+(_clo*31.1f)));let ahf=dot(ahd.xy,afv)/(agh*ahe);let ahg=sqrt(max(1f-(ahf*ahf),0f));if(ahg<=0f){continue;}
let ahh=(agh*ahe)*ahg;let ahi=(agi*ahe)*ahg;let ahj=dot(ahd.xy,agr)/ahh;let ahk=ahd.z/ahi;let ahl=afy.x/ahh;let ahm=smoothstep(.58f,1f,abs(ahj));let ahn=1f+(((.21f-ahm)*.7f)*(1f-smoothstep(.1f,.7f,ahl)));let _clq=b_afu(ahj,ahl,.065f);let _clr=b_afu(ahk/ahn,afy.y/(ahi*ahn),.15f);let aho=_clq*_clr;let _cls=b_afu(ahj,ahl,.38f);let _clt=b_afu(ahk,afy.y/ahi,1f);let ahp=_cls*_clt;let _bsq=ahq;ahq=_bsq*(vec2(1f)-(vec2f(aho,ahp)*_clp));}
continuing{let _bsi=aht;aht=_bsi+1i;}
}
}
continuing{let _bse=ahs;ahs=_bse+1i;}
}
}
continuing{let _bsf=ahr;ahr=_bsf+1i;}
}
let _bsr=ahq;return mix(agn,vec2(1f)-_bsr,_clm);}
fn b_aie(ahv:vec2f,ahw:f32,ahx:f32,ahy:vec2f)->f32{let _bss=u.az;let _bst=b_ahu(ahv,ahw,ahx,ahy,_bss,b_dw);let aid=_bst.y;let _bsu=u.az.y;let _bsv=u.az.z;return((.03f*_bsu)*_bsv)*aid;}
fn b_aip(aif:vec2f,aig:f32,aih:f32,aii:vec2f)->f32{var ain:bool;var aio:bool;if false{let _bsw=u.az.z;ain=_bsw<=0f;}else{ain=true;}
let _bsx=ain;if!(_bsx){let _bsy=u.az.y;aio=_bsy<=0f;}else{aio=true;}
let _bsz=aio;if _bsz{return 0f;}
let _bta=b_aie(aif,aig,aih,aii);return _bta;}
fn b_aiu(aiq:f32,air:f32)->f32{let _btb=u.bf.w;let _btc=b_fk(aiq,_btb);let _btd=u.an.x;let _bte=b_ft(_btc,_btd,air);let _btf=b_zn();return _bte*(1f+_btf);}
fn b_ajn(aiv:vec2f,aiw:f32,aix:f32,aiy:f32,aiz:vec2f,aja:f32)->f32{let _btg=u.an.x;let _bth=u.bc.y;let _bti=b_he(_btg,_bth);let _btj=b_io(aiv,aiw,aix,_bti);let _btk=b_aiu(aix,aiy);let _clu=textureDimensions(bark_atlas_a,0i);let ajk=max(aiz.x/_bti.x,aiz.y/_bti.y)*f32(_clu.x);let ajl=log2(max(max(1f,_btk/.006f),ajk));let _btl=b_ez(aiv);let _btm=u.bi.x;let _clv=b_aat(_btj,_btl,i32(_btm),ajl);return(_btk*_clv)-aja;}
fn b_alg(ajo:vec3f,ajp:vec3f,ajq:vec3f,ajr:vec3f,ajs:vec3f,ajt:vec3f,aju:vec3f,ajv:f32,ajw:vec2f,ajx:f32,ajy:f32,ajz:vec2f)->vec3f{var ald:bool;var ale:f32;var alf:u32=0u;let _bto=u.bg;let akm=normalize(_bto.xyz-aju);let akn=dot(ajr,akm);let ako=akm-(ajr*akn);let akp=length(ako);if!(akp<.0001f){ald=akn<=0f;}else{ald=true;}
let _btp=ald;if _btp{return ajo;}
let akq=cross(ajt,ajr);let akr=cross(ajr,ajs);let aks=dot(ajs,akq);let akt=sign(aks)/max(abs(aks),.0000000001f);let aku=ako/vec3(akp);let akv=vec2f(dot(aku,akq),dot(aku,akr))*akt;let akw=max((ajw.x+ajw.y)-ajv,0f);let _btq=u.ao.z;ale=((_btq*akw)*akp)/max(akn,.3f);loop{let _btr=alf;if(_btr<2u){}else{break;}
{let _btt=ale;let akx=akv*_btt;let aky=(ajo-(akx.x*ajp))-(akx.y*ajq);let akz=normalize(aky.yz);let _btu=b_aip(akz,aky.x,ajx,ajz);let _btv=b_ajn(akz,aky.x,ajx,ajy,ajz,_btu);let alb=max((ajw.x+ajw.y)-_btv,0f);let _btw=ale;let _btx=u.ao.z;ale=mix(_btw,((_btx*alb)*akp)/max(akn,.3f),.5f);}
continuing{let _bts=alf;alf=_bts+1u;}
}
let _bty=ale;let alc=akv*_bty;return(ajo-(alc.x*ajp))-(alc.y*ajq);}
fn b_alo(alh:f32,ali:f32,alj:f32)->f32{let aln=mix(.15f,1f,smoothstep(1f,2.5f,alh/max(ali,.0001f)));return(alj*aln)*(.32f+(.24f*smoothstep(.01f,.05f,alh)));}
fn b_amc(alp:vec2f,alq:vec2f,alr:vec2f,als:i32,alt:vec2f)->vec2f{let _clw=textureDimensions(bark_atlas_a,0i);let alz=f32(_clw.x);let ama=log2(alz)+(.25f*log2(max(dot(alq,alq)*dot(alr,alr),.000000000000000000000001f)));let _clx=b_ug(0f);let _cly=b_un(_clx,alt,alz);let amb=max(_cly,ama);let _clz=textureSampleLevel(bark_atlas_a,bark_repeat,alp,amb);return(_clz.xy-vec2(.5019608f))*2.007874f;}
fn b_amy(amd:vec2f,ame:vec2f)->vec4f{var amx:vec4f;let amh=vec2f(830f,510f);let _buc=b_kd(amd*amh,ame*amh);let amj=_buc.x-.5f;let amk=vec2f(1460f,215f);let aml=ame*amk;let _cma=b_kd((amd*amk)+(vec2f(.58f,.09f)*amj),aml);let _bue=b_ep(max(aml.x,aml.y));let amo=_bue*(_cma.x-.5f);let _buf=b_ep(max(ame.x*amh.x,ame.y*amh.y));let amq=((_bue*vec2f(.36f,.053f))*_cma.yz)+((_buf*vec2f(.15f,.092f))*_buc.yz);amx=vec4f((.78f*amo)+((.72f*amj)*_buf),amq,0f);let amr=vec2f(1930f,2990f);let ams=ame*amr;let _bug=b_ep(max(ams.x,ams.y));if(_bug>0f){let amu=vec2f(.72f*amj,.85f*amo);let _cmb=b_kd(((amd*amr)+amu)+vec2f(37.1f,16.3f),ams);let amw=smoothstep(.68f,.95f,_cmb.x);let _bui=amx;amx=_bui+(_bug*vec4f(.59f*(_cmb.x-.5f),vec2f(-.11f,-.17f)*_cmb.yz,1.08f*amw));}
let _buj=amx;return _buj;}
fn b_anv(amz:vec2f,ana:f32,anb:f32,anc:vec2f,and:f32)->vec4f{var anu:vec4f=vec4(0f);let anj=amz*anb;let _cmc=b_ev(vec2f(dot(anj,vec2f(319f,248f)),ana*81f),anc*vec2f(405f,81f));let ank=_cmc-.5f;if(and<1f){let _cmd=b_amy(vec2f(anj.x,ana),anc);anu=_cmd*vec4f(1f,-(amz.y),1f,1f);}
if(and>0f){let _cme=b_amy(vec2f(anj.y,ana)+vec2f(.031f,.113f),anc);let _bun=anu;anu=mix(_bun,_cme*vec4f(1f,amz.x,1f,1f),and);}
let anm=ana*37f;let _cmf=b_eb(vec2f(floor(anm),17f));let ano=dot(amz,vec2f(cos(6.283185f*_cmf),sin(6.283185f*_cmf)));let anp=(fract(anm)-(.23f+(.54f*_cmf)))+(.032f*ano);let _bup=anu.x;let anq=(anp*38f)+(.46f*_bup);let _cmg=b_ep(anc.y*1600f);let _bur=anu.x;let anr=(smoothstep(-.32f,.84f,ano)*_cmg)*smoothstep(-.5f,.1f,ank+_bur);let ans=1f-smoothstep(0f,1f,abs(anq));let ant=1f-smoothstep(0f,1f,abs(anq-.85f));let _bus=anu;return _bus+vec4f((.56f*ank)+(anr*((.39f*ant)-(.57f*ans))),0f,(anr*.18f)*(ans-ant),0f);}
fn b_arl(anw:vec3f,anx:Bdd,any_:f32,anz:Bch,aoa:vec3f,aob:f32,aoc:f32,aod:i32,aoe:vec2f,aof:vec3f,aog:f32,aoh:f32,aoi:f32,aoj:f32,aok:f32)->Bcm{var ara:f32;var arb:vec4f=vec4(0f);var arc:vec4f=vec4(0f);var ard:vec4f=vec4(0f);var are:f32;var arf:vec2f;var arg:vec2f=vec2(0f);var arh:vec3f;var ari:vec3f=vec3(0f);var arj:vec3f=vec3(0f);var ark:vec2f;let apa=normalize(anw.yz);let apb=anx.db;let _but=b_ez(apa);ara=_but;let apc=ara;let apd=vec2f(-(apa.y),apa.x);let ape=vec2f(dot(anz.cb,apd),dot(anz.cc,apd));let apf=vec2f(anz.bz.x,anz.ca.x);let apg=((anz.bx*apf.y)-(anz.by*apf.x))*sign((ape.x*apf.y)-(ape.y*apf.x));let aph=anz.ce;let api=anz.cf;let apj=(anz.bx*apf.x)+(anz.by*apf.y);let apk=max(length(anz.bx),length(anz.by));let apl=smoothstep(.0005f,.002f,apk);let apm=1f-(.82f*apl);let apn=max(length(anz.cb),length(anz.cc));let apo=1f-smoothstep(.24f,.85f,apn);let _cmh=textureDimensions(bark_atlas_b);let app=i32(u32(round(log2(f32(_cmh.x))))+1u)-1i;if(apo<=0f){let apq=textureLoad(bark_atlas_b,vec2(0i),app);return Bcm(aoa,0f,1f,vec4f(apq.xy,0f,0f));}
let _buu=b_hh(apb);let _buv=b_hh(aph);let _buw=b_hh(api);let _bux=ara;if(_bux<1f){let _cmi=textureSampleGrad(bark_atlas_a,bark_repeat,_buu.xy,_buv.xy,_buw.xy);arb=_cmi;let _cmj=textureSampleGrad(bark_atlas_b,bark_repeat,_buu.xy,_buv.xy,_buw.xy);ard=_cmj;}
let _bva=arb.z;are=_bva;let _bvb=ara;if(_bvb>0f){let _cmk=textureSampleGrad(bark_atlas_a,bark_repeat,_buu.zw,_buv.zw,_buw.zw);arc=_cmk;let _bvd=arb.z;let _bve=arc.z;let _bvf=ara;let _bvg=b_aah(_bvd,_bve,_bvf,apb.y);ara=_bvg.y;are=_bvg.x;let _bvh=ard;let _cml=textureSampleGrad(bark_atlas_b,bark_repeat,_buu.zw,_buv.zw,_buw.zw);let _bvj=ara;ard=mix(_bvh,_cml,_bvj);}
if(apo<1f){let _cmm=textureLoad(bark_atlas_b,vec2(0i),app);let _bvl=ard;ard=mix(_cmm,_bvl,apo);}
let _bvm=arb;let _bvn=arc;let _bvo=ara;let apw=mix(_bvm,_bvn,_bvo);let _bvp=b_zh(any_);let apy=mix((.45f*apo)*(1f-apl),1f,_bvp);let _bvq=b_fk(any_,aok);let _bvr=b_ff(_bvq,aoj);let apz=(apo*_bvp)*_bvr;let _bvs=are;let aqa=_bvs-.5019608f;let _bvt=arb.x;let _bvu=arc.x;let _bvv=ara;let aqb=vec2f(mix(-(apa.y)*(_bvt-.5019608f),apa.x*(_bvu-.5019608f),_bvv),apw.y-.5019608f)*2.007874f;let aqc=apg-(aoa*dot(aoa,apg));let aqd=aqc*inverseSqrt(max(dot(aqc,aqc),.000000000000000000000001f));let aqe=cross(aoa,aqd);let aqf=aqe*sign(dot(aqe,apj));let aqg=sqrt(max(.02f,1f-dot(aqb,aqb)));let aqh=smoothstep(0f,.002f,aob);let _bvw=b_he(aob,anz.cg);let _bvx=u.bg;let aqj=abs(dot(aoa,normalize(_bvx.xyz-aof)));let aqk=mix(.18f,1f,smoothstep(.1f,.58f,aqj));let aql=mix(.32f,1f,smoothstep(.1f,.54f,aqj));let _bvy=b_alo(any_,aoj,apy);let aqm=max(apz,apo*_bvy)*mix(.32f,aoc,aqh);arf=aqb*(aqm*aqk);if(aoh>0f){let _bvz=b_us(aoi,aob);let aqn=(aoh*apo)*max(_bvz-aqm,0f);let _bwa=ara;if(_bwa<1f){let _bwb=b_amc(_buu.xy,aph.xy,api.xy,aod,_bvw);arg=_bwb*vec2f(-(apa.y),1f);}
let _bwc=ara;if(_bwc>0f){let _bwd=arg;let _bwe=b_amc(_buu.zw,aph.zw,api.zw,aod,_bvw);let _bwf=ara;arg=mix(_bwd,_bwe*vec2f(apa.x,1f),_bwf);}
let _bwg=arf;let _bwh=arg;arf=_bwg+(_bwh*aqn);}
let _bwi=arf.x;let _bwj=arf.y;arh=normalize(((aoa*aqg)+(aqd*_bwi))+(aqf*_bwj));let aqo=abs(aph)+abs(api);let aqp=max(1.15f*aoe.x,.00001f);let _bwk=b_ep(apk/aqp);let aqq=(((aoe.y*apo)*apy)*smoothstep(0f,.001f,aoe.x))*_bwk;if(aqq>0f){let _bwl=ara;if(_bwl<1f){let _bwm=b_la(apb.xy,aqp,aqo.xy,_bvw);ari=_bwm*vec3f(1f,-(apa.y),1f);}
let _bwn=ara;if(_bwn>0f){let _bwo=b_la(apb.zw,aqp,aqo.zw,_bvw);let aqr=_bwo*vec3f(1f,apa.x,1f);let _bwp=ari;let _bwq=ara;ari=mix(_bwp,aqr,_bwq);}
let _bwr=ari;ari=_bwr*aqq;let _bws=ard.z;let _bwt=ari.x;ard.z=_bws+(.28f*_bwt);let _bwu=arh;let _bwv=ari.y;let _bww=ari.z;arh=normalize(_bwu-(.3f*((aqd*_bwv)+(aqf*_bww))));}
let _bwx=u.bg;let aqs=length(_bwx.xyz-aof);let aqt=((((1f-smoothstep(1.4f,2.35f,aqs))*(1f-smoothstep(.0007f,.0016f,apk)))*smoothstep(.18f,.55f,aqj))*apo)*apy;if(aqt>0f){let _bwy=ara;if(_bwy<1f){let _bwz=b_mg(apb.xy,aqo.xy,apk,aqh,aog,_bvw);arj=_bwz*vec3f(1f,-(apa.y),1f);}
let _bxa=ara;if(_bxa>0f){let _bxb=b_mg(apb.zw,aqo.zw,apk,aqh,aog,_bvw);let aqu=_bxb*vec3f(1f,apa.x,1f);let _bxc=arj;let _bxd=ara;arj=mix(_bxc,aqu,_bxd);}
let aqv=smoothstep(.004f,.02f,aob);let aqw=((aqt*mix(.24f,.56f,apz))*mix(.32f,1f,aqv))*(1f-(.44f*aog));let _bxe=ard.z;let _bxf=arj.x;ard.z=_bxe+((.42f*aqw)*_bxf);let _bxg=ard.w;let _bxh=arj.x;ard.w=_bxg+((mix(.26f,.64f,aqv)*aqw)*_bxh);let _bxi=arh;let _bxj=arj.y;let _bxk=arj.z;arh=normalize(_bxi-((.86f*aqw)*((aqd*_bxj)+(aqf*_bxk))));}
let _bxl=ard;ark=(2f*apy)*(_bxl.zw-vec2(.5019608f));let _cmn=b_ep(apk*880f);let aqx=((1f-_bvp)*apo)*_cmn;if(aqx>0f){let aqy=vec2f(any_*(length(anz.cb)+length(anz.cc)),abs(apf.x)+abs(apf.y));let _bxn=b_anv(apa,anw.x,any_,aqy,apc);let _bxo=arh;arh=normalize(_bxo-((aqx*aqk)*((aqd*_bxn.y)+(aqf*_bxn.z))));let _bxp=ark.x;ark.x=_bxp+(aqx*(_bxn.x+_bxn.w));}
let _bxq=arh;let _bxr=ard;let _bxs=ark.x;let _bxt=ark.y;return Bcm(_bxq,((aqa*aqm)*aqh)*aql,mix(1f,apw.w,aqm*aql),vec4f(_bxr.xy,_bxs,_bxt*apm));}
fn b_aso(arm:vec3f,arn:f32,aro:Bcm,arp:Bch,arq:vec2f,arr:vec3f,ars:f32,art:f32,aru:vec4f,arv:f32)->Bcz{var asm_:vec2f=vec2(0f);var asn:bool;let asg=normalize(arm.yz);if(aru.z>0f){asn=aru.y>0f;}else{asn=false;}
let _bxu=asn;if _bxu{let _bxv=b_ahu(asg,arm.x,arn,arq,aru,b_dx);asm_=aru.z*_bxv;}
let ash=1f-smoothstep(.24f,.85f,max(length(arp.cb),length(arp.cc)));let asi=mix(1f,.89f,art*ash)-(.12f*aro.cl.z);let asj=vec3f(1.16f,1f,.76f)*aro.cl.z;let _bxw=asm_.x;let ask=(arr*max(vec3(.16f),vec3(1f)+asj))*(1f+(aru.w*_bxw));let _bxx=asm_.y;let asl=(-.03f*aru.y)*_bxx;let _bxy=b_ez(asg);return Bcz(aro,ask,clamp(ars*asi,.04f,1f),0f,aro.ck*(1f-(.12f*arv)),asl,1f,0f,arp.cd,_bxy,abs(arp.ce)+abs(arp.cf),0f);}
fn b_asw(asp:f32,asq:f32,asr:f32)->f32{let asv=smoothstep(0f,.1f,asq)*(1f-smoothstep(0f,.05f*max(asq,.01f),asr));return asp*(1f-asv);}
fn b_atg(asx:f32,asy:f32,asz:f32)->f32{let atd=max(asz,0f);let ate=((.5208f*exp(-1.744f*atd))+((asx*.2839f)*exp(-2.376f*atd)))+((asy*.3891f)*exp(-1.619f*atd));let atf=((.754f*exp(-1.62f*atd))+((asx*.5795f)*exp(-2.34f*atd)))+((asy*.3038f)*exp(-1.44f*atd));let _bxz=u.bd.x;return mix(ate,atf,_bxz);}
fn b_atl(ath:f32,ati:f32)->f32{return select(ath,ath+(.5f*ati),b_dv);}
fn b_atq(atm:f32,atn:f32)->f32{return atm*atn;}
fn b_att(atr:f32)->f32{let _cmo=b_eb(vec2f(atr*53f,(atr*131f)+11f));return _cmo;}
fn b_auf(atu:f32,atv:f32,atw:f32,atx:f32)->f32{let auc=atv-atu;let aud=sqrt(max((atx*atx)-((.6f*auc)*auc),0f))/auc;if(aud<.001f){return smoothstep(atu,atv,atw);}
let aue=(atw-atu)/auc;let _cmp=b_afi(aue+(.5f*aud));let _cmq=b_afi(aue-(.5f*aud));return(_cmp-_cmq)/aud;}
fn b_aux(aug:f32,auh:f32,aui:f32,auj:f32,auk:vec3f,aul:f32,aum:f32)->f32{let _byd=b_auf(aui,aui+auj,aug,auh);let auv=clamp((aug-aui)/(aui+(2f*auj)),0f,1f);let _cmr=b_auf(aui+auj,aui+(2.2f*auj),aug,auh);let auw=_byd*(1f-_cmr);return(((_byd*aul)+((auk.x*auv)*_byd))+((auk.y*auw)*aul))+(((auk.z*1f)*auw)*smoothstep(0f,.25f,aum));}
fn b_awt(auy:vec2f,auz:f32,ava:f32,avb:f32,avc:vec2f,avd:vec2f,ave:vec4f,avf:vec3f)->Bdj{var awr:f32;var aws:f32;let avo=avf.x;let avp=ave.z;let avq=ave.w;let avr=select(0f,avf.z,b_dv);let _byf=b_atl(avq,avr);let _byg=b_atg(avp,_byf,avf.y);let _byh=b_atq(ave.x,avb);let avu=Bdj(_byg,.5f,.5f,vec3(.5f),1f);if(_byh<=0f){return avu;}
let avv=_byh*(1f+max(ave.y,0f));let avw=1f+(3f*avr);let avx=_byh*avw;let avy=max(avc.x,avc.y)/_byh;let avz=1f+max(ave.y,0f);let awa=vec3f((auy*ava)/vec2(avx),auz/avv);let _cms=b_ev(vec2f(dot(awa.xy,vec2f(.9f,-.7f)),awa.z*1.3f),vec2f((avc.x*1.14f)/avx,(avc.y*1.3f)/avv));let _cmt=b_ev(vec2f(dot(awa.xy,vec2f(-.6f,1.1f)),awa.z*1.1f),vec2f((avc.x*1.3f)/avx,(avc.y*1.1f)/avv));let awb=vec2f(_cms,_cmt);let awc=(awa+vec3f(.9f*(avd-vec2(.5f)),.45f*((avd.x+avd.y)-1f)))+(.55f*vec3f(awb.x-.5f,awb.y-.5f,.5f*(awb.x-awb.y)));let awd=vec3f(avw,avw,avz);let _byk=b_xu(awc,awd,false);let _byl=b_att(_byk.ah);let awg=(2f*_byl)-1f;let awh=((2f*fract(_byl*71.7f))-1f)*clamp(_byk.ai,-1f,1f);let awi=1f+(avo*((.4f*awg)+(.75f*awh)));let awj=.2f*max(avf.y,0f);let awk=vec3f(avp,avq,avr);awr=_byk.ag;let _bym=awr;let _cmu=b_aux(_bym,avy,awj+.012f,.14f,awk,awi,_byk.ai);aws=_cmu;let _byo=u.bd.x;if(_byo>0f){let awl=vec2f(avc.x/avx,avc.y/_byh)*8f;let _cmv=b_ev(vec2f(dot(awa.xy,vec2f(.8f,-.6f)),awa.z*avz)*8f,awl);let _cmw=b_ev((vec2f(dot(awa.xy,vec2f(-.6f,.8f)),awa.z*avz)*8f)+vec2f(17.3f,29.1f),awl);let _byr=awr;let awo=_byr+(.1f*((_cmv+_cmw)-1f));let _cmx=b_aux(awo,avy,awj+.006f,.06f,awk,awi,_byk.ai);let _byt=aws;let _byu=u.bd.x;aws=mix(_byt,_cmx,_byu);let _byv=awr;let _byw=u.bd.x;awr=mix(_byv,awo,_byw);}
let _byx=awr;let awq=clamp(_byx/max(avy,.00001f),0f,1f);let _byy=aws;let _byz=awr;return Bdj(_byy,mix(.5f,_byl,awq),_byl,select(vec3(.5f),awc+(_byk.aj/awd),b_dv),clamp(.5f+(_byz/max(avy,.15f)),.5f,1f));}
fn b_awz(awu:vec3f)->f32{let aww=floor(awu);let _cmy=b_eb(aww.xy+(vec2f(37f,17f)*aww.z));let _cmz=b_eb((aww.xy+(vec2f(11f,29f)*aww.z))+vec2f(53.1f,91.7f));let _cna=b_att(fract((_cmy*91.7f)+(_cmz*13.9f)));return _cna;}
fn b_ayc(axa:vec2f,axb:f32,axc:f32,axd:f32,axe:vec2f,axf:vec4f,axg:vec3f)->vec3f{var axz:bool;var aya:bool;var ayb:bool;if!(axf.x<=0f){axz=axd<=0f;}else{axz=true;}
let _bzd=axz;if!(_bzd){aya=axc<=axd;}else{aya=true;}
let _bze=aya;if _bze{return vec3f(.5f,0f,0f);}
let axo=.3f+(.7f*smoothstep(2.5f,20f,axc/axd));let _bzf=b_ep(max(axe.x,axe.y)/(axf.x*axo));let axq=smoothstep(1f,2.5f,axc/axd)*smoothstep(0f,.002f,min(axf.x,axd));let axr=axg.z*axq;if(_bzf<=0f){let _bzg=b_aez(axr);return vec3f(.5f,_bzg,0f);}
let axs=(axa*axc)/vec2(axd);let _cnb=b_awt(axs,axb,axd,axo,axe,vec2(.5f),axf,axg);let _bzi=b_atl(axf.w,axg.z);let _bzj=b_atg(axf.z,_bzi,axg.y);let axv=mix(.5f,_cnb.df,axq*_bzf);let axw=(_cnb.de-_bzj)*_bzf;if false{ayb=axg.z<=0f;}else{ayb=true;}
let _bzk=ayb;if _bzk{return vec3f(axv,0f,axw);}
let _cnc=b_awz(_cnb.dh);let _cnd=b_afe(axr,_cnc);let _cne=b_afe(axr,_cnb.dg);let axy=mix(_cnd,_cne,_cnb.di);let _bzo=b_aez(axr);return vec3f(axv,mix(_bzo,axy,_bzf),axw);}
fn b_ayj(ayd:vec3f,aye:vec3f)->vec3f{let _bzp=u.ba;let ayh=mix(ayd,_bzp.xyz,aye.z);let _bzq=u.az.w;let ayi=ayh*(1f+(_bzq*aye.y));let _bzr=u.ay;return mix(ayi,_bzr.xyz,aye.x);}
fn b_azo(ayk:f32,ayl:f32,aym:vec3f,ayn:f32,ayo:f32,ayp:f32,ayq:f32,ayr:f32,ays:f32,ayt:f32,ayu:vec2f,ayv:f32,ayw:vec2f,ayx:f32)->Baf{var azn:Baf;let _bzs=u.bh;let azm=dot(aym,_bzs.xyz);let _bzt=b_rf(ayk,ayl,aym.y,azm,ayn,ayo,ayp,ayq,ayr,ays,ayt,ayu,ayv,ayw);azn=_bzt;let _bzu=azn.ac;let _bzv=b_rk(_bzu,ayx);azn.ac=_bzv;let _bzw=azn;return _bzw;}
fn b_bad(azp:Bcm,azq:f32,azr:f32,azs:f32,azt:f32,azu:f32,azv:f32)->f32{let _bzx=b_tk(azp.cj,azp.cl.x,azp.cl.z,azq,azr,azs,azt,azu,azv);return _bzx;}
fn b_bal(bae:Bcz,baf:Bcz,bag:f32)->Bcz{let bak=Bcm(normalize(mix(bae.cn.ci,baf.cn.ci,bag)),mix(bae.cn.cj,baf.cn.cj,bag),mix(bae.cn.ck,baf.cn.ck,bag),mix(bae.cn.cl,baf.cn.cl,bag));return Bcz(bak,mix(bae.co,baf.co,bag),mix(bae.cp,baf.cp,bag),mix(bae.cq,baf.cq,bag),mix(bae.cr,baf.cr,bag),mix(bae.cs,baf.cs,bag),mix(bae.ct,baf.ct,bag),mix(bae.cu,baf.cu,bag),mix(bae.cv,baf.cv,bag),mix(bae.cw,baf.cw,bag),mix(bae.cx,baf.cx,bag),mix(bae.cy,baf.cy,bag));}
fn b_bdx(bam:Bbw,ban:Bch,bao:vec2f,bap:f32)->Bcz{var bdf:f32=1f;var bdg:bool;var bdh:Bdd;var bdi:vec3f;var bdj:bool;var bdk:bool;var bdl:bool;var bdm:Bcm;var bdn:Bcz;var bdo:f32=0f;var bdp:vec2f=vec2(0f);var bdq:bool;var bdr:bool;var bds:vec3f;var bdt:f32;var bdu:f32;var bdv:f32;var bdw:f32;let bau=normalize(bam.br);let bav=bam.bu.x;let baw=normalize(bam.bt.yz);let bax=baw*bav;let bay=ban.bx;let baz=ban.by;let bba=ban.bz;let bbb=ban.ca;let _bzy=u.ap.x;let bbc=max(_bzy,.0001f);let _bzz=u.ap.x;if(_bzz>0f){let _caa=u.ap.y;bdg=_caa>0f;}else{bdg=false;}
let _cab=bdg;if _cab{let _cnf=b_ev(vec2f(dot(bax,vec2f(.8f,.6f)),bam.bt.x)/vec2(bbc),bao/vec2(bbc));let _cad=bdf;let _cae=u.ap.y;bdf=_cad+(_cae*((2f*_cnf)-1f));}
let _cng=b_za(bav,max(bam.bu.y,0f));let _cnh=b_ze(_cng);let _cah=u.am;let _cai=u.av;let bbg=mix(_cah.xyz,_cai.xyz,_cng);let _caj=u.au.w;let _cak=b_gp(bav,_caj);let _cal=u.au;let bbi=mix(bbg,_cal.xyz,_cak);let _cam=b_zh(bav);let _can=u.an.x;let _cni=b_gy(_can,_cnh);let _cap=u.bf.w;let _caq=b_fk(bav,_cap);let _car=u.an.x;let bbl=smoothstep(1f,2.5f,_caq/max(_car,.0001f));let _cnj=b_zm(bav,_cnh);let _cnk=b_zu(bav,_cnh,_cnj);let bbn=_cam*_cnk;let bbo=max(bam.bs.y,0f);let bbp=bap*smoothstep(1.8f,3.5f,bbo/max(bav,.000001f));let _cau=u.az.z;let _cav=u.az.y;let _caw=u.az.x;let bbq=(_cau*smoothstep(0f,.001f,_cav))*smoothstep(0f,1f,_caw);let _cax=u.ba.w;let bbr=saturate(bbq+_cax);let _cnl=b_zy(_cnh);let _caz=b_yg();let _cba=u.an.x;let _cbb=u.bi.x;let _cbc=u.ao.y;let _cnm=b_aeu(bam.bt,bav,bam.bs,bau,bao,bbn,_cnh*_caz,bam.bv.z,_cba,i32(_cbb),_cbc,ban);bdh=_cnm;let _cbe=bdh.da;bdi=mix(_cbe,bam.bt,bbr*.9f);let _cbf=u.bg;let bbt=distance(_cbf.xyz,bam.bs);if b_dv{bdj=_cam>0f;}else{bdj=false;}
let _cbg=bdj;if _cbg{bdk=bbq>0f;}else{bdk=false;}
let _cbh=bdk;if _cbh{let _cbi=u.ao.z;bdl=_cbi>0f;}else{bdl=false;}
let _cbj=bdl;if _cbj{let _cbk=u.bg;let bbu=dot(bau,normalize(_cbk.xyz-bam.bs));let bbv=max(bao.x,bao.y);let _cbl=u.az.y;let _cbm=u.ao.z;let bbw=((.03f*_cbl)*bbq)*_cbm;let _cnn=b_ep(bbv/max(bbw,.00000001f));let bbx=(((1f-smoothstep(3f,8f,bbt))*_cnn)*smoothstep(.24f,.65f,bbu))*bbl;if(bbx>0f){let _cbo=bdi;let bby=normalize(_cbo.yz);let _cbp=bdi.x;let _cbq=b_aip(bby,_cbp,bav,bao);if(_cbq>0f){let _cbr=bdi.x;let _cno=b_ajn(bby,_cbr,bav,_cnh,bao,0f);let _cbt=bdi;let _cnp=b_alg(_cbt,bba,bbb,bau,bay,baz,bam.bs,_cno-_cbq,vec2f(_cno,0f),bav,_cnh,bao);let _cbv=bdi;bdi=mix(_cbv,_cnp,bbx);}
}
}
let _cbw=bdh;let _cbx=u.an.x;let _cby=u.bi.x;let _cbz=u.be;let _cca=u.an.x;let _ccb=u.bf.w;let _cnq=b_arl(bam.bt,_cbw,bav,ban,bau,_cam*_cbx,mix(.32f,_cni,_cam),i32(_cby),_cbz.xy,bam.bs,mix(1f,bbr,_cam),_cnj,bbn,_cca,_ccb);bdm=_cnq;if(_cam<1f){let _ccd=bdm;let _cce=bdf;let _ccf=u.am.w;let _ccg=u.az;let _cch=b_aso(bam.bt,bav,_ccd,ban,bao,bbi*_cce,_ccf,_cak,_ccg,bap);bdn=_cch;if(_cam<=0f){let _cci=bdn;return _cci;}
}
let _ccj=bdi;let bcc=normalize(_ccj.yz);let _cck=u.az.y;let bcd=((.05f*_cck)*bbq)*smoothstep(.55f,1.2f,bbt);let bce=max(bao,vec2(bcd));let _ccl=u.bc.x;let _ccm=u.bc.y;let _ccn=u.ba.w;let _cco=bdo;let _ccp=b_asw(_ccm,_ccn,_cco);let _ccq=u.bc;let bcf=vec4f(_ccl,_ccp,_ccq.zw);let _ccr=bdi.x;let _ccs=u.an.x;let _cct=u.ao;let _ccu=u.ba.w;let _cnr=b_ayc(bcc,_ccr,bav,_ccs,bce,bcf,vec3f(_cct.xw,_ccu));if b_dv{let _ccw=u.az.z;bdq=_ccw>0f;}else{bdq=false;}
let _ccx=bdq;if _ccx{let _ccy=u.az.y;bdr=_ccy>0f;}else{bdr=false;}
let _ccz=bdr;if _ccz{let _cda=u.az.z;let _cdb=bdi.x;let _cdc=u.az;let _cdd=b_ahu(bcc,_cdb,bav,bce,_cdc,b_dx);bdp=_cda*_cdd;}
let _cde=bdm.cl.y;let _cdf=u.ay.w;let bch=_cde*_cdf;let _cdg=bdp.x;let _cns=b_ayj(bbi,vec3f(bch,_cdg,_cnr.y));bds=_cns;let _cdi=bdm.cj;let bci=max(_cdi,0f);let _cdj=bdm.cj;let bcj=max(-(_cdj),0f);let _cdk=bds;let bck=dot(_cdk,vec3f(.2126f,.7152f,.0722f));let _cdl=bds;let _cnt=u.as_;let bcl=(vec3(bck)-_cdl)+_cnt.xyz;let _cdn=u.bh;let bcm=smoothstep(-.45f,.65f,-(dot(bau,_cdn.xyz)));let _cdo=u.bh;let bcn=saturate(.5f-(.5f*dot(bau,_cdo.xyz)));let bco=bcn*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbo));let _cdp=bds;let _cdq=u.aq;let _cdr=u.aq.w;let _cds=u.ar;let _cdt=u.ar.w;let _cnu=u.as_.w;let _cdv=u.at;let _cdw=u.at.w;let bcp=((_cdp+((_cdq.xyz*_cdr)*bcj))+(((_cds.xyz*_cdt)+(bcl*_cnu))*bci))+((_cdv.xyz*_cdw)*bco);let _cdx=u.ao.x;bdt=_cdx*((2f*_cnr.x)-1f);let _cdy=bdm.cj;let bcq=smoothstep(-.18f,.14f,_cdy);let bcr=smoothstep(.015f,.003f,max(bao.x,bao.y));bdu=_cnr.z;let _cdz=bdu;let _cea=bdt;let bcs=vec3(1f+((.1f*bbl)*_cdz))+(((_cea*mix(.28f,.62f,bcq))*mix(1f,.45f,bcr))*vec3f(.32f,.27f,.19f));let bct=1f-smoothstep(0f,.22f+bav,bbo);let _ceb=bdf;let _cec=bdm.ck;let _ced=u.am.w;let _cee=u.bf.x;let _cef=b_azo(bbo,bav,bau,_ceb,bcj,_cec,bbp,_ced,bch,bam.bv.x,bax,bam.bt.x,bao,_cee);let bcv=_cef.ad;let _ceg=bdm.cl.z;let _ceh=u.ap.y;let _cei=u.ap.x;let _cej=bdm.cl.w;let bcw=(1f+_ceg)+(((.6f*_ceh)*smoothstep(0f,.02f,_cei))*_cej);let _cek=bdf;let bcx=saturate((((bcp*bcs)*_cek)*bcw)*_cef.aa)*(1f-(.28f*bcv));let bcy=mix(bcx,_cef.ab,_cef.ac);if(_cef.ac>.001f){let bcz=normalize(bau+vec3f(0f,.48f,0f));let _cel=bdm.ci;bdm.ci=normalize(mix(_cel,bcz,.52f*_cef.ac));}
let bda=max(bct,bbp);let _cem=bdm.ck;let _cen=u.ap.z;bdv=_cem*(1f-(_cen*bda));let _ceo=u.bc.x;let _cep=u.ba.w;let _ceq=bdu;let bdb=((.018f*_ceo)*_cep)*_ceq;let _cer=u.az.y;let _ces=bdp.y;let bdc=bbl*(((-.03f*_cer)*_ces)+bdb);let _cet=bdm;let _ceu=u.am.w;let _cev=u.an.z;let _cnv=b_bad(_cet,_ceu,_cev,_cnh,_cng,bch,bcv);bdw=_cnv;let _cex=bdw;bdw=mix(_cex,.95f,.85f*_cef.ac);let _cey=u.bf.w;let _cez=b_fk(bav,_cey);let _cfa=u.an.x;let _cfb=b_ff(_cez,_cfa);let _cfc=u.an.x;let bdd=(_cfb*smoothstep(.015f,.032f,_cfc))*(1f-smoothstep(.08f,.35f,bbr));let _cfd=bdm;let _cfe=bdw;let _cff=bdv;let _cfg=bdh.dc;let _cfh=bdh.db;let _cfi=b_ez(baw);let bde=Bcz(_cfd,bcy,_cfe,bch,_cff,bdc,_cfg,bdd,_cfh,_cfi,abs(ban.ce)+abs(ban.cf),_cef.ac);if(_cam<1f){let _cfj=bdn;let _cfk=b_bal(_cfj,bde,_cam);return _cfk;}
return bde;}
fn b_bef(bdy:f32,bdz:vec3f,bea:vec3f)->vec2f{let bee=.22f*max(length(bdz),length(bea));let _cnw=dpdx(bdy);let _cnx=dpdy(bdy);return clamp(vec2f(_cnw,_cnx),vec2(-(bee)),vec2(bee));}
fn b_bey(beg:vec3f,beh:vec3f,bei:vec3f,bej:vec3f,bek:f32,bel:f32)->vec3f{let bes=cross(bej,beg);let bet=cross(beg,bei);let beu=dot(bei,bes);let _cfn=u.bg;let bev=abs(dot(beg,normalize(_cfn.xyz-beh)));let bew=(bek*bes)+(bel*bet);let bex=normalize(beg-((bew*sign(beu))/vec3(max(abs(beu),.0000000001f))));return normalize(mix(beg,bex,smoothstep(0f,.6f,bev)));}
fn b_bij(bez:vec3f,bfa:vec3f,bfb:vec3f,bfc:Bcm,bfd:f32,bfe:f32,bff:f32,bfg:f32,bfh:f32,bfi:vec4f,bfj:f32,bfk:vec4f,bfl:vec4f,bfm:f32,bfn:f32,bfo:vec2f,bfp:vec2f,bfq:f32)->Bdq{var bia:vec3f;var bib:vec3f;var bic:f32;var bid:f32=1f;var bie:f32;var bif:f32=0f;var big:f32;var bih:vec3f;var bii:bool;let _cfo=u.bh;let bgj=_cfo.xyz;let _cfp=u.bg;let bgk=_cfp.xyz-bfa;let bgl=length(bgk);let bgm=normalize(bgk);let bgn=1f-smoothstep(24f,36f,bgl);bia=bez;bib=bfb;bic=bfd;bie=bfe;big=bfg;if(bgn>0f){bif=saturate(-2.4f*bfc.cj)*bgn;let bgo=dot(bfb,vec3f(.3f,.6f,.1f));let _cfq=bib;let _cfr=bic;let _cfs=b_sp(_cfq,bfc.cj,bfc.ck,bfc.cl.w,bfh,bgn,_cfr,bfl,bfm);bib=_cfs.xyz;bic=_cfs.w;let _cft=bia;let bgq=(((((bfh*(1f-smoothstep(5.5f,8.5f,bgl)))*smoothstep(.24f,.56f,abs(dot(_cft,bgm))))*smoothstep(.008f,.095f,bfc.cj))*smoothstep(.55f,.88f,bfc.ck))*(1f-(.85f*bfn)))*bgn;if(bgq>.005f){let _cfu=b_pa(bfi,bfj,bfk,bfc.cl.w,bfo,bfp,bfq);let bgs=_cfu.x*bgq;if(bgs>.001f){let bgt=vec3f(.26f,.29f,.23f)*clamp((bgo*2f)+.42f,.48f,1.25f);let _cfv=bib;bib=mix(_cfv,bgt,.6f*bgs);let _cfw=big;big=max(_cfw,bgs);let _cfx=bia.y;let bgu=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_cfx)>.92f);let _cfy=bia;let bgv=normalize(cross(bgu,_cfy));let _cfz=bia;let bgw=cross(_cfz,bgv);let bgx=(.22f*bgq)*(1f-smoothstep(2f,5f,bgl));let _cga=bia;bia=normalize(_cga-(bgx*((bgv*_cfu.y)+(bgw*_cfu.z))));}
}
let bgy=clamp(bfl.w*smoothstep(.01f,.25f,-(bfc.cj)),0f,1f);let _cgb=bif;let bgz=(_cgb*smoothstep(.58f,.84f,bfd))*(1f-(.75f*bgy));let _cgc=bif;let bha=_cgc*(1f-smoothstep(.58f,.8f,bfd));let _cgd=bic;let _cge=big;bic=saturate(_cgd+(bgn*(((.14f*_cge)-(.1f*bfc.cl.z))-(.08f*bfc.cl.w))));let _cgf=bic;let _cgg=big;bic=mix(_cgf,.96f,saturate(.8f*_cgg));let _cgh=bic;bic=mix(_cgh,.95f,saturate(.85f*bfn));let _cgi=bic;bic=mix(_cgi,.94f,bgz);let _cgj=bic;bic=mix(_cgj,.55f,.65f*bha);let _cgk=bie;bie=max(_cgk,.03f*bha);let _cgl=bie;let _cgm=big;bie=_cgl*(((1f-(.86f*bgz))*(1f-(.82f*_cgm)))*(1f-(.88f*bfn)));let _cgn=bia;let _cgo=bic;let _cgp=b_mv(_cgn,bgm,bgj,_cgo);bid=mix(1f,_cgp,bgn);}
let _cgq=bib;let _cgr=bid;bih=_cgq*_cgr;let _cgs=bia;let bhb=dot(_cgs,bgj);let _cgt=bia;let bhc=dot(_cgt,bgm);let bhd=1f-saturate(bhc);let _cgu=bic;let _cgv=bif;let bhe=((smoothstep(.62f,.94f,_cgu)*bfc.ck)*(1f-(.85f*_cgv)))*bgn;let bhf=(bfn*.92f)*bgn;let bhg=max(bhe,bhf);let _cgw=bib;let bhh=mix((_cgw*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bhi=vec3f(.18f,.24f,.06f);let bhj=mix(bhh,bhi,saturate(bfn*1.15f));let bhk=mix(.11f,.24f,bfn);let bhl=bhj*((pow(bhd,mix(4.2f,3f,bfn))*bhg)*bhk);if(min(bhb,bhc)>0f){bii=bff>0f;}else{bii=false;}
let _cgx=bii;if _cgx{let bhm=normalize(bgj+bgm);let _cgy=bia;let bhn=saturate(dot(_cgy,bhm));let _cgz=bie;if(_cgz>0f){let bho=1f-saturate(dot(bhm,bgm));let bhp=((((bho*bho)*bho)*bho)*bho)*smoothstep(0f,.02f,bfe);let _cha=bie;let bhq=mix(_cha,1f,bhp)*(1f-((bgn*saturate(-3f*bfc.cj))*.7f));let _chb=bic;let _chc=bic;let bhr=max(.08f,_chb*_chc);let bhs=1f-((bhn*bhn)*(1f-(bhr*bhr)));let bht=bhr*bhr;let bhu=vec2f(bhb,bhc)*sqrt(vec2(bht)+((1f-bht)*vec2f(bhc*bhc,bhb*bhb)));let bhv=.5f/max(bhu.x+bhu.y,.000001f);let bhw=((bhr*bhr)*bhv)/(bhs*bhs);let _chd=bih;bih=mix(_chd,vec3(bhw),bhq);}
if(bhg>.001f){let _cny=b_nc(mix(.55f,.72f,bfn),bhn);let bhy=.25f/max((bhb+bhc)-(bhb*bhc),.12f);let bhz=(((pow(bhd,mix(3f,2.4f,bfn))*_cny)*bhy)*bhg)*mix(.14f,.26f,bfn);let _chf=bih;bih=_chf+(bhj*bhz);}
}
let _chg=bib;let _chh=bih;let _chi=bic;let _chj=bie;let _chk=bia;return Bdq(_chg,_chh,_chi,_chj,bhl,_chk);}
fn b_bio(bik:f32,bil:f32)->f32{return min(1f,bik*(2.1f-(1.45f*bil)));}
fn tree_bark(bip:vec3f,biq:vec4f,bir:vec3f,bis:vec3f,bit:vec3f,biu:mat4x4f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f)->mat4x4f{var bjx:vec3f;var bjy:bool;var bjz:bool;let bjj=vec4(0f);u=Bbq(biu[0],biu[1],biu[2],biu[3],biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],vec4f(bis,1f),vec4f(bit,0f),vec4(0u),bjj,bjj,bjj,bjj,bjj,bjj,bjj);let _chl=u.bf.w;let _chm=u.ba.w;let _chn=u.an.x;let _cho=u.az.z;let _chp=u.az.x;let _chq=u.az.y;let _cnz=b_xz(_chm*min(_chn/.002f,1f),_cho*min(_chp*_chq,1f));u.bf.w=_chl*(1f-_cnz);let bjk=biq.w;let bjl=normalize(biq.yz);let bjm=bjl*bjk;let bjn=Bbw(bir,bip,vec3f(biq.x,bjl),vec4f(bjk,bip.y,1f,0f),vec3f(0f,0f,1f));let _coa=dpdx(bjm);let _cob=dpdy(bjm);let _chu=fwidth(biq.x);let bjo=vec2f(length(_coa)+length(_cob),_chu);let _chv=u.an.x;let _chw=u.bf.w;let _chx=b_ye(_chv,_chw);let _chy=b_yg();let bjp=_chx*_chy;let _chz=u.an.x;let _cia=u.bc.y;let _cib=u.an.x;let _cic=b_ff(bjk,_cib);let _cid=b_yv(bip,bjn.bt,bjk,_chz,_cia,_cic*bjp);let _coc=b_bdx(bjn,_cid,bjo,0f);let _cod=dpdx(bip);let _coe=dpdy(bip);let _cof=b_bef(_coc.cs,_cod,_coe);bjx=_coc.cn.ci;if b_dv{let _cii=u.az.z;if!(_cii>0f){let _cij=u.ba.w;bjz=_cij>0f;}else{bjz=true;}
let _cik=bjz;bjy=_cik;}else{bjy=false;}
let _cil=bjy;if _cil{let _cim=bjx;let _cog=dpdx(bip);let _coh=dpdy(bip);let _coi=b_bey(_cim,bip,_cog,_coh,_cof.x,_cof.y);bjx=_coi;}
let _ciq=bjx;let _cir=u.bb.x;let _cis=u.ax;let _coj=u.as_.w;let _ciu=u.an.x;let _civ=u.bc.y;let _ciw=b_he(_ciu,_civ);let _cok=b_bij(_ciq,bip,_coc.co,_coc.cn,_coc.cp,_cir,0f,_coc.cq,_coc.cu,_coc.cv,_coc.cw,_coc.cx,_cis,_coj,_coc.cy,_ciw,bjm,biq.x);let bju=max(-(_coc.cn.cj),0f);let bjv=max(dot(_cok.dp,bit),0f);let _ciy=u.ao.y;let _ciz=b_bio(bju,bjv);let bjw=1f-(_ciy*_ciz);return mat4x4f(vec4f(_cok.dk,_cok.dm),vec4f(_cok.dp,_coc.cr),vec4f(_coc.ct*bjw,_cok.dn,0f,0f),bjj);}`;
