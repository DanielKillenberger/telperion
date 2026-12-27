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
struct Bcg{bx:vec3f,
by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec2f,
cc:vec2f,
cd:vec4f,
ce:vec4f,
cf:vec4f,
}
struct Bcl{ch:vec3f,
ci:f32,
cj:f32,
ck:vec4f,
}
struct Bcy{cm:Bcl,
cn:vec3f,
co:f32,
cp:f32,
cq:f32,
cr:f32,
cs:f32,
ct:f32,
cu:vec4f,
cv:f32,
cw:vec4f,
cx:f32,
}
struct Bdc{cz:vec3f,
da:vec4f,
db:f32,
}
struct Bdi{dd:f32,
de:f32,
df:f32,
dg:vec3f,
dh:f32,
}
struct Bdp{dj:vec3f,
dk:vec3f,
dl:f32,
dm:f32,
dn:vec3f,
do_:vec3f,
}
const b_dq:f32=1040f;const b_dr:f32=-1048f;const b_ds:f32=.8f;const b_dt:vec3f=vec3f(.86f,1f,.46f);const b_du:bool=false;const b_dv:vec2<i32>=vec2<i32>(1i,0i);const b_dw:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bbq;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_ea(dx:vec2f)->f32{var dz:vec3f;dz=fract(vec3f(dx.x,dx.y,dx.x)*.1031f);let _e9=dz;let _e10=dz;let _e11=dz;dz=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=dz.x;let _e22=dz.y;let _e25=dz.z;return fract((_e20+_e22)*_e25);}
fn b_ef(eb:vec2f,ec:vec2<i32>)->vec2f{return vec2f(vec2<i32>(eb)+ec);}
fn b_el(eg:vec2f)->f32{let ei=floor(eg);let ej=fract(eg);let ek=(ej*ej)*(vec2(3f)-(2f*ej));let _e13=b_ef(ei,vec2<i32>(0i,0i));let _e14=b_ea(_e13);let _e18=b_ef(ei,vec2<i32>(1i,0i));let _e19=b_ea(_e18);let _e25=b_ef(ei,vec2<i32>(0i,1i));let _e26=b_ea(_e25);let _e30=b_ef(ei,vec2<i32>(1i,1i));let _e31=b_ea(_e30);return mix(mix(_e14,_e19,ek.x),mix(_e26,_e31,ek.x),ek.y);}
fn b_eo(em:f32)->f32{return 1f-smoothstep(.5f,1f,em);}
fn b_eu(ep:vec2f,eq:vec2f)->f32{let _e7=b_eo(max(eq.x,eq.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_el(ep);return .5f+((_e11-.5f)*_e7);}
fn b_ex(ev:vec2f)->f32{return smoothstep(.36f,.64f,ev.x*ev.x);}
fn b_fd(ey:f32,ez:f32)->f32{let fc=ey/max(ez,.0001f);return(smoothstep(0f,.0001f,ez)*smoothstep(1f,2.5f,fc))*(.67f+(.33f*smoothstep(2.5f,20f,fc)));}
fn b_fm(fe:f32,ff:f32,fg:f32)->f32{let fk=smoothstep(.032f,.085f,ff)*smoothstep(.08f,.28f,fe);let fl=min(.003f+((.031f+(.021f*fk))*fg),.055f);let _e19=b_fd(fe,ff);return(_e19*smoothstep(0f,.02f,ff))*fl;}
fn b_gd(fn_:f32,fo:f32,fp:f32,fq:f32,fr:f32,fs:f32)->f32{let fz=clamp((fn_-fp)/max(fq,.000001f),0f,1f);let ga=(fz*fz)*(3f-(2f*fz));if(fr>0f){let gb=clamp((max(fo,0f)-fr)/max(fs,.000001f),0f,1f);let gc=1f-((gb*gb)*(3f-(2f*gb)));return select(gc,ga*gc,fp>0f);}
return select(0f,ga,fp>0f);}
fn b_gi(ge:f32,gf:f32)->f32{return select(0f,1f-smoothstep(gf,max(2f*gf,.000001f),ge),gf>0f);}
fn b_gr(gj:f32,gk:f32)->f32{let gn=clamp(gk,0f,1f);let go=max(gj,0f);let gp=max(.0066f,.45f*go);let gq=max(.0066f*(.32f+(.75f*gn)),(.45f*go)*(.04f+(1.03f*gn)));return gq/gp;}
fn b_gv(gs:f32)->vec2f{let gu=clamp(gs*12f,.36f,1.44f);return vec2f(gu,gu*1.3333334f);}
fn b_he(gw:vec4f)->vec4f{let gz=gw.xz;let ha=gw.yw;let hb=vec2f(.3f,2.1f);let hc=.02f*sin((8.377581f*(ha+(.31f*gz)))+hb);let hd=-.015f*sin((8.377581f*(gz-(.41f*ha)))+hb);return gw+vec4f(hc.x,hd.x,hc.y,hd.y);}
fn b_hx(hf:vec2f,hg:f32,hh:f32,hi:f32)->vec4f{let _e4=b_gv(hi);let ho=hf*hh;let hp=smoothstep(.08f,.28f,hh);let _e18=b_el(vec2f(dot(ho,vec2f(.62f,-.48f)),(hg*.58f)+11.3f));let hq=_e18-.5f;let _e30=b_el(vec2f(dot(ho,vec2f(-.44f,.66f))+7.1f,hg*.52f));let hr=_e30-.5f;let hs=vec2f(.24f*hq,.22f*hr)*hp;let _e46=b_el(vec2f(dot(ho,vec2f(5.1f,3.7f)),hg*2.3f));let ht=_e46-.5f;let hu=((ho/vec2(_e4.x))+vec2(.114f*ht))+vec2(hs.x);let hv=((hg/_e4.y)+(.19f*ht))+hs.y;let hw=.32f*(.36f/_e4.x);let _e84=b_he(vec4f(hu.x,hv+(hw*ho.y),hu.y+.37f,(hv-(hw*ho.x))+.57f));return _e84;}
fn b_it(hy:vec2f,hz:f32,ia:f32,ib:f32,ic:f32)->vec4f{var is:vec4f;let _e5=b_hx(hy,hz,ia,ib);is=_e5;let ii=clamp(ic,0f,1f)*smoothstep(.035f,.12f,ia);if(ii>.001f){let ij=hy*ia;let ik=dot(ij,vec2f(3.4f,-2.6f))+(hz*1.9f);let il=dot(ij,vec2f(2.1f,3.1f))-(hz*1.35f);let im=smoothstep(.28f,.92f,sin(il)*sin((ik*.65f)+1.1f));let in=((.105f*ii)*im)*cos(ik);let io=((-.072f*ii)*im)*sin(il);let ip=dot(ij,vec2f(-2.8f,3.6f))+(hz*1.15f);let iq=smoothstep(.42f,.96f,cos(ip)*sin((hz*2.4f)-(ik*.4f)));let ir=((.068f*ii)*iq)*sin(ip);let _e74=is;is=_e74+vec4f(in+ir,io,-(in+ir),io);}
let _e80=is;return _e80;}
fn b_jm(iu:vec2f,iv:vec2f)->vec3f{let iy=floor(iu);let iz=fract(iu);let _e7=b_ef(iy,vec2<i32>(0i,0i));let _e8=b_ea(_e7);let _e12=b_ef(iy,vec2<i32>(1i,0i));let _e13=b_ea(_e12);let _e17=b_ef(iy,vec2<i32>(0i,1i));let _e18=b_ea(_e17);let _e22=b_ef(iy,vec2<i32>(1i,1i));let _e23=b_ea(_e22);let je=(iz*iz)*(vec2(3f)-(2f*iz));let jf=(6f*iz)*(vec2(1f)-iz);let jg=mix(vec2f(_e8,_e18),vec2f(_e13,_e23),je.x);let jh=mix(jg.x,jg.y,je.y);let ji=jf*vec2f(mix(_e13-_e8,_e23-_e18,je.y),jg.y-jg.x);let jj=iv*iv;let jk=vec2(1f)/(vec2(1f)+(.13461539f*jj));let jl=vec2(1f)/(vec2(1f)+(.41666666f*jj));return vec3f(.5f+(((jh-.5f)*jk.x)*jk.y),(ji*jl)*jk.yx);}
fn b_kj(jn:vec2f,jo:f32,jp:vec2f,jq:vec2f)->vec3f{var ki:vec3f;let jv=jq/vec2(jo);let jw=jv*vec2f(1.65f,.23f);let jx=jp*jw;let _e16=b_eo(.5f*max(jx.x,jx.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_jm(jn*jw,jx);ki=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let ka=jp*(2.7f*jv);let _e41=b_eo(.5f*max(ka.x,ka.y));if(_e41>0f){let _e47=b_jm(jn*(2.7f*jv),ka);let _e48=ki;ki=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let kd=jv*vec2f(13f,4f);let ke=jp*kd;let _e69=b_eo(max(ke.x,ke.y));if(_e69>0f){let kg=(jn*kd)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_jm(kg,ke);let _e80=ki;ki=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=ki;return _e93;}
fn b_lp(kk:vec2f,kl:vec2f,km:f32,kn:f32,ko:f32,kp:vec2f)->vec3f{var lo:vec3f=vec3(0f);let kw=kn*(1f-(.92f*ko));let kx=kp/vec2f(.36f,.48f);let ky=mix(vec2f(42f,290f),vec2f(225f,38f),kw)*kx;let kz=kl*ky;let _e29=b_eo(.85f*max(kz.x,kz.y));if(_e29>0f){let _e36=b_jm(kk*ky,kz);let _e42=b_eo(1.6f*max(kz.x,kz.y));let ld=_e36.x-.5f;let le=mix(ld,(.19f-abs(ld))*1.4f,.55f*_e42);let lf=mix(1f,1.35f*clamp(-(ld)*6f,-1f,1f),.45f*_e42);let _e66=lo;lo=_e66+(_e29*vec3f(le,(_e36.y*lf)*mix(.3f,.82f,kw),(_e36.z*lf)*mix(.72f,.26f,kw)));}
let lg=mix(vec2f(175f,620f),vec2f(620f,230f),kw)*kx;let lh=kl*lg;let _e96=b_eo(.95f*max(lh.x,lh.y));let li=_e96*(1f-smoothstep(.00035f,.0014f,km));if(li>0f){let _e110=b_jm((kk*lg)+vec2f(7.3f,13.1f),lh);let _e111=lo;lo=_e111+(li*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let lk=mix(vec2f(460f,1420f),vec2f(1480f,520f),kw)*kx;let ll=kl*lk;let _e140=b_eo(.95f*max(ll.x,ll.y));let lm=_e140*(1f-smoothstep(.00018f,.00072f,km));if(lm>0f){let _e154=b_jm((kk*lk)+vec2f(-19.4f,27.8f),ll);let _e155=lo;lo=_e155+(lm*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,kw),_e154.z*mix(1.2f,.48f,kw)));}
let _e174=lo;return _e174;}
fn b_me(lq:vec3f,lr:vec3f,ls:vec3f,lt:f32)->f32{let ly=saturate(dot(lq,ls));let lz=saturate(dot(lq,lr));let ma=max(0f,dot(lr,ls)-(ly*lz));let mb=(.36f*lt)*lt;let mc=1f-((.5f*mb)/(mb+.33f));let md=(.45f*mb)/(mb+.09f);return mc+((md*ma)/max(.22f,max(ly,lz)));}
fn b_ml(mf:f32,mg:f32)->f32{let mj=1f/max(mf,.18f);let mk=max(1f-(mg*mg),.0001f);return((2f+mj)*pow(mk,.5f*mj))/6.2831855f;}
fn b_nq(mm:vec2f,mn:vec2f,mo:f32,mp:vec2f)->vec3f{let mu=vec2f(11f,14f)*(mp/vec2f(.36f,.48f));let mv=max(mn.x*mu.x,mn.y*mu.y);let _e21=b_eo(mv*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let my=mm*mu;let mz=floor(my);let _e34=b_ea(mz+vec2f(89.2f,23.4f));let na=smoothstep(.68f,.82f,_e34);if(na<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_ea(mz+vec2f(17.3f,41.9f));let _e54=b_ea(mz+vec2f(53.1f,11.7f));let nd=((my-mz)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let ne=dot(nd,nd);if(ne>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let nf=sqrt(ne);let ng=atan2(nd.y,nd.x);let nh=_e49*6.2831855f;let ni=((1f+(.18f*cos((5f*ng)+nh)))+(.12f*sin((9f*ng)-nh)))+(.1f*clamp(mo,-.5f,.5f));let nj=(.16f+(.13f*_e54))*ni;let nk=max(mv*.95f,nj*.22f);let nl=1f-smoothstep(nj-nk,nj+(.4f*nk),nf);let nm=smoothstep(nj*.55f,nj*.88f,nf)*nl;let nn=nl*((.72f+(.35f*nm))+(.22f*clamp(mo,-.4f,.4f)));let no=nd/vec2(max(nf,.02f));let np=((nm*(1f-smoothstep(nj*.84f,nj+(.35f*nk),nf)))*na)*_e21;return vec3f(mix(.038f,saturate(nn)*na,_e21),no.x*np,no.y*np);}
fn b_oj(nr:vec4f,ns:f32,nt:vec4f,nu:f32,nv:vec2f,nw:vec2f,nx:f32)->vec3f{var oi:vec3f=vec3(0f);let _e16=b_el(vec2f(dot(nw,vec2f(.72f,-.54f)),(nx*.65f)+4.3f));let _e26=b_el(vec2f(dot(nw,vec2f(-.48f,.86f))+13.7f,nx*1.35f));let oh=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(oh<=.005f){return vec3(0f);}
if(ns<1f){let _e46=b_nq(nr.xy,nt.xy,nu,nv);oi=_e46;}
if(ns>0f){let _e49=oi;let _e52=b_nq(nr.zw,nt.zw,nu,nv);oi=mix(_e49,_e52,ns);}
let _e54=oi;return _e54*oh;}
fn b_qo(ok:f32,ol:f32,om:f32,on:f32,oo:f32,op:f32,oq:f32,or:f32,os:f32,ot:f32,ou:f32,ov:vec2f,ow:f32,ox:vec2f)->Baf{var ql:bool;var qm:bool;var qn:bool;let pm=clamp(ou,0f,1f);let pn=smoothstep(-.42f,.65f,-(on));let po=(smoothstep(.1f,.82f,on)*smoothstep(.45f,2.8f,ok))*os;let pp=smoothstep(.12f,.7f,om);let pq=smoothstep(.018f,.095f,ol);let pr=pq*(1f-smoothstep(.2f,(2.6f+ol)+(1.5f*pm),ok));if(pr<=0f){ql=or<=.001f;}else{ql=false;}
let _e52=ql;if _e52{qm=ok>.36f;}else{qm=false;}
let _e58=qm;if _e58{qn=po<=.01f;}else{qn=false;}
let _e64=qn;if _e64{return Baf(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let ps=vec2f(dot(ov,vec2f(.76f,-.65f)),ow)*4.4f;let _e84=b_eu(ps,ox*4.4f);let pu=vec2f(dot(ov,vec2f(-.55f,.83f))+3.7f,ow)*14f;let _e96=b_eu(pu,ox*14f);let _e113=b_eu(vec2f(dot(ov,vec2f(.82f,.57f))*12f,ow*1.15f),vec2f(ox.x*12f,ox.y*1.15f));let px=clamp(((.46f*pn)+(.86f*pp))+(.8f*pm),0f,1f);let py=((((_e84+(.24f*(_e96-.5f)))+(.34f*op))+(.32f*(1f-oq)))+(.2f*ot))+(.42f*pm);let pz=smoothstep(.32f,.78f,py);let qa=clamp((((pr*px)*os)*pz)*(((.44f+(.38f*(1f-oo)))+(.36f*pp))+(.48f*pm)),0f,.84f);let qb=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*pp),0f,1f));let qc=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,ol);let qd=clamp((((.62f*or)*(.5f+(.5f*_e113)))+((((pr*(1f-oq))*.28f)*qc)*(.55f+(.45f*pn))))+((((pq*pn)*.14f)*qc)*(1f-smoothstep(1.2f,6f,ok))),0f,.56f);let qe=(.23f+(.12f*_e84))+(.16f*pm);let qf=smoothstep(.015f,.085f,ol)*(1f-smoothstep(.01f,qe,ok));let qg=(smoothstep(.01f,.1f,ol)*(1f-smoothstep(.12f,(.85f+ol)+(.5f*pm),ok)))*saturate(((.65f+op)+(1f-oo))+(.45f*pm));let qh=clamp(max(qg,max(.76f*qf,.52f*qd)),0f,1f);let qi=vec3(1f)+((po*((.09f*smoothstep(.35f,.85f,_e84))*(1f-op)))*vec3f(1.05f,1f,.92f));let qj=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*qf);let qk=vec3(1f-(.4f*qd));return Baf((qi*qj)*qk,qb,qa,qh,qd);}
fn b_qt(qp:f32,qq:f32)->f32{return 1f-pow(1f-qp,(4f*qq)*qq);}
fn b_ry(qu:vec3f,qv:f32,qw:f32,qx:f32,qy:f32,qz:f32,ra:f32,rb:vec4f,rc:f32)->vec4f{var rw:vec3f;var rx:f32;rw=qu;rx=ra;if(qz>0f){let rm=saturate(-2.4f*qv)*qz;let rn=saturate(2.8f*qv)*qz;let ro=dot(qu,vec3f(.3f,.6f,.1f));let rp=(rm*smoothstep(.94f,.3f,qw))*qy;let rq=vec3f(.3f,.135f,.055f)*clamp((ro*3.4f)+.26f,.3f,1.45f);let _e43=rw;rw=mix(_e43,rq,.54f*rp);let rr=clamp(rb.w,0f,1f);let rs=1f-(.55f*clamp(rc,0f,1f));let rt=clamp(((rr*rp)*rs)*1.15f,0f,.92f);let _e65=rw;rw=mix(_e65,rb.xyz,rt);let _e68=rx;let _e69=rx;rx=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*rt);let _e78=rw;rw=_e78*(vec3(1f)-(rm*vec3f(.11f,.2f,.28f)));let ru=1f+(.45f*clamp(rc,0f,1f));let rv=(vec3(ro*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=rw;rw=mix(_e108,rv,clamp((.28f*ru)*rn,0f,.52f));let _e116=rx;rx=mix(_e116,clamp(.9f+(.06f*clamp(rc,0f,1f)),.9f,.97f),rn);let _e128=rw;rw=_e128*(1f+((qz*qy)*clamp(.2f*qx,-.18f,.22f)));}
let _e139=rw;let _e140=rx;return vec4f(_e139,_e140);}
fn b_st(rz:f32,sa:f32,sb:f32,sc:f32,sd:f32,se:f32,sf:f32,sg:f32,sh:f32)->f32{let sr=saturate(-1.85f*rz);let ss=sc+(sd*(((sr*(.5f+(.5f*se)))-(1.4f*rz))+(.36f*sb)));return saturate((mix(ss,sa,sf)+((.55f*sd)*sg))-(.28f*sh));}
fn b_tc(su:f32,sv:f32,sw:f32,sx:f32)->f32{let _e6=b_fm(su,sv,sw);return(1.8f*sx)*_e6;}
fn b_tf(td:f32)->f32{return smoothstep(.14f,.24f,td);}
fn b_tm(tg:f32,th:f32,ti:f32)->f32{let _e3=b_tf(ti);return(_e3*smoothstep(.025f,.065f,tg))*smoothstep(.005f,.01f,th);}
fn b_tp(tn:f32)->f32{return max(4f*tn,.005f);}
fn b_tw(tq:f32,tr:f32,ts:f32)->f32{let _e6=b_gv(tr);return log2(max(((.75f*tq)*ts)/_e6.x,1f));}
fn b_ub(tx:f32,ty:f32)->f32{return tx/max(.0066f,.45f*ty);}
fn b_ut(uc:f32,ud:f32,ue:f32,uf:f32,ug:f32,uh:f32,ui:f32)->f32{let uq=min(ug,.085f)*smoothstep(.015f,.11f,uf);let ur=smoothstep(.6f,2f,ud/max(ue,.000001f));let us=mix(1f-smoothstep(3.5f,8f,uc),ur,ui);let _e30=b_eo(ue/max(.0001f,.84f*uq));return(us*_e30)*smoothstep(.32f,.88f,uh);}
fn b_vc(uu:f32,uv:f32,uw:f32,ux:f32)->f32{return mix(uw,ux,uu/max(uu-uv,.000001f));}
fn b_vm(vd:f32,ve:f32,vf:f32,vg:f32)->f32{let vl=(vd-ve)-(vf*vg);return smoothstep(.025f,.12f+(vf*.13f),vl);}
fn b_vw(vn:f32,vo:f32,vp:f32,vq:f32)->f32{let vv=((vn*vo)*smoothstep(0f,.22f,vp))*vq;return 1f-(.72f*vv);}
fn b_wb(vx:vec3f)->vec2f{var wa:u32;let vz=bitcast<vec3<u32>>(vec3<i32>(vx));wa=(((vz.x*2654435769u)+(vz.y*2246822507u))+(vz.z*3266489909u))+1757159915u;let _e17=wa;let _e18=wa;wa=(_e17^(_e18>>16u))*2146121005u;let _e24=wa;let _e25=wa;wa=(_e24^(_e25>>15u))*2221713035u;let _e31=wa;let _e32=wa;wa=_e31^(_e32>>16u);let _e36=wa;let _e40=wa;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_we(wc:vec2f)->f32{return fract((wc.x*91.6875f)+(wc.y*13.875f));}
fn b_xd(wf:vec3f,wg:vec3f,wh:bool)->Bal{var ws:f32=4096f;var wt:f32=4096f;var wu:vec3f=vec3(0f);var wv:vec3f=vec3(0f);var ww:f32=0f;var wx:i32=-1i;var wy:i32;var wz:i32;var xa:vec3f;var xb:f32;var xc:f32;let wl=vec3<i32>(floor(wf));loop{let _e19=wx;if(_e19<=1i){}else{break;}
{wy=-1i;loop{let _e24=wy;if(_e24<=1i){}else{break;}
{wz=-1i;loop{let _e29=wz;if(_e29<=1i){}else{break;}
{let _e32=wz;let _e33=wy;let _e34=wx;let wm=vec3f(wl+vec3<i32>(_e32,_e33,_e34));xa=vec3f();xb=f32();xc=f32();if wh{let _e44=b_wb(wm);xa=vec3f(_e44,fract((_e44.x*43.6875f)+(_e44.y*71.3125f)));xb=mix(.72f,1.28f,fract((_e44.x*17.3125f)+(_e44.y*31.125f)));let _e65=b_we(_e44);xc=_e65;}else{let _e73=b_ea(wm.xy+(vec2f(37f,17f)*wm.z));let _e85=b_ea((wm.xy+(vec2f(11f,29f)*wm.z))+vec2f(53.1f,91.7f));xa=vec3f(_e73,_e85,fract((_e73*43.7f)+(_e85*71.3f)));xb=mix(.72f,1.28f,fract((_e73*17.3f)+(_e85*31.1f)));xc=fract((_e73*91.7f)+(_e85*13.9f));}
let _e111=xa;let wq=(((wm+vec3(.15f))+(.7f*_e111))-wf)*wg;let _e118=xb;let _e119=xb;let wr=dot(wq,wq)/(_e118*_e119);let _e122=ws;if(wr<_e122){let _e124=ws;wt=_e124;let _e125=wu;wv=_e125;ws=wr;wu=wq;let _e126=xc;ww=_e126;}else{let _e127=wt;if(wr<_e127){wt=wr;wv=wq;}
}
}
continuing{let _e130=wz;wz=_e130+1i;}
}
}
continuing{let _e133=wy;wy=_e133+1i;}
}
}
continuing{let _e136=wx;wx=_e136+1i;}
}
let _e138=wt;let _e140=ws;let _e145=wv;let _e146=wu;let _e152=ww;let _e154=wu.z;let _e159=wv;let _e160=wu;let _e161=wv;return Bal((.5f*(sqrt(_e138)-sqrt(_e140)))/max(length(_e145-_e146),.001f),_e152,_e154/max(wg.z,.001f),_e159,_e160-_e161);}
fn b_xg(xe:f32)->f32{return smoothstep(.012f,.032f,xe);}
fn b_xi()->f32{let _e3=u.az.z;let _e7=u.az.y;let _e15=u.az.x;let xh=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.ba.w;return 1f-smoothstep(.08f,.35f,saturate(xh+_e23));}
fn b_xv(xj:vec3f,xk:vec3f,xl:f32,xm:f32,xn:f32)->Bcg{let xt=normalize(xk.yz);let _e8=b_it(xt,xk.x,xl,xm,xn);let _e9=dpdx(xj);let _e10=dpdy(xj);let _e11=dpdx(xk);let _e12=dpdy(xk);let _e13=dpdx(xt);let _e14=dpdy(xt);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bcg(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_ya(xw:f32,xx:f32)->f32{let _e5=u.aw.x;let _e9=u.aw.y;let _e13=u.aw.z;let _e17=u.aw.w;let _e18=b_gd(xw,xx,_e5,_e9,_e13,_e17);return _e18;}
fn b_ye(yb:f32)->f32{var yd:bool;let _e4=u.an.w;let _e8=u.an.w;let _e12=u.av.w;let _e17=u.aw.x;if!(_e17>0f){let _e26=u.aw.z;yd=_e26>0f;}else{yd=true;}
let _e30=yd;return select(_e4,mix(_e8,_e12,yb),_e30);}
fn b_yh(yf:f32)->f32{return smoothstep(.004f,.015f,yf);}
fn b_ym(yi:f32,yj:f32)->f32{let _e5=u.an.x;let _e6=b_xi();let _e8=b_tm(yi,_e5,yj*_e6);return _e8;}
fn b_yn()->f32{let _e3=u.bc.x;let _e12=u.bc.z;let _e16=u.bc.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_yu(yo:f32,yp:f32,yq:f32)->f32{let _e6=u.an.x;let _e10=u.ao.z;let _e11=b_yn();let _e18=b_tc(yo,_e6,yp,_e10*(1f+(_e11*(1f-yq))));return _e18;}
fn b_ze(yv:vec4f,yw:f32,yx:i32,yy:f32)->f32{var zd:f32=0f;if(yw<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,yv.xy,yy);zd=_e11.z;}
if(yw>0f){let _e15=zd;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,yv.zw,yy);zd=mix(_e15,_e19.z,yw);}
let _e22=zd;return _e22-.5019608f;}
fn b_zx(zf:vec4f,zg:vec4f,zh:f32,zi:i32,zj:f32,zk:f32)->f32{var zu:f32;var zv:f32=0f;var zw:i32=1i;let _e7=b_ze(zf,zh,zi,zj);zu=.49803922f-_e7;loop{let _e14=zv;if(_e14<1f){}else{break;}
{let _e17=zw;let zs=min(1f,f32(_e17)*zk);let _e25=b_ze(zf-(zs*zg),zh,zi,zj);let zt=(.49803922f-zs)-_e25;if(zt<=0f){let _e29=zu;let _e30=zv;let _e31=b_vc(_e29,zt,_e30,zs);zv=_e31;break;}
zu=zt;zv=zs;}
continuing{let _e33=zw;zw=_e33+1i;}
}
let _e35=zv;return _e35;}
fn b_aar(zy:vec4f,zz:vec4f,aaa:f32,aab:i32,aac:f32,aad:f32,aae:f32)->f32{var aap:f32=0f;var aaq:i32=1i;let aam=.49803922f-aad;loop{let _e13=aaq;if(_e13<=3i){}else{break;}
{let _e16=aaq;let _e17=aaq;let aan=.075f*f32(_e16*_e17);let _e24=b_ze(zy+(aan*zz),aaa,aab,aac);let _e25=aap;let _e26=b_vm(_e24,aam,aan,aae);aap=max(_e25,_e26);}
continuing{let _e29=aaq;aaq=_e29+1i;}
}
let _e31=aap;return _e31;}
fn b_adf(aas:vec3f,aat:f32,aau:vec3f,aav:vec3f,aaw:vec2f,aax:f32,aay:f32,aaz:f32,aba:f32,abb:i32,abc:f32,abd:Bcg)->Bdc{var adc:f32=0f;var add:f32=0f;var ade:bool;let abq=abd.bx;let abr=abd.by;let abs_=normalize(aas.yz);let abt=abd.cd;let abu=abd.ce;let abv=abd.cf;let _e21=u.bg;let abw=_e21.xyz-aau;let abx=normalize(abw);let aby=dot(abx,aav);let abz=max(aaw.x,aaw.y);let aca=length(abw);let _e30=b_tm(aat,aba,aay);let _e36=b_tf(aay);let _e37=b_ut(aca,aax,abz,aat,aba,aby,_e36);let acc=(1f-(_e30*(1f-aaz)))*_e37;let _e44=b_eo(abz/max(.84f*aba,.0001f));let acd=mix(acc,_e44,_e30);if((aax*max(acc,acd))<=0f){return Bdc(aas,abt,1f);}
let ace=cross(abr,aav);let acf=cross(aav,abq);let acg=dot(abq,ace);let ach=sign(acg)/max(abs(acg),.0000000001f);let aci=vec2f(dot(abx,ace),dot(abx,acf))*((ach*aax)/max(aby,.38f));let acj=((abu*aci.x)+(abv*aci.y))*acc;let _e74=b_ex(abs_);let acl=1f-smoothstep(2.8f,4.5f,aca);let _e80=b_gv(aba);let _e90=textureDimensions(bark_atlas_a,0i);let acn=max(aaw.x/_e80.x,aaw.y/_e80.y)*f32(_e90.x);let aco=log2(max(max(1f,aax/.006f),4f*aca));let acp=log2(max(1f,2f*aca));let acq=max(mix(aco,acp,acl),log2(max(1f,acn)));let acr=mix(8f,12f,smoothstep(.012f,.042f,aax));let acs=mix(4f,acr,acl);let act=1f/acs;if(acc>0f){let _e129=b_zx(abt+(.49803922f*acj),acj,_e74,abb,acq,act);adc=_e129;}else{let _e130=b_ze(abt,_e74,abb,acq);adc=.49803922f-_e130;}
let _e132=adc;let acv=select(0f,_e132-.49803922f,acc>0f);let acw=abt-(acv*acj);let _e142=u.bh;let acx=_e142.xyz;let acy=dot(aav,acx);if(acy>0f){ade=abc>0f;}else{ade=false;}
let _e154=ade;if _e154{let acz=vec2f(dot(acx,ace),dot(acx,acf))*(ach*aax);let ada=(abu*acz.x)+(abv*acz.y);let _e165=adc;let _e166=b_aar(acw,ada,_e74,abb,acq,_e165,acy);add=_e166;}
let adb=aas-(((abd.bz*aci.x)+(abd.ca*aci.y))*(acv*acc));let _e177=add;let _e178=b_vw(abc,acd,acy,_e177);return Bdc(adb,acw,_e178);}
fn b_adk(adg:f32)->f32{let adi=1.1f*adg;if(adi<.1f){return(5f*adi)*adi;}
let adj=max(adi-1f,0f);return(adi-.05f)-((5f*adj)*adj);}
fn b_adp(adl:f32,adm:f32)->f32{return clamp(((1.1f*adl)-adm)/.1f,0f,1f);}
fn b_adt(adq:f32)->f32{let ads=clamp(adq,0f,1f);return(((ads*ads)*ads)*(1f-(.5f*ads)))+max(adq-1f,0f);}
fn b_aef(adu:f32,adv:f32,adw:f32)->f32{let aea=max(adw,.001f);if(adv<.001f){return smoothstep(-1f-aea,-1f+aea,adu)*(1f-smoothstep(1f-aea,1f+aea,adu));}
let aeb=adu+(.5f*adv);let aec=adu-(.5f*adv);let _e32=b_adt(((aeb+1f)+aea)/(2f*aea));let _e39=b_adt(((aec+1f)+aea)/(2f*aea));let aed=_e32-_e39;let _e47=b_adt(((aeb-1f)+aea)/(2f*aea));let _e54=b_adt(((aec-1f)+aea)/(2f*aea));let aee=_e47-_e54;return((2f*aea)*(aed-aee))/adv;}
fn b_agf(aeg:vec2f,aeh:f32,aei:f32,aej:vec2f,aek:vec4f,ael:vec2<i32>)->vec2f{var agb:vec2f=vec2(1f);var agc:i32;var agd:i32;var age:i32;let aes=.5f*aek.y;let aet=.06f*aek.y;let aeu=aes/.8f;let aev=max(1f/max(aek.x,.001f),aet/.3f);let _e24=b_adk(.8f);let aex=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(aet/aev);let aey=vec2(1f-exp(-(aex)));let _e48=b_eo(max(aej.x/min(.5f*aei,aek.y),aej.y/aev));if(_e48<=0f){return aey;}
let afa=vec3f((aeg*aei)/vec2(aeu),aeh/aev);let afb=vec3<i32>(floor(afa));let afc=vec2f(-(aeg.y),aeg.x);let afd=min(i32(ceil(((.5f*aej.x)/aeu)+.8f)),ael.x);let afe=fract(afa.z);let aff=(((.5f*aej.y)/aev)+.15f)+((1.15f*aet)/aev);let afg=vec2<i32>(max(i32(ceil((afe-aff)-.5f)),-(ael.y)),min(i32(floor((afe+aff)-.5f)),ael.y));if(afg.x>afg.y){return aey*(1f-_e48);}
let afh=aei/aeu;agc=-(afd);loop{let _e112=agc;if(_e112<=afd){}else{break;}
{agd=-(afd);loop{let _e116=agd;if(_e116<=afd){}else{break;}
{let _e119=agd;let _e120=agc;let afi=vec2f(afb.xy+vec2<i32>(_e119,_e120));if(abs(length(afi+vec2(.5f))-afh)>1.5f){continue;}
age=afg.x;loop{let _e134=age;if(_e134<=afg.y){}else{break;}
{let _e138=age;let afj=vec3f(afi,f32(afb.z+_e138));let _e153=b_ea((afj.xy+(vec2f(29f,13f)*afj.z))+vec2f(3.1f,47.9f));let _e165=b_ea((afj.xy+(vec2f(17f,37f)*afj.z))+vec2f(71.3f,23.7f));let _e173=b_adp(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let afn=afj+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let afo=(afn-afa)*vec3f(aeu,aeu,aev);let afp=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let afq=dot(afo.xy,aeg)/(aes*afp);let afr=sqrt(max(1f-(afq*afq),0f));if(afr<=0f){continue;}
let afs=(aes*afp)*afr;let aft=(aet*afp)*afr;let afu=dot(afo.xy,afc)/afs;let afv=afo.z/aft;let afw=aej.x/afs;let afx=smoothstep(.58f,1f,abs(afu));let afy=1f+(((.21f-afx)*.7f)*(1f-smoothstep(.1f,.7f,afw)));let _e242=b_aef(afu,afw,.065f);let _e248=b_aef(afv/afy,aej.y/(aft*afy),.15f);let afz=_e242*_e248;let _e251=b_aef(afu,afw,.38f);let _e255=b_aef(afv,aej.y/aft,1f);let aga=_e251*_e255;let _e257=agb;agb=_e257*(vec2(1f)-(vec2f(afz,aga)*_e173));}
continuing{let _e265=age;age=_e265+1i;}
}
}
continuing{let _e268=agd;agd=_e268+1i;}
}
}
continuing{let _e271=agc;agc=_e271+1i;}
}
let _e273=agb;return mix(aey,vec2(1f)-_e273,_e48);}
fn b_agp(agg:vec2f,agh:f32,agi:f32,agj:vec2f)->f32{let _e6=u.az;let _e8=b_agf(agg,agh,agi,agj,_e6,b_dv);let ago=_e8.y;let _e13=u.az.y;let _e19=u.az.z;return((.03f*_e13)*_e19)*ago;}
fn b_aha(agq:vec2f,agr:f32,ags:f32,agt:vec2f)->f32{var agy:bool;var agz:bool;if false{let _e10=u.az.z;agy=_e10<=0f;}else{agy=true;}
let _e14=agy;if!(_e14){let _e21=u.az.y;agz=_e21<=0f;}else{agz=true;}
let _e25=agz;if _e25{return 0f;}
let _e27=b_agp(agq,agr,ags,agt);return _e27;}
fn b_ahf(ahb:f32,ahc:f32)->f32{let _e5=u.an.x;let _e6=b_fm(ahb,_e5,ahc);let _e7=b_yn();return _e6*(1f+_e7);}
fn b_ahy(ahg:vec2f,ahh:f32,ahi:f32,ahj:f32,ahk:vec2f,ahl:f32)->f32{let _e9=u.an.x;let _e10=b_gv(_e9);let _e14=u.an.x;let _e15=b_hx(ahg,ahh,ahi,_e14);let _e16=b_ahf(ahi,ahj);let _e26=textureDimensions(bark_atlas_a,0i);let ahv=max(ahk.x/_e10.x,ahk.y/_e10.y)*f32(_e26.x);let ahw=log2(max(max(1f,_e16/.006f),ahv));let _e36=b_ex(ahg);let _e40=u.bi.x;let _e42=b_ze(_e15,_e36,i32(_e40),ahw);return(_e16*_e42)-ahl;}
fn b_ajr(ahz:vec3f,aia:vec3f,aib:vec3f,aic:vec3f,aid:vec3f,aie:vec3f,aif:vec3f,aig:f32,aih:vec2f,aii:f32,aij:f32,aik:vec2f)->vec3f{var ajo:bool;var ajp:f32;var ajq:u32=0u;let _e14=u.bg;let aix=normalize(_e14.xyz-aif);let aiy=dot(aic,aix);let aiz=aix-(aic*aiy);let aja=length(aiz);if!(aja<.0001f){ajo=aiy<=0f;}else{ajo=true;}
let _e30=ajo;if _e30{return ahz;}
let ajb=cross(aie,aic);let ajc=cross(aic,aid);let ajd=dot(aid,ajb);let aje=sign(ajd)/max(abs(ajd),.0000000001f);let ajf=aiz/vec3(aja);let ajg=vec2f(dot(ajf,ajb),dot(ajf,ajc))*aje;let ajh=max((aih.x+aih.y)-aig,0f);let _e54=u.ao.z;ajp=((_e54*ajh)*aja)/max(aiy,.3f);loop{let _e63=ajq;if(_e63<2u){}else{break;}
{let _e66=ajp;let aji=ajg*_e66;let ajj=(ahz-(aji.x*aia))-(aji.y*aib);let ajk=normalize(ajj.yz);let _e78=b_aha(ajk,ajj.x,aii,aik);let _e79=b_ahy(ajk,ajj.x,aii,aij,aik,_e78);let ajm=max((aih.x+aih.y)-_e79,0f);let _e86=ajp;let _e90=u.ao.z;ajp=mix(_e86,((_e90*ajm)*aja)/max(aiy,.3f),.5f);}
continuing{let _e98=ajq;ajq=_e98+1u;}
}
let _e101=ajp;let ajn=ajg*_e101;return(ahz-(ajn.x*aia))-(ajn.y*aib);}
fn b_akf(ajs:vec2f,ajt:vec2f,aju:vec2f,ajv:i32,ajw:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let akc=f32(_e7.x);let akd=log2(akc)+(.25f*log2(max(dot(ajt,ajt)*dot(aju,aju),.000000000000000000000001f)));let _e21=b_tp(0f);let _e22=b_tw(_e21,ajw,akc);let ake=max(_e22,akd);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ajs,ake);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_alb(akg:vec2f,akh:vec2f)->vec4f{var ala:vec4f;let akk=vec2f(830f,510f);let _e7=b_jm(akg*akk,akh*akk);let akm=_e7.x-.5f;let akn=vec2f(1460f,215f);let ako=akh*akn;let _e21=b_jm((akg*akn)+(vec2f(.58f,.09f)*akm),ako);let _e25=b_eo(max(ako.x,ako.y));let akr=_e25*(_e21.x-.5f);let _e37=b_eo(max(akh.x*akk.x,akh.y*akk.y));let akt=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);ala=vec4f((.78f*akr)+((.72f*akm)*_e37),akt,0f);let aku=vec2f(1930f,2990f);let akv=akh*aku;let _e67=b_eo(max(akv.x,akv.y));if(_e67>0f){let akx=vec2f(.72f*akm,.85f*akr);let _e81=b_jm(((akg*aku)+akx)+vec2f(37.1f,16.3f),akv);let akz=smoothstep(.68f,.95f,_e81.x);let _e86=ala;ala=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*akz));}
let _e102=ala;return _e102;}
fn b_aly(alc:vec2f,ald:f32,ale:f32,alf:vec2f,alg:f32)->vec4f{var alx:vec4f=vec4(0f);let alm=alc*ale;let _e17=b_eu(vec2f(dot(alm,vec2f(319f,248f)),ald*81f),alf*vec2f(405f,81f));let aln=_e17-.5f;if(alg<1f){let _e27=b_alb(vec2f(alm.x,ald),alf);alx=_e27*vec4f(1f,-(alc.y),1f,1f);}
if(alg>0f){let _e43=b_alb(vec2f(alm.y,ald)+vec2f(.031f,.113f),alf);let _e44=alx;alx=mix(_e44,_e43*vec4f(1f,alc.x,1f,1f),alg);}
let alp=ald*37f;let _e57=b_ea(vec2f(floor(alp),17f));let alr=dot(alc,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let als=(fract(alp)-(.23f+(.54f*_e57)))+(.032f*alr);let _e78=alx.x;let alt=(als*38f)+(.46f*_e78);let _e88=b_eo(alf.y*1600f);let _e91=alx.x;let alu=(smoothstep(-.32f,.84f,alr)*_e88)*smoothstep(-.5f,.1f,aln+_e91);let alv=1f-smoothstep(0f,1f,abs(alt));let alw=1f-smoothstep(0f,1f,abs(alt-.85f));let _e111=alx;return _e111+vec4f((.56f*aln)+(alu*((.39f*alw)-(.57f*alv))),0f,(alu*.18f)*(alv-alw),0f);}
fn b_apf(alz:vec3f,ama:Bdc,amb:f32,amc:Bcg,amd:vec3f,ame:f32,amf:f32,amg:i32,amh:vec2f,ami:vec3f,amj:f32,amk:f32,aml:f32)->Bcl{var aow:vec4f=vec4(0f);var aox:vec4f=vec4(0f);var aoy:vec4f=vec4(0f);var aoz:vec2f;var apa:vec2f=vec2(0f);var apb:vec3f;var apc:vec3f=vec3(0f);var apd:vec3f=vec3(0f);var ape:vec2f;let amz=normalize(alz.yz);let ana=ama.da;let _e16=b_ex(amz);let anc=vec2f(-(amz.y),amz.x);let and=vec2f(dot(amc.cb,anc),dot(amc.cc,anc));let ane=vec2f(amc.bz.x,amc.ca.x);let anf=((amc.bx*ane.y)-(amc.by*ane.x))*sign((and.x*ane.y)-(and.y*ane.x));let ang=amc.ce;let anh=amc.cf;let ani=(amc.bx*ane.x)+(amc.by*ane.y);let anj=max(length(amc.bx),length(amc.by));let ank=smoothstep(.0005f,.002f,anj);let anl=1f-(.82f*ank);let anm=max(length(amc.cb),length(amc.cc));let ann=1f-smoothstep(.24f,.85f,anm);let _e79=textureDimensions(bark_atlas_b);let ano=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(ann<=0f){let anp=textureLoad(bark_atlas_b,vec2(0i),ano);return Bcl(amd,0f,1f,vec4f(anp.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,ana.xy,ang.xy,anh.xy);aow=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,ana.xy,ang.xy,anh.xy);aoy=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,ana.zw,ang.zw,anh.zw);aox=_e133;let _e134=aoy;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,ana.zw,ang.zw,anh.zw);aoy=mix(_e134,_e140,_e16);}
if(ann<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),ano);let _e148=aoy;aoy=mix(_e147,_e148,ann);}
let _e151=aow;let _e152=aox;let anr=mix(_e151,_e152,_e16);let _e154=b_yh(amb);let ant=mix((.45f*ann)*(1f-ank),1f,_e154);let _e163=b_fd(amb,ame);let anu=(ann*_e154)*_e163;let anv=anr.z-.5019608f;let _e170=aow.x;let _e175=aox.x;let anw=vec2f(mix(-(amz.y)*(_e170-.5019608f),amz.x*(_e175-.5019608f),_e16),anr.y-.5019608f)*2.007874f;let anx=anf-(amd*dot(amd,anf));let any_=anx*inverseSqrt(max(dot(anx,anx),.000000000000000000000001f));let anz=cross(amd,any_);let aoa=anz*sign(dot(anz,ani));let aob=sqrt(max(.02f,1f-dot(anw,anw)));let aoc=(ann*ant)*(.32f+(.24f*smoothstep(.01f,.05f,amb)));let aod=smoothstep(0f,.002f,ame);let _e216=u.bg;let aoe=abs(dot(amd,normalize(_e216.xyz-ami)));let aof=mix(.18f,1f,smoothstep(.1f,.58f,aoe));let aog=mix(.32f,1f,smoothstep(.1f,.54f,aoe));let aoh=max(anu,aoc)*mix(.32f,amf,aod);aoz=anw*(aoh*aof);if(amk>0f){let _e244=b_ub(aml,ame);let aoi=(amk*ann)*max(_e244-aoh,0f);if(_e16<1f){let _e257=b_akf(ana.xy,ang.xy,anh.xy,amg,ame);apa=_e257*vec2f(-(amz.y),1f);}
if(_e16>0f){let _e265=apa;let _e269=b_akf(ana.zw,ang.zw,anh.zw,amg,ame);apa=mix(_e265,_e269*vec2f(amz.x,1f),_e16);}
let _e275=aoz;let _e276=apa;aoz=_e275+(_e276*aoi);}
let _e281=aoz.x;let _e285=aoz.y;apb=normalize(((amd*aob)+(any_*_e281))+(aoa*_e285));let _e290=b_gv(ame);let aok=abs(ang)+abs(anh);let aol=max(1.15f*amh.x,.00001f);let _e308=b_eo(anj/aol);let aom=(((amh.y*ann)*ant)*smoothstep(0f,.001f,amh.x))*_e308;if(aom>0f){if(_e16<1f){let _e319=b_kj(ana.xy,aol,aok.xy,_e290);apc=_e319*vec3f(1f,-(amz.y),1f);}
if(_e16>0f){let _e330=b_kj(ana.zw,aol,aok.zw,_e290);let aon=_e330*vec3f(1f,amz.x,1f);let _e336=apc;apc=mix(_e336,aon,_e16);}
let _e338=apc;apc=_e338*aom;let _e341=aoy.z;let _e343=apc.x;aoy.z=_e341+(.28f*_e343);let _e347=apb;let _e349=apc.y;let _e352=apc.z;apb=normalize(_e347-(.3f*((any_*_e349)+(aoa*_e352))));}
let _e361=u.bg;let aoo=length(_e361.xyz-ami);let aop=((((1f-smoothstep(1.4f,2.35f,aoo))*(1f-smoothstep(.0007f,.0016f,anj)))*smoothstep(.18f,.55f,aoe))*ann)*ant;if(aop>0f){if(_e16<1f){let _e391=b_lp(ana.xy,aok.xy,anj,aod,amj,_e290);apd=_e391*vec3f(1f,-(amz.y),1f);}
if(_e16>0f){let _e402=b_lp(ana.zw,aok.zw,anj,aod,amj,_e290);let aoq=_e402*vec3f(1f,amz.x,1f);let _e408=apd;apd=mix(_e408,aoq,_e16);}
let aor=smoothstep(.004f,.02f,ame);let aos=((aop*mix(.24f,.56f,anu))*mix(.32f,1f,aor))*(1f-(.44f*amj));let _e427=aoy.z;let _e431=apd.x;aoy.z=_e427+((.42f*aos)*_e431);let _e435=aoy.w;let _e441=apd.x;aoy.w=_e435+((mix(.26f,.64f,aor)*aos)*_e441);let _e444=apb;let _e448=apd.y;let _e451=apd.z;apb=normalize(_e444-((.86f*aos)*((any_*_e448)+(aoa*_e451))));}
let _e459=aoy;ape=(2f*ant)*(_e459.zw-vec2(.5019608f));let _e470=b_eo(anj*880f);let aot=((1f-_e154)*ann)*_e470;if(aot>0f){let aou=vec2f(amb*(length(amc.cb)+length(amc.cc)),abs(ane.x)+abs(ane.y));let _e487=b_aly(amz,alz.x,amb,aou,_e16);let _e488=apb;apb=normalize(_e488-((aot*aof)*((any_*_e487.y)+(aoa*_e487.z))));let _e499=ape.x;ape.x=_e499+(aot*(_e487.x+_e487.w));}
let _e505=apb;let _e513=aoy;let _e516=ape.x;let _e518=ape.y;return Bcl(_e505,((anv*aoh)*aod)*aog,mix(1f,anr.w,aoh*aog),vec4f(_e513.xy,_e516,_e518*anl));}
fn b_aqi(apg:vec3f,aph:f32,api:Bcl,apj:Bcg,apk:vec2f,apl:vec3f,apm:f32,apn:f32,apo:vec4f,app:f32)->Bcy{var aqg:vec2f=vec2(0f);var aqh:bool;let aqa=normalize(apg.yz);if(apo.z>0f){aqh=apo.y>0f;}else{aqh=false;}
let _e24=aqh;if _e24{let _e28=b_agf(aqa,apg.x,aph,apk,apo,b_dw);aqg=apo.z*_e28;}
let aqb=1f-smoothstep(.24f,.85f,max(length(apj.cb),length(apj.cc)));let aqc=mix(1f,.89f,apn*aqb)-(.12f*api.ck.z);let aqd=vec3f(1.16f,1f,.76f)*api.ck.z;let _e65=aqg.x;let aqe=(apl*max(vec3(.16f),vec3(1f)+aqd))*(1f+(apo.w*_e65));let _e74=aqg.y;let aqf=(-.03f*apo.y)*_e74;let _e87=b_ex(aqa);return Bcy(api,aqe,clamp(apm*aqc,.04f,1f),0f,api.cj*(1f-(.12f*app)),aqf,1f,0f,apj.cd,_e87,abs(apj.ce)+abs(apj.cf),0f);}
fn b_aqs(aqj:f32,aqk:f32,aql:f32)->f32{let aqp=max(aql,0f);let aqq=((.5208f*exp(-1.744f*aqp))+((aqj*.2839f)*exp(-2.376f*aqp)))+((aqk*.3891f)*exp(-1.619f*aqp));let aqr=((.754f*exp(-1.64f*aqp))+((aqj*.5795f)*exp(-2.4f*aqp)))+((aqk*.3038f)*exp(-1.44f*aqp));let _e46=u.bd.x;return mix(aqq,aqr,_e46);}
fn b_aqx(aqt:f32,aqu:f32)->f32{return select(aqt,aqt+(.5f*aqu),b_du);}
fn b_arc(aqy:f32,aqz:f32)->f32{return aqy*aqz;}
fn b_arf(ard:f32)->f32{let _e8=b_ea(vec2f(ard*53f,(ard*131f)+11f));return _e8;}
fn b_arr(arg:f32,arh:f32,ari:f32,arj:f32)->f32{let aro=arh-arg;let arp=sqrt(max((arj*arj)-((.6f*aro)*aro),0f))/aro;if(arp<.001f){return smoothstep(arg,arh,ari);}
let arq=(ari-arg)/aro;let _e22=b_adt(arq+(.5f*arp));let _e26=b_adt(arq-(.5f*arp));return(_e22-_e26)/arp;}
fn b_asj(ars:f32,art:f32,aru:f32,arv:f32,arw:vec3f,arx:f32,ary:f32)->f32{let _e8=b_arr(aru,aru+arv,ars,art);let ash=clamp((ars-aru)/(aru+(2f*arv)),0f,1f);let _e21=b_arr(aru+arv,aru+(2.2f*arv),ars,art);let asi=_e8*(1f-_e21);return(((_e8*arx)+((arw.x*ash)*_e8))+((arw.y*asi)*arx))+(((arw.z*1f)*asi)*smoothstep(0f,.25f,ary));}
fn b_auf(ask:vec2f,asl:f32,asm_:f32,asn:f32,aso:vec2f,asp:vec2f,asq:vec4f,asr:vec3f)->Bdi{var aud:f32;var aue:f32;let ata=asr.x;let atb=asq.z;let atc=asq.w;let atd=select(0f,asr.z,b_du);let _e15=b_aqx(atc,atd);let _e17=b_aqs(atb,_e15,asr.y);let _e19=b_arc(asq.x,asn);let atg=Bdi(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return atg;}
let ath=_e19*(1f+max(asq.y,0f));let ati=1f+(3f*atd);let atj=_e19*ati;let atk=max(aso.x,aso.y)/_e19;let atl=1f+max(asq.y,0f);let atm=vec3f((ask*asm_)/vec2(atj),asl/ath);let _e71=b_eu(vec2f(dot(atm.xy,vec2f(.9f,-.7f)),atm.z*1.3f),vec2f((aso.x*1.14f)/atj,(aso.y*1.3f)/ath));let _e90=b_eu(vec2f(dot(atm.xy,vec2f(-.6f,1.1f)),atm.z*1.1f),vec2f((aso.x*1.3f)/atj,(aso.y*1.1f)/ath));let atn=vec2f(_e71,_e90);let ato=(atm+vec3f(.9f*(asp-vec2(.5f)),.45f*((asp.x+asp.y)-1f)))+(.55f*vec3f(atn.x-.5f,atn.y-.5f,.5f*(atn.x-atn.y)));let atp=vec3f(ati,ati,atl);let _e123=b_xd(ato,atp,false);let _e125=b_arf(_e123.ah);let ats=(2f*_e125)-1f;let att=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.ai,-1f,1f);let atu=1f+(ata*((.4f*ats)+(.75f*att)));let atv=.2f*max(asr.y,0f);let atw=vec3f(atb,atc,atd);aud=_e123.ag;let _e158=aud;let _e163=b_asj(_e158,atk,atv+.012f,.14f,atw,atu,_e123.ai);aue=_e163;let _e168=u.bd.x;if(_e168>0f){let atx=vec2f(aso.x/atj,aso.y/_e19)*8f;let _e188=b_eu(vec2f(dot(atm.xy,vec2f(.8f,-.6f)),atm.z*atl)*8f,atx);let _e203=b_eu((vec2f(dot(atm.xy,vec2f(-.6f,.8f)),atm.z*atl)*8f)+vec2f(17.3f,29.1f),atx);let _e204=aud;let aua=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_asj(aua,atk,atv+.006f,.06f,atw,atu,_e123.ai);let _e216=aue;let _e220=u.bd.x;aue=mix(_e216,_e215,_e220);let _e222=aud;let _e226=u.bd.x;aud=mix(_e222,aua,_e226);}
let _e228=aud;let auc=clamp(_e228/max(atk,.00001f),0f,1f);let _e235=aue;let _e245=aud;return Bdi(_e235,mix(.5f,_e125,auc),_e125,select(vec3(.5f),ato+(_e123.aj/atp),b_du),clamp(.5f+(_e245/max(atk,.15f)),.5f,1f));}
fn b_aul(aug:vec3f)->f32{let aui=floor(aug);let _e9=b_ea(aui.xy+(vec2f(37f,17f)*aui.z));let _e21=b_ea((aui.xy+(vec2f(11f,29f)*aui.z))+vec2f(53.1f,91.7f));let _e28=b_arf(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_avo(aum:vec2f,aun:f32,auo:f32,aup:f32,auq:vec2f,aur:vec4f,aus:vec3f)->vec3f{var avl:bool;var avm:bool;var avn:bool;if!(aur.x<=0f){avl=aup<=0f;}else{avl=true;}
let _e16=avl;if!(_e16){avm=auo<=aup;}else{avm=true;}
let _e22=avm;if _e22{return vec3f(.5f,0f,0f);}
let ava=.3f+(.7f*smoothstep(2.5f,20f,auo/aup));let _e41=b_eo(max(auq.x,auq.y)/(aur.x*ava));let avc=smoothstep(1f,2.5f,auo/aup)*smoothstep(0f,.002f,min(aur.x,aup));let avd=aus.z*avc;if(_e41<=0f){let _e56=b_adk(avd);return vec3f(.5f,_e56,0f);}
let ave=(aum*auo)/vec2(aup);let _e65=b_auf(ave,aun,aup,ava,auq,vec2(.5f),aur,aus);let _e69=b_aqx(aur.w,aus.z);let _e71=b_aqs(aur.z,_e69,aus.y);let avh=mix(.5f,_e65.de,avc*_e41);let avi=(_e65.dd-_e71)*_e41;if false{avn=aus.z<=0f;}else{avn=true;}
let _e86=avn;if _e86{return vec3f(avh,0f,avi);}
let _e90=b_aul(_e65.dg);let _e91=b_adp(avd,_e90);let _e93=b_adp(avd,_e65.df);let avk=mix(_e91,_e93,_e65.dh);let _e96=b_adk(avd);return vec3f(avh,mix(_e96,avk,_e41),avi);}
fn b_avv(avp:vec3f,avq:vec3f)->vec3f{let _e4=u.ba;let avt=mix(avp,_e4.xyz,avq.z);let _e11=u.az.w;let avu=avt*(1f+(_e11*avq.y));let _e19=u.ay;return mix(avu,_e19.xyz,avq.x);}
fn b_axa(avw:f32,avx:f32,avy:vec3f,avz:f32,awa:f32,awb:f32,awc:f32,awd:f32,awe:f32,awf:f32,awg:vec2f,awh:f32,awi:vec2f,awj:f32)->Baf{var awz:Baf;let _e16=u.bh;let awy=dot(avy,_e16.xyz);let _e20=b_qo(avw,avx,avy.y,awy,avz,awa,awb,awc,awd,awe,awf,awg,awh,awi);awz=_e20;let _e24=awz.ac;let _e25=b_qt(_e24,awj);awz.ac=_e25;let _e26=awz;return _e26;}
fn b_axp(axb:Bcl,axc:f32,axd:f32,axe:f32,axf:f32,axg:f32,axh:f32)->f32{let _e12=b_st(axb.ci,axb.ck.x,axb.ck.z,axc,axd,axe,axf,axg,axh);return _e12;}
fn b_axx(axq:Bcy,axr:Bcy,axs:f32)->Bcy{let axw=Bcl(normalize(mix(axq.cm.ch,axr.cm.ch,axs)),mix(axq.cm.ci,axr.cm.ci,axs),mix(axq.cm.cj,axr.cm.cj,axs),mix(axq.cm.ck,axr.cm.ck,axs));return Bcy(axw,mix(axq.cn,axr.cn,axs),mix(axq.co,axr.co,axs),mix(axq.cp,axr.cp,axs),mix(axq.cq,axr.cq,axs),mix(axq.cr,axr.cr,axs),mix(axq.cs,axr.cs,axs),mix(axq.ct,axr.ct,axs),mix(axq.cu,axr.cu,axs),mix(axq.cv,axr.cv,axs),mix(axq.cw,axr.cw,axs),mix(axq.cx,axr.cx,axs));}
fn b_bbg(axy:Bbw,axz:Bcg,aya:vec2f,ayb:f32)->Bcy{var bap:f32=1f;var baq:bool;var bar:Bdc;var bas:vec3f;var bat:bool;var bau:bool;var bav:bool;var baw:Bcl;var bax:Bcy;var bay:vec2f=vec2(0f);var baz:bool;var bba:bool;var bbb:vec3f;var bbc:f32;var bbd:f32;var bbe:f32;var bbf:f32;let ayg=normalize(axy.br);let ayh=axy.bu.x;let ayi=normalize(axy.bt.yz);let ayj=ayi*ayh;let ayk=axz.bx;let ayl=axz.by;let aym=axz.bz;let ayn=axz.ca;let _e19=u.ap.x;let ayo=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;baq=_e35>0f;}else{baq=false;}
let _e39=baq;if _e39{let _e51=b_eu(vec2f(dot(ayj,vec2f(.8f,.6f)),axy.bt.x)/vec2(ayo),aya/vec2(ayo));let _e52=bap;let _e56=u.ap.y;bap=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_ya(ayh,max(axy.bu.y,0f));let _e68=b_ye(_e67);let _e71=u.am;let _e75=u.av;let ays=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gi(ayh,_e81);let _e85=u.au;let ayu=mix(ays,_e85.xyz,_e82);let _e88=b_yh(ayh);let _e92=u.an.x;let _e93=b_gr(_e92,_e68);let _e97=u.an.x;let ayx=smoothstep(1f,2.5f,ayh/max(_e97,.0001f));let _e104=b_ym(ayh,_e68);let _e105=b_yu(ayh,_e68,_e104);let ayz=_e88*_e105;let aza=max(axy.bs.y,0f);let azb=ayb*smoothstep(1.8f,3.5f,aza/max(ayh,.000001f));let _e121=u.az.z;let _e125=u.az.y;let _e133=u.az.x;let azc=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.ba.w;let azd=saturate(azc+_e141);let _e146=b_xi();let _e153=u.an.x;let _e157=u.bi.x;let _e162=u.ao.y;let _e163=b_adf(axy.bt,ayh,axy.bs,ayg,aya,ayz,_e68*_e146,axy.bv.z,_e153,i32(_e157),_e162,axz);bar=_e163;let _e166=bar.cz;bas=mix(_e166,axy.bt,azd*.9f);let _e174=u.bg;let aze=distance(_e174.xyz,axy.bs);if b_du{bat=_e88>0f;}else{bat=false;}
let _e184=bat;if _e184{bau=azc>0f;}else{bau=false;}
let _e190=bau;if _e190{let _e196=u.ao.z;bav=_e196>0f;}else{bav=false;}
let _e200=bav;if _e200{let _e203=u.bg;let azf=dot(ayg,normalize(_e203.xyz-axy.bs));let azg=max(aya.x,aya.y);let _e215=u.az.y;let _e222=u.ao.z;let azh=((.03f*_e215)*azc)*_e222;let _e232=b_eo(azg/max(azh,.00000001f));let azi=(((1f-smoothstep(3f,8f,aze))*_e232)*smoothstep(.24f,.65f,azf))*ayx;if(azi>0f){let _e241=bas;let azj=normalize(_e241.yz);let _e245=bas.x;let _e246=b_aha(azj,_e245,ayh,aya);if(_e246>0f){let _e250=bas.x;let _e252=b_ahy(azj,_e250,ayh,_e68,aya,0f);let _e253=bas;let _e258=b_ajr(_e253,aym,ayn,ayg,ayk,ayl,axy.bs,_e252-_e246,vec2f(_e252,0f),ayh,_e68,aya);let _e259=bas;bas=mix(_e259,_e258,azi);}
}
}
let _e262=bar;let _e266=u.an.x;let _e273=u.bi.x;let _e277=u.be;let _e282=b_apf(axy.bt,_e262,ayh,axz,ayg,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,axy.bs,mix(1f,azd,_e88),_e104,ayz);baw=_e282;if(_e88<1f){let _e288=baw;let _e289=bap;let _e294=u.am.w;let _e297=u.az;let _e298=b_aqi(axy.bt,ayh,_e288,axz,aya,ayu*_e289,_e294,_e82,_e297,ayb);bax=_e298;if(_e88<=0f){let _e301=bax;return _e301;}
}
let _e302=bas;let azn=normalize(_e302.yz);let _e308=u.az.y;let azo=((.05f*_e308)*azc)*smoothstep(.55f,1.2f,aze);let azp=max(aya,vec2(azo));let _e319=bas.x;let _e323=u.an.x;let _e326=u.bc;let _e329=u.ao;let _e334=u.ba.w;let _e336=b_avo(azn,_e319,ayh,_e323,azp,_e326,vec3f(_e329.xw,_e334));if b_du{let _e346=u.az.z;baz=_e346>0f;}else{baz=false;}
let _e350=baz;if _e350{let _e356=u.az.y;bba=_e356>0f;}else{bba=false;}
let _e360=bba;if _e360{let _e364=u.az.z;let _e366=bas.x;let _e369=u.az;let _e371=b_agf(azn,_e366,ayh,azp,_e369,b_dw);bay=_e364*_e371;}
let _e375=baw.ck.y;let _e379=u.ay.w;let azr=_e375*_e379;let _e382=bay.x;let _e385=b_avv(ayu,vec3f(azr,_e382,_e336.y));bbb=_e385;let _e388=baw.ci;let azs=max(_e388,0f);let _e392=baw.ci;let azt=max(-(_e392),0f);let _e396=bbb;let azu=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bbb;let _e407=u.as_;let azv=(vec3(azu)-_e403)+_e407.xyz;let _e412=u.bh;let azw=smoothstep(-.45f,.65f,-(dot(ayg,_e412.xyz)));let _e421=u.bh;let azx=saturate(.5f-(.5f*dot(ayg,_e421.xyz)));let azy=azx*mix(.55f,1f,1f-smoothstep(0f,2.5f,aza));let _e438=bbb;let _e441=u.aq;let _e446=u.aq.w;let _e452=u.ar;let _e457=u.ar.w;let _e462=u.as_.w;let _e469=u.at;let _e474=u.at.w;let azz=((_e438+((_e441.xyz*_e446)*azt))+(((_e452.xyz*_e457)+(azv*_e462))*azs))+((_e469.xyz*_e474)*azy);let _e481=u.ao.x;bbc=_e481*((2f*_e336.x)-1f);let _e490=baw.ci;let baa=smoothstep(-.18f,.14f,_e490);let bab=smoothstep(.015f,.003f,max(aya.x,aya.y));bbd=_e336.z;let _e504=bbd;let _e509=bbc;let bac=vec3(1f+((.1f*ayx)*_e504))+(((_e509*mix(.28f,.62f,baa))*mix(1f,.45f,bab))*vec3f(.32f,.27f,.19f));let bad=1f-smoothstep(0f,.22f+ayh,aza);let _e530=bap;let _e532=baw.cj;let _e536=u.am.w;let _e544=u.bf.x;let _e545=b_axa(aza,ayh,ayg,_e530,azt,_e532,azb,_e536,azr,axy.bv.x,ayj,axy.bt.x,aya,_e544);let baf=_e545.ad;let _e549=baw.ck.z;let _e555=u.ap.y;let _e561=u.ap.x;let _e568=baw.ck.w;let bag=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=bap;let bah=saturate((((azz*bac)*_e572)*bag)*_e545.aa)*(1f-(.28f*baf));let bai=mix(bah,_e545.ab,_e545.ac);if(_e545.ac>.001f){let baj=normalize(ayg+vec3f(0f,.48f,0f));let _e597=baw.ch;baw.ch=normalize(mix(_e597,baj,.52f*_e545.ac));}
let bak=max(bad,azb);let _e605=baw.cj;let _e609=u.ap.z;bbe=_e605*(1f-(_e609*bak));let _e618=u.bc.x;let _e624=u.ba.w;let _e626=bbd;let bal=((.018f*_e618)*_e624)*_e626;let _e631=u.az.y;let _e635=bay.y;let bam=ayx*(((-.03f*_e631)*_e635)+bal);let _e639=baw;let _e643=u.am.w;let _e647=u.an.z;let _e648=b_axp(_e639,_e643,_e647,_e68,_e67,azr,baf);bbf=_e648;let _e650=bbf;bbf=mix(_e650,.95f,.85f*_e545.ac);let _e659=u.an.x;let _e660=b_fd(ayh,_e659);let _e664=u.an.x;let ban=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,azd));let _e675=baw;let _e676=bbf;let _e677=bbe;let _e679=bar.db;let _e681=bar.da;let _e682=b_ex(ayi);let bao=Bcy(_e675,bai,_e676,azr,_e677,bam,_e679,ban,_e681,_e682,abs(axz.ce)+abs(axz.cf),_e545.ac);if(_e88<1f){let _e692=bax;let _e693=b_axx(_e692,bao,_e88);return _e693;}
return bao;}
fn b_bbo(bbh:f32,bbi:vec3f,bbj:vec3f)->vec2f{let bbn=.22f*max(length(bbi),length(bbj));let _e8=dpdx(bbh);let _e9=dpdy(bbh);return clamp(vec2f(_e8,_e9),vec2(-(bbn)),vec2(bbn));}
fn b_bch(bbp:vec3f,bbq:vec3f,bbr:vec3f,bbs:vec3f,bbt:f32,bbu:f32)->vec3f{let bcb=cross(bbs,bbp);let bcc=cross(bbp,bbr);let bcd=dot(bbr,bcb);let _e11=u.bg;let bce=abs(dot(bbp,normalize(_e11.xyz-bbq)));let bcf=(bbt*bcb)+(bbu*bcc);let bcg=normalize(bbp-((bcf*sign(bcd))/vec3(max(abs(bcd),.0000000001f))));return normalize(mix(bbp,bcg,smoothstep(0f,.6f,bce)));}
fn b_bft(bci:vec3f,bcj:vec3f,bck:vec3f,bcl:Bcl,bcm:f32,bcn:f32,bco:f32,bcp:f32,bcq:f32,bcr:vec4f,bcs:f32,bct:vec4f,bcu:vec4f,bcv:f32,bcw:f32,bcx:f32,bcy:vec2f,bcz:f32)->Bdp{var bfk:vec3f;var bfl:vec3f;var bfm:f32;var bfn:f32=1f;var bfo:f32;var bfp:f32=0f;var bfq:f32;var bfr:vec3f;var bfs:bool;let _e20=u.bh;let bds=_e20.xyz;let _e24=u.bg;let bdt=_e24.xyz-bcj;let bdu=length(bdt);let bdv=normalize(bdt);let bdw=1f-smoothstep(24f,36f,bdu);bfk=bci;bfl=bck;bfm=bcm;bfo=bcn;bfq=bcp;if(bdw>0f){bfp=saturate(-2.4f*bcl.ci)*bdw;let bdx=dot(bck,vec3f(.3f,.6f,.1f));let _e55=bfl;let _e60=bfm;let _e61=b_ry(_e55,bcl.ci,bcl.cj,bcl.ck.w,bcq,bdw,_e60,bcu,bcv);bfl=_e61.xyz;bfm=_e61.w;let _e70=bfk;let bdz=(((((bcq*(1f-smoothstep(5.5f,8.5f,bdu)))*smoothstep(.24f,.56f,abs(dot(_e70,bdv))))*smoothstep(.008f,.095f,bcl.ci))*smoothstep(.55f,.88f,bcl.cj))*(1f-(.85f*bcw)))*bdw;if(bdz>.005f){let _e95=b_gv(bcx);let _e98=b_oj(bcr,bcs,bct,bcl.ck.w,_e95,bcy,bcz);let bec=_e98.x*bdz;if(bec>.001f){let bed=vec3f(.26f,.29f,.23f)*clamp((bdx*2f)+.42f,.48f,1.25f);let _e115=bfl;bfl=mix(_e115,bed,.6f*bec);let _e119=bfq;bfq=max(_e119,bec);let _e130=bfk.y;let bee=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=bfk;let bef=normalize(cross(bee,_e135));let _e138=bfk;let beg=cross(_e138,bef);let beh=(.22f*bdz)*(1f-smoothstep(2f,5f,bdu));let _e148=bfk;bfk=normalize(_e148-(beh*((bef*_e98.y)+(beg*_e98.z))));}
}
let bei=clamp(bcu.w*smoothstep(.01f,.25f,-(bcl.ci)),0f,1f);let _e167=bfp;let bej=(_e167*smoothstep(.58f,.84f,bcm))*(1f-(.75f*bei));let _e177=bfp;let bek=_e177*(1f-smoothstep(.58f,.8f,bcm));let _e184=bfm;let _e185=bfq;bfm=saturate(_e184+(bdw*(((.14f*_e185)-(.1f*bcl.ck.z))-(.08f*bcl.ck.w))));let _e201=bfm;let _e202=bfq;bfm=mix(_e201,.96f,saturate(.8f*_e202));let _e208=bfm;bfm=mix(_e208,.95f,saturate(.85f*bcw));let _e214=bfm;bfm=mix(_e214,.94f,bej);let _e217=bfm;bfm=mix(_e217,.55f,.65f*bek);let _e222=bfo;bfo=max(_e222,.03f*bek);let _e226=bfo;let _e231=bfq;bfo=_e226*(((1f-(.86f*bej))*(1f-(.82f*_e231)))*(1f-(.88f*bcw)));let _e243=bfk;let _e244=bfm;let _e245=b_me(_e243,bdv,bds,_e244);bfn=mix(1f,_e245,bdw);}
let _e248=bfl;let _e249=bfn;bfr=_e248*_e249;let _e252=bfk;let bel=dot(_e252,bds);let _e254=bfk;let bem=dot(_e254,bdv);let ben=1f-saturate(bem);let _e259=bfm;let _e265=bfp;let beo=((smoothstep(.62f,.94f,_e259)*bcl.cj)*(1f-(.85f*_e265)))*bdw;let bep=(bcw*.92f)*bdw;let beq=max(beo,bep);let _e276=bfl;let ber=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bes=vec3f(.18f,.24f,.06f);let bet=mix(ber,bes,saturate(bcw*1.15f));let beu=mix(.11f,.24f,bcw);let bev=bet*((pow(ben,mix(4.2f,3f,bcw))*beq)*beu);if(min(bel,bem)>0f){bfs=bco>0f;}else{bfs=false;}
let _e314=bfs;if _e314{let bew=normalize(bds+bdv);let _e317=bfk;let bex=saturate(dot(_e317,bew));let _e320=bfo;if(_e320>0f){let bey=1f-saturate(dot(bew,bdv));let bez=((((bey*bey)*bey)*bey)*bey)*smoothstep(0f,.02f,bcn);let _e335=bfo;let bfa=mix(_e335,1f,bez)*(1f-((bdw*saturate(-3f*bcl.ci))*.7f));let _e348=bfm;let _e349=bfm;let bfb=max(.08f,_e348*_e349);let bfc=1f-((bex*bex)*(1f-(bfb*bfb)));let bfd=bfb*bfb;let bfe=vec2f(bel,bem)*sqrt(vec2(bfd)+((1f-bfd)*vec2f(bem*bem,bel*bel)));let bff=.5f/max(bfe.x+bfe.y,.000001f);let bfg=((bfb*bfb)*bff)/(bfc*bfc);let _e383=bfr;bfr=mix(_e383,vec3(bfg),bfa);}
if(beq>.001f){let _e391=b_ml(mix(.55f,.72f,bcw),bex);let bfi=.25f/max((bel+bem)-(bel*bem),.12f);let bfj=(((pow(ben,mix(3f,2.4f,bcw))*_e391)*bfi)*beq)*mix(.14f,.26f,bcw);let _e410=bfr;bfr=_e410+(bet*bfj);}
}
let _e413=bfl;let _e414=bfr;let _e415=bfm;let _e416=bfo;let _e417=bfk;return Bdp(_e413,_e414,_e415,_e416,bev,_e417);}
fn b_bfy(bfu:f32,bfv:f32)->f32{return min(1f,bfu*(2.1f-(1.45f*bfv)));}
fn tree_bark(bfz:vec3f,bga:vec4f,bgb:vec3f,bgc:vec3f,bgd:vec3f,bge:mat4x4f,bgf:mat4x4f,bgg:mat4x4f,bgh:mat4x4f,bgi:mat4x4f)->mat4x4f{var bhh:vec3f;var bhi:bool;var bhj:bool;let bgt=vec4(0f);u=Bbq(bge[0],bge[1],bge[2],bge[3],bgf[0],bgf[1],bgf[2],bgf[3],bgg[0],bgg[1],bgg[2],bgg[3],bgh[0],bgh[1],bgh[2],bgh[3],bgi[0],bgi[1],bgi[2],bgi[3],vec4f(bgc,1f),vec4f(bgd,0f),vec4(0u),bgt,bgt,bgt,bgt,bgt,bgt,bgt);let bgu=bga.w;let bgv=normalize(bga.yz);let bgw=bgv*bgu;let bgx=Bbw(bgb,bfz,vec3f(bga.x,bgv),vec4f(bgu,bfz.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bgw);let _e57=dpdy(bgw);let _e61=fwidth(bga.x);let bgy=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.an.x;let _e67=b_xg(_e66);let _e68=b_xi();let bgz=_e67*_e68;let _e74=u.an.x;let _e78=u.an.x;let _e79=b_fd(bgu,_e78);let _e81=b_xv(bfz,bgx.bt,bgu,_e74,_e79*bgz);let _e83=b_bbg(bgx,_e81,bgy,0f);let _e85=dpdx(bfz);let _e86=dpdy(bfz);let _e87=b_bbo(_e83.cr,_e85,_e86);bhh=_e83.cm.ch;if b_du{let _e97=u.az.z;if!(_e97>0f){let _e106=u.ba.w;bhj=_e106>0f;}else{bhj=true;}
let _e110=bhj;bhi=_e110;}else{bhi=false;}
let _e112=bhi;if _e112{let _e113=bhh;let _e114=dpdx(bfz);let _e115=dpdy(bfz);let _e118=b_bch(_e113,bfz,_e114,_e115,_e87.x,_e87.y);bhh=_e118;}
let _e119=bhh;let _e126=u.bb.x;let _e135=u.ax;let _e139=u.as_.w;let _e144=u.an.x;let _e146=b_bft(_e119,bfz,_e83.cn,_e83.cm,_e83.co,_e126,0f,_e83.cp,_e83.ct,_e83.cu,_e83.cv,_e83.cw,_e135,_e139,_e83.cx,_e144,bgw,bga.x);let bhe=max(-(_e83.cm.ci),0f);let bhf=max(dot(_e146.do_,bgd),0f);let _e159=u.ao.y;let _e160=b_bfy(bhe,bhf);let bhg=1f-(_e159*_e160);return mat4x4f(vec4f(_e146.dj,_e146.dl),vec4f(_e146.do_,_e83.cq),vec4f(_e83.cs*bhg,_e146.dm,0f,0f),bgt);}`;
