/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const BARK = `struct Taa{ab:vec3f,
ac:vec3f,
ad:f32,
ae:f32,
af:f32,
}
struct Tag{ah:f32,
ai:f32,
aj:f32,
ak:vec3f,
al:vec3f,
}
struct Tam{an:vec4f,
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
struct Tbr{bs:vec3f,
bt:vec3f,
bu:vec3f,
bv:vec4f,
bw:vec3f,
}
struct Tbx{by:vec3f,
bz:vec3f,
ca:vec3f,
cb:vec3f,
cc:vec2f,
cd:vec2f,
ce:vec4f,
cf:vec4f,
cg:vec4f,
}
struct Tch{ci:vec3f,
cj:f32,
ck:f32,
cl:vec4f,
}
struct Tcm{cn:Tch,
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
struct Tcz{da:vec3f,
db:vec4f,
dc:f32,
}
struct Tdd{de:f32,
df:f32,
dg:f32,
dh:vec3f,
di:f32,
}
struct Tdj{dk:vec3f,
dl:vec3f,
dm:f32,
dn:f32,
do_:vec3f,
dp:vec3f,
}
const LEAF_BLADE:f32=1040f;const LEAF_BLADE_UNDER:f32=-1048f;const LEAF_ROUND:f32=.8f;const SMOOTH_BARK:bool=false;const LENTICEL_GROOVE_CELLS:vec2<i32>=vec2<i32>(1i,0i);const LENTICEL_REACH_CELLS:vec2<i32>=vec2<i32>(5i,5i);var<private>u:Tam;@group(0)@binding(0)
var bark_atlas_a:texture_2d<f32>;@group(0)@binding(1)
var bark_atlas_b:texture_2d<f32>;@group(0)@binding(2)
var bark_repeat:sampler;fn t_dq(dr:vec2f)->f32{var q:vec3f;q=fract(vec3f(dr.x,dr.y,dr.x)*.1031f);let _e9=q;let _e10=q;let _e11=q;q=_e9+vec3(dot(_e10,_e11.yzx+vec3(33.33f)));let _e20=q.x;let _e22=q.y;let _e25=q.z;return fract((_e20+_e22)*_e25);}
fn t_dt(du:vec2f)->f32{let dw=floor(du);let dx=fract(du);let dy=(dx*dx)*(vec2(3f)-(2f*dx));let _e10=t_dq(dw);let _e15=t_dq(dw+vec2f(1f,0f));let _e22=t_dq(dw+vec2f(0f,1f));let _e27=t_dq(dw+vec2f(1f,1f));return mix(mix(_e10,_e15,dy.x),mix(_e22,_e27,dy.x),dy.y);}
fn t_dz(ea:f32)->f32{return 1f-smoothstep(.5f,1f,ea);}
fn t_ec(ed:vec2f,ee:vec2f)->f32{let _e7=t_dz(max(ee.x,ee.y)*.5f);if(_e7<=0f){return .5f;}
let _e11=t_dt(ed);return .5f+((_e11-.5f)*_e7);}
fn t_ei(ej:vec2f)->f32{return smoothstep(.36f,.64f,ej.x*ej.x);}
fn t_el(em:f32,en:f32)->f32{let eq=em/max(en,.0001f);return(smoothstep(0f,.0001f,en)*smoothstep(1f,2.5f,eq))*(.67f+(.33f*smoothstep(2.5f,20f,eq)));}
fn t_er(es:f32,et:f32,eu:f32)->f32{let ey=smoothstep(.032f,.085f,et)*smoothstep(.08f,.28f,es);let ez=min(.003f+((.031f+(.021f*ey))*eu),.055f);let _e19=t_el(es,et);return(_e19*smoothstep(0f,.02f,et))*ez;}
fn t_fa(fb:f32,fc:f32,fd:f32,fe:f32,ff:f32,fg:f32)->f32{let fn_=clamp((fb-fd)/max(fe,.000001f),0f,1f);let fo=(fn_*fn_)*(3f-(2f*fn_));if(ff>0f){let fp=clamp((max(fc,0f)-ff)/max(fg,.000001f),0f,1f);let fq=1f-((fp*fp)*(3f-(2f*fp)));return select(fq,fo*fq,fd>0f);}
return select(0f,fo,fd>0f);}
fn t_fr(fs:f32,ft:f32)->f32{return select(0f,1f-smoothstep(ft,max(2f*ft,.000001f),fs),ft>0f);}
fn t_fw(fx:f32,fy:f32)->f32{let gb=clamp(fy,0f,1f);let gc=max(fx,0f);let gd=max(.0066f,.45f*gc);let ge=max(.0066f*(.32f+(.75f*gb)),(.45f*gc)*(.04f+(1.03f*gb)));return ge/gd;}
fn t_gf(gg:f32)->vec2f{let gi=clamp(gg*12f,.36f,1.44f);return vec2f(gi,gi*1.3333334f);}
fn t_gj(gk:vec2f,gl:f32,gm:f32,gn:f32)->vec4f{let _e4=t_gf(gn);let gt=gk*gm;let gu=smoothstep(.08f,.28f,gm);let _e18=t_dt(vec2f(dot(gt,vec2f(.62f,-.48f)),(gl*.58f)+11.3f));let gv=_e18-.5f;let _e30=t_dt(vec2f(dot(gt,vec2f(-.44f,.66f))+7.1f,gl*.52f));let gw=_e30-.5f;let gx=vec2f(.24f*gv,.22f*gw)*gu;let _e46=t_dt(vec2f(dot(gt,vec2f(5.1f,3.7f)),gl*2.3f));let gy=_e46-.5f;let gz=((gt/vec2(_e4.x))+vec2(.114f*gy))+vec2(gx.x);let ha=((gl/_e4.y)+(.19f*gy))+gx.y;let hb=.32f*(.36f/_e4.x);return vec4f(gz.x,ha+(hb*gt.y),gz.y+.37f,(ha-(hb*gt.x))+.57f);}
fn t_hc(hd:vec2f,he:f32,hf:f32,hg:f32,hh:f32)->vec4f{var uv:vec4f;let _e5=t_gj(hd,he,hf,hg);uv=_e5;let hn=clamp(hh,0f,1f)*smoothstep(.035f,.12f,hf);if(hn>.001f){let ho=hd*hf;let hp=dot(ho,vec2f(3.4f,-2.6f))+(he*1.9f);let hq=dot(ho,vec2f(2.1f,3.1f))-(he*1.35f);let hr=smoothstep(.28f,.92f,sin(hq)*sin((hp*.65f)+1.1f));let hs=((.105f*hn)*hr)*cos(hp);let ht=((-.072f*hn)*hr)*sin(hq);let hu=dot(ho,vec2f(-2.8f,3.6f))+(he*1.15f);let hv=smoothstep(.42f,.96f,cos(hu)*sin((he*2.4f)-(hp*.4f)));let hw=((.068f*hn)*hv)*sin(hu);let _e74=uv;uv=_e74+vec4f(hs+hw,ht,-(hs+hw),ht);}
let _e80=uv;return _e80;}
fn t_hx(hy:vec2f,hz:vec2f)->vec3f{let ic=floor(hy);let id=fract(hy);let _e4=t_dq(ic);let _e9=t_dq(ic+vec2f(1f,0f));let _e14=t_dq(ic+vec2f(0f,1f));let _e19=t_dq(ic+vec2f(1f,1f));let ii=(id*id)*(vec2(3f)-(2f*id));let ij=(6f*id)*(vec2(1f)-id);let ik=mix(vec2f(_e4,_e14),vec2f(_e9,_e19),ii.x);let il=mix(ik.x,ik.y,ii.y);let im=ij*vec2f(mix(_e9-_e4,_e19-_e14,ii.y),ik.y-ik.x);let in=hz*hz;let io=vec2(1f)/(vec2(1f)+(.13461539f*in));let ip=vec2(1f)/(vec2(1f)+(.41666666f*in));return vec3f(.5f+(((il-.5f)*io.x)*io.y),(im*ip)*io.yx);}
fn t_iq(ir:vec2f,is:f32,it:vec2f,iu:vec2f)->vec3f{var detail:vec3f;let iz=iu/vec2(is);let ja=iz*vec2f(1.65f,.23f);let jb=it*ja;let _e16=t_dz(.5f*max(jb.x,jb.y));if(_e16<=0f){return vec3(0f);}
let _e22=t_hx(ir*ja,jb);detail=_e16*vec3f(_e22.x-.5f,_e22.y,.14f*_e22.z);let je=it*(2.7f*iz);let _e41=t_dz(.5f*max(je.x,je.y));if(_e41>0f){let _e47=t_hx(ir*(2.7f*iz),je);let _e48=detail;detail=_e48+(_e41*vec3f(.21f-smoothstep(.62f,.92f,_e47.x),-.55f*_e47.yz));let jh=iz*vec2f(13f,4f);let ji=it*jh;let _e69=t_dz(max(ji.x,ji.y));if(_e69>0f){let jk=(ir*jh)+vec2f(1.8f*_e47.x,_e22.x);let _e79=t_hx(jk,ji);let _e80=detail;detail=_e80+(_e69*vec3f(1.8f*(_e79.x-.5f),_e79.y,.31f*_e79.z));}
}
let _e93=detail;return _e93;}
fn t_jm(jn:vec2f,jo:vec2f,jp:f32,jq:f32,jr:f32,js:vec2f)->vec3f{var out_v:vec3f=vec3(0f);let jz=jq*(1f-(.92f*jr));let ka=js/vec2f(.36f,.48f);let kb=mix(vec2f(42f,290f),vec2f(225f,38f),jz)*ka;let kc=jo*kb;let _e29=t_dz(.85f*max(kc.x,kc.y));if(_e29>0f){let _e36=t_hx(jn*kb,kc);let _e42=t_dz(1.6f*max(kc.x,kc.y));let kg=_e36.x-.5f;let kh=mix(kg,(.19f-abs(kg))*1.4f,.55f*_e42);let ki=mix(1f,1.35f*clamp(-(kg)*6f,-1f,1f),.45f*_e42);let _e66=out_v;out_v=_e66+(_e29*vec3f(kh,(_e36.y*ki)*mix(.3f,.82f,jz),(_e36.z*ki)*mix(.72f,.26f,jz)));}
let kj=mix(vec2f(175f,620f),vec2f(620f,230f),jz)*ka;let kk=jo*kj;let _e96=t_dz(.95f*max(kk.x,kk.y));let kl=_e96*(1f-smoothstep(.00035f,.0014f,jp));if(kl>0f){let _e110=t_hx((jn*kj)+vec2f(7.3f,13.1f),kk);let _e111=out_v;out_v=_e111+(kl*vec3f(2.15f*(_e110.x-.5f),1.15f*_e110.y,.82f*_e110.z));}
let kn=mix(vec2f(460f,1420f),vec2f(1480f,520f),jz)*ka;let ko=jo*kn;let _e140=t_dz(.95f*max(ko.x,ko.y));let kp=_e140*(1f-smoothstep(.00018f,.00072f,jp));if(kp>0f){let _e154=t_hx((jn*kn)+vec2f(-19.4f,27.8f),ko);let _e155=out_v;out_v=_e155+(kp*vec3f(1.95f*(_e154.x-.5f),_e154.y*mix(.55f,1.32f,jz),_e154.z*mix(1.2f,.48f,jz)));}
let _e174=out_v;return _e174;}
fn t_kr(ks:vec3f,kt:vec3f,ku:vec3f,kv:f32)->f32{let la=saturate(dot(ks,ku));let lb=saturate(dot(ks,kt));let lc=max(0f,dot(kt,ku)-(la*lb));let ld=(.36f*kv)*kv;let le=1f-((.5f*ld)/(ld+.33f));let lf=(.45f*ld)/(ld+.09f);return le+((lf*lc)/max(.22f,max(la,lb)));}
fn t_lg(lh:f32,li:f32)->f32{let ll=1f/max(lh,.18f);let lm=max(1f-(li*li),.0001f);return((2f+ll)*pow(lm,.5f*ll))/6.2831855f;}
fn t_ln(lo:vec2f,lp:vec2f,lq:f32,lr:vec2f)->vec3f{let lw=vec2f(11f,14f)*(lr/vec2f(.36f,.48f));let lx=max(lp.x*lw.x,lp.y*lw.y);let _e21=t_dz(lx*1.15f);if(_e21<=0f){return vec3f(.038f,0f,0f);}
let ma=lo*lw;let mb=floor(ma);let _e34=t_dq(mb+vec2f(89.2f,23.4f));let mc=smoothstep(.68f,.82f,_e34);if(mc<=0f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let _e49=t_dq(mb+vec2f(17.3f,41.9f));let _e54=t_dq(mb+vec2f(53.1f,11.7f));let mf_1=((ma-mb)-vec2(.5f))-(.16f*(vec2f(_e49,_e54)-vec2(.5f)));let mg=dot(mf_1,mf_1);if(mg>.17f){return vec3f(mix(.038f,0f,_e21),0f,0f);}
let mh=sqrt(mg);let mi=atan2(mf_1.y,mf_1.x);let mj=_e49*6.2831855f;let mk=((1f+(.18f*cos((5f*mi)+mj)))+(.12f*sin((9f*mi)-mj)))+(.1f*clamp(lq,-.5f,.5f));let ml=(.16f+(.13f*_e54))*mk;let mm=max(lx*.95f,ml*.22f);let mn=1f-smoothstep(ml-mm,ml+(.4f*mm),mh);let mo=smoothstep(ml*.55f,ml*.88f,mh)*mn;let mp=mn*((.72f+(.35f*mo))+(.22f*clamp(lq,-.4f,.4f)));let mq=mf_1/vec2(max(mh,.02f));let mr=((mo*(1f-smoothstep(ml*.84f,ml+(.35f*mm),mh)))*mc)*_e21;return vec3f(mix(.038f,saturate(mp)*mc,_e21),mq.x*mr,mq.y*mr);}
fn t_ms(mt:vec4f,mu:f32,mv:vec4f,mw:f32,mx:vec2f,my:vec2f,mz:f32)->vec3f{var r:vec3f=vec3(0f);let _e16=t_dt(vec2f(dot(my,vec2f(.72f,-.54f)),(mz*.65f)+4.3f));let _e26=t_dt(vec2f(dot(my,vec2f(-.48f,.86f))+13.7f,mz*1.35f));let nj=smoothstep(.32f,.78f,(.65f*_e16)+(.35f*_e26));if(nj<=.005f){return vec3(0f);}
if(mu<1f){let _e46=t_ln(mt.xy,mv.xy,mw,mx);r=_e46;}
if(mu>0f){let _e49=r;let _e52=t_ln(mt.zw,mv.zw,mw,mx);r=mix(_e49,_e52,mu);}
let _e54=r;return _e54*nj;}
fn t_nk(nl:f32,nm:f32,nn:f32,no:f32,np:f32,nq:f32,nr:f32,ns:f32,nt:f32,nu:f32,nv:f32,nw:vec2f,nx:f32,ny:vec2f)->Taa{var local:bool;var local_1:bool;var local_2:bool;let on=clamp(nv,0f,1f);let oo=smoothstep(-.42f,.65f,-(no));let op=(smoothstep(.1f,.82f,no)*smoothstep(.45f,2.8f,nl))*nt;let oq=smoothstep(.12f,.7f,nn);let or=smoothstep(.018f,.095f,nm);let os=or*(1f-smoothstep(.2f,(2.6f+nm)+(1.5f*on),nl));if(os<=0f){local=ns<=.001f;}else{local=false;}
let _e52=local;if _e52{local_1=nl>.36f;}else{local_1=false;}
let _e58=local_1;if _e58{local_2=op<=.01f;}else{local_2=false;}
let _e64=local_2;if _e64{return Taa(vec3(1f),vec3f(.075f,.12f,.026f),0f,0f,0f);}
let ot=vec2f(dot(nw,vec2f(.76f,-.65f)),nx)*4.4f;let _e84=t_ec(ot,ny*4.4f);let ov=vec2f(dot(nw,vec2f(-.55f,.83f))+3.7f,nx)*14f;let _e96=t_ec(ov,ny*14f);let _e113=t_ec(vec2f(dot(nw,vec2f(.82f,.57f))*12f,nx*1.15f),vec2f(ny.x*12f,ny.y*1.15f));let oy=clamp(((.46f*oo)+(.86f*oq))+(.8f*on),0f,1f);let oz=((((_e84+(.24f*(_e96-.5f)))+(.34f*nq))+(.32f*(1f-nr)))+(.2f*nu))+(.42f*on);let pa=smoothstep(.32f,.78f,oz);let pb=clamp((((os*oy)*nt)*pa)*(((.44f+(.38f*(1f-np)))+(.36f*oq))+(.48f*on)),0f,.84f);let pc=mix(vec3f(.042f,.078f,.018f),vec3f(.112f,.162f,.032f),clamp(((.55f*_e84)+(.3f*_e96))+(.25f*oq),0f,1f));let pd=smoothstep(.26f,.84f,_e113)*smoothstep(.02f,.14f,nm);let pe=clamp((((.62f*ns)*(.5f+(.5f*_e113)))+((((os*(1f-nr))*.28f)*pd)*(.55f+(.45f*oo))))+((((or*oo)*.14f)*pd)*(1f-smoothstep(1.2f,6f,nl))),0f,.56f);let pf=(.23f+(.12f*_e84))+(.16f*on);let pg=smoothstep(.015f,.085f,nm)*(1f-smoothstep(.01f,pf,nl));let ph=(smoothstep(.01f,.1f,nm)*(1f-smoothstep(.12f,(.85f+nm)+(.5f*on),nl)))*saturate(((.65f+nq)+(1f-np))+(.45f*on));let pi=clamp(max(ph,max(.76f*pg,.52f*pe)),0f,1f);let pj=vec3(1f)+((op*((.09f*smoothstep(.35f,.85f,_e84))*(1f-nq)))*vec3f(1.05f,1f,.92f));let pk=mix(vec3(1f),vec3f(.52f,.46f,.38f),.68f*pg);let pl=vec3(1f-(.4f*pe));return Taa((pj*pk)*pl,pc,pb,pi,pe);}
fn t_pm(pn:f32,po:f32)->f32{return 1f-pow(1f-pn,(4f*po)*po);}
fn t_pr(ps:vec3f,pt:f32,pu:f32,pv:f32,pw:f32,px:f32,py:f32,pz:vec4f,qa:f32)->vec4f{var pigment:vec3f;var out_rough:f32;pigment=ps;out_rough=py;if(px>0f){let qk=saturate(-2.4f*pt)*px;let ql=saturate(2.8f*pt)*px;let qm=dot(ps,vec3f(.3f,.6f,.1f));let qn=(qk*smoothstep(.94f,.3f,pu))*pw;let qo=vec3f(.3f,.135f,.055f)*clamp((qm*3.4f)+.26f,.3f,1.45f);let _e43=pigment;pigment=mix(_e43,qo,.54f*qn);let qp=clamp(pz.w,0f,1f);let qq=1f-(.55f*clamp(qa,0f,1f));let qr=clamp(((qp*qn)*qq)*1.15f,0f,.92f);let _e65=pigment;pigment=mix(_e65,pz.xyz,qr);let _e68=out_rough;let _e69=out_rough;out_rough=mix(_e68,clamp(_e69-.22f,.54f,.8f),.78f*qr);let _e78=pigment;pigment=_e78*(vec3(1f)-(qk*vec3f(.11f,.2f,.28f)));let qs=1f+(.45f*clamp(qa,0f,1f));let qt=(vec3(qm*1.24f)*vec3f(.99f,.98f,.94f))+vec3f(.016f,.016f,.014f);let _e108=pigment;pigment=mix(_e108,qt,clamp((.28f*qs)*ql,0f,.52f));let _e116=out_rough;out_rough=mix(_e116,clamp(.9f+(.06f*clamp(qa,0f,1f)),.9f,.97f),ql);let _e128=pigment;pigment=_e128*(1f+((px*pw)*clamp(.2f*pv,-.18f,.22f)));}
let _e139=pigment;let _e140=out_rough;return vec4f(_e139,_e140);}
fn t_qu(qv:f32,qw:f32,qx:f32,qy:f32,qz:f32,ra:f32,rb:f32,rc:f32,rd:f32)->f32{let rn=saturate(-1.85f*qv);let ro=qy+(qz*(((rn*(.5f+(.5f*ra)))-(1.4f*qv))+(.36f*qx)));return saturate((mix(ro,qw,rb)+((.55f*qz)*rc))-(.28f*rd));}
fn t_rp(rq:f32,rr:f32,rs:f32,rt:f32)->f32{let _e6=t_er(rq,rr,rs);return(1.8f*rt)*_e6;}
fn t_ry(rz:f32)->f32{return smoothstep(.14f,.24f,rz);}
fn t_sb(sc:f32,sd:f32,se:f32)->f32{let _e3=t_ry(se);return(_e3*smoothstep(.025f,.065f,sc))*smoothstep(.005f,.01f,sd);}
fn t_si(sj:f32)->f32{return max(4f*sj,.005f);}
fn t_sl(sm:f32,sn:f32,so:f32)->f32{let _e6=t_gf(sn);return log2(max(((.75f*sm)*so)/_e6.x,1f));}
fn t_ss(st:f32,su:f32)->f32{return st/max(.0066f,.45f*su);}
fn t_sx(sy:f32,sz:f32,ta:f32,tb:f32,tc:f32,td:f32,te:f32)->f32{let tm=min(tc,.085f)*smoothstep(.015f,.11f,tb);let tn=smoothstep(.6f,2f,sz/max(ta,.000001f));let to=mix(1f-smoothstep(3.5f,8f,sy),tn,te);let _e30=t_dz(ta/max(.0001f,.84f*tm));return(to*_e30)*smoothstep(.32f,.88f,td);}
fn t_tp(tq:f32,tr:f32,ts:f32,tt:f32)->f32{return mix(ts,tt,tq/max(tq-tr,.000001f));}
fn t_ty(tz:f32,ua:f32,ub:f32,uc:f32)->f32{let uh=(tz-ua)-(ub*uc);return smoothstep(.025f,.12f+(ub*.13f),uh);}
fn t_ui(uj:f32,uk:f32,ul:f32,um:f32)->f32{let ur=((uj*uk)*smoothstep(0f,.22f,ul))*um;return 1f-(.72f*ur);}
fn t_us(ut:vec3f)->vec2f{var h:u32;let uv_1=bitcast<vec3<u32>>(vec3<i32>(ut));h=(((uv_1.x*2654435769u)+(uv_1.y*2246822507u))+(uv_1.z*3266489909u))+1757159915u;let _e17=h;let _e18=h;h=(_e17^(_e18>>16u))*2146121005u;let _e24=h;let _e25=h;h=(_e24^(_e25>>15u))*2221713035u;let _e31=h;let _e32=h;h=_e31^(_e32>>16u);let _e36=h;let _e40=h;return vec2f(f32(_e36&4095u),f32(_e40>>20u))/vec2(4096f);}
fn t_uw(ux:vec2f)->f32{return fract((ux.x*91.6875f)+(ux.y*13.875f));}
fn t_uz(va:vec3f,vb:vec3f,vc:bool)->Tag{var first:f32=4096f;var second:f32=4096f;var nearest:vec3f=vec3(0f);var next:vec3f=vec3(0f);var seed:f32=0f;var z:i32=-1i;var y:i32;var x:i32;var jitter:vec3f;var weight:f32;var age:f32;let vg=floor(va);loop{let _e18=z;if(_e18<=1i){}else{break;}
{y=-1i;loop{let _e23=y;if(_e23<=1i){}else{break;}
{x=-1i;loop{let _e28=x;if(_e28<=1i){}else{break;}
{let _e31=x;let _e33=y;let _e35=z;let vh=vg+vec3f(f32(_e31),f32(_e33),f32(_e35));jitter=vec3f();weight=f32();age=f32();if vc{let _e45=t_us(vh);jitter=vec3f(_e45,fract((_e45.x*43.6875f)+(_e45.y*71.3125f)));weight=mix(.72f,1.28f,fract((_e45.x*17.3125f)+(_e45.y*31.125f)));let _e66=t_uw(_e45);age=_e66;}else{let _e74=t_dq(vh.xy+(vec2f(37f,17f)*vh.z));let _e86=t_dq((vh.xy+(vec2f(11f,29f)*vh.z))+vec2f(53.1f,91.7f));jitter=vec3f(_e74,_e86,fract((_e74*43.7f)+(_e86*71.3f)));weight=mix(.72f,1.28f,fract((_e74*17.3f)+(_e86*31.1f)));age=fract((_e74*91.7f)+(_e86*13.9f));}
let _e112=jitter;let vl=(((vh+vec3(.15f))+(.7f*_e112))-va)*vb;let _e119=weight;let _e120=weight;let vm=dot(vl,vl)/(_e119*_e120);let _e123=first;if(vm<_e123){let _e125=first;second=_e125;let _e126=nearest;next=_e126;first=vm;nearest=vl;let _e127=age;seed=_e127;}else{let _e128=second;if(vm<_e128){second=vm;next=vl;}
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
let _e139=second;let _e141=first;let _e146=next;let _e147=nearest;let _e153=seed;let _e155=nearest.z;let _e160=next;let _e161=nearest;let _e162=next;return Tag((.5f*(sqrt(_e139)-sqrt(_e141)))/max(length(_e146-_e147),.001f),_e153,_e155/max(vb.z,.001f),_e160,_e161-_e162);}
fn t_vn()->f32{let _e3=u.ba.z;let _e7=u.ba.y;let _e15=u.ba.x;let vo=(_e3*smoothstep(0f,.001f,_e7))*smoothstep(0f,1f,_e15);let _e23=u.bb.w;return 1f-smoothstep(.08f,.35f,saturate(vo+_e23));}
fn t_vp(vq:vec3f,vr:vec3f,vs:f32,vt:f32,vu:f32)->Tbx{let wa=normalize(vr.yz);let _e8=t_hc(wa,vr.x,vs,vt,vu);let _e9=dpdx(vq);let _e10=dpdy(vq);let _e11=dpdx(vr);let _e12=dpdy(vr);let _e13=dpdx(wa);let _e14=dpdy(wa);let _e15=dpdx(_e8);let _e16=dpdy(_e8);return Tbx(_e9,_e10,_e11,_e12,_e13,_e14,_e8,_e15,_e16);}
fn t_wc(wd:f32,we:f32)->f32{let _e5=u.ax.x;let _e9=u.ax.y;let _e13=u.ax.z;let _e17=u.ax.w;let _e18=t_fa(wd,we,_e5,_e9,_e13,_e17);return _e18;}
fn t_wh(wi:f32)->f32{var local_3:bool;let _e4=u.ao.w;let _e8=u.ao.w;let _e12=u.aw.w;let _e17=u.ax.x;if!(_e17>0f){let _e26=u.ax.z;local_3=_e26>0f;}else{local_3=true;}
let _e30=local_3;return select(_e4,mix(_e8,_e12,wi),_e30);}
fn t_wk(wl:f32)->f32{return smoothstep(.004f,.015f,wl);}
fn t_wn(wo:f32,wp:f32)->f32{let _e5=u.ao.x;let _e6=t_vn();let _e8=t_sb(wo,_e5,wp*_e6);return _e8;}
fn t_ws()->f32{let _e3=u.bd.x;let _e12=u.bd.z;let _e16=u.bd.w;return(.2f*smoothstep(0f,.01f,_e3))*(_e12+_e16);}
fn t_wt(wu:f32,wv:f32,ww:f32)->f32{let _e6=u.ao.x;let _e10=u.ap.z;let _e11=t_ws();let _e18=t_rp(wu,_e6,wv,_e10*(1f+(_e11*(1f-ww))));return _e18;}
fn t_xa(xb:vec4f,xc:f32,xd:i32,xe:f32)->f32{var h_1:f32=0f;if(xc<1f){let _e11=textureSampleLevel(bark_atlas_a,bark_repeat,xb.xy,xe);h_1=_e11.z;}
if(xc>0f){let _e15=h_1;let _e19=textureSampleLevel(bark_atlas_a,bark_repeat,xb.zw,xe);h_1=mix(_e15,_e19.z,xc);}
let _e22=h_1;return _e22-.5019608f;}
fn t_xj(xk:vec4f,xl:vec4f,xm:f32,xn:i32,xo:f32,xp:f32)->f32{var gap:f32;var travel:f32=0f;var i:i32=1i;let _e7=t_xa(xk,xm,xn,xo);gap=.49803922f-_e7;loop{let _e14=travel;if(_e14<1f){}else{break;}
{let _e17=i;let xx=min(1f,f32(_e17)*xp);let _e25=t_xa(xk-(xx*xl),xm,xn,xo);let xy=(.49803922f-xx)-_e25;if(xy<=0f){let _e29=gap;let _e30=travel;let _e31=t_tp(_e29,xy,_e30,xx);travel=_e31;break;}
gap=xy;travel=xx;}
continuing{let _e33=i;i=_e33+1i;}
}
let _e35=travel;return _e35;}
fn t_xz(ya:vec4f,yb:vec4f,yc:f32,yd:i32,ye:f32,yf:f32,yg:f32)->f32{var horizon:f32=0f;var i_1:i32=1i;let yo=.49803922f-yf;loop{let _e13=i_1;if(_e13<=3i){}else{break;}
{let _e16=i_1;let _e17=i_1;let yp=.075f*f32(_e16*_e17);let _e24=t_xa(ya+(yp*yb),yc,yd,ye);let _e25=horizon;let _e26=t_ty(_e24,yo,yp,yg);horizon=max(_e25,_e26);}
continuing{let _e29=i_1;i_1=_e29+1i;}
}
let _e31=horizon;return _e31;}
fn t_yr(ys:vec3f,yt:f32,yu:vec3f,yv:vec3f,yw:vec2f,yx:f32,yy:f32,yz:f32,za:f32,zb:i32,zc:f32,zd:Tbx)->Tcz{var travel_1:f32=0f;var horizon_1:f32=0f;var local_4:bool;let zq=zd.by;let zr=zd.bz;let zs=normalize(ys.yz);let zt=zd.ce;let zu=zd.cf;let zv=zd.cg;let _e21=u.bh;let zw=_e21.xyz-yu;let zx=normalize(zw);let zy=dot(zx,yv);let zz=max(yw.x,yw.y);let aaa=length(zw);let _e30=t_sb(yt,za,yy);let _e36=t_ry(yy);let _e37=t_sx(aaa,yx,zz,yt,za,zy,_e36);let aac=(1f-(_e30*(1f-yz)))*_e37;let _e44=t_dz(zz/max(.84f*za,.0001f));let aad=mix(aac,_e44,_e30);if((yx*max(aac,aad))<=0f){return Tcz(ys,zt,1f);}
let aae=cross(zr,yv);let aaf=cross(yv,zq);let aag=dot(zq,aae);let aah=sign(aag)/max(abs(aag),.0000000001f);let aai=vec2f(dot(zx,aae),dot(zx,aaf))*((aah*yx)/max(zy,.38f));let aaj=((zu*aai.x)+(zv*aai.y))*aac;let _e74=t_ei(zs);let aal=1f-smoothstep(2.8f,4.5f,aaa);let _e80=t_gf(za);let _e90=textureDimensions(bark_atlas_a,0i);let aan=max(yw.x/_e80.x,yw.y/_e80.y)*f32(_e90.x);let aao=log2(max(max(1f,yx/.006f),4f*aaa));let aap=log2(max(1f,2f*aaa));let aaq=max(mix(aao,aap,aal),log2(max(1f,aan)));let aar=mix(8f,12f,smoothstep(.012f,.042f,yx));let aas=mix(4f,aar,aal);let aat=1f/aas;if(aac>0f){let _e129=t_xj(zt+(.49803922f*aaj),aaj,_e74,zb,aaq,aat);travel_1=_e129;}else{let _e130=t_xa(zt,_e74,zb,aaq);travel_1=.49803922f-_e130;}
let _e132=travel_1;let aav=select(0f,_e132-.49803922f,aac>0f);let aaw=zt-(aav*aaj);let _e142=u.bi;let aax=_e142.xyz;let aay=dot(yv,aax);if(aay>0f){local_4=zc>0f;}else{local_4=false;}
let _e154=local_4;if _e154{let aaz=vec2f(dot(aax,aae),dot(aax,aaf))*(aah*yx);let aba=(zu*aaz.x)+(zv*aaz.y);let _e165=travel_1;let _e166=t_xz(aaw,aba,_e74,zb,aaq,_e165,aay);horizon_1=_e166;}
let abb=ys-(((zd.ca*aai.x)+(zd.cb*aai.y))*(aav*aac));let _e177=horizon_1;let _e178=t_ui(zc,aad,aay,_e177);return Tcz(abb,aaw,_e178);}
fn t_abc(abd:f32)->f32{let abf=1.1f*abd;if(abf<.1f){return(5f*abf)*abf;}
let abg=max(abf-1f,0f);return(abf-.05f)-((5f*abg)*abg);}
fn t_abh(abi:f32,abj:f32)->f32{return clamp(((1.1f*abi)-abj)/.1f,0f,1f);}
fn t_abm(abn:f32)->f32{let abp=clamp(abn,0f,1f);return(((abp*abp)*abp)*(1f-(.5f*abp)))+max(abn-1f,0f);}
fn t_abq(abr:f32,abs_:f32,abt:f32)->f32{let abx=max(abt,.001f);if(abs_<.001f){return smoothstep(-1f-abx,-1f+abx,abr)*(1f-smoothstep(1f-abx,1f+abx,abr));}
let aby=abr+(.5f*abs_);let abz=abr-(.5f*abs_);let _e32=t_abm(((aby+1f)+abx)/(2f*abx));let _e39=t_abm(((abz+1f)+abx)/(2f*abx));let aca=_e32-_e39;let _e47=t_abm(((aby-1f)+abx)/(2f*abx));let _e54=t_abm(((abz-1f)+abx)/(2f*abx));let acb=_e47-_e54;return((2f*abx)*(aca-acb))/abs_;}
fn t_acc(acd:vec2f,ace:f32,acf:f32,acg:vec2f,ach:vec4f,aci:vec2<i32>)->vec2f{var clear:vec2f=vec2(1f);var y_1:i32;var x_1:i32;var z_1:i32;let acp=.5f*ach.y;let acq=.06f*ach.y;let acr=acp/.8f;let acs=max(1f/max(ach.x,.001f),acq/.3f);let _e24=t_abc(.8f);let acu=((((_e24*.406f)*5.3333335f)*.8f)*.8f)*(acq/acs);let acv=vec2(1f-exp(-(acu)));let _e48=t_dz(max(acg.x/min(.5f*acf,ach.y),acg.y/acs));if(_e48<=0f){return acv;}
let acx=vec3f((acd*acf)/vec2(acr),ace/acs);let acy=floor(acx);let acz=vec2f(-(acd.y),acd.x);let ada=min(i32(ceil(((.5f*acg.x)/acr)+.8f)),aci.x);let adb=fract(acx.z);let adc=(((.5f*acg.y)/acs)+.15f)+((1.15f*acq)/acs);let add=vec2<i32>(max(i32(ceil((adb-adc)-.5f)),-(aci.y)),min(i32(floor((adb+adc)-.5f)),aci.y));if(add.x>add.y){return acv*(1f-_e48);}
let ade=acf/acr;y_1=-(ada);loop{let _e111=y_1;if(_e111<=ada){}else{break;}
{x_1=-(ada);loop{let _e115=x_1;if(_e115<=ada){}else{break;}
{let _e118=x_1;let _e120=y_1;let adf=acy.xy+vec2f(f32(_e118),f32(_e120));if(abs(length(adf+vec2(.5f))-ade)>1.5f){continue;}
z_1=add.x;loop{let _e134=z_1;if(_e134<=add.y){}else{break;}
{let _e138=z_1;let adg=vec3f(adf,acy.z+f32(_e138));let _e153=t_dq((adg.xy+(vec2f(29f,13f)*adg.z))+vec2f(3.1f,47.9f));let _e165=t_dq((adg.xy+(vec2f(17f,37f)*adg.z))+vec2f(71.3f,23.7f));let _e173=t_abh(.8f,fract((_e153*91.7f)+(_e165*13.9f)));if(_e173<=0f){continue;}
let adk=adg+vec3f(_e153,_e165,.5f+(.3f*(fract((_e153*43.7f)+(_e165*71.3f))-.5f)));let adl=(adk-acx)*vec3f(acr,acr,acs);let adm=mix(.4f,1f,fract((_e153*17.3f)+(_e165*31.1f)));let adn=dot(adl.xy,acd)/(acp*adm);let ado=sqrt(max(1f-(adn*adn),0f));if(ado<=0f){continue;}
let adp=(acp*adm)*ado;let adq=(acq*adm)*ado;let adr=dot(adl.xy,acz)/adp;let ads=adl.z/adq;let adt=acg.x/adp;let adu=smoothstep(.58f,1f,abs(adr));let adv=1f+(((.21f-adu)*.7f)*(1f-smoothstep(.1f,.7f,adt)));let _e242=t_abq(adr,adt,.065f);let _e248=t_abq(ads/adv,acg.y/(adq*adv),.15f);let adw=_e242*_e248;let _e251=t_abq(adr,adt,.38f);let _e255=t_abq(ads,acg.y/adq,1f);let adx=_e251*_e255;let _e257=clear;clear=_e257*(vec2(1f)-(vec2f(adw,adx)*_e173));}
continuing{let _e265=z_1;z_1=_e265+1i;}
}
}
continuing{let _e268=x_1;x_1=_e268+1i;}
}
}
continuing{let _e271=y_1;y_1=_e271+1i;}
}
let _e273=clear;return mix(acv,vec2(1f)-_e273,_e48);}
fn t_ady(adz:vec2f,aea:f32,aeb:f32,aec:vec2f)->f32{let _e6=u.ba;let _e8=t_acc(adz,aea,aeb,aec,_e6,LENTICEL_GROOVE_CELLS);let aeh=_e8.y;let _e13=u.ba.y;let _e19=u.ba.z;return((.03f*_e13)*_e19)*aeh;}
fn t_aei(aej:vec2f,aek:f32,ael:f32,aem:vec2f)->f32{var local_5:bool;var local_6:bool;if false{let _e10=u.ba.z;local_5=_e10<=0f;}else{local_5=true;}
let _e14=local_5;if!(_e14){let _e21=u.ba.y;local_6=_e21<=0f;}else{local_6=true;}
let _e25=local_6;if _e25{return 0f;}
let _e27=t_ady(aej,aek,ael,aem);return _e27;}
fn t_aer(aes:f32,aet:f32)->f32{let _e5=u.ao.x;let _e6=t_er(aes,_e5,aet);let _e7=t_ws();return _e6*(1f+_e7);}
fn t_aew(aex:vec2f,aey:f32,aez:f32,afa:f32,afb:vec2f,afc:f32)->f32{let _e9=u.ao.x;let _e10=t_gf(_e9);let _e14=u.ao.x;let _e15=t_gj(aex,aey,aez,_e14);let _e16=t_aer(aez,afa);let _e26=textureDimensions(bark_atlas_a,0i);let afm=max(afb.x/_e10.x,afb.y/_e10.y)*f32(_e26.x);let afn=log2(max(max(1f,_e16/.006f),afm));let _e36=t_ei(aex);let _e40=u.bj.x;let _e42=t_xa(_e15,_e36,i32(_e40),afn);return(_e16*_e42)-afc;}
fn t_afp(afq:vec3f,afr:vec3f,afs:vec3f,aft:vec3f,afu:vec3f,afv:vec3f,afw:vec3f,afx:f32,afy:vec2f,afz:f32,aga:f32,agb:vec2f)->vec3f{var local_7:bool;var walk:f32;var correction:u32=0u;let _e14=u.bh;let ago=normalize(_e14.xyz-afw);let agp=dot(aft,ago);let agq=ago-(aft*agp);let agr=length(agq);if!(agr<.0001f){local_7=agp<=0f;}else{local_7=true;}
let _e30=local_7;if _e30{return afq;}
let ags=cross(afv,aft);let agt=cross(aft,afu);let agu=dot(afu,ags);let agv=sign(agu)/max(abs(agu),.0000000001f);let agw=agq/vec3(agr);let agx=vec2f(dot(agw,ags),dot(agw,agt))*agv;let agy=max((afy.x+afy.y)-afx,0f);let _e54=u.ap.z;walk=((_e54*agy)*agr)/max(agp,.3f);loop{let _e63=correction;if(_e63<2u){}else{break;}
{let _e66=walk;let agz=agx*_e66;let aha=(afq-(agz.x*afr))-(agz.y*afs);let ahb=normalize(aha.yz);let _e78=t_aei(ahb,aha.x,afz,agb);let _e79=t_aew(ahb,aha.x,afz,aga,agb,_e78);let ahd=max((afy.x+afy.y)-_e79,0f);let _e86=walk;let _e90=u.ap.z;walk=mix(_e86,((_e90*ahd)*agr)/max(agp,.3f),.5f);}
continuing{let _e98=correction;correction=_e98+1u;}
}
let _e101=walk;let ahe=agx*_e101;return(afq-(ahe.x*afr))-(ahe.y*afs);}
fn t_ahf(ahg:vec2f,ahh:vec2f,ahi:vec2f,ahj:i32,ahk:f32)->vec2f{let _e7=textureDimensions(bark_atlas_a,0i);let ahq=f32(_e7.x);let ahr=log2(ahq)+(.25f*log2(max(dot(ahh,ahh)*dot(ahi,ahi),.000000000000000000000001f)));let _e21=t_si(0f);let _e22=t_sl(_e21,ahk,ahq);let ahs=max(_e22,ahr);let _e26=textureSampleLevel(bark_atlas_a,bark_repeat,ahg,ahs);return(_e26.xy-vec2(.5019608f))*2.007874f;}
fn t_aht(ahu:vec2f,ahv:vec2f)->vec4f{var out:vec4f;let ahy=vec2f(830f,510f);let _e7=t_hx(ahu*ahy,ahv*ahy);let aia=_e7.x-.5f;let aib=vec2f(1460f,215f);let aic=ahv*aib;let _e21=t_hx((ahu*aib)+(vec2f(.58f,.09f)*aia),aic);let _e25=t_dz(max(aic.x,aic.y));let aif=_e25*(_e21.x-.5f);let _e37=t_dz(max(ahv.x*ahy.x,ahv.y*ahy.y));let aih=((_e25*vec2f(.36f,.053f))*_e21.yz)+((_e37*vec2f(.15f,.092f))*_e7.yz);out=vec4f((.78f*aif)+((.72f*aia)*_e37),aih,0f);let aii=vec2f(1930f,2990f);let aij=ahv*aii;let _e67=t_dz(max(aij.x,aij.y));if(_e67>0f){let ail=vec2f(.72f*aia,.85f*aif);let _e81=t_hx(((ahu*aii)+ail)+vec2f(37.1f,16.3f),aij);let ain=smoothstep(.68f,.95f,_e81.x);let _e86=out;out=_e86+(_e67*vec4f(.59f*(_e81.x-.5f),vec2f(-.11f,-.17f)*_e81.yz,1.08f*ain));}
let _e102=out;return _e102;}
fn t_aio(aip:vec2f,aiq:f32,air:f32,ais:vec2f,ait:f32)->vec4f{var skin:vec4f=vec4(0f);let aiz=aip*air;let _e17=t_ec(vec2f(dot(aiz,vec2f(319f,248f)),aiq*81f),ais*vec2f(405f,81f));let aja=_e17-.5f;if(ait<1f){let _e27=t_aht(vec2f(aiz.x,aiq),ais);skin=_e27*vec4f(1f,-(aip.y),1f,1f);}
if(ait>0f){let _e43=t_aht(vec2f(aiz.y,aiq)+vec2f(.031f,.113f),ais);let _e44=skin;skin=mix(_e44,_e43*vec4f(1f,aip.x,1f,1f),ait);}
let ajc=aiq*37f;let _e57=t_dq(vec2f(floor(ajc),17f));let aje=dot(aip,vec2f(cos(6.283185f*_e57),sin(6.283185f*_e57)));let ajf=(fract(ajc)-(.23f+(.54f*_e57)))+(.032f*aje);let _e78=skin.x;let ajg=(ajf*38f)+(.46f*_e78);let _e88=t_dz(ais.y*1600f);let _e91=skin.x;let ajh=(smoothstep(-.32f,.84f,aje)*_e88)*smoothstep(-.5f,.1f,aja+_e91);let aji=1f-smoothstep(0f,1f,abs(ajg));let ajj=1f-smoothstep(0f,1f,abs(ajg-.85f));let _e111=skin;return _e111+vec4f((.56f*aja)+(ajh*((.39f*ajj)-(.57f*aji))),0f,(ajh*.18f)*(aji-ajj),0f);}
fn t_ajk(ajl:vec3f,ajm:Tcz,ajn:f32,ajo:Tbx,ajp:vec3f,ajq:f32,ajr:f32,ajs:i32,ajt:vec2f,aju:vec3f,ajv:f32,ajw:f32,ajx:f32)->Tch{var a_1:vec4f=vec4(0f);var b_1:vec4f=vec4(0f);var detail_1:vec4f=vec4(0f);var lean:vec2f;var broad:vec2f=vec2(0f);var normal:vec3f;var fibre:vec3f=vec3(0f);var mf:vec3f=vec3(0f);var pigment_1:vec2f;let akl=normalize(ajl.yz);let akm=ajm.db;let _e16=t_ei(akl);let ako=vec2f(-(akl.y),akl.x);let akp=vec2f(dot(ajo.cc,ako),dot(ajo.cd,ako));let akq=vec2f(ajo.ca.x,ajo.cb.x);let akr=((ajo.by*akq.y)-(ajo.bz*akq.x))*sign((akp.x*akq.y)-(akp.y*akq.x));let aks=ajo.cf;let akt=ajo.cg;let aku=(ajo.by*akq.x)+(ajo.bz*akq.y);let akv=max(length(ajo.by),length(ajo.bz));let akw=smoothstep(.0005f,.002f,akv);let akx=1f-(.82f*akw);let aky=max(length(ajo.cc),length(ajo.cd));let akz=1f-smoothstep(.24f,.85f,aky);let _e79=textureDimensions(bark_atlas_b);let ala=i32(u32(round(log2(f32(_e79.x))))+1u)-1i;if(akz<=0f){let alb=textureLoad(bark_atlas_b,vec2(0i),ala);return Tch(ajp,0f,1f,vec4f(alb.xy,0f,0f));}
if(_e16<1f){let _e119=textureSampleGrad(bark_atlas_a,bark_repeat,akm.xy,aks.xy,akt.xy);a_1=_e119;let _e125=textureSampleGrad(bark_atlas_b,bark_repeat,akm.xy,aks.xy,akt.xy);detail_1=_e125;}
if(_e16>0f){let _e133=textureSampleGrad(bark_atlas_a,bark_repeat,akm.zw,aks.zw,akt.zw);b_1=_e133;let _e134=detail_1;let _e140=textureSampleGrad(bark_atlas_b,bark_repeat,akm.zw,aks.zw,akt.zw);detail_1=mix(_e134,_e140,_e16);}
if(akz<1f){let _e147=textureLoad(bark_atlas_b,vec2(0i),ala);let _e148=detail_1;detail_1=mix(_e147,_e148,akz);}
let _e151=a_1;let _e152=b_1;let ald=mix(_e151,_e152,_e16);let _e154=t_wk(ajn);let alf=mix((.45f*akz)*(1f-akw),1f,_e154);let _e163=t_el(ajn,ajq);let alg=(akz*_e154)*_e163;let alh=ald.z-.5019608f;let _e170=a_1.x;let _e175=b_1.x;let ali=vec2f(mix(-(akl.y)*(_e170-.5019608f),akl.x*(_e175-.5019608f),_e16),ald.y-.5019608f)*2.007874f;let alj=akr-(ajp*dot(ajp,akr));let alk=alj*inverseSqrt(max(dot(alj,alj),.000000000000000000000001f));let all_=cross(ajp,alk);let alm=all_*sign(dot(all_,aku));let aln=sqrt(max(.02f,1f-dot(ali,ali)));let alo=(akz*alf)*(.32f+(.24f*smoothstep(.01f,.05f,ajn)));let alp=smoothstep(0f,.002f,ajq);let _e216=u.bh;let alq=abs(dot(ajp,normalize(_e216.xyz-aju)));let alr=mix(.18f,1f,smoothstep(.1f,.58f,alq));let als=mix(.32f,1f,smoothstep(.1f,.54f,alq));let alt=max(alg,alo)*mix(.32f,ajr,alp);lean=ali*(alt*alr);if(ajw>0f){let _e244=t_ss(ajx,ajq);let alu=(ajw*akz)*max(_e244-alt,0f);if(_e16<1f){let _e257=t_ahf(akm.xy,aks.xy,akt.xy,ajs,ajq);broad=_e257*vec2f(-(akl.y),1f);}
if(_e16>0f){let _e265=broad;let _e269=t_ahf(akm.zw,aks.zw,akt.zw,ajs,ajq);broad=mix(_e265,_e269*vec2f(akl.x,1f),_e16);}
let _e275=lean;let _e276=broad;lean=_e275+(_e276*alu);}
let _e281=lean.x;let _e285=lean.y;normal=normalize(((ajp*aln)+(alk*_e281))+(alm*_e285));let _e290=t_gf(ajq);let alw=abs(aks)+abs(akt);let alx=max(1.15f*ajt.x,.00001f);let _e308=t_dz(akv/alx);let aly=(((ajt.y*akz)*alf)*smoothstep(0f,.001f,ajt.x))*_e308;if(aly>0f){if(_e16<1f){let _e319=t_iq(akm.xy,alx,alw.xy,_e290);fibre=_e319*vec3f(1f,-(akl.y),1f);}
if(_e16>0f){let _e330=t_iq(akm.zw,alx,alw.zw,_e290);let alz=_e330*vec3f(1f,akl.x,1f);let _e336=fibre;fibre=mix(_e336,alz,_e16);}
let _e338=fibre;fibre=_e338*aly;let _e341=detail_1.z;let _e343=fibre.x;detail_1.z=_e341+(.28f*_e343);let _e347=normal;let _e349=fibre.y;let _e352=fibre.z;normal=normalize(_e347-(.3f*((alk*_e349)+(alm*_e352))));}
let _e361=u.bh;let ama=length(_e361.xyz-aju);let amb=((((1f-smoothstep(1.4f,2.35f,ama))*(1f-smoothstep(.0007f,.0016f,akv)))*smoothstep(.18f,.55f,alq))*akz)*alf;if(amb>0f){if(_e16<1f){let _e391=t_jm(akm.xy,alw.xy,akv,alp,ajv,_e290);mf=_e391*vec3f(1f,-(akl.y),1f);}
if(_e16>0f){let _e402=t_jm(akm.zw,alw.zw,akv,alp,ajv,_e290);let amc=_e402*vec3f(1f,akl.x,1f);let _e408=mf;mf=mix(_e408,amc,_e16);}
let amd=smoothstep(.004f,.02f,ajq);let ame=((amb*mix(.24f,.56f,alg))*mix(.32f,1f,amd))*(1f-(.44f*ajv));let _e427=detail_1.z;let _e431=mf.x;detail_1.z=_e427+((.42f*ame)*_e431);let _e435=detail_1.w;let _e441=mf.x;detail_1.w=_e435+((mix(.26f,.64f,amd)*ame)*_e441);let _e444=normal;let _e448=mf.y;let _e451=mf.z;normal=normalize(_e444-((.86f*ame)*((alk*_e448)+(alm*_e451))));}
let _e459=detail_1;pigment_1=(2f*alf)*(_e459.zw-vec2(.5019608f));let _e470=t_dz(akv*880f);let amf=((1f-_e154)*akz)*_e470;if(amf>0f){let amg=vec2f(ajn*(length(ajo.cc)+length(ajo.cd)),abs(akq.x)+abs(akq.y));let _e487=t_aio(akl,ajl.x,ajn,amg,_e16);let _e488=normal;normal=normalize(_e488-((amf*alr)*((alk*_e487.y)+(alm*_e487.z))));let _e499=pigment_1.x;pigment_1.x=_e499+(amf*(_e487.x+_e487.w));}
let _e505=normal;let _e513=detail_1;let _e516=pigment_1.x;let _e518=pigment_1.y;return Tch(_e505,((alh*alt)*alp)*als,mix(1f,ald.w,alt*als),vec4f(_e513.xy,_e516,_e518*akx));}
fn t_ami(amj:vec3f,amk:f32,aml:Tch,amm:Tbx,amn:vec2f,amo:vec3f,amp:f32,amq:f32,amr:vec4f,ams:f32)->Tcm{var dash:vec2f=vec2(0f);var local_8:bool;let and=normalize(amj.yz);if(amr.z>0f){local_8=amr.y>0f;}else{local_8=false;}
let _e24=local_8;if _e24{let _e28=t_acc(and,amj.x,amk,amn,amr,LENTICEL_REACH_CELLS);dash=amr.z*_e28;}
let ane=1f-smoothstep(.24f,.85f,max(length(amm.cc),length(amm.cd)));let anf=mix(1f,.89f,amq*ane)-(.12f*aml.cl.z);let ang=vec3f(1.16f,1f,.76f)*aml.cl.z;let _e65=dash.x;let anh=(amo*max(vec3(.16f),vec3(1f)+ang))*(1f+(amr.w*_e65));let _e74=dash.y;let ani=(-.03f*amr.y)*_e74;let _e87=t_ei(and);return Tcm(aml,anh,clamp(amp*anf,.04f,1f),0f,aml.ck*(1f-(.12f*ams)),ani,1f,0f,amm.ce,_e87,abs(amm.cf)+abs(amm.cg),0f);}
fn t_anj(ank:f32,anl:f32,anm:f32)->f32{let anq=max(anm,0f);let anr=((.5208f*exp(-1.744f*anq))+((ank*.2839f)*exp(-2.376f*anq)))+((anl*.3891f)*exp(-1.619f*anq));let ans=((.754f*exp(-1.64f*anq))+((ank*.5795f)*exp(-2.4f*anq)))+((anl*.3038f)*exp(-1.44f*anq));let _e46=u.be.x;return mix(anr,ans,_e46);}
fn t_ant(anu:f32,anv:f32)->f32{return select(anu,anu+(.5f*anv),SMOOTH_BARK);}
fn t_any(anz:f32,aoa:f32)->f32{return anz*aoa;}
fn t_aod(aoe:f32)->f32{let _e8=t_dq(vec2f(aoe*53f,(aoe*131f)+11f));return _e8;}
fn t_aog(aoh:f32,aoi:f32,aoj:f32,aok:f32)->f32{let aop=aoi-aoh;let aoq=sqrt(max((aok*aok)-((.6f*aop)*aop),0f))/aop;if(aoq<.001f){return smoothstep(aoh,aoi,aoj);}
let aor=(aoj-aoh)/aop;let _e22=t_abm(aor+(.5f*aoq));let _e26=t_abm(aor-(.5f*aoq));return(_e22-_e26)/aoq;}
fn t_aos(aot:f32,aou:f32,aov:f32,aow:f32,aox:vec3f,aoy:f32,aoz:f32)->f32{let _e8=t_aog(aov,aov+aow,aot,aou);let api=clamp((aot-aov)/(aov+(2f*aow)),0f,1f);let _e21=t_aog(aov+aow,aov+(2.2f*aow),aot,aou);let apj=_e8*(1f-_e21);return(((_e8*aoy)+((aox.x*api)*_e8))+((aox.y*apj)*aoy))+(((aox.z*1f)*apj)*smoothstep(0f,.25f,aoz));}
fn t_apk(apl:vec2f,apm:f32,apn:f32,apo:f32,app:vec2f,apq:vec2f,apr:vec4f,aps:vec3f)->Tdd{var edge:f32;var relief:f32;let aqb=aps.x;let aqc=apr.z;let aqd=apr.w;let aqe=select(0f,aps.z,SMOOTH_BARK);let _e15=t_ant(aqd,aqe);let _e17=t_anj(aqc,_e15,aps.y);let _e19=t_any(apr.x,apo);let aqh=Tdd(_e17,.5f,.5f,vec3(.5f),1f);if(_e19<=0f){return aqh;}
let aqi=_e19*(1f+max(apr.y,0f));let aqj=1f+(3f*aqe);let aqk=_e19*aqj;let aql=max(app.x,app.y)/_e19;let aqm=1f+max(apr.y,0f);let aqn=vec3f((apl*apn)/vec2(aqk),apm/aqi);let _e71=t_ec(vec2f(dot(aqn.xy,vec2f(.9f,-.7f)),aqn.z*1.3f),vec2f((app.x*1.14f)/aqk,(app.y*1.3f)/aqi));let _e90=t_ec(vec2f(dot(aqn.xy,vec2f(-.6f,1.1f)),aqn.z*1.1f),vec2f((app.x*1.3f)/aqk,(app.y*1.1f)/aqi));let aqo=vec2f(_e71,_e90);let aqp=(aqn+vec3f(.9f*(apq-vec2(.5f)),.45f*((apq.x+apq.y)-1f)))+(.55f*vec3f(aqo.x-.5f,aqo.y-.5f,.5f*(aqo.x-aqo.y)));let aqq=vec3f(aqj,aqj,aqm);let _e123=t_uz(aqp,aqq,false);let _e125=t_aod(_e123.ai);let aqt=(2f*_e125)-1f;let aqu=((2f*fract(_e125*71.7f))-1f)*clamp(_e123.aj,-1f,1f);let aqv=1f+(aqb*((.4f*aqt)+(.75f*aqu)));let aqw=.2f*max(aps.y,0f);let aqx=vec3f(aqc,aqd,aqe);edge=_e123.ah;let _e158=edge;let _e163=t_aos(_e158,aql,aqw+.012f,.14f,aqx,aqv,_e123.aj);relief=_e163;let _e168=u.be.x;if(_e168>0f){let aqy=vec2f(app.x/aqk,app.y/_e19)*8f;let _e188=t_ec(vec2f(dot(aqn.xy,vec2f(.8f,-.6f)),aqn.z*aqm)*8f,aqy);let _e203=t_ec((vec2f(dot(aqn.xy,vec2f(-.6f,.8f)),aqn.z*aqm)*8f)+vec2f(17.3f,29.1f),aqy);let _e204=edge;let arb=_e204+(.1f*((_e188+_e203)-1f));let _e215=t_aos(arb,aql,aqw+.006f,.06f,aqx,aqv,_e123.aj);let _e216=relief;let _e220=u.be.x;relief=mix(_e216,_e215,_e220);let _e222=edge;let _e226=u.be.x;edge=mix(_e222,arb,_e226);}
let _e228=edge;let ard=clamp(_e228/max(aql,.00001f),0f,1f);let _e235=relief;let _e245=edge;return Tdd(_e235,mix(.5f,_e125,ard),_e125,select(vec3(.5f),aqp+(_e123.ak/aqq),SMOOTH_BARK),clamp(.5f+(_e245/max(aql,.15f)),.5f,1f));}
fn t_are(arf:vec3f)->f32{let arh=floor(arf);let _e9=t_dq(arh.xy+(vec2f(37f,17f)*arh.z));let _e21=t_dq((arh.xy+(vec2f(11f,29f)*arh.z))+vec2f(53.1f,91.7f));let _e28=t_aod(fract((_e9*91.7f)+(_e21*13.9f)));return _e28;}
fn t_ark(arl:vec2f,arm:f32,arn:f32,aro:f32,arp:vec2f,arq:vec4f,arr:vec3f)->vec3f{var local_9:bool;var local_10:bool;var local_11:bool;if!(arq.x<=0f){local_9=aro<=0f;}else{local_9=true;}
let _e16=local_9;if!(_e16){local_10=arn<=aro;}else{local_10=true;}
let _e22=local_10;if _e22{return vec3f(.5f,0f,0f);}
let arz=.3f+(.7f*smoothstep(2.5f,20f,arn/aro));let _e41=t_dz(max(arp.x,arp.y)/(arq.x*arz));let asb=smoothstep(1f,2.5f,arn/aro)*smoothstep(0f,.002f,min(arq.x,aro));let asc=arr.z*asb;if(_e41<=0f){let _e56=t_abc(asc);return vec3f(.5f,_e56,0f);}
let asd=(arl*arn)/vec2(aro);let _e65=t_apk(asd,arm,aro,arz,arp,vec2(.5f),arq,arr);let _e69=t_ant(arq.w,arr.z);let _e71=t_anj(arq.z,_e69,arr.y);let asg=mix(.5f,_e65.df,asb*_e41);let ash=(_e65.de-_e71)*_e41;if false{local_11=arr.z<=0f;}else{local_11=true;}
let _e86=local_11;if _e86{return vec3f(asg,0f,ash);}
let _e90=t_are(_e65.dh);let _e91=t_abh(asc,_e90);let _e93=t_abh(asc,_e65.dg);let asj=mix(_e91,_e93,_e65.di);let _e96=t_abc(asc);return vec3f(asg,mix(_e96,asj,_e41),ash);}
fn t_ask(asl:vec3f,asm_:vec3f)->vec3f{let _e4=u.bb;let asp=mix(asl,_e4.xyz,asm_.z);let _e11=u.ba.w;let asq=asp*(1f+(_e11*asm_.y));let _e19=u.az;return mix(asq,_e19.xyz,asm_.x);}
fn t_asr(ass:f32,ast:f32,asu:vec3f,asv:f32,asw:f32,asx:f32,asy:f32,asz:f32,ata:f32,atb:f32,atc:vec2f,atd:f32,ate:vec2f,atf:f32)->Taa{var weather:Taa;let _e16=u.bi;let atu=dot(asu,_e16.xyz);let _e20=t_nk(ass,ast,asu.y,atu,asv,asw,asx,asy,asz,ata,atb,atc,atd,ate);weather=_e20;let _e24=weather.ad;let _e25=t_pm(_e24,atf);weather.ad=_e25;let _e26=weather;return _e26;}
fn t_atv(atw:Tch,atx:f32,aty:f32,atz:f32,aua:f32,aub:f32,auc:f32)->f32{let _e12=t_qu(atw.cj,atw.cl.x,atw.cl.z,atx,aty,atz,aua,aub,auc);return _e12;}
fn t_auk(aul:Tcm,aum:Tcm,aun:f32)->Tcm{let aur=Tch(normalize(mix(aul.cn.ci,aum.cn.ci,aun)),mix(aul.cn.cj,aum.cn.cj,aun),mix(aul.cn.ck,aum.cn.ck,aun),mix(aul.cn.cl,aum.cn.cl,aun));return Tcm(aur,mix(aul.co,aum.co,aun),mix(aul.cp,aum.cp,aun),mix(aul.cq,aum.cq,aun),mix(aul.cr,aum.cr,aun),mix(aul.cs,aum.cs,aun),mix(aul.ct,aum.ct,aun),mix(aul.cu,aum.cu,aun),mix(aul.cv,aum.cv,aun),mix(aul.cw,aum.cw,aun),mix(aul.cx,aum.cx,aun),mix(aul.cy,aum.cy,aun));}
fn t_aus(aut:Tbr,auu:Tbx,auv:vec2f,auw:f32)->Tcm{var mottle:f32=1f;var local_12:bool;var hit:Tcz;var surface:vec3f;var local_13:bool;var local_14:bool;var local_15:bool;var sample:Tch;var shoot:Tcm;var dash_1:vec2f=vec2(0f);var local_16:bool;var local_17:bool;var bark:vec3f;var own:f32;var plate_lip:f32;var visibility:f32;var rough:f32;let avb=normalize(aut.bs);let avc=aut.bv.x;let avd=normalize(aut.bu.yz);let ave=avd*avc;let avf=auu.by;let avg=auu.bz;let avh=auu.ca;let avi=auu.cb;let _e19=u.aq.x;let avj=max(_e19,.0001f);let _e27=u.aq.x;if(_e27>0f){let _e35=u.aq.y;local_12=_e35>0f;}else{local_12=false;}
let _e39=local_12;if _e39{let _e51=t_ec(vec2f(dot(ave,vec2f(.8f,.6f)),aut.bu.x)/vec2(avj),auv/vec2(avj));let _e52=mottle;let _e56=u.aq.y;mottle=_e52+(_e56*((2f*_e51)-1f));}
let _e67=t_wc(avc,max(aut.bv.y,0f));let _e68=t_wh(_e67);let _e71=u.an;let _e75=u.aw;let avn=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.av.w;let _e82=t_fr(avc,_e81);let _e85=u.av;let avp=mix(avn,_e85.xyz,_e82);let _e88=t_wk(avc);let _e92=u.ao.x;let _e93=t_fw(_e92,_e68);let _e97=u.ao.x;let avs=smoothstep(1f,2.5f,avc/max(_e97,.0001f));let _e104=t_wn(avc,_e68);let _e105=t_wt(avc,_e68,_e104);let avu=_e88*_e105;let avv=max(aut.bt.y,0f);let avw=auw*smoothstep(1.8f,3.5f,avv/max(avc,.000001f));let _e121=u.ba.z;let _e125=u.ba.y;let _e133=u.ba.x;let avx=(_e121*smoothstep(0f,.001f,_e125))*smoothstep(0f,1f,_e133);let _e141=u.bb.w;let avy=saturate(avx+_e141);let _e146=t_vn();let _e153=u.ao.x;let _e157=u.bj.x;let _e162=u.ap.y;let _e163=t_yr(aut.bu,avc,aut.bt,avb,auv,avu,_e68*_e146,aut.bw.z,_e153,i32(_e157),_e162,auu);hit=_e163;let _e166=hit.da;surface=mix(_e166,aut.bu,avy*.9f);let _e174=u.bh;let avz=distance(_e174.xyz,aut.bt);if SMOOTH_BARK{local_13=_e88>0f;}else{local_13=false;}
let _e184=local_13;if _e184{local_14=avx>0f;}else{local_14=false;}
let _e190=local_14;if _e190{let _e196=u.ap.z;local_15=_e196>0f;}else{local_15=false;}
let _e200=local_15;if _e200{let _e203=u.bh;let awa=dot(avb,normalize(_e203.xyz-aut.bt));let awb=max(auv.x,auv.y);let _e215=u.ba.y;let _e222=u.ap.z;let awc=((.03f*_e215)*avx)*_e222;let _e232=t_dz(awb/max(awc,.00000001f));let awd=(((1f-smoothstep(3f,8f,avz))*_e232)*smoothstep(.24f,.65f,awa))*avs;if(awd>0f){let _e241=surface;let awe=normalize(_e241.yz);let _e245=surface.x;let _e246=t_aei(awe,_e245,avc,auv);if(_e246>0f){let _e250=surface.x;let _e252=t_aew(awe,_e250,avc,_e68,auv,0f);let _e253=surface;let _e258=t_afp(_e253,avh,avi,avb,avf,avg,aut.bt,_e252-_e246,vec2f(_e252,0f),avc,_e68,auv);let _e259=surface;surface=mix(_e259,_e258,awd);}
}
}
let _e262=hit;let _e266=u.ao.x;let _e273=u.bj.x;let _e277=u.bf;let _e282=t_ajk(aut.bu,_e262,avc,auu,avb,_e88*_e266,mix(.32f,_e93,_e88),i32(_e273),_e277.xy,aut.bt,mix(1f,avy,_e88),_e104,avu);sample=_e282;if(_e88<1f){let _e288=sample;let _e289=mottle;let _e294=u.an.w;let _e297=u.ba;let _e298=t_ami(aut.bu,avc,_e288,auu,auv,avp*_e289,_e294,_e82,_e297,auw);shoot=_e298;if(_e88<=0f){let _e301=shoot;return _e301;}
}
let _e302=surface;let awi=normalize(_e302.yz);let _e308=u.ba.y;let awj=((.05f*_e308)*avx)*smoothstep(.55f,1.2f,avz);let awk=max(auv,vec2(awj));let _e319=surface.x;let _e323=u.ao.x;let _e326=u.bd;let _e329=u.ap;let _e334=u.bb.w;let _e336=t_ark(awi,_e319,avc,_e323,awk,_e326,vec3f(_e329.xw,_e334));if SMOOTH_BARK{let _e346=u.ba.z;local_16=_e346>0f;}else{local_16=false;}
let _e350=local_16;if _e350{let _e356=u.ba.y;local_17=_e356>0f;}else{local_17=false;}
let _e360=local_17;if _e360{let _e364=u.ba.z;let _e366=surface.x;let _e369=u.ba;let _e371=t_acc(awi,_e366,avc,awk,_e369,LENTICEL_REACH_CELLS);dash_1=_e364*_e371;}
let _e375=sample.cl.y;let _e379=u.az.w;let awm=_e375*_e379;let _e382=dash_1.x;let _e385=t_ask(avp,vec3f(awm,_e382,_e336.y));bark=_e385;let _e388=sample.cj;let awn=max(_e388,0f);let _e392=sample.cj;let awo=max(-(_e392),0f);let _e396=bark;let awp=dot(_e396,vec3f(.2126f,.7152f,.0722f));let _e403=bark;let _e407=u.at;let awq=(vec3(awp)-_e403)+_e407.xyz;let _e412=u.bi;let awr=smoothstep(-.45f,.65f,-(dot(avb,_e412.xyz)));let _e421=u.bi;let aws=saturate(.5f-(.5f*dot(avb,_e421.xyz)));let awt=aws*mix(.55f,1f,1f-smoothstep(0f,2.5f,avv));let _e438=bark;let _e441=u.ar;let _e446=u.ar.w;let _e452=u.as_;let _e457=u.as_.w;let _e462=u.at.w;let _e469=u.au;let _e474=u.au.w;let awu=((_e438+((_e441.xyz*_e446)*awo))+(((_e452.xyz*_e457)+(awq*_e462))*awn))+((_e469.xyz*_e474)*awt);let _e481=u.ap.x;own=_e481*((2f*_e336.x)-1f);let _e490=sample.cj;let awv=smoothstep(-.18f,.14f,_e490);let aww=smoothstep(.015f,.003f,max(auv.x,auv.y));plate_lip=_e336.z;let _e504=plate_lip;let _e509=own;let awx=vec3(1f+((.1f*avs)*_e504))+(((_e509*mix(.28f,.62f,awv))*mix(1f,.45f,aww))*vec3f(.32f,.27f,.19f));let awy=1f-smoothstep(0f,.22f+avc,avv);let _e530=mottle;let _e532=sample.ck;let _e536=u.an.w;let _e544=u.bg.x;let _e545=t_asr(avv,avc,avb,_e530,awo,_e532,avw,_e536,awm,aut.bw.x,ave,aut.bu.x,auv,_e544);let axa=_e545.ae;let _e549=sample.cl.z;let _e555=u.aq.y;let _e561=u.aq.x;let _e568=sample.cl.w;let axb=(1f+_e549)+(((.6f*_e555)*smoothstep(0f,.02f,_e561))*_e568);let _e572=mottle;let axc=saturate((((awu*awx)*_e572)*axb)*_e545.ab)*(1f-(.28f*axa));let axd=mix(axc,_e545.ac,_e545.ad);if(_e545.ad>.001f){let axe=normalize(avb+vec3f(0f,.48f,0f));let _e597=sample.ci;sample.ci=normalize(mix(_e597,axe,.52f*_e545.ad));}
let axf=max(awy,avw);let _e605=sample.ck;let _e609=u.aq.z;visibility=_e605*(1f-(_e609*axf));let _e618=u.bd.x;let _e624=u.bb.w;let _e626=plate_lip;let axg=((.018f*_e618)*_e624)*_e626;let _e631=u.ba.y;let _e635=dash_1.y;let axh=avs*(((-.03f*_e631)*_e635)+axg);let _e639=sample;let _e643=u.an.w;let _e647=u.ao.z;let _e648=t_atv(_e639,_e643,_e647,_e68,_e67,awm,axa);rough=_e648;let _e650=rough;rough=mix(_e650,.95f,.85f*_e545.ad);let _e659=u.ao.x;let _e660=t_el(avc,_e659);let _e664=u.ao.x;let axi=(_e660*smoothstep(.015f,.032f,_e664))*(1f-smoothstep(.08f,.35f,avy));let _e675=sample;let _e676=rough;let _e677=visibility;let _e679=hit.dc;let _e681=hit.db;let _e682=t_ei(avd);let axj=Tcm(_e675,axd,_e676,awm,_e677,axh,_e679,axi,_e681,_e682,abs(auu.cf)+abs(auu.cg),_e545.ad);if(_e88<1f){let _e692=shoot;let _e693=t_auk(_e692,axj,_e88);return _e693;}
return axj;}
fn t_axk(axl:vec3f,axm:vec3f,axn:vec3f,axo:Tch,axp:f32,axq:f32,axr:f32,axs:f32,axt:f32,axu:vec4f,axv:f32,axw:vec4f,axx:vec4f,axy:f32,axz:f32,aya:f32,ayb:vec2f,ayc:f32)->Tdj{var n:vec3f;var pigment_2:vec3f;var rough_1:f32;var diffuse:f32=1f;var mirror:f32;var cavity_depth:f32=0f;var total_lichen:f32;var direct:vec3f;var local_18:bool;let _e20=u.bi;let ayv=_e20.xyz;let _e24=u.bh;let ayw=_e24.xyz-axm;let ayx=length(ayw);let ayy=normalize(ayw);let ayz=1f-smoothstep(24f,36f,ayx);n=axl;pigment_2=axn;rough_1=axp;mirror=axq;total_lichen=axs;if(ayz>0f){cavity_depth=saturate(-2.4f*axo.cj)*ayz;let aza=dot(axn,vec3f(.3f,.6f,.1f));let _e55=pigment_2;let _e60=rough_1;let _e61=t_pr(_e55,axo.cj,axo.ck,axo.cl.w,axt,ayz,_e60,axx,axy);pigment_2=_e61.xyz;rough_1=_e61.w;let _e70=n;let azc=(((((axt*(1f-smoothstep(5.5f,8.5f,ayx)))*smoothstep(.24f,.56f,abs(dot(_e70,ayy))))*smoothstep(.008f,.095f,axo.cj))*smoothstep(.55f,.88f,axo.ck))*(1f-(.85f*axz)))*ayz;if(azc>.005f){let _e95=t_gf(aya);let _e98=t_ms(axu,axv,axw,axo.cl.w,_e95,ayb,ayc);let azf=_e98.x*azc;if(azf>.001f){let azg=vec3f(.26f,.29f,.23f)*clamp((aza*2f)+.42f,.48f,1.25f);let _e115=pigment_2;pigment_2=mix(_e115,azg,.6f*azf);let _e119=total_lichen;total_lichen=max(_e119,azf);let _e130=n.y;let azh=select(vec3f(0f,1f,0f),vec3f(1f,0f,0f),abs(_e130)>.92f);let _e135=n;let azi=normalize(cross(azh,_e135));let _e138=n;let azj=cross(_e138,azi);let azk=(.22f*azc)*(1f-smoothstep(2f,5f,ayx));let _e148=n;n=normalize(_e148-(azk*((azi*_e98.y)+(azj*_e98.z))));}
}
let azl=clamp(axx.w*smoothstep(.01f,.25f,-(axo.cj)),0f,1f);let _e167=cavity_depth;let azm=(_e167*smoothstep(.58f,.84f,axp))*(1f-(.75f*azl));let _e177=cavity_depth;let azn=_e177*(1f-smoothstep(.58f,.8f,axp));let _e184=rough_1;let _e185=total_lichen;rough_1=saturate(_e184+(ayz*(((.14f*_e185)-(.1f*axo.cl.z))-(.08f*axo.cl.w))));let _e201=rough_1;let _e202=total_lichen;rough_1=mix(_e201,.96f,saturate(.8f*_e202));let _e208=rough_1;rough_1=mix(_e208,.95f,saturate(.85f*axz));let _e214=rough_1;rough_1=mix(_e214,.94f,azm);let _e217=rough_1;rough_1=mix(_e217,.55f,.65f*azn);let _e222=mirror;mirror=max(_e222,.03f*azn);let _e226=mirror;let _e231=total_lichen;mirror=_e226*(((1f-(.86f*azm))*(1f-(.82f*_e231)))*(1f-(.88f*axz)));let _e243=n;let _e244=rough_1;let _e245=t_kr(_e243,ayy,ayv,_e244);diffuse=mix(1f,_e245,ayz);}
let _e248=pigment_2;let _e249=diffuse;direct=_e248*_e249;let _e252=n;let azo=dot(_e252,ayv);let _e254=n;let azp=dot(_e254,ayy);let azq=1f-saturate(azp);let _e259=rough_1;let _e265=cavity_depth;let azr=((smoothstep(.62f,.94f,_e259)*axo.ck)*(1f-(.85f*_e265)))*ayz;let azs=(axz*.92f)*ayz;let azt=max(azr,azs);let _e276=pigment_2;let azu=mix((_e276*1.18f)+vec3(.015f),vec3f(.14f,.135f,.12f),.25f);let azv=vec3f(.18f,.24f,.06f);let azw=mix(azu,azv,saturate(axz*1.15f));let azx=mix(.11f,.24f,axz);let azy=azw*((pow(azq,mix(4.2f,3f,axz))*azt)*azx);if(min(azo,azp)>0f){local_18=axr>0f;}else{local_18=false;}
let _e314=local_18;if _e314{let azz=normalize(ayv+ayy);let _e317=n;let baa=saturate(dot(_e317,azz));let _e320=mirror;if(_e320>0f){let bab=1f-saturate(dot(azz,ayy));let bac=((((bab*bab)*bab)*bab)*bab)*smoothstep(0f,.02f,axq);let _e335=mirror;let bad=mix(_e335,1f,bac)*(1f-((ayz*saturate(-3f*axo.cj))*.7f));let _e348=rough_1;let _e349=rough_1;let bae=max(.08f,_e348*_e349);let baf=1f-((baa*baa)*(1f-(bae*bae)));let bag=bae*bae;let bah=vec2f(azo,azp)*sqrt(vec2(bag)+((1f-bag)*vec2f(azp*azp,azo*azo)));let bai=.5f/max(bah.x+bah.y,.000001f);let baj=((bae*bae)*bai)/(baf*baf);let _e383=direct;direct=mix(_e383,vec3(baj),bad);}
if(azt>.001f){let _e391=t_lg(mix(.55f,.72f,axz),baa);let bal=.25f/max((azo+azp)-(azo*azp),.12f);let bam=(((pow(azq,mix(3f,2.4f,axz))*_e391)*bal)*azt)*mix(.14f,.26f,axz);let _e410=direct;direct=_e410+(azw*bam);}
}
let _e413=pigment_2;let _e414=direct;let _e415=rough_1;let _e416=mirror;let _e417=n;return Tdj(_e413,_e414,_e415,_e416,azy,_e417);}
fn tree_bark(ban:vec3f,bao:vec4f,bap:vec3f,baq:vec3f,bar:vec3f,bas:mat4x4f,bat:mat4x4f,bau:mat4x4f,bav:mat4x4f,baw:mat4x4f)->mat4x4f{let bbh=vec4(0f);u=Tam(bas[0],bas[1],bas[2],bas[3],bat[0],bat[1],bat[2],bat[3],bau[0],bau[1],bau[2],bau[3],bav[0],bav[1],bav[2],bav[3],baw[0],baw[1],baw[2],baw[3],vec4f(baq,1f),vec4f(bar,0f),vec4(0u),bbh,bbh,bbh,bbh,bbh,bbh,bbh);let bbi=bao.w;let bbj=normalize(bao.yz);let bbk=bbj*bbi;let bbl=Tbr(bap,ban,vec3f(bao.x,bbj),vec4f(bbi,ban.y,1f,0f),vec3f(0f,0f,1f));let _e55=dpdx(bbk);let _e57=dpdy(bbk);let _e61=fwidth(bao.x);let bbm=vec2f(length(_e55)+length(_e57),_e61);let _e66=u.ao.x;let _e70=t_vn();let bbn=smoothstep(.012f,.032f,_e66)*_e70;let _e76=u.ao.x;let _e80=u.ao.x;let _e81=t_el(bbi,_e80);let _e83=t_vp(ban,bbl.bu,bbi,_e76,_e81*bbn);let _e85=t_aus(bbl,_e83,bbm,0f);let _e94=u.bc.x;let _e103=u.ay;let _e107=u.at.w;let _e112=u.ao.x;let _e114=t_axk(_e85.cn.ci,ban,_e85.co,_e85.cn,_e85.cp,_e94,0f,_e85.cq,_e85.cu,_e85.cv,_e85.cw,_e85.cx,_e103,_e107,_e85.cy,_e112,bbk,bao.x);let bbr=max(-(_e85.cn.cj),0f);let bbs=max(dot(_e114.dp,bar),0f);let _e127=u.ap.y;let bbt=1f-(_e127*min(1f,bbr*(2.1f-(1.45f*bbs))));return mat4x4f(vec4f(_e114.dk,_e114.dm),vec4f(_e114.dp,_e85.cr),vec4f(_e85.ct*bbt,_e114.dn,0f,0f),bbh);}`;
