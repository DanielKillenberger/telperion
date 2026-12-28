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
var bark_repeat:sampler;fn b_eb(dy:vec2f)->f32{var ea:vec3f;ea=fract(vec3f(dy.x,dy.y,dy.x)*.1031f);let _e9=ea;let _e10=ea;let _e11=ea;ea=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=ea.x;let _e22=ea.y;let _e25=ea.z;return fract((_e20+_e22)*_e25);}
fn b_eg(ec:vec2f,ed:vec2<i32>)->vec2f{return vec2f(vec2<i32>(ec)+ed);}
fn b_em(eh:vec2f)->f32{let ej=floor(eh);let ek=fract(eh);let el=(ek*ek)*(vec2(3f)-(2f*ek));let _e13=b_eg(ej,vec2<i32>(0i,0i));let _e14=b_eb(_e13);let _e18=b_eg(ej,vec2<i32>(1i,0i));let _e19=b_eb(_e18);let _e25=b_eg(ej,vec2<i32>(0i,1i));let _e26=b_eb(_e25);let _e30=b_eg(ej,vec2<i32>(1i,1i));let _e31=b_eb(_e30);return mix(mix(_e14,_e19,el.x),mix(_e26,_e31,el.x),el.y);}
fn b_ep(en:f32)->f32{return 1f-smoothstep(.5f,1f,en);}
fn b_ev(eq:vec2f,er:vec2f)->f32{let _e7=b_ep(max(er.x,er.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_em(eq);return .5f+((_e11-.5f)*_e7);}
fn b_ez(ew:vec2f)->f32{let ey=smoothstep(.36f,.64f,ew.x*ew.x);return ey;}
fn b_ff(fa:f32,fb:f32)->f32{let fe=fa/max(fb,.0001f);return(smoothstep(0f,.0001f,fb)*smoothstep(1f,2.5f,fe))*(.67f+(.33f*smoothstep(2.5f,20f,fe)));}
fn b_fk(fg:f32,fh:f32)->f32{return fg*(1f+(2.5f*fh));}
fn b_ft(fl:f32,fm:f32,fn_:f32)->f32{let fr=smoothstep(.032f,.085f,fm)*smoothstep(.08f,.28f,fl);let fs=min(.003f+((.031f+(.021f*fr))*fn_),.055f);let _e19=b_ff(fl,fm);return(_e19*smoothstep(0f,.02f,fm))*fs;}
fn b_gk(fu:f32,fv:f32,fw:f32,fx:f32,fy:f32,fz:f32)->f32{let gg=clamp((fu-fw)/max(fx,.000001f),0f,1f);let gh=(gg*gg)*(3f-(2f*gg));if(fy>0f){let gi=clamp((max(fv,0f)-fy)/max(fz,.000001f),0f,1f);let gj=1f-((gi*gi)*(3f-(2f*gi)));return select(gj,gh*gj,fw>0f);}
return select(0f,gh,fw>0f);}
fn b_gp(gl:f32,gm:f32)->f32{return select(0f,1f-smoothstep(gm,max(2f*gm,.000001f),gl),gm>0f);}
fn b_gy(gq:f32,gr:f32)->f32{let gu=clamp(gr,0f,1f);let gv=max(gq,0f);let gw=max(.0066f,.45f*gv);let gx=max(.0066f*(.32f+(.75f*gu)),(.45f*gv)*(.04f+(1.03f*gu)));return gx/gw;}
fn b_he(gz:f32,ha:f32)->vec2f{let hd=clamp(gz*12f,.36f,1.44f);return vec2f(hd,(hd*1.3333334f)*((1f+ha)/4.44f));}
fn b_hh(hf:vec4f)->vec4f{return hf+(.38f*vec4f(0f,hf.x,0f,hf.z));}
fn b_hq(hi:vec4f)->vec4f{let hl=hi.xz;let hm=hi.yw;let hn=vec2f(.3f,2.1f);let ho=.02f*sin((8.377581f*(hm+(.31f*hl)))+hn);let hp=-.015f*sin((8.377581f*(hl-(.41f*hm)))+hn);return hi+vec4f(ho.x,hp.x,ho.y,hp.y);}
fn b_ht(hr:vec2f)->vec2f{return vec2f((.8f*hr.x)-(.6f*hr.y),(.6f*hr.x)+(.8f*hr.y));}
fn b_hw(hu:vec2f)->f32{return min(.48f/hu.y,1f);}
fn b_io(hx:vec2f,hy:f32,hz:f32,ia:vec2f)->vec4f{let if_=hx*hz;let ig=smoothstep(.08f,.28f,hz);let _e17=b_ht(vec2f(dot(if_,vec2f(.62f,-.48f)),(hy*.58f)+11.3f));let _e18=b_em(_e17);let ih=_e18-.5f;let _e30=b_ht(vec2f(dot(if_,vec2f(-.44f,.66f))+7.1f,hy*.52f));let _e31=b_em(_e30);let ii=_e31-.5f;let ij=vec2f(.24f*ih,.22f*ii)*ig;let _e47=b_ht(vec2f(dot(if_,vec2f(5.1f,3.7f)),hy*2.3f));let _e48=b_em(_e47);let ik=_e48-.5f;let il=((if_/vec2(ia.x))+vec2(.114f*ik))+vec2(ij.x);let _e67=b_hw(ia);let im=(hy/ia.y)+(((.19f*ik)+ij.y)*_e67);let in=.32f*(.36f/ia.x);let _e88=b_hq(vec4f(il.x,im+(in*if_.y),il.y+.37f,(im-(in*if_.x))+.57f));return _e88;}
fn b_jk(ip:vec2f,iq:f32,ir:f32,is:vec2f,it:f32)->vec4f{var jj:vec4f;let _e5=b_io(ip,iq,ir,is);jj=_e5;let iz=clamp(it,0f,1f)*smoothstep(.035f,.12f,ir);if(iz>.001f){let ja=ip*ir;let jb=dot(ja,vec2f(3.4f,-2.6f))+(iq*1.9f);let jc=dot(ja,vec2f(2.1f,3.1f))-(iq*1.35f);let jd=smoothstep(.28f,.92f,sin(jc)*sin((jb*.65f)+1.1f));let je=((.105f*iz)*jd)*cos(jb);let _e46=b_hw(is);let jf=(((-.072f*_e46)*iz)*jd)*sin(jc);let jg=dot(ja,vec2f(-2.8f,3.6f))+(iq*1.15f);let jh=smoothstep(.42f,.96f,cos(jg)*sin((iq*2.4f)-(jb*.4f)));let ji=((.068f*iz)*jh)*sin(jg);let _e76=jj;jj=_e76+vec4f(je+ji,jf,-(je+ji),jf);}
let _e82=jj;return _e82;}
fn b_kd(jl:vec2f,jm:vec2f)->vec3f{let jp=floor(jl);let jq=fract(jl);let _e7=b_eg(jp,vec2<i32>(0i,0i));let _e8=b_eb(_e7);let _e12=b_eg(jp,vec2<i32>(1i,0i));let _e13=b_eb(_e12);let _e17=b_eg(jp,vec2<i32>(0i,1i));let _e18=b_eb(_e17);let _e22=b_eg(jp,vec2<i32>(1i,1i));let _e23=b_eb(_e22);let jv=(jq*jq)*(vec2(3f)-(2f*jq));let jw=(6f*jq)*(vec2(1f)-jq);let jx=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),jv.x);let jy=mix(jx.x,jx.y,jv.y);let jz=jw*vec2f(mix(_e13-_e8,_e23-_e18,jv.y),jx.y-jx.x);let ka=jm*jm;let kb=vec2(1f)/(vec2(1f)+(.13461539f*ka));let kc=vec2(1f)/(vec2(1f)+(.41666666f*ka));return vec3f(.5f+(((jy-.5f)*kb.x)*kb.y),(jz*kc)*kb.yx);}
fn b_la(ke:vec2f,kf:f32,kg:vec2f,kh:vec2f)->vec3f{var kz:vec3f;let km=kh/vec2(kf);let kn=km*vec2f(1.65f,.23f);let ko=kg*kn;let _e16=b_ep(.5f*max(ko.x,ko.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_kd(ke*kn,ko);kz=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let kr=kg*(2.7f*km);let _e41=b_ep(.5f*max(kr.x,kr.y));if(_e41>0f){let _e47=b_kd(ke*(2.7f*km),kr);let _e48=kz;kz=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let ku=km*vec2f(13f,4f);let kv=kg*ku;let _e69=b_ep(max(kv.x,kv.y));if(_e69>0f){let kx=(ke*ku)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_kd(kx,kv);let _e80=kz;kz=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=kz;return _e93;}
fn b_mg(lb:vec2f,lc:vec2f,ld:f32,le:f32,lf:f32,lg:vec2f)->vec3f{var mf:vec3f=vec3(0f);let ln=le*(1f-(.92f*lf));let lo=lg/vec2f(.36f,.48f);let lp=mix(vec2f(42f,290f),vec2f(225f,38f),ln)*lo;let lq=lc*lp;let _e29=b_ep(.85f*max(lq.x,lq.y));if(_e29>0f){let _e36=b_kd(lb*lp,lq);let _e42=b_ep(1.6f*max(lq.x,lq.y));let lu=_e36.x-.5f;let lv=mix(lu,(.19f-abs(lu))*1.4f,.55f*_e42);let lw=mix(1f,1.35f*clamp(-(lu)*6f,-1f,1f),.45f*_e42);let _e66=mf;mf=_e66+(_e29*vec3f(lv,(_e36.y*lw)*mix(.3f,.82f,ln),(_e36.z*lw)*mix(.72f,.26f,ln)));}
let lx=mix(vec2f(175f,620f),vec2f(620f,230f),ln)*lo;let ly=lc*lx;let _e96=b_ep(.95f*max(ly.x,ly.y));let lz=_e96*(1f-smoothstep(.00035f,.0014f,ld));if(lz>0f){let _e110=b_kd((lb*lx)+vec2f(7.3f,13.1f),ly);let _e111=mf;mf=_e111+(lz*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let mb=mix(vec2f(460f,1420f),vec2f(1480f,520f),ln)*lo;let mc=lc*mb;let _e140=b_ep(.95f*max(mc.x,mc.y));let md=_e140*(1f-smoothstep(.00018f,.00072f,ld));if(md>0f){let _e154=b_kd((lb*mb)+vec2f(-19.4f,27.8f),mc);let _e155=mf;mf=_e155+(md*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,ln),_e154.z*mix(1.2f,.48f,ln)));}
let _e174=mf;return _e174;}
fn b_mv(mh:vec3f,mi:vec3f,mj:vec3f,mk:f32)->f32{let mp=saturate(dot(mh,mj));let mq=saturate(dot(mh,mi));let mr=max(0f,dot(mi,mj)-(mp*mq));let ms=(.36f*mk)*mk;let mt=1f-((.5f*ms)/(ms+.33f));let mu=(.45f*ms)/(ms+.09f);return mt+((mu*mr)/max(.22f,max(mp,mq)));}
fn b_nc(mw:f32,mx:f32)->f32{let na=1f/max(mw,.18f);let nb=max(1f-(mx*mx),.0001f);return((2f+na)*pow(nb,.5f*na))/6.2831855f;}
fn b_oh(nd:vec2f,ne:vec2f,nf:f32,ng:vec2f)->vec3f{let nl=vec2f(11f,14f)*(ng/vec2f(.36f,.48f));let nm=max(ne.x*nl.x,ne.y*nl.y);let _e21=b_ep(nm*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let np=nd*nl;let nq=floor(np);let _e34=b_eb(nq+vec2f(89.2f,23.4f));let nr=smoothstep(.68f,.82f,_e34);if(nr<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_eb(nq+vec2f(17.3f,41.9f));let _e54=b_eb(nq+vec2f(53.1f,11.7f));let nu=((np-nq)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let nv=dot(nu,nu);if(nv>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let nw=sqrt(nv);let nx=atan2(nu.y,nu.x);let ny=_e49*6.2831855f;let nz=((1f+(.18f*cos((5f*nx)+ny)))+(.12f*sin((9f*nx)-ny)))+(.1f*clamp(nf,-.5f,.5f));let oa=(.16f+(.13f*_e54))*nz;let ob=max(nm*.95f,oa*.22f);let oc=1f-smoothstep(oa-ob,oa+(.4f*ob),nw);let od=smoothstep(oa*.55f,oa*.88f,nw)*oc;let oe=oc*((.72f+(.35f*od))+(.22f*clamp(nf,-.4f,.4f)));let of_=nu/vec2(max(nw,.02f));let og=((od*(1f-smoothstep(oa*.84f,oa+(.35f*ob),nw)))*nr)*_e21;return vec3f(mix(.038f,saturate(oe)*nr,_e21),of_.x*og,of_.y*og);}
fn b_pa(oi:vec4f,oj:f32,ok:vec4f,ol:f32,om:vec2f,on:vec2f,oo:f32)->vec3f{var oz:vec3f=vec3(0f);let _e16=b_em(vec2f(dot(on,vec2f(.72f,-.54f)),(oo*.65f)+4.3f));let _e26=b_em(vec2f(dot(on,vec2f(-.48f,.86f))+13.7f,oo*1.35f));let oy=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(oy<=.005f){return vec3(0f);}
if(oj<1f){let _e46=b_oh(oi.xy,ok.xy,ol,om);oz=_e46;}
if(oj>0f){let _e49=oz;let _e52=b_oh(oi.zw,ok.zw,ol,om);oz=mix(_e49,_e52,oj);}
let _e54=oz;return _e54*oy;}
fn b_rf(pb:f32,pc:f32,pd:f32,pe:f32,pf:f32,pg:f32,ph:f32,pi:f32,pj:f32,pk:f32,pl:f32,pm:vec2f,pn:f32,po:vec2f)->Baf{var rc:bool;var rd:bool;var re:bool;let qd=clamp(pl,0f,1f);let qe=smoothstep(-.42f,.65f,-(pe));let qf=(smoothstep(.1f,.82f,pe)*smoothstep(.45f,2.8f,pb))*pj;let qg=smoothstep(.12f,.7f,pd);let qh=smoothstep(.018f,.095f,pc);let qi=qh*(1f-smoothstep(.2f,(2.6f+pc)+(1.5f*qd),pb));if(qi<=0f){rc=pi<=.001f;}else{rc=false;}
let _e52=rc;if _e52{rd=pb>.36f;}else{rd=false;}
let _e58=rd;if _e58{re=qf<=.01f;}else{re=false;}
let _e64=re;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let qj=vec2f(dot(pm,vec2f(.76f,-.65f)),pn)*4.4f;let _e84=b_ev(qj,po*4.4f);let ql=vec2f(dot(pm,vec2f(-.55f,.83f))+3.7f,pn)*14f;let _e96=b_ev(ql,po*14f);let _e113=b_ev(vec2f(dot(pm,vec2f(.82f,.57f))*12f,pn*1.15f),vec2f(po.x*12f,po.y*1.15f));let qo=clamp(((.46f*qe)+(.86f*qg))+(.8f*qd),0f,1f);let qp=((((_e84+(.24f*(_e96-.5f)))+(.34f*pg))+(.32f*(1f-ph)))+(.2f*pk))+(.42f*qd);let qq=smoothstep(.32f,.78f,qp);let qr=clamp((((qi*qo)*pj)*qq)*(((.44f+(.38f*(1f-pf)))+(.36f*qg))+(.48f*qd)),0f,.84f);let qs=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*qg),0f,1f));let qt=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,pc);let qu=clamp((((.62f*pi)*(.5f+(.5f*_e113)))+((((qi*(1f-ph))*.28f)*qt)*(.55f+(.45f*qe))))+((((qh*qe)*.14f)*qt)*(1f-smoothstep(1.2f,6f,pb))),0f,.56f);let qv=(.23f+(.12f*_e84))+(.16f*qd);let qw=smoothstep(.015f,.085f,pc)*(1f-smoothstep(.01f,qv,pb));let qx=(smoothstep(.01f,.1f,pc)*(1f-smoothstep(.12f,(.85f+pc)+(.5f*qd),pb)))*saturate(((.65f+pg)+(1f-pf))+(.45f*qd));let qy=clamp(max(qx,max(.76f*qw,.52f*qu)),0f,1f);let qz=vec3(1f)+((qf*((.09f*smoothstep(.35f,.85f,_e84))*(1f-pg)))*vec3f(1.05f,1f,.92f));let ra=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qw);let rb=vec3(1f-(.4f*qu));return Baf((qz*ra)*rb,qs,qr,qy,qu);}
fn b_rk(rg:f32,rh:f32)->f32{return 1f-pow(1f-rg,(4f*rh)*rh);}
fn b_sp(rl:vec3f,rm:f32,rn:f32,ro:f32,rp:f32,rq:f32,rr:f32,rs:vec4f,rt:f32)->vec4f{var sn:vec3f;var so:f32;sn=rl;so=rr;if(rq>0f){let sd=saturate(-2.4f*rm)*rq;let se=saturate(2.8f*rm)*rq;let sf=dot(rl,vec3f(.3f,.6f,.1f));let sg=(sd*smoothstep(.94f,.3f,rn))*rp;let sh=vec3f(.3f,.135f,.055f)*clamp((sf*3.4f)+.26f,.3f,1.45f);let _e43=sn;sn=mix(_e43,sh,.54f*sg);let si=clamp(rs.w,0f,1f);let sj=1f-(.55f*clamp(rt,0f,1f));let sk=clamp(((si*sg)*sj)*1.15f,0f,.92f);let _e65=sn;sn=mix(_e65,rs.xyz,sk);let _e68=so;let _e69=so;so=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*sk);let _e78=sn;sn=_e78*(vec3(1f)-(sd*vec3f(.11f,.2f,.28f)));let sl=1f+(.45f*clamp(rt,0f,1f));let sm=(vec3(sf*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=sn;sn=mix(_e108,sm,clamp((.28f*sl)*se,0f,.52f));let _e116=so;so=mix(_e116,clamp(.9f+(.06f*clamp(rt,0f,1f)),.9f,.97f),se);let _e128=sn;sn=_e128*(1f+((rq*rp)*clamp(.2f*ro,-.18f,.22f)));}
let _e139=sn;let _e140=so;return vec4f(_e139,_e140);}
fn b_tk(sq:f32,sr:f32,ss:f32,st:f32,su:f32,sv:f32,sw:f32,sx:f32,sy:f32)->f32{let ti=saturate(-1.85f*sq);let tj=st+(su*(((ti*(.5f+(.5f*sv)))-(1.4f*sq))+(.36f*ss)));return saturate((mix(tj,sr,sw)+((.55f*su)*sx))-(.28f*sy));}
fn b_tt(tl:f32,tm:f32,tn:f32,to:f32)->f32{let _e6=b_ft(tl,tm,tn);return(1.8f*to)*_e6;}
fn b_tw(tu:f32)->f32{return smoothstep(.14f,.24f,tu);}
fn b_ud(tx:f32,ty:f32,tz:f32)->f32{let _e3=b_tw(tz);return(_e3*smoothstep(.025f,.065f,tx))*smoothstep(.005f,.01f,ty);}
fn b_ug(ue:f32)->f32{return max(4f*ue,.005f);}
fn b_un(uh:f32,ui:vec2f,uj:f32)->f32{return log2(max(((.75f*uh)*uj)/min(ui.x,ui.y),1f));}
fn b_us(uo:f32,up:f32)->f32{return uo/max(.0066f,.45f*up);}
fn b_vk(ut:f32,uu:f32,uv:f32,uw:f32,ux:f32,uy:f32,uz:f32)->f32{let vh=min(ux,.085f)*smoothstep(.015f,.11f,uw);let vi=smoothstep(.6f,2f,uu/max(uv,.000001f));let vj=mix(1f-smoothstep(3.5f,8f,ut),vi,uz);let _e30=b_ep(uv/max(.0001f,.84f*vh));return(vj*_e30)*smoothstep(.32f,.88f,uy);}
fn b_vt(vl:f32,vm:f32,vn:f32,vo:f32)->f32{return mix(vn,vo,vl/max(vl-vm,.000001f));}
fn b_wd(vu:f32,vv:f32,vw:f32,vx:f32)->f32{let wc=(vu-vv)-(vw*vx);return smoothstep(.025f,.12f+(vw*.13f),wc);}
fn b_wn(we:f32,wf:f32,wg:f32,wh:f32)->f32{let wm=((we*wf)*smoothstep(0f,.22f,wg))*wh;return 1f-(.72f*wm);}
fn b_ws(wo:vec3f)->vec2f{var wr:u32;let wq=bitcast<vec3<u32>>(vec3<i32>(wo));wr=(((wq.x*2654435769u)+(wq.y*2246822507u))+(wq.z*3266489909u))+1757159915u;let _e17=wr;let _e18=wr;wr=(_e17^(_e18>>16u))*2146121005u;let _e24=wr;let _e25=wr;wr=(_e24^(_e25>>15u))*2221713035u;let _e31=wr;let _e32=wr;wr=_e31^(_e32>>16u);let _e36=wr;let _e40=wr;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_wv(wt:vec2f)->f32{return fract((wt.x*91.6875f)+(wt.y*13.875f));}
fn b_xu(ww:vec3f,wx:vec3f,wy:bool)->Bal{var xj:f32=4096f;var xk:f32=4096f;var xl:vec3f=vec3(0f);var xm:vec3f=vec3(0f);var xn:f32=0f;var xo:i32=-1i;var xp:i32;var xq:i32;var xr:vec3f;var xs:f32;var xt:f32;let xc=vec3<i32>(floor(ww));loop{let _e19=xo;if(_e19<=1i){}else{break;}
{xp=-1i;loop{let _e24=xp;if(_e24<=1i){}else{break;}
{xq=-1i;loop{let _e29=xq;if(_e29<=1i){}else{break;}
{let _e32=xq;let _e33=xp;let _e34=xo;let xd=vec3f(xc+vec3<i32>(_e32,_e33,_e34));xr=vec3f();xs=f32();xt=f32();if wy{let _e44=b_ws(xd);xr=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xs=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_wv(_e44);xt=_e65;}else{let _e73=b_eb(xd.xy+(vec2f(37f,17f)*xd.z));let _e85=b_eb((xd.xy+(vec2f(11f,29f)*xd.z))+vec2f(53.1f,91.7f));xr=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xs=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xt=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xr;let xh=(((xd+vec3(.15f))+(.7f*_e111))-ww)*wx;let _e118=xs;let _e119=xs;let xi=dot(xh,xh)/(_e118*_e119);let _e122=xj;if(xi<_e122){let _e124=xj;xk=_e124;let _e125=xl;xm=_e125;xj=xi;xl=xh;let _e126=xt;xn=_e126;}else{let _e127=xk;if(xi<_e127){xk=xi;xm=xh;}
}
}
continuing{let _e130=xq;xq=_e130+1i;}
}
}
continuing{let _e133=xp;xp=_e133+1i;}
}
}
continuing{let _e136=xo;xo=_e136+1i;}
}
let _e138=xk;let _e140=xj;let _e145=xm;let _e146=xl;let _e152=xn;let _e154=xl.z;let _e159=xm;let _e160=xl;let _e161=xm;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(wx.z,.001f),_e159,_e160-_e161);}
fn b_xz(xv:f32,xw:f32)->f32{return 1f-((1f-smoothstep(0f,.08f,xv))*(1f-smoothstep(0f,.35f,xw)));}
fn b_ye(ya:f32,yb:f32)->f32{return smoothstep(.012f,.032f,ya)*(1f-(.8f*yb));}
fn b_yg()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let yf=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(yf+_e23));}
fn b_yv(yh:vec3f,yi:vec3f,yj:f32,yk:f32,yl:f32,ym:f32)->Bch{let yt=normalize(yi.yz);let _e9=b_he(yk,yl);let _e10=b_jk(yt,yi.x,yj,_e9,ym);let _e11=dpdx(yh);let _e12=dpdy(yh);let _e13=dpdx(yi);let _e14=dpdy(yi);let _e15=dpdx(yt);let _e16=dpdy(yt);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,yl);}
fn b_za(yw:f32,yx:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gk(yw,yx,_e5,_e9,_e13,_e17);return _e18;}
fn b_ze(zb:f32)->f32{var zd:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;zd=_e26>0f;}else{zd=true;}
let _e30=zd;return select(_e4,mix(_e8,_e12,zb),_e30);}
fn b_zh(zf:f32)->f32{return smoothstep(.004f,.015f,zf);}
fn b_zm(zi:f32,zj:f32)->f32{let _e5=u.an.x;let _e6=b_yg();let _e8=b_ud(zi,_e5,zj*_e6);return _e8;}
fn b_zn()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_zu(zo:f32,zp:f32,zq:f32)->f32{let _e6=u.bf.w;let _e7=b_fk(zo,_e6);let _e11=u.an.x;let _e15=u.ao.z;let _e16=b_zn();let _e23=b_tt(_e7,_e11,zp,_e15*(1f+(_e16*(1f-zq))));return _e23;}
fn b_zy(zv:f32)->f32{var zx:f32=0f;let _e3=zx;return _e3;}
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->f32{return mix(zz,aaa,aab);}
fn b_aat(aai:vec4f,aaj:f32,aak:i32,aal:f32)->f32{var aas:f32=0f;let _e4=b_hh(aai);if(aaj<1f){let _e12=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.xy,aal);aas=_e12.z;}
if(aaj>0f){let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.zw,aal);let aar=_e19.z;let _e21=aas;let _e23=b_aah(_e21,aar,aaj,aai.y);aas=_e23;}
let _e24=aas;return _e24-.5019608f;}
fn b_abm(aau:vec4f,aav:vec4f,aaw:f32,aax:i32,aay:f32,aaz:f32)->f32{var abj:f32;var abk:f32=0f;var abl:i32=1i;let _e7=b_aat(aau,aaw,aax,aay);abj=.49803922f-_e7;loop{let _e14=abk;if(_e14<1f){}else{break;}
{let _e17=abl;let abh=min(1f,f32(_e17)*aaz);let _e25=b_aat(aau-(abh*aav),aaw,aax,aay);let abi=(.49803922f-abh)-_e25;if(abi<=0f){let _e29=abj;let _e30=abk;let _e31=b_vt(_e29,abi,_e30,abh);abk=_e31;break;}
abj=abi;abk=abh;}
continuing{let _e33=abl;abl=_e33+1i;}
}
let _e35=abk;return _e35;}
fn b_acg(abn:vec4f,abo:vec4f,abp:f32,abq:i32,abr:f32,abs_:f32,abt:f32)->f32{var ace:f32=0f;var acf:i32=1i;let acb=.49803922f-abs_;loop{let _e13=acf;if(_e13<=3i){}else{break;}
{let _e16=acf;let _e17=acf;let acc=.075f*f32(_e16*_e17);let _e24=b_aat(abn+(acc*abo),abp,abq,abr);let _e25=ace;let _e26=b_wd(_e24,acb,acc,abt);ace=max(_e25,_e26);}
continuing{let _e29=acf;acf=_e29+1i;}
}
let _e31=ace;return _e31;}
fn b_aeu(ach:vec3f,aci:f32,acj:vec3f,ack:vec3f,acl:vec2f,acm:f32,acn:f32,aco:f32,acp:f32,acq:i32,acr:f32,acs:Bch)->Bdd{var aer:f32=0f;var aes:f32=0f;var aet:bool;let adf=acs.bx;let adg=acs.by;let adh=normalize(ach.yz);let adi=acs.cd;let adj=acs.ce;let adk=acs.cf;let _e21=u.bg;let adl=_e21.xyz-acj;let adm=normalize(adl);let adn=dot(adm,ack);let ado=max(acl.x,acl.y);let adp=length(adl);let _e30=b_ud(aci,acp,acn);let _e36=b_tw(acn);let _e37=b_vk(adp,acm,ado,aci,acp,adn,_e36);let adr=(1f-(_e30*(1f-aco)))*_e37;let _e44=b_ep(ado/max(.84f*acp,.0001f));let ads=mix(adr,_e44,_e30);if((acm*max(adr,ads))<=0f){return Bdd(ach,adi,1f);}
let adt=cross(adg,ack);let adu=cross(ack,adf);let adv=dot(adf,adt);let adw=sign(adv)/max(abs(adv),.0000000001f);let adx=vec2f(dot(adm,adt),dot(adm,adu))*((adw*acm)/max(adn,.38f));let ady=((adj*adx.x)+(adk*adx.y))*adr;let _e74=b_ez(adh);let aea=1f-smoothstep(2.8f,4.5f,adp);let _e81=b_he(acp,acs.cg);let _e91=textureDimensions(bark_atlas_a,0i);let aec=max(acl.x/_e81.x,acl.y/_e81.y)*f32(_e91.x);let aed=log2(max(max(1f,acm/.006f),4f*adp));let aee=log2(max(1f,2f*adp));let aef=max(mix(aed,aee,aea),log2(max(1f,aec)));let aeg=mix(8f,12f,smoothstep(.012f,.042f,acm));let aeh=mix(4f,aeg,aea);let aei=1f/aeh;if(adr>0f){let _e130=b_abm(adi+(.49803922f*ady),ady,_e74,acq,aef,aei);aer=_e130;}else{let _e131=b_aat(adi,_e74,acq,aef);aer=.49803922f-_e131;}
let _e133=aer;let aek=select(0f,_e133-.49803922f,adr>0f);let ael=adi-(aek*ady);let _e143=u.bh;let aem=_e143.xyz;let aen=dot(ack,aem);if(aen>0f){aet=acr>0f;}else{aet=false;}
let _e155=aet;if _e155{let aeo=vec2f(dot(aem,adt),dot(aem,adu))*(adw*acm);let aep=(adj*aeo.x)+(adk*aeo.y);let _e166=aer;let _e167=b_acg(ael,aep,_e74,acq,aef,_e166,aen);aes=_e167;}
let aeq=ach-(((acs.bz*adx.x)+(acs.ca*adx.y))*(aek*adr));let _e178=aes;let _e179=b_wn(acr,ads,aen,_e178);return Bdd(aeq,ael,_e179);}
fn b_aez(aev:f32)->f32{let aex=1.1f*aev;if(aex<.1f){return(5f*aex)*aex;}
let aey=max(aex-1f,0f);return(aex-.05f)-((5f*aey)*aey);}
fn b_afe(afa:f32,afb:f32)->f32{return clamp(((1.1f*afa)-afb)/.1f,0f,1f);}
fn b_afi(aff:f32)->f32{let afh=clamp(aff,0f,1f);return(((afh*afh)*afh)*(1f-(.5f*afh)))+max(aff-1f,0f);}
fn b_afu(afj:f32,afk:f32,afl:f32)->f32{let afp=max(afl,.001f);if(afk<.001f){return smoothstep(-1f-afp,-1f+afp,afj)*(1f-smoothstep(1f-afp,1f+afp,afj));}
let afq=afj+(.5f*afk);let afr=afj-(.5f*afk);let _e32=b_afi(((afq+1f)+afp)/(2f*afp));let _e39=b_afi(((afr+1f)+afp)/(2f*afp));let afs=_e32-_e39;let _e47=b_afi(((afq-1f)+afp)/(2f*afp));let _e54=b_afi(((afr-1f)+afp)/(2f*afp));let aft=_e47-_e54;return((2f*afp)*(afs-aft))/afk;}
fn b_ahu(afv:vec2f,afw:f32,afx:f32,afy:vec2f,afz:vec4f,aga:vec2<i32>)->vec2f{var ahq:vec2f=vec2(1f);var ahr:i32;var ahs:i32;var aht:i32;let agh=.5f*afz.y;let agi=.06f*afz.y;let agj=agh/.8f;let agk=max(1f/max(afz.x,.001f),agi/.3f);let _e24=b_aez(.8f);let agm=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(agi/agk);let agn=vec2(1f-exp(-(agm)));let _e48=b_ep(max(afy.x/min(.5f*afx,afz.y),afy.y/agk));if(_e48<=0f){return agn;}
let agp=vec3f((afv*afx)/vec2(agj),afw/agk);let agq=vec3<i32>(floor(agp));let agr=vec2f(-(afv.y),afv.x);let ags=min(i32(ceil(((.5f*afy.x)/agj)+.8f)),aga.x);let agt=fract(agp.z);let agu=(((.5f*afy.y)/agk)+.15f)+((1.15f*agi)/agk);let agv=vec2<i32>(max(i32(ceil((agt-agu)-.5f)),-(aga.y)),min(i32(floor((agt+agu)-.5f)),aga.y));if(agv.x>agv.y){return agn*(1f-_e48);}
let agw=afx/agj;ahr=-(ags);loop{let _e112=ahr;if(_e112<=ags){}else{break;}
{ahs=-(ags);loop{let _e116=ahs;if(_e116<=ags){}else{break;}
{let _e119=ahs;let _e120=ahr;let agx=vec2f(agq.xy+vec2<i32>(_e119,_e120));if(abs(length(agx+vec2(.5f))-agw)>1.5f){continue;}
aht=agv.x;loop{let _e134=aht;if(_e134<=agv.y){}else{break;}
{let _e138=aht;let agy=vec3f(agx,f32(agq.z+_e138));let _e153=b_eb((agy.xy+(vec2f(29f,13f)*agy.z))+vec2f(3.1f,47.9f));let _e165=b_eb((agy.xy+(vec2f(17f,37f)*agy.z))+vec2f(71.3f,23.7f));let _e173=b_afe(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let ahc=agy+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let ahd=(ahc-agp)*vec3f(agj,agj,agk);let ahe=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let ahf=dot(ahd.xy,afv)/(agh*ahe);let ahg=sqrt(max(1f-(ahf*ahf),0f));if(ahg<=0f){continue;}
let ahh=(agh*ahe)*ahg;let ahi=(agi*ahe)*ahg;let ahj=dot(ahd.xy,agr)/ahh;let ahk=ahd.z/ahi;let ahl=afy.x/ahh;let ahm=smoothstep(.58f,1f,abs(ahj));let ahn=1f+(((.21f-ahm)*.7f)*(1f-smoothstep(.1f,.7f,ahl)));let _e242=b_afu(ahj,ahl,.065f);let _e248=b_afu(ahk/ahn,afy.y/(ahi*ahn),.15f);let aho=_e242*_e248;let _e251=b_afu(ahj,ahl,.38f);let _e255=b_afu(ahk,afy.y/ahi,1f);let ahp=_e251*_e255;let _e257=ahq;ahq=_e257*(vec2(1f)-(vec2f(aho,ahp)*_e173));}
continuing{let _e265=aht;aht=_e265+1i;}
}
}
continuing{let _e268=ahs;ahs=_e268+1i;}
}
}
continuing{let _e271=ahr;ahr=_e271+1i;}
}
let _e273=ahq;return mix(agn,vec2(1f)-_e273,_e48);}
fn b_aie(ahv:vec2f,ahw:f32,ahx:f32,ahy:vec2f)->f32{let _e6=u.az;let _e8=b_ahu(ahv,ahw,ahx,ahy,_e6,b_dw);let aid=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*aid;}
fn b_aip(aif:vec2f,aig:f32,aih:f32,aii:vec2f)->f32{var ain:bool;var aio:bool;if false{let _e10=u.az.z;ain=_e10<=0f;}else{ain=true;}
let _e14=ain;if!(_e14){let _e21=u.az.y;aio=_e21<=0f;}else{aio=true;}
let _e25=aio;if _e25{return 0f;}
let _e27=b_aie(aif,aig,aih,aii);return _e27;}
fn b_aiu(aiq:f32,air:f32)->f32{let _e5=u.bf.w;let _e6=b_fk(aiq,_e5);let _e10=u.an.x;let _e11=b_ft(_e6,_e10,air);let _e12=b_zn();return _e11*(1f+_e12);}
fn b_ajn(aiv:vec2f,aiw:f32,aix:f32,aiy:f32,aiz:vec2f,aja:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_he(_e9,_e13);let _e15=b_io(aiv,aiw,aix,_e14);let _e16=b_aiu(aix,aiy);let _e26=textureDimensions(bark_atlas_a,0i);let ajk=max(aiz.x/_e14.x,aiz.y/_e14.y)*f32(_e26.x);let ajl=log2(max(max(1f,_e16/.006f),ajk));let _e36=b_ez(aiv);let _e40=u.bi.x;let _e42=b_aat(_e15,_e36,i32(_e40),ajl);return(_e16*_e42)-aja;}
fn b_alg(ajo:vec3f,ajp:vec3f,ajq:vec3f,ajr:vec3f,ajs:vec3f,ajt:vec3f,aju:vec3f,ajv:f32,ajw:vec2f,ajx:f32,ajy:f32,ajz:vec2f)->vec3f{var ald:bool;var ale:f32;var alf:u32=0u;let _e14=u.bg;let akm=normalize(_e14.xyz-aju);let akn=dot(ajr,akm);let ako=akm-(ajr*akn);let akp=length(ako);if!(akp<.0001f){ald=akn<=0f;}else{ald=true;}
let _e30=ald;if _e30{return ajo;}
let akq=cross(ajt,ajr);let akr=cross(ajr,ajs);let aks=dot(ajs,akq);let akt=sign(aks)/max(abs(aks),.0000000001f);let aku=ako/vec3(akp);let akv=vec2f(dot(aku,akq),dot(aku,akr))*akt;let akw=max((ajw.x+ajw.y)-ajv,0f);let _e54=u.ao.z;ale=((_e54*akw)*akp)/max(akn,.3f);loop{let _e63=alf;if(_e63<2u){}else{break;}
{let _e66=ale;let akx=akv*_e66;let aky=(ajo-(akx.x*ajp))-(akx.y*ajq);let akz=normalize(aky.yz);let _e78=b_aip(akz,aky.x,ajx,ajz);let _e79=b_ajn(akz,aky.x,ajx,ajy,ajz,_e78);let alb=max((ajw.x+ajw.y)-_e79,0f);let _e86=ale;let _e90=u.ao.z;ale=mix(_e86,((_e90*alb)*akp)/max(akn,.3f),.5f);}
continuing{let _e98=alf;alf=_e98+1u;}
}
let _e101=ale;let alc=akv*_e101;return(ajo-(alc.x*ajp))-(alc.y*ajq);}
fn b_alp(alh:f32,ali:f32,alj:f32,alk:f32)->f32{return alj;}
fn b_alx(alq:f32,alr:f32,als:f32)->f32{let alw=mix(.15f,1f,smoothstep(1f,2.5f,alq/max(alr,.0001f)));return(als*alw)*(.32f+(.24f*smoothstep(.01f,.05f,alq)));}
fn b_aml(aly:vec2f,alz:vec2f,ama:vec2f,amb:i32,amc:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ami=f32(_e7.x);let amj=log2(ami)+(.25f*log2(max(dot(alz,alz)*dot(ama,ama),.000000000000000000000001f)));let _e21=b_ug(0f);let _e22=b_un(_e21,amc,ami);let amk=max(_e22,amj);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,aly,amk);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_anh(amm:vec2f,amn:vec2f)->vec4f{var ang:vec4f;let amq=vec2f(830f,510f);let _e7=b_kd(amm*amq,amn*amq);let ams=_e7.x-.5f;let amt=vec2f(1460f,215f);let amu=amn*amt;let _e21=b_kd((amm*amt)+(vec2f(.58f,.09f)*ams),amu);let _e25=b_ep(max(amu.x,amu.y));let amx=_e25*(_e21.x-.5f);let _e37=b_ep(max(amn.x*amq.x,amn.y*amq.y));let amz=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);ang=vec4f((.78f*amx)+((.72f*ams)*_e37),amz,0f);let ana=vec2f(1930f,2990f);let anb=amn*ana;let _e67=b_ep(max(anb.x,anb.y));if(_e67>0f){let and=vec2f(.72f*ams,.85f*amx);let _e81=b_kd(((amm*ana)+and)+vec2f(37.1f,16.3f),anb);let anf=smoothstep(.68f,.95f,_e81.x);let _e86=ang;ang=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*anf));}
let _e102=ang;return _e102;}
fn b_aoe(ani:vec2f,anj:f32,ank:f32,anl:vec2f,anm:f32)->vec4f{var aod:vec4f=vec4(0f);let ans=ani*ank;let _e17=b_ev(vec2f(dot(ans,vec2f(319f,248f)),anj*81f),anl*vec2f(405f,81f));let ant=_e17-.5f;if(anm<1f){let _e27=b_anh(vec2f(ans.x,anj),anl);aod=_e27*vec4f(1f,-(ani.y),1f,1f);}
if(anm>0f){let _e43=b_anh(vec2f(ans.y,anj)+vec2f(.031f,.113f),anl);let _e44=aod;aod=mix(_e44,_e43*vec4f(1f,ani.x,1f,1f),anm);}
let anv=anj*37f;let _e57=b_eb(vec2f(floor(anv),17f));let anx=dot(ani,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let any_=(fract(anv)-(.23f+(.54f*_e57)))+(.032f*anx);let _e78=aod.x;let anz=(any_*38f)+(.46f*_e78);let _e88=b_ep(anl.y*1600f);let _e91=aod.x;let aoa=(smoothstep(-.32f,.84f,anx)*_e88)*smoothstep(-.5f,.1f,ant+_e91);let aob=1f-smoothstep(0f,1f,abs(anz));let aoc=1f-smoothstep(0f,1f,abs(anz-.85f));let _e111=aod;return _e111+vec4f((.56f*ant)+(aoa*((.39f*aoc)-(.57f*aob))),0f,(aoa*.18f)*(aob-aoc),0f);}
fn b_ars(aof:vec3f,aog:Bdd,aoh:f32,aoi:Bch,aoj:vec3f,aok:f32,aol:f32,aom:i32,aon:vec2f,aoo:vec3f,aop:f32,aoq:f32,aor:f32,aos:f32,aot:f32)->Bcm{var ari:f32;var arj:vec4f=vec4(0f);var ark:vec4f=vec4(0f);var arl:vec4f=vec4(0f);var arm:vec2f;var arn:vec2f=vec2(0f);var aro:vec3f;var arp:vec3f=vec3(0f);var arq:vec3f=vec3(0f);var arr:vec2f;let apj=normalize(aof.yz);let apk=aog.db;let _e18=b_ez(apj);ari=_e18;let apl=ari;let apm=vec2f(-(apj.y),apj.x);let apn=vec2f(dot(aoi.cb,apm),dot(aoi.cc,apm));let apo=vec2f(aoi.bz.x,aoi.ca.x);let app=((aoi.bx*apo.y)-(aoi.by*apo.x))*sign((apn.x*apo.y)-(apn.y*apo.x));let apq=aoi.ce;let apr=aoi.cf;let aps=(aoi.bx*apo.x)+(aoi.by*apo.y);let apt=max(length(aoi.bx),length(aoi.by));let apu=smoothstep(.0005f,.002f,apt);let apv=1f-(.82f*apu);let apw=max(length(aoi.cb),length(aoi.cc));let apx=1f-smoothstep(.24f,.85f,apw);let _e83=textureDimensions(bark_atlas_b);let apy=i32(u32(round(log2(f32(_e83.x))))+1u)-1i;if(apx<=0f){let apz=textureLoad(bark_atlas_b,vec2(0i),apy);return Bcm(aoj,0f,1f,vec4f(apz.xy,0f,0f));}
let _e116=b_hh(apk);let _e117=b_hh(apq);let _e118=b_hh(apr);let _e119=ari;if(_e119<1f){let _e127=textureSampleGrad(bark_atlas_a,bark_repeat,_e116.xy,_e117.xy,_e118.xy);arj=_e127;let _e133=textureSampleGrad(bark_atlas_b,bark_repeat,_e116.xy,_e117.xy,_e118.xy);arl=_e133;}
let _e134=ari;if(_e134>0f){let _e142=textureSampleGrad(bark_atlas_a,bark_repeat,_e116.zw,_e117.zw,_e118.zw);ark=_e142;let _e144=arj.z;let _e146=ark.z;let _e147=ari;let _e149=b_alp(_e144,_e146,_e147,apk.y);ari=_e149;let _e150=arl;let _e156=textureSampleGrad(bark_atlas_b,bark_repeat,_e116.zw,_e117.zw,_e118.zw);let _e157=ari;arl=mix(_e150,_e156,_e157);}
if(apx<1f){let _e164=textureLoad(bark_atlas_b,vec2(0i),apy);let _e165=arl;arl=mix(_e164,_e165,apx);}
let _e168=arj;let _e169=ark;let _e170=ari;let aqe=mix(_e168,_e169,_e170);let _e172=b_zh(aoh);let aqg=mix((.45f*apx)*(1f-apu),1f,_e172);let _e181=b_fk(aoh,aot);let _e182=b_ff(_e181,aos);let aqh=(apx*_e172)*_e182;let aqi=aqe.z-.5019608f;let _e189=arj.x;let _e194=ark.x;let _e197=ari;let aqj=vec2f(mix(-(apj.y)*(_e189-.5019608f),apj.x*(_e194-.5019608f),_e197),aqe.y-.5019608f)*2.007874f;let aqk=app-(aoj*dot(aoj,app));let aql=aqk*inverseSqrt(max(dot(aqk,aqk),.000000000000000000000001f));let aqm=cross(aoj,aql);let aqn=aqm*sign(dot(aqm,aps));let aqo=sqrt(max(.02f,1f-dot(aqj,aqj)));let aqp=smoothstep(0f,.002f,aok);let _e226=b_he(aok,aoi.cg);let _e229=u.bg;let aqr=abs(dot(aoj,normalize(_e229.xyz-aoo)));let aqs=mix(.18f,1f,smoothstep(.1f,.58f,aqr));let aqt=mix(.32f,1f,smoothstep(.1f,.54f,aqr));let _e247=b_alx(aoh,aos,aqg);let aqu=max(aqh,apx*_e247)*mix(.32f,aol,aqp);arm=aqj*(aqu*aqs);if(aoq>0f){let _e259=b_us(aor,aok);let aqv=(aoq*apx)*max(_e259-aqu,0f);let _e267=ari;if(_e267<1f){let _e273=b_aml(_e116.xy,apq.xy,apr.xy,aom,_e226);arn=_e273*vec2f(-(apj.y),1f);}
let _e279=ari;if(_e279>0f){let _e282=arn;let _e286=b_aml(_e116.zw,apq.zw,apr.zw,aom,_e226);let _e291=ari;arn=mix(_e282,_e286*vec2f(apj.x,1f),_e291);}
let _e293=arm;let _e294=arn;arm=_e293+(_e294*aqv);}
let _e299=arm.x;let _e303=arm.y;aro=normalize(((aoj*aqo)+(aql*_e299))+(aqn*_e303));let aqw=abs(apq)+abs(apr);let aqx=max(1.15f*aon.x,.00001f);let _e325=b_ep(apt/aqx);let aqy=(((aon.y*apx)*aqg)*smoothstep(0f,.001f,aon.x))*_e325;if(aqy>0f){let _e332=ari;if(_e332<1f){let _e337=b_la(apk.xy,aqx,aqw.xy,_e226);arp=_e337*vec3f(1f,-(apj.y),1f);}
let _e344=ari;if(_e344>0f){let _e349=b_la(apk.zw,aqx,aqw.zw,_e226);let aqz=_e349*vec3f(1f,apj.x,1f);let _e355=arp;let _e356=ari;arp=mix(_e355,aqz,_e356);}
let _e358=arp;arp=_e358*aqy;let _e361=arl.z;let _e363=arp.x;arl.z=_e361+(.28f*_e363);let _e367=aro;let _e369=arp.y;let _e372=arp.z;aro=normalize(_e367-(.3f*((aql*_e369)+(aqn*_e372))));}
let _e381=u.bg;let ara=length(_e381.xyz-aoo);let arb=((((1f-smoothstep(1.4f,2.35f,ara))*(1f-smoothstep(.0007f,.0016f,apt)))*smoothstep(.18f,.55f,aqr))*apx)*aqg;if(arb>0f){let _e407=ari;if(_e407<1f){let _e412=b_mg(apk.xy,aqw.xy,apt,aqp,aop,_e226);arq=_e412*vec3f(1f,-(apj.y),1f);}
let _e419=ari;if(_e419>0f){let _e424=b_mg(apk.zw,aqw.zw,apt,aqp,aop,_e226);let arc=_e424*vec3f(1f,apj.x,1f);let _e430=arq;let _e431=ari;arq=mix(_e430,arc,_e431);}
let ard=smoothstep(.004f,.02f,aok);let are=((arb*mix(.24f,.56f,aqh))*mix(.32f,1f,ard))*(1f-(.44f*aop));let _e450=arl.z;let _e454=arq.x;arl.z=_e450+((.42f*are)*_e454);let _e458=arl.w;let _e464=arq.x;arl.w=_e458+((mix(.26f,.64f,ard)*are)*_e464);let _e467=aro;let _e471=arq.y;let _e474=arq.z;aro=normalize(_e467-((.86f*are)*((aql*_e471)+(aqn*_e474))));}
let _e482=arl;arr=(2f*aqg)*(_e482.zw-vec2(.5019608f));let _e493=b_ep(apt*880f);let arf=((1f-_e172)*apx)*_e493;if(arf>0f){let arg=vec2f(aoh*(length(aoi.cb)+length(aoi.cc)),abs(apo.x)+abs(apo.y));let _e510=b_aoe(apj,aof.x,aoh,arg,apl);let _e511=aro;aro=normalize(_e511-((arf*aqs)*((aql*_e510.y)+(aqn*_e510.z))));let _e522=arr.x;arr.x=_e522+(arf*(_e510.x+_e510.w));}
let _e528=aro;let _e536=arl;let _e539=arr.x;let _e541=arr.y;return Bcm(_e528,((aqi*aqu)*aqp)*aqt,mix(1f,aqe.w,aqu*aqt),vec4f(_e536.xy,_e539,_e541*apv));}
fn b_asv(art:vec3f,aru:f32,arv:Bcm,arw:Bch,arx:vec2f,ary:vec3f,arz:f32,asa:f32,asb:vec4f,asc:f32)->Bcz{var ast:vec2f=vec2(0f);var asu:bool;let asn=normalize(art.yz);if(asb.z>0f){asu=asb.y>0f;}else{asu=false;}
let _e24=asu;if _e24{let _e28=b_ahu(asn,art.x,aru,arx,asb,b_dx);ast=asb.z*_e28;}
let aso=1f-smoothstep(.24f,.85f,max(length(arw.cb),length(arw.cc)));let asp=mix(1f,.89f,asa*aso)-(.12f*arv.cl.z);let asq=vec3f(1.16f,1f,.76f)*arv.cl.z;let _e65=ast.x;let asr=(ary*max(vec3(.16f),vec3(1f)+asq))*(1f+(asb.w*_e65));let _e74=ast.y;let ass=(-.03f*asb.y)*_e74;let _e87=b_ez(asn);return Bcz(arv,asr,clamp(arz*asp,.04f,1f),0f,arv.ck*(1f-(.12f*asc)),ass,1f,0f,arw.cd,_e87,abs(arw.ce)+abs(arw.cf),0f);}
fn b_atd(asw:f32,asx:f32,asy:f32)->f32{let atc=smoothstep(0f,.1f,asx)*(1f-smoothstep(0f,.05f*max(asx,.01f),asy));return asw*(1f-atc);}
fn b_atn(ate:f32,atf:f32,atg:f32)->f32{let atk=max(atg,0f);let atl=((.5208f*exp(-1.744f*atk))+((ate*.2839f)*exp(-2.376f*atk)))+((atf*.3891f)*exp(-1.619f*atk));let atm=((.754f*exp(-1.62f*atk))+((ate*.5795f)*exp(-2.34f*atk)))+((atf*.3038f)*exp(-1.44f*atk));let _e46=u.bd.x;return mix(atl,atm,_e46);}
fn b_ats(ato:f32,atp:f32)->f32{return select(ato,ato+(.5f*atp),b_dv);}
fn b_atx(att:f32,atu:f32)->f32{return att*atu;}
fn b_aua(aty:f32)->f32{let _e8=b_eb(vec2f(aty*53f,(aty*131f)+11f));return _e8;}
fn b_aum(aub:f32,auc:f32,aud:f32,aue:f32)->f32{let auj=auc-aub;let auk=sqrt(max((aue*aue)-((.6f*auj)*auj),0f))/auj;if(auk<.001f){return smoothstep(aub,auc,aud);}
let aul=(aud-aub)/auj;let _e22=b_afi(aul+(.5f*auk));let _e26=b_afi(aul-(.5f*auk));return(_e22-_e26)/auk;}
fn b_ave(aun:f32,auo:f32,aup:f32,auq:f32,aur:vec3f,aus:f32,aut:f32)->f32{let _e8=b_aum(aup,aup+auq,aun,auo);let avc=clamp((aun-aup)/(aup+(2f*auq)),0f,1f);let _e21=b_aum(aup+auq,aup+(2.2f*auq),aun,auo);let avd=_e8*(1f-_e21);return(((_e8*aus)+((aur.x*avc)*_e8))+((aur.y*avd)*aus))+(((aur.z*1f)*avd)*smoothstep(0f,.25f,aut));}
fn b_axa(avf:vec2f,avg:f32,avh:f32,avi:f32,avj:vec2f,avk:vec2f,avl:vec4f,avm:vec3f)->Bdj{var awy:f32;var awz:f32;let avv=avm.x;let avw=avl.z;let avx=avl.w;let avy=select(0f,avm.z,b_dv);let _e15=b_ats(avx,avy);let _e17=b_atn(avw,_e15,avm.y);let _e19=b_atx(avl.x,avi);let awb=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return awb;}
let awc=_e19*(1f+max(avl.y,0f));let awd=1f+(3f*avy);let awe=_e19*awd;let awf=max(avj.x,avj.y)/_e19;let awg=1f+max(avl.y,0f);let awh=vec3f((avf*avh)/vec2(awe),avg/awc);let _e71=b_ev(vec2f(dot(awh.xy,vec2f(.9f,-.7f)),awh.z*1.3f),vec2f((avj.x*1.14f)/awe,(avj.y*1.3f)/awc));let _e90=b_ev(vec2f(dot(awh.xy,vec2f(-.6f,1.1f)),awh.z*1.1f),vec2f((avj.x*1.3f)/awe,(avj.y*1.1f)/awc));let awi=vec2f(_e71,_e90);let awj=(awh+vec3f(.9f*(avk-vec2(.5f)),.45f*((avk.x+avk.y)-1f)))+(.55f*vec3f(awi.x-.5f,awi.y-.5f,.5f*(awi.x-awi.y)));let awk=vec3f(awd,awd,awg);let _e123=b_xu(awj,awk,false);let _e125=b_aua(_e123.ah);let awn=(2f*_e125)-1f;let awo=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let awp=1f+(avv*((.4f*awn)+(.75f*awo)));let awq=.2f*max(avm.y,0f);let awr=vec3f(avw,avx,avy);awy=_e123.ag;let _e158=awy;let _e163=b_ave(_e158,awf,awq+.012f,.14f,awr,awp,_e123.ai);awz=_e163;let _e168=u.bd.x;if(_e168>0f){let aws=vec2f(avj.x/awe,avj.y/_e19)*8f;let _e188=b_ev(vec2f(dot(awh.xy,vec2f(.8f,-.6f)),awh.z*awg)*8f,aws);let _e203=b_ev((vec2f(dot(awh.xy,vec2f(-.6f,.8f)),awh.z*awg)*8f)+vec2f(17.3f,29.1f),aws);let _e204=awy;let awv=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_ave(awv,awf,awq+.006f,.06f,awr,awp,_e123.ai);let _e216=awz;let _e220=u.bd.x;awz=mix(_e216,_e215,_e220);let _e222=awy;let _e226=u.bd.x;awy=mix(_e222,awv,_e226);}
let _e228=awy;let awx=clamp(_e228/max(awf,.00001f),0f,1f);let _e235=awz;let _e245=awy;return Bdj(_e235,mix(.5f,_e125,awx),_e125,select(vec3(.5f),awj+(_e123.aj/awk),b_dv),clamp(.5f+(_e245/max(awf,.15f)),.5f,1f));}
fn b_axg(axb:vec3f)->f32{let axd=floor(axb);let _e9=b_eb(axd.xy+(vec2f(37f,17f)*axd.z));let _e21=b_eb((axd.xy+(vec2f(11f,29f)*axd.z))+vec2f(53.1f,91.7f));let _e28=b_aua(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_ayj(axh:vec2f,axi:f32,axj:f32,axk:f32,axl:vec2f,axm:vec4f,axn:vec3f)->vec3f{var ayg:bool;var ayh:bool;var ayi:bool;if!(axm.x<=0f){ayg=axk<=0f;}else{ayg=true;}
let _e16=ayg;if!(_e16){ayh=axj<=axk;}else{ayh=true;}
let _e22=ayh;if _e22{return vec3f(.5f,0f,0f);}
let axv=.3f+(.7f*smoothstep(2.5f,20f,axj/axk));let _e41=b_ep(max(axl.x,axl.y)/(axm.x*axv));let axx=smoothstep(1f,2.5f,axj/axk)*smoothstep(0f,.002f,min(axm.x,axk));let axy=axn.z*axx;if(_e41<=0f){let _e56=b_aez(axy);return vec3f(.5f,_e56,0f);}
let axz=(axh*axj)/vec2(axk);let _e65=b_axa(axz,axi,axk,axv,axl,vec2(.5f),axm,axn);let _e69=b_ats(axm.w,axn.z);let _e71=b_atn(axm.z,_e69,axn.y);let ayc=mix(.5f,_e65.df,axx*_e41);let ayd=(_e65.de-_e71)*_e41;if false{ayi=axn.z<=0f;}else{ayi=true;}
let _e86=ayi;if _e86{return vec3f(ayc,0f,ayd);}
let _e90=b_axg(_e65.dh);let _e91=b_afe(axy,_e90);let _e93=b_afe(axy,_e65.dg);let ayf=mix(_e91,_e93,_e65.di);let _e96=b_aez(axy);return vec3f(ayc,mix(_e96,ayf,_e41),ayd);}
fn b_ayq(ayk:vec3f,ayl:vec3f)->vec3f{let _e4=u.ba;let ayo=mix(ayk,_e4.xyz,ayl.z);let _e11=u.az.w;let ayp=ayo*(1f+(_e11*ayl.y));let _e19=u.ay;return mix(ayp,_e19.xyz,ayl.x);}
fn b_azv(ayr:f32,ays:f32,ayt:vec3f,ayu:f32,ayv:f32,ayw:f32,ayx:f32,ayy:f32,ayz:f32,aza:f32,azb:vec2f,azc:f32,azd:vec2f,aze:f32)->Baf{var azu:Baf;let _e16=u.bh;let azt=dot(ayt,_e16.xyz);let _e20=b_rf(ayr,ays,ayt.y,azt,ayu,ayv,ayw,ayx,ayy,ayz,aza,azb,azc,azd);azu=_e20;let _e24=azu.ac;let _e25=b_rk(_e24,aze);azu.ac=_e25;let _e26=azu;return _e26;}
fn b_bak(azw:Bcm,azx:f32,azy:f32,azz:f32,baa:f32,bab:f32,bac:f32)->f32{let _e12=b_tk(azw.cj,azw.cl.x,azw.cl.z,azx,azy,azz,baa,bab,bac);return _e12;}
fn b_bas(bal:Bcz,bam:Bcz,ban:f32)->Bcz{let bar=Bcm(normalize(mix(bal.cn.ci,bam.cn.ci,ban)),mix(bal.cn.cj,bam.cn.cj,ban),mix(bal.cn.ck,bam.cn.ck,ban),mix(bal.cn.cl,bam.cn.cl,ban));return Bcz(bar,mix(bal.co,bam.co,ban),mix(bal.cp,bam.cp,ban),mix(bal.cq,bam.cq,ban),mix(bal.cr,bam.cr,ban),mix(bal.cs,bam.cs,ban),mix(bal.ct,bam.ct,ban),mix(bal.cu,bam.cu,ban),mix(bal.cv,bam.cv,ban),mix(bal.cw,bam.cw,ban),mix(bal.cx,bam.cx,ban),mix(bal.cy,bam.cy,ban));}
fn b_bee(bat:Bbw,bau:Bch,bav:vec2f,baw:f32)->Bcz{var bdm:f32=1f;var bdn:bool;var bdo:Bdd;var bdp:vec3f;var bdq:bool;var bdr:bool;var bds:bool;var bdt:Bcm;var bdu:Bcz;var bdv:f32=0f;var bdw:vec2f=vec2(0f);var bdx:bool;var bdy:bool;var bdz:vec3f;var bea:f32;var beb:f32;var bec:f32;var bed:f32;let bbb=normalize(bat.br);let bbc=bat.bu.x;let bbd=normalize(bat.bt.yz);let bbe=bbd*bbc;let bbf=bau.bx;let bbg=bau.by;let bbh=bau.bz;let bbi=bau.ca;let _e19=u.ap.x;let bbj=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bdn=_e35>0f;}else{bdn=false;}
let _e39=bdn;if _e39{let _e51=b_ev(vec2f(dot(bbe,vec2f(.8f,.6f)),bat.bt.x)/vec2(bbj),bav/vec2(bbj));let _e52=bdm;let _e56=u.ap.y;bdm=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_za(bbc,max(bat.bu.y,0f));let _e68=b_ze(_e67);let _e71=u.am;let _e75=u.av;let bbn=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gp(bbc,_e81);let _e85=u.au;let bbp=mix(bbn,_e85.xyz,_e82);let _e88=b_zh(bbc);let _e92=u.an.x;let _e93=b_gy(_e92,_e68);let _e97=u.bf.w;let _e98=b_fk(bbc,_e97);let _e102=u.an.x;let bbs=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zm(bbc,_e68);let _e110=b_zu(bbc,_e68,_e109);let bbu=_e88*_e110;let bbv=max(bat.bs.y,0f);let bbw=baw*smoothstep(1.8f,3.5f,bbv/max(bbc,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bbx=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let bby=saturate(bbx+_e146);let _e149=b_zy(_e68);let _e152=b_yg();let _e159=u.an.x;let _e163=u.bi.x;let _e168=u.ao.y;let _e169=b_aeu(bat.bt,bbc,bat.bs,bbb,bav,bbu,_e68*_e152,bat.bv.z,_e159,i32(_e163),_e168,bau);bdo=_e169;let _e172=bdo.da;bdp=mix(_e172,bat.bt,bby*.9f);let _e180=u.bg;let bca=distance(_e180.xyz,bat.bs);if b_dv{bdq=_e88>0f;}else{bdq=false;}
let _e190=bdq;if _e190{bdr=bbx>0f;}else{bdr=false;}
let _e196=bdr;if _e196{let _e202=u.ao.z;bds=_e202>0f;}else{bds=false;}
let _e206=bds;if _e206{let _e209=u.bg;let bcb=dot(bbb,normalize(_e209.xyz-bat.bs));let bcc=max(bav.x,bav.y);let _e221=u.az.y;let _e228=u.ao.z;let bcd=((.03f*_e221)*bbx)*_e228;let _e238=b_ep(bcc/max(bcd,.00000001f));let bce=(((1f-smoothstep(3f,8f,bca))*_e238)*smoothstep(.24f,.65f,bcb))*bbs;if(bce>0f){let _e247=bdp;let bcf=normalize(_e247.yz);let _e251=bdp.x;let _e252=b_aip(bcf,_e251,bbc,bav);if(_e252>0f){let _e256=bdp.x;let _e258=b_ajn(bcf,_e256,bbc,_e68,bav,0f);let _e259=bdp;let _e264=b_alg(_e259,bbh,bbi,bbb,bbf,bbg,bat.bs,_e258-_e252,vec2f(_e258,0f),bbc,_e68,bav);let _e265=bdp;bdp=mix(_e265,_e264,bce);}
}
}
let _e268=bdo;let _e272=u.an.x;let _e279=u.bi.x;let _e283=u.be;let _e291=u.an.x;let _e295=u.bf.w;let _e296=b_ars(bat.bt,_e268,bbc,bau,bbb,_e88*_e272,mix(.32f,_e93,_e88),i32(_e279),_e283.xy,bat.bs,mix(1f,bby,_e88),_e109,bbu,_e291,_e295);bdt=_e296;if(_e88<1f){let _e302=bdt;let _e303=bdm;let _e308=u.am.w;let _e311=u.az;let _e312=b_asv(bat.bt,bbc,_e302,bau,bav,bbp*_e303,_e308,_e82,_e311,baw);bdu=_e312;if(_e88<=0f){let _e315=bdu;return _e315;}
}
let _e316=bdp;let bcj=normalize(_e316.yz);let _e322=u.az.y;let bck=((.05f*_e322)*bbx)*smoothstep(.55f,1.2f,bca);let bcl=max(bav,vec2(bck));let _e337=u.bc.x;let _e341=u.bc.y;let _e345=u.ba.w;let _e346=bdv;let _e347=b_atd(_e341,_e345,_e346);let _e350=u.bc;let bcm=vec4f(_e337,_e347,_e350.zw);let _e354=bdp.x;let _e358=u.an.x;let _e361=u.ao;let _e366=u.ba.w;let _e368=b_ayj(bcj,_e354,bbc,_e358,bcl,bcm,vec3f(_e361.xw,_e366));if b_dv{let _e378=u.az.z;bdx=_e378>0f;}else{bdx=false;}
let _e382=bdx;if _e382{let _e388=u.az.y;bdy=_e388>0f;}else{bdy=false;}
let _e392=bdy;if _e392{let _e396=u.az.z;let _e398=bdp.x;let _e401=u.az;let _e403=b_ahu(bcj,_e398,bbc,bcl,_e401,b_dx);bdw=_e396*_e403;}
let _e407=bdt.cl.y;let _e411=u.ay.w;let bco=_e407*_e411;let _e414=bdw.x;let _e417=b_ayq(bbp,vec3f(bco,_e414,_e368.y));bdz=_e417;let _e420=bdt.cj;let bcp=max(_e420,0f);let _e424=bdt.cj;let bcq=max(-(_e424),0f);let _e428=bdz;let bcr=dot(_e428,vec3f(.2126f,.7152f,.0722f));let _e435=bdz;let _e439=u.as_;let bcs=(vec3(bcr)-_e435)+_e439.xyz;let _e444=u.bh;let bct=smoothstep(-.45f,.65f,-(dot(bbb,_e444.xyz)));let _e453=u.bh;let bcu=saturate(.5f-(.5f*dot(bbb,_e453.xyz)));let bcv=bcu*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbv));let _e470=bdz;let _e473=u.aq;let _e478=u.aq.w;let _e484=u.ar;let _e489=u.ar.w;let _e494=u.as_.w;let _e501=u.at;let _e506=u.at.w;let bcw=((_e470+((_e473.xyz*_e478)*bcq))+(((_e484.xyz*_e489)+(bcs*_e494))*bcp))+((_e501.xyz*_e506)*bcv);let _e513=u.ao.x;bea=_e513*((2f*_e368.x)-1f);let _e522=bdt.cj;let bcx=smoothstep(-.18f,.14f,_e522);let bcy=smoothstep(.015f,.003f,max(bav.x,bav.y));beb=_e368.z;let _e536=beb;let _e541=bea;let bcz=vec3(1f+((.1f*bbs)*_e536))+(((_e541*mix(.28f,.62f,bcx))*mix(1f,.45f,bcy))*vec3f(.32f,.27f,.19f));let bda=1f-smoothstep(0f,.22f+bbc,bbv);let _e562=bdm;let _e564=bdt.ck;let _e568=u.am.w;let _e576=u.bf.x;let _e577=b_azv(bbv,bbc,bbb,_e562,bcq,_e564,bbw,_e568,bco,bat.bv.x,bbe,bat.bt.x,bav,_e576);let bdc=_e577.ad;let _e581=bdt.cl.z;let _e587=u.ap.y;let _e593=u.ap.x;let _e600=bdt.cl.w;let bdd=(1f+_e581)+(((.6f*_e587)*smoothstep(0f,.02f,_e593))*_e600);let _e604=bdm;let bde=saturate((((bcw*bcz)*_e604)*bdd)*_e577.aa)*(1f-(.28f*bdc));let bdf=mix(bde,_e577.ab,_e577.ac);if(_e577.ac>.001f){let bdg=normalize(bbb+vec3f(0f,.48f,0f));let _e629=bdt.ci;bdt.ci=normalize(mix(_e629,bdg,.52f*_e577.ac));}
let bdh=max(bda,bbw);let _e637=bdt.ck;let _e641=u.ap.z;bec=_e637*(1f-(_e641*bdh));let _e650=u.bc.x;let _e656=u.ba.w;let _e658=beb;let bdi=((.018f*_e650)*_e656)*_e658;let _e663=u.az.y;let _e667=bdw.y;let bdj=bbs*(((-.03f*_e663)*_e667)+bdi);let _e671=bdt;let _e675=u.am.w;let _e679=u.an.z;let _e680=b_bak(_e671,_e675,_e679,_e68,_e67,bco,bdc);bed=_e680;let _e682=bed;bed=mix(_e682,.95f,.85f*_e577.ac);let _e691=u.bf.w;let _e692=b_fk(bbc,_e691);let _e696=u.an.x;let _e697=b_ff(_e692,_e696);let _e701=u.an.x;let bdk=(_e697*smoothstep(.015f,.032f,_e701))*(1f-smoothstep(.08f,.35f,bby));let _e712=bdt;let _e713=bed;let _e714=bec;let _e716=bdo.dc;let _e718=bdo.db;let _e719=b_ez(bbd);let bdl=Bcz(_e712,bdf,_e713,bco,_e714,bdj,_e716,bdk,_e718,_e719,abs(bau.ce)+abs(bau.cf),_e577.ac);if(_e88<1f){let _e729=bdu;let _e730=b_bas(_e729,bdl,_e88);return _e730;}
return bdl;}
fn b_bem(bef:f32,beg:vec3f,beh:vec3f)->vec2f{let bel=.22f*max(length(beg),length(beh));let _e8=dpdx(bef);let _e9=dpdy(bef);return clamp(vec2f(_e8,_e9),vec2(-(bel)),vec2(bel));}
fn b_bff(ben:vec3f,beo:vec3f,bep:vec3f,beq:vec3f,ber:f32,bes:f32)->vec3f{let bez=cross(beq,ben);let bfa=cross(ben,bep);let bfb=dot(bep,bez);let _e11=u.bg;let bfc=abs(dot(ben,normalize(_e11.xyz-beo)));let bfd=(ber*bez)+(bes*bfa);let bfe=normalize(ben-((bfd*sign(bfb))/vec3(max(abs(bfb),.0000000001f))));return normalize(mix(ben,bfe,smoothstep(0f,.6f,bfc)));}
fn b_biq(bfg:vec3f,bfh:vec3f,bfi:vec3f,bfj:Bcm,bfk:f32,bfl:f32,bfm:f32,bfn:f32,bfo:f32,bfp:vec4f,bfq:f32,bfr:vec4f,bfs:vec4f,bft:f32,bfu:f32,bfv:vec2f,bfw:vec2f,bfx:f32)->Bdq{var bih:vec3f;var bii:vec3f;var bij:f32;var bik:f32=1f;var bil:f32;var bim:f32=0f;var bin:f32;var bio:vec3f;var bip:bool;let _e20=u.bh;let bgq=_e20.xyz;let _e24=u.bg;let bgr=_e24.xyz-bfh;let bgs=length(bgr);let bgt=normalize(bgr);let bgu=1f-smoothstep(24f,36f,bgs);bih=bfg;bii=bfi;bij=bfk;bil=bfl;bin=bfn;if(bgu>0f){bim=saturate(-2.4f*bfj.cj)*bgu;let bgv=dot(bfi,vec3f(.3f,.6f,.1f));let _e55=bii;let _e60=bij;let _e61=b_sp(_e55,bfj.cj,bfj.ck,bfj.cl.w,bfo,bgu,_e60,bfs,bft);bii=_e61.xyz;bij=_e61.w;let _e70=bih;let bgx=(((((bfo*(1f-smoothstep(5.5f,8.5f,bgs)))*smoothstep(.24f,.56f,abs(dot(_e70,bgt))))*smoothstep(.008f,.095f,bfj.cj))*smoothstep(.55f,.88f,bfj.ck))*(1f-(.85f*bfu)))*bgu;if(bgx>.005f){let _e97=b_pa(bfp,bfq,bfr,bfj.cl.w,bfv,bfw,bfx);let bgz=_e97.x*bgx;if(bgz>.001f){let bha=vec3f(.26f,.29f,.23f)*clamp((bgv*2f)+.42f,.48f,1.25f);let _e114=bii;bii=mix(_e114,bha,.6f*bgz);let _e118=bin;bin=max(_e118,bgz);let _e129=bih.y;let bhb=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bih;let bhc=normalize(cross(bhb,_e134));let _e137=bih;let bhd=cross(_e137,bhc);let bhe=(.22f*bgx)*(1f-smoothstep(2f,5f,bgs));let _e147=bih;bih=normalize(_e147-(bhe*((bhc*_e97.y)+(bhd*_e97.z))));}
}
let bhf=clamp(bfs.w*smoothstep(.01f,.25f,-(bfj.cj)),0f,1f);let _e166=bim;let bhg=(_e166*smoothstep(.58f,.84f,bfk))*(1f-(.75f*bhf));let _e176=bim;let bhh=_e176*(1f-smoothstep(.58f,.8f,bfk));let _e183=bij;let _e184=bin;bij=saturate(_e183+(bgu*(((.14f*_e184)-(.1f*bfj.cl.z))-(.08f*bfj.cl.w))));let _e200=bij;let _e201=bin;bij=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bij;bij=mix(_e207,.95f,saturate(.85f*bfu));let _e213=bij;bij=mix(_e213,.94f,bhg);let _e216=bij;bij=mix(_e216,.55f,.65f*bhh);let _e221=bil;bil=max(_e221,.03f*bhh);let _e225=bil;let _e230=bin;bil=_e225*(((1f-(.86f*bhg))*(1f-(.82f*_e230)))*(1f-(.88f*bfu)));let _e242=bih;let _e243=bij;let _e244=b_mv(_e242,bgt,bgq,_e243);bik=mix(1f,_e244,bgu);}
let _e247=bii;let _e248=bik;bio=_e247*_e248;let _e251=bih;let bhi=dot(_e251,bgq);let _e253=bih;let bhj=dot(_e253,bgt);let bhk=1f-saturate(bhj);let _e258=bij;let _e264=bim;let bhl=((smoothstep(.62f,.94f,_e258)*bfj.ck)*(1f-(.85f*_e264)))*bgu;let bhm=(bfu*.92f)*bgu;let bhn=max(bhl,bhm);let _e275=bii;let bho=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bhp=vec3f(.18f,.24f,.06f);let bhq=mix(bho,bhp,saturate(bfu*1.15f));let bhr=mix(.11f,.24f,bfu);let bhs=bhq*((pow(bhk,mix(4.2f,3f,bfu))*bhn)*bhr);if(min(bhi,bhj)>0f){bip=bfm>0f;}else{bip=false;}
let _e313=bip;if _e313{let bht=normalize(bgq+bgt);let _e316=bih;let bhu=saturate(dot(_e316,bht));let _e319=bil;if(_e319>0f){let bhv=1f-saturate(dot(bht,bgt));let bhw=((((bhv*bhv)*bhv)*bhv)*bhv)*smoothstep(0f,.02f,bfl);let _e334=bil;let bhx=mix(_e334,1f,bhw)*(1f-((bgu*saturate(-3f*bfj.cj))*.7f));let _e347=bij;let _e348=bij;let bhy=max(.08f,_e347*_e348);let bhz=1f-((bhu*bhu)*(1f-(bhy*bhy)));let bia=bhy*bhy;let bib=vec2f(bhi,bhj)*sqrt(vec2(bia)+((1f-bia)*vec2f(bhj*bhj,bhi*bhi)));let bic=.5f/max(bib.x+bib.y,.000001f);let bid=((bhy*bhy)*bic)/(bhz*bhz);let _e382=bio;bio=mix(_e382,vec3(bid),bhx);}
if(bhn>.001f){let _e390=b_nc(mix(.55f,.72f,bfu),bhu);let bif=.25f/max((bhi+bhj)-(bhi*bhj),.12f);let big=(((pow(bhk,mix(3f,2.4f,bfu))*_e390)*bif)*bhn)*mix(.14f,.26f,bfu);let _e409=bio;bio=_e409+(bhq*big);}
}
let _e412=bii;let _e413=bio;let _e414=bij;let _e415=bil;let _e416=bih;return Bdq(_e412,_e413,_e414,_e415,bhs,_e416);}
fn b_biv(bir:f32,bis:f32)->f32{return min(1f,bir*(2.1f-(1.45f*bis)));}
fn tree_bark(biw:vec3f,bix:vec4f,biy:vec3f,biz:vec3f,bja:vec3f,bjb:mat4x4f,bjc:mat4x4f,bjd:mat4x4f,bje:mat4x4f,bjf:mat4x4f)->mat4x4f{var bke:vec3f;var bkf:bool;var bkg:bool;let bjq=vec4(0f);u=Bbq(bjb[0],bjb[1],bjb[2],bjb[3],bjc[0],bjc[1],bjc[2],bjc[3],bjd[0],bjd[1],bjd[2],bjd[3],bje[0],bje[1],bje[2],bje[3],bjf[0],bjf[1],bjf[2],bjf[3],vec4f(biz,1f),vec4f(bja,0f),vec4(0u),bjq,bjq,bjq,bjq,bjq,bjq,bjq);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_xz(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bjr=bix.w;let bjs=normalize(bix.yz);let bjt=bjs*bjr;let bju=Bbw(biy,biw,vec3f(bix.x,bjs),vec4f(bjr,biw.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(bjt);let _e94=dpdy(bjt);let _e98=fwidth(bix.x);let bjv=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_ye(_e103,_e107);let _e109=b_yg();let bjw=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_ff(bjr,_e123);let _e126=b_yv(biw,bju.bt,bjr,_e115,_e119,_e124*bjw);let _e128=b_bee(bju,_e126,bjv,0f);let _e130=dpdx(biw);let _e131=dpdy(biw);let _e132=b_bem(_e128.cs,_e130,_e131);bke=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bkg=_e151>0f;}else{bkg=true;}
let _e155=bkg;bkf=_e155;}else{bkf=false;}
let _e157=bkf;if _e157{let _e158=bke;let _e159=dpdx(biw);let _e160=dpdy(biw);let _e163=b_bff(_e158,biw,_e159,_e160,_e132.x,_e132.y);bke=_e163;}
let _e164=bke;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_he(_e189,_e193);let _e196=b_biq(_e164,biw,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,bjt,bix.x);let bkb=max(-(_e128.cn.cj),0f);let bkc=max(dot(_e196.dp,bja),0f);let _e209=u.ao.y;let _e210=b_biv(bkb,bkc);let bkd=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*bkd,_e196.dn,0f,0f),bjq);}`;
