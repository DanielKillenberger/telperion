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
fn b_vt(vu:f32)->f32{return smoothstep(.012f,.032f,vu);}
fn b_vw()->f32{let _e3=u.ba.z;let _e7=u.ba.y;let _e15=u.ba.x;let vx=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.bb.w;return 1f-smoothstep(.08f,.35f,saturate(vx+_e23));}
fn b_vy(vz:vec3f,wa:vec3f,wb:f32,wc:f32,wd:f32)->Bbx{let wj=normalize(wa.yz);let _e8=b_hi(wj,wa.x,wb,wc,wd);let _e9=dpdx(vz);let _e10=dpdy(vz);let _e11=dpdx(wa);let _e12=dpdy(wa);let _e13=dpdx(wj);let _e14=dpdy(wj);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Bbx(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn b_wl(wm:f32,wn:f32)->f32{let _e5=u.ax.x;let _e9=u.ax.y;let _e13=u.ax.z;let _e17=u.ax.w;let _e18=b_fg(wm,wn,_e5,_e9,_e13,_e17);return _e18;}
fn b_wq(wr:f32)->f32{var local_3:bool;let _e4=u.ao.w;let _e8=u.ao.w;let _e12=u.aw.w;let _e17=u.ax.x;if!(_e17>0f){let _e26=u.ax.z;local_3=_e26>0f;}else{local_3=true;}
let _e30=local_3;return select(_e4,mix(_e8,_e12,wr),_e30);}
fn b_wt(wu:f32)->f32{return smoothstep(.004f,.015f,wu);}
fn b_ww(wx:f32,wy:f32)->f32{let _e5=u.ao.x;let _e6=b_vw();let _e8=b_sh(wx,_e5,wy*_e6);return _e8;}
fn b_xb()->f32{let _e3=u.bd.x;let _e12=u.bd.z;let _e16=u.bd.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn b_xc(xd:f32,xe:f32,xf:f32)->f32{let _e6=u.ao.x;let _e10=u.ap.z;let _e11=b_xb();let _e18=b_rv(xd,_e6,xe,_e10*(1f+(_e11*(1f-xf))));return _e18;}
fn b_xj(xk:vec4f,xl:f32,xm:i32,xn:f32)->f32{var h_1:f32=0f;if(xl<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,xk.xy,xn);h_1=_e11.z;}
if(xl>0f){let _e15=h_1;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,xk.zw,xn);h_1=mix(_e15,_e19.z,xl);}
let _e22=h_1;return _e22-.5019608f;}
fn b_xs(xt:vec4f,xu:vec4f,xv:f32,xw:i32,xx:f32,xy:f32)->f32{var gap:f32;var travel:f32=0f;var i:i32=1i;let _e7=b_xj(xt,xv,xw,xx);gap=.49803922f-_e7;loop{let _e14=travel;if(_e14<1f){}else{break;}
{let _e17=i;let yg=min(1f,f32(_e17)*xy);let _e25=b_xj(xt-(yg*xu),xv,xw,xx);let yh=(.49803922f-yg)-_e25;if(yh<=0f){let _e29=gap;let _e30=travel;let _e31=b_tv(_e29,yh,_e30,yg);travel=_e31;break;}
gap=yh;travel=yg;}
continuing{let _e33=i;i=_e33+1i;}
}
let _e35=travel;return _e35;}
fn b_yi(yj:vec4f,yk:vec4f,yl:f32,ym:i32,yn:f32,yo:f32,yp:f32)->f32{var horizon:f32=0f;var i_1:i32=1i;let yx=.49803922f-yo;loop{let _e13=i_1;if(_e13<=3i){}else{break;}
{let _e16=i_1;let _e17=i_1;let yy=.075f*f32(_e16*_e17);let _e24=b_xj(yj+(yy*yk),yl,ym,yn);let _e25=horizon;let _e26=b_ue(_e24,yx,yy,yp);horizon=max(_e25,_e26);}
continuing{let _e29=i_1;i_1=_e29+1i;}
}
let _e31=horizon;return _e31;}
fn b_za(zb:vec3f,zc:f32,zd:vec3f,ze:vec3f,zf:vec2f,zg:f32,zh:f32,zi:f32,zj:f32,zk:i32,zl:f32,zm:Bbx)->Bcz{var travel_1:f32=0f;var horizon_1:f32=0f;var local_4:bool;let zz=zm.by;let aaa=zm.bz;let aab=normalize(zb.yz);let aac=zm.ce;let aad=zm.cf;let aae=zm.cg;let _e21=u.bh;let aaf=_e21.xyz-zd;let aag=normalize(aaf);let aah=dot(aag,ze);let aai=max(zf.x,zf.y);let aaj=length(aaf);let _e30=b_sh(zc,zj,zh);let _e36=b_se(zh);let _e37=b_td(aaj,zg,aai,zc,zj,aah,_e36);let aal=(1f-(_e30*(1f-zi)))*_e37;let _e44=b_ef(aai/max(.84f*zj,.0001f));let aam=mix(aal,_e44,_e30);if((zg*max(aal,aam))<=0f){return Bcz(zb,aac,1f);}
let aan=cross(aaa,ze);let aao=cross(ze,zz);let aap=dot(zz,aan);let aaq=sign(aap)/max(abs(aap),.0000000001f);let aar=vec2f(dot(aag,aan),dot(aag,aao))*((aaq*zg)/max(aah,.38f));let aas=((aad*aar.x)+(aae*aar.y))*aal;let _e74=b_eo(aab);let aau=1f-smoothstep(2.8f,4.5f,aaj);let _e80=b_gl(zj);let _e90=textureDimensions(bark_atlas_a,0i);let aaw=max(zf.x/_e80.x,zf.y/_e80.y)*f32(_e90.x);let aax=log2(max(max(1f,zg/.006f),4f*aaj));let aay=log2(max(1f,2f*aaj));let aaz=max(mix(aax,aay,aau),log2(max(1f,aaw)));let aba=mix(8f,12f,smoothstep(.012f,.042f,zg));let abb=mix(4f,aba,aau);let abc=1f/abb;if(aal>0f){let _e129=b_xs(aac+(.49803922f*aas),aas,_e74,zk,aaz,abc);travel_1=_e129;}else{let _e130=b_xj(aac,_e74,zk,aaz);travel_1=.49803922f-_e130;}
let _e132=travel_1;let abe=select(0f,_e132-.49803922f,aal>0f);let abf=aac-(abe*aas);let _e142=u.bi;let abg=_e142.xyz;let abh=dot(ze,abg);if(abh>0f){local_4=zl>0f;}else{local_4=false;}
let _e154=local_4;if _e154{let abi=vec2f(dot(abg,aan),dot(abg,aao))*(aaq*zg);let abj=(aad*abi.x)+(aae*abi.y);let _e165=travel_1;let _e166=b_yi(abf,abj,_e74,zk,aaz,_e165,abh);horizon_1=_e166;}
let abk=zb-(((zm.ca*aar.x)+(zm.cb*aar.y))*(abe*aal));let _e177=horizon_1;let _e178=b_uo(zl,aam,abh,_e177);return Bcz(abk,abf,_e178);}
fn b_abl(abm:f32)->f32{let abo=1.1f*abm;if(abo<.1f){return(5f*abo)*abo;}
let abp=max(abo-1f,0f);return(abo-.05f)-((5f*abp)*abp);}
fn b_abq(abr:f32,abs_:f32)->f32{return clamp(((1.1f*abr)-abs_)/.1f,0f,1f);}
fn b_abv(abw:f32)->f32{let aby=clamp(abw,0f,1f);return(((aby*aby)*aby)*(1f-(.5f*aby)))+max(abw-1f,0f);}
fn b_abz(aca:f32,acb:f32,acc:f32)->f32{let acg=max(acc,.001f);if(acb<.001f){return smoothstep(-1f-acg,-1f+acg,aca)*(1f-smoothstep(1f-acg,1f+acg,aca));}
let ach=aca+(.5f*acb);let aci=aca-(.5f*acb);let _e32=b_abv(((ach+1f)+acg)/(2f*acg));let _e39=b_abv(((aci+1f)+acg)/(2f*acg));let acj=_e32-_e39;let _e47=b_abv(((ach-1f)+acg)/(2f*acg));let _e54=b_abv(((aci-1f)+acg)/(2f*acg));let ack=_e47-_e54;return((2f*acg)*(acj-ack))/acb;}
fn b_acl(acm:vec2f,acn:f32,aco:f32,acp:vec2f,acq:vec4f,acr:vec2<i32>)->vec2f{var clear:vec2f=vec2(1f);var y_1:i32;var x_1:i32;var z_1:i32;let acy=.5f*acq.y;let acz=.06f*acq.y;let ada=acy/.8f;let adb=max(1f/max(acq.x,.001f),acz/.3f);let _e24=b_abl(.8f);let add=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(acz/adb);let ade=vec2(1f-exp(-(add)));let _e48=b_ef(max(acp.x/min(.5f*aco,acq.y),acp.y/adb));if(_e48<=0f){return ade;}
let adg=vec3f((acm*aco)/vec2(ada),acn/adb);let adh=floor(adg);let adi=vec2f(-(acm.y),acm.x);let adj=min(i32(ceil(((.5f*acp.x)/ada)+.8f)),acr.x);let adk=fract(adg.z);let adl=(((.5f*acp.y)/adb)+.15f)+((1.15f*acz)/adb);let adm=vec2<i32>(max(i32(ceil((adk-adl)-.5f)),-(acr.y)),min(i32(floor((adk+adl)-.5f)),acr.y));if(adm.x>adm.y){return ade*(1f-_e48);}
let adn=aco/ada;y_1=-(adj);loop{let _e111=y_1;if(_e111<=adj){}else{break;}
{x_1=-(adj);loop{let _e115=x_1;if(_e115<=adj){}else{break;}
{let _e118=x_1;let _e120=y_1;let ado=adh.xy+vec2f(f32(_e118),f32(_e120));if(abs(length(ado+vec2(.5f))-adn)>1.5f){continue;}
z_1=adm.x;loop{let _e134=z_1;if(_e134<=adm.y){}else{break;}
{let _e138=z_1;let adp=vec3f(ado,adh.z+f32(_e138));let _e153=b_dw((adp.xy+(vec2f(29f,13f)*adp.z))+vec2f(3.1f,47.9f));let _e165=b_dw((adp.xy+(vec2f(17f,37f)*adp.z))+vec2f(71.3f,23.7f));let _e173=b_abq(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let adt=adp+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let adu=(adt-adg)*vec3f(ada,ada,adb);let adv=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let adw=dot(adu.xy,acm)/(acy*adv);let adx=sqrt(max(1f-(adw*adw),0f));if(adx<=0f){continue;}
let ady=(acy*adv)*adx;let adz=(acz*adv)*adx;let aea=dot(adu.xy,adi)/ady;let aeb=adu.z/adz;let aec=acp.x/ady;let aed=smoothstep(.58f,1f,abs(aea));let aee=1f+(((.21f-aed)*.7f)*(1f-smoothstep(.1f,.7f,aec)));let _e242=b_abz(aea,aec,.065f);let _e248=b_abz(aeb/aee,acp.y/(adz*aee),.15f);let aef=_e242*_e248;let _e251=b_abz(aea,aec,.38f);let _e255=b_abz(aeb,acp.y/adz,1f);let aeg=_e251*_e255;let _e257=clear;clear=_e257*(vec2(1f)-(vec2f(aef,aeg)*_e173));}
continuing{let _e265=z_1;z_1=_e265+1i;}
}
}
continuing{let _e268=x_1;x_1=_e268+1i;}
}
}
continuing{let _e271=y_1;y_1=_e271+1i;}
}
let _e273=clear;return mix(ade,vec2(1f)-_e273,_e48);}
fn b_aeh(aei:vec2f,aej:f32,aek:f32,ael:vec2f)->f32{let _e6=u.ba;let _e8=b_acl(aei,aej,aek,ael,_e6,b_du);let aeq=_e8.y;let _e13=u.ba.y;let _e19=u.ba.z;return((.03f*_e13)*_e19)*aeq;}
fn b_aer(aes:vec2f,aet:f32,aeu:f32,aev:vec2f)->f32{var local_5:bool;var local_6:bool;if false{let _e10=u.ba.z;local_5=_e10<=0f;}else{local_5=true;}
let _e14=local_5;if!(_e14){let _e21=u.ba.y;local_6=_e21<=0f;}else{local_6=true;}
let _e25=local_6;if _e25{return 0f;}
let _e27=b_aeh(aes,aet,aeu,aev);return _e27;}
fn b_afa(afb:f32,afc:f32)->f32{let _e5=u.ao.x;let _e6=b_ex(afb,_e5,afc);let _e7=b_xb();return _e6*(1f+_e7);}
fn b_aff(afg:vec2f,afh:f32,afi:f32,afj:f32,afk:vec2f,afl:f32)->f32{let _e9=u.ao.x;let _e10=b_gl(_e9);let _e14=u.ao.x;let _e15=b_gp(afg,afh,afi,_e14);let _e16=b_afa(afi,afj);let _e26=textureDimensions(bark_atlas_a,0i);let afv=max(afk.x/_e10.x,afk.y/_e10.y)*f32(_e26.x);let afw=log2(max(max(1f,_e16/.006f),afv));let _e36=b_eo(afg);let _e40=u.bj.x;let _e42=b_xj(_e15,_e36,i32(_e40),afw);return(_e16*_e42)-afl;}
fn b_afy(afz:vec3f,aga:vec3f,agb:vec3f,agc:vec3f,agd:vec3f,age_1:vec3f,agf:vec3f,agg:f32,agh:vec2f,agi:f32,agj:f32,agk:vec2f)->vec3f{var local_7:bool;var walk:f32;var correction:u32=0u;let _e14=u.bh;let agx=normalize(_e14.xyz-agf);let agy=dot(agc,agx);let agz=agx-(agc*agy);let aha=length(agz);if!(aha<.0001f){local_7=agy<=0f;}else{local_7=true;}
let _e30=local_7;if _e30{return afz;}
let ahb=cross(age_1,agc);let ahc=cross(agc,agd);let ahd=dot(agd,ahb);let ahe=sign(ahd)/max(abs(ahd),.0000000001f);let ahf=agz/vec3(aha);let ahg=vec2f(dot(ahf,ahb),dot(ahf,ahc))*ahe;let ahh=max((agh.x+agh.y)-agg,0f);let _e54=u.ap.z;walk=((_e54*ahh)*aha)/max(agy,.3f);loop{let _e63=correction;if(_e63<2u){}else{break;}
{let _e66=walk;let ahi=ahg*_e66;let ahj=(afz-(ahi.x*aga))-(ahi.y*agb);let ahk=normalize(ahj.yz);let _e78=b_aer(ahk,ahj.x,agi,agk);let _e79=b_aff(ahk,ahj.x,agi,agj,agk,_e78);let ahm=max((agh.x+agh.y)-_e79,0f);let _e86=walk;let _e90=u.ap.z;walk=mix(_e86,((_e90*ahm)*aha)/max(agy,.3f),.5f);}
continuing{let _e98=correction;correction=_e98+1u;}
}
let _e101=walk;let ahn=ahg*_e101;return(afz-(ahn.x*aga))-(ahn.y*agb);}
fn b_aho(ahp:vec2f,ahq:vec2f,ahr:vec2f,ahs:i32,aht:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ahz=f32(_e7.x);let aia=log2(ahz)+(.25f*log2(max(dot(ahq,ahq)*dot(ahr,ahr),.000000000000000000000001f)));let _e21=b_so(0f);let _e22=b_sr(_e21,aht,ahz);let aib=max(_e22,aia);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ahp,aib);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn b_aic(aid:vec2f,aie:vec2f)->vec4f{var out:vec4f;let aih=vec2f(830f,510f);let _e7=b_id(aid*aih,aie*aih);let aij=_e7.x-.5f;let aik=vec2f(1460f,215f);let ail=aie*aik;let _e21=b_id((aid*aik)+(vec2f(.58f,.09f)*aij),ail);let _e25=b_ef(max(ail.x,ail.y));let aio=_e25*(_e21.x-.5f);let _e37=b_ef(max(aie.x*aih.x,aie.y*aih.y));let aiq=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);out=vec4f((.78f*aio)+((.72f*aij)*_e37),aiq,0f);let air=vec2f(1930f,2990f);let ais=aie*air;let _e67=b_ef(max(ais.x,ais.y));if(_e67>0f){let aiu=vec2f(.72f*aij,.85f*aio);let _e81=b_id(((aid*air)+aiu)+vec2f(37.1f,16.3f),ais);let aiw=smoothstep(.68f,.95f,_e81.x);let _e86=out;out=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*aiw));}
let _e102=out;return _e102;}
fn b_aix(aiy:vec2f,aiz:f32,aja:f32,ajb:vec2f,ajc:f32)->vec4f{var skin:vec4f=vec4(0f);let aji=aiy*aja;let _e17=b_ei(vec2f(dot(aji,vec2f(319f,248f)),aiz*81f),ajb*vec2f(405f,81f));let ajj=_e17-.5f;if(ajc<1f){let _e27=b_aic(vec2f(aji.x,aiz),ajb);skin=_e27*vec4f(1f,-(aiy.y),1f,1f);}
if(ajc>0f){let _e43=b_aic(vec2f(aji.y,aiz)+vec2f(.031f,.113f),ajb);let _e44=skin;skin=mix(_e44,_e43*vec4f(1f,aiy.x,1f,1f),ajc);}
let ajl=aiz*37f;let _e57=b_dw(vec2f(floor(ajl),17f));let ajn=dot(aiy,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ajo=(fract(ajl)-(.23f+(.54f*_e57)))+(.032f*ajn);let _e78=skin.x;let ajp=(ajo*38f)+(.46f*_e78);let _e88=b_ef(ajb.y*1600f);let _e91=skin.x;let ajq=(smoothstep(-.32f,.84f,ajn)*_e88)*smoothstep(-.5f,.1f,ajj+_e91);let ajr=1f-smoothstep(0f,1f,abs(ajp));let ajs=1f-smoothstep(0f,1f,abs(ajp-.85f));let _e111=skin;return _e111+vec4f((.56f*ajj)+(ajq*((.39f*ajs)-(.57f*ajr))),0f,(ajq*.18f)*(ajr-ajs),0f);}
fn b_ajt(aju:vec3f,ajv:Bcz,ajw:f32,ajx:Bbx,ajy:vec3f,ajz:f32,aka:f32,akb:i32,akc:vec2f,akd:vec3f,ake:f32,akf:f32,akg:f32)->Bch{var a_1:vec4f=vec4(0f);var b_1:vec4f=vec4(0f);var detail_1:vec4f=vec4(0f);var lean:vec2f;var broad:vec2f=vec2(0f);var normal:vec3f;var fibre:vec3f=vec3(0f);var mf:vec3f=vec3(0f);var pigment_1:vec2f;let aku=normalize(aju.yz);let akv=ajv.db;let _e16=b_eo(aku);let akx=vec2f(-(aku.y),aku.x);let aky=vec2f(dot(ajx.cc,akx),dot(ajx.cd,akx));let akz=vec2f(ajx.ca.x,ajx.cb.x);let ala=((ajx.by*akz.y)-(ajx.bz*akz.x))*sign((aky.x*akz.y)-(aky.y*akz.x));let alb=ajx.cf;let alc=ajx.cg;let ald=(ajx.by*akz.x)+(ajx.bz*akz.y);let ale=max(length(ajx.by),length(ajx.bz));let alf=smoothstep(.0005f,.002f,ale);let alg=1f-(.82f*alf);let alh=max(length(ajx.cc),length(ajx.cd));let ali=1f-smoothstep(.24f,.85f,alh);let _e79=textureDimensions(bark_atlas_b);let alj=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(ali<=0f){let alk=textureLoad(bark_atlas_b,vec2(0i),alj);return Bch(ajy,0f,1f,vec4f(alk.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,akv.xy,alb.xy,alc.xy);a_1=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,akv.xy,alb.xy,alc.xy);detail_1=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,akv.zw,alb.zw,alc.zw);b_1=_e133;let _e134=detail_1;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,akv.zw,alb.zw,alc.zw);detail_1=mix(_e134,_e140,_e16);}
if(ali<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),alj);let _e148=detail_1;detail_1=mix(_e147,_e148,ali);}
let _e151=a_1;let _e152=b_1;let alm=mix(_e151,_e152,_e16);let _e154=b_wt(ajw);let alo=mix((.45f*ali)*(1f-alf),1f,_e154);let _e163=b_er(ajw,ajz);let alp=(ali*_e154)*_e163;let alq=alm.z-.5019608f;let _e170=a_1.x;let _e175=b_1.x;let alr=vec2f(mix(-(aku.y)*(_e170-.5019608f),aku.x*(_e175-.5019608f),_e16),alm.y-.5019608f)*2.007874f;let als=ala-(ajy*dot(ajy,ala));let alt=als*inverseSqrt(max(dot(als,als),.000000000000000000000001f));let alu=cross(ajy,alt);let alv=alu*sign(dot(alu,ald));let alw=sqrt(max(.02f,1f-dot(alr,alr)));let alx=(ali*alo)*(.32f+(.24f*smoothstep(.01f,.05f,ajw)));let aly=smoothstep(0f,.002f,ajz);let _e216=u.bh;let alz=abs(dot(ajy,normalize(_e216.xyz-akd)));let ama=mix(.18f,1f,smoothstep(.1f,.58f,alz));let amb=mix(.32f,1f,smoothstep(.1f,.54f,alz));let amc=max(alp,alx)*mix(.32f,aka,aly);lean=alr*(amc*ama);if(akf>0f){let _e244=b_sy(akg,ajz);let amd=(akf*ali)*max(_e244-amc,0f);if(_e16<1f){let _e257=b_aho(akv.xy,alb.xy,alc.xy,akb,ajz);broad=_e257*vec2f(-(aku.y),1f);}
if(_e16>0f){let _e265=broad;let _e269=b_aho(akv.zw,alb.zw,alc.zw,akb,ajz);broad=mix(_e265,_e269*vec2f(aku.x,1f),_e16);}
let _e275=lean;let _e276=broad;lean=_e275+(_e276*amd);}
let _e281=lean.x;let _e285=lean.y;normal=normalize(((ajy*alw)+(alt*_e281))+(alv*_e285));let _e290=b_gl(ajz);let amf=abs(alb)+abs(alc);let amg=max(1.15f*akc.x,.00001f);let _e308=b_ef(ale/amg);let amh=(((akc.y*ali)*alo)*smoothstep(0f,.001f,akc.x))*_e308;if(amh>0f){if(_e16<1f){let _e319=b_iw(akv.xy,amg,amf.xy,_e290);fibre=_e319*vec3f(1f,-(aku.y),1f);}
if(_e16>0f){let _e330=b_iw(akv.zw,amg,amf.zw,_e290);let ami=_e330*vec3f(1f,aku.x,1f);let _e336=fibre;fibre=mix(_e336,ami,_e16);}
let _e338=fibre;fibre=_e338*amh;let _e341=detail_1.z;let _e343=fibre.x;detail_1.z=_e341+(.28f*_e343);let _e347=normal;let _e349=fibre.y;let _e352=fibre.z;normal=normalize(_e347-(.3f*((alt*_e349)+(alv*_e352))));}
let _e361=u.bh;let amj=length(_e361.xyz-akd);let amk=((((1f-smoothstep(1.4f,2.35f,amj))*(1f-smoothstep(.0007f,.0016f,ale)))*smoothstep(.18f,.55f,alz))*ali)*alo;if(amk>0f){if(_e16<1f){let _e391=b_js(akv.xy,amf.xy,ale,aly,ake,_e290);mf=_e391*vec3f(1f,-(aku.y),1f);}
if(_e16>0f){let _e402=b_js(akv.zw,amf.zw,ale,aly,ake,_e290);let aml=_e402*vec3f(1f,aku.x,1f);let _e408=mf;mf=mix(_e408,aml,_e16);}
let amm=smoothstep(.004f,.02f,ajz);let amn=((amk*mix(.24f,.56f,alp))*mix(.32f,1f,amm))*(1f-(.44f*ake));let _e427=detail_1.z;let _e431=mf.x;detail_1.z=_e427+((.42f*amn)*_e431);let _e435=detail_1.w;let _e441=mf.x;detail_1.w=_e435+((mix(.26f,.64f,amm)*amn)*_e441);let _e444=normal;let _e448=mf.y;let _e451=mf.z;normal=normalize(_e444-((.86f*amn)*((alt*_e448)+(alv*_e451))));}
let _e459=detail_1;pigment_1=(2f*alo)*(_e459.zw-vec2(.5019608f));let _e470=b_ef(ale*880f);let amo=((1f-_e154)*ali)*_e470;if(amo>0f){let amp=vec2f(ajw*(length(ajx.cc)+length(ajx.cd)),abs(akz.x)+abs(akz.y));let _e487=b_aix(aku,aju.x,ajw,amp,_e16);let _e488=normal;normal=normalize(_e488-((amo*ama)*((alt*_e487.y)+(alv*_e487.z))));let _e499=pigment_1.x;pigment_1.x=_e499+(amo*(_e487.x+_e487.w));}
let _e505=normal;let _e513=detail_1;let _e516=pigment_1.x;let _e518=pigment_1.y;return Bch(_e505,((alq*amc)*aly)*amb,mix(1f,alm.w,amc*amb),vec4f(_e513.xy,_e516,_e518*alg));}
fn b_amr(ams:vec3f,amt:f32,amu:Bch,amv:Bbx,amw:vec2f,amx:vec3f,amy:f32,amz:f32,ana:vec4f,anb:f32)->Bcm{var dash:vec2f=vec2(0f);var local_8:bool;let anm=normalize(ams.yz);if(ana.z>0f){local_8=ana.y>0f;}else{local_8=false;}
let _e24=local_8;if _e24{let _e28=b_acl(anm,ams.x,amt,amw,ana,b_dv);dash=ana.z*_e28;}
let ann=1f-smoothstep(.24f,.85f,max(length(amv.cc),length(amv.cd)));let ano=mix(1f,.89f,amz*ann)-(.12f*amu.cl.z);let anp=vec3f(1.16f,1f,.76f)*amu.cl.z;let _e65=dash.x;let anq=(amx*max(vec3(.16f),vec3(1f)+anp))*(1f+(ana.w*_e65));let _e74=dash.y;let anr=(-.03f*ana.y)*_e74;let _e87=b_eo(anm);return Bcm(amu,anq,clamp(amy*ano,.04f,1f),0f,amu.ck*(1f-(.12f*anb)),anr,1f,0f,amv.ce,_e87,abs(amv.cf)+abs(amv.cg),0f);}
fn b_ans(ant:f32,anu:f32,anv:f32)->f32{let anz=max(anv,0f);let aoa=((.5208f*exp(-1.744f*anz))+((ant*.2839f)*exp(-2.376f*anz)))+((anu*.3891f)*exp(-1.619f*anz));let aob=((.754f*exp(-1.64f*anz))+((ant*.5795f)*exp(-2.4f*anz)))+((anu*.3038f)*exp(-1.44f*anz));let _e46=u.be.x;return mix(aoa,aob,_e46);}
fn b_aoc(aod:f32,aoe:f32)->f32{return select(aod,aod+(.5f*aoe),b_dt);}
fn b_aoh(aoi:f32,aoj:f32)->f32{return aoi*aoj;}
fn b_aom(aon:f32)->f32{let _e8=b_dw(vec2f(aon*53f,(aon*131f)+11f));return _e8;}
fn b_aop(aoq:f32,aor:f32,aos:f32,aot:f32)->f32{let aoy=aor-aoq;let aoz=sqrt(max((aot*aot)-((.6f*aoy)*aoy),0f))/aoy;if(aoz<.001f){return smoothstep(aoq,aor,aos);}
let apa=(aos-aoq)/aoy;let _e22=b_abv(apa+(.5f*aoz));let _e26=b_abv(apa-(.5f*aoz));return(_e22-_e26)/aoz;}
fn b_apb(apc:f32,apd:f32,ape:f32,apf:f32,apg:vec3f,aph:f32,api:f32)->f32{let _e8=b_aop(ape,ape+apf,apc,apd);let apr=clamp((apc-ape)/(ape+(2f*apf)),0f,1f);let _e21=b_aop(ape+apf,ape+(2.2f*apf),apc,apd);let aps=_e8*(1f-_e21);return(((_e8*aph)+((apg.x*apr)*_e8))+((apg.y*aps)*aph))+(((apg.z*1f)*aps)*smoothstep(0f,.25f,api));}
fn b_apt(apu:vec2f,apv:f32,apw:f32,apx:f32,apy:vec2f,apz:vec2f,aqa:vec4f,aqb:vec3f)->Bdd{var edge:f32;var relief:f32;let aqk=aqb.x;let aql=aqa.z;let aqm=aqa.w;let aqn=select(0f,aqb.z,b_dt);let _e15=b_aoc(aqm,aqn);let _e17=b_ans(aql,_e15,aqb.y);let _e19=b_aoh(aqa.x,apx);let aqq=Bdd(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aqq;}
let aqr=_e19*(1f+max(aqa.y,0f));let aqs=1f+(3f*aqn);let aqt=_e19*aqs;let aqu=max(apy.x,apy.y)/_e19;let aqv=1f+max(aqa.y,0f);let aqw=vec3f((apu*apw)/vec2(aqt),apv/aqr);let _e71=b_ei(vec2f(dot(aqw.xy,vec2f(.9f,-.7f)),aqw.z*1.3f),vec2f((apy.x*1.14f)/aqt,(apy.y*1.3f)/aqr));let _e90=b_ei(vec2f(dot(aqw.xy,vec2f(-.6f,1.1f)),aqw.z*1.1f),vec2f((apy.x*1.3f)/aqt,(apy.y*1.1f)/aqr));let aqx=vec2f(_e71,_e90);let aqy=(aqw+vec3f(.9f*(apz-vec2(.5f)),.45f*((apz.x+apz.y)-1f)))+(.55f*vec3f(aqx.x-.5f,aqx.y-.5f,.5f*(aqx.x-aqx.y)));let aqz=vec3f(aqs,aqs,aqv);let _e123=b_vf(aqy,aqz,false);let _e125=b_aom(_e123.ai);let arc=(2f*_e125)-1f;let ard=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.aj,-1f,1f);let are=1f+(aqk*((.4f*arc)+(.75f*ard)));let arf=.2f*max(aqb.y,0f);let arg=vec3f(aql,aqm,aqn);edge=_e123.ah;let _e158=edge;let _e163=b_apb(_e158,aqu,arf+.012f,.14f,arg,are,_e123.aj);relief=_e163;let _e168=u.be.x;if(_e168>0f){let arh=vec2f(apy.x/aqt,apy.y/_e19)*8f;let _e188=b_ei(vec2f(dot(aqw.xy,vec2f(.8f,-.6f)),aqw.z*aqv)*8f,arh);let _e203=b_ei((vec2f(dot(aqw.xy,vec2f(-.6f,.8f)),aqw.z*aqv)*8f)+vec2f(17.3f,29.1f),arh);let _e204=edge;let ark=_e204+(.1f*((_e188+_e203)-1f));let _e215=b_apb(ark,aqu,arf+.006f,.06f,arg,are,_e123.aj);let _e216=relief;let _e220=u.be.x;relief=mix(_e216,_e215,_e220);let _e222=edge;let _e226=u.be.x;edge=mix(_e222,ark,_e226);}
let _e228=edge;let arm=clamp(_e228/max(aqu,.00001f),0f,1f);let _e235=relief;let _e245=edge;return Bdd(_e235,mix(.5f,_e125,arm),_e125,select(vec3(.5f),aqy+(_e123.ak/aqz),b_dt),clamp(.5f+(_e245/max(aqu,.15f)),.5f,1f));}
fn b_arn(aro:vec3f)->f32{let arq=floor(aro);let _e9=b_dw(arq.xy+(vec2f(37f,17f)*arq.z));let _e21=b_dw((arq.xy+(vec2f(11f,29f)*arq.z))+vec2f(53.1f,91.7f));let _e28=b_aom(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn b_art(aru:vec2f,arv:f32,arw:f32,arx:f32,ary:vec2f,arz:vec4f,asa:vec3f)->vec3f{var local_9:bool;var local_10:bool;var local_11:bool;if!(arz.x<=0f){local_9=arx<=0f;}else{local_9=true;}
let _e16=local_9;if!(_e16){local_10=arw<=arx;}else{local_10=true;}
let _e22=local_10;if _e22{return vec3f(.5f,0f,0f);}
let asi=.3f+(.7f*smoothstep(2.5f,20f,arw/arx));let _e41=b_ef(max(ary.x,ary.y)/(arz.x*asi));let ask=smoothstep(1f,2.5f,arw/arx)*smoothstep(0f,.002f,min(arz.x,arx));let asl=asa.z*ask;if(_e41<=0f){let _e56=b_abl(asl);return vec3f(.5f,_e56,0f);}
let asm_=(aru*arw)/vec2(arx);let _e65=b_apt(asm_,arv,arx,asi,ary,vec2(.5f),arz,asa);let _e69=b_aoc(arz.w,asa.z);let _e71=b_ans(arz.z,_e69,asa.y);let asp=mix(.5f,_e65.df,ask*_e41);let asq=(_e65.de-_e71)*_e41;if false{local_11=asa.z<=0f;}else{local_11=true;}
let _e86=local_11;if _e86{return vec3f(asp,0f,asq);}
let _e90=b_arn(_e65.dh);let _e91=b_abq(asl,_e90);let _e93=b_abq(asl,_e65.dg);let ass=mix(_e91,_e93,_e65.di);let _e96=b_abl(asl);return vec3f(asp,mix(_e96,ass,_e41),asq);}
fn b_ast(asu:vec3f,asv:vec3f)->vec3f{let _e4=u.bb;let asy=mix(asu,_e4.xyz,asv.z);let _e11=u.ba.w;let asz=asy*(1f+(_e11*asv.y));let _e19=u.az;return mix(asz,_e19.xyz,asv.x);}
fn b_ata(atb:f32,atc:f32,atd:vec3f,ate:f32,atf:f32,atg:f32,ath:f32,ati:f32,atj:f32,atk:f32,atl:vec2f,atm:f32,atn:vec2f,ato:f32)->Baa{var weather:Baa;let _e16=u.bi;let aud=dot(atd,_e16.xyz);let _e20=b_nq(atb,atc,atd.y,aud,ate,atf,atg,ath,ati,atj,atk,atl,atm,atn);weather=_e20;let _e24=weather.ad;let _e25=b_ps(_e24,ato);weather.ad=_e25;let _e26=weather;return _e26;}
fn b_aue(auf:Bch,aug:f32,auh:f32,aui:f32,auj:f32,auk:f32,aul:f32)->f32{let _e12=b_ra(auf.cj,auf.cl.x,auf.cl.z,aug,auh,aui,auj,auk,aul);return _e12;}
fn b_aut(auu:Bcm,auv:Bcm,auw:f32)->Bcm{let ava=Bch(normalize(mix(auu.cn.ci,auv.cn.ci,auw)),mix(auu.cn.cj,auv.cn.cj,auw),mix(auu.cn.ck,auv.cn.ck,auw),mix(auu.cn.cl,auv.cn.cl,auw));return Bcm(ava,mix(auu.co,auv.co,auw),mix(auu.cp,auv.cp,auw),mix(auu.cq,auv.cq,auw),mix(auu.cr,auv.cr,auw),mix(auu.cs,auv.cs,auw),mix(auu.ct,auv.ct,auw),mix(auu.cu,auv.cu,auw),mix(auu.cv,auv.cv,auw),mix(auu.cw,auv.cw,auw),mix(auu.cx,auv.cx,auw),mix(auu.cy,auv.cy,auw));}
fn b_avb(avc:Bbr,avd:Bbx,ave:vec2f,avf:f32)->Bcm{var mottle:f32=1f;var local_12:bool;var hit:Bcz;var surface:vec3f;var local_13:bool;var local_14:bool;var local_15:bool;var sample:Bch;var shoot:Bcm;var dash_1:vec2f=vec2(0f);var local_16:bool;var local_17:bool;var bark:vec3f;var own:f32;var plate_lip:f32;var visibility:f32;var rough:f32;let avk=normalize(avc.bs);let avl=avc.bv.x;let avm=normalize(avc.bu.yz);let avn=avm*avl;let avo=avd.by;let avp=avd.bz;let avq=avd.ca;let avr=avd.cb;let _e19=u.aq.x;let avs=max(_e19,.0001f);let _e27=u.aq.x;if(_e27>0f){let _e35=u.aq.y;local_12=_e35>0f;}else{local_12=false;}
let _e39=local_12;if _e39{let _e51=b_ei(vec2f(dot(avn,vec2f(.8f,.6f)),avc.bu.x)/vec2(avs),ave/vec2(avs));let _e52=mottle;let _e56=u.aq.y;mottle=_e52+(_e56*((2f*_e51)-1f));}
let _e67=b_wl(avl,max(avc.bv.y,0f));let _e68=b_wq(_e67);let _e71=u.an;let _e75=u.aw;let avw=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.av.w;let _e82=b_fx(avl,_e81);let _e85=u.av;let avy=mix(avw,_e85.xyz,_e82);let _e88=b_wt(avl);let _e92=u.ao.x;let _e93=b_gc(_e92,_e68);let _e97=u.ao.x;let awb=smoothstep(1f,2.5f,avl/max(_e97,.0001f));let _e104=b_ww(avl,_e68);let _e105=b_xc(avl,_e68,_e104);let awd=_e88*_e105;let awe=max(avc.bt.y,0f);let awf=avf*smoothstep(1.8f,3.5f,awe/max(avl,.000001f));let _e121=u.ba.z;let _e125=u.ba.y;let _e133=u.ba.x;let awg=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.bb.w;let awh=saturate(awg+_e141);let _e146=b_vw();let _e153=u.ao.x;let _e157=u.bj.x;let _e162=u.ap.y;let _e163=b_za(avc.bu,avl,avc.bt,avk,ave,awd,_e68*_e146,avc.bw.z,_e153,i32(_e157),_e162,avd);hit=_e163;let _e166=hit.da;surface=mix(_e166,avc.bu,awh*.9f);let _e174=u.bh;let awi=distance(_e174.xyz,avc.bt);if b_dt{local_13=_e88>0f;}else{local_13=false;}
let _e184=local_13;if _e184{local_14=awg>0f;}else{local_14=false;}
let _e190=local_14;if _e190{let _e196=u.ap.z;local_15=_e196>0f;}else{local_15=false;}
let _e200=local_15;if _e200{let _e203=u.bh;let awj=dot(avk,normalize(_e203.xyz-avc.bt));let awk=max(ave.x,ave.y);let _e215=u.ba.y;let _e222=u.ap.z;let awl=((.03f*_e215)*awg)*_e222;let _e232=b_ef(awk/max(awl,.00000001f));let awm=(((1f-smoothstep(3f,8f,awi))*_e232)*smoothstep(.24f,.65f,awj))*awb;if(awm>0f){let _e241=surface;let awn=normalize(_e241.yz);let _e245=surface.x;let _e246=b_aer(awn,_e245,avl,ave);if(_e246>0f){let _e250=surface.x;let _e252=b_aff(awn,_e250,avl,_e68,ave,0f);let _e253=surface;let _e258=b_afy(_e253,avq,avr,avk,avo,avp,avc.bt,_e252-_e246,vec2f(_e252,0f),avl,_e68,ave);let _e259=surface;surface=mix(_e259,_e258,awm);}
}
}
let _e262=hit;let _e266=u.ao.x;let _e273=u.bj.x;let _e277=u.bf;let _e282=b_ajt(avc.bu,_e262,avl,avd,avk,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,avc.bt,mix(1f,awh,_e88),_e104,awd);sample=_e282;if(_e88<1f){let _e288=sample;let _e289=mottle;let _e294=u.an.w;let _e297=u.ba;let _e298=b_amr(avc.bu,avl,_e288,avd,ave,avy*_e289,_e294,_e82,_e297,avf);shoot=_e298;if(_e88<=0f){let _e301=shoot;return _e301;}
}
let _e302=surface;let awr=normalize(_e302.yz);let _e308=u.ba.y;let aws=((.05f*_e308)*awg)*smoothstep(.55f,1.2f,awi);let awt=max(ave,vec2(aws));let _e319=surface.x;let _e323=u.ao.x;let _e326=u.bd;let _e329=u.ap;let _e334=u.bb.w;let _e336=b_art(awr,_e319,avl,_e323,awt,_e326,vec3f(_e329.xw,_e334));if b_dt{let _e346=u.ba.z;local_16=_e346>0f;}else{local_16=false;}
let _e350=local_16;if _e350{let _e356=u.ba.y;local_17=_e356>0f;}else{local_17=false;}
let _e360=local_17;if _e360{let _e364=u.ba.z;let _e366=surface.x;let _e369=u.ba;let _e371=b_acl(awr,_e366,avl,awt,_e369,b_dv);dash_1=_e364*_e371;}
let _e375=sample.cl.y;let _e379=u.az.w;let awv=_e375*_e379;let _e382=dash_1.x;let _e385=b_ast(avy,vec3f(awv,_e382,_e336.y));bark=_e385;let _e388=sample.cj;let aww=max(_e388,0f);let _e392=sample.cj;let awx=max(-(_e392),0f);let _e396=bark;let awy=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bark;let _e407=u.at;let awz=(vec3(awy)-_e403)+_e407.xyz;let _e412=u.bi;let axa=smoothstep(-.45f,.65f,-(dot(avk,_e412.xyz)));let _e421=u.bi;let axb=saturate(.5f-(.5f*dot(avk,_e421.xyz)));let axc=axb*mix(.55f,1f,1f-smoothstep(0f,2.5f,awe));let _e438=bark;let _e441=u.ar;let _e446=u.ar.w;let _e452=u.as_;let _e457=u.as_.w;let _e462=u.at.w;let _e469=u.au;let _e474=u.au.w;let axd=((_e438+((_e441.xyz*_e446)*awx))+(((_e452.xyz*_e457)+(awz*_e462))*aww))+((_e469.xyz*_e474)*axc);let _e481=u.ap.x;own=_e481*((2f*_e336.x)-1f);let _e490=sample.cj;let axe=smoothstep(-.18f,.14f,_e490);let axf=smoothstep(.015f,.003f,max(ave.x,ave.y));plate_lip=_e336.z;let _e504=plate_lip;let _e509=own;let axg=vec3(1f+((.1f*awb)*_e504))+(((_e509*mix(.28f,.62f,axe))*mix(1f,.45f,axf))*vec3f(.32f,.27f,.19f));let axh=1f-smoothstep(0f,.22f+avl,awe);let _e530=mottle;let _e532=sample.ck;let _e536=u.an.w;let _e544=u.bg.x;let _e545=b_ata(awe,avl,avk,_e530,awx,_e532,awf,_e536,awv,avc.bw.x,avn,avc.bu.x,ave,_e544);let axj=_e545.ae;let _e549=sample.cl.z;let _e555=u.aq.y;let _e561=u.aq.x;let _e568=sample.cl.w;let axk=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=mottle;let axl=saturate((((axd*axg)*_e572)*axk)*_e545.ab)*(1f-(.28f*axj));let axm=mix(axl,_e545.ac,_e545.ad);if(_e545.ad>.001f){let axn=normalize(avk+vec3f(0f,.48f,0f));let _e597=sample.ci;sample.ci=normalize(mix(_e597,axn,.52f*_e545.ad));}
let axo=max(axh,awf);let _e605=sample.ck;let _e609=u.aq.z;visibility=_e605*(1f-(_e609*axo));let _e618=u.bd.x;let _e624=u.bb.w;let _e626=plate_lip;let axp=((.018f*_e618)*_e624)*_e626;let _e631=u.ba.y;let _e635=dash_1.y;let axq=awb*(((-.03f*_e631)*_e635)+axp);let _e639=sample;let _e643=u.an.w;let _e647=u.ao.z;let _e648=b_aue(_e639,_e643,_e647,_e68,_e67,awv,axj);rough=_e648;let _e650=rough;rough=mix(_e650,.95f,.85f*_e545.ad);let _e659=u.ao.x;let _e660=b_er(avl,_e659);let _e664=u.ao.x;let axr=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,awh));let _e675=sample;let _e676=rough;let _e677=visibility;let _e679=hit.dc;let _e681=hit.db;let _e682=b_eo(avm);let axs=Bcm(_e675,axm,_e676,awv,_e677,axq,_e679,axr,_e681,_e682,abs(avd.cf)+abs(avd.cg),_e545.ad);if(_e88<1f){let _e692=shoot;let _e693=b_aut(_e692,axs,_e88);return _e693;}
return axs;}
fn b_axt(axu:vec3f,axv:vec3f,axw:vec3f,axx:Bch,axy:f32,axz:f32,aya:f32,ayb:f32,ayc:f32,ayd:vec4f,aye:f32,ayf:vec4f,ayg:vec4f,ayh:f32,ayi:f32,ayj:f32,ayk:vec2f,ayl:f32)->Bdj{var n:vec3f;var pigment_2:vec3f;var rough_1:f32;var diffuse:f32=1f;var mirror:f32;var cavity_depth:f32=0f;var total_lichen:f32;var direct:vec3f;var local_18:bool;let _e20=u.bi;let aze=_e20.xyz;let _e24=u.bh;let azf=_e24.xyz-axv;let azg=length(azf);let azh=normalize(azf);let azi=1f-smoothstep(24f,36f,azg);n=axu;pigment_2=axw;rough_1=axy;mirror=axz;total_lichen=ayb;if(azi>0f){cavity_depth=saturate(-2.4f*axx.cj)*azi;let azj=dot(axw,vec3f(.3f,.6f,.1f));let _e55=pigment_2;let _e60=rough_1;let _e61=b_px(_e55,axx.cj,axx.ck,axx.cl.w,ayc,azi,_e60,ayg,ayh);pigment_2=_e61.xyz;rough_1=_e61.w;let _e70=n;let azl=(((((ayc*(1f-smoothstep(5.5f,8.5f,azg)))*smoothstep(.24f,.56f,abs(dot(_e70,azh))))*smoothstep(.008f,.095f,axx.cj))*smoothstep(.55f,.88f,axx.ck))*(1f-(.85f*ayi)))*azi;if(azl>.005f){let _e95=b_gl(ayj);let _e98=b_my(ayd,aye,ayf,axx.cl.w,_e95,ayk,ayl);let azo=_e98.x*azl;if(azo>.001f){let azp=vec3f(.26f,.29f,.23f)*clamp((azj*2f)+.42f,.48f,1.25f);let _e115=pigment_2;pigment_2=mix(_e115,azp,.6f*azo);let _e119=total_lichen;total_lichen=max(_e119,azo);let _e130=n.y;let azq=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=n;let azr=normalize(cross(azq,_e135));let _e138=n;let azs=cross(_e138,azr);let azt=(.22f*azl)*(1f-smoothstep(2f,5f,azg));let _e148=n;n=normalize(_e148-(azt*((azr*_e98.y)+(azs*_e98.z))));}
}
let azu=clamp(ayg.w*smoothstep(.01f,.25f,-(axx.cj)),0f,1f);let _e167=cavity_depth;let azv=(_e167*smoothstep(.58f,.84f,axy))*(1f-(.75f*azu));let _e177=cavity_depth;let azw=_e177*(1f-smoothstep(.58f,.8f,axy));let _e184=rough_1;let _e185=total_lichen;rough_1=saturate(_e184+(azi*(((.14f*_e185)-(.1f*axx.cl.z))-(.08f*axx.cl.w))));let _e201=rough_1;let _e202=total_lichen;rough_1=mix(_e201,.96f,saturate(.8f*_e202));let _e208=rough_1;rough_1=mix(_e208,.95f,saturate(.85f*ayi));let _e214=rough_1;rough_1=mix(_e214,.94f,azv);let _e217=rough_1;rough_1=mix(_e217,.55f,.65f*azw);let _e222=mirror;mirror=max(_e222,.03f*azw);let _e226=mirror;let _e231=total_lichen;mirror=_e226*(((1f-(.86f*azv))*(1f-(.82f*_e231)))*(1f-(.88f*ayi)));let _e243=n;let _e244=rough_1;let _e245=b_kx(_e243,azh,aze,_e244);diffuse=mix(1f,_e245,azi);}
let _e248=pigment_2;let _e249=diffuse;direct=_e248*_e249;let _e252=n;let azx=dot(_e252,aze);let _e254=n;let azy=dot(_e254,azh);let azz=1f-saturate(azy);let _e259=rough_1;let _e265=cavity_depth;let baa=((smoothstep(.62f,.94f,_e259)*axx.ck)*(1f-(.85f*_e265)))*azi;let bab=(ayi*.92f)*azi;let bac=max(baa,bab);let _e276=pigment_2;let bad=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let bae=vec3f(.18f,.24f,.06f);let baf=mix(bad,bae,saturate(ayi*1.15f));let bag=mix(.11f,.24f,ayi);let bah=baf*((pow(azz,mix(4.2f,3f,ayi))*bac)*bag);if(min(azx,azy)>0f){local_18=aya>0f;}else{local_18=false;}
let _e314=local_18;if _e314{let bai=normalize(aze+azh);let _e317=n;let baj=saturate(dot(_e317,bai));let _e320=mirror;if(_e320>0f){let bak=1f-saturate(dot(bai,azh));let bal=((((bak*bak)*bak)*bak)*bak)*smoothstep(0f,.02f,axz);let _e335=mirror;let bam=mix(_e335,1f,bal)*(1f-((azi*saturate(-3f*axx.cj))*.7f));let _e348=rough_1;let _e349=rough_1;let ban=max(.08f,_e348*_e349);let bao=1f-((baj*baj)*(1f-(ban*ban)));let bap=ban*ban;let baq=vec2f(azx,azy)*sqrt(vec2(bap)+((1f-bap)*vec2f(azy*azy,azx*azx)));let bar=.5f/max(baq.x+baq.y,.000001f);let bas=((ban*ban)*bar)/(bao*bao);let _e383=direct;direct=mix(_e383,vec3(bas),bam);}
if(bac>.001f){let _e391=b_lm(mix(.55f,.72f,ayi),baj);let bau=.25f/max((azx+azy)-(azx*azy),.12f);let bav=(((pow(azz,mix(3f,2.4f,ayi))*_e391)*bau)*bac)*mix(.14f,.26f,ayi);let _e410=direct;direct=_e410+(baf*bav);}
}
let _e413=pigment_2;let _e414=direct;let _e415=rough_1;let _e416=mirror;let _e417=n;return Bdj(_e413,_e414,_e415,_e416,bah,_e417);}
fn b_baw(bax:f32,bay:f32)->f32{return min(1f,bax*(2.1f-(1.45f*bay)));}
fn tree_bark(bbb:vec3f,bbc:vec4f,bbd:vec3f,bbe:vec3f,bbf:vec3f,bbg:mat4x4f,bbh:mat4x4f,bbi:mat4x4f,bbj:mat4x4f,bbk:mat4x4f)->mat4x4f{let bbv=vec4(0f);u=Bam(bbg[0],bbg[1],bbg[2],bbg[3],bbh[0],bbh[1],bbh[2],bbh[3],bbi[0],bbi[1],bbi[2],bbi[3],bbj[0],bbj[1],bbj[2],bbj[3],bbk[0],bbk[1],bbk[2],bbk[3],vec4f(bbe,1f),vec4f(bbf,0f),vec4(0u),bbv,bbv,bbv,bbv,bbv,bbv,bbv);let bbw=bbc.w;let bbx=normalize(bbc.yz);let bby=bbx*bbw;let bbz=Bbr(bbd,bbb,vec3f(bbc.x,bbx),vec4f(bbw,bbb.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bby);let _e57=dpdy(bby);let _e61=fwidth(bbc.x);let bca=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.ao.x;let _e67=b_vt(_e66);let _e68=b_vw();let bcb=_e67*_e68;let _e74=u.ao.x;let _e78=u.ao.x;let _e79=b_er(bbw,_e78);let _e81=b_vy(bbb,bbz.bu,bbw,_e74,_e79*bcb);let _e83=b_avb(bbz,_e81,bca,0f);let _e92=u.bc.x;let _e101=u.ay;let _e105=u.at.w;let _e110=u.ao.x;let _e112=b_axt(_e83.cn.ci,bbb,_e83.co,_e83.cn,_e83.cp,_e92,0f,_e83.cq,_e83.cu,_e83.cv,_e83.cw,_e83.cx,_e101,_e105,_e83.cy,_e110,bby,bbc.x);let bcf=max(-(_e83.cn.cj),0f);let bcg=max(dot(_e112.dp,bbf),0f);let _e125=u.ap.y;let _e126=b_baw(bcf,bcg);let bch=1f-(_e125*_e126);return mat4x4f(vec4f(_e112.dk,_e112.dm),vec4f(_e112.dp,_e83.cr),vec4f(_e83.ct*bch,_e112.dn,0f,0f),bbv);}`;
