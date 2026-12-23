/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const BARK = `struct Baa{ab:vec3f,
ac:vec3f,
ad:f32,
ae:f32,
af:f32,
}
struct Bag{ah:f32,
ai:f32,
aj:f32,
ak:vec3f,
al:vec3f,
}
struct Bam{an:vec4f,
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
bi:vec4f,
bj:vec4<u32>,
bk:vec4f,
bl:vec4f,
bm:vec4f,
bn:vec4f,
bo:vec4f,
bp:vec4f,
bq:vec4f,
}
struct Bbr{bs:vec3f,
bt:vec3f,
bu:vec3f,
bv:vec4f,
bw:vec3f,
}
struct Bbx{by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec3f,
cc:vec2f,
cd:vec2f,
ce:vec4f,
cf:vec4f,
cg:vec4f,
}
struct Bch{ci:vec3f,
cj:f32,
ck:f32,
cl:vec4f,
}
struct Bcm{cn:Bch,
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
struct Bcz{da:vec3f,
db:vec4f,
dc:f32,
}
struct Bdd{de:f32,
df:f32,
dg:f32,
dh:vec3f,
di:f32,
}
struct Bdj{dk:vec3f,
dl:vec3f,
dm:f32,
dn:f32,
do_:vec3f,
dp:vec3f,
}
const b_dq:f32=1040f;const b_dr:f32=-1048f;const b_ds:f32=.8f;const b_dt:bool=false;const b_du:vec2<i32>=vec2<i32>(1i,0i);const b_dv:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Bam;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn b_dw(dx:vec2f)->f32{var q:vec3f;q=fract(vec3f(dx.x,dx.y,dx.x)*.1031f);let _e9=q;let _e10=q;let _e11=q;q=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=q.x;let _e22=q.y;let _e25=q.z;return fract((_e20+_e22)*_e25);}
fn b_dz(ea:vec2f)->f32{let ec=floor(ea);let ed=fract(ea);let ee=(ed*ed)*(vec2(3f)-(2f*ed));let _e10=b_dw(ec);let _e15=b_dw(ec+vec2f(1f,0f));let _e22=b_dw(ec+vec2f(0f,1f));let _e27=b_dw(ec+vec2f(1f,1f));return mix(mix(_e10,_e15,ee.x),mix(_e22,_e27,ee.x),ee.y);}
fn b_ef(eg:f32)->f32{return 1f-smoothstep(.5f,1f,eg);}
fn b_ei(ej:vec2f,ek:vec2f)->f32{let _e7=b_ef(max(ek.x,ek.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=b_dz(ej);return .5f+((_e11-.5f)*_e7);}
fn b_eo(ep:vec2f)->f32{return smoothstep(.36f,.64f,ep.x*ep.x);}
fn b_er(es:f32,et:f32)->f32{let ew=es/max(et,.0001f);return(smoothstep(0f,.0001f,et)*smoothstep(1f,2.5f,ew))*(.67f+(.33f*smoothstep(2.5f,20f,ew)));}
fn b_ex(ey:f32,ez:f32,fa:f32)->f32{let fe=smoothstep(.032f,.085f,ez)*smoothstep(.08f,.28f,ey);let ff=min(.003f+((.031f+(.021f*fe))*fa),.055f);let _e19=b_er(ey,ez);return(_e19*smoothstep(0f,.02f,ez))*ff;}
fn b_fg(fh:f32,fi:f32,fj:f32,fk:f32,fl:f32,fm:f32)->f32{let ft=clamp((fh-fj)/max(fk,.000001f),0f,1f);let fu=(ft*ft)*(3f-(2f*ft));if(fl>0f){let fv=clamp((max(fi,0f)-fl)/max(fm,.000001f),0f,1f);let fw=1f-((fv*fv)*(3f-(2f*fv)));return select(fw,fu*fw,fj>0f);}
return select(0f,fu,fj>0f);}
fn b_fx(fy:f32,fz:f32)->f32{return select(0f,1f-smoothstep(fz,max(2f*fz,.000001f),fy),fz>0f);}
fn b_gc(gd:f32,ge:f32)->f32{let gh=clamp(ge,0f,1f);let gi=max(gd,0f);let gj=max(.0066f,.45f*gi);let gk=max(.0066f*(.32f+(.75f*gh)),(.45f*gi)*(.04f+(1.03f*gh)));return gk/gj;}
fn b_gl(gm:f32)->vec2f{let go=clamp(gm*12f,.36f,1.44f);return vec2f(go,go*1.3333334f);}
fn b_gp(gq:vec2f,gr:f32,gs:f32,gt:f32)->vec4f{let _e4=b_gl(gt);let gz=gq*gs;let ha=smoothstep(.08f,.28f,gs);let _e18=b_dz(vec2f(dot(gz,vec2f(.62f,-.48f)),(gr*.58f)+11.3f));let hb=_e18-.5f;let _e30=b_dz(vec2f(dot(gz,vec2f(-.44f,.66f))+7.1f,gr*.52f));let hc=_e30-.5f;let hd=vec2f(.24f*hb,.22f*hc)*ha;let _e46=b_dz(vec2f(dot(gz,vec2f(5.1f,3.7f)),gr*2.3f));let he=_e46-.5f;let hf=((gz/vec2(_e4.x))+vec2(.114f*he))+vec2(hd.x);let hg=((gr/_e4.y)+(.19f*he))+hd.y;let hh=.32f*(.36f/_e4.x);return vec4f(hf.x,hg+(hh*gz.y),hf.y+.37f,(hg-(hh*gz.x))+.57f);}
fn b_hi(hj:vec2f,hk:f32,hl:f32,hm:f32,hn:f32)->vec4f{var uv:vec4f;let _e5=b_gp(hj,hk,hl,hm);uv=_e5;let ht=clamp(hn,0f,1f)*smoothstep(.035f,.12f,hl);if(ht>.001f){let hu=hj*hl;let hv=dot(hu,vec2f(3.4f,-2.6f))+(hk*1.9f);let hw=dot(hu,vec2f(2.1f,3.1f))-(hk*1.35f);let hx=smoothstep(.28f,.92f,sin(hw)*sin((hv*.65f)+1.1f));let hy=((.105f*ht)*hx)*cos(hv);let hz=((-.072f*ht)*hx)*sin(hw);let ia=dot(hu,vec2f(-2.8f,3.6f))+(hk*1.15f);let ib=smoothstep(.42f,.96f,cos(ia)*sin((hk*2.4f)-(hv*.4f)));let ic=((.068f*ht)*ib)*sin(ia);let _e74=uv;uv=_e74+vec4f(hy+ic,hz,-(hy+ic),hz);}
let _e80=uv;return _e80;}
fn b_id(ie:vec2f,if_:vec2f)->vec3f{let ii=floor(ie);let ij=fract(ie);let _e4=b_dw(ii);let _e9=b_dw(ii+vec2f(1f,0f));let _e14=b_dw(ii+vec2f(0f,1f));let _e19=b_dw(ii+vec2f(1f,1f));let io=(ij*ij)*(vec2(3f)-(2f*ij));let ip=(6f*ij)*(vec2(1f)-ij);let iq=mix(vec2f(_e4,_e14),vec2f(_e9,_e19),io.x);let ir=mix(iq.x,iq.y,io.y);let is=ip*vec2f(mix(_e9-_e4,_e19-_e14,io.y),iq.y-iq.x);let it=if_*if_;let iu=vec2(1f)/(vec2(1f)+(.13461539f*it));let iv=vec2(1f)/(vec2(1f)+(.41666666f*it));return vec3f(.5f+(((ir-.5f)*iu.x)*iu.y),(is*iv)*iu.yx);}
fn b_iw(ix:vec2f,iy:f32,iz:vec2f,ja:vec2f)->vec3f{var detail:vec3f;let jf=ja/vec2(iy);let jg=jf*vec2f(1.65f,.23f);let jh=iz*jg;let _e16=b_ef(.5f*max(jh.x,jh.y));if(_e16<=0f){return vec3(0f);}
let _e22=b_id(ix*jg,jh);detail=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let jk=iz*(2.7f*jf);let _e41=b_ef(.5f*max(jk.x,jk.y));if(_e41>0f){let _e47=b_id(ix*(2.7f*jf),jk);let _e48=detail;detail=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let jn=jf*vec2f(13f,4f);let jo=iz*jn;let _e69=b_ef(max(jo.x,jo.y));if(_e69>0f){let jq=(ix*jn)+vec2f(1.8f*_e47.x,_e22.x);let _e79=b_id(jq,jo);let _e80=detail;detail=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=detail;return _e93;}
fn b_js(jt:vec2f,ju:vec2f,jv:f32,jw:f32,jx:f32,jy:vec2f)->vec3f{var out_v:vec3f=vec3(0f);let kf=jw*(1f-(.92f*jx));let kg=jy/vec2f(.36f,.48f);let kh=mix(vec2f(42f,290f),vec2f(225f,38f),kf)*kg;let ki=ju*kh;let _e29=b_ef(.85f*max(ki.x,ki.y));if(_e29>0f){let _e36=b_id(jt*kh,ki);let _e42=b_ef(1.6f*max(ki.x,ki.y));let km=_e36.x-.5f;let kn=mix(km,(.19f-abs(km))*1.4f,.55f*_e42);let ko=mix(1f,1.35f*clamp(-(km)*6f,-1f,1f),.45f*_e42);let _e66=out_v;out_v=_e66+(_e29*vec3f(kn,(_e36.y*ko)*mix(.3f,.82f,kf),(_e36.z*ko)*mix(.72f,.26f,kf)));}
let kp=mix(vec2f(175f,620f),vec2f(620f,230f),kf)*kg;let kq=ju*kp;let _e96=b_ef(.95f*max(kq.x,kq.y));let kr=_e96*(1f-smoothstep(.00035f,.0014f,jv));if(kr>0f){let _e110=b_id((jt*kp)+vec2f(7.3f,13.1f),kq);let _e111=out_v;out_v=_e111+(kr*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let kt=mix(vec2f(460f,1420f),vec2f(1480f,520f),kf)*kg;let ku=ju*kt;let _e140=b_ef(.95f*max(ku.x,ku.y));let kv=_e140*(1f-smoothstep(.00018f,.00072f,jv));if(kv>0f){let _e154=b_id((jt*kt)+vec2f(-19.4f,27.8f),ku);let _e155=out_v;out_v=_e155+(kv*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,kf),_e154.z*mix(1.2f,.48f,kf)));}
let _e174=out_v;return _e174;}
fn b_kx(ky:vec3f,kz:vec3f,la:vec3f,lb:f32)->f32{let lg=saturate(dot(ky,la));let lh=saturate(dot(ky,kz));let li=max(0f,dot(kz,la)-(lg*lh));let lj=(.36f*lb)*lb;let lk=1f-((.5f*lj)/(lj+.33f));let ll=(.45f*lj)/(lj+.09f);return lk+((ll*li)/max(.22f,max(lg,lh)));}
fn b_lm(ln:f32,lo:f32)->f32{let lr=1f/max(ln,.18f);let ls=max(1f-(lo*lo),.0001f);return((2f+lr)*pow(ls,.5f*lr))/6.2831855f;}
fn b_lt(lu:vec2f,lv:vec2f,lw:f32,lx:vec2f)->vec3f{let mc=vec2f(11f,14f)*(lx/vec2f(.36f,.48f));let md=max(lv.x*mc.x,lv.y*mc.y);let _e21=b_ef(md*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let mg=lu*mc;let mh=floor(mg);let _e34=b_dw(mh+vec2f(89.2f,23.4f));let mi=smoothstep(.68f,.82f,_e34);if(mi<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=b_dw(mh+vec2f(17.3f,41.9f));let _e54=b_dw(mh+vec2f(53.1f,11.7f));let ml=((mg-mh)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let mm=dot(ml,ml);if(mm>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let mn=sqrt(mm);let mo=atan2(ml.y,ml.x);let mp=_e49*6.2831855f;let mq=((1f+(.18f*cos((5f*mo)+mp)))+(.12f*sin((9f*mo)-mp)))+(.1f*clamp(lw,-.5f,.5f));let mr=(.16f+(.13f*_e54))*mq;let ms=max(md*.95f,mr*.22f);let mt=1f-smoothstep(mr-ms,mr+(.4f*ms),mn);let mu=smoothstep(mr*.55f,mr*.88f,mn)*mt;let mv=mt*((.72f+(.35f*mu))+(.22f*clamp(lw,-.4f,.4f)));let mw=ml/vec2(max(mn,.02f));let mx=((mu*(1f-smoothstep(mr*.84f,mr+(.35f*ms),mn)))*mi)*_e21;return vec3f(mix(.038f,saturate(mv)*mi,_e21),mw.x*mx,mw.y*mx);}
fn b_my(mz:vec4f,na:f32,nb:vec4f,nc:f32,nd:vec2f,ne:vec2f,nf:f32)->vec3f{var r:vec3f=vec3(0f);let _e16=b_dz(vec2f(dot(ne,vec2f(.72f,-.54f)),(nf*.65f)+4.3f));let _e26=b_dz(vec2f(dot(ne,vec2f(-.48f,.86f))+13.7f,nf*1.35f));let np=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(np<=.005f){return vec3(0f);}
if(na<1f){let _e46=b_lt(mz.xy,nb.xy,nc,nd);r=_e46;}
if(na>0f){let _e49=r;let _e52=b_lt(mz.zw,nb.zw,nc,nd);r=mix(_e49,_e52,na);}
let _e54=r;return _e54*np;}
fn b_nq(nr:f32,ns:f32,nt:f32,nu:f32,nv:f32,nw:f32,nx:f32,ny:f32,nz:f32,oa:f32,ob:f32,oc:vec2f,od:f32,oe:vec2f)->Baa{var local:bool;var local_1:bool;var local_2:bool;let ot=clamp(ob,0f,1f);let ou=smoothstep(-.42f,.65f,-(nu));let ov=(smoothstep(.1f,.82f,nu)*smoothstep(.45f,2.8f,nr))*nz;let ow=smoothstep(.12f,.7f,nt);let ox=smoothstep(.018f,.095f,ns);let oy=ox*(1f-smoothstep(.2f,(2.6f+ns)+(1.5f*ot),nr));if(oy<=0f){local=ny<=.001f;}else{local=false;}
let _e52=local;if _e52{local_1=nr>.36f;}else{local_1=false;}
let _e58=local_1;if _e58{local_2=ov<=.01f;}else{local_2=false;}
let _e64=local_2;if _e64{return Baa(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let oz=vec2f(dot(oc,vec2f(.76f,-.65f)),od)*4.4f;let _e84=b_ei(oz,oe*4.4f);let pb=vec2f(dot(oc,vec2f(-.55f,.83f))+3.7f,od)*14f;let _e96=b_ei(pb,oe*14f);let _e113=b_ei(vec2f(dot(oc,vec2f(.82f,.57f))*12f,od*1.15f),vec2f(oe.x*12f,oe.y*1.15f));let pe=clamp(((.46f*ou)+(.86f*ow))+(.8f*ot),0f,1f);let pf=((((_e84+(.24f*(_e96-.5f)))+(.34f*nw))+(.32f*(1f-nx)))+(.2f*oa))+(.42f*ot);let pg=smoothstep(.32f,.78f,pf);let ph=clamp((((oy*pe)*nz)*pg)*(((.44f+(.38f*(1f-nv)))+(.36f*ow))+(.48f*ot)),0f,.84f);let pi=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*ow),0f,1f));let pj=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,ns);let pk=clamp((((.62f*ny)*(.5f+(.5f*_e113)))+((((oy*(1f-nx))*.28f)*pj)*(.55f+(.45f*ou))))+((((ox*ou)*.14f)*pj)*(1f-smoothstep(1.2f,6f,nr))),0f,.56f);let pl=(.23f+(.12f*_e84))+(.16f*ot);let pm=smoothstep(.015f,.085f,ns)*(1f-smoothstep(.01f,pl,nr));let pn=(smoothstep(.01f,.1f,ns)*(1f-smoothstep(.12f,(.85f+ns)+(.5f*ot),nr)))*saturate(((.65f+nw)+(1f-nv))+(.45f*ot));let po=clamp(max(pn,max(.76f*pm,.52f*pk)),0f,1f);let pp=vec3(1f)+((ov*((.09f*smoothstep(.35f,.85f,_e84))*(1f-nw)))*vec3f(1.05f,1f,.92f));let pq=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*pm);let pr=vec3(1f-(.4f*pk));return Baa((pp*pq)*pr,pi,ph,po,pk);}
fn b_ps(pt:f32,pu:f32)->f32{return 1f-pow(1f-pt,(4f*pu)*pu);}
fn b_px(py:vec3f,pz:f32,qa:f32,qb:f32,qc:f32,qd:f32,qe:f32,qf:vec4f,qg:f32)->vec4f{var pigment:vec3f;var out_rough:f32;pigment=py;out_rough=qe;if(qd>0f){let qq=saturate(-2.4f*pz)*qd;let qr=saturate(2.8f*pz)*qd;let qs=dot(py,vec3f(.3f,.6f,.1f));let qt=(qq*smoothstep(.94f,.3f,qa))*qc;let qu=vec3f(.3f,.135f,.055f)*clamp((qs*3.4f)+.26f,.3f,1.45f);let _e43=pigment;pigment=mix(_e43,qu,.54f*qt);let qv=clamp(qf.w,0f,1f);let qw=1f-(.55f*clamp(qg,0f,1f));let qx=clamp(((qv*qt)*qw)*1.15f,0f,.92f);let _e65=pigment;pigment=mix(_e65,qf.xyz,qx);let _e68=out_rough;let _e69=out_rough;out_rough=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*qx);let _e78=pigment;pigment=_e78*(vec3(1f)-(qq*vec3f(.11f,.2f,.28f)));let qy=1f+(.45f*clamp(qg,0f,1f));let qz=(vec3(qs*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=pigment;pigment=mix(_e108,qz,clamp((.28f*qy)*qr,0f,.52f));let _e116=out_rough;out_rough=mix(_e116,clamp(.9f+(.06f*clamp(qg,0f,1f)),.9f,.97f),qr);let _e128=pigment;pigment=_e128*(1f+((qd*qc)*clamp(.2f*qb,-.18f,.22f)));}
let _e139=pigment;let _e140=out_rough;return vec4f(_e139,_e140);}
fn b_ra(rb:f32,rc:f32,rd:f32,re:f32,rf:f32,rg:f32,rh:f32,ri:f32,rj:f32)->f32{let rt=saturate(-1.85f*rb);let ru=re+(rf*(((rt*(.5f+(.5f*rg)))-(1.4f*rb))+(.36f*rd)));return saturate((mix(ru,rc,rh)+((.55f*rf)*ri))-(.28f*rj));}
fn b_rv(rw:f32,rx:f32,ry:f32,rz:f32)->f32{let _e6=b_ex(rw,rx,ry);return(1.8f*rz)*_e6;}
fn b_se(sf:f32)->f32{return smoothstep(.14f,.24f,sf);}
fn b_sh(si:f32,sj:f32,sk:f32)->f32{let _e3=b_se(sk);return(_e3*smoothstep(.025f,.065f,si))*smoothstep(.005f,.01f,sj);}
fn b_so(sp:f32)->f32{return max(4f*sp,.005f);}
fn b_sr(ss:f32,st:f32,su:f32)->f32{let _e6=b_gl(st);return log2(max(((.75f*ss)*su)/_e6.x,1f));}
fn b_sy(sz:f32,ta:f32)->f32{return sz/max(.0066f,.45f*ta);}
fn b_td(te:f32,tf:f32,tg:f32,th:f32,ti:f32,tj:f32,tk:f32)->f32{let ts=min(ti,.085f)*smoothstep(.015f,.11f,th);let tt=smoothstep(.6f,2f,tf/max(tg,.000001f));let tu=mix(1f-smoothstep(3.5f,8f,te),tt,tk);let _e30=b_ef(tg/max(.0001f,.84f*ts));return(tu*_e30)*smoothstep(.32f,.88f,tj);}
fn b_tv(tw:f32,tx:f32,ty:f32,tz:f32)->f32{return mix(ty,tz,tw/max(tw-tx,.000001f));}
fn b_ue(uf:f32,ug:f32,uh:f32,ui:f32)->f32{let un=(uf-ug)-(uh*ui);return smoothstep(.025f,.12f+(uh*.13f),un);}
fn b_uo(up:f32,uq:f32,ur:f32,us:f32)->f32{let ux=((up*uq)*smoothstep(0f,.22f,ur))*us;return 1f-(.72f*ux);}
fn b_uy(uz:vec3f)->vec2f{var h:u32;let vb=bitcast<vec3<u32>>(vec3<i32>(uz));h=(((vb.x*2654435769u)+(vb.y*2246822507u))+(vb.z*3266489909u))+1757159915u;let _e17=h;let _e18=h;h=(_e17^(_e18>>16u))*2146121005u;let _e24=h;let _e25=h;h=(_e24^(_e25>>15u))*2221713035u;let _e31=h;let _e32=h;h=_e31^(_e32>>16u);let _e36=h;let _e40=h;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn b_vc(vd:vec2f)->f32{return fract((vd.x*91.6875f)+(vd.y*13.875f));}
fn b_vf(vg:vec3f,vh:vec3f,vi:bool)->Bag{var first:f32=4096f;var second:f32=4096f;var nearest:vec3f=vec3(0f);var next:vec3f=vec3(0f);var seed:f32=0f;var z:i32=-1i;var y:i32;var x:i32;var jitter:vec3f;var weight:f32;var age:f32;let vm=floor(vg);loop{let _e18=z;if(_e18<=1i){}else{break;}
{y=-1i;loop{let _e23=y;if(_e23<=1i){}else{break;}
{x=-1i;loop{let _e28=x;if(_e28<=1i){}else{break;}
{let _e31=x;let _e33=y;let _e35=z;let vn=vm+vec3f(f32(_e31),f32(_e33),f32(_e35));jitter=vec3f();weight=f32();age=f32();if vi{let _e45=b_uy(vn);jitter=vec3f(_e45,fract((_e45.x*43.6875f)+(_e45.y*71.3125f)));weight=mix(.72f,1.28f,fract((_e45.x*17.3125f)+(_e45.y*31.125f)));let _e66=b_vc(_e45);age=_e66;}else{let _e74=b_dw(vn.xy+(vec2f(37f,17f)*vn.z));let _e86=b_dw((vn.xy+(vec2f(11f,29f)*vn.z))+vec2f(53.1f,91.7f));jitter=vec3f(_e74,_e86,fract((_e74*43.7f)+(_e86*71.3f)));weight=mix(.72f,1.28f,fract((_e74*17.3f)+(_e86*31.1f)));age=fract((_e74*91.7f)+(_e86*13.9f));}
let _e112=jitter;let vr=(((vn+vec3(.15f))+(.7f*_e112))-vg)*vh;let _e119=weight;let _e120=weight;let vs=dot(vr,vr)/(_e119*_e120);let _e123=first;if(vs<_e123){let _e125=first;second=_e125;let _e126=nearest;next=_e126;first=vs;nearest=vr;let _e127=age;seed=_e127;}else{let _e128=second;if(vs<_e128){second=vs;next=vr;}
}
}
continuing{let _e131=x;x=_e131+1i;}
}
}
continuing{let _e134=y;y=_e134+1i;}
}
}
continuing{let _e137=z;z=_e137+1i;}
}
let _e139=second;let _e141=first;let _e146=next;let _e147=nearest;let _e153=seed;let _e155=nearest.z;let _e160=next;let _e161=nearest;let _e162=next;return Bag((.5f*(sqrt(_e139)-sqrt(_e141)))/max(length(_e146-_e147),.001f),_e153,_e155/max(vh.z,.001f),_e160,_e161-_e162);}
fn b_vt()->f32{let _e3=u.ba.z;let _e7=u.ba.y;let _e15=u.ba.x;let vu=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.bb.w;return 1f-smoothstep(.08f,.35f,saturate(vu+_e23));}
fn b_vv(vw:vec3f,vx:vec3f,vy:f32,vz:f32,wa:f32)->Bbx{let wg=normalize(vx.yz);let _e8=b_hi(wg,vx.x,vy,vz,wa);let _e9=dpdx(vw);let _e10=dpdy(vw);let _e11=dpdx(vx);let _e12=dpdy(vx);let _e13=dpdx(wg);let _e14=dpdy(wg);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bbx(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_wi(wj:f32,wk:f32)->f32{let _e5=u.ax.x;let _e9=u.ax.y;let _e13=u.ax.z;let _e17=u.ax.w;let _e18=b_fg(wj,wk,_e5,_e9,_e13,_e17);return _e18;}
fn b_wn(wo:f32)->f32{var local_3:bool;let _e4=u.ao.w;let _e8=u.ao.w;let _e12=u.aw.w;let _e17=u.ax.x;if!(_e17>0f){let _e26=u.ax.z;local_3=_e26>0f;}else{local_3=true;}
let _e30=local_3;return select(_e4,mix(_e8,_e12,wo),_e30);}
fn b_wq(wr:f32)->f32{return smoothstep(.004f,.015f,wr);}
fn b_wt(wu:f32,wv:f32)->f32{let _e5=u.ao.x;let _e6=b_vt();let _e8=b_sh(wu,_e5,wv*_e6);return _e8;}
fn b_wy()->f32{let _e3=u.bd.x;let _e12=u.bd.z;let _e16=u.bd.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_wz(xa:f32,xb:f32,xc:f32)->f32{let _e6=u.ao.x;let _e10=u.ap.z;let _e11=b_wy();let _e18=b_rv(xa,_e6,xb,_e10*(1f+(_e11*(1f-xc))));return _e18;}
fn b_xg(xh:vec4f,xi:f32,xj:i32,xk:f32)->f32{var h_1:f32=0f;if(xi<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,xh.xy,xk);h_1=_e11.z;}
if(xi>0f){let _e15=h_1;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,xh.zw,xk);h_1=mix(_e15,_e19.z,xi);}
let _e22=h_1;return _e22-.5019608f;}
fn b_xp(xq:vec4f,xr:vec4f,xs:f32,xt:i32,xu:f32,xv:f32)->f32{var gap:f32;var travel:f32=0f;var i:i32=1i;let _e7=b_xg(xq,xs,xt,xu);gap=.49803922f-_e7;loop{let _e14=travel;if(_e14<1f){}else{break;}
{let _e17=i;let yd=min(1f,f32(_e17)*xv);let _e25=b_xg(xq-(yd*xr),xs,xt,xu);let ye=(.49803922f-yd)-_e25;if(ye<=0f){let _e29=gap;let _e30=travel;let _e31=b_tv(_e29,ye,_e30,yd);travel=_e31;break;}
gap=ye;travel=yd;}
continuing{let _e33=i;i=_e33+1i;}
}
let _e35=travel;return _e35;}
fn b_yf(yg:vec4f,yh:vec4f,yi:f32,yj:i32,yk:f32,yl:f32,ym:f32)->f32{var horizon:f32=0f;var i_1:i32=1i;let yu=.49803922f-yl;loop{let _e13=i_1;if(_e13<=3i){}else{break;}
{let _e16=i_1;let _e17=i_1;let yv=.075f*f32(_e16*_e17);let _e24=b_xg(yg+(yv*yh),yi,yj,yk);let _e25=horizon;let _e26=b_ue(_e24,yu,yv,ym);horizon=max(_e25,_e26);}
continuing{let _e29=i_1;i_1=_e29+1i;}
}
let _e31=horizon;return _e31;}
fn b_yx(yy:vec3f,yz:f32,za:vec3f,zb:vec3f,zc:vec2f,zd:f32,ze:f32,zf:f32,zg:f32,zh:i32,zi:f32,zj:Bbx)->Bcz{var travel_1:f32=0f;var horizon_1:f32=0f;var local_4:bool;let zw=zj.by;let zx=zj.bz;let zy=normalize(yy.yz);let zz=zj.ce;let aaa=zj.cf;let aab=zj.cg;let _e21=u.bh;let aac=_e21.xyz-za;let aad=normalize(aac);let aae=dot(aad,zb);let aaf=max(zc.x,zc.y);let aag=length(aac);let _e30=b_sh(yz,zg,ze);let _e36=b_se(ze);let _e37=b_td(aag,zd,aaf,yz,zg,aae,_e36);let aai=(1f-(_e30*(1f-zf)))*_e37;let _e44=b_ef(aaf/max(.84f*zg,.0001f));let aaj=mix(aai,_e44,_e30);if((zd*max(aai,aaj))<=0f){return Bcz(yy,zz,1f);}
let aak=cross(zx,zb);let aal=cross(zb,zw);let aam=dot(zw,aak);let aan=sign(aam)/max(abs(aam),.0000000001f);let aao=vec2f(dot(aad,aak),dot(aad,aal))*((aan*zd)/max(aae,.38f));let aap=((aaa*aao.x)+(aab*aao.y))*aai;let _e74=b_eo(zy);let aar=1f-smoothstep(2.8f,4.5f,aag);let _e80=b_gl(zg);let _e90=textureDimensions(bark_atlas_a,0i);let aat=max(zc.x/_e80.x,zc.y/_e80.y)*f32(_e90.x);let aau=log2(max(max(1f,zd/.006f),4f*aag));let aav=log2(max(1f,2f*aag));let aaw=max(mix(aau,aav,aar),log2(max(1f,aat)));let aax=mix(8f,12f,smoothstep(.012f,.042f,zd));let aay=mix(4f,aax,aar);let aaz=1f/aay;if(aai>0f){let _e129=b_xp(zz+(.49803922f*aap),aap,_e74,zh,aaw,aaz);travel_1=_e129;}else{let _e130=b_xg(zz,_e74,zh,aaw);travel_1=.49803922f-_e130;}
let _e132=travel_1;let abb=select(0f,_e132-.49803922f,aai>0f);let abc=zz-(abb*aap);let _e142=u.bi;let abd=_e142.xyz;let abe=dot(zb,abd);if(abe>0f){local_4=zi>0f;}else{local_4=false;}
let _e154=local_4;if _e154{let abf=vec2f(dot(abd,aak),dot(abd,aal))*(aan*zd);let abg=(aaa*abf.x)+(aab*abf.y);let _e165=travel_1;let _e166=b_yf(abc,abg,_e74,zh,aaw,_e165,abe);horizon_1=_e166;}
let abh=yy-(((zj.ca*aao.x)+(zj.cb*aao.y))*(abb*aai));let _e177=horizon_1;let _e178=b_uo(zi,aaj,abe,_e177);return Bcz(abh,abc,_e178);}
fn b_abi(abj:f32)->f32{let abl=1.1f*abj;if(abl<.1f){return(5f*abl)*abl;}
let abm=max(abl-1f,0f);return(abl-.05f)-((5f*abm)*abm);}
fn b_abn(abo:f32,abp:f32)->f32{return clamp(((1.1f*abo)-abp)/.1f,0f,1f);}
fn b_abs(abt:f32)->f32{let abv=clamp(abt,0f,1f);return(((abv*abv)*abv)*(1f-(.5f*abv)))+max(abt-1f,0f);}
fn b_abw(abx:f32,aby:f32,abz:f32)->f32{let acd=max(abz,.001f);if(aby<.001f){return smoothstep(-1f-acd,-1f+acd,abx)*(1f-smoothstep(1f-acd,1f+acd,abx));}
let ace=abx+(.5f*aby);let acf=abx-(.5f*aby);let _e32=b_abs(((ace+1f)+acd)/(2f*acd));let _e39=b_abs(((acf+1f)+acd)/(2f*acd));let acg=_e32-_e39;let _e47=b_abs(((ace-1f)+acd)/(2f*acd));let _e54=b_abs(((acf-1f)+acd)/(2f*acd));let ach=_e47-_e54;return((2f*acd)*(acg-ach))/aby;}
fn b_aci(acj:vec2f,ack:f32,acl:f32,acm:vec2f,acn:vec4f,aco:vec2<i32>)->vec2f{var clear:vec2f=vec2(1f);var y_1:i32;var x_1:i32;var z_1:i32;let acv=.5f*acn.y;let acw=.06f*acn.y;let acx=acv/.8f;let acy=max(1f/max(acn.x,.001f),acw/.3f);let _e24=b_abi(.8f);let ada=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(acw/acy);let adb=vec2(1f-exp(-(ada)));let _e48=b_ef(max(acm.x/min(.5f*acl,acn.y),acm.y/acy));if(_e48<=0f){return adb;}
let add=vec3f((acj*acl)/vec2(acx),ack/acy);let ade=floor(add);let adf=vec2f(-(acj.y),acj.x);let adg=min(i32(ceil(((.5f*acm.x)/acx)+.8f)),aco.x);let adh=fract(add.z);let adi=(((.5f*acm.y)/acy)+.15f)+((1.15f*acw)/acy);let adj=vec2<i32>(max(i32(ceil((adh-adi)-.5f)),-(aco.y)),min(i32(floor((adh+adi)-.5f)),aco.y));if(adj.x>adj.y){return adb*(1f-_e48);}
let adk=acl/acx;y_1=-(adg);loop{let _e111=y_1;if(_e111<=adg){}else{break;}
{x_1=-(adg);loop{let _e115=x_1;if(_e115<=adg){}else{break;}
{let _e118=x_1;let _e120=y_1;let adl=ade.xy+vec2f(f32(_e118),f32(_e120));if(abs(length(adl+vec2(.5f))-adk)>1.5f){continue;}
z_1=adj.x;loop{let _e134=z_1;if(_e134<=adj.y){}else{break;}
{let _e138=z_1;let adm=vec3f(adl,ade.z+f32(_e138));let _e153=b_dw((adm.xy+(vec2f(29f,13f)*adm.z))+vec2f(3.1f,47.9f));let _e165=b_dw((adm.xy+(vec2f(17f,37f)*adm.z))+vec2f(71.3f,23.7f));let _e173=b_abn(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let adq=adm+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let adr=(adq-add)*vec3f(acx,acx,acy);let ads=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let adt=dot(adr.xy,acj)/(acv*ads);let adu=sqrt(max(1f-(adt*adt),0f));if(adu<=0f){continue;}
let adv=(acv*ads)*adu;let adw=(acw*ads)*adu;let adx=dot(adr.xy,adf)/adv;let ady=adr.z/adw;let adz=acm.x/adv;let aea=smoothstep(.58f,1f,abs(adx));let aeb=1f+(((.21f-aea)*.7f)*(1f-smoothstep(.1f,.7f,adz)));let _e242=b_abw(adx,adz,.065f);let _e248=b_abw(ady/aeb,acm.y/(adw*aeb),.15f);let aec=_e242*_e248;let _e251=b_abw(adx,adz,.38f);let _e255=b_abw(ady,acm.y/adw,1f);let aed=_e251*_e255;let _e257=clear;clear=_e257*(vec2(1f)-(vec2f(aec,aed)*_e173));}
continuing{let _e265=z_1;z_1=_e265+1i;}
}
}
continuing{let _e268=x_1;x_1=_e268+1i;}
}
}
continuing{let _e271=y_1;y_1=_e271+1i;}
}
let _e273=clear;return mix(adb,vec2(1f)-_e273,_e48);}
fn b_aee(aef:vec2f,aeg:f32,aeh:f32,aei:vec2f)->f32{let _e6=u.ba;let _e8=b_aci(aef,aeg,aeh,aei,_e6,b_du);let aen=_e8.y;let _e13=u.ba.y;let _e19=u.ba.z;return((.03f*_e13)*_e19)*aen;}
fn b_aeo(aep:vec2f,aeq:f32,aer:f32,aes:vec2f)->f32{var local_5:bool;var local_6:bool;if false{let _e10=u.ba.z;local_5=_e10<=0f;}else{local_5=true;}
let _e14=local_5;if!(_e14){let _e21=u.ba.y;local_6=_e21<=0f;}else{local_6=true;}
let _e25=local_6;if _e25{return 0f;}
let _e27=b_aee(aep,aeq,aer,aes);return _e27;}
fn b_aex(aey:f32,aez:f32)->f32{let _e5=u.ao.x;let _e6=b_ex(aey,_e5,aez);let _e7=b_wy();return _e6*(1f+_e7);}
fn b_afc(afd:vec2f,afe:f32,aff:f32,afg:f32,afh:vec2f,afi:f32)->f32{let _e9=u.ao.x;let _e10=b_gl(_e9);let _e14=u.ao.x;let _e15=b_gp(afd,afe,aff,_e14);let _e16=b_aex(aff,afg);let _e26=textureDimensions(bark_atlas_a,0i);let afs=max(afh.x/_e10.x,afh.y/_e10.y)*f32(_e26.x);let aft=log2(max(max(1f,_e16/.006f),afs));let _e36=b_eo(afd);let _e40=u.bj.x;let _e42=b_xg(_e15,_e36,i32(_e40),aft);return(_e16*_e42)-afi;}
fn b_afv(afw:vec3f,afx:vec3f,afy:vec3f,afz:vec3f,aga:vec3f,agb:vec3f,agc:vec3f,agd:f32,age_1:vec2f,agf:f32,agg:f32,agh:vec2f)->vec3f{var local_7:bool;var walk:f32;var correction:u32=0u;let _e14=u.bh;let agu=normalize(_e14.xyz-agc);let agv=dot(afz,agu);let agw=agu-(afz*agv);let agx=length(agw);if!(agx<.0001f){local_7=agv<=0f;}else{local_7=true;}
let _e30=local_7;if _e30{return afw;}
let agy=cross(agb,afz);let agz=cross(afz,aga);let aha=dot(aga,agy);let ahb=sign(aha)/max(abs(aha),.0000000001f);let ahc=agw/vec3(agx);let ahd=vec2f(dot(ahc,agy),dot(ahc,agz))*ahb;let ahe=max((age_1.x+age_1.y)-agd,0f);let _e54=u.ap.z;walk=((_e54*ahe)*agx)/max(agv,.3f);loop{let _e63=correction;if(_e63<2u){}else{break;}
{let _e66=walk;let ahf=ahd*_e66;let ahg=(afw-(ahf.x*afx))-(ahf.y*afy);let ahh=normalize(ahg.yz);let _e78=b_aeo(ahh,ahg.x,agf,agh);let _e79=b_afc(ahh,ahg.x,agf,agg,agh,_e78);let ahj=max((age_1.x+age_1.y)-_e79,0f);let _e86=walk;let _e90=u.ap.z;walk=mix(_e86,((_e90*ahj)*agx)/max(agv,.3f),.5f);}
continuing{let _e98=correction;correction=_e98+1u;}
}
let _e101=walk;let ahk=ahd*_e101;return(afw-(ahk.x*afx))-(ahk.y*afy);}
fn b_ahl(ahm:vec2f,ahn:vec2f,aho:vec2f,ahp:i32,ahq:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ahw=f32(_e7.x);let ahx=log2(ahw)+(.25f*log2(max(dot(ahn,ahn)*dot(aho,aho),.000000000000000000000001f)));let _e21=b_so(0f);let _e22=b_sr(_e21,ahq,ahw);let ahy=max(_e22,ahx);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ahm,ahy);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_ahz(aia:vec2f,aib:vec2f)->vec4f{var out:vec4f;let aie=vec2f(830f,510f);let _e7=b_id(aia*aie,aib*aie);let aig=_e7.x-.5f;let aih=vec2f(1460f,215f);let aii=aib*aih;let _e21=b_id((aia*aih)+(vec2f(.58f,.09f)*aig),aii);let _e25=b_ef(max(aii.x,aii.y));let ail=_e25*(_e21.x-.5f);let _e37=b_ef(max(aib.x*aie.x,aib.y*aie.y));let ain=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);out=vec4f((.78f*ail)+((.72f*aig)*_e37),ain,0f);let aio=vec2f(1930f,2990f);let aip=aib*aio;let _e67=b_ef(max(aip.x,aip.y));if(_e67>0f){let air=vec2f(.72f*aig,.85f*ail);let _e81=b_id(((aia*aio)+air)+vec2f(37.1f,16.3f),aip);let ait=smoothstep(.68f,.95f,_e81.x);let _e86=out;out=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*ait));}
let _e102=out;return _e102;}
fn b_aiu(aiv:vec2f,aiw:f32,aix:f32,aiy:vec2f,aiz:f32)->vec4f{var skin:vec4f=vec4(0f);let ajf=aiv*aix;let _e17=b_ei(vec2f(dot(ajf,vec2f(319f,248f)),aiw*81f),aiy*vec2f(405f,81f));let ajg=_e17-.5f;if(aiz<1f){let _e27=b_ahz(vec2f(ajf.x,aiw),aiy);skin=_e27*vec4f(1f,-(aiv.y),1f,1f);}
if(aiz>0f){let _e43=b_ahz(vec2f(ajf.y,aiw)+vec2f(.031f,.113f),aiy);let _e44=skin;skin=mix(_e44,_e43*vec4f(1f,aiv.x,1f,1f),aiz);}
let aji=aiw*37f;let _e57=b_dw(vec2f(floor(aji),17f));let ajk=dot(aiv,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ajl=(fract(aji)-(.23f+(.54f*_e57)))+(.032f*ajk);let _e78=skin.x;let ajm=(ajl*38f)+(.46f*_e78);let _e88=b_ef(aiy.y*1600f);let _e91=skin.x;let ajn=(smoothstep(-.32f,.84f,ajk)*_e88)*smoothstep(-.5f,.1f,ajg+_e91);let ajo=1f-smoothstep(0f,1f,abs(ajm));let ajp=1f-smoothstep(0f,1f,abs(ajm-.85f));let _e111=skin;return _e111+vec4f((.56f*ajg)+(ajn*((.39f*ajp)-(.57f*ajo))),0f,(ajn*.18f)*(ajo-ajp),0f);}
fn b_ajq(ajr:vec3f,ajs:Bcz,ajt:f32,aju:Bbx,ajv:vec3f,ajw:f32,ajx:f32,ajy:i32,ajz:vec2f,aka:vec3f,akb:f32,akc:f32,akd:f32)->Bch{var a_1:vec4f=vec4(0f);var b_1:vec4f=vec4(0f);var detail_1:vec4f=vec4(0f);var lean:vec2f;var broad:vec2f=vec2(0f);var normal:vec3f;var fibre:vec3f=vec3(0f);var mf:vec3f=vec3(0f);var pigment_1:vec2f;let akr=normalize(ajr.yz);let aks=ajs.db;let _e16=b_eo(akr);let aku=vec2f(-(akr.y),akr.x);let akv=vec2f(dot(aju.cc,aku),dot(aju.cd,aku));let akw=vec2f(aju.ca.x,aju.cb.x);let akx=((aju.by*akw.y)-(aju.bz*akw.x))*sign((akv.x*akw.y)-(akv.y*akw.x));let aky=aju.cf;let akz=aju.cg;let ala=(aju.by*akw.x)+(aju.bz*akw.y);let alb=max(length(aju.by),length(aju.bz));let alc=smoothstep(.0005f,.002f,alb);let ald=1f-(.82f*alc);let ale=max(length(aju.cc),length(aju.cd));let alf=1f-smoothstep(.24f,.85f,ale);let _e79=textureDimensions(bark_atlas_b);let alg=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(alf<=0f){let alh=textureLoad(bark_atlas_b,vec2(0i),alg);return Bch(ajv,0f,1f,vec4f(alh.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,aks.xy,aky.xy,akz.xy);a_1=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,aks.xy,aky.xy,akz.xy);detail_1=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,aks.zw,aky.zw,akz.zw);b_1=_e133;let _e134=detail_1;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,aks.zw,aky.zw,akz.zw);detail_1=mix(_e134,_e140,_e16);}
if(alf<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),alg);let _e148=detail_1;detail_1=mix(_e147,_e148,alf);}
let _e151=a_1;let _e152=b_1;let alj=mix(_e151,_e152,_e16);let _e154=b_wq(ajt);let all_=mix((.45f*alf)*(1f-alc),1f,_e154);let _e163=b_er(ajt,ajw);let alm=(alf*_e154)*_e163;let aln=alj.z-.5019608f;let _e170=a_1.x;let _e175=b_1.x;let alo=vec2f(mix(-(akr.y)*(_e170-.5019608f),akr.x*(_e175-.5019608f),_e16),alj.y-.5019608f)*2.007874f;let alp=akx-(ajv*dot(ajv,akx));let alq=alp*inverseSqrt(max(dot(alp,alp),.000000000000000000000001f));let alr=cross(ajv,alq);let als=alr*sign(dot(alr,ala));let alt=sqrt(max(.02f,1f-dot(alo,alo)));let alu=(alf*all_)*(.32f+(.24f*smoothstep(.01f,.05f,ajt)));let alv=smoothstep(0f,.002f,ajw);let _e216=u.bh;let alw=abs(dot(ajv,normalize(_e216.xyz-aka)));let alx=mix(.18f,1f,smoothstep(.1f,.58f,alw));let aly=mix(.32f,1f,smoothstep(.1f,.54f,alw));let alz=max(alm,alu)*mix(.32f,ajx,alv);lean=alo*(alz*alx);if(akc>0f){let _e244=b_sy(akd,ajw);let ama=(akc*alf)*max(_e244-alz,0f);if(_e16<1f){let _e257=b_ahl(aks.xy,aky.xy,akz.xy,ajy,ajw);broad=_e257*vec2f(-(akr.y),1f);}
if(_e16>0f){let _e265=broad;let _e269=b_ahl(aks.zw,aky.zw,akz.zw,ajy,ajw);broad=mix(_e265,_e269*vec2f(akr.x,1f),_e16);}
let _e275=lean;let _e276=broad;lean=_e275+(_e276*ama);}
let _e281=lean.x;let _e285=lean.y;normal=normalize(((ajv*alt)+(alq*_e281))+(als*_e285));let _e290=b_gl(ajw);let amc=abs(aky)+abs(akz);let amd=max(1.15f*ajz.x,.00001f);let _e308=b_ef(alb/amd);let ame=(((ajz.y*alf)*all_)*smoothstep(0f,.001f,ajz.x))*_e308;if(ame>0f){if(_e16<1f){let _e319=b_iw(aks.xy,amd,amc.xy,_e290);fibre=_e319*vec3f(1f,-(akr.y),1f);}
if(_e16>0f){let _e330=b_iw(aks.zw,amd,amc.zw,_e290);let amf=_e330*vec3f(1f,akr.x,1f);let _e336=fibre;fibre=mix(_e336,amf,_e16);}
let _e338=fibre;fibre=_e338*ame;let _e341=detail_1.z;let _e343=fibre.x;detail_1.z=_e341+(.28f*_e343);let _e347=normal;let _e349=fibre.y;let _e352=fibre.z;normal=normalize(_e347-(.3f*((alq*_e349)+(als*_e352))));}
let _e361=u.bh;let amg=length(_e361.xyz-aka);let amh=((((1f-smoothstep(1.4f,2.35f,amg))*(1f-smoothstep(.0007f,.0016f,alb)))*smoothstep(.18f,.55f,alw))*alf)*all_;if(amh>0f){if(_e16<1f){let _e391=b_js(aks.xy,amc.xy,alb,alv,akb,_e290);mf=_e391*vec3f(1f,-(akr.y),1f);}
if(_e16>0f){let _e402=b_js(aks.zw,amc.zw,alb,alv,akb,_e290);let ami=_e402*vec3f(1f,akr.x,1f);let _e408=mf;mf=mix(_e408,ami,_e16);}
let amj=smoothstep(.004f,.02f,ajw);let amk=((amh*mix(.24f,.56f,alm))*mix(.32f,1f,amj))*(1f-(.44f*akb));let _e427=detail_1.z;let _e431=mf.x;detail_1.z=_e427+((.42f*amk)*_e431);let _e435=detail_1.w;let _e441=mf.x;detail_1.w=_e435+((mix(.26f,.64f,amj)*amk)*_e441);let _e444=normal;let _e448=mf.y;let _e451=mf.z;normal=normalize(_e444-((.86f*amk)*((alq*_e448)+(als*_e451))));}
let _e459=detail_1;pigment_1=(2f*all_)*(_e459.zw-vec2(.5019608f));let _e470=b_ef(alb*880f);let aml=((1f-_e154)*alf)*_e470;if(aml>0f){let amm=vec2f(ajt*(length(aju.cc)+length(aju.cd)),abs(akw.x)+abs(akw.y));let _e487=b_aiu(akr,ajr.x,ajt,amm,_e16);let _e488=normal;normal=normalize(_e488-((aml*alx)*((alq*_e487.y)+(als*_e487.z))));let _e499=pigment_1.x;pigment_1.x=_e499+(aml*(_e487.x+_e487.w));}
let _e505=normal;let _e513=detail_1;let _e516=pigment_1.x;let _e518=pigment_1.y;return Bch(_e505,((aln*alz)*alv)*aly,mix(1f,alj.w,alz*aly),vec4f(_e513.xy,_e516,_e518*ald));}
fn b_amo(amp:vec3f,amq:f32,amr:Bch,ams:Bbx,amt:vec2f,amu:vec3f,amv:f32,amw:f32,amx:vec4f,amy:f32)->Bcm{var dash:vec2f=vec2(0f);var local_8:bool;let anj=normalize(amp.yz);if(amx.z>0f){local_8=amx.y>0f;}else{local_8=false;}
let _e24=local_8;if _e24{let _e28=b_aci(anj,amp.x,amq,amt,amx,b_dv);dash=amx.z*_e28;}
let ank=1f-smoothstep(.24f,.85f,max(length(ams.cc),length(ams.cd)));let anl=mix(1f,.89f,amw*ank)-(.12f*amr.cl.z);let anm=vec3f(1.16f,1f,.76f)*amr.cl.z;let _e65=dash.x;let ann=(amu*max(vec3(.16f),vec3(1f)+anm))*(1f+(amx.w*_e65));let _e74=dash.y;let ano=(-.03f*amx.y)*_e74;let _e87=b_eo(anj);return Bcm(amr,ann,clamp(amv*anl,.04f,1f),0f,amr.ck*(1f-(.12f*amy)),ano,1f,0f,ams.ce,_e87,abs(ams.cf)+abs(ams.cg),0f);}
fn b_anp(anq:f32,anr:f32,ans:f32)->f32{let anw=max(ans,0f);let anx=((.5208f*exp(-1.744f*anw))+((anq*.2839f)*exp(-2.376f*anw)))+((anr*.3891f)*exp(-1.619f*anw));let any_=((.754f*exp(-1.64f*anw))+((anq*.5795f)*exp(-2.4f*anw)))+((anr*.3038f)*exp(-1.44f*anw));let _e46=u.be.x;return mix(anx,any_,_e46);}
fn b_anz(aoa:f32,aob:f32)->f32{return select(aoa,aoa+(.5f*aob),b_dt);}
fn b_aoe(aof:f32,aog:f32)->f32{return aof*aog;}
fn b_aoj(aok:f32)->f32{let _e8=b_dw(vec2f(aok*53f,(aok*131f)+11f));return _e8;}
fn b_aom(aon:f32,aoo:f32,aop:f32,aoq:f32)->f32{let aov=aoo-aon;let aow=sqrt(max((aoq*aoq)-((.6f*aov)*aov),0f))/aov;if(aow<.001f){return smoothstep(aon,aoo,aop);}
let aox=(aop-aon)/aov;let _e22=b_abs(aox+(.5f*aow));let _e26=b_abs(aox-(.5f*aow));return(_e22-_e26)/aow;}
fn b_aoy(aoz:f32,apa:f32,apb:f32,apc:f32,apd:vec3f,ape:f32,apf:f32)->f32{let _e8=b_aom(apb,apb+apc,aoz,apa);let apo=clamp((aoz-apb)/(apb+(2f*apc)),0f,1f);let _e21=b_aom(apb+apc,apb+(2.2f*apc),aoz,apa);let app=_e8*(1f-_e21);return(((_e8*ape)+((apd.x*apo)*_e8))+((apd.y*app)*ape))+(((apd.z*1f)*app)*smoothstep(0f,.25f,apf));}
fn b_apq(apr:vec2f,aps:f32,apt:f32,apu:f32,apv:vec2f,apw:vec2f,apx:vec4f,apy:vec3f)->Bdd{var edge:f32;var relief:f32;let aqh=apy.x;let aqi=apx.z;let aqj=apx.w;let aqk=select(0f,apy.z,b_dt);let _e15=b_anz(aqj,aqk);let _e17=b_anp(aqi,_e15,apy.y);let _e19=b_aoe(apx.x,apu);let aqn=Bdd(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aqn;}
let aqo=_e19*(1f+max(apx.y,0f));let aqp=1f+(3f*aqk);let aqq=_e19*aqp;let aqr=max(apv.x,apv.y)/_e19;let aqs=1f+max(apx.y,0f);let aqt=vec3f((apr*apt)/vec2(aqq),aps/aqo);let _e71=b_ei(vec2f(dot(aqt.xy,vec2f(.9f,-.7f)),aqt.z*1.3f),vec2f((apv.x*1.14f)/aqq,(apv.y*1.3f)/aqo));let _e90=b_ei(vec2f(dot(aqt.xy,vec2f(-.6f,1.1f)),aqt.z*1.1f),vec2f((apv.x*1.3f)/aqq,(apv.y*1.1f)/aqo));let aqu=vec2f(_e71,_e90);let aqv=(aqt+vec3f(.9f*(apw-vec2(.5f)),.45f*((apw.x+apw.y)-1f)))+(.55f*vec3f(aqu.x-.5f,aqu.y-.5f,.5f*(aqu.x-aqu.y)));let aqw=vec3f(aqp,aqp,aqs);let _e123=b_vf(aqv,aqw,false);let _e125=b_aoj(_e123.ai);let aqz=(2f*_e125)-1f;let ara=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.aj,-1f,1f);let arb=1f+(aqh*((.4f*aqz)+(.75f*ara)));let arc=.2f*max(apy.y,0f);let ard=vec3f(aqi,aqj,aqk);edge=_e123.ah;let _e158=edge;let _e163=b_aoy(_e158,aqr,arc+.012f,.14f,ard,arb,_e123.aj);relief=_e163;let _e168=u.be.x;if(_e168>0f){let are=vec2f(apv.x/aqq,apv.y/_e19)*8f;let _e188=b_ei(vec2f(dot(aqt.xy,vec2f(.8f,-.6f)),aqt.z*aqs)*8f,are);let _e203=b_ei((vec2f(dot(aqt.xy,vec2f(-.6f,.8f)),aqt.z*aqs)*8f)+vec2f(17.3f,29.1f),are);let _e204=edge;let arh=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_aoy(arh,aqr,arc+.006f,.06f,ard,arb,_e123.aj);let _e216=relief;let _e220=u.be.x;relief=mix(_e216,_e215,_e220);let _e222=edge;let _e226=u.be.x;edge=mix(_e222,arh,_e226);}
let _e228=edge;let arj=clamp(_e228/max(aqr,.00001f),0f,1f);let _e235=relief;let _e245=edge;return Bdd(_e235,mix(.5f,_e125,arj),_e125,select(vec3(.5f),aqv+(_e123.ak/aqw),b_dt),clamp(.5f+(_e245/max(aqr,.15f)),.5f,1f));}
fn b_ark(arl:vec3f)->f32{let arn=floor(arl);let _e9=b_dw(arn.xy+(vec2f(37f,17f)*arn.z));let _e21=b_dw((arn.xy+(vec2f(11f,29f)*arn.z))+vec2f(53.1f,91.7f));let _e28=b_aoj(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_arq(arr:vec2f,ars:f32,art:f32,aru:f32,arv:vec2f,arw:vec4f,arx:vec3f)->vec3f{var local_9:bool;var local_10:bool;var local_11:bool;if!(arw.x<=0f){local_9=aru<=0f;}else{local_9=true;}
let _e16=local_9;if!(_e16){local_10=art<=aru;}else{local_10=true;}
let _e22=local_10;if _e22{return vec3f(.5f,0f,0f);}
let asf=.3f+(.7f*smoothstep(2.5f,20f,art/aru));let _e41=b_ef(max(arv.x,arv.y)/(arw.x*asf));let ash=smoothstep(1f,2.5f,art/aru)*smoothstep(0f,.002f,min(arw.x,aru));let asi=arx.z*ash;if(_e41<=0f){let _e56=b_abi(asi);return vec3f(.5f,_e56,0f);}
let asj=(arr*art)/vec2(aru);let _e65=b_apq(asj,ars,aru,asf,arv,vec2(.5f),arw,arx);let _e69=b_anz(arw.w,arx.z);let _e71=b_anp(arw.z,_e69,arx.y);let asm_=mix(.5f,_e65.df,ash*_e41);let asn=(_e65.de-_e71)*_e41;if false{local_11=arx.z<=0f;}else{local_11=true;}
let _e86=local_11;if _e86{return vec3f(asm_,0f,asn);}
let _e90=b_ark(_e65.dh);let _e91=b_abn(asi,_e90);let _e93=b_abn(asi,_e65.dg);let asp=mix(_e91,_e93,_e65.di);let _e96=b_abi(asi);return vec3f(asm_,mix(_e96,asp,_e41),asn);}
fn b_asq(asr:vec3f,ass:vec3f)->vec3f{let _e4=u.bb;let asv=mix(asr,_e4.xyz,ass.z);let _e11=u.ba.w;let asw=asv*(1f+(_e11*ass.y));let _e19=u.az;return mix(asw,_e19.xyz,ass.x);}
fn b_asx(asy:f32,asz:f32,ata:vec3f,atb:f32,atc:f32,atd:f32,ate:f32,atf:f32,atg:f32,ath:f32,ati:vec2f,atj:f32,atk:vec2f,atl:f32)->Baa{var weather:Baa;let _e16=u.bi;let aua=dot(ata,_e16.xyz);let _e20=b_nq(asy,asz,ata.y,aua,atb,atc,atd,ate,atf,atg,ath,ati,atj,atk);weather=_e20;let _e24=weather.ad;let _e25=b_ps(_e24,atl);weather.ad=_e25;let _e26=weather;return _e26;}
fn b_aub(auc:Bch,aud:f32,aue:f32,auf:f32,aug:f32,auh:f32,aui:f32)->f32{let _e12=b_ra(auc.cj,auc.cl.x,auc.cl.z,aud,aue,auf,aug,auh,aui);return _e12;}
fn b_auq(aur:Bcm,aus:Bcm,aut:f32)->Bcm{let aux=Bch(normalize(mix(aur.cn.ci,aus.cn.ci,aut)),mix(aur.cn.cj,aus.cn.cj,aut),mix(aur.cn.ck,aus.cn.ck,aut),mix(aur.cn.cl,aus.cn.cl,aut));return Bcm(aux,mix(aur.co,aus.co,aut),mix(aur.cp,aus.cp,aut),mix(aur.cq,aus.cq,aut),mix(aur.cr,aus.cr,aut),mix(aur.cs,aus.cs,aut),mix(aur.ct,aus.ct,aut),mix(aur.cu,aus.cu,aut),mix(aur.cv,aus.cv,aut),mix(aur.cw,aus.cw,aut),mix(aur.cx,aus.cx,aut),mix(aur.cy,aus.cy,aut));}
fn b_auy(auz:Bbr,ava:Bbx,avb:vec2f,avc:f32)->Bcm{var mottle:f32=1f;var local_12:bool;var hit:Bcz;var surface:vec3f;var local_13:bool;var local_14:bool;var local_15:bool;var sample:Bch;var shoot:Bcm;var dash_1:vec2f=vec2(0f);var local_16:bool;var local_17:bool;var bark:vec3f;var own:f32;var plate_lip:f32;var visibility:f32;var rough:f32;let avh=normalize(auz.bs);let avi=auz.bv.x;let avj=normalize(auz.bu.yz);let avk=avj*avi;let avl=ava.by;let avm=ava.bz;let avn=ava.ca;let avo=ava.cb;let _e19=u.aq.x;let avp=max(_e19,.0001f);let _e27=u.aq.x;if(_e27>0f){let _e35=u.aq.y;local_12=_e35>0f;}else{local_12=false;}
let _e39=local_12;if _e39{let _e51=b_ei(vec2f(dot(avk,vec2f(.8f,.6f)),auz.bu.x)/vec2(avp),avb/vec2(avp));let _e52=mottle;let _e56=u.aq.y;mottle=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_wi(avi,max(auz.bv.y,0f));let _e68=b_wn(_e67);let _e71=u.an;let _e75=u.aw;let avt=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.av.w;let _e82=b_fx(avi,_e81);let _e85=u.av;let avv=mix(avt,_e85.xyz,_e82);let _e88=b_wq(avi);let _e92=u.ao.x;let _e93=b_gc(_e92,_e68);let _e97=u.ao.x;let avy=smoothstep(1f,2.5f,avi/max(_e97,.0001f));let _e104=b_wt(avi,_e68);let _e105=b_wz(avi,_e68,_e104);let awa=_e88*_e105;let awb=max(auz.bt.y,0f);let awc=avc*smoothstep(1.8f,3.5f,awb/max(avi,.000001f));let _e121=u.ba.z;let _e125=u.ba.y;let _e133=u.ba.x;let awd=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.bb.w;let awe=saturate(awd+_e141);let _e146=b_vt();let _e153=u.ao.x;let _e157=u.bj.x;let _e162=u.ap.y;let _e163=b_yx(auz.bu,avi,auz.bt,avh,avb,awa,_e68*_e146,auz.bw.z,_e153,i32(_e157),_e162,ava);hit=_e163;let _e166=hit.da;surface=mix(_e166,auz.bu,awe*.9f);let _e174=u.bh;let awf=distance(_e174.xyz,auz.bt);if b_dt{local_13=_e88>0f;}else{local_13=false;}
let _e184=local_13;if _e184{local_14=awd>0f;}else{local_14=false;}
let _e190=local_14;if _e190{let _e196=u.ap.z;local_15=_e196>0f;}else{local_15=false;}
let _e200=local_15;if _e200{let _e203=u.bh;let awg=dot(avh,normalize(_e203.xyz-auz.bt));let awh=max(avb.x,avb.y);let _e215=u.ba.y;let _e222=u.ap.z;let awi=((.03f*_e215)*awd)*_e222;let _e232=b_ef(awh/max(awi,.00000001f));let awj=(((1f-smoothstep(3f,8f,awf))*_e232)*smoothstep(.24f,.65f,awg))*avy;if(awj>0f){let _e241=surface;let awk=normalize(_e241.yz);let _e245=surface.x;let _e246=b_aeo(awk,_e245,avi,avb);if(_e246>0f){let _e250=surface.x;let _e252=b_afc(awk,_e250,avi,_e68,avb,0f);let _e253=surface;let _e258=b_afv(_e253,avn,avo,avh,avl,avm,auz.bt,_e252-_e246,vec2f(_e252,0f),avi,_e68,avb);let _e259=surface;surface=mix(_e259,_e258,awj);}
}
}
let _e262=hit;let _e266=u.ao.x;let _e273=u.bj.x;let _e277=u.bf;let _e282=b_ajq(auz.bu,_e262,avi,ava,avh,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,auz.bt,mix(1f,awe,_e88),_e104,awa);sample=_e282;if(_e88<1f){let _e288=sample;let _e289=mottle;let _e294=u.an.w;let _e297=u.ba;let _e298=b_amo(auz.bu,avi,_e288,ava,avb,avv*_e289,_e294,_e82,_e297,avc);shoot=_e298;if(_e88<=0f){let _e301=shoot;return _e301;}
}
let _e302=surface;let awo=normalize(_e302.yz);let _e308=u.ba.y;let awp=((.05f*_e308)*awd)*smoothstep(.55f,1.2f,awf);let awq=max(avb,vec2(awp));let _e319=surface.x;let _e323=u.ao.x;let _e326=u.bd;let _e329=u.ap;let _e334=u.bb.w;let _e336=b_arq(awo,_e319,avi,_e323,awq,_e326,vec3f(_e329.xw,_e334));if b_dt{let _e346=u.ba.z;local_16=_e346>0f;}else{local_16=false;}
let _e350=local_16;if _e350{let _e356=u.ba.y;local_17=_e356>0f;}else{local_17=false;}
let _e360=local_17;if _e360{let _e364=u.ba.z;let _e366=surface.x;let _e369=u.ba;let _e371=b_aci(awo,_e366,avi,awq,_e369,b_dv);dash_1=_e364*_e371;}
let _e375=sample.cl.y;let _e379=u.az.w;let aws=_e375*_e379;let _e382=dash_1.x;let _e385=b_asq(avv,vec3f(aws,_e382,_e336.y));bark=_e385;let _e388=sample.cj;let awt=max(_e388,0f);let _e392=sample.cj;let awu=max(-(_e392),0f);let _e396=bark;let awv=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bark;let _e407=u.at;let aww=(vec3(awv)-_e403)+_e407.xyz;let _e412=u.bi;let awx=smoothstep(-.45f,.65f,-(dot(avh,_e412.xyz)));let _e421=u.bi;let awy=saturate(.5f-(.5f*dot(avh,_e421.xyz)));let awz=awy*mix(.55f,1f,1f-smoothstep(0f,2.5f,awb));let _e438=bark;let _e441=u.ar;let _e446=u.ar.w;let _e452=u.as_;let _e457=u.as_.w;let _e462=u.at.w;let _e469=u.au;let _e474=u.au.w;let axa=((_e438+((_e441.xyz*_e446)*awu))+(((_e452.xyz*_e457)+(aww*_e462))*awt))+((_e469.xyz*_e474)*awz);let _e481=u.ap.x;own=_e481*((2f*_e336.x)-1f);let _e490=sample.cj;let axb=smoothstep(-.18f,.14f,_e490);let axc=smoothstep(.015f,.003f,max(avb.x,avb.y));plate_lip=_e336.z;let _e504=plate_lip;let _e509=own;let axd=vec3(1f+((.1f*avy)*_e504))+(((_e509*mix(.28f,.62f,axb))*mix(1f,.45f,axc))*vec3f(.32f,.27f,.19f));let axe=1f-smoothstep(0f,.22f+avi,awb);let _e530=mottle;let _e532=sample.ck;let _e536=u.an.w;let _e544=u.bg.x;let _e545=b_asx(awb,avi,avh,_e530,awu,_e532,awc,_e536,aws,auz.bw.x,avk,auz.bu.x,avb,_e544);let axg=_e545.ae;let _e549=sample.cl.z;let _e555=u.aq.y;let _e561=u.aq.x;let _e568=sample.cl.w;let axh=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=mottle;let axi=saturate((((axa*axd)*_e572)*axh)*_e545.ab)*(1f-(.28f*axg));let axj=mix(axi,_e545.ac,_e545.ad);if(_e545.ad>.001f){let axk=normalize(avh+vec3f(0f,.48f,0f));let _e597=sample.ci;sample.ci=normalize(mix(_e597,axk,.52f*_e545.ad));}
let axl=max(axe,awc);let _e605=sample.ck;let _e609=u.aq.z;visibility=_e605*(1f-(_e609*axl));let _e618=u.bd.x;let _e624=u.bb.w;let _e626=plate_lip;let axm=((.018f*_e618)*_e624)*_e626;let _e631=u.ba.y;let _e635=dash_1.y;let axn=avy*(((-.03f*_e631)*_e635)+axm);let _e639=sample;let _e643=u.an.w;let _e647=u.ao.z;let _e648=b_aub(_e639,_e643,_e647,_e68,_e67,aws,axg);rough=_e648;let _e650=rough;rough=mix(_e650,.95f,.85f*_e545.ad);let _e659=u.ao.x;let _e660=b_er(avi,_e659);let _e664=u.ao.x;let axo=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,awe));let _e675=sample;let _e676=rough;let _e677=visibility;let _e679=hit.dc;let _e681=hit.db;let _e682=b_eo(avj);let axp=Bcm(_e675,axj,_e676,aws,_e677,axn,_e679,axo,_e681,_e682,abs(ava.cf)+abs(ava.cg),_e545.ad);if(_e88<1f){let _e692=shoot;let _e693=b_auq(_e692,axp,_e88);return _e693;}
return axp;}
fn b_axq(axr:vec3f,axs:vec3f,axt:vec3f,axu:Bch,axv:f32,axw:f32,axx:f32,axy:f32,axz:f32,aya:vec4f,ayb:f32,ayc:vec4f,ayd:vec4f,aye:f32,ayf:f32,ayg:f32,ayh:vec2f,ayi:f32)->Bdj{var n:vec3f;var pigment_2:vec3f;var rough_1:f32;var diffuse:f32=1f;var mirror:f32;var cavity_depth:f32=0f;var total_lichen:f32;var direct:vec3f;var local_18:bool;let _e20=u.bi;let azb=_e20.xyz;let _e24=u.bh;let azc=_e24.xyz-axs;let azd=length(azc);let aze=normalize(azc);let azf=1f-smoothstep(24f,36f,azd);n=axr;pigment_2=axt;rough_1=axv;mirror=axw;total_lichen=axy;if(azf>0f){cavity_depth=saturate(-2.4f*axu.cj)*azf;let azg=dot(axt,vec3f(.3f,.6f,.1f));let _e55=pigment_2;let _e60=rough_1;let _e61=b_px(_e55,axu.cj,axu.ck,axu.cl.w,axz,azf,_e60,ayd,aye);pigment_2=_e61.xyz;rough_1=_e61.w;let _e70=n;let azi=(((((axz*(1f-smoothstep(5.5f,8.5f,azd)))*smoothstep(.24f,.56f,abs(dot(_e70,aze))))*smoothstep(.008f,.095f,axu.cj))*smoothstep(.55f,.88f,axu.ck))*(1f-(.85f*ayf)))*azf;if(azi>.005f){let _e95=b_gl(ayg);let _e98=b_my(aya,ayb,ayc,axu.cl.w,_e95,ayh,ayi);let azl=_e98.x*azi;if(azl>.001f){let azm=vec3f(.26f,.29f,.23f)*clamp((azg*2f)+.42f,.48f,1.25f);let _e115=pigment_2;pigment_2=mix(_e115,azm,.6f*azl);let _e119=total_lichen;total_lichen=max(_e119,azl);let _e130=n.y;let azn=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=n;let azo=normalize(cross(azn,_e135));let _e138=n;let azp=cross(_e138,azo);let azq=(.22f*azi)*(1f-smoothstep(2f,5f,azd));let _e148=n;n=normalize(_e148-(azq*((azo*_e98.y)+(azp*_e98.z))));}
}
let azr=clamp(ayd.w*smoothstep(.01f,.25f,-(axu.cj)),0f,1f);let _e167=cavity_depth;let azs=(_e167*smoothstep(.58f,.84f,axv))*(1f-(.75f*azr));let _e177=cavity_depth;let azt=_e177*(1f-smoothstep(.58f,.8f,axv));let _e184=rough_1;let _e185=total_lichen;rough_1=saturate(_e184+(azf*(((.14f*_e185)-(.1f*axu.cl.z))-(.08f*axu.cl.w))));let _e201=rough_1;let _e202=total_lichen;rough_1=mix(_e201,.96f,saturate(.8f*_e202));let _e208=rough_1;rough_1=mix(_e208,.95f,saturate(.85f*ayf));let _e214=rough_1;rough_1=mix(_e214,.94f,azs);let _e217=rough_1;rough_1=mix(_e217,.55f,.65f*azt);let _e222=mirror;mirror=max(_e222,.03f*azt);let _e226=mirror;let _e231=total_lichen;mirror=_e226*(((1f-(.86f*azs))*(1f-(.82f*_e231)))*(1f-(.88f*ayf)));let _e243=n;let _e244=rough_1;let _e245=b_kx(_e243,aze,azb,_e244);diffuse=mix(1f,_e245,azf);}
let _e248=pigment_2;let _e249=diffuse;direct=_e248*_e249;let _e252=n;let azu=dot(_e252,azb);let _e254=n;let azv=dot(_e254,aze);let azw=1f-saturate(azv);let _e259=rough_1;let _e265=cavity_depth;let azx=((smoothstep(.62f,.94f,_e259)*axu.ck)*(1f-(.85f*_e265)))*azf;let azy=(ayf*.92f)*azf;let azz=max(azx,azy);let _e276=pigment_2;let baa=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bab=vec3f(.18f,.24f,.06f);let bac=mix(baa,bab,saturate(ayf*1.15f));let bad=mix(.11f,.24f,ayf);let bae=bac*((pow(azw,mix(4.2f,3f,ayf))*azz)*bad);if(min(azu,azv)>0f){local_18=axx>0f;}else{local_18=false;}
let _e314=local_18;if _e314{let baf=normalize(azb+aze);let _e317=n;let bag=saturate(dot(_e317,baf));let _e320=mirror;if(_e320>0f){let bah=1f-saturate(dot(baf,aze));let bai=((((bah*bah)*bah)*bah)*bah)*smoothstep(0f,.02f,axw);let _e335=mirror;let baj=mix(_e335,1f,bai)*(1f-((azf*saturate(-3f*axu.cj))*.7f));let _e348=rough_1;let _e349=rough_1;let bak=max(.08f,_e348*_e349);let bal=1f-((bag*bag)*(1f-(bak*bak)));let bam=bak*bak;let ban=vec2f(azu,azv)*sqrt(vec2(bam)+((1f-bam)*vec2f(azv*azv,azu*azu)));let bao=.5f/max(ban.x+ban.y,.000001f);let bap=((bak*bak)*bao)/(bal*bal);let _e383=direct;direct=mix(_e383,vec3(bap),baj);}
if(azz>.001f){let _e391=b_lm(mix(.55f,.72f,ayf),bag);let bar=.25f/max((azu+azv)-(azu*azv),.12f);let bas=(((pow(azw,mix(3f,2.4f,ayf))*_e391)*bar)*azz)*mix(.14f,.26f,ayf);let _e410=direct;direct=_e410+(bac*bas);}
}
let _e413=pigment_2;let _e414=direct;let _e415=rough_1;let _e416=mirror;let _e417=n;return Bdj(_e413,_e414,_e415,_e416,bae,_e417);}
fn tree_bark(bat:vec3f,bau:vec4f,bav:vec3f,baw:vec3f,bax:vec3f,bay:mat4x4f,baz:mat4x4f,bba:mat4x4f,bbb:mat4x4f,bbc:mat4x4f)->mat4x4f{let bbn=vec4(0f);u=Bam(bay[0],bay[1],bay[2],bay[3],baz[0],baz[1],baz[2],baz[3],bba[0],bba[1],bba[2],bba[3],bbb[0],bbb[1],bbb[2],bbb[3],bbc[0],bbc[1],bbc[2],bbc[3],vec4f(baw,1f),vec4f(bax,0f),vec4(0u),bbn,bbn,bbn,bbn,bbn,bbn,bbn);let bbo=bau.w;let bbp=normalize(bau.yz);let bbq=bbp*bbo;let bbr=Bbr(bav,bat,vec3f(bau.x,bbp),vec4f(bbo,bat.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bbq);let _e57=dpdy(bbq);let _e61=fwidth(bau.x);let bbs=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.ao.x;let _e70=b_vt();let bbt=smoothstep(.012f,.032f,_e66)*_e70;let _e76=u.ao.x;let _e80=u.ao.x;let _e81=b_er(bbo,_e80);let _e83=b_vv(bat,bbr.bu,bbo,_e76,_e81*bbt);let _e85=b_auy(bbr,_e83,bbs,0f);let _e94=u.bc.x;let _e103=u.ay;let _e107=u.at.w;let _e112=u.ao.x;let _e114=b_axq(_e85.cn.ci,bat,_e85.co,_e85.cn,_e85.cp,_e94,0f,_e85.cq,_e85.cu,_e85.cv,_e85.cw,_e85.cx,_e103,_e107,_e85.cy,_e112,bbq,bau.x);let bbx=max(-(_e85.cn.cj),0f);let bby=max(dot(_e114.dp,bax),0f);let _e127=u.ap.y;let bbz=1f-(_e127*min(1f,bbx*(2.1f-(1.45f*bby))));return mat4x4f(vec4f(_e114.dk,_e114.dm),vec4f(_e114.dp,_e85.cr),vec4f(_e85.ct*bbz,_e114.dn,0f,0f),bbn);}`;
