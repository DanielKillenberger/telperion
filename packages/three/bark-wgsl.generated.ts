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
fn b_akd(ajw:f32,ajx:f32,ajy:f32)->f32{let akc=mix(.15f,1f,smoothstep(1f,2.5f,ajw/max(ajx,.0001f)));return(ajy*akc)*(.32f+(.24f*smoothstep(.01f,.05f,ajw)));}
fn b_akr(ake:vec2f,akf:vec2f,akg:vec2f,akh:i32,aki:vec2f)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ako=f32(_e7.x);let akp=log2(ako)+(.25f*log2(max(dot(akf,akf)*dot(akg,akg),.000000000000000000000001f)));let _e21=b_tr(0f);let _e22=b_ty(_e21,aki,ako);let akq=max(_e22,akp);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ake,akq);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_aln(aks:vec2f,akt:vec2f)->vec4f{var alm:vec4f;let akw=vec2f(830f,510f);let _e7=b_jo(aks*akw,akt*akw);let aky=_e7.x-.5f;let akz=vec2f(1460f,215f);let ala=akt*akz;let _e21=b_jo((aks*akz)+(vec2f(.58f,.09f)*aky),ala);let _e25=b_ep(max(ala.x,ala.y));let ald=_e25*(_e21.x-.5f);let _e37=b_ep(max(akt.x*akw.x,akt.y*akw.y));let alf=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);alm=vec4f((.78f*ald)+((.72f*aky)*_e37),alf,0f);let alg=vec2f(1930f,2990f);let alh=akt*alg;let _e67=b_ep(max(alh.x,alh.y));if(_e67>0f){let alj=vec2f(.72f*aky,.85f*ald);let _e81=b_jo(((aks*alg)+alj)+vec2f(37.1f,16.3f),alh);let all_=smoothstep(.68f,.95f,_e81.x);let _e86=alm;alm=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*all_));}
let _e102=alm;return _e102;}
fn b_amk(alo:vec2f,alp:f32,alq:f32,alr:vec2f,als:f32)->vec4f{var amj:vec4f=vec4(0f);let aly=alo*alq;let _e17=b_ev(vec2f(dot(aly,vec2f(319f,248f)),alp*81f),alr*vec2f(405f,81f));let alz=_e17-.5f;if(als<1f){let _e27=b_aln(vec2f(aly.x,alp),alr);amj=_e27*vec4f(1f,-(alo.y),1f,1f);}
if(als>0f){let _e43=b_aln(vec2f(aly.y,alp)+vec2f(.031f,.113f),alr);let _e44=amj;amj=mix(_e44,_e43*vec4f(1f,alo.x,1f,1f),als);}
let amb=alp*37f;let _e57=b_eb(vec2f(floor(amb),17f));let amd=dot(alo,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ame=(fract(amb)-(.23f+(.54f*_e57)))+(.032f*amd);let _e78=amj.x;let amf=(ame*38f)+(.46f*_e78);let _e88=b_ep(alr.y*1600f);let _e91=amj.x;let amg=(smoothstep(-.32f,.84f,amd)*_e88)*smoothstep(-.5f,.1f,alz+_e91);let amh=1f-smoothstep(0f,1f,abs(amf));let ami=1f-smoothstep(0f,1f,abs(amf-.85f));let _e111=amj;return _e111+vec4f((.56f*alz)+(amg*((.39f*ami)-(.57f*amh))),0f,(amg*.18f)*(amh-ami),0f);}
fn b_aps(aml:vec3f,amm:Bdd,amn:f32,amo:Bch,amp:vec3f,amq:f32,amr:f32,ams:i32,amt:vec2f,amu:vec3f,amv:f32,amw:f32,amx:f32,amy:f32)->Bcm{var apj:vec4f=vec4(0f);var apk:vec4f=vec4(0f);var apl:vec4f=vec4(0f);var apm:vec2f;var apn:vec2f=vec2(0f);var apo:vec3f;var app:vec3f=vec3(0f);var apq:vec3f=vec3(0f);var apr:vec2f;let ann=normalize(aml.yz);let ano=amm.db;let _e17=b_ey(ann);let anq=vec2f(-(ann.y),ann.x);let anr=vec2f(dot(amo.cb,anq),dot(amo.cc,anq));let ans=vec2f(amo.bz.x,amo.ca.x);let ant=((amo.bx*ans.y)-(amo.by*ans.x))*sign((anr.x*ans.y)-(anr.y*ans.x));let anu=amo.ce;let anv=amo.cf;let anw=(amo.bx*ans.x)+(amo.by*ans.y);let anx=max(length(amo.bx),length(amo.by));let any_=smoothstep(.0005f,.002f,anx);let anz=1f-(.82f*any_);let aoa=max(length(amo.cb),length(amo.cc));let aob=1f-smoothstep(.24f,.85f,aoa);let _e80=textureDimensions(bark_atlas_b);let aoc=i32(u32(round(log2(f32(_e80.x))))+1u)-1i;if(aob<=0f){let aod=textureLoad(bark_atlas_b,vec2(0i),aoc);return Bcm(amp,0f,1f,vec4f(aod.xy,0f,0f));}
if(_e17<1f){let _e120=textureSampleGrad(bark_atlas_a,bark_repeat,ano.xy,anu.xy,anv.xy);apj=_e120;let _e126=textureSampleGrad(bark_atlas_b,bark_repeat,ano.xy,anu.xy,anv.xy);apl=_e126;}
if(_e17>0f){let _e134=textureSampleGrad(bark_atlas_a,bark_repeat,ano.zw,anu.zw,anv.zw);apk=_e134;let _e135=apl;let _e141=textureSampleGrad(bark_atlas_b,bark_repeat,ano.zw,anu.zw,anv.zw);apl=mix(_e135,_e141,_e17);}
if(aob<1f){let _e148=textureLoad(bark_atlas_b,vec2(0i),aoc);let _e149=apl;apl=mix(_e148,_e149,aob);}
let _e152=apj;let _e153=apk;let aof=mix(_e152,_e153,_e17);let _e155=b_yl(amn);let aoh=mix((.45f*aob)*(1f-any_),1f,_e155);let _e164=b_fe(amn,amy);let aoi=(aob*_e155)*_e164;let aoj=aof.z-.5019608f;let _e171=apj.x;let _e176=apk.x;let aok=vec2f(mix(-(ann.y)*(_e171-.5019608f),ann.x*(_e176-.5019608f),_e17),aof.y-.5019608f)*2.007874f;let aol=ant-(amp*dot(amp,ant));let aom=aol*inverseSqrt(max(dot(aol,aol),.000000000000000000000001f));let aon=cross(amp,aom);let aoo=aon*sign(dot(aon,anw));let aop=sqrt(max(.02f,1f-dot(aok,aok)));let aoq=smoothstep(0f,.002f,amq);let _e207=b_gy(amq,amo.cg);let _e210=u.bg;let aos=abs(dot(amp,normalize(_e210.xyz-amu)));let aot=mix(.18f,1f,smoothstep(.1f,.58f,aos));let aou=mix(.32f,1f,smoothstep(.1f,.54f,aos));let _e228=b_akd(amn,amy,aoh);let aov=max(aoi,aob*_e228)*mix(.32f,amr,aoq);apm=aok*(aov*aot);if(amw>0f){let _e240=b_ud(amx,amq);let aow=(amw*aob)*max(_e240-aov,0f);if(_e17<1f){let _e253=b_akr(ano.xy,anu.xy,anv.xy,ams,_e207);apn=_e253*vec2f(-(ann.y),1f);}
if(_e17>0f){let _e261=apn;let _e265=b_akr(ano.zw,anu.zw,anv.zw,ams,_e207);apn=mix(_e261,_e265*vec2f(ann.x,1f),_e17);}
let _e271=apm;let _e272=apn;apm=_e271+(_e272*aow);}
let _e277=apm.x;let _e281=apm.y;apo=normalize(((amp*aop)+(aom*_e277))+(aoo*_e281));let aox=abs(anu)+abs(anv);let aoy=max(1.15f*amt.x,.00001f);let _e303=b_ep(anx/aoy);let aoz=(((amt.y*aob)*aoh)*smoothstep(0f,.001f,amt.x))*_e303;if(aoz>0f){if(_e17<1f){let _e314=b_kl(ano.xy,aoy,aox.xy,_e207);app=_e314*vec3f(1f,-(ann.y),1f);}
if(_e17>0f){let _e325=b_kl(ano.zw,aoy,aox.zw,_e207);let apa=_e325*vec3f(1f,ann.x,1f);let _e331=app;app=mix(_e331,apa,_e17);}
let _e333=app;app=_e333*aoz;let _e336=apl.z;let _e338=app.x;apl.z=_e336+(.28f*_e338);let _e342=apo;let _e344=app.y;let _e347=app.z;apo=normalize(_e342-(.3f*((aom*_e344)+(aoo*_e347))));}
let _e356=u.bg;let apb=length(_e356.xyz-amu);let apc=((((1f-smoothstep(1.4f,2.35f,apb))*(1f-smoothstep(.0007f,.0016f,anx)))*smoothstep(.18f,.55f,aos))*aob)*aoh;if(apc>0f){if(_e17<1f){let _e386=b_lr(ano.xy,aox.xy,anx,aoq,amv,_e207);apq=_e386*vec3f(1f,-(ann.y),1f);}
if(_e17>0f){let _e397=b_lr(ano.zw,aox.zw,anx,aoq,amv,_e207);let apd=_e397*vec3f(1f,ann.x,1f);let _e403=apq;apq=mix(_e403,apd,_e17);}
let ape=smoothstep(.004f,.02f,amq);let apf=((apc*mix(.24f,.56f,aoi))*mix(.32f,1f,ape))*(1f-(.44f*amv));let _e422=apl.z;let _e426=apq.x;apl.z=_e422+((.42f*apf)*_e426);let _e430=apl.w;let _e436=apq.x;apl.w=_e430+((mix(.26f,.64f,ape)*apf)*_e436);let _e439=apo;let _e443=apq.y;let _e446=apq.z;apo=normalize(_e439-((.86f*apf)*((aom*_e443)+(aoo*_e446))));}
let _e454=apl;apr=(2f*aoh)*(_e454.zw-vec2(.5019608f));let _e465=b_ep(anx*880f);let apg=((1f-_e155)*aob)*_e465;if(apg>0f){let aph=vec2f(amn*(length(amo.cb)+length(amo.cc)),abs(ans.x)+abs(ans.y));let _e482=b_amk(ann,aml.x,amn,aph,_e17);let _e483=apo;apo=normalize(_e483-((apg*aot)*((aom*_e482.y)+(aoo*_e482.z))));let _e494=apr.x;apr.x=_e494+(apg*(_e482.x+_e482.w));}
let _e500=apo;let _e508=apl;let _e511=apr.x;let _e513=apr.y;return Bcm(_e500,((aoj*aov)*aoq)*aou,mix(1f,aof.w,aov*aou),vec4f(_e508.xy,_e511,_e513*anz));}
fn b_aqv(apt:vec3f,apu:f32,apv:Bcm,apw:Bch,apx:vec2f,apy:vec3f,apz:f32,aqa:f32,aqb:vec4f,aqc:f32)->Bcz{var aqt:vec2f=vec2(0f);var aqu:bool;let aqn=normalize(apt.yz);if(aqb.z>0f){aqu=aqb.y>0f;}else{aqu=false;}
let _e24=aqu;if _e24{let _e28=b_agj(aqn,apt.x,apu,apx,aqb,b_dx);aqt=aqb.z*_e28;}
let aqo=1f-smoothstep(.24f,.85f,max(length(apw.cb),length(apw.cc)));let aqp=mix(1f,.89f,aqa*aqo)-(.12f*apv.cl.z);let aqq=vec3f(1.16f,1f,.76f)*apv.cl.z;let _e65=aqt.x;let aqr=(apy*max(vec3(.16f),vec3(1f)+aqq))*(1f+(aqb.w*_e65));let _e74=aqt.y;let aqs=(-.03f*aqb.y)*_e74;let _e87=b_ey(aqn);return Bcz(apv,aqr,clamp(apz*aqp,.04f,1f),0f,apv.ck*(1f-(.12f*aqc)),aqs,1f,0f,apw.cd,_e87,abs(apw.ce)+abs(apw.cf),0f);}
fn b_ard(aqw:f32,aqx:f32,aqy:f32)->f32{let arc=smoothstep(0f,.1f,aqx)*(1f-smoothstep(0f,.05f,aqy));return aqw*(1f-arc);}
fn b_arn(are:f32,arf:f32,arg:f32)->f32{let ark=max(arg,0f);let arl=((.5208f*exp(-1.744f*ark))+((are*.2839f)*exp(-2.376f*ark)))+((arf*.3891f)*exp(-1.619f*ark));let arm=((.754f*exp(-1.62f*ark))+((are*.5795f)*exp(-2.34f*ark)))+((arf*.3038f)*exp(-1.44f*ark));let _e46=u.bd.x;return mix(arl,arm,_e46);}
fn b_ars(aro:f32,arp:f32)->f32{return select(aro,aro+(.5f*arp),b_dv);}
fn b_arx(art:f32,aru:f32)->f32{return art*aru;}
fn b_asa(ary:f32)->f32{let _e8=b_eb(vec2f(ary*53f,(ary*131f)+11f));return _e8;}
fn b_asm(asb:f32,asc:f32,asd:f32,ase:f32)->f32{let asj=asc-asb;let ask=sqrt(max((ase*ase)-((.6f*asj)*asj),0f))/asj;if(ask<.001f){return smoothstep(asb,asc,asd);}
let asl=(asd-asb)/asj;let _e22=b_adx(asl+(.5f*ask));let _e26=b_adx(asl-(.5f*ask));return(_e22-_e26)/ask;}
fn b_ate(asn:f32,aso:f32,asp:f32,asq:f32,asr:vec3f,ass:f32,ast:f32)->f32{let _e8=b_asm(asp,asp+asq,asn,aso);let atc=clamp((asn-asp)/(asp+(2f*asq)),0f,1f);let _e21=b_asm(asp+asq,asp+(2.2f*asq),asn,aso);let atd=_e8*(1f-_e21);return(((_e8*ass)+((asr.x*atc)*_e8))+((asr.y*atd)*ass))+(((asr.z*1f)*atd)*smoothstep(0f,.25f,ast));}
fn b_ava(atf:vec2f,atg:f32,ath:f32,ati:f32,atj:vec2f,atk:vec2f,atl:vec4f,atm:vec3f)->Bdj{var auy:f32;var auz:f32;let atv=atm.x;let atw=atl.z;let atx=atl.w;let aty=select(0f,atm.z,b_dv);let _e15=b_ars(atx,aty);let _e17=b_arn(atw,_e15,atm.y);let _e19=b_arx(atl.x,ati);let aub=Bdj(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aub;}
let auc=_e19*(1f+max(atl.y,0f));let aud=1f+(3f*aty);let aue=_e19*aud;let auf=max(atj.x,atj.y)/_e19;let aug=1f+max(atl.y,0f);let auh=vec3f((atf*ath)/vec2(aue),atg/auc);let _e71=b_ev(vec2f(dot(auh.xy,vec2f(.9f,-.7f)),auh.z*1.3f),vec2f((atj.x*1.14f)/aue,(atj.y*1.3f)/auc));let _e90=b_ev(vec2f(dot(auh.xy,vec2f(-.6f,1.1f)),auh.z*1.1f),vec2f((atj.x*1.3f)/aue,(atj.y*1.1f)/auc));let aui=vec2f(_e71,_e90);let auj=(auh+vec3f(.9f*(atk-vec2(.5f)),.45f*((atk.x+atk.y)-1f)))+(.55f*vec3f(aui.x-.5f,aui.y-.5f,.5f*(aui.x-aui.y)));let auk=vec3f(aud,aud,aug);let _e123=b_xf(auj,auk,false);let _e125=b_asa(_e123.ah);let aun=(2f*_e125)-1f;let auo=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let aup=1f+(atv*((.4f*aun)+(.75f*auo)));let auq=.2f*max(atm.y,0f);let aur=vec3f(atw,atx,aty);auy=_e123.ag;let _e158=auy;let _e163=b_ate(_e158,auf,auq+.012f,.14f,aur,aup,_e123.ai);auz=_e163;let _e168=u.bd.x;if(_e168>0f){let aus=vec2f(atj.x/aue,atj.y/_e19)*8f;let _e188=b_ev(vec2f(dot(auh.xy,vec2f(.8f,-.6f)),auh.z*aug)*8f,aus);let _e203=b_ev((vec2f(dot(auh.xy,vec2f(-.6f,.8f)),auh.z*aug)*8f)+vec2f(17.3f,29.1f),aus);let _e204=auy;let auv=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_ate(auv,auf,auq+.006f,.06f,aur,aup,_e123.ai);let _e216=auz;let _e220=u.bd.x;auz=mix(_e216,_e215,_e220);let _e222=auy;let _e226=u.bd.x;auy=mix(_e222,auv,_e226);}
let _e228=auy;let aux=clamp(_e228/max(auf,.00001f),0f,1f);let _e235=auz;let _e245=auy;return Bdj(_e235,mix(.5f,_e125,aux),_e125,select(vec3(.5f),auj+(_e123.aj/auk),b_dv),clamp(.5f+(_e245/max(auf,.15f)),.5f,1f));}
fn b_avg(avb:vec3f)->f32{let avd=floor(avb);let _e9=b_eb(avd.xy+(vec2f(37f,17f)*avd.z));let _e21=b_eb((avd.xy+(vec2f(11f,29f)*avd.z))+vec2f(53.1f,91.7f));let _e28=b_asa(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_awj(avh:vec2f,avi:f32,avj:f32,avk:f32,avl:vec2f,avm:vec4f,avn:vec3f)->vec3f{var awg:bool;var awh:bool;var awi:bool;if!(avm.x<=0f){awg=avk<=0f;}else{awg=true;}
let _e16=awg;if!(_e16){awh=avj<=avk;}else{awh=true;}
let _e22=awh;if _e22{return vec3f(.5f,0f,0f);}
let avv=.3f+(.7f*smoothstep(2.5f,20f,avj/avk));let _e41=b_ep(max(avl.x,avl.y)/(avm.x*avv));let avx=smoothstep(1f,2.5f,avj/avk)*smoothstep(0f,.002f,min(avm.x,avk));let avy=avn.z*avx;if(_e41<=0f){let _e56=b_ado(avy);return vec3f(.5f,_e56,0f);}
let avz=(avh*avj)/vec2(avk);let _e65=b_ava(avz,avi,avk,avv,avl,vec2(.5f),avm,avn);let _e69=b_ars(avm.w,avn.z);let _e71=b_arn(avm.z,_e69,avn.y);let awc=mix(.5f,_e65.df,avx*_e41);let awd=(_e65.de-_e71)*_e41;if false{awi=avn.z<=0f;}else{awi=true;}
let _e86=awi;if _e86{return vec3f(awc,0f,awd);}
let _e90=b_avg(_e65.dh);let _e91=b_adt(avy,_e90);let _e93=b_adt(avy,_e65.dg);let awf=mix(_e91,_e93,_e65.di);let _e96=b_ado(avy);return vec3f(awc,mix(_e96,awf,_e41),awd);}
fn b_awq(awk:vec3f,awl:vec3f)->vec3f{let _e4=u.ba;let awo=mix(awk,_e4.xyz,awl.z);let _e11=u.az.w;let awp=awo*(1f+(_e11*awl.y));let _e19=u.ay;return mix(awp,_e19.xyz,awl.x);}
fn b_axv(awr:f32,aws:f32,awt:vec3f,awu:f32,awv:f32,aww:f32,awx:f32,awy:f32,awz:f32,axa:f32,axb:vec2f,axc:f32,axd:vec2f,axe:f32)->Baf{var axu:Baf;let _e16=u.bh;let axt=dot(awt,_e16.xyz);let _e20=b_qq(awr,aws,awt.y,axt,awu,awv,aww,awx,awy,awz,axa,axb,axc,axd);axu=_e20;let _e24=axu.ac;let _e25=b_qv(_e24,axe);axu.ac=_e25;let _e26=axu;return _e26;}
fn b_ayk(axw:Bcm,axx:f32,axy:f32,axz:f32,aya:f32,ayb:f32,ayc:f32)->f32{let _e12=b_sv(axw.cj,axw.cl.x,axw.cl.z,axx,axy,axz,aya,ayb,ayc);return _e12;}
fn b_ays(ayl:Bcz,aym:Bcz,ayn:f32)->Bcz{let ayr=Bcm(normalize(mix(ayl.cn.ci,aym.cn.ci,ayn)),mix(ayl.cn.cj,aym.cn.cj,ayn),mix(ayl.cn.ck,aym.cn.ck,ayn),mix(ayl.cn.cl,aym.cn.cl,ayn));return Bcz(ayr,mix(ayl.co,aym.co,ayn),mix(ayl.cp,aym.cp,ayn),mix(ayl.cq,aym.cq,ayn),mix(ayl.cr,aym.cr,ayn),mix(ayl.cs,aym.cs,ayn),mix(ayl.ct,aym.ct,ayn),mix(ayl.cu,aym.cu,ayn),mix(ayl.cv,aym.cv,ayn),mix(ayl.cw,aym.cw,ayn),mix(ayl.cx,aym.cx,ayn),mix(ayl.cy,aym.cy,ayn));}
fn b_bcd(ayt:Bbw,ayu:Bch,ayv:vec2f,ayw:f32)->Bcz{var bbl:f32=1f;var bbm:bool;var bbn:Bdd;var bbo:vec3f;var bbp:bool;var bbq:bool;var bbr:bool;var bbs:Bcm;var bbt:Bcz;var bbu:f32=0f;var bbv:vec2f=vec2(0f);var bbw:bool;var bbx:bool;var bby:vec3f;var bbz:f32;var bca:f32;var bcb:f32;var bcc:f32;let azb=normalize(ayt.br);let azc=ayt.bu.x;let azd=normalize(ayt.bt.yz);let aze=azd*azc;let azf=ayu.bx;let azg=ayu.by;let azh=ayu.bz;let azi=ayu.ca;let _e19=u.ap.x;let azj=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bbm=_e35>0f;}else{bbm=false;}
let _e39=bbm;if _e39{let _e51=b_ev(vec2f(dot(aze,vec2f(.8f,.6f)),ayt.bt.x)/vec2(azj),ayv/vec2(azj));let _e52=bbl;let _e56=u.ap.y;bbl=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_ye(azc,max(ayt.bu.y,0f));let _e68=b_yi(_e67);let _e71=u.am;let _e75=u.av;let azn=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gj(azc,_e81);let _e85=u.au;let azp=mix(azn,_e85.xyz,_e82);let _e88=b_yl(azc);let _e92=u.an.x;let _e93=b_gs(_e92,_e68);let _e97=u.an.x;let azs=smoothstep(1f,2.5f,azc/max(_e97,.0001f));let _e104=b_yq(azc,_e68);let _e105=b_yy(azc,_e68,_e104);let azu=_e88*_e105;let azv=max(ayt.bs.y,0f);let azw=ayw*smoothstep(1.8f,3.5f,azv/max(azc,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let azx=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let azy=saturate(azx+_e141);let _e146=b_xk();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_adj(ayt.bt,azc,ayt.bs,azb,ayv,azu,_e68*_e146,ayt.bv.z,_e153,i32(_e157),_e162,ayu);bbn=_e163;let _e166=bbn.da;bbo=mix(_e166,ayt.bt,azy*.9f);let _e174=u.bg;let azz=distance(_e174.xyz,ayt.bs);if b_dv{bbp=_e88>0f;}else{bbp=false;}
let _e184=bbp;if _e184{bbq=azx>0f;}else{bbq=false;}
let _e190=bbq;if _e190{let _e196=u.ao.z;bbr=_e196>0f;}else{bbr=false;}
let _e200=bbr;if _e200{let _e203=u.bg;let baa=dot(azb,normalize(_e203.xyz-ayt.bs));let bab=max(ayv.x,ayv.y);let _e215=u.az.y;let _e222=u.ao.z;let bac=((.03f*_e215)*azx)*_e222;let _e232=b_ep(bab/max(bac,.00000001f));let bad=(((1f-smoothstep(3f,8f,azz))*_e232)*smoothstep(.24f,.65f,baa))*azs;if(bad>0f){let _e241=bbo;let bae=normalize(_e241.yz);let _e245=bbo.x;let _e246=b_ahe(bae,_e245,azc,ayv);if(_e246>0f){let _e250=bbo.x;let _e252=b_aic(bae,_e250,azc,_e68,ayv,0f);let _e253=bbo;let _e258=b_ajv(_e253,azh,azi,azb,azf,azg,ayt.bs,_e252-_e246,vec2f(_e252,0f),azc,_e68,ayv);let _e259=bbo;bbo=mix(_e259,_e258,bad);}
}
}
let _e262=bbn;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e285=u.an.x;let _e286=b_aps(ayt.bt,_e262,azc,ayu,azb,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,ayt.bs,mix(1f,azy,_e88),_e104,azu,_e285);bbs=_e286;if(_e88<1f){let _e292=bbs;let _e293=bbl;let _e298=u.am.w;let _e301=u.az;let _e302=b_aqv(ayt.bt,azc,_e292,ayu,ayv,azp*_e293,_e298,_e82,_e301,ayw);bbt=_e302;if(_e88<=0f){let _e305=bbt;return _e305;}
}
let _e306=bbo;let bai=normalize(_e306.yz);let _e312=u.az.y;let baj=((.05f*_e312)*azx)*smoothstep(.55f,1.2f,azz);let bak=max(ayv,vec2(baj));let _e327=u.bc.x;let _e331=u.bc.y;let _e335=u.ba.w;let _e336=bbu;let _e337=b_ard(_e331,_e335,_e336);let _e340=u.bc;let bal=vec4f(_e327,_e337,_e340.zw);let _e344=bbo.x;let _e348=u.an.x;let _e351=u.ao;let _e356=u.ba.w;let _e358=b_awj(bai,_e344,azc,_e348,bak,bal,vec3f(_e351.xw,_e356));if b_dv{let _e368=u.az.z;bbw=_e368>0f;}else{bbw=false;}
let _e372=bbw;if _e372{let _e378=u.az.y;bbx=_e378>0f;}else{bbx=false;}
let _e382=bbx;if _e382{let _e386=u.az.z;let _e388=bbo.x;let _e391=u.az;let _e393=b_agj(bai,_e388,azc,bak,_e391,b_dx);bbv=_e386*_e393;}
let _e397=bbs.cl.y;let _e401=u.ay.w;let ban=_e397*_e401;let _e404=bbv.x;let _e407=b_awq(azp,vec3f(ban,_e404,_e358.y));bby=_e407;let _e410=bbs.cj;let bao=max(_e410,0f);let _e414=bbs.cj;let bap=max(-(_e414),0f);let _e418=bby;let baq=dot(_e418,vec3f(.2126f,.7152f,.0722f));let _e425=bby;let _e429=u.as_;let bar=(vec3(baq)-_e425)+_e429.xyz;let _e434=u.bh;let bas=smoothstep(-.45f,.65f,-(dot(azb,_e434.xyz)));let _e443=u.bh;let bat=saturate(.5f-(.5f*dot(azb,_e443.xyz)));let bau=bat*mix(.55f,1f,1f-smoothstep(0f,2.5f,azv));let _e460=bby;let _e463=u.aq;let _e468=u.aq.w;let _e474=u.ar;let _e479=u.ar.w;let _e484=u.as_.w;let _e491=u.at;let _e496=u.at.w;let bav=((_e460+((_e463.xyz*_e468)*bap))+(((_e474.xyz*_e479)+(bar*_e484))*bao))+((_e491.xyz*_e496)*bau);let _e503=u.ao.x;bbz=_e503*((2f*_e358.x)-1f);let _e512=bbs.cj;let baw=smoothstep(-.18f,.14f,_e512);let bax=smoothstep(.015f,.003f,max(ayv.x,ayv.y));bca=_e358.z;let _e526=bca;let _e531=bbz;let bay=vec3(1f+((.1f*azs)*_e526))+(((_e531*mix(.28f,.62f,baw))*mix(1f,.45f,bax))*vec3f(.32f,.27f,.19f));let baz=1f-smoothstep(0f,.22f+azc,azv);let _e552=bbl;let _e554=bbs.ck;let _e558=u.am.w;let _e566=u.bf.x;let _e567=b_axv(azv,azc,azb,_e552,bap,_e554,azw,_e558,ban,ayt.bv.x,aze,ayt.bt.x,ayv,_e566);let bbb=_e567.ad;let _e571=bbs.cl.z;let _e577=u.ap.y;let _e583=u.ap.x;let _e590=bbs.cl.w;let bbc=(1f+_e571)+(((.6f*_e577)*smoothstep(0f,.02f,_e583))*_e590);let _e594=bbl;let bbd=saturate((((bav*bay)*_e594)*bbc)*_e567.aa)*(1f-(.28f*bbb));let bbe=mix(bbd,_e567.ab,_e567.ac);if(_e567.ac>.001f){let bbf=normalize(azb+vec3f(0f,.48f,0f));let _e619=bbs.ci;bbs.ci=normalize(mix(_e619,bbf,.52f*_e567.ac));}
let bbg=max(baz,azw);let _e627=bbs.ck;let _e631=u.ap.z;bcb=_e627*(1f-(_e631*bbg));let _e640=u.bc.x;let _e646=u.ba.w;let _e648=bca;let bbh=((.018f*_e640)*_e646)*_e648;let _e653=u.az.y;let _e657=bbv.y;let bbi=azs*(((-.03f*_e653)*_e657)+bbh);let _e661=bbs;let _e665=u.am.w;let _e669=u.an.z;let _e670=b_ayk(_e661,_e665,_e669,_e68,_e67,ban,bbb);bcc=_e670;let _e672=bcc;bcc=mix(_e672,.95f,.85f*_e567.ac);let _e681=u.an.x;let _e682=b_fe(azc,_e681);let _e686=u.an.x;let bbj=(_e682*smoothstep(.015f,.032f,_e686))*(1f-smoothstep(.08f,.35f,azy));let _e697=bbs;let _e698=bcc;let _e699=bcb;let _e701=bbn.dc;let _e703=bbn.db;let _e704=b_ey(azd);let bbk=Bcz(_e697,bbe,_e698,ban,_e699,bbi,_e701,bbj,_e703,_e704,abs(ayu.ce)+abs(ayu.cf),_e567.ac);if(_e88<1f){let _e714=bbt;let _e715=b_ays(_e714,bbk,_e88);return _e715;}
return bbk;}
fn b_bcl(bce:f32,bcf:vec3f,bcg:vec3f)->vec2f{let bck=.22f*max(length(bcf),length(bcg));let _e8=dpdx(bce);let _e9=dpdy(bce);return clamp(vec2f(_e8,_e9),vec2(-(bck)),vec2(bck));}
fn b_bde(bcm:vec3f,bcn:vec3f,bco:vec3f,bcp:vec3f,bcq:f32,bcr:f32)->vec3f{let bcy=cross(bcp,bcm);let bcz=cross(bcm,bco);let bda=dot(bco,bcy);let _e11=u.bg;let bdb=abs(dot(bcm,normalize(_e11.xyz-bcn)));let bdc=(bcq*bcy)+(bcr*bcz);let bdd=normalize(bcm-((bdc*sign(bda))/vec3(max(abs(bda),.0000000001f))));return normalize(mix(bcm,bdd,smoothstep(0f,.6f,bdb)));}
fn b_bgp(bdf:vec3f,bdg:vec3f,bdh:vec3f,bdi:Bcm,bdj:f32,bdk:f32,bdl:f32,bdm:f32,bdn:f32,bdo:vec4f,bdp:f32,bdq:vec4f,bdr:vec4f,bds:f32,bdt:f32,bdu:vec2f,bdv:vec2f,bdw:f32)->Bdq{var bgg:vec3f;var bgh:vec3f;var bgi:f32;var bgj:f32=1f;var bgk:f32;var bgl:f32=0f;var bgm:f32;var bgn:vec3f;var bgo:bool;let _e20=u.bh;let bep=_e20.xyz;let _e24=u.bg;let beq=_e24.xyz-bdg;let ber=length(beq);let bes=normalize(beq);let bet=1f-smoothstep(24f,36f,ber);bgg=bdf;bgh=bdh;bgi=bdj;bgk=bdk;bgm=bdm;if(bet>0f){bgl=saturate(-2.4f*bdi.cj)*bet;let beu=dot(bdh,vec3f(.3f,.6f,.1f));let _e55=bgh;let _e60=bgi;let _e61=b_sa(_e55,bdi.cj,bdi.ck,bdi.cl.w,bdn,bet,_e60,bdr,bds);bgh=_e61.xyz;bgi=_e61.w;let _e70=bgg;let bew=(((((bdn*(1f-smoothstep(5.5f,8.5f,ber)))*smoothstep(.24f,.56f,abs(dot(_e70,bes))))*smoothstep(.008f,.095f,bdi.cj))*smoothstep(.55f,.88f,bdi.ck))*(1f-(.85f*bdt)))*bet;if(bew>.005f){let _e97=b_ol(bdo,bdp,bdq,bdi.cl.w,bdu,bdv,bdw);let bey=_e97.x*bew;if(bey>.001f){let bez=vec3f(.26f,.29f,.23f)*clamp((beu*2f)+.42f,.48f,1.25f);let _e114=bgh;bgh=mix(_e114,bez,.6f*bey);let _e118=bgm;bgm=max(_e118,bey);let _e129=bgg.y;let bfa=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e129)>.92f);let _e134=bgg;let bfb=normalize(cross(bfa,_e134));let _e137=bgg;let bfc=cross(_e137,bfb);let bfd=(.22f*bew)*(1f-smoothstep(2f,5f,ber));let _e147=bgg;bgg=normalize(_e147-(bfd*((bfb*_e97.y)+(bfc*_e97.z))));}
}
let bfe=clamp(bdr.w*smoothstep(.01f,.25f,-(bdi.cj)),0f,1f);let _e166=bgl;let bff=(_e166*smoothstep(.58f,.84f,bdj))*(1f-(.75f*bfe));let _e176=bgl;let bfg=_e176*(1f-smoothstep(.58f,.8f,bdj));let _e183=bgi;let _e184=bgm;bgi=saturate(_e183+(bet*(((.14f*_e184)-(.1f*bdi.cl.z))-(.08f*bdi.cl.w))));let _e200=bgi;let _e201=bgm;bgi=mix(_e200,.96f,saturate(.8f*_e201));let _e207=bgi;bgi=mix(_e207,.95f,saturate(.85f*bdt));let _e213=bgi;bgi=mix(_e213,.94f,bff);let _e216=bgi;bgi=mix(_e216,.55f,.65f*bfg);let _e221=bgk;bgk=max(_e221,.03f*bfg);let _e225=bgk;let _e230=bgm;bgk=_e225*(((1f-(.86f*bff))*(1f-(.82f*_e230)))*(1f-(.88f*bdt)));let _e242=bgg;let _e243=bgi;let _e244=b_mg(_e242,bes,bep,_e243);bgj=mix(1f,_e244,bet);}
let _e247=bgh;let _e248=bgj;bgn=_e247*_e248;let _e251=bgg;let bfh=dot(_e251,bep);let _e253=bgg;let bfi=dot(_e253,bes);let bfj=1f-saturate(bfi);let _e258=bgi;let _e264=bgl;let bfk=((smoothstep(.62f,.94f,_e258)*bdi.ck)*(1f-(.85f*_e264)))*bet;let bfl=(bdt*.92f)*bet;let bfm=max(bfk,bfl);let _e275=bgh;let bfn=mix((_e275*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bfo=vec3f(.18f,.24f,.06f);let bfp=mix(bfn,bfo,saturate(bdt*1.15f));let bfq=mix(.11f,.24f,bdt);let bfr=bfp*((pow(bfj,mix(4.2f,3f,bdt))*bfm)*bfq);if(min(bfh,bfi)>0f){bgo=bdl>0f;}else{bgo=false;}
let _e313=bgo;if _e313{let bfs=normalize(bep+bes);let _e316=bgg;let bft=saturate(dot(_e316,bfs));let _e319=bgk;if(_e319>0f){let bfu=1f-saturate(dot(bfs,bes));let bfv=((((bfu*bfu)*bfu)*bfu)*bfu)*smoothstep(0f,.02f,bdk);let _e334=bgk;let bfw=mix(_e334,1f,bfv)*(1f-((bet*saturate(-3f*bdi.cj))*.7f));let _e347=bgi;let _e348=bgi;let bfx=max(.08f,_e347*_e348);let bfy=1f-((bft*bft)*(1f-(bfx*bfx)));let bfz=bfx*bfx;let bga=vec2f(bfh,bfi)*sqrt(vec2(bfz)+((1f-bfz)*vec2f(bfi*bfi,bfh*bfh)));let bgb=.5f/max(bga.x+bga.y,.000001f);let bgc=((bfx*bfx)*bgb)/(bfy*bfy);let _e382=bgn;bgn=mix(_e382,vec3(bgc),bfw);}
if(bfm>.001f){let _e390=b_mn(mix(.55f,.72f,bdt),bft);let bge=.25f/max((bfh+bfi)-(bfh*bfi),.12f);let bgf=(((pow(bfj,mix(3f,2.4f,bdt))*_e390)*bge)*bfm)*mix(.14f,.26f,bdt);let _e409=bgn;bgn=_e409+(bfp*bgf);}
}
let _e412=bgh;let _e413=bgn;let _e414=bgi;let _e415=bgk;let _e416=bgg;return Bdq(_e412,_e413,_e414,_e415,bfr,_e416);}
fn b_bgu(bgq:f32,bgr:f32)->f32{return min(1f,bgq*(2.1f-(1.45f*bgr)));}
fn tree_bark(bgv:vec3f,bgw:vec4f,bgx:vec3f,bgy:vec3f,bgz:vec3f,bha:mat4x4f,bhb:mat4x4f,bhc:mat4x4f,bhd:mat4x4f,bhe:mat4x4f)->mat4x4f{var bid:vec3f;var bie:bool;var bif:bool;let bhp=vec4(0f);u=Bbq(bha[0],bha[1],bha[2],bha[3],bhb[0],bhb[1],bhb[2],bhb[3],bhc[0],bhc[1],bhc[2],bhc[3],bhd[0],bhd[1],bhd[2],bhd[3],bhe[0],bhe[1],bhe[2],bhe[3],vec4f(bgy,1f),vec4f(bgz,0f),vec4(0u),bhp,bhp,bhp,bhp,bhp,bhp,bhp);let bhq=bgw.w;let bhr=normalize(bgw.yz);let bhs=bhr*bhq;let bht=Bbw(bgx,bgv,vec3f(bgw.x,bhr),vec4f(bhq,bgv.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bhs);let _e57=dpdy(bhs);let _e61=fwidth(bgw.x);let bhu=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_xi(_e66);let _e68=b_xk();let bhv=_e67*_e68;let _e74=u.an.x;let _e78=u.bc.y;let _e82=u.an.x;let _e83=b_fe(bhq,_e82);let _e85=b_xz(bgv,bht.bt,bhq,_e74,_e78,_e83*bhv);let _e87=b_bcd(bht,_e85,bhu,0f);let _e89=dpdx(bgv);let _e90=dpdy(bgv);let _e91=b_bcl(_e87.cs,_e89,_e90);bid=_e87.cn.ci;if b_dv{let _e101=u.az.z;if!(_e101>0f){let _e110=u.ba.w;bif=_e110>0f;}else{bif=true;}
let _e114=bif;bie=_e114;}else{bie=false;}
let _e116=bie;if _e116{let _e117=bid;let _e118=dpdx(bgv);let _e119=dpdy(bgv);let _e122=b_bde(_e117,bgv,_e118,_e119,_e91.x,_e91.y);bid=_e122;}
let _e123=bid;let _e130=u.bb.x;let _e139=u.ax;let _e143=u.as_.w;let _e148=u.an.x;let _e152=u.bc.y;let _e153=b_gy(_e148,_e152);let _e155=b_bgp(_e123,bgv,_e87.co,_e87.cn,_e87.cp,_e130,0f,_e87.cq,_e87.cu,_e87.cv,_e87.cw,_e87.cx,_e139,_e143,_e87.cy,_e153,bhs,bgw.x);let bia=max(-(_e87.cn.cj),0f);let bib=max(dot(_e155.dp,bgz),0f);let _e168=u.ao.y;let _e169=b_bgu(bia,bib);let bic=1f-(_e168*_e169);return mat4x4f(vec4f(_e155.dk,_e155.dm),vec4f(_e155.dp,_e87.cr),vec4f(_e87.ct*bic,_e155.dn,0f,0f),bhp);}`;
