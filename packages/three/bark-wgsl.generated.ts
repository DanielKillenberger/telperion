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
fn b_apm(amd:vec3f,ame:Bdd,amf:f32,amg:Bch,amh:vec3f,ami:f32,amj:f32,amk:i32,aml:vec2f,amm:vec3f,amn:f32,amo:f32,amp:f32,amq:f32)->Bcm{var apd:vec4f=vec4(0f);var ape:vec4f=vec4(0f);var apf:vec4f=vec4(0f);var apg:vec2f;var aph:vec2f=vec2(0f);var api:vec3f;var apj:vec3f=vec3(0f);var apk:vec3f=vec3(0f);var apl:vec2f;let anf=normalize(amd.yz);let ang=ame.db;let _e17=b_ey(anf);let ani=vec2f(-(anf.y),anf.x);let anj=vec2f(dot(amg.cb,ani),dot(amg.cc,ani));let ank=vec2f(amg.bz.x,amg.ca.x);let anl=((amg.bx*ank.y)-(amg.by*ank.x))*sign((anj.x*ank.y)-(anj.y*ank.x));let anm=amg.ce;let ann=amg.cf;let ano=(amg.bx*ank.x)+(amg.by*ank.y);let anp=max(length(amg.bx),length(amg.by));let anq=smoothstep(.0005f,.002f,anp);let anr=1f-(.82f*anq);let ans=max(length(amg.cb),length(amg.cc));let ant=1f-smoothstep(.24f,.85f,ans);let _e80=textureDimensions(bark_atlas_b);let anu=i32(u32(round(log2(f32(_e80.x))))+1u)-1i;if(ant<=0f){let anv=textureLoad(bark_atlas_b,vec2(0i),anu);return Bcm(amh,0f,1f,vec4f(anv.xy,0f,0f));}
if(_e17<1f){let _e120=textureSampleGrad(bark_atlas_a,bark_repeat,ang.xy,anm.xy,ann.xy);apd=_e120;let _e126=textureSampleGrad(bark_atlas_b,bark_repeat,ang.xy,anm.xy,ann.xy);apf=_e126;}
if(_e17>0f){let _e134=textureSampleGrad(bark_atlas_a,bark_repeat,ang.zw,anm.zw,ann.zw);ape=_e134;let _e135=apf;let _e141=textureSampleGrad(bark_atlas_b,bark_repeat,ang.zw,anm.zw,ann.zw);apf=mix(_e135,_e141,_e17);}
if(ant<1f){let _e148=textureLoad(bark_atlas_b,vec2(0i),anu);let _e149=apf;apf=mix(_e148,_e149,ant);}
let _e152=apd;let _e153=ape;let anx=mix(_e152,_e153,_e17);let _e155=b_yl(amf);let anz=mix((.45f*ant)*(1f-anq),1f,_e155);let _e164=b_fe(amf,ami);let aoa=(ant*_e155)*_e164;let aob=anx.z-.5019608f;let _e171=apd.x;let _e176=ape.x;let aoc=vec2f(mix(-(anf.y)*(_e171-.5019608f),anf.x*(_e176-.5019608f),_e17),anx.y-.5019608f)*2.007874f;let aod=anl-(amh*dot(amh,anl));let aoe=aod*inverseSqrt(max(dot(aod,aod),.000000000000000000000001f));let aof=cross(amh,aoe);let aog=aof*sign(dot(aof,ano));let aoh=sqrt(max(.02f,1f-dot(aoc,aoc)));let aoi=mix(.15f,1f,smoothstep(1f,2.5f,amf/max(amq,.0001f)));let aoj=((ant*anz)*aoi)*(.32f+(.24f*smoothstep(.01f,.05f,amf)));let aok=smoothstep(0f,.002f,ami);let _e226=b_gy(ami,amg.cg);let _e229=u.bg;let aom=abs(dot(amh,normalize(_e229.xyz-amm)));let aon=mix(.18f,1f,smoothstep(.1f,.58f,aom));let aoo=mix(.32f,1f,smoothstep(.1f,.54f,aom));let aop=max(aoa,aoj)*mix(.32f,amj,aok);apg=aoc*(aop*aon);if(amo>0f){let _e257=b_ud(amp,ami);let aoq=(amo*ant)*max(_e257-aop,0f);if(_e17<1f){let _e270=b_akj(ang.xy,anm.xy,ann.xy,amk,_e226);aph=_e270*vec2f(-(anf.y),1f);}
if(_e17>0f){let _e278=aph;let _e282=b_akj(ang.zw,anm.zw,ann.zw,amk,_e226);aph=mix(_e278,_e282*vec2f(anf.x,1f),_e17);}
let _e288=apg;let _e289=aph;apg=_e288+(_e289*aoq);}
let _e294=apg.x;let _e298=apg.y;api=normalize(((amh*aoh)+(aoe*_e294))+(aog*_e298));let aor=abs(anm)+abs(ann);let aos=max(1.15f*aml.x,.00001f);let _e320=b_ep(anp/aos);let aot=(((aml.y*ant)*anz)*smoothstep(0f,.001f,aml.x))*_e320;if(aot>0f){if(_e17<1f){let _e331=b_kl(ang.xy,aos,aor.xy,_e226);apj=_e331*vec3f(1f,-(anf.y),1f);}
if(_e17>0f){let _e342=b_kl(ang.zw,aos,aor.zw,_e226);let aou=_e342*vec3f(1f,anf.x,1f);let _e348=apj;apj=mix(_e348,aou,_e17);}
let _e350=apj;apj=_e350*aot;let _e353=apf.z;let _e355=apj.x;apf.z=_e353+(.28f*_e355);let _e359=api;let _e361=apj.y;let _e364=apj.z;api=normalize(_e359-(.3f*((aoe*_e361)+(aog*_e364))));}
let _e373=u.bg;let aov=length(_e373.xyz-amm);let aow=((((1f-smoothstep(1.4f,2.35f,aov))*(1f-smoothstep(.0007f,.0016f,anp)))*smoothstep(.18f,.55f,aom))*ant)*anz;if(aow>0f){if(_e17<1f){let _e403=b_lr(ang.xy,aor.xy,anp,aok,amn,_e226);apk=_e403*vec3f(1f,-(anf.y),1f);}
if(_e17>0f){let _e414=b_lr(ang.zw,aor.zw,anp,aok,amn,_e226);let aox=_e414*vec3f(1f,anf.x,1f);let _e420=apk;apk=mix(_e420,aox,_e17);}
let aoy=smoothstep(.004f,.02f,ami);let aoz=((aow*mix(.24f,.56f,aoa))*mix(.32f,1f,aoy))*(1f-(.44f*amn));let _e439=apf.z;let _e443=apk.x;apf.z=_e439+((.42f*aoz)*_e443);let _e447=apf.w;let _e453=apk.x;apf.w=_e447+((mix(.26f,.64f,aoy)*aoz)*_e453);let _e456=api;let _e460=apk.y;let _e463=apk.z;api=normalize(_e456-((.86f*aoz)*((aoe*_e460)+(aog*_e463))));}
let _e471=apf;apl=(2f*anz)*(_e471.zw-vec2(.5019608f));let _e482=b_ep(anp*880f);let apa=((1f-_e155)*ant)*_e482;if(apa>0f){let apb=vec2f(amf*(length(amg.cb)+length(amg.cc)),abs(ank.x)+abs(ank.y));let _e499=b_amc(anf,amd.x,amf,apb,_e17);let _e500=api;api=normalize(_e500-((apa*aon)*((aoe*_e499.y)+(aog*_e499.z))));let _e511=apl.x;apl.x=_e511+(apa*(_e499.x+_e499.w));}
let _e517=api;let _e525=apf;let _e528=apl.x;let _e530=apl.y;return Bcm(_e517,((aob*aop)*aok)*aoo,mix(1f,anx.w,aop*aoo),vec4f(_e525.xy,_e528,_e530*anr));}
fn b_aqp(apn:vec3f,apo:f32,app:Bcm,apq:Bch,apr:vec2f,aps:vec3f,apt:f32,apu:f32,apv:vec4f,apw:f32)->Bcz{var aqn:vec2f=vec2(0f);var aqo:bool;let aqh=normalize(apn.yz);if(apv.z>0f){aqo=apv.y>0f;}else{aqo=false;}
let _e24=aqo;if _e24{let _e28=b_agj(aqh,apn.x,apo,apr,apv,b_dx);aqn=apv.z*_e28;}
let aqi=1f-smoothstep(.24f,.85f,max(length(apq.cb),length(apq.cc)));let aqj=mix(1f,.89f,apu*aqi)-(.12f*app.cl.z);let aqk=vec3f(1.16f,1f,.76f)*app.cl.z;let _e65=aqn.x;let aql=(aps*max(vec3(.16f),vec3(1f)+aqk))*(1f+(apv.w*_e65));let _e74=aqn.y;let aqm=(-.03f*apv.y)*_e74;let _e87=b_ey(aqh);return Bcz(app,aql,clamp(apt*aqj,.04f,1f),0f,app.ck*(1f-(.12f*apw)),aqm,1f,0f,apq.cd,_e87,abs(apq.ce)+abs(apq.cf),0f);}
fn b_aqx(aqq:f32,aqr:f32,aqs:f32)->f32{let aqw=smoothstep(0f,.1f,aqr)*(1f-smoothstep(0f,.05f,aqs));return aqq*(1f-aqw);}
fn b_arh(aqy:f32,aqz:f32,ara:f32)->f32{let are=max(ara,0f);let arf=((.5208f*exp(-1.744f*are))+((aqy*.2839f)*exp(-2.376f*are)))+((aqz*.3891f)*exp(-1.619f*are));let arg=((.754f*exp(-1.62f*are))+((aqy*.5795f)*exp(-2.34f*are)))+((aqz*.3038f)*exp(-1.44f*are));let _e46=u.bd.x;return mix(arf,arg,_e46);}
fn b_arm(ari:f32,arj:f32)->f32{return select(ari,ari+(.5f*arj),b_dv);}
fn b_arr(arn:f32,aro:f32)->f32{return arn*aro;}
fn b_aru(ars:f32)->f32{let _e8=b_eb(vec2f(ars*53f,(ars*131f)+11f));return _e8;}
fn b_asg(arv:f32,arw:f32,arx:f32,ary:f32)->f32{let asd=arw-arv;let ase=sqrt(max((ary*ary)-((.6f*asd)*asd),0f))/asd;if(ase<.001f){return smoothstep(arv,arw,arx);}
let asf=(arx-arv)/asd;let _e22=b_adx(asf+(.5f*ase));let _e26=b_adx(asf-(.5f*ase));return(_e22-_e26)/ase;}
fn b_asy(ash:f32,asi:f32,asj:f32,ask:f32,asl:vec3f,asm_:f32,asn:f32)->f32{let _e8=b_asg(asj,asj+ask,ash,asi);let asw=clamp((ash-asj)/(asj+(2f*ask)),0f,1f);let _e21=b_asg(asj+ask,asj+(2.2f*ask),ash,asi);let asx=_e8*(1f-_e21);return(((_e8*asm_)+((asl.x*asw)*_e8))+((asl.y*asx)*asm_))+(((asl.z*1f)*asx)*smoothstep(0f,.25f,asn));}
fn b_auu(asz:vec2f,ata:f32,atb:f32,atc:f32,atd:vec2f,ate:vec2f,atf:vec4f,atg:vec3f)->Bdj{var aus:f32;var aut:f32;let atp=atg.x;let atq=atf.z;let atr=atf.w;let ats=select(0f,atg.z,b_dv);let _e15=b_arm(atr,ats);let _e17=b_arh(atq,_e15,atg.y);let _e19=b_arr(atf.x,atc);let atv=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return atv;}
let atw=_e19*(1f+max(atf.y,0f));let atx=1f+(3f*ats);let aty=_e19*atx;let atz=max(atd.x,atd.y)/_e19;let aua=1f+max(atf.y,0f);let aub=vec3f((asz*atb)/vec2(aty),ata/atw);let _e71=b_ev(vec2f(dot(aub.xy,vec2f(.9f,-.7f)),aub.z*1.3f),vec2f((atd.x*1.14f)/aty,(atd.y*1.3f)/atw));let _e90=b_ev(vec2f(dot(aub.xy,vec2f(-.6f,1.1f)),aub.z*1.1f),vec2f((atd.x*1.3f)/aty,(atd.y*1.1f)/atw));let auc=vec2f(_e71,_e90);let aud=(aub+vec3f(.9f*(ate-vec2(.5f)),.45f*((ate.x+ate.y)-1f)))+(.55f*vec3f(auc.x-.5f,auc.y-.5f,.5f*(auc.x-auc.y)));let aue=vec3f(atx,atx,aua);let _e123=b_xf(aud,aue,false);let _e125=b_aru(_e123.ah);let auh=(2f*_e125)-1f;let aui=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let auj=1f+(atp*((.4f*auh)+(.75f*aui)));let auk=.2f*max(atg.y,0f);let aul=vec3f(atq,atr,ats);aus=_e123.ag;let _e158=aus;let _e163=b_asy(_e158,atz,auk+.012f,.14f,aul,auj,_e123.ai);aut=_e163;let _e168=u.bd.x;if(_e168>0f){let aum=vec2f(atd.x/aty,atd.y/_e19)*8f;let _e188=b_ev(vec2f(dot(aub.xy,vec2f(.8f,-.6f)),aub.z*aua)*8f,aum);let _e203=b_ev((vec2f(dot(aub.xy,vec2f(-.6f,.8f)),aub.z*aua)*8f)+vec2f(17.3f,29.1f),aum);let _e204=aus;let aup=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_asy(aup,atz,auk+.006f,.06f,aul,auj,_e123.ai);let _e216=aut;let _e220=u.bd.x;aut=mix(_e216,_e215,_e220);let _e222=aus;let _e226=u.bd.x;aus=mix(_e222,aup,_e226);}
let _e228=aus;let aur=clamp(_e228/max(atz,.00001f),0f,1f);let _e235=aut;let _e245=aus;return Bdj(_e235,mix(.5f,_e125,aur),_e125,select(vec3(.5f),aud+(_e123.aj/aue),b_dv),clamp(.5f+(_e245/max(atz,.15f)),.5f,1f));}
fn b_ava(auv:vec3f)->f32{let aux=floor(auv);let _e9=b_eb(aux.xy+(vec2f(37f,17f)*aux.z));let _e21=b_eb((aux.xy+(vec2f(11f,29f)*aux.z))+vec2f(53.1f,91.7f));let _e28=b_aru(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_awd(avb:vec2f,avc:f32,avd:f32,ave:f32,avf:vec2f,avg:vec4f,avh:vec3f)->vec3f{var awa:bool;var awb:bool;var awc:bool;if!(avg.x<=0f){awa=ave<=0f;}else{awa=true;}
let _e16=awa;if!(_e16){awb=avd<=ave;}else{awb=true;}
let _e22=awb;if _e22{return vec3f(.5f,0f,0f);}
let avp=.3f+(.7f*smoothstep(2.5f,20f,avd/ave));let _e41=b_ep(max(avf.x,avf.y)/(avg.x*avp));let avr=smoothstep(1f,2.5f,avd/ave)*smoothstep(0f,.002f,min(avg.x,ave));let avs=avh.z*avr;if(_e41<=0f){let _e56=b_ado(avs);return vec3f(.5f,_e56,0f);}
let avt=(avb*avd)/vec2(ave);let _e65=b_auu(avt,avc,ave,avp,avf,vec2(.5f),avg,avh);let _e69=b_arm(avg.w,avh.z);let _e71=b_arh(avg.z,_e69,avh.y);let avw=mix(.5f,_e65.df,avr*_e41);let avx=(_e65.de-_e71)*_e41;if false{awc=avh.z<=0f;}else{awc=true;}
let _e86=awc;if _e86{return vec3f(avw,0f,avx);}
let _e90=b_ava(_e65.dh);let _e91=b_adt(avs,_e90);let _e93=b_adt(avs,_e65.dg);let avz=mix(_e91,_e93,_e65.di);let _e96=b_ado(avs);return vec3f(avw,mix(_e96,avz,_e41),avx);}
fn b_awk(awe:vec3f,awf:vec3f)->vec3f{let _e4=u.ba;let awi=mix(awe,_e4.xyz,awf.z);let _e11=u.az.w;let awj=awi*(1f+(_e11*awf.y));let _e19=u.ay;return mix(awj,_e19.xyz,awf.x);}
fn b_axp(awl:f32,awm:f32,awn:vec3f,awo:f32,awp:f32,awq:f32,awr:f32,aws:f32,awt:f32,awu:f32,awv:vec2f,aww:f32,awx:vec2f,awy:f32)->Baf{var axo:Baf;let _e16=u.bh;let axn=dot(awn,_e16.xyz);let _e20=b_qq(awl,awm,awn.y,axn,awo,awp,awq,awr,aws,awt,awu,awv,aww,awx);axo=_e20;let _e24=axo.ac;let _e25=b_qv(_e24,awy);axo.ac=_e25;let _e26=axo;return _e26;}
fn b_aye(axq:Bcm,axr:f32,axs:f32,axt:f32,axu:f32,axv:f32,axw:f32)->f32{let _e12=b_sv(axq.cj,axq.cl.x,axq.cl.z,axr,axs,axt,axu,axv,axw);return _e12;}
fn b_aym(ayf:Bcz,ayg:Bcz,ayh:f32)->Bcz{let ayl=Bcm(normalize(mix(ayf.cn.ci,ayg.cn.ci,ayh)),mix(ayf.cn.cj,ayg.cn.cj,ayh),mix(ayf.cn.ck,ayg.cn.ck,ayh),mix(ayf.cn.cl,ayg.cn.cl,ayh));return Bcz(ayl,mix(ayf.co,ayg.co,ayh),mix(ayf.cp,ayg.cp,ayh),mix(ayf.cq,ayg.cq,ayh),mix(ayf.cr,ayg.cr,ayh),mix(ayf.cs,ayg.cs,ayh),mix(ayf.ct,ayg.ct,ayh),mix(ayf.cu,ayg.cu,ayh),mix(ayf.cv,ayg.cv,ayh),mix(ayf.cw,ayg.cw,ayh),mix(ayf.cx,ayg.cx,ayh),mix(ayf.cy,ayg.cy,ayh));}
fn b_bbx(ayn:Bbw,ayo:Bch,ayp:vec2f,ayq:f32)->Bcz{var bbf:f32=1f;var bbg:bool;var bbh:Bdd;var bbi:vec3f;var bbj:bool;var bbk:bool;var bbl:bool;var bbm:Bcm;var bbn:Bcz;var bbo:f32=0f;var bbp:vec2f=vec2(0f);var bbq:bool;var bbr:bool;var bbs:vec3f;var bbt:f32;var bbu:f32;var bbv:f32;var bbw:f32;let ayv=normalize(ayn.br);let ayw=ayn.bu.x;let ayx=normalize(ayn.bt.yz);let ayy=ayx*ayw;let ayz=ayo.bx;let aza=ayo.by;let azb=ayo.bz;let azc=ayo.ca;let _e19=u.ap.x;let azd=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bbg=_e35>0f;}else{bbg=false;}
let _e39=bbg;if _e39{let _e51=b_ev(vec2f(dot(ayy,vec2f(.8f,.6f)),ayn.bt.x)/vec2(azd),ayp/vec2(azd));let _e52=bbf;let _e56=u.ap.y;bbf=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_ye(ayw,max(ayn.bu.y,0f));let _e68=b_yi(_e67);let _e71=u.am;let _e75=u.av;let azh=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gj(ayw,_e81);let _e85=u.au;let azj=mix(azh,_e85.xyz,_e82);let _e88=b_yl(ayw);let _e92=u.an.x;let _e93=b_gs(_e92,_e68);let _e97=u.an.x;let azm=smoothstep(1f,2.5f,ayw/max(_e97,.0001f));let _e104=b_yq(ayw,_e68);let _e105=b_yy(ayw,_e68,_e104);let azo=_e88*_e105;let azp=max(ayn.bs.y,0f);let azq=ayq*smoothstep(1.8f,3.5f,azp/max(ayw,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let azr=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let azs=saturate(azr+_e141);let _e146=b_xk();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_adj(ayn.bt,ayw,ayn.bs,ayv,ayp,azo,_e68*_e146,ayn.bv.z,_e153,i32(_e157),_e162,ayo);bbh=_e163;let _e166=bbh.da;bbi=mix(_e166,ayn.bt,azs*.9f);let _e174=u.bg;let azt=distance(_e174.xyz,ayn.bs);if b_dv{bbj=_e88>0f;}else{bbj=false;}
let _e184=bbj;if _e184{bbk=azr>0f;}else{bbk=false;}
let _e190=bbk;if _e190{let _e196=u.ao.z;bbl=_e196>0f;}else{bbl=false;}
let _e200=bbl;if _e200{let _e203=u.bg;let azu=dot(ayv,normalize(_e203.xyz-ayn.bs));let azv=max(ayp.x,ayp.y);let _e215=u.az.y;let _e222=u.ao.z;let azw=((.03f*_e215)*azr)*_e222;let _e232=b_ep(azv/max(azw,.00000001f));let azx=(((1f-smoothstep(3f,8f,azt))*_e232)*smoothstep(.24f,.65f,azu))*azm;if(azx>0f){let _e241=bbi;let azy=normalize(_e241.yz);let _e245=bbi.x;let _e246=b_ahe(azy,_e245,ayw,ayp);if(_e246>0f){let _e250=bbi.x;let _e252=b_aic(azy,_e250,ayw,_e68,ayp,0f);let _e253=bbi;let _e258=b_ajv(_e253,azb,azc,ayv,ayz,aza,ayn.bs,_e252-_e246,vec2f(_e252,0f),ayw,_e68,ayp);let _e259=bbi;bbi=mix(_e259,_e258,azx);}
}
}
let _e262=bbh;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e285=u.an.x;let _e286=b_apm(ayn.bt,_e262,ayw,ayo,ayv,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,ayn.bs,mix(1f,azs,_e88),_e104,azo,_e285);bbm=_e286;if(_e88<1f){let _e292=bbm;let _e293=bbf;let _e298=u.am.w;let _e301=u.az;let _e302=b_aqp(ayn.bt,ayw,_e292,ayo,ayp,azj*_e293,_e298,_e82,_e301,ayq);bbn=_e302;if(_e88<=0f){let _e305=bbn;return _e305;}
}
let _e306=bbi;let bac=normalize(_e306.yz);let _e312=u.az.y;let bad=((.05f*_e312)*azr)*smoothstep(.55f,1.2f,azt);let bae=max(ayp,vec2(bad));let _e327=u.bc.x;let _e331=u.bc.y;let _e335=u.ba.w;let _e336=bbo;let _e337=b_aqx(_e331,_e335,_e336);let _e340=u.bc;let baf=vec4f(_e327,_e337,_e340.zw);let _e344=bbi.x;let _e348=u.an.x;let _e351=u.ao;let _e356=u.ba.w;let _e358=b_awd(bac,_e344,ayw,_e348,bae,baf,vec3f(_e351.xw,_e356));if b_dv{let _e368=u.az.z;bbq=_e368>0f;}else{bbq=false;}
let _e372=bbq;if _e372{let _e378=u.az.y;bbr=_e378>0f;}else{bbr=false;}
let _e382=bbr;if _e382{let _e386=u.az.z;let _e388=bbi.x;let _e391=u.az;let _e393=b_agj(bac,_e388,ayw,bae,_e391,b_dx);bbp=_e386*_e393;}
let _e397=bbm.cl.y;let _e401=u.ay.w;let bah=_e397*_e401;let _e404=bbp.x;let _e407=b_awk(azj,vec3f(bah,_e404,_e358.y));bbs=_e407;let _e410=bbm.cj;let bai=max(_e410,0f);let _e414=bbm.cj;let baj=max(-(_e414),0f);let _e418=bbs;let bak=dot(_e418,vec3f(.2126f,.7152f,.0722f));let _e425=bbs;let _e429=u.as_;let bal=(vec3(bak)-_e425)+_e429.xyz;let _e434=u.bh;let bam=smoothstep(-.45f,.65f,-(dot(ayv,_e434.xyz)));let _e443=u.bh;let ban=saturate(.5f-(.5f*dot(ayv,_e443.xyz)));let bao=ban*mix(.55f,1f,1f-smoothstep(0f,2.5f,azp));let _e460=bbs;let _e463=u.aq;let _e468=u.aq.w;let _e474=u.ar;let _e479=u.ar.w;let _e484=u.as_.w;let _e491=u.at;let _e496=u.at.w;let bap=((_e460+((_e463.xyz*_e468)*baj))+(((_e474.xyz*_e479)+(bal*_e484))*bai))+((_e491.xyz*_e496)*bao);let _e503=u.ao.x;bbt=_e503*((2f*_e358.x)-1f);let _e512=bbm.cj;let baq=smoothstep(-.18f,.14f,_e512);let bar=smoothstep(.015f,.003f,max(ayp.x,ayp.y));bbu=_e358.z;let _e526=bbu;let _e531=bbt;let bas=vec3(1f+((.1f*azm)*_e526))+(((_e531*mix(.28f,.62f,baq))*mix(1f,.45f,bar))*vec3f(.32f,.27f,.19f));let bat=1f-smoothstep(0f,.22f+ayw,azp);let _e552=bbf;let _e554=bbm.ck;let _e558=u.am.w;let _e566=u.bf.x;let _e567=b_axp(azp,ayw,ayv,_e552,baj,_e554,azq,_e558,bah,ayn.bv.x,ayy,ayn.bt.x,ayp,_e566);let bav=_e567.ad;let _e571=bbm.cl.z;let _e577=u.ap.y;let _e583=u.ap.x;let _e590=bbm.cl.w;let baw=(1f+_e571)+(((.6f*_e577)*smoothstep(0f,.02f,_e583))*_e590);let _e594=bbf;let bax=saturate((((bap*bas)*_e594)*baw)*_e567.aa)*(1f-(.28f*bav));let bay=mix(bax,_e567.ab,_e567.ac);if(_e567.ac>.001f){let baz=normalize(ayv+vec3f(0f,.48f,0f));let _e619=bbm.ci;bbm.ci=normalize(mix(_e619,baz,.52f*_e567.ac));}
let bba=max(bat,azq);let _e627=bbm.ck;let _e631=u.ap.z;bbv=_e627*(1f-(_e631*bba));let _e640=u.bc.x;let _e646=u.ba.w;let _e648=bbu;let bbb=((.018f*_e640)*_e646)*_e648;let _e653=u.az.y;let _e657=bbp.y;let bbc=azm*(((-.03f*_e653)*_e657)+bbb);let _e661=bbm;let _e665=u.am.w;let _e669=u.an.z;let _e670=b_aye(_e661,_e665,_e669,_e68,_e67,bah,bav);bbw=_e670;let _e672=bbw;bbw=mix(_e672,.95f,.85f*_e567.ac);let _e681=u.an.x;let _e682=b_fe(ayw,_e681);let _e686=u.an.x;let bbd=(_e682*smoothstep(.015f,.032f,_e686))*(1f-smoothstep(.08f,.35f,azs));let _e697=bbm;let _e698=bbw;let _e699=bbv;let _e701=bbh.dc;let _e703=bbh.db;let _e704=b_ey(ayx);let bbe=Bcz(_e697,bay,_e698,bah,_e699,bbc,_e701,bbd,_e703,_e704,abs(ayo.ce)+abs(ayo.cf),_e567.ac);if(_e88<1f){let _e714=bbn;let _e715=b_aym(_e714,bbe,_e88);return _e715;}
return bbe;}
fn b_bcf(bby:f32,bbz:vec3f,bca:vec3f)->vec2f{let bce=.22f*max(length(bbz),length(bca));let _e8=dpdx(bby);let _e9=dpdy(bby);return clamp(vec2f(_e8,_e9),vec2(-(bce)),vec2(bce));}
fn b_bcy(bcg:vec3f,bch:vec3f,bci:vec3f,bcj:vec3f,bck:f32,bcl:f32)->vec3f{let bcs=cross(bcj,bcg);let bct=cross(bcg,bci);let bcu=dot(bci,bcs);let _e11=u.bg;let bcv=abs(dot(bcg,normalize(_e11.xyz-bch)));let bcw=(bck*bcs)+(bcl*bct);let bcx=normalize(bcg-((bcw*sign(bcu))/vec3(max(abs(bcu),.0000000001f))));return normalize(mix(bcg,bcx,smoothstep(0f,.6f,bcv)));}
fn b_bgj(bcz:vec3f,bda:vec3f,bdb:vec3f,bdc:Bcm,bdd:f32,bde:f32,bdf:f32,bdg:f32,bdh:f32,bdi:vec4f,bdj:f32,bdk:vec4f,bdl:vec4f,bdm:f32,bdn:f32,bdo:vec2f,bdp:vec2f,bdq:f32)->Bdq{var bga:vec3f;var bgb:vec3f;var bgc:f32;var bgd:f32=1f;var bge:f32;var bgf:f32=0f;var bgg:f32;var bgh:vec3f;var bgi:bool;let _e20=u.bh;let bej=_e20.xyz;let _e24=u.bg;let bek=_e24.xyz-bda;let bel=length(bek);let bem=normalize(bek);let ben=1f-smoothstep(24f,36f,bel);bga=bcz;bgb=bdb;bgc=bdd;bge=bde;bgg=bdg;if(ben>0f){bgf=saturate(-2.4f*bdc.cj)*ben;let beo=dot(bdb,vec3f(.3f,.6f,.1f));let _e55=bgb;let _e60=bgc;let _e61=b_sa(_e55,bdc.cj,bdc.ck,bdc.cl.w,bdh,ben,_e60,bdl,bdm);bgb=_e61.xyz;bgc=_e61.w;let _e70=bga;let beq=(((((bdh*(1f-smoothstep(5.5f,8.5f,bel)))*smoothstep(.24f,.56f,abs(dot(_e70,bem))))*smoothstep(.008f,.095f,bdc.cj))*smoothstep(.55f,.88f,bdc.ck))*(1f-(.85f*bdn)))*ben;if(beq>.005f){let _e97=b_ol(bdi,bdj,bdk,bdc.cl.w,bdo,bdp,bdq);let bes=_e97.x*beq;if(bes>.001f){let bet=vec3f(.26f,.29f,.23f)*clamp((beo*2f)+.42f,.48f,1.25f);let _e114=bgb;bgb=mix(_e114,bet,.6f*bes);let _e118=bgg;bgg=max(_e118,bes);let _e129=bga.y;let beu=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bga;let bev=normalize(cross(beu,_e134));let _e137=bga;let bew=cross(_e137,bev);let bex=(.22f*beq)*(1f-smoothstep(2f,5f,bel));let _e147=bga;bga=normalize(_e147-(bex*((bev*_e97.y)+(bew*_e97.z))));}
}
let bey=clamp(bdl.w*smoothstep(.01f,.25f,-(bdc.cj)),0f,1f);let _e166=bgf;let bez=(_e166*smoothstep(.58f,.84f,bdd))*(1f-(.75f*bey));let _e176=bgf;let bfa=_e176*(1f-smoothstep(.58f,.8f,bdd));let _e183=bgc;let _e184=bgg;bgc=saturate(_e183+(ben*(((.14f*_e184)-(.1f*bdc.cl.z))-(.08f*bdc.cl.w))));let _e200=bgc;let _e201=bgg;bgc=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bgc;bgc=mix(_e207,.95f,saturate(.85f*bdn));let _e213=bgc;bgc=mix(_e213,.94f,bez);let _e216=bgc;bgc=mix(_e216,.55f,.65f*bfa);let _e221=bge;bge=max(_e221,.03f*bfa);let _e225=bge;let _e230=bgg;bge=_e225*(((1f-(.86f*bez))*(1f-(.82f*_e230)))*(1f-(.88f*bdn)));let _e242=bga;let _e243=bgc;let _e244=b_mg(_e242,bem,bej,_e243);bgd=mix(1f,_e244,ben);}
let _e247=bgb;let _e248=bgd;bgh=_e247*_e248;let _e251=bga;let bfb=dot(_e251,bej);let _e253=bga;let bfc=dot(_e253,bem);let bfd=1f-saturate(bfc);let _e258=bgc;let _e264=bgf;let bfe=((smoothstep(.62f,.94f,_e258)*bdc.ck)*(1f-(.85f*_e264)))*ben;let bff=(bdn*.92f)*ben;let bfg=max(bfe,bff);let _e275=bgb;let bfh=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bfi=vec3f(.18f,.24f,.06f);let bfj=mix(bfh,bfi,saturate(bdn*1.15f));let bfk=mix(.11f,.24f,bdn);let bfl=bfj*((pow(bfd,mix(4.2f,3f,bdn))*bfg)*bfk);if(min(bfb,bfc)>0f){bgi=bdf>0f;}else{bgi=false;}
let _e313=bgi;if _e313{let bfm=normalize(bej+bem);let _e316=bga;let bfn=saturate(dot(_e316,bfm));let _e319=bge;if(_e319>0f){let bfo=1f-saturate(dot(bfm,bem));let bfp=((((bfo*bfo)*bfo)*bfo)*bfo)*smoothstep(0f,.02f,bde);let _e334=bge;let bfq=mix(_e334,1f,bfp)*(1f-((ben*saturate(-3f*bdc.cj))*.7f));let _e347=bgc;let _e348=bgc;let bfr=max(.08f,_e347*_e348);let bfs=1f-((bfn*bfn)*(1f-(bfr*bfr)));let bft=bfr*bfr;let bfu=vec2f(bfb,bfc)*sqrt(vec2(bft)+((1f-bft)*vec2f(bfc*bfc,bfb*bfb)));let bfv=.5f/max(bfu.x+bfu.y,.000001f);let bfw=((bfr*bfr)*bfv)/(bfs*bfs);let _e382=bgh;bgh=mix(_e382,vec3(bfw),bfq);}
if(bfg>.001f){let _e390=b_mn(mix(.55f,.72f,bdn),bfn);let bfy=.25f/max((bfb+bfc)-(bfb*bfc),.12f);let bfz=(((pow(bfd,mix(3f,2.4f,bdn))*_e390)*bfy)*bfg)*mix(.14f,.26f,bdn);let _e409=bgh;bgh=_e409+(bfj*bfz);}
}
let _e412=bgb;let _e413=bgh;let _e414=bgc;let _e415=bge;let _e416=bga;return Bdq(_e412,_e413,_e414,_e415,bfl,_e416);}
fn b_bgo(bgk:f32,bgl:f32)->f32{return min(1f,bgk*(2.1f-(1.45f*bgl)));}
fn tree_bark(bgp:vec3f,bgq:vec4f,bgr:vec3f,bgs:vec3f,bgt:vec3f,bgu:mat4x4f,bgv:mat4x4f,bgw:mat4x4f,bgx:mat4x4f,bgy:mat4x4f)->mat4x4f{var bhx:vec3f;var bhy:bool;var bhz:bool;let bhj=vec4(0f);u=Bbq(bgu[0],bgu[1],bgu[2],bgu[3],bgv[0],bgv[1],bgv[2],bgv[3],bgw[0],bgw[1],bgw[2],bgw[3],bgx[0],bgx[1],bgx[2],bgx[3],bgy[0],bgy[1],bgy[2],bgy[3],vec4f(bgs,1f),vec4f(bgt,0f),vec4(0u),bhj,bhj,bhj,bhj,bhj,bhj,bhj);let bhk=bgq.w;let bhl=normalize(bgq.yz);let bhm=bhl*bhk;let bhn=Bbw(bgr,bgp,vec3f(bgq.x,bhl),vec4f(bhk,bgp.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bhm);let _e57=dpdy(bhm);let _e61=fwidth(bgq.x);let bho=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_xi(_e66);let _e68=b_xk();let bhp=_e67*_e68;let _e74=u.an.x;let _e78=u.bc.y;let _e82=u.an.x;let _e83=b_fe(bhk,_e82);let _e85=b_xz(bgp,bhn.bt,bhk,_e74,_e78,_e83*bhp);let _e87=b_bbx(bhn,_e85,bho,0f);let _e89=dpdx(bgp);let _e90=dpdy(bgp);let _e91=b_bcf(_e87.cs,_e89,_e90);bhx=_e87.cn.ci;if b_dv{let _e101=u.az.z;if!(_e101>0f){let _e110=u.ba.w;bhz=_e110>0f;}else{bhz=true;}
let _e114=bhz;bhy=_e114;}else{bhy=false;}
let _e116=bhy;if _e116{let _e117=bhx;let _e118=dpdx(bgp);let _e119=dpdy(bgp);let _e122=b_bcy(_e117,bgp,_e118,_e119,_e91.x,_e91.y);bhx=_e122;}
let _e123=bhx;let _e130=u.bb.x;let _e139=u.ax;let _e143=u.as_.w;let _e148=u.an.x;let _e152=u.bc.y;let _e153=b_gy(_e148,_e152);let _e155=b_bgj(_e123,bgp,_e87.co,_e87.cn,_e87.cp,_e130,0f,_e87.cq,_e87.cu,_e87.cv,_e87.cw,_e87.cx,_e139,_e143,_e87.cy,_e153,bhm,bgq.x);let bhu=max(-(_e87.cn.cj),0f);let bhv=max(dot(_e155.dp,bgt),0f);let _e168=u.ao.y;let _e169=b_bgo(bhu,bhv);let bhw=1f-(_e168*_e169);return mat4x4f(vec4f(_e155.dk,_e155.dm),vec4f(_e155.dp,_e87.cr),vec4f(_e87.ct*bhw,_e155.dn,0f,0f),bhj);}`;
