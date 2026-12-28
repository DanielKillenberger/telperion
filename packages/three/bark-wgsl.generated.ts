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
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->vec2f{return vec2f(mix(zz,aaa,aab),aab);}
fn b_aat(aai:vec4f,aaj:f32,aak:i32,aal:f32)->f32{var aas:f32=0f;let _e4=b_hh(aai);if(aaj<1f){let _e12=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.xy,aal);aas=_e12.z;}
if(aaj>0f){let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,_e4.zw,aal);let aar=_e19.z;let _e21=aas;let _e23=b_aah(_e21,aar,aaj,aai.y);aas=_e23.x;}
let _e25=aas;return _e25-.5019608f;}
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
fn b_alo(alh:f32,ali:f32,alj:f32)->f32{let aln=mix(.15f,1f,smoothstep(1f,2.5f,alh/max(ali,.0001f)));return(alj*aln)*(.32f+(.24f*smoothstep(.01f,.05f,alh)));}
fn b_amc(alp:vec2f,alq:vec2f,alr:vec2f,als:i32,alt:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let alz=f32(_e7.x);let ama=log2(alz)+(.25f*log2(max(dot(alq,alq)*dot(alr,alr),.000000000000000000000001f)));let _e21=b_ug(0f);let _e22=b_un(_e21,alt,alz);let amb=max(_e22,ama);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,alp,amb);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_amy(amd:vec2f,ame:vec2f)->vec4f{var amx:vec4f;let amh=vec2f(830f,510f);let _e7=b_kd(amd*amh,ame*amh);let amj=_e7.x-.5f;let amk=vec2f(1460f,215f);let aml=ame*amk;let _e21=b_kd((amd*amk)+(vec2f(.58f,.09f)*amj),aml);let _e25=b_ep(max(aml.x,aml.y));let amo=_e25*(_e21.x-.5f);let _e37=b_ep(max(ame.x*amh.x,ame.y*amh.y));let amq=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);amx=vec4f((.78f*amo)+((.72f*amj)*_e37),amq,0f);let amr=vec2f(1930f,2990f);let ams=ame*amr;let _e67=b_ep(max(ams.x,ams.y));if(_e67>0f){let amu=vec2f(.72f*amj,.85f*amo);let _e81=b_kd(((amd*amr)+amu)+vec2f(37.1f,16.3f),ams);let amw=smoothstep(.68f,.95f,_e81.x);let _e86=amx;amx=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*amw));}
let _e102=amx;return _e102;}
fn b_anv(amz:vec2f,ana:f32,anb:f32,anc:vec2f,and:f32)->vec4f{var anu:vec4f=vec4(0f);let anj=amz*anb;let _e17=b_ev(vec2f(dot(anj,vec2f(319f,248f)),ana*81f),anc*vec2f(405f,81f));let ank=_e17-.5f;if(and<1f){let _e27=b_amy(vec2f(anj.x,ana),anc);anu=_e27*vec4f(1f,-(amz.y),1f,1f);}
if(and>0f){let _e43=b_amy(vec2f(anj.y,ana)+vec2f(.031f,.113f),anc);let _e44=anu;anu=mix(_e44,_e43*vec4f(1f,amz.x,1f,1f),and);}
let anm=ana*37f;let _e57=b_eb(vec2f(floor(anm),17f));let ano=dot(amz,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let anp=(fract(anm)-(.23f+(.54f*_e57)))+(.032f*ano);let _e78=anu.x;let anq=(anp*38f)+(.46f*_e78);let _e88=b_ep(anc.y*1600f);let _e91=anu.x;let anr=(smoothstep(-.32f,.84f,ano)*_e88)*smoothstep(-.5f,.1f,ank+_e91);let ans=1f-smoothstep(0f,1f,abs(anq));let ant=1f-smoothstep(0f,1f,abs(anq-.85f));let _e111=anu;return _e111+vec4f((.56f*ank)+(anr*((.39f*ant)-(.57f*ans))),0f,(anr*.18f)*(ans-ant),0f);}
fn b_arl(anw:vec3f,anx:Bdd,any_:f32,anz:Bch,aoa:vec3f,aob:f32,aoc:f32,aod:i32,aoe:vec2f,aof:vec3f,aog:f32,aoh:f32,aoi:f32,aoj:f32,aok:f32)->Bcm{var ara:f32;var arb:vec4f=vec4(0f);var arc:vec4f=vec4(0f);var ard:vec4f=vec4(0f);var are:f32;var arf:vec2f;var arg:vec2f=vec2(0f);var arh:vec3f;var ari:vec3f=vec3(0f);var arj:vec3f=vec3(0f);var ark:vec2f;let apa=normalize(anw.yz);let apb=anx.db;let _e18=b_ez(apa);ara=_e18;let apc=ara;let apd=vec2f(-(apa.y),apa.x);let ape=vec2f(dot(anz.cb,apd),dot(anz.cc,apd));let apf=vec2f(anz.bz.x,anz.ca.x);let apg=((anz.bx*apf.y)-(anz.by*apf.x))*sign((ape.x*apf.y)-(ape.y*apf.x));let aph=anz.ce;let api=anz.cf;let apj=(anz.bx*apf.x)+(anz.by*apf.y);let apk=max(length(anz.bx),length(anz.by));let apl=smoothstep(.0005f,.002f,apk);let apm=1f-(.82f*apl);let apn=max(length(anz.cb),length(anz.cc));let apo=1f-smoothstep(.24f,.85f,apn);let _e83=textureDimensions(bark_atlas_b);let app=i32(u32(round(log2(f32(_e83.x))))+1u)-1i;if(apo<=0f){let apq=textureLoad(bark_atlas_b,vec2(0i),app);return Bcm(aoa,0f,1f,vec4f(apq.xy,0f,0f));}
let _e116=b_hh(apb);let _e117=b_hh(aph);let _e118=b_hh(api);let _e119=ara;if(_e119<1f){let _e127=textureSampleGrad(bark_atlas_a,bark_repeat,_e116.xy,_e117.xy,_e118.xy);arb=_e127;let _e133=textureSampleGrad(bark_atlas_b,bark_repeat,_e116.xy,_e117.xy,_e118.xy);ard=_e133;}
let _e135=arb.z;are=_e135;let _e137=ara;if(_e137>0f){let _e145=textureSampleGrad(bark_atlas_a,bark_repeat,_e116.zw,_e117.zw,_e118.zw);arc=_e145;let _e147=arb.z;let _e149=arc.z;let _e150=ara;let _e152=b_aah(_e147,_e149,_e150,apb.y);ara=_e152.y;are=_e152.x;let _e155=ard;let _e161=textureSampleGrad(bark_atlas_b,bark_repeat,_e116.zw,_e117.zw,_e118.zw);let _e162=ara;ard=mix(_e155,_e161,_e162);}
if(apo<1f){let _e169=textureLoad(bark_atlas_b,vec2(0i),app);let _e170=ard;ard=mix(_e169,_e170,apo);}
let _e173=arb;let _e174=arc;let _e175=ara;let apw=mix(_e173,_e174,_e175);let _e177=b_zh(any_);let apy=mix((.45f*apo)*(1f-apl),1f,_e177);let _e186=b_fk(any_,aok);let _e187=b_ff(_e186,aoj);let apz=(apo*_e177)*_e187;let _e189=are;let aqa=_e189-.5019608f;let _e194=arb.x;let _e199=arc.x;let _e202=ara;let aqb=vec2f(mix(-(apa.y)*(_e194-.5019608f),apa.x*(_e199-.5019608f),_e202),apw.y-.5019608f)*2.007874f;let aqc=apg-(aoa*dot(aoa,apg));let aqd=aqc*inverseSqrt(max(dot(aqc,aqc),.000000000000000000000001f));let aqe=cross(aoa,aqd);let aqf=aqe*sign(dot(aqe,apj));let aqg=sqrt(max(.02f,1f-dot(aqb,aqb)));let aqh=smoothstep(0f,.002f,aob);let _e231=b_he(aob,anz.cg);let _e234=u.bg;let aqj=abs(dot(aoa,normalize(_e234.xyz-aof)));let aqk=mix(.18f,1f,smoothstep(.1f,.58f,aqj));let aql=mix(.32f,1f,smoothstep(.1f,.54f,aqj));let _e252=b_alo(any_,aoj,apy);let aqm=max(apz,apo*_e252)*mix(.32f,aoc,aqh);arf=aqb*(aqm*aqk);if(aoh>0f){let _e264=b_us(aoi,aob);let aqn=(aoh*apo)*max(_e264-aqm,0f);let _e272=ara;if(_e272<1f){let _e278=b_amc(_e116.xy,aph.xy,api.xy,aod,_e231);arg=_e278*vec2f(-(apa.y),1f);}
let _e284=ara;if(_e284>0f){let _e287=arg;let _e291=b_amc(_e116.zw,aph.zw,api.zw,aod,_e231);let _e296=ara;arg=mix(_e287,_e291*vec2f(apa.x,1f),_e296);}
let _e298=arf;let _e299=arg;arf=_e298+(_e299*aqn);}
let _e304=arf.x;let _e308=arf.y;arh=normalize(((aoa*aqg)+(aqd*_e304))+(aqf*_e308));let aqo=abs(aph)+abs(api);let aqp=max(1.15f*aoe.x,.00001f);let _e330=b_ep(apk/aqp);let aqq=(((aoe.y*apo)*apy)*smoothstep(0f,.001f,aoe.x))*_e330;if(aqq>0f){let _e337=ara;if(_e337<1f){let _e342=b_la(apb.xy,aqp,aqo.xy,_e231);ari=_e342*vec3f(1f,-(apa.y),1f);}
let _e349=ara;if(_e349>0f){let _e354=b_la(apb.zw,aqp,aqo.zw,_e231);let aqr=_e354*vec3f(1f,apa.x,1f);let _e360=ari;let _e361=ara;ari=mix(_e360,aqr,_e361);}
let _e363=ari;ari=_e363*aqq;let _e366=ard.z;let _e368=ari.x;ard.z=_e366+(.28f*_e368);let _e372=arh;let _e374=ari.y;let _e377=ari.z;arh=normalize(_e372-(.3f*((aqd*_e374)+(aqf*_e377))));}
let _e386=u.bg;let aqs=length(_e386.xyz-aof);let aqt=((((1f-smoothstep(1.4f,2.35f,aqs))*(1f-smoothstep(.0007f,.0016f,apk)))*smoothstep(.18f,.55f,aqj))*apo)*apy;if(aqt>0f){let _e412=ara;if(_e412<1f){let _e417=b_mg(apb.xy,aqo.xy,apk,aqh,aog,_e231);arj=_e417*vec3f(1f,-(apa.y),1f);}
let _e424=ara;if(_e424>0f){let _e429=b_mg(apb.zw,aqo.zw,apk,aqh,aog,_e231);let aqu=_e429*vec3f(1f,apa.x,1f);let _e435=arj;let _e436=ara;arj=mix(_e435,aqu,_e436);}
let aqv=smoothstep(.004f,.02f,aob);let aqw=((aqt*mix(.24f,.56f,apz))*mix(.32f,1f,aqv))*(1f-(.44f*aog));let _e455=ard.z;let _e459=arj.x;ard.z=_e455+((.42f*aqw)*_e459);let _e463=ard.w;let _e469=arj.x;ard.w=_e463+((mix(.26f,.64f,aqv)*aqw)*_e469);let _e472=arh;let _e476=arj.y;let _e479=arj.z;arh=normalize(_e472-((.86f*aqw)*((aqd*_e476)+(aqf*_e479))));}
let _e487=ard;ark=(2f*apy)*(_e487.zw-vec2(.5019608f));let _e498=b_ep(apk*880f);let aqx=((1f-_e177)*apo)*_e498;if(aqx>0f){let aqy=vec2f(any_*(length(anz.cb)+length(anz.cc)),abs(apf.x)+abs(apf.y));let _e515=b_anv(apa,anw.x,any_,aqy,apc);let _e516=arh;arh=normalize(_e516-((aqx*aqk)*((aqd*_e515.y)+(aqf*_e515.z))));let _e527=ark.x;ark.x=_e527+(aqx*(_e515.x+_e515.w));}
let _e533=arh;let _e541=ard;let _e544=ark.x;let _e546=ark.y;return Bcm(_e533,((aqa*aqm)*aqh)*aql,mix(1f,apw.w,aqm*aql),vec4f(_e541.xy,_e544,_e546*apm));}
fn b_aso(arm:vec3f,arn:f32,aro:Bcm,arp:Bch,arq:vec2f,arr:vec3f,ars:f32,art:f32,aru:vec4f,arv:f32)->Bcz{var asm_:vec2f=vec2(0f);var asn:bool;let asg=normalize(arm.yz);if(aru.z>0f){asn=aru.y>0f;}else{asn=false;}
let _e24=asn;if _e24{let _e28=b_ahu(asg,arm.x,arn,arq,aru,b_dx);asm_=aru.z*_e28;}
let ash=1f-smoothstep(.24f,.85f,max(length(arp.cb),length(arp.cc)));let asi=mix(1f,.89f,art*ash)-(.12f*aro.cl.z);let asj=vec3f(1.16f,1f,.76f)*aro.cl.z;let _e65=asm_.x;let ask=(arr*max(vec3(.16f),vec3(1f)+asj))*(1f+(aru.w*_e65));let _e74=asm_.y;let asl=(-.03f*aru.y)*_e74;let _e87=b_ez(asg);return Bcz(aro,ask,clamp(ars*asi,.04f,1f),0f,aro.ck*(1f-(.12f*arv)),asl,1f,0f,arp.cd,_e87,abs(arp.ce)+abs(arp.cf),0f);}
fn b_asw(asp:f32,asq:f32,asr:f32)->f32{let asv=smoothstep(0f,.1f,asq)*(1f-smoothstep(0f,.05f*max(asq,.01f),asr));return asp*(1f-asv);}
fn b_atg(asx:f32,asy:f32,asz:f32)->f32{let atd=max(asz,0f);let ate=((.5208f*exp(-1.744f*atd))+((asx*.2839f)*exp(-2.376f*atd)))+((asy*.3891f)*exp(-1.619f*atd));let atf=((.754f*exp(-1.62f*atd))+((asx*.5795f)*exp(-2.34f*atd)))+((asy*.3038f)*exp(-1.44f*atd));let _e46=u.bd.x;return mix(ate,atf,_e46);}
fn b_atl(ath:f32,ati:f32)->f32{return select(ath,ath+(.5f*ati),b_dv);}
fn b_atq(atm:f32,atn:f32)->f32{return atm*atn;}
fn b_att(atr:f32)->f32{let _e8=b_eb(vec2f(atr*53f,(atr*131f)+11f));return _e8;}
fn b_auf(atu:f32,atv:f32,atw:f32,atx:f32)->f32{let auc=atv-atu;let aud=sqrt(max((atx*atx)-((.6f*auc)*auc),0f))/auc;if(aud<.001f){return smoothstep(atu,atv,atw);}
let aue=(atw-atu)/auc;let _e22=b_afi(aue+(.5f*aud));let _e26=b_afi(aue-(.5f*aud));return(_e22-_e26)/aud;}
fn b_aux(aug:f32,auh:f32,aui:f32,auj:f32,auk:vec3f,aul:f32,aum:f32)->f32{let _e8=b_auf(aui,aui+auj,aug,auh);let auv=clamp((aug-aui)/(aui+(2f*auj)),0f,1f);let _e21=b_auf(aui+auj,aui+(2.2f*auj),aug,auh);let auw=_e8*(1f-_e21);return(((_e8*aul)+((auk.x*auv)*_e8))+((auk.y*auw)*aul))+(((auk.z*1f)*auw)*smoothstep(0f,.25f,aum));}
fn b_awt(auy:vec2f,auz:f32,ava:f32,avb:f32,avc:vec2f,avd:vec2f,ave:vec4f,avf:vec3f)->Bdj{var awr:f32;var aws:f32;let avo=avf.x;let avp=ave.z;let avq=ave.w;let avr=select(0f,avf.z,b_dv);let _e15=b_atl(avq,avr);let _e17=b_atg(avp,_e15,avf.y);let _e19=b_atq(ave.x,avb);let avu=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return avu;}
let avv=_e19*(1f+max(ave.y,0f));let avw=1f+(3f*avr);let avx=_e19*avw;let avy=max(avc.x,avc.y)/_e19;let avz=1f+max(ave.y,0f);let awa=vec3f((auy*ava)/vec2(avx),auz/avv);let _e71=b_ev(vec2f(dot(awa.xy,vec2f(.9f,-.7f)),awa.z*1.3f),vec2f((avc.x*1.14f)/avx,(avc.y*1.3f)/avv));let _e90=b_ev(vec2f(dot(awa.xy,vec2f(-.6f,1.1f)),awa.z*1.1f),vec2f((avc.x*1.3f)/avx,(avc.y*1.1f)/avv));let awb=vec2f(_e71,_e90);let awc=(awa+vec3f(.9f*(avd-vec2(.5f)),.45f*((avd.x+avd.y)-1f)))+(.55f*vec3f(awb.x-.5f,awb.y-.5f,.5f*(awb.x-awb.y)));let awd=vec3f(avw,avw,avz);let _e123=b_xu(awc,awd,false);let _e125=b_att(_e123.ah);let awg=(2f*_e125)-1f;let awh=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let awi=1f+(avo*((.4f*awg)+(.75f*awh)));let awj=.2f*max(avf.y,0f);let awk=vec3f(avp,avq,avr);awr=_e123.ag;let _e158=awr;let _e163=b_aux(_e158,avy,awj+.012f,.14f,awk,awi,_e123.ai);aws=_e163;let _e168=u.bd.x;if(_e168>0f){let awl=vec2f(avc.x/avx,avc.y/_e19)*8f;let _e188=b_ev(vec2f(dot(awa.xy,vec2f(.8f,-.6f)),awa.z*avz)*8f,awl);let _e203=b_ev((vec2f(dot(awa.xy,vec2f(-.6f,.8f)),awa.z*avz)*8f)+vec2f(17.3f,29.1f),awl);let _e204=awr;let awo=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_aux(awo,avy,awj+.006f,.06f,awk,awi,_e123.ai);let _e216=aws;let _e220=u.bd.x;aws=mix(_e216,_e215,_e220);let _e222=awr;let _e226=u.bd.x;awr=mix(_e222,awo,_e226);}
let _e228=awr;let awq=clamp(_e228/max(avy,.00001f),0f,1f);let _e235=aws;let _e245=awr;return Bdj(_e235,mix(.5f,_e125,awq),_e125,select(vec3(.5f),awc+(_e123.aj/awd),b_dv),clamp(.5f+(_e245/max(avy,.15f)),.5f,1f));}
fn b_awz(awu:vec3f)->f32{let aww=floor(awu);let _e9=b_eb(aww.xy+(vec2f(37f,17f)*aww.z));let _e21=b_eb((aww.xy+(vec2f(11f,29f)*aww.z))+vec2f(53.1f,91.7f));let _e28=b_att(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_ayc(axa:vec2f,axb:f32,axc:f32,axd:f32,axe:vec2f,axf:vec4f,axg:vec3f)->vec3f{var axz:bool;var aya:bool;var ayb:bool;if!(axf.x<=0f){axz=axd<=0f;}else{axz=true;}
let _e16=axz;if!(_e16){aya=axc<=axd;}else{aya=true;}
let _e22=aya;if _e22{return vec3f(.5f,0f,0f);}
let axo=.3f+(.7f*smoothstep(2.5f,20f,axc/axd));let _e41=b_ep(max(axe.x,axe.y)/(axf.x*axo));let axq=smoothstep(1f,2.5f,axc/axd)*smoothstep(0f,.002f,min(axf.x,axd));let axr=axg.z*axq;if(_e41<=0f){let _e56=b_aez(axr);return vec3f(.5f,_e56,0f);}
let axs=(axa*axc)/vec2(axd);let _e65=b_awt(axs,axb,axd,axo,axe,vec2(.5f),axf,axg);let _e69=b_atl(axf.w,axg.z);let _e71=b_atg(axf.z,_e69,axg.y);let axv=mix(.5f,_e65.df,axq*_e41);let axw=(_e65.de-_e71)*_e41;if false{ayb=axg.z<=0f;}else{ayb=true;}
let _e86=ayb;if _e86{return vec3f(axv,0f,axw);}
let _e90=b_awz(_e65.dh);let _e91=b_afe(axr,_e90);let _e93=b_afe(axr,_e65.dg);let axy=mix(_e91,_e93,_e65.di);let _e96=b_aez(axr);return vec3f(axv,mix(_e96,axy,_e41),axw);}
fn b_ayj(ayd:vec3f,aye:vec3f)->vec3f{let _e4=u.ba;let ayh=mix(ayd,_e4.xyz,aye.z);let _e11=u.az.w;let ayi=ayh*(1f+(_e11*aye.y));let _e19=u.ay;return mix(ayi,_e19.xyz,aye.x);}
fn b_azo(ayk:f32,ayl:f32,aym:vec3f,ayn:f32,ayo:f32,ayp:f32,ayq:f32,ayr:f32,ays:f32,ayt:f32,ayu:vec2f,ayv:f32,ayw:vec2f,ayx:f32)->Baf{var azn:Baf;let _e16=u.bh;let azm=dot(aym,_e16.xyz);let _e20=b_rf(ayk,ayl,aym.y,azm,ayn,ayo,ayp,ayq,ayr,ays,ayt,ayu,ayv,ayw);azn=_e20;let _e24=azn.ac;let _e25=b_rk(_e24,ayx);azn.ac=_e25;let _e26=azn;return _e26;}
fn b_bad(azp:Bcm,azq:f32,azr:f32,azs:f32,azt:f32,azu:f32,azv:f32)->f32{let _e12=b_tk(azp.cj,azp.cl.x,azp.cl.z,azq,azr,azs,azt,azu,azv);return _e12;}
fn b_bal(bae:Bcz,baf:Bcz,bag:f32)->Bcz{let bak=Bcm(normalize(mix(bae.cn.ci,baf.cn.ci,bag)),mix(bae.cn.cj,baf.cn.cj,bag),mix(bae.cn.ck,baf.cn.ck,bag),mix(bae.cn.cl,baf.cn.cl,bag));return Bcz(bak,mix(bae.co,baf.co,bag),mix(bae.cp,baf.cp,bag),mix(bae.cq,baf.cq,bag),mix(bae.cr,baf.cr,bag),mix(bae.cs,baf.cs,bag),mix(bae.ct,baf.ct,bag),mix(bae.cu,baf.cu,bag),mix(bae.cv,baf.cv,bag),mix(bae.cw,baf.cw,bag),mix(bae.cx,baf.cx,bag),mix(bae.cy,baf.cy,bag));}
fn b_bdx(bam:Bbw,ban:Bch,bao:vec2f,bap:f32)->Bcz{var bdf:f32=1f;var bdg:bool;var bdh:Bdd;var bdi:vec3f;var bdj:bool;var bdk:bool;var bdl:bool;var bdm:Bcm;var bdn:Bcz;var bdo:f32=0f;var bdp:vec2f=vec2(0f);var bdq:bool;var bdr:bool;var bds:vec3f;var bdt:f32;var bdu:f32;var bdv:f32;var bdw:f32;let bau=normalize(bam.br);let bav=bam.bu.x;let baw=normalize(bam.bt.yz);let bax=baw*bav;let bay=ban.bx;let baz=ban.by;let bba=ban.bz;let bbb=ban.ca;let _e19=u.ap.x;let bbc=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bdg=_e35>0f;}else{bdg=false;}
let _e39=bdg;if _e39{let _e51=b_ev(vec2f(dot(bax,vec2f(.8f,.6f)),bam.bt.x)/vec2(bbc),bao/vec2(bbc));let _e52=bdf;let _e56=u.ap.y;bdf=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_za(bav,max(bam.bu.y,0f));let _e68=b_ze(_e67);let _e71=u.am;let _e75=u.av;let bbg=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gp(bav,_e81);let _e85=u.au;let bbi=mix(bbg,_e85.xyz,_e82);let _e88=b_zh(bav);let _e92=u.an.x;let _e93=b_gy(_e92,_e68);let _e97=u.bf.w;let _e98=b_fk(bav,_e97);let _e102=u.an.x;let bbl=smoothstep(1f,2.5f,_e98/max(_e102,.0001f));let _e109=b_zm(bav,_e68);let _e110=b_zu(bav,_e68,_e109);let bbn=_e88*_e110;let bbo=max(bam.bs.y,0f);let bbp=bap*smoothstep(1.8f,3.5f,bbo/max(bav,.000001f));let _e126=u.az.z;let _e130=u.az.y;let _e138=u.az.x;let bbq=(_e126*smoothstep(0f,.001f,_e130))*smoothstep(0f,1f,_e138);let _e146=u.ba.w;let bbr=saturate(bbq+_e146);let _e149=b_zy(_e68);let _e152=b_yg();let _e159=u.an.x;let _e163=u.bi.x;let _e168=u.ao.y;let _e169=b_aeu(bam.bt,bav,bam.bs,bau,bao,bbn,_e68*_e152,bam.bv.z,_e159,i32(_e163),_e168,ban);bdh=_e169;let _e172=bdh.da;bdi=mix(_e172,bam.bt,bbr*.9f);let _e180=u.bg;let bbt=distance(_e180.xyz,bam.bs);if b_dv{bdj=_e88>0f;}else{bdj=false;}
let _e190=bdj;if _e190{bdk=bbq>0f;}else{bdk=false;}
let _e196=bdk;if _e196{let _e202=u.ao.z;bdl=_e202>0f;}else{bdl=false;}
let _e206=bdl;if _e206{let _e209=u.bg;let bbu=dot(bau,normalize(_e209.xyz-bam.bs));let bbv=max(bao.x,bao.y);let _e221=u.az.y;let _e228=u.ao.z;let bbw=((.03f*_e221)*bbq)*_e228;let _e238=b_ep(bbv/max(bbw,.00000001f));let bbx=(((1f-smoothstep(3f,8f,bbt))*_e238)*smoothstep(.24f,.65f,bbu))*bbl;if(bbx>0f){let _e247=bdi;let bby=normalize(_e247.yz);let _e251=bdi.x;let _e252=b_aip(bby,_e251,bav,bao);if(_e252>0f){let _e256=bdi.x;let _e258=b_ajn(bby,_e256,bav,_e68,bao,0f);let _e259=bdi;let _e264=b_alg(_e259,bba,bbb,bau,bay,baz,bam.bs,_e258-_e252,vec2f(_e258,0f),bav,_e68,bao);let _e265=bdi;bdi=mix(_e265,_e264,bbx);}
}
}
let _e268=bdh;let _e272=u.an.x;let _e279=u.bi.x;let _e283=u.be;let _e291=u.an.x;let _e295=u.bf.w;let _e296=b_arl(bam.bt,_e268,bav,ban,bau,_e88*_e272,mix(.32f,_e93,_e88),i32(_e279),_e283.xy,bam.bs,mix(1f,bbr,_e88),_e109,bbn,_e291,_e295);bdm=_e296;if(_e88<1f){let _e302=bdm;let _e303=bdf;let _e308=u.am.w;let _e311=u.az;let _e312=b_aso(bam.bt,bav,_e302,ban,bao,bbi*_e303,_e308,_e82,_e311,bap);bdn=_e312;if(_e88<=0f){let _e315=bdn;return _e315;}
}
let _e316=bdi;let bcc=normalize(_e316.yz);let _e322=u.az.y;let bcd=((.05f*_e322)*bbq)*smoothstep(.55f,1.2f,bbt);let bce=max(bao,vec2(bcd));let _e337=u.bc.x;let _e341=u.bc.y;let _e345=u.ba.w;let _e346=bdo;let _e347=b_asw(_e341,_e345,_e346);let _e350=u.bc;let bcf=vec4f(_e337,_e347,_e350.zw);let _e354=bdi.x;let _e358=u.an.x;let _e361=u.ao;let _e366=u.ba.w;let _e368=b_ayc(bcc,_e354,bav,_e358,bce,bcf,vec3f(_e361.xw,_e366));if b_dv{let _e378=u.az.z;bdq=_e378>0f;}else{bdq=false;}
let _e382=bdq;if _e382{let _e388=u.az.y;bdr=_e388>0f;}else{bdr=false;}
let _e392=bdr;if _e392{let _e396=u.az.z;let _e398=bdi.x;let _e401=u.az;let _e403=b_ahu(bcc,_e398,bav,bce,_e401,b_dx);bdp=_e396*_e403;}
let _e407=bdm.cl.y;let _e411=u.ay.w;let bch=_e407*_e411;let _e414=bdp.x;let _e417=b_ayj(bbi,vec3f(bch,_e414,_e368.y));bds=_e417;let _e420=bdm.cj;let bci=max(_e420,0f);let _e424=bdm.cj;let bcj=max(-(_e424),0f);let _e428=bds;let bck=dot(_e428,vec3f(.2126f,.7152f,.0722f));let _e435=bds;let _e439=u.as_;let bcl=(vec3(bck)-_e435)+_e439.xyz;let _e444=u.bh;let bcm=smoothstep(-.45f,.65f,-(dot(bau,_e444.xyz)));let _e453=u.bh;let bcn=saturate(.5f-(.5f*dot(bau,_e453.xyz)));let bco=bcn*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbo));let _e470=bds;let _e473=u.aq;let _e478=u.aq.w;let _e484=u.ar;let _e489=u.ar.w;let _e494=u.as_.w;let _e501=u.at;let _e506=u.at.w;let bcp=((_e470+((_e473.xyz*_e478)*bcj))+(((_e484.xyz*_e489)+(bcl*_e494))*bci))+((_e501.xyz*_e506)*bco);let _e513=u.ao.x;bdt=_e513*((2f*_e368.x)-1f);let _e522=bdm.cj;let bcq=smoothstep(-.18f,.14f,_e522);let bcr=smoothstep(.015f,.003f,max(bao.x,bao.y));bdu=_e368.z;let _e536=bdu;let _e541=bdt;let bcs=vec3(1f+((.1f*bbl)*_e536))+(((_e541*mix(.28f,.62f,bcq))*mix(1f,.45f,bcr))*vec3f(.32f,.27f,.19f));let bct=1f-smoothstep(0f,.22f+bav,bbo);let _e562=bdf;let _e564=bdm.ck;let _e568=u.am.w;let _e576=u.bf.x;let _e577=b_azo(bbo,bav,bau,_e562,bcj,_e564,bbp,_e568,bch,bam.bv.x,bax,bam.bt.x,bao,_e576);let bcv=_e577.ad;let _e581=bdm.cl.z;let _e587=u.ap.y;let _e593=u.ap.x;let _e600=bdm.cl.w;let bcw=(1f+_e581)+(((.6f*_e587)*smoothstep(0f,.02f,_e593))*_e600);let _e604=bdf;let bcx=saturate((((bcp*bcs)*_e604)*bcw)*_e577.aa)*(1f-(.28f*bcv));let bcy=mix(bcx,_e577.ab,_e577.ac);if(_e577.ac>.001f){let bcz=normalize(bau+vec3f(0f,.48f,0f));let _e629=bdm.ci;bdm.ci=normalize(mix(_e629,bcz,.52f*_e577.ac));}
let bda=max(bct,bbp);let _e637=bdm.ck;let _e641=u.ap.z;bdv=_e637*(1f-(_e641*bda));let _e650=u.bc.x;let _e656=u.ba.w;let _e658=bdu;let bdb=((.018f*_e650)*_e656)*_e658;let _e663=u.az.y;let _e667=bdp.y;let bdc=bbl*(((-.03f*_e663)*_e667)+bdb);let _e671=bdm;let _e675=u.am.w;let _e679=u.an.z;let _e680=b_bad(_e671,_e675,_e679,_e68,_e67,bch,bcv);bdw=_e680;let _e682=bdw;bdw=mix(_e682,.95f,.85f*_e577.ac);let _e691=u.bf.w;let _e692=b_fk(bav,_e691);let _e696=u.an.x;let _e697=b_ff(_e692,_e696);let _e701=u.an.x;let bdd=(_e697*smoothstep(.015f,.032f,_e701))*(1f-smoothstep(.08f,.35f,bbr));let _e712=bdm;let _e713=bdw;let _e714=bdv;let _e716=bdh.dc;let _e718=bdh.db;let _e719=b_ez(baw);let bde=Bcz(_e712,bcy,_e713,bch,_e714,bdc,_e716,bdd,_e718,_e719,abs(ban.ce)+abs(ban.cf),_e577.ac);if(_e88<1f){let _e729=bdn;let _e730=b_bal(_e729,bde,_e88);return _e730;}
return bde;}
fn b_bef(bdy:f32,bdz:vec3f,bea:vec3f)->vec2f{let bee=.22f*max(length(bdz),length(bea));let _e8=dpdx(bdy);let _e9=dpdy(bdy);return clamp(vec2f(_e8,_e9),vec2(-(bee)),vec2(bee));}
fn b_bey(beg:vec3f,beh:vec3f,bei:vec3f,bej:vec3f,bek:f32,bel:f32)->vec3f{let bes=cross(bej,beg);let bet=cross(beg,bei);let beu=dot(bei,bes);let _e11=u.bg;let bev=abs(dot(beg,normalize(_e11.xyz-beh)));let bew=(bek*bes)+(bel*bet);let bex=normalize(beg-((bew*sign(beu))/vec3(max(abs(beu),.0000000001f))));return normalize(mix(beg,bex,smoothstep(0f,.6f,bev)));}
fn b_bij(bez:vec3f,bfa:vec3f,bfb:vec3f,bfc:Bcm,bfd:f32,bfe:f32,bff:f32,bfg:f32,bfh:f32,bfi:vec4f,bfj:f32,bfk:vec4f,bfl:vec4f,bfm:f32,bfn:f32,bfo:vec2f,bfp:vec2f,bfq:f32)->Bdq{var bia:vec3f;var bib:vec3f;var bic:f32;var bid:f32=1f;var bie:f32;var bif:f32=0f;var big:f32;var bih:vec3f;var bii:bool;let _e20=u.bh;let bgj=_e20.xyz;let _e24=u.bg;let bgk=_e24.xyz-bfa;let bgl=length(bgk);let bgm=normalize(bgk);let bgn=1f-smoothstep(24f,36f,bgl);bia=bez;bib=bfb;bic=bfd;bie=bfe;big=bfg;if(bgn>0f){bif=saturate(-2.4f*bfc.cj)*bgn;let bgo=dot(bfb,vec3f(.3f,.6f,.1f));let _e55=bib;let _e60=bic;let _e61=b_sp(_e55,bfc.cj,bfc.ck,bfc.cl.w,bfh,bgn,_e60,bfl,bfm);bib=_e61.xyz;bic=_e61.w;let _e70=bia;let bgq=(((((bfh*(1f-smoothstep(5.5f,8.5f,bgl)))*smoothstep(.24f,.56f,abs(dot(_e70,bgm))))*smoothstep(.008f,.095f,bfc.cj))*smoothstep(.55f,.88f,bfc.ck))*(1f-(.85f*bfn)))*bgn;if(bgq>.005f){let _e97=b_pa(bfi,bfj,bfk,bfc.cl.w,bfo,bfp,bfq);let bgs=_e97.x*bgq;if(bgs>.001f){let bgt=vec3f(.26f,.29f,.23f)*clamp((bgo*2f)+.42f,.48f,1.25f);let _e114=bib;bib=mix(_e114,bgt,.6f*bgs);let _e118=big;big=max(_e118,bgs);let _e129=bia.y;let bgu=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bia;let bgv=normalize(cross(bgu,_e134));let _e137=bia;let bgw=cross(_e137,bgv);let bgx=(.22f*bgq)*(1f-smoothstep(2f,5f,bgl));let _e147=bia;bia=normalize(_e147-(bgx*((bgv*_e97.y)+(bgw*_e97.z))));}
}
let bgy=clamp(bfl.w*smoothstep(.01f,.25f,-(bfc.cj)),0f,1f);let _e166=bif;let bgz=(_e166*smoothstep(.58f,.84f,bfd))*(1f-(.75f*bgy));let _e176=bif;let bha=_e176*(1f-smoothstep(.58f,.8f,bfd));let _e183=bic;let _e184=big;bic=saturate(_e183+(bgn*(((.14f*_e184)-(.1f*bfc.cl.z))-(.08f*bfc.cl.w))));let _e200=bic;let _e201=big;bic=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bic;bic=mix(_e207,.95f,saturate(.85f*bfn));let _e213=bic;bic=mix(_e213,.94f,bgz);let _e216=bic;bic=mix(_e216,.55f,.65f*bha);let _e221=bie;bie=max(_e221,.03f*bha);let _e225=bie;let _e230=big;bie=_e225*(((1f-(.86f*bgz))*(1f-(.82f*_e230)))*(1f-(.88f*bfn)));let _e242=bia;let _e243=bic;let _e244=b_mv(_e242,bgm,bgj,_e243);bid=mix(1f,_e244,bgn);}
let _e247=bib;let _e248=bid;bih=_e247*_e248;let _e251=bia;let bhb=dot(_e251,bgj);let _e253=bia;let bhc=dot(_e253,bgm);let bhd=1f-saturate(bhc);let _e258=bic;let _e264=bif;let bhe=((smoothstep(.62f,.94f,_e258)*bfc.ck)*(1f-(.85f*_e264)))*bgn;let bhf=(bfn*.92f)*bgn;let bhg=max(bhe,bhf);let _e275=bib;let bhh=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bhi=vec3f(.18f,.24f,.06f);let bhj=mix(bhh,bhi,saturate(bfn*1.15f));let bhk=mix(.11f,.24f,bfn);let bhl=bhj*((pow(bhd,mix(4.2f,3f,bfn))*bhg)*bhk);if(min(bhb,bhc)>0f){bii=bff>0f;}else{bii=false;}
let _e313=bii;if _e313{let bhm=normalize(bgj+bgm);let _e316=bia;let bhn=saturate(dot(_e316,bhm));let _e319=bie;if(_e319>0f){let bho=1f-saturate(dot(bhm,bgm));let bhp=((((bho*bho)*bho)*bho)*bho)*smoothstep(0f,.02f,bfe);let _e334=bie;let bhq=mix(_e334,1f,bhp)*(1f-((bgn*saturate(-3f*bfc.cj))*.7f));let _e347=bic;let _e348=bic;let bhr=max(.08f,_e347*_e348);let bhs=1f-((bhn*bhn)*(1f-(bhr*bhr)));let bht=bhr*bhr;let bhu=vec2f(bhb,bhc)*sqrt(vec2(bht)+((1f-bht)*vec2f(bhc*bhc,bhb*bhb)));let bhv=.5f/max(bhu.x+bhu.y,.000001f);let bhw=((bhr*bhr)*bhv)/(bhs*bhs);let _e382=bih;bih=mix(_e382,vec3(bhw),bhq);}
if(bhg>.001f){let _e390=b_nc(mix(.55f,.72f,bfn),bhn);let bhy=.25f/max((bhb+bhc)-(bhb*bhc),.12f);let bhz=(((pow(bhd,mix(3f,2.4f,bfn))*_e390)*bhy)*bhg)*mix(.14f,.26f,bfn);let _e409=bih;bih=_e409+(bhj*bhz);}
}
let _e412=bib;let _e413=bih;let _e414=bic;let _e415=bie;let _e416=bia;return Bdq(_e412,_e413,_e414,_e415,bhl,_e416);}
fn b_bio(bik:f32,bil:f32)->f32{return min(1f,bik*(2.1f-(1.45f*bil)));}
fn tree_bark(bip:vec3f,biq:vec4f,bir:vec3f,bis:vec3f,bit:vec3f,biu:mat4x4f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f)->mat4x4f{var bjx:vec3f;var bjy:bool;var bjz:bool;let bjj=vec4(0f);u=Bbq(biu[0],biu[1],biu[2],biu[3],biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],vec4f(bis,1f),vec4f(bit,0f),vec4(0u),bjj,bjj,bjj,bjj,bjj,bjj,bjj);let _e43=u.bf.w;let _e47=u.ba.w;let _e51=u.an.x;let _e60=u.az.z;let _e64=u.az.x;let _e68=u.az.y;let _e73=b_xz(_e47*min(_e51/.002f,1f),_e60*min(_e64*_e68,1f));u.bf.w=_e43*(1f-_e73);let bjk=biq.w;let bjl=normalize(biq.yz);let bjm=bjl*bjk;let bjn=Bbw(bir,bip,vec3f(biq.x,bjl),vec4f(bjk,bip.y,1f,0f),vec3f(0f,0f,1f));let _e92=dpdx(bjm);let _e94=dpdy(bjm);let _e98=fwidth(biq.x);let bjo=vec2f(length(_e92)+length(_e94),_e98);let _e103=u.an.x;let _e107=u.bf.w;let _e108=b_ye(_e103,_e107);let _e109=b_yg();let bjp=_e108*_e109;let _e115=u.an.x;let _e119=u.bc.y;let _e123=u.an.x;let _e124=b_ff(bjk,_e123);let _e126=b_yv(bip,bjn.bt,bjk,_e115,_e119,_e124*bjp);let _e128=b_bdx(bjn,_e126,bjo,0f);let _e130=dpdx(bip);let _e131=dpdy(bip);let _e132=b_bef(_e128.cs,_e130,_e131);bjx=_e128.cn.ci;if b_dv{let _e142=u.az.z;if!(_e142>0f){let _e151=u.ba.w;bjz=_e151>0f;}else{bjz=true;}
let _e155=bjz;bjy=_e155;}else{bjy=false;}
let _e157=bjy;if _e157{let _e158=bjx;let _e159=dpdx(bip);let _e160=dpdy(bip);let _e163=b_bey(_e158,bip,_e159,_e160,_e132.x,_e132.y);bjx=_e163;}
let _e164=bjx;let _e171=u.bb.x;let _e180=u.ax;let _e184=u.as_.w;let _e189=u.an.x;let _e193=u.bc.y;let _e194=b_he(_e189,_e193);let _e196=b_bij(_e164,bip,_e128.co,_e128.cn,_e128.cp,_e171,0f,_e128.cq,_e128.cu,_e128.cv,_e128.cw,_e128.cx,_e180,_e184,_e128.cy,_e194,bjm,biq.x);let bju=max(-(_e128.cn.cj),0f);let bjv=max(dot(_e196.dp,bit),0f);let _e209=u.ao.y;let _e210=b_bio(bju,bjv);let bjw=1f-(_e209*_e210);return mat4x4f(vec4f(_e196.dk,_e196.dm),vec4f(_e196.dp,_e128.cr),vec4f(_e128.ct*bjw,_e196.dn,0f,0f),bjj);}`;
