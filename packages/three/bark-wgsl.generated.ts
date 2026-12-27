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
fn b_ey(ew:vec2f)->f32{return smoothstep(.36f,.64f,ew.x*ew.x);}
fn b_fe(ez:f32,fa:f32)->f32{let fd=ez/max(fa,.0001f);return(smoothstep(0f,.0001f,fa)*smoothstep(1f,2.5f,fd))*(.67f+(.33f*smoothstep(2.5f,20f,fd)));}
fn b_fn(ff:f32,fg:f32,fh:f32)->f32{let fl=smoothstep(.032f,.085f,fg)*smoothstep(.08f,.28f,ff);let fm=min(.003f+((.031f+(.021f*fl))*fh),.055f);let _e19=b_fe(ff,fg);return(_e19*smoothstep(0f,.02f,fg))*fm;}
fn b_ge(fo:f32,fp:f32,fq:f32,fr:f32,fs:f32,ft:f32)->f32{let ga=clamp((fo-fq)/max(fr,.000001f),0f,1f);let gb=(ga*ga)*(3f-(2f*ga));if(fs>0f){let gc=clamp((max(fp,0f)-fs)/max(ft,.000001f),0f,1f);let gd=1f-((gc*gc)*(3f-(2f*gc)));return select(gd,gb*gd,fq>0f);}
return select(0f,gb,fq>0f);}
fn b_gj(gf:f32,gg:f32)->f32{return select(0f,1f-smoothstep(gg,max(2f*gg,.000001f),gf),gg>0f);}
fn b_gs(gk:f32,gl:f32)->f32{let go=clamp(gl,0f,1f);let gp=max(gk,0f);let gq=max(.0066f,.45f*gp);let gr=max(.0066f*(.32f+(.75f*go)),(.45f*gp)*(.04f+(1.03f*go)));return gr/gq;}
fn b_gy(gt:f32,gu:f32)->vec2f{let gx=clamp(gt*12f,.36f,1.44f);return vec2f(gx,(gx*1.3333334f)*((1f+gu)/4.44f));}
fn b_hh(gz:vec4f)->vec4f{let hc=gz.xz;let hd=gz.yw;let he=vec2f(.3f,2.1f);let hf=.02f*sin((8.377581f*(hd+(.31f*hc)))+he);let hg=-.015f*sin((8.377581f*(hc-(.41f*hd)))+he);return gz+vec4f(hf.x,hg.x,hf.y,hg.y);}
fn b_hz(hi:vec2f,hj:f32,hk:f32,hl:vec2f)->vec4f{let hq=hi*hk;let hr=smoothstep(.08f,.28f,hk);let _e17=b_em(vec2f(dot(hq,vec2f(.62f,-.48f)),(hj*.58f)+11.3f));let hs=_e17-.5f;let _e29=b_em(vec2f(dot(hq,vec2f(-.44f,.66f))+7.1f,hj*.52f));let ht=_e29-.5f;let hu=vec2f(.24f*hs,.22f*ht)*hr;let _e45=b_em(vec2f(dot(hq,vec2f(5.1f,3.7f)),hj*2.3f));let hv=_e45-.5f;let hw=((hq/vec2(hl.x))+vec2(.114f*hv))+vec2(hu.x);let hx=((hj/hl.y)+(.19f*hv))+hu.y;let hy=.32f*(.36f/hl.x);let _e83=b_hh(vec4f(hw.x,hx+(hy*hq.y),hw.y+.37f,(hx-(hy*hq.x))+.57f));return _e83;}
fn b_iv(ia:vec2f,ib:f32,ic:f32,id:vec2f,ie:f32)->vec4f{var iu:vec4f;let _e5=b_hz(ia,ib,ic,id);iu=_e5;let ik=clamp(ie,0f,1f)*smoothstep(.035f,.12f,ic);if(ik>.001f){let il=ia*ic;let im=dot(il,vec2f(3.4f,-2.6f))+(ib*1.9f);let in=dot(il,vec2f(2.1f,3.1f))-(ib*1.35f);let io=smoothstep(.28f,.92f,sin(in)*sin((im*.65f)+1.1f));let ip=((.105f*ik)*io)*cos(im);let iq=((-.072f*ik)*io)*sin(in);let ir=dot(il,vec2f(-2.8f,3.6f))+(ib*1.15f);let is=smoothstep(.42f,.96f,cos(ir)*sin((ib*2.4f)-(im*.4f)));let it=((.068f*ik)*is)*sin(ir);let _e74=iu;iu=_e74+vec4f(ip+it,iq,-(ip+it),iq);}
let _e80=iu;return _e80;}
fn b_jo(iw:vec2f,ix:vec2f)->vec3f{let ja=floor(iw);let jb=fract(iw);let _e7=b_eg(ja,vec2<i32>(0i,0i));let _e8=b_eb(_e7);let _e12=b_eg(ja,vec2<i32>(1i,0i));let _e13=b_eb(_e12);let _e17=b_eg(ja,vec2<i32>(0i,1i));let _e18=b_eb(_e17);let _e22=b_eg(ja,vec2<i32>(1i,1i));let _e23=b_eb(_e22);let jg=(jb*jb)*(vec2(3f)-(2f*jb));let jh=(6f*jb)*(vec2(1f)-jb);let ji=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),jg.x);let jj=mix(ji.x,ji.y,jg.y);let jk=jh*vec2f(mix(_e13-_e8,_e23-_e18,jg.y),ji.y-ji.x);let jl=ix*ix;let jm=vec2(1f)/(vec2(1f)+(.13461539f*jl));let jn=vec2(1f)/(vec2(1f)+(.41666666f*jl));return vec3f(.5f+(((jj-.5f)*jm.x)*jm.y),(jk*jn)*jm.yx);}
fn b_kl(jp:vec2f,jq:f32,jr:vec2f,js:vec2f)->vec3f{var kk:vec3f;let jx=js/vec2(jq);let jy=jx*vec2f(1.65f,.23f);let jz=jr*jy;let _e16=b_ep(.5f*max(jz.x,jz.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_jo(jp*jy,jz);kk=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let kc=jr*(2.7f*jx);let _e41=b_ep(.5f*max(kc.x,kc.y));if(_e41>0f){let _e47=b_jo(jp*(2.7f*jx),kc);let _e48=kk;kk=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let kf=jx*vec2f(13f,4f);let kg=jr*kf;let _e69=b_ep(max(kg.x,kg.y));if(_e69>0f){let ki=(jp*kf)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_jo(ki,kg);let _e80=kk;kk=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=kk;return _e93;}
fn b_lr(km:vec2f,kn:vec2f,ko:f32,kp:f32,kq:f32,kr:vec2f)->vec3f{var lq:vec3f=vec3(0f);let ky=kp*(1f-(.92f*kq));let kz=kr/vec2f(.36f,.48f);let la=mix(vec2f(42f,290f),vec2f(225f,38f),ky)*kz;let lb=kn*la;let _e29=b_ep(.85f*max(lb.x,lb.y));if(_e29>0f){let _e36=b_jo(km*la,lb);let _e42=b_ep(1.6f*max(lb.x,lb.y));let lf=_e36.x-.5f;let lg=mix(lf,(.19f-abs(lf))*1.4f,.55f*_e42);let lh=mix(1f,1.35f*clamp(-(lf)*6f,-1f,1f),.45f*_e42);let _e66=lq;lq=_e66+(_e29*vec3f(lg,(_e36.y*lh)*mix(.3f,.82f,ky),(_e36.z*lh)*mix(.72f,.26f,ky)));}
let li=mix(vec2f(175f,620f),vec2f(620f,230f),ky)*kz;let lj=kn*li;let _e96=b_ep(.95f*max(lj.x,lj.y));let lk=_e96*(1f-smoothstep(.00035f,.0014f,ko));if(lk>0f){let _e110=b_jo((km*li)+vec2f(7.3f,13.1f),lj);let _e111=lq;lq=_e111+(lk*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let lm=mix(vec2f(460f,1420f),vec2f(1480f,520f),ky)*kz;let ln=kn*lm;let _e140=b_ep(.95f*max(ln.x,ln.y));let lo=_e140*(1f-smoothstep(.00018f,.00072f,ko));if(lo>0f){let _e154=b_jo((km*lm)+vec2f(-19.4f,27.8f),ln);let _e155=lq;lq=_e155+(lo*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,ky),_e154.z*mix(1.2f,.48f,ky)));}
let _e174=lq;return _e174;}
fn b_mg(ls:vec3f,lt:vec3f,lu:vec3f,lv:f32)->f32{let ma=saturate(dot(ls,lu));let mb=saturate(dot(ls,lt));let mc=max(0f,dot(lt,lu)-(ma*mb));let md=(.36f*lv)*lv;let me=1f-((.5f*md)/(md+.33f));let mf=(.45f*md)/(md+.09f);return me+((mf*mc)/max(.22f,max(ma,mb)));}
fn b_mn(mh:f32,mi:f32)->f32{let ml=1f/max(mh,.18f);let mm=max(1f-(mi*mi),.0001f);return((2f+ml)*pow(mm,.5f*ml))/6.2831855f;}
fn b_ns(mo:vec2f,mp:vec2f,mq:f32,mr:vec2f)->vec3f{let mw=vec2f(11f,14f)*(mr/vec2f(.36f,.48f));let mx=max(mp.x*mw.x,mp.y*mw.y);let _e21=b_ep(mx*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let na=mo*mw;let nb=floor(na);let _e34=b_eb(nb+vec2f(89.2f,23.4f));let nc=smoothstep(.68f,.82f,_e34);if(nc<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_eb(nb+vec2f(17.3f,41.9f));let _e54=b_eb(nb+vec2f(53.1f,11.7f));let nf=((na-nb)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let ng=dot(nf,nf);if(ng>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let nh=sqrt(ng);let ni=atan2(nf.y,nf.x);let nj=_e49*6.2831855f;let nk=((1f+(.18f*cos((5f*ni)+nj)))+(.12f*sin((9f*ni)-nj)))+(.1f*clamp(mq,-.5f,.5f));let nl=(.16f+(.13f*_e54))*nk;let nm=max(mx*.95f,nl*.22f);let nn=1f-smoothstep(nl-nm,nl+(.4f*nm),nh);let no=smoothstep(nl*.55f,nl*.88f,nh)*nn;let np=nn*((.72f+(.35f*no))+(.22f*clamp(mq,-.4f,.4f)));let nq=nf/vec2(max(nh,.02f));let nr=((no*(1f-smoothstep(nl*.84f,nl+(.35f*nm),nh)))*nc)*_e21;return vec3f(mix(.038f,saturate(np)*nc,_e21),nq.x*nr,nq.y*nr);}
fn b_ol(nt:vec4f,nu:f32,nv:vec4f,nw:f32,nx:vec2f,ny:vec2f,nz:f32)->vec3f{var ok:vec3f=vec3(0f);let _e16=b_em(vec2f(dot(ny,vec2f(.72f,-.54f)),(nz*.65f)+4.3f));let _e26=b_em(vec2f(dot(ny,vec2f(-.48f,.86f))+13.7f,nz*1.35f));let oj=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(oj<=.005f){return vec3(0f);}
if(nu<1f){let _e46=b_ns(nt.xy,nv.xy,nw,nx);ok=_e46;}
if(nu>0f){let _e49=ok;let _e52=b_ns(nt.zw,nv.zw,nw,nx);ok=mix(_e49,_e52,nu);}
let _e54=ok;return _e54*oj;}
fn b_qq(om:f32,on:f32,oo:f32,op:f32,oq:f32,or:f32,os:f32,ot:f32,ou:f32,ov:f32,ow:f32,ox:vec2f,oy:f32,oz:vec2f)->Baf{var qn:bool;var qo:bool;var qp:bool;let po=clamp(ow,0f,1f);let pp=smoothstep(-.42f,.65f,-(op));let pq=(smoothstep(.1f,.82f,op)*smoothstep(.45f,2.8f,om))*ou;let pr=smoothstep(.12f,.7f,oo);let ps=smoothstep(.018f,.095f,on);let pt=ps*(1f-smoothstep(.2f,(2.6f+on)+(1.5f*po),om));if(pt<=0f){qn=ot<=.001f;}else{qn=false;}
let _e52=qn;if _e52{qo=om>.36f;}else{qo=false;}
let _e58=qo;if _e58{qp=pq<=.01f;}else{qp=false;}
let _e64=qp;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let pu=vec2f(dot(ox,vec2f(.76f,-.65f)),oy)*4.4f;let _e84=b_ev(pu,oz*4.4f);let pw=vec2f(dot(ox,vec2f(-.55f,.83f))+3.7f,oy)*14f;let _e96=b_ev(pw,oz*14f);let _e113=b_ev(vec2f(dot(ox,vec2f(.82f,.57f))*12f,oy*1.15f),vec2f(oz.x*12f,oz.y*1.15f));let pz=clamp(((.46f*pp)+(.86f*pr))+(.8f*po),0f,1f);let qa=((((_e84+(.24f*(_e96-.5f)))+(.34f*or))+(.32f*(1f-os)))+(.2f*ov))+(.42f*po);let qb=smoothstep(.32f,.78f,qa);let qc=clamp((((pt*pz)*ou)*qb)*(((.44f+(.38f*(1f-oq)))+(.36f*pr))+(.48f*po)),0f,.84f);let qd=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pr),0f,1f));let qe=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,on);let qf=clamp((((.62f*ot)*(.5f+(.5f*_e113)))+((((pt*(1f-os))*.28f)*qe)*(.55f+(.45f*pp))))+((((ps*pp)*.14f)*qe)*(1f-smoothstep(1.2f,6f,om))),0f,.56f);let qg=(.23f+(.12f*_e84))+(.16f*po);let qh=smoothstep(.015f,.085f,on)*(1f-smoothstep(.01f,qg,om));let qi=(smoothstep(.01f,.1f,on)*(1f-smoothstep(.12f,(.85f+on)+(.5f*po),om)))*saturate(((.65f+or)+(1f-oq))+(.45f*po));let qj=clamp(max(qi,max(.76f*qh,.52f*qf)),0f,1f);let qk=vec3(1f)+((pq*((.09f*smoothstep(.35f,.85f,_e84))*(1f-or)))*vec3f(1.05f,1f,.92f));let ql=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qh);let qm=vec3(1f-(.4f*qf));return Baf((qk*ql)*qm,qd,qc,qj,qf);}
fn b_qv(qr:f32,qs:f32)->f32{return 1f-pow(1f-qr,(4f*qs)*qs);}
fn b_sa(qw:vec3f,qx:f32,qy:f32,qz:f32,ra:f32,rb:f32,rc:f32,rd:vec4f,re:f32)->vec4f{var ry:vec3f;var rz:f32;ry=qw;rz=rc;if(rb>0f){let ro=saturate(-2.4f*qx)*rb;let rp=saturate(2.8f*qx)*rb;let rq=dot(qw,vec3f(.3f,.6f,.1f));let rr=(ro*smoothstep(.94f,.3f,qy))*ra;let rs=vec3f(.3f,.135f,.055f)*clamp((rq*3.4f)+.26f,.3f,1.45f);let _e43=ry;ry=mix(_e43,rs,.54f*rr);let rt=clamp(rd.w,0f,1f);let ru=1f-(.55f*clamp(re,0f,1f));let rv=clamp(((rt*rr)*ru)*1.15f,0f,.92f);let _e65=ry;ry=mix(_e65,rd.xyz,rv);let _e68=rz;let _e69=rz;rz=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*rv);let _e78=ry;ry=_e78*(vec3(1f)-(ro*vec3f(.11f,.2f,.28f)));let rw=1f+(.45f*clamp(re,0f,1f));let rx=(vec3(rq*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=ry;ry=mix(_e108,rx,clamp((.28f*rw)*rp,0f,.52f));let _e116=rz;rz=mix(_e116,clamp(.9f+(.06f*clamp(re,0f,1f)),.9f,.97f),rp);let _e128=ry;ry=_e128*(1f+((rb*ra)*clamp(.2f*qz,-.18f,.22f)));}
let _e139=ry;let _e140=rz;return vec4f(_e139,_e140);}
fn b_sv(sb:f32,sc:f32,sd:f32,se:f32,sf:f32,sg:f32,sh:f32,si:f32,sj:f32)->f32{let st=saturate(-1.85f*sb);let su=se+(sf*(((st*(.5f+(.5f*sg)))-(1.4f*sb))+(.36f*sd)));return saturate((mix(su,sc,sh)+((.55f*sf)*si))-(.28f*sj));}
fn b_te(sw:f32,sx:f32,sy:f32,sz:f32)->f32{let _e6=b_fn(sw,sx,sy);return(1.8f*sz)*_e6;}
fn b_th(tf:f32)->f32{return smoothstep(.14f,.24f,tf);}
fn b_to(ti:f32,tj:f32,tk:f32)->f32{let _e3=b_th(tk);return(_e3*smoothstep(.025f,.065f,ti))*smoothstep(.005f,.01f,tj);}
fn b_tr(tp:f32)->f32{return max(4f*tp,.005f);}
fn b_ty(ts:f32,tt:vec2f,tu:f32)->f32{return log2(max(((.75f*ts)*tu)/min(tt.x,tt.y),1f));}
fn b_ud(tz:f32,ua:f32)->f32{return tz/max(.0066f,.45f*ua);}
fn b_uv(ue:f32,uf:f32,ug:f32,uh:f32,ui:f32,uj:f32,uk:f32)->f32{let us=min(ui,.085f)*smoothstep(.015f,.11f,uh);let ut=smoothstep(.6f,2f,uf/max(ug,.000001f));let uu=mix(1f-smoothstep(3.5f,8f,ue),ut,uk);let _e30=b_ep(ug/max(.0001f,.84f*us));return(uu*_e30)*smoothstep(.32f,.88f,uj);}
fn b_ve(uw:f32,ux:f32,uy:f32,uz:f32)->f32{return mix(uy,uz,uw/max(uw-ux,.000001f));}
fn b_vo(vf:f32,vg:f32,vh:f32,vi:f32)->f32{let vn=(vf-vg)-(vh*vi);return smoothstep(.025f,.12f+(vh*.13f),vn);}
fn b_vy(vp:f32,vq:f32,vr:f32,vs:f32)->f32{let vx=((vp*vq)*smoothstep(0f,.22f,vr))*vs;return 1f-(.72f*vx);}
fn b_wd(vz:vec3f)->vec2f{var wc:u32;let wb=bitcast<vec3<u32>>(vec3<i32>(vz));wc=(((wb.x*2654435769u)+(wb.y*2246822507u))+(wb.z*3266489909u))+1757159915u;let _e17=wc;let _e18=wc;wc=(_e17^(_e18>>16u))*2146121005u;let _e24=wc;let _e25=wc;wc=(_e24^(_e25>>15u))*2221713035u;let _e31=wc;let _e32=wc;wc=_e31^(_e32>>16u);let _e36=wc;let _e40=wc;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_wg(we:vec2f)->f32{return fract((we.x*91.6875f)+(we.y*13.875f));}
fn b_xf(wh:vec3f,wi:vec3f,wj:bool)->Bal{var wu:f32=4096f;var wv:f32=4096f;var ww:vec3f=vec3(0f);var wx:vec3f=vec3(0f);var wy:f32=0f;var wz:i32=-1i;var xa:i32;var xb:i32;var xc:vec3f;var xd:f32;var xe:f32;let wn=vec3<i32>(floor(wh));loop{let _e19=wz;if(_e19<=1i){}else{break;}
{xa=-1i;loop{let _e24=xa;if(_e24<=1i){}else{break;}
{xb=-1i;loop{let _e29=xb;if(_e29<=1i){}else{break;}
{let _e32=xb;let _e33=xa;let _e34=wz;let wo=vec3f(wn+vec3<i32>(_e32,_e33,_e34));xc=vec3f();xd=f32();xe=f32();if wj{let _e44=b_wd(wo);xc=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xd=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_wg(_e44);xe=_e65;}else{let _e73=b_eb(wo.xy+(vec2f(37f,17f)*wo.z));let _e85=b_eb((wo.xy+(vec2f(11f,29f)*wo.z))+vec2f(53.1f,91.7f));xc=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xd=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xe=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xc;let ws=(((wo+vec3(.15f))+(.7f*_e111))-wh)*wi;let _e118=xd;let _e119=xd;let wt=dot(ws,ws)/(_e118*_e119);let _e122=wu;if(wt<_e122){let _e124=wu;wv=_e124;let _e125=ww;wx=_e125;wu=wt;ww=ws;let _e126=xe;wy=_e126;}else{let _e127=wv;if(wt<_e127){wv=wt;wx=ws;}
}
}
continuing{let _e130=xb;xb=_e130+1i;}
}
}
continuing{let _e133=xa;xa=_e133+1i;}
}
}
continuing{let _e136=wz;wz=_e136+1i;}
}
let _e138=wv;let _e140=wu;let _e145=wx;let _e146=ww;let _e152=wy;let _e154=ww.z;let _e159=wx;let _e160=ww;let _e161=wx;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(wi.z,.001f),_e159,_e160-_e161);}
fn b_xi(xg:f32)->f32{return smoothstep(.012f,.032f,xg);}
fn b_xk()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let xj=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(xj+_e23));}
fn b_xz(xl:vec3f,xm:vec3f,xn:f32,xo:f32,xp:f32,xq:f32)->Bch{let xx=normalize(xm.yz);let _e9=b_gy(xo,xp);let _e10=b_iv(xx,xm.x,xn,_e9,xq);let _e11=dpdx(xl);let _e12=dpdy(xl);let _e13=dpdx(xm);let _e14=dpdy(xm);let _e15=dpdx(xx);let _e16=dpdy(xx);let _e17=dpdx(_e10);let _e18=dpdy(_e10);return Bch(_e11,_e12,_e13,_e14,_e15,_e16,_e10,_e17,_e18,xp);}
fn b_ye(ya:f32,yb:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_ge(ya,yb,_e5,_e9,_e13,_e17);return _e18;}
fn b_yi(yf:f32)->f32{var yh:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;yh=_e26>0f;}else{yh=true;}
let _e30=yh;return select(_e4,mix(_e8,_e12,yf),_e30);}
fn b_yl(yj:f32)->f32{return smoothstep(.004f,.015f,yj);}
fn b_yq(ym:f32,yn:f32)->f32{let _e5=u.an.x;let _e6=b_xk();let _e8=b_to(ym,_e5,yn*_e6);return _e8;}
fn b_yr()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_yy(ys:f32,yt:f32,yu:f32)->f32{let _e6=u.an.x;let _e10=u.ao.z;let _e11=b_yr();let _e18=b_te(ys,_e6,yt,_e10*(1f+(_e11*(1f-yu))));return _e18;}
fn b_zi(yz:vec4f,za:f32,zb:i32,zc:f32)->f32{var zh:f32=0f;if(za<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,yz.xy,zc);zh=_e11.z;}
if(za>0f){let _e15=zh;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,yz.zw,zc);zh=mix(_e15,_e19.z,za);}
let _e22=zh;return _e22-.5019608f;}
fn b_aab(zj:vec4f,zk:vec4f,zl:f32,zm:i32,zn:f32,zo:f32)->f32{var zy:f32;var zz:f32=0f;var aaa:i32=1i;let _e7=b_zi(zj,zl,zm,zn);zy=.49803922f-_e7;loop{let _e14=zz;if(_e14<1f){}else{break;}
{let _e17=aaa;let zw=min(1f,f32(_e17)*zo);let _e25=b_zi(zj-(zw*zk),zl,zm,zn);let zx=(.49803922f-zw)-_e25;if(zx<=0f){let _e29=zy;let _e30=zz;let _e31=b_ve(_e29,zx,_e30,zw);zz=_e31;break;}
zy=zx;zz=zw;}
continuing{let _e33=aaa;aaa=_e33+1i;}
}
let _e35=zz;return _e35;}
fn b_aav(aac:vec4f,aad:vec4f,aae:f32,aaf:i32,aag:f32,aah:f32,aai:f32)->f32{var aat:f32=0f;var aau:i32=1i;let aaq=.49803922f-aah;loop{let _e13=aau;if(_e13<=3i){}else{break;}
{let _e16=aau;let _e17=aau;let aar=.075f*f32(_e16*_e17);let _e24=b_zi(aac+(aar*aad),aae,aaf,aag);let _e25=aat;let _e26=b_vo(_e24,aaq,aar,aai);aat=max(_e25,_e26);}
continuing{let _e29=aau;aau=_e29+1i;}
}
let _e31=aat;return _e31;}
fn b_adj(aaw:vec3f,aax:f32,aay:vec3f,aaz:vec3f,aba:vec2f,abb:f32,abc:f32,abd:f32,abe:f32,abf:i32,abg:f32,abh:Bch)->Bdd{var adg:f32=0f;var adh:f32=0f;var adi:bool;let abu=abh.bx;let abv=abh.by;let abw=normalize(aaw.yz);let abx=abh.cd;let aby=abh.ce;let abz=abh.cf;let _e21=u.bg;let aca=_e21.xyz-aay;let acb=normalize(aca);let acc=dot(acb,aaz);let acd=max(aba.x,aba.y);let ace=length(aca);let _e30=b_to(aax,abe,abc);let _e36=b_th(abc);let _e37=b_uv(ace,abb,acd,aax,abe,acc,_e36);let acg=(1f-(_e30*(1f-abd)))*_e37;let _e44=b_ep(acd/max(.84f*abe,.0001f));let ach=mix(acg,_e44,_e30);if((abb*max(acg,ach))<=0f){return Bdd(aaw,abx,1f);}
let aci=cross(abv,aaz);let acj=cross(aaz,abu);let ack=dot(abu,aci);let acl=sign(ack)/max(abs(ack),.0000000001f);let acm=vec2f(dot(acb,aci),dot(acb,acj))*((acl*abb)/max(acc,.38f));let acn=((aby*acm.x)+(abz*acm.y))*acg;let _e74=b_ey(abw);let acp=1f-smoothstep(2.8f,4.5f,ace);let _e81=b_gy(abe,abh.cg);let _e91=textureDimensions(bark_atlas_a,0i);let acr=max(aba.x/_e81.x,aba.y/_e81.y)*f32(_e91.x);let acs=log2(max(max(1f,abb/.006f),4f*ace));let act=log2(max(1f,2f*ace));let acu=max(mix(acs,act,acp),log2(max(1f,acr)));let acv=mix(8f,12f,smoothstep(.012f,.042f,abb));let acw=mix(4f,acv,acp);let acx=1f/acw;if(acg>0f){let _e130=b_aab(abx+(.49803922f*acn),acn,_e74,abf,acu,acx);adg=_e130;}else{let _e131=b_zi(abx,_e74,abf,acu);adg=.49803922f-_e131;}
let _e133=adg;let acz=select(0f,_e133-.49803922f,acg>0f);let ada=abx-(acz*acn);let _e143=u.bh;let adb=_e143.xyz;let adc=dot(aaz,adb);if(adc>0f){adi=abg>0f;}else{adi=false;}
let _e155=adi;if _e155{let add=vec2f(dot(adb,aci),dot(adb,acj))*(acl*abb);let ade=(aby*add.x)+(abz*add.y);let _e166=adg;let _e167=b_aav(ada,ade,_e74,abf,acu,_e166,adc);adh=_e167;}
let adf=aaw-(((abh.bz*acm.x)+(abh.ca*acm.y))*(acz*acg));let _e178=adh;let _e179=b_vy(abg,ach,adc,_e178);return Bdd(adf,ada,_e179);}
fn b_ado(adk:f32)->f32{let adm=1.1f*adk;if(adm<.1f){return(5f*adm)*adm;}
let adn=max(adm-1f,0f);return(adm-.05f)-((5f*adn)*adn);}
fn b_adt(adp:f32,adq:f32)->f32{return clamp(((1.1f*adp)-adq)/.1f,0f,1f);}
fn b_adx(adu:f32)->f32{let adw=clamp(adu,0f,1f);return(((adw*adw)*adw)*(1f-(.5f*adw)))+max(adu-1f,0f);}
fn b_aej(ady:f32,adz:f32,aea:f32)->f32{let aee=max(aea,.001f);if(adz<.001f){return smoothstep(-1f-aee,-1f+aee,ady)*(1f-smoothstep(1f-aee,1f+aee,ady));}
let aef=ady+(.5f*adz);let aeg=ady-(.5f*adz);let _e32=b_adx(((aef+1f)+aee)/(2f*aee));let _e39=b_adx(((aeg+1f)+aee)/(2f*aee));let aeh=_e32-_e39;let _e47=b_adx(((aef-1f)+aee)/(2f*aee));let _e54=b_adx(((aeg-1f)+aee)/(2f*aee));let aei=_e47-_e54;return((2f*aee)*(aeh-aei))/adz;}
fn b_agj(aek:vec2f,ael:f32,aem:f32,aen:vec2f,aeo:vec4f,aep:vec2<i32>)->vec2f{var agf:vec2f=vec2(1f);var agg:i32;var agh:i32;var agi:i32;let aew=.5f*aeo.y;let aex=.06f*aeo.y;let aey=aew/.8f;let aez=max(1f/max(aeo.x,.001f),aex/.3f);let _e24=b_ado(.8f);let afb=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aex/aez);let afc=vec2(1f-exp(-(afb)));let _e48=b_ep(max(aen.x/min(.5f*aem,aeo.y),aen.y/aez));if(_e48<=0f){return afc;}
let afe=vec3f((aek*aem)/vec2(aey),ael/aez);let aff=vec3<i32>(floor(afe));let afg=vec2f(-(aek.y),aek.x);let afh=min(i32(ceil(((.5f*aen.x)/aey)+.8f)),aep.x);let afi=fract(afe.z);let afj=(((.5f*aen.y)/aez)+.15f)+((1.15f*aex)/aez);let afk=vec2<i32>(max(i32(ceil((afi-afj)-.5f)),-(aep.y)),min(i32(floor((afi+afj)-.5f)),aep.y));if(afk.x>afk.y){return afc*(1f-_e48);}
let afl=aem/aey;agg=-(afh);loop{let _e112=agg;if(_e112<=afh){}else{break;}
{agh=-(afh);loop{let _e116=agh;if(_e116<=afh){}else{break;}
{let _e119=agh;let _e120=agg;let afm=vec2f(aff.xy+vec2<i32>(_e119,_e120));if(abs(length(afm+vec2(.5f))-afl)>1.5f){continue;}
agi=afk.x;loop{let _e134=agi;if(_e134<=afk.y){}else{break;}
{let _e138=agi;let afn=vec3f(afm,f32(aff.z+_e138));let _e153=b_eb((afn.xy+(vec2f(29f,13f)*afn.z))+vec2f(3.1f,47.9f));let _e165=b_eb((afn.xy+(vec2f(17f,37f)*afn.z))+vec2f(71.3f,23.7f));let _e173=b_adt(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let afr=afn+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let afs=(afr-afe)*vec3f(aey,aey,aez);let aft=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let afu=dot(afs.xy,aek)/(aew*aft);let afv=sqrt(max(1f-(afu*afu),0f));if(afv<=0f){continue;}
let afw=(aew*aft)*afv;let afx=(aex*aft)*afv;let afy=dot(afs.xy,afg)/afw;let afz=afs.z/afx;let aga=aen.x/afw;let agb=smoothstep(.58f,1f,abs(afy));let agc=1f+(((.21f-agb)*.7f)*(1f-smoothstep(.1f,.7f,aga)));let _e242=b_aej(afy,aga,.065f);let _e248=b_aej(afz/agc,aen.y/(afx*agc),.15f);let agd=_e242*_e248;let _e251=b_aej(afy,aga,.38f);let _e255=b_aej(afz,aen.y/afx,1f);let age=_e251*_e255;let _e257=agf;agf=_e257*(vec2(1f)-(vec2f(agd,age)*_e173));}
continuing{let _e265=agi;agi=_e265+1i;}
}
}
continuing{let _e268=agh;agh=_e268+1i;}
}
}
continuing{let _e271=agg;agg=_e271+1i;}
}
let _e273=agf;return mix(afc,vec2(1f)-_e273,_e48);}
fn b_agt(agk:vec2f,agl:f32,agm:f32,agn:vec2f)->f32{let _e6=u.az;let _e8=b_agj(agk,agl,agm,agn,_e6,b_dw);let ags=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*ags;}
fn b_ahe(agu:vec2f,agv:f32,agw:f32,agx:vec2f)->f32{var ahc:bool;var ahd:bool;if false{let _e10=u.az.z;ahc=_e10<=0f;}else{ahc=true;}
let _e14=ahc;if!(_e14){let _e21=u.az.y;ahd=_e21<=0f;}else{ahd=true;}
let _e25=ahd;if _e25{return 0f;}
let _e27=b_agt(agu,agv,agw,agx);return _e27;}
fn b_ahj(ahf:f32,ahg:f32)->f32{let _e5=u.an.x;let _e6=b_fn(ahf,_e5,ahg);let _e7=b_yr();return _e6*(1f+_e7);}
fn b_aic(ahk:vec2f,ahl:f32,ahm:f32,ahn:f32,aho:vec2f,ahp:f32)->f32{let _e9=u.an.x;let _e13=u.bc.y;let _e14=b_gy(_e9,_e13);let _e15=b_hz(ahk,ahl,ahm,_e14);let _e16=b_ahj(ahm,ahn);let _e26=textureDimensions(bark_atlas_a,0i);let ahz=max(aho.x/_e14.x,aho.y/_e14.y)*f32(_e26.x);let aia=log2(max(max(1f,_e16/.006f),ahz));let _e36=b_ey(ahk);let _e40=u.bi.x;let _e42=b_zi(_e15,_e36,i32(_e40),aia);return(_e16*_e42)-ahp;}
fn b_ajv(aid:vec3f,aie:vec3f,aif:vec3f,aig:vec3f,aih:vec3f,aii:vec3f,aij:vec3f,aik:f32,ail:vec2f,aim:f32,ain:f32,aio:vec2f)->vec3f{var ajs:bool;var ajt:f32;var aju:u32=0u;let _e14=u.bg;let ajb=normalize(_e14.xyz-aij);let ajc=dot(aig,ajb);let ajd=ajb-(aig*ajc);let aje=length(ajd);if!(aje<.0001f){ajs=ajc<=0f;}else{ajs=true;}
let _e30=ajs;if _e30{return aid;}
let ajf=cross(aii,aig);let ajg=cross(aig,aih);let ajh=dot(aih,ajf);let aji=sign(ajh)/max(abs(ajh),.0000000001f);let ajj=ajd/vec3(aje);let ajk=vec2f(dot(ajj,ajf),dot(ajj,ajg))*aji;let ajl=max((ail.x+ail.y)-aik,0f);let _e54=u.ao.z;ajt=((_e54*ajl)*aje)/max(ajc,.3f);loop{let _e63=aju;if(_e63<2u){}else{break;}
{let _e66=ajt;let ajm=ajk*_e66;let ajn=(aid-(ajm.x*aie))-(ajm.y*aif);let ajo=normalize(ajn.yz);let _e78=b_ahe(ajo,ajn.x,aim,aio);let _e79=b_aic(ajo,ajn.x,aim,ain,aio,_e78);let ajq=max((ail.x+ail.y)-_e79,0f);let _e86=ajt;let _e90=u.ao.z;ajt=mix(_e86,((_e90*ajq)*aje)/max(ajc,.3f),.5f);}
continuing{let _e98=aju;aju=_e98+1u;}
}
let _e101=ajt;let ajr=ajk*_e101;return(aid-(ajr.x*aie))-(ajr.y*aif);}
fn b_akj(ajw:vec2f,ajx:vec2f,ajy:vec2f,ajz:i32,aka:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let akg=f32(_e7.x);let akh=log2(akg)+(.25f*log2(max(dot(ajx,ajx)*dot(ajy,ajy),.000000000000000000000001f)));let _e21=b_tr(0f);let _e22=b_ty(_e21,aka,akg);let aki=max(_e22,akh);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ajw,aki);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_alf(akk:vec2f,akl:vec2f)->vec4f{var ale:vec4f;let ako=vec2f(830f,510f);let _e7=b_jo(akk*ako,akl*ako);let akq=_e7.x-.5f;let akr=vec2f(1460f,215f);let aks=akl*akr;let _e21=b_jo((akk*akr)+(vec2f(.58f,.09f)*akq),aks);let _e25=b_ep(max(aks.x,aks.y));let akv=_e25*(_e21.x-.5f);let _e37=b_ep(max(akl.x*ako.x,akl.y*ako.y));let akx=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);ale=vec4f((.78f*akv)+((.72f*akq)*_e37),akx,0f);let aky=vec2f(1930f,2990f);let akz=akl*aky;let _e67=b_ep(max(akz.x,akz.y));if(_e67>0f){let alb=vec2f(.72f*akq,.85f*akv);let _e81=b_jo(((akk*aky)+alb)+vec2f(37.1f,16.3f),akz);let ald=smoothstep(.68f,.95f,_e81.x);let _e86=ale;ale=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*ald));}
let _e102=ale;return _e102;}
fn b_amc(alg:vec2f,alh:f32,ali:f32,alj:vec2f,alk:f32)->vec4f{var amb:vec4f=vec4(0f);let alq=alg*ali;let _e17=b_ev(vec2f(dot(alq,vec2f(319f,248f)),alh*81f),alj*vec2f(405f,81f));let alr=_e17-.5f;if(alk<1f){let _e27=b_alf(vec2f(alq.x,alh),alj);amb=_e27*vec4f(1f,-(alg.y),1f,1f);}
if(alk>0f){let _e43=b_alf(vec2f(alq.y,alh)+vec2f(.031f,.113f),alj);let _e44=amb;amb=mix(_e44,_e43*vec4f(1f,alg.x,1f,1f),alk);}
let alt=alh*37f;let _e57=b_eb(vec2f(floor(alt),17f));let alv=dot(alg,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let alw=(fract(alt)-(.23f+(.54f*_e57)))+(.032f*alv);let _e78=amb.x;let alx=(alw*38f)+(.46f*_e78);let _e88=b_ep(alj.y*1600f);let _e91=amb.x;let aly=(smoothstep(-.32f,.84f,alv)*_e88)*smoothstep(-.5f,.1f,alr+_e91);let alz=1f-smoothstep(0f,1f,abs(alx));let ama=1f-smoothstep(0f,1f,abs(alx-.85f));let _e111=amb;return _e111+vec4f((.56f*alr)+(aly*((.39f*ama)-(.57f*alz))),0f,(aly*.18f)*(alz-ama),0f);}
fn b_apk(amd:vec3f,ame:Bdd,amf:f32,amg:Bch,amh:vec3f,ami:f32,amj:f32,amk:i32,aml:vec2f,amm:vec3f,amn:f32,amo:f32,amp:f32)->Bcm{var apb:vec4f=vec4(0f);var apc:vec4f=vec4(0f);var apd:vec4f=vec4(0f);var ape:vec2f;var apf:vec2f=vec2(0f);var apg:vec3f;var aph:vec3f=vec3(0f);var api:vec3f=vec3(0f);var apj:vec2f;let and=normalize(amd.yz);let ane=ame.db;let _e16=b_ey(and);let ang=vec2f(-(and.y),and.x);let anh=vec2f(dot(amg.cb,ang),dot(amg.cc,ang));let ani=vec2f(amg.bz.x,amg.ca.x);let anj=((amg.bx*ani.y)-(amg.by*ani.x))*sign((anh.x*ani.y)-(anh.y*ani.x));let ank=amg.ce;let anl=amg.cf;let anm=(amg.bx*ani.x)+(amg.by*ani.y);let ann=max(length(amg.bx),length(amg.by));let ano=smoothstep(.0005f,.002f,ann);let anp=1f-(.82f*ano);let anq=max(length(amg.cb),length(amg.cc));let anr=1f-smoothstep(.24f,.85f,anq);let _e79=textureDimensions(bark_atlas_b);let ans=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(anr<=0f){let ant=textureLoad(bark_atlas_b,vec2(0i),ans);return Bcm(amh,0f,1f,vec4f(ant.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,ane.xy,ank.xy,anl.xy);apb=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,ane.xy,ank.xy,anl.xy);apd=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,ane.zw,ank.zw,anl.zw);apc=_e133;let _e134=apd;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,ane.zw,ank.zw,anl.zw);apd=mix(_e134,_e140,_e16);}
if(anr<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),ans);let _e148=apd;apd=mix(_e147,_e148,anr);}
let _e151=apb;let _e152=apc;let anv=mix(_e151,_e152,_e16);let _e154=b_yl(amf);let anx=mix((.45f*anr)*(1f-ano),1f,_e154);let _e163=b_fe(amf,ami);let any_=(anr*_e154)*_e163;let anz=anv.z-.5019608f;let _e170=apb.x;let _e175=apc.x;let aoa=vec2f(mix(-(and.y)*(_e170-.5019608f),and.x*(_e175-.5019608f),_e16),anv.y-.5019608f)*2.007874f;let aob=anj-(amh*dot(amh,anj));let aoc=aob*inverseSqrt(max(dot(aob,aob),.000000000000000000000001f));let aod=cross(amh,aoc);let aoe=aod*sign(dot(aod,anm));let aof=sqrt(max(.02f,1f-dot(aoa,aoa)));let aog=mix(.15f,1f,smoothstep(1f,2.5f,amf/max(ami,.0001f)));let aoh=((anr*anx)*aog)*(.32f+(.24f*smoothstep(.01f,.05f,amf)));let aoi=smoothstep(0f,.002f,ami);let _e225=b_gy(ami,amg.cg);let _e228=u.bg;let aok=abs(dot(amh,normalize(_e228.xyz-amm)));let aol=mix(.18f,1f,smoothstep(.1f,.58f,aok));let aom=mix(.32f,1f,smoothstep(.1f,.54f,aok));let aon=max(any_,aoh)*mix(.32f,amj,aoi);ape=aoa*(aon*aol);if(amo>0f){let _e256=b_ud(amp,ami);let aoo=(amo*anr)*max(_e256-aon,0f);if(_e16<1f){let _e269=b_akj(ane.xy,ank.xy,anl.xy,amk,_e225);apf=_e269*vec2f(-(and.y),1f);}
if(_e16>0f){let _e277=apf;let _e281=b_akj(ane.zw,ank.zw,anl.zw,amk,_e225);apf=mix(_e277,_e281*vec2f(and.x,1f),_e16);}
let _e287=ape;let _e288=apf;ape=_e287+(_e288*aoo);}
let _e293=ape.x;let _e297=ape.y;apg=normalize(((amh*aof)+(aoc*_e293))+(aoe*_e297));let aop=abs(ank)+abs(anl);let aoq=max(1.15f*aml.x,.00001f);let _e319=b_ep(ann/aoq);let aor=(((aml.y*anr)*anx)*smoothstep(0f,.001f,aml.x))*_e319;if(aor>0f){if(_e16<1f){let _e330=b_kl(ane.xy,aoq,aop.xy,_e225);aph=_e330*vec3f(1f,-(and.y),1f);}
if(_e16>0f){let _e341=b_kl(ane.zw,aoq,aop.zw,_e225);let aos=_e341*vec3f(1f,and.x,1f);let _e347=aph;aph=mix(_e347,aos,_e16);}
let _e349=aph;aph=_e349*aor;let _e352=apd.z;let _e354=aph.x;apd.z=_e352+(.28f*_e354);let _e358=apg;let _e360=aph.y;let _e363=aph.z;apg=normalize(_e358-(.3f*((aoc*_e360)+(aoe*_e363))));}
let _e372=u.bg;let aot=length(_e372.xyz-amm);let aou=((((1f-smoothstep(1.4f,2.35f,aot))*(1f-smoothstep(.0007f,.0016f,ann)))*smoothstep(.18f,.55f,aok))*anr)*anx;if(aou>0f){if(_e16<1f){let _e402=b_lr(ane.xy,aop.xy,ann,aoi,amn,_e225);api=_e402*vec3f(1f,-(and.y),1f);}
if(_e16>0f){let _e413=b_lr(ane.zw,aop.zw,ann,aoi,amn,_e225);let aov=_e413*vec3f(1f,and.x,1f);let _e419=api;api=mix(_e419,aov,_e16);}
let aow=smoothstep(.004f,.02f,ami);let aox=((aou*mix(.24f,.56f,any_))*mix(.32f,1f,aow))*(1f-(.44f*amn));let _e438=apd.z;let _e442=api.x;apd.z=_e438+((.42f*aox)*_e442);let _e446=apd.w;let _e452=api.x;apd.w=_e446+((mix(.26f,.64f,aow)*aox)*_e452);let _e455=apg;let _e459=api.y;let _e462=api.z;apg=normalize(_e455-((.86f*aox)*((aoc*_e459)+(aoe*_e462))));}
let _e470=apd;apj=(2f*anx)*(_e470.zw-vec2(.5019608f));let _e481=b_ep(ann*880f);let aoy=((1f-_e154)*anr)*_e481;if(aoy>0f){let aoz=vec2f(amf*(length(amg.cb)+length(amg.cc)),abs(ani.x)+abs(ani.y));let _e498=b_amc(and,amd.x,amf,aoz,_e16);let _e499=apg;apg=normalize(_e499-((aoy*aol)*((aoc*_e498.y)+(aoe*_e498.z))));let _e510=apj.x;apj.x=_e510+(aoy*(_e498.x+_e498.w));}
let _e516=apg;let _e524=apd;let _e527=apj.x;let _e529=apj.y;return Bcm(_e516,((anz*aon)*aoi)*aom,mix(1f,anv.w,aon*aom),vec4f(_e524.xy,_e527,_e529*anp));}
fn b_aqn(apl:vec3f,apm:f32,apn:Bcm,apo:Bch,app:vec2f,apq:vec3f,apr:f32,aps:f32,apt:vec4f,apu:f32)->Bcz{var aql:vec2f=vec2(0f);var aqm:bool;let aqf=normalize(apl.yz);if(apt.z>0f){aqm=apt.y>0f;}else{aqm=false;}
let _e24=aqm;if _e24{let _e28=b_agj(aqf,apl.x,apm,app,apt,b_dx);aql=apt.z*_e28;}
let aqg=1f-smoothstep(.24f,.85f,max(length(apo.cb),length(apo.cc)));let aqh=mix(1f,.89f,aps*aqg)-(.12f*apn.cl.z);let aqi=vec3f(1.16f,1f,.76f)*apn.cl.z;let _e65=aql.x;let aqj=(apq*max(vec3(.16f),vec3(1f)+aqi))*(1f+(apt.w*_e65));let _e74=aql.y;let aqk=(-.03f*apt.y)*_e74;let _e87=b_ey(aqf);return Bcz(apn,aqj,clamp(apr*aqh,.04f,1f),0f,apn.ck*(1f-(.12f*apu)),aqk,1f,0f,apo.cd,_e87,abs(apo.ce)+abs(apo.cf),0f);}
fn b_aqx(aqo:f32,aqp:f32,aqq:f32)->f32{let aqu=max(aqq,0f);let aqv=((.5208f*exp(-1.744f*aqu))+((aqo*.2839f)*exp(-2.376f*aqu)))+((aqp*.3891f)*exp(-1.619f*aqu));let aqw=((.754f*exp(-1.62f*aqu))+((aqo*.5795f)*exp(-2.34f*aqu)))+((aqp*.3038f)*exp(-1.44f*aqu));let _e46=u.bd.x;return mix(aqv,aqw,_e46);}
fn b_arc(aqy:f32,aqz:f32)->f32{return select(aqy,aqy+(.5f*aqz),b_dv);}
fn b_arh(ard:f32,are:f32)->f32{return ard*are;}
fn b_ark(ari:f32)->f32{let _e8=b_eb(vec2f(ari*53f,(ari*131f)+11f));return _e8;}
fn b_arw(arl:f32,arm:f32,arn:f32,aro:f32)->f32{let art=arm-arl;let aru=sqrt(max((aro*aro)-((.6f*art)*art),0f))/art;if(aru<.001f){return smoothstep(arl,arm,arn);}
let arv=(arn-arl)/art;let _e22=b_adx(arv+(.5f*aru));let _e26=b_adx(arv-(.5f*aru));return(_e22-_e26)/aru;}
fn b_aso(arx:f32,ary:f32,arz:f32,asa:f32,asb:vec3f,asc:f32,asd:f32)->f32{let _e8=b_arw(arz,arz+asa,arx,ary);let asm_=clamp((arx-arz)/(arz+(2f*asa)),0f,1f);let _e21=b_arw(arz+asa,arz+(2.2f*asa),arx,ary);let asn=_e8*(1f-_e21);return(((_e8*asc)+((asb.x*asm_)*_e8))+((asb.y*asn)*asc))+(((asb.z*1f)*asn)*smoothstep(0f,.25f,asd));}
fn b_auk(asp:vec2f,asq:f32,asr:f32,ass:f32,ast:vec2f,asu:vec2f,asv:vec4f,asw:vec3f)->Bdj{var aui:f32;var auj:f32;let atf=asw.x;let atg=asv.z;let ath=asv.w;let ati=select(0f,asw.z,b_dv);let _e15=b_arc(ath,ati);let _e17=b_aqx(atg,_e15,asw.y);let _e19=b_arh(asv.x,ass);let atl=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return atl;}
let atm=_e19*(1f+max(asv.y,0f));let atn=1f+(3f*ati);let ato=_e19*atn;let atp=max(ast.x,ast.y)/_e19;let atq=1f+max(asv.y,0f);let atr=vec3f((asp*asr)/vec2(ato),asq/atm);let _e71=b_ev(vec2f(dot(atr.xy,vec2f(.9f,-.7f)),atr.z*1.3f),vec2f((ast.x*1.14f)/ato,(ast.y*1.3f)/atm));let _e90=b_ev(vec2f(dot(atr.xy,vec2f(-.6f,1.1f)),atr.z*1.1f),vec2f((ast.x*1.3f)/ato,(ast.y*1.1f)/atm));let ats=vec2f(_e71,_e90);let att=(atr+vec3f(.9f*(asu-vec2(.5f)),.45f*((asu.x+asu.y)-1f)))+(.55f*vec3f(ats.x-.5f,ats.y-.5f,.5f*(ats.x-ats.y)));let atu=vec3f(atn,atn,atq);let _e123=b_xf(att,atu,false);let _e125=b_ark(_e123.ah);let atx=(2f*_e125)-1f;let aty=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let atz=1f+(atf*((.4f*atx)+(.75f*aty)));let aua=.2f*max(asw.y,0f);let aub=vec3f(atg,ath,ati);aui=_e123.ag;let _e158=aui;let _e163=b_aso(_e158,atp,aua+.012f,.14f,aub,atz,_e123.ai);auj=_e163;let _e168=u.bd.x;if(_e168>0f){let auc=vec2f(ast.x/ato,ast.y/_e19)*8f;let _e188=b_ev(vec2f(dot(atr.xy,vec2f(.8f,-.6f)),atr.z*atq)*8f,auc);let _e203=b_ev((vec2f(dot(atr.xy,vec2f(-.6f,.8f)),atr.z*atq)*8f)+vec2f(17.3f,29.1f),auc);let _e204=aui;let auf=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_aso(auf,atp,aua+.006f,.06f,aub,atz,_e123.ai);let _e216=auj;let _e220=u.bd.x;auj=mix(_e216,_e215,_e220);let _e222=aui;let _e226=u.bd.x;aui=mix(_e222,auf,_e226);}
let _e228=aui;let auh=clamp(_e228/max(atp,.00001f),0f,1f);let _e235=auj;let _e245=aui;return Bdj(_e235,mix(.5f,_e125,auh),_e125,select(vec3(.5f),att+(_e123.aj/atu),b_dv),clamp(.5f+(_e245/max(atp,.15f)),.5f,1f));}
fn b_auq(aul:vec3f)->f32{let aun=floor(aul);let _e9=b_eb(aun.xy+(vec2f(37f,17f)*aun.z));let _e21=b_eb((aun.xy+(vec2f(11f,29f)*aun.z))+vec2f(53.1f,91.7f));let _e28=b_ark(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_avt(aur:vec2f,aus:f32,aut:f32,auu:f32,auv:vec2f,auw:vec4f,aux:vec3f)->vec3f{var avq:bool;var avr:bool;var avs:bool;if!(auw.x<=0f){avq=auu<=0f;}else{avq=true;}
let _e16=avq;if!(_e16){avr=aut<=auu;}else{avr=true;}
let _e22=avr;if _e22{return vec3f(.5f,0f,0f);}
let avf=.3f+(.7f*smoothstep(2.5f,20f,aut/auu));let _e41=b_ep(max(auv.x,auv.y)/(auw.x*avf));let avh=smoothstep(1f,2.5f,aut/auu)*smoothstep(0f,.002f,min(auw.x,auu));let avi=aux.z*avh;if(_e41<=0f){let _e56=b_ado(avi);return vec3f(.5f,_e56,0f);}
let avj=(aur*aut)/vec2(auu);let _e65=b_auk(avj,aus,auu,avf,auv,vec2(.5f),auw,aux);let _e69=b_arc(auw.w,aux.z);let _e71=b_aqx(auw.z,_e69,aux.y);let avm=mix(.5f,_e65.df,avh*_e41);let avn=(_e65.de-_e71)*_e41;if false{avs=aux.z<=0f;}else{avs=true;}
let _e86=avs;if _e86{return vec3f(avm,0f,avn);}
let _e90=b_auq(_e65.dh);let _e91=b_adt(avi,_e90);let _e93=b_adt(avi,_e65.dg);let avp=mix(_e91,_e93,_e65.di);let _e96=b_ado(avi);return vec3f(avm,mix(_e96,avp,_e41),avn);}
fn b_awa(avu:vec3f,avv:vec3f)->vec3f{let _e4=u.ba;let avy=mix(avu,_e4.xyz,avv.z);let _e11=u.az.w;let avz=avy*(1f+(_e11*avv.y));let _e19=u.ay;return mix(avz,_e19.xyz,avv.x);}
fn b_axf(awb:f32,awc:f32,awd:vec3f,awe:f32,awf:f32,awg:f32,awh:f32,awi:f32,awj:f32,awk:f32,awl:vec2f,awm:f32,awn:vec2f,awo:f32)->Baf{var axe:Baf;let _e16=u.bh;let axd=dot(awd,_e16.xyz);let _e20=b_qq(awb,awc,awd.y,axd,awe,awf,awg,awh,awi,awj,awk,awl,awm,awn);axe=_e20;let _e24=axe.ac;let _e25=b_qv(_e24,awo);axe.ac=_e25;let _e26=axe;return _e26;}
fn b_axu(axg:Bcm,axh:f32,axi:f32,axj:f32,axk:f32,axl:f32,axm:f32)->f32{let _e12=b_sv(axg.cj,axg.cl.x,axg.cl.z,axh,axi,axj,axk,axl,axm);return _e12;}
fn b_ayc(axv:Bcz,axw:Bcz,axx:f32)->Bcz{let ayb=Bcm(normalize(mix(axv.cn.ci,axw.cn.ci,axx)),mix(axv.cn.cj,axw.cn.cj,axx),mix(axv.cn.ck,axw.cn.ck,axx),mix(axv.cn.cl,axw.cn.cl,axx));return Bcz(ayb,mix(axv.co,axw.co,axx),mix(axv.cp,axw.cp,axx),mix(axv.cq,axw.cq,axx),mix(axv.cr,axw.cr,axx),mix(axv.cs,axw.cs,axx),mix(axv.ct,axw.ct,axx),mix(axv.cu,axw.cu,axx),mix(axv.cv,axw.cv,axx),mix(axv.cw,axw.cw,axx),mix(axv.cx,axw.cx,axx),mix(axv.cy,axw.cy,axx));}
fn b_bbl(ayd:Bbw,aye:Bch,ayf:vec2f,ayg:f32)->Bcz{var bau:f32=1f;var bav:bool;var baw:Bdd;var bax:vec3f;var bay:bool;var baz:bool;var bba:bool;var bbb:Bcm;var bbc:Bcz;var bbd:vec2f=vec2(0f);var bbe:bool;var bbf:bool;var bbg:vec3f;var bbh:f32;var bbi:f32;var bbj:f32;var bbk:f32;let ayl=normalize(ayd.br);let aym=ayd.bu.x;let ayn=normalize(ayd.bt.yz);let ayo=ayn*aym;let ayp=aye.bx;let ayq=aye.by;let ayr=aye.bz;let ays=aye.ca;let _e19=u.ap.x;let ayt=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bav=_e35>0f;}else{bav=false;}
let _e39=bav;if _e39{let _e51=b_ev(vec2f(dot(ayo,vec2f(.8f,.6f)),ayd.bt.x)/vec2(ayt),ayf/vec2(ayt));let _e52=bau;let _e56=u.ap.y;bau=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_ye(aym,max(ayd.bu.y,0f));let _e68=b_yi(_e67);let _e71=u.am;let _e75=u.av;let ayx=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gj(aym,_e81);let _e85=u.au;let ayz=mix(ayx,_e85.xyz,_e82);let _e88=b_yl(aym);let _e92=u.an.x;let _e93=b_gs(_e92,_e68);let _e97=u.an.x;let azc=smoothstep(1f,2.5f,aym/max(_e97,.0001f));let _e104=b_yq(aym,_e68);let _e105=b_yy(aym,_e68,_e104);let aze=_e88*_e105;let azf=max(ayd.bs.y,0f);let azg=ayg*smoothstep(1.8f,3.5f,azf/max(aym,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let azh=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let azi=saturate(azh+_e141);let _e146=b_xk();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_adj(ayd.bt,aym,ayd.bs,ayl,ayf,aze,_e68*_e146,ayd.bv.z,_e153,i32(_e157),_e162,aye);baw=_e163;let _e166=baw.da;bax=mix(_e166,ayd.bt,azi*.9f);let _e174=u.bg;let azj=distance(_e174.xyz,ayd.bs);if b_dv{bay=_e88>0f;}else{bay=false;}
let _e184=bay;if _e184{baz=azh>0f;}else{baz=false;}
let _e190=baz;if _e190{let _e196=u.ao.z;bba=_e196>0f;}else{bba=false;}
let _e200=bba;if _e200{let _e203=u.bg;let azk=dot(ayl,normalize(_e203.xyz-ayd.bs));let azl=max(ayf.x,ayf.y);let _e215=u.az.y;let _e222=u.ao.z;let azm=((.03f*_e215)*azh)*_e222;let _e232=b_ep(azl/max(azm,.00000001f));let azn=(((1f-smoothstep(3f,8f,azj))*_e232)*smoothstep(.24f,.65f,azk))*azc;if(azn>0f){let _e241=bax;let azo=normalize(_e241.yz);let _e245=bax.x;let _e246=b_ahe(azo,_e245,aym,ayf);if(_e246>0f){let _e250=bax.x;let _e252=b_aic(azo,_e250,aym,_e68,ayf,0f);let _e253=bax;let _e258=b_ajv(_e253,ayr,ays,ayl,ayp,ayq,ayd.bs,_e252-_e246,vec2f(_e252,0f),aym,_e68,ayf);let _e259=bax;bax=mix(_e259,_e258,azn);}
}
}
let _e262=baw;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e282=b_apk(ayd.bt,_e262,aym,aye,ayl,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,ayd.bs,mix(1f,azi,_e88),_e104,aze);bbb=_e282;if(_e88<1f){let _e288=bbb;let _e289=bau;let _e294=u.am.w;let _e297=u.az;let _e298=b_aqn(ayd.bt,aym,_e288,aye,ayf,ayz*_e289,_e294,_e82,_e297,ayg);bbc=_e298;if(_e88<=0f){let _e301=bbc;return _e301;}
}
let _e302=bax;let azs=normalize(_e302.yz);let _e308=u.az.y;let azt=((.05f*_e308)*azh)*smoothstep(.55f,1.2f,azj);let azu=max(ayf,vec2(azt));let _e319=bax.x;let _e323=u.an.x;let _e326=u.bc;let _e329=u.ao;let _e334=u.ba.w;let _e336=b_avt(azs,_e319,aym,_e323,azu,_e326,vec3f(_e329.xw,_e334));if b_dv{let _e346=u.az.z;bbe=_e346>0f;}else{bbe=false;}
let _e350=bbe;if _e350{let _e356=u.az.y;bbf=_e356>0f;}else{bbf=false;}
let _e360=bbf;if _e360{let _e364=u.az.z;let _e366=bax.x;let _e369=u.az;let _e371=b_agj(azs,_e366,aym,azu,_e369,b_dx);bbd=_e364*_e371;}
let _e375=bbb.cl.y;let _e379=u.ay.w;let azw=_e375*_e379;let _e382=bbd.x;let _e385=b_awa(ayz,vec3f(azw,_e382,_e336.y));bbg=_e385;let _e388=bbb.cj;let azx=max(_e388,0f);let _e392=bbb.cj;let azy=max(-(_e392),0f);let _e396=bbg;let azz=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bbg;let _e407=u.as_;let baa=(vec3(azz)-_e403)+_e407.xyz;let _e412=u.bh;let bab=smoothstep(-.45f,.65f,-(dot(ayl,_e412.xyz)));let _e421=u.bh;let bac=saturate(.5f-(.5f*dot(ayl,_e421.xyz)));let bad=bac*mix(.55f,1f,1f-smoothstep(0f,2.5f,azf));let _e438=bbg;let _e441=u.aq;let _e446=u.aq.w;let _e452=u.ar;let _e457=u.ar.w;let _e462=u.as_.w;let _e469=u.at;let _e474=u.at.w;let bae=((_e438+((_e441.xyz*_e446)*azy))+(((_e452.xyz*_e457)+(baa*_e462))*azx))+((_e469.xyz*_e474)*bad);let _e481=u.ao.x;bbh=_e481*((2f*_e336.x)-1f);let _e490=bbb.cj;let baf=smoothstep(-.18f,.14f,_e490);let bag=smoothstep(.015f,.003f,max(ayf.x,ayf.y));bbi=_e336.z;let _e504=bbi;let _e509=bbh;let bah=vec3(1f+((.1f*azc)*_e504))+(((_e509*mix(.28f,.62f,baf))*mix(1f,.45f,bag))*vec3f(.32f,.27f,.19f));let bai=1f-smoothstep(0f,.22f+aym,azf);let _e530=bau;let _e532=bbb.ck;let _e536=u.am.w;let _e544=u.bf.x;let _e545=b_axf(azf,aym,ayl,_e530,azy,_e532,azg,_e536,azw,ayd.bv.x,ayo,ayd.bt.x,ayf,_e544);let bak=_e545.ad;let _e549=bbb.cl.z;let _e555=u.ap.y;let _e561=u.ap.x;let _e568=bbb.cl.w;let bal=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=bau;let bam=saturate((((bae*bah)*_e572)*bal)*_e545.aa)*(1f-(.28f*bak));let ban=mix(bam,_e545.ab,_e545.ac);if(_e545.ac>.001f){let bao=normalize(ayl+vec3f(0f,.48f,0f));let _e597=bbb.ci;bbb.ci=normalize(mix(_e597,bao,.52f*_e545.ac));}
let bap=max(bai,azg);let _e605=bbb.ck;let _e609=u.ap.z;bbj=_e605*(1f-(_e609*bap));let _e618=u.bc.x;let _e624=u.ba.w;let _e626=bbi;let baq=((.018f*_e618)*_e624)*_e626;let _e631=u.az.y;let _e635=bbd.y;let bar=azc*(((-.03f*_e631)*_e635)+baq);let _e639=bbb;let _e643=u.am.w;let _e647=u.an.z;let _e648=b_axu(_e639,_e643,_e647,_e68,_e67,azw,bak);bbk=_e648;let _e650=bbk;bbk=mix(_e650,.95f,.85f*_e545.ac);let _e659=u.an.x;let _e660=b_fe(aym,_e659);let _e664=u.an.x;let bas=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,azi));let _e675=bbb;let _e676=bbk;let _e677=bbj;let _e679=baw.dc;let _e681=baw.db;let _e682=b_ey(ayn);let bat=Bcz(_e675,ban,_e676,azw,_e677,bar,_e679,bas,_e681,_e682,abs(aye.ce)+abs(aye.cf),_e545.ac);if(_e88<1f){let _e692=bbc;let _e693=b_ayc(_e692,bat,_e88);return _e693;}
return bat;}
fn b_bbt(bbm:f32,bbn:vec3f,bbo:vec3f)->vec2f{let bbs=.22f*max(length(bbn),length(bbo));let _e8=dpdx(bbm);let _e9=dpdy(bbm);return clamp(vec2f(_e8,_e9),vec2(-(bbs)),vec2(bbs));}
fn b_bcm(bbu:vec3f,bbv:vec3f,bbw:vec3f,bbx:vec3f,bby:f32,bbz:f32)->vec3f{let bcg=cross(bbx,bbu);let bch=cross(bbu,bbw);let bci=dot(bbw,bcg);let _e11=u.bg;let bcj=abs(dot(bbu,normalize(_e11.xyz-bbv)));let bck=(bby*bcg)+(bbz*bch);let bcl=normalize(bbu-((bck*sign(bci))/vec3(max(abs(bci),.0000000001f))));return normalize(mix(bbu,bcl,smoothstep(0f,.6f,bcj)));}
fn b_bfx(bcn:vec3f,bco:vec3f,bcp:vec3f,bcq:Bcm,bcr:f32,bcs:f32,bct:f32,bcu:f32,bcv:f32,bcw:vec4f,bcx:f32,bcy:vec4f,bcz:vec4f,bda:f32,bdb:f32,bdc:vec2f,bdd:vec2f,bde:f32)->Bdq{var bfo:vec3f;var bfp:vec3f;var bfq:f32;var bfr:f32=1f;var bfs:f32;var bft:f32=0f;var bfu:f32;var bfv:vec3f;var bfw:bool;let _e20=u.bh;let bdx=_e20.xyz;let _e24=u.bg;let bdy=_e24.xyz-bco;let bdz=length(bdy);let bea=normalize(bdy);let beb=1f-smoothstep(24f,36f,bdz);bfo=bcn;bfp=bcp;bfq=bcr;bfs=bcs;bfu=bcu;if(beb>0f){bft=saturate(-2.4f*bcq.cj)*beb;let bec=dot(bcp,vec3f(.3f,.6f,.1f));let _e55=bfp;let _e60=bfq;let _e61=b_sa(_e55,bcq.cj,bcq.ck,bcq.cl.w,bcv,beb,_e60,bcz,bda);bfp=_e61.xyz;bfq=_e61.w;let _e70=bfo;let bee=(((((bcv*(1f-smoothstep(5.5f,8.5f,bdz)))*smoothstep(.24f,.56f,abs(dot(_e70,bea))))*smoothstep(.008f,.095f,bcq.cj))*smoothstep(.55f,.88f,bcq.ck))*(1f-(.85f*bdb)))*beb;if(bee>.005f){let _e97=b_ol(bcw,bcx,bcy,bcq.cl.w,bdc,bdd,bde);let beg=_e97.x*bee;if(beg>.001f){let beh=vec3f(.26f,.29f,.23f)*clamp((bec*2f)+.42f,.48f,1.25f);let _e114=bfp;bfp=mix(_e114,beh,.6f*beg);let _e118=bfu;bfu=max(_e118,beg);let _e129=bfo.y;let bei=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bfo;let bej=normalize(cross(bei,_e134));let _e137=bfo;let bek=cross(_e137,bej);let bel=(.22f*bee)*(1f-smoothstep(2f,5f,bdz));let _e147=bfo;bfo=normalize(_e147-(bel*((bej*_e97.y)+(bek*_e97.z))));}
}
let bem=clamp(bcz.w*smoothstep(.01f,.25f,-(bcq.cj)),0f,1f);let _e166=bft;let ben=(_e166*smoothstep(.58f,.84f,bcr))*(1f-(.75f*bem));let _e176=bft;let beo=_e176*(1f-smoothstep(.58f,.8f,bcr));let _e183=bfq;let _e184=bfu;bfq=saturate(_e183+(beb*(((.14f*_e184)-(.1f*bcq.cl.z))-(.08f*bcq.cl.w))));let _e200=bfq;let _e201=bfu;bfq=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bfq;bfq=mix(_e207,.95f,saturate(.85f*bdb));let _e213=bfq;bfq=mix(_e213,.94f,ben);let _e216=bfq;bfq=mix(_e216,.55f,.65f*beo);let _e221=bfs;bfs=max(_e221,.03f*beo);let _e225=bfs;let _e230=bfu;bfs=_e225*(((1f-(.86f*ben))*(1f-(.82f*_e230)))*(1f-(.88f*bdb)));let _e242=bfo;let _e243=bfq;let _e244=b_mg(_e242,bea,bdx,_e243);bfr=mix(1f,_e244,beb);}
let _e247=bfp;let _e248=bfr;bfv=_e247*_e248;let _e251=bfo;let bep=dot(_e251,bdx);let _e253=bfo;let beq=dot(_e253,bea);let ber=1f-saturate(beq);let _e258=bfq;let _e264=bft;let bes=((smoothstep(.62f,.94f,_e258)*bcq.ck)*(1f-(.85f*_e264)))*beb;let bet=(bdb*.92f)*beb;let beu=max(bes,bet);let _e275=bfp;let bev=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bew=vec3f(.18f,.24f,.06f);let bex=mix(bev,bew,saturate(bdb*1.15f));let bey=mix(.11f,.24f,bdb);let bez=bex*((pow(ber,mix(4.2f,3f,bdb))*beu)*bey);if(min(bep,beq)>0f){bfw=bct>0f;}else{bfw=false;}
let _e313=bfw;if _e313{let bfa=normalize(bdx+bea);let _e316=bfo;let bfb=saturate(dot(_e316,bfa));let _e319=bfs;if(_e319>0f){let bfc=1f-saturate(dot(bfa,bea));let bfd=((((bfc*bfc)*bfc)*bfc)*bfc)*smoothstep(0f,.02f,bcs);let _e334=bfs;let bfe=mix(_e334,1f,bfd)*(1f-((beb*saturate(-3f*bcq.cj))*.7f));let _e347=bfq;let _e348=bfq;let bff=max(.08f,_e347*_e348);let bfg=1f-((bfb*bfb)*(1f-(bff*bff)));let bfh=bff*bff;let bfi=vec2f(bep,beq)*sqrt(vec2(bfh)+((1f-bfh)*vec2f(beq*beq,bep*bep)));let bfj=.5f/max(bfi.x+bfi.y,.000001f);let bfk=((bff*bff)*bfj)/(bfg*bfg);let _e382=bfv;bfv=mix(_e382,vec3(bfk),bfe);}
if(beu>.001f){let _e390=b_mn(mix(.55f,.72f,bdb),bfb);let bfm=.25f/max((bep+beq)-(bep*beq),.12f);let bfn=(((pow(ber,mix(3f,2.4f,bdb))*_e390)*bfm)*beu)*mix(.14f,.26f,bdb);let _e409=bfv;bfv=_e409+(bex*bfn);}
}
let _e412=bfp;let _e413=bfv;let _e414=bfq;let _e415=bfs;let _e416=bfo;return Bdq(_e412,_e413,_e414,_e415,bez,_e416);}
fn b_bgc(bfy:f32,bfz:f32)->f32{return min(1f,bfy*(2.1f-(1.45f*bfz)));}
fn tree_bark(bgd:vec3f,bge:vec4f,bgf:vec3f,bgg:vec3f,bgh:vec3f,bgi:mat4x4f,bgj:mat4x4f,bgk:mat4x4f,bgl:mat4x4f,bgm:mat4x4f)->mat4x4f{var bhl:vec3f;var bhm:bool;var bhn:bool;let bgx=vec4(0f);u=Bbq(bgi[0],bgi[1],bgi[2],bgi[3],bgj[0],bgj[1],bgj[2],bgj[3],bgk[0],bgk[1],bgk[2],bgk[3],bgl[0],bgl[1],bgl[2],bgl[3],bgm[0],bgm[1],bgm[2],bgm[3],vec4f(bgg,1f),vec4f(bgh,0f),vec4(0u),bgx,bgx,bgx,bgx,bgx,bgx,bgx);let bgy=bge.w;let bgz=normalize(bge.yz);let bha=bgz*bgy;let bhb=Bbw(bgf,bgd,vec3f(bge.x,bgz),vec4f(bgy,bgd.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bha);let _e57=dpdy(bha);let _e61=fwidth(bge.x);let bhc=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_xi(_e66);let _e68=b_xk();let bhd=_e67*_e68;let _e74=u.an.x;let _e78=u.bc.y;let _e82=u.an.x;let _e83=b_fe(bgy,_e82);let _e85=b_xz(bgd,bhb.bt,bgy,_e74,_e78,_e83*bhd);let _e87=b_bbl(bhb,_e85,bhc,0f);let _e89=dpdx(bgd);let _e90=dpdy(bgd);let _e91=b_bbt(_e87.cs,_e89,_e90);bhl=_e87.cn.ci;if b_dv{let _e101=u.az.z;if!(_e101>0f){let _e110=u.ba.w;bhn=_e110>0f;}else{bhn=true;}
let _e114=bhn;bhm=_e114;}else{bhm=false;}
let _e116=bhm;if _e116{let _e117=bhl;let _e118=dpdx(bgd);let _e119=dpdy(bgd);let _e122=b_bcm(_e117,bgd,_e118,_e119,_e91.x,_e91.y);bhl=_e122;}
let _e123=bhl;let _e130=u.bb.x;let _e139=u.ax;let _e143=u.as_.w;let _e148=u.an.x;let _e152=u.bc.y;let _e153=b_gy(_e148,_e152);let _e155=b_bfx(_e123,bgd,_e87.co,_e87.cn,_e87.cp,_e130,0f,_e87.cq,_e87.cu,_e87.cv,_e87.cw,_e87.cx,_e139,_e143,_e87.cy,_e153,bha,bge.x);let bhi=max(-(_e87.cn.cj),0f);let bhj=max(dot(_e155.dp,bgh),0f);let _e168=u.ao.y;let _e169=b_bgc(bhi,bhj);let bhk=1f-(_e168*_e169);return mat4x4f(vec4f(_e155.dk,_e155.dm),vec4f(_e155.dp,_e87.cr),vec4f(_e87.ct*bhk,_e155.dn,0f,0f),bgx);}`;
