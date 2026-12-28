/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const MARKS: readonly (string | [number, number])[] = [[0,12],
`struct Bcor{col:vec3f,
com:f32,
con:vec2f,
coo:f32,
cop:f32,
coq:f32,
`,
[11,42],
`cos:array<vec4f,4>,
`,
[42,88],
`struct Bcow{cot:Bcm,
cou:vec3f,
cov:f32,
}
struct Bcpc{cox:vec2f,
coy:f32,
coz:f32,
cpa:f32,
cpb:f32,
}
struct Bcph{cpd:vec3f,
cpe:vec2f,
cpf:f32,
cpg:f32,
`,
[87,99],
`const b_dv:bool=true;`,
[100,102],
`const b_cpi:f32=.036f;const b_cpj:f32=22f;const b_cpk:f32=.75f;const b_cpl:f32=3f;const b_cpm:f32=.002f;const b_cpn:f32=.453f;const b_cpo:f32=.11f;var<private>bark_shuts:f32=0f;`,
[102,144],
`let _dhm=bark_shuts;if(_dhm>0f){let _dhn=bark_shuts;return mix(ey,saturate(((ew.x*ew.x)-.27f)/.46f),_dhn);}
`,
[144,453],
`fn b_cpv(cpp:f32,cpq:f32,cpr:f32)->f32{let _dho=b_tw(cpp);return(_dho*smoothstep(0f,.1f,cpq))*(1f-smoothstep(0f,.08f,cpr));`,
[452,492],
`fn b_cqc(cpw:vec2f)->vec4f{var cqb:vec4<u32>;let cpy=vec2<i32>(floor(cpw));let cpz=bitcast<vec4<u32>>(vec4(cpy.x)+vec4<i32>(0i,1i,0i,1i));let cqa=bitcast<vec4<u32>>(vec4(cpy.y)+vec4<i32>(0i,0i,1i,1i));cqb=((cpz*2654435769u)+(cqa*2246822507u))+vec4(1757159915u);let _dhp=cqb;let _dhq=cqb;cqb=(_dhp^(_dhq>>vec4(16u)))*2146121005u;let _dhr=cqb;let _dhs=cqb;cqb=(_dhr^(_dhs>>vec4(15u)))*2221713035u;let _dht=cqb;let _dhu=cqb;cqb=_dht^(_dhu>>vec4(16u));let _dhv=cqb;return vec4f(_dhv&vec4(4095u))/vec4(4096f);}
fn b_cqj(cqd:vec2f)->f32{let _dhw=b_cqc(cqd);let cqg=fract(cqd);let cqh=(cqg*cqg)*(vec2(3f)-(2f*cqg));let cqi=mix(_dhw.xz,_dhw.yw,cqh.x);return mix(cqi.x,cqi.y,cqh.y)-.5f;}
fn b_cqs(cqk:vec3f,cql:vec2f,cqm:vec2f)->f32{let _dhx=b_ep(max(cqm.x*cql.x,cqm.y*cql.y));if(_dhx<=0f){return 0f;}
let cqr=cqk*cql.xxy;let _dhy=b_cqj(cqr.xz);let _dhz=b_cqj(-(cqr.yz));return(.72f*_dhx)*(_dhy+_dhz);`,
[491,580],
`fn b_crg(cqt:f32,cqu:vec3f,cqv:vec3f,cqw:vec3f,cqx:vec3f)->vec3f{let crd=cqt*3f;let cre=mix(cqu,cqv,smoothstep(0f,1f,crd));let crf=mix(cre,cqw,smoothstep(1f,2f,crd));return mix(crf,cqx,smoothstep(2f,3f,crd));}
fn b_crj(crh:f32)->f32{return 1f-(.96f*smoothstep(.08f,.74f,crh));}
fn b_crq(crk:f32,crl:f32,crm:f32)->f32{return(crk*crl)*(1f-((.8f*crm)*smoothstep(.1f,.57f,-(crk))));}
fn b_csc(crr:f32,crs:f32,crt:f32,cru:vec4f)->f32{var csa:vec2f=vec2f(.006f,.022f);var csb:bool;if(crs>0f){csb=crs<.022f;}else{csb=false;}
let _dia=csb;if _dia{let crz=max(.003f,crs);csa=vec2f(max(.0015f,crz*.27272728f),crz);}
let _dib=csa.x;let _dic=csa.y;return(crt*smoothstep(_dib,_dic,crr))*smoothstep(0f,.002f,min(cru.x,cru.w));}
fn b_csk(csd:f32,cse:f32,csf:array<vec4f,4>)->f32{var csj:bool;if!(cse<=0f){csj=cse>=.022f;}else{csj=true;}
let _did=csj;if _did{return 0f;}
let _die=b_csc(csd,cse,csf[1].w,csf[3]);return _die*(1f-smoothstep(.012f,.022f,cse));}
fn b_csr(csl:vec3f,csm:f32)->f32{let _drd=b_cqs(csl,vec2f(.23f,.17f),vec2(0f));let _dig=b_ws(csl);let _dih=b_wv(_dig);let csq=_dih/max(csm*(1f+(1.4f*_drd)),.0001f);return select(1f,floor(3f*sqrt(csq))/3f,csq<1f);}
fn b_cwj(css:vec2f,cst:f32,csu:f32,csv:f32,csw:vec2f,csx:vec3f,csy:vec4f,csz:vec4f,cta:vec4f,ctb:vec4f)->Bcor{var cwg:vec2f=vec2(0f);var cwh:array<vec3f,2>;var cwi:i32=0i;let ctm=smoothstep(0f,.08f,csy.w);let ctn=mix(smoothstep(0f,.05f,csz.w),csz.w,ctm);let _dii=b_csc(csu,csv,ctn,ctb);if(_dii<=0f){return Bcor(csx,0f,vec2(0f),0f,0f,0f);}
let ctp=mix(ctn,min(1f,csz.w/max(csy.w,.0001f)),ctm);let ctq=(_dii*ctp)/ctn;let ctr=ctn/ctp;let cts=csu/ctb.w;let ctt=mix(.5f,1f,smoothstep(.006f,.036f,csu));let ctu=ctb.x*(.3f+(.7f*smoothstep(2.5f,20f,cts)));let ctv=smoothstep(4f,16f,ctb.y);let ctw=ctm*(1f-smoothstep(0f,1.1f,ctb.y));let ctx=ctu*vec2f((1f+(3f*csy.w))*(1f-(.53f*ctv)),1f+ctb.y);let cty=vec2f(ctx.x*ctt,ctx.y);let ctz=max(csw.x,csw.y)/min(cty.x,cty.y);let _dij=b_ep(ctz);let cub=mix(mix(csx,((csy.xyz+(3f*csz.xyz))+(5f*cta.xyz))/vec3(9f),csz.w),((csy.xyz+(2f*(csz.xyz+cta.xyz)))+csx)/vec3(6f),ctm);let cuc=mix(1f-(.5185185f*csz.w),.5f,ctm);if(_dij<=0f){return Bcor(mix(csx,cub,ctr),(1f-cuc)*_dii,vec2(0f),0f,_dii,ctq);}
let cud=fract(cta.w*vec3f(1f,7f,13f));let cue=vec3f(css,cst)+cud;let _dre=b_cqs(cue,vec2f(9f,5.5f-(2.5f*ctv)),csw);let _drf=b_cqs(cue,vec2f(17f,12f),csw);let cuh=vec3f((css/vec2(ctt))+cud.xy,cue.z)/ctx.xxy;let cui=min(cty.x,cty.y);let cuj=vec2f(-(css.y),css.x)/vec2(csu);let _drg=b_cqs(cuh,vec2f(1.6f,1.2f),csw/cty);let _drh=b_cqs(cuh,vec2f(4.3f,3.1f),csw/cty);let cum=mix(vec2f(1f,.21f),vec2f(.22f,1f),ctw);let cun=cty.x/cty.y;let _dri=b_cqs(cuh,mix(vec2f(2.6f,2.6f/cun),10f*cum,ctm),csw/cty);let cup=ctm*_dri;let _drj=b_cqs(cue,285f*cum,csw);let cuq=ctm*_drj;let _drk=b_cqs(cue,vec2f(560f,29f),csw);let cur=ctm*_drk;let _drl=b_cqs(cue,mix(vec2(3.7f/cty.x),vec2f(174f,144f),ctm),csw);let cut=ctm*_drl;let cuu=(.62f*(1f-ctm))*vec2f(_dri,cun*_drl);let cuv=smoothstep(-.19f,.19f,cuq+(.45f*cur))-.5f;let cuw=((.22f*cup)+(.065f*cuv))+(.09f*cuq);let cux=((.075f*cut)+(.085f*cur))*(1f-(.6f*ctv));let cuy=(((.55f*_drg)+(.24f*_drh))+(mix(.35f,1f,ctw)*cuw))+cux;let cuz=(((.39f*_drh)-(.36f*_drg))+(mix(1f,.29f,ctw)*cuw))-cux;let cva=ctw*((.83f*_drf)+(.44f*_drh));let cvb=cuh+vec3f(cuj*(cuy+cuu.x),(cuz+cva)+cuu.y);let _drm=b_xu(cvb,vec3(1f),true);let cvd=(((.33f*_drg)+(.2f*_drh))+(.095f*cup))+(.06f*cur);let cve=(_dre+(.42f*_drf))+(.16f*_drh);loop{let _dit=cwi;if(_dit<2i){}else{break;}
{let _diu=cwi;let cvf=floor((cvb+_drm.aj)+(f32(1i-_diu)*_drm.ak));let _diw=b_ws(cvf);let _dix=b_wv(_diw);let cvh=smoothstep(-.14f,.04f,cve+(.22f*(.5f-_dix)));let _div=cwi;let _diz=b_csr(cvf,csz.w);cwg[_div]=mix(_diz,mix(1f,saturate(_dix+cvd),cvh),ctm);let _diy=cwi;let _dja=cwi;let _drn=cwg[_dja];let _dro=b_crg(_drn,csy.xyz,csz.xyz,cta.xyz,csx);cwh[_diy]=_dro;}
continuing{let _djb=cwi;cwi=_djb+1i;}
}
let cvi=length(_drm.ak)/max(length(_drm.ak/cty.xxy),.00001f);let cvj=_drm.ag*cvi;let cvk=max(csw.x,csw.y);let cvl=max(.014f*cui,cvk*1.08f);let cvm=.5f+(.5f*smoothstep(0f,cvl,cvj));let _dje=cwg.y;let _djf=cwg.x;let cvn=mix(cuc,mix(_dje,_djf,cvm),_dij);let _djg=cwg.x;let _djh=cwg.y;let cvo=_djg-_djh;let cvp=smoothstep(0f,.29f,abs(cvo));let cvq=smoothstep(-.27f,.25f,(_drh+(.58f*cup))+(.36f*cut));let cvr=clamp(.21f*cui,.0033f,.011f)*mix(.32f,1.15f,cvq);let cvs=cvj/max(cvr,cvk);let _drp=b_ep((.58f*cvk)/cvr);let cvt=_dij*_drp;let cvu=(((ctb.z*cvt)*cvp)*mix(.12f,1f,cvq))*((2f*cvm)-1f);let cvv=(1f-smoothstep(.16f,1f,cvs))*select(0f,cvu,cvo>0f);let cvw=(1f-smoothstep(.1f,1.28f,cvs))*select(0f,cvu,cvo<0f);let cvx=vec2f(dot(_drm.ak.xy,cuj),_drm.ak.z)/cty;let cvy=cvx/vec2(max(length(cvx),.00001f));let cvz=mix(1.42f,-.94f,smoothstep(.18f,.56f,cvs));let cwa=smoothstep(.2f,.55f,-(cur)-(.28f*cup));let cwb=((((1f+(.4f*cur))+(.12f*cup))+(.15f*_drh))+(.18f*cut))-(.47f*cwa);let _djj=cwh[1];let _djk=cwh[0];let cwc=mix(_djj,_djk,cvm)*cwb;let cwd=mix(cwc,vec3f(.86f,.75f,.58f)*cwb,.28f*cvv);let cwe=mix(cub,cwd,_dij);let cwf=(_dii*(1f-cvn))*(1f-(.85f*cvv));return Bcor(mix(csx,saturate(cwe),ctr),cwf,((cvy*cvz)*_dii)*cvv,(.86f*_dii)*cvw,_dii,ctq);`,
[579,644],
`let _djl=b_yg();let _drq=u.cos[1].w;let _djn=u.ba.w;let _drr=b_cpv(zv*_djl,_drq,_djn);zx=_drr;`,
[644,647],
`fn b_cwz(cwk:f32,cwl:f32,cwm:f32,cwn:f32)->vec2f{var cwy:bool;if!(cwm<=0f){cwy=cwm>=1f;}else{cwy=true;}
let _djp=cwy;if _djp{return vec2f(mix(cwk,cwl,cwm),cwm);}
let cws=6.2831855f*cwn;let cwt=((.55f*sin(3f*cws))+(.33f*sin((7f*cws)+1.3f)))+(.12f*sin((16f*cws)+4.1f));let cwu=cwm+(((1.1f*cwt)*cwm)*(1f-cwm));let cwv=max(cwk,cwu*cwu);let cww=max(cwl,(1f-cwu)*(1f-cwu));let cwx=smoothstep(-.05f,.05f,cwv-cww);let _djq=bark_shuts;return mix(vec2f(mix(cwk,cwl,cwm),cwm),vec2f(mix(cwv,cww,cwx),cwx),_djq);}
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->vec2f{let _djr=bark_shuts;if(_djr>0f){let _djs=b_cwz(zz,aaa,aab,aac);return _djs;}
return vec2f(mix(zz,aaa,aab),aab);`,
[648,899],
`if true{let _bsw=u.az.z;`,
[900,1177],
`let _djt=bark_shuts;let aqt=(((((1f-smoothstep(1.4f,2.35f,aqs))*(1f-smoothstep(.0007f,.0016f,apk)))*smoothstep(.18f,.55f,aqj))*apo)*apy)*(1f-_djt);`,
[1178,1356],
`if true{ayb=axg.z<=0f;`,
[1357,1369],
`fn b_cxf(cxa:Bcor,cxb:f32)->Bcor{let cxe=1f-cxb;return Bcor(cxa.col,cxa.com*cxe,cxa.con*cxe,cxa.coo,cxa.cop*cxe,cxa.coq);`,
[1653,1663],
`fn b_cxt(cxg:Bch,cxh:vec2f,cxi:vec3f,cxj:vec3f,cxk:vec2f)->vec3f{let cxq=vec2f(-(cxh.y),cxh.x);let cxr=vec2f(dot(cxq,cxg.cb),cxg.bz.x);let cxs=vec2f(dot(cxq,cxg.cc),cxg.ca.x);let _dju=b_bey(cxj,cxi,cxg.bx,cxg.by,dot(cxk,cxr),dot(cxk,cxs));return _dju;}
fn b_cyd(cxu:vec2f)->vec2f{var cyc:vec4<u32>;let cxw=vec2<i32>(floor(cxu));let cxx=fract(cxu);let cxy=(cxx*cxx)*(vec2(3f)-(2f*cxx));let cxz=bitcast<vec4<u32>>(vec4(cxw.x)+vec4<i32>(0i,1i,0i,1i));let cya=bitcast<vec4<u32>>(vec4(cxw.y)+vec4<i32>(0i,0i,1i,1i));cyc=((cxz*2654435769u)+(cya*2246822507u))+vec4(1757159915u);let _djv=cyc;let _djw=cyc;cyc=(_djv^(_djw>>vec4(16u)))*2146121005u;let _djx=cyc;let _djy=cyc;cyc=(_djx^(_djy>>vec4(15u)))*2221713035u;let _djz=cyc;let _dka=cyc;cyc=_djz^(_dka>>vec4(16u));let cyb=vec4f((1f-cxy.x)*(1f-cxy.y),cxy.x*(1f-cxy.y),(1f-cxy.x)*cxy.y,cxy.x*cxy.y);let _dkb=cyc;let _dkc=cyc;return(vec2f(dot(vec4f(_dkb&vec4(4095u)),cyb),dot(vec4f(_dkc>>vec4(20u)),cyb))/vec2(4096f))-vec2(.5f);}
fn b_cyo(cye:vec3f,cyf:vec2f,cyg:vec2f,cyh:vec2f)->vec2f{let _dkd=b_ep(max(cyh.x*cyf.x,cyh.y*cyf.y));if(_dkd<=0f){return vec2(0f);}
let cyn=cye*cyf.xxy;let _dke=b_cyd(cyn.xz);let _dkf=b_cyd(-(cyn.yz));return(1.4f*_dkd)*((cyg.x*_dke)+(cyg.y*_dkf));}
fn b_daa(cyp:f32,cyq:vec2f,cyr:vec3f,cys:vec2f,cyt:vec2f,cyu:vec2f,cyv:f32)->Bcpc{var czx:Bcpc=Bcpc(vec2(0f),0f,0f,1f,0f);var czy:f32;var czz:i32=0i;let czd=max(cyt.x,cyt.y);let cze=length(cyq);let czf=max(cze,60f);let czg=cyq/vec2(czf);let czh=max(floor(cyp)-2f,0f);let czi=max(.0011f,2f*czd);czy=czh;if(czh>0f){czx.cpa=0f;}
czx.coy=smoothstep(3f,7f,cyp)*(1f-smoothstep(100f,500f,cze));loop{let _dkg=czz;if(_dkg<5i){}else{break;}
{let _dkh=czz;let czj=czh+f32(_dkh);if((cyp-czj)<-1.9f){break;}
let czk=cyr+((czj+cyv)*vec3f(1.31f,2.17f,.73f));let _drs=b_cyo(czk,vec2f(48f,9f),cys,cyt);let _drt=b_cyo(czk,vec2f(150f,38f),cys,cyt);let czl=(1.9f*_drs.x)+dot(_drt,vec2f(1f,.45f));let czm=select(1f,.35f,czj==0f)*smoothstep(0f,160f,cze);let czn=(((cyp-czj)-.5f)-(czm*czl))/length(vec2f(czf,150f*czm));let czo=saturate((czn/czd)+.5f);if(czn>0f){let _dkl=czy;czy=max(_dkl,czj+1f);}
if(czj==0f){czx.cpa=1f-czo;}
if(czn<=0f){let czp=saturate(-(czn)/czi);let _dkm=czx.cox;czx.cox=_dkm-((((czg*b_cpm)*1.5f)*(1f-(czp*czp)))/vec2(czi));}else{let czq=max(-.002f*dot(cyu,czg),.0006f);let czr=max(czq,2.2f*czd);let czs=saturate(czn/czr);let _dkn=czx.coy;czx.coy=max(_dkn,((1f-(czs*czs))*czq)/czr);}
}
continuing{let _dki=czz;czz=_dki+1i;}
}
let _dko=czy;let czt=cyr+((_dko+cyv)*vec3f(1.31f,2.17f,.73f));let _dkp=czy;czx.cpb=_dkp;let _dkq=czx.cpa;let czu=(1f-_dkq)*smoothstep(0f,250f,cze);let _dru=b_cyo(czt,vec2f(420f,60f),cys,cyt);let _drv=b_cyo(czt,vec2f(170f,26f),cys,cyt);let _dkt=czx.cox;czx.cox=_dkt+(czu*vec2f((.75f*_dru.x)+(.45f*_drv.x),.3f*_dru.y));let _dku=czy;let _drw=b_ws(vec3f(_dku,cyv*4096f,3f));let _drx=b_cyo(czt,vec2f(30f,7f),cys,cyt);czx.coz=((1.2f*(_drw.x-.5f))+(1.6f*_drx.x))+((.8f*czu)*_dru.x);let _dkx=czx;return _dkx;}
fn b_dae(dab:vec2f)->vec2f{let dad=((dab*dab)*dab)*dab;return dad/vec2(dad.x+dad.y);}
fn b_dan(daf:vec3f,dag:vec2f,dah:vec2f)->vec2f{let _dky=b_ep(max(dah.x*dag.x,dah.y*dag.y));if(_dky<=0f){return vec2(0f);}
let dam=daf*dag.xxy;let _dkz=b_cyd(dam.xz);let _dla=b_cyd(-(dam.yz));return(.72f*_dky)*(_dkz+_dla);}
fn b_dav(dao:vec2f)->vec3f{let _dlb=b_cqc(dao);let dar=fract(dao);let das=(dar*dar)*(vec2(3f)-(2f*dar));let dat=(6f*dar)*(vec2(1f)-dar);let dau=mix(_dlb.xz,_dlb.yw,das.x);return vec3f(mix(dau.x,dau.y,das.y)-.5f,dat.x*mix(_dlb.y-_dlb.x,_dlb.w-_dlb.z,das.y),dat.y*(dau.y-dau.x));}
fn b_dbi(daw:vec3f,dax:vec2f,day:vec2f,daz:vec2f)->vec3f{let _dry=b_ep(max(daz.x*560f,daz.y*470f));if(_dry<=0f){return vec3(0f);}
let dbf=daw*vec3f(560f,560f,470f);let _dld=b_dav(dbf.xz);let dbg=dax.x*_dld;let _dle=b_dav(-(dbf.yz));let dbh=dax.y*_dle;return _dry*vec3f(.55f*(dbg.x+dbh.x),vec2f(.2352f,.1974f)*vec2f((day.x*dbg.y)-(day.y*dbh.y),dbg.z-dbh.z));}
fn b_dbt(dbj:vec3f,dbk:f32,dbl:f32,dbm:f32)->f32{let _drz=b_cqs(dbj,vec2f(8f,5f),vec2(0f));let _dsa=b_cqs(dbj,vec2f(19f,13f),vec2(0f));let dbr=_drz+(.4f*_dsa);let dbs=mix(.35f,.02f,smoothstep(.1f,.8f,dbm));return smoothstep(dbs,dbs+.24f,(dbr+(.4f*(.5f-dbk)))+(.12f*dbl));}
fn b_ddx(dbu:vec3f,dbv:vec2f,dbw:vec2f,dbx:vec3f,dby:array<vec4f,4>)->Bcph{var ddn:f32=-1f;var ddo:vec2f=vec2(.5f);var ddp:vec3f;var ddq:Bcph;var ddr:f32=0f;var dds:vec3f=vec3(0f);var ddt:vec4f=vec4(-1f);var ddu:vec4f;var ddv:i32=0i;var ddw:f32=0f;let dce=dby[1].w;let dcf=dby[3].x;let dcg=dcf*vec3f(1f,1f,1f+(.5f*dby[3].y));let dch=max(dbw.x,dbw.y);let _dsb=b_ep(dch/(.25f*dcf));ddp=dbu;ddq=Bcph(dbx,vec2(0f),0f,0f);if(_dsb>0f){let dcj=dbw/vec2(dcf);let dck=dbu/dcg;let _dsc=b_dan(dck,vec2(1.7f),dcj);let _dsd=b_dan(dck,vec2(3.4f),dcj);let _dse=b_dan(dck,vec2(7f),dcj);let dcm=((.8f*_dsc)+(.2f*_dsd))+(.07f*_dse);let dcn=dck+vec3f(dbv*dcm.x,dcm.y);let dco=vec3<i32>(floor(dcn));let dcp=max(.0055f,dch)/dcf;ddu=vec4(dcp);ddp=dcn;loop{let _dll=ddv;if(_dll<27i){}else{break;}
{let _dlm=ddv;let _dln=ddv;let _dlo=ddv;let dcq=vec3f((dco+vec3<i32>(_dlm%3i,(_dln/3i)%3i,_dlo/9i))-vec3(1i));let _dlq=b_ws(dcq);let _dlr=b_wv(_dlq);if(_dlr<dce){continue;}
let _dsf=b_ws(dcq+vec3f(101f,57f,211f));let dcu=dcq+vec3f(_dlq,_dsf.x);let dcv=mix(.45f,.98f,_dsf.y);let dcw=dcn-dcu;let dcx=length(dcw);if(dcx>=(dcv+dcp)){continue;}
if(dcx>=dcv){let _dlt=ddt;ddt=vec4f(_dlr,_dlt.xyz);let _dlu=ddu;ddu=vec4f(dcx-dcv,_dlu.xyz);}else{let _dlv=ddn;if(_dlr>_dlv){ddn=_dlr;ddr=dcv-dcx;dds=dcw/vec3(max(dcx,.0001f));ddo=_dlq;ddp=dcu;}
}
}
continuing{let _dlp=ddv;ddv=_dlp+1i;}
}
let _dlw=ddp;ddp=_dlw*dcg;let _dlx=ddu;let _dly=ddt;let _dlz=ddn;let dcy=select(vec4(dcp),_dlx,_dly>vec4(_dlz));let dcz=min(min(dcy.x,dcy.y),min(dcy.z,dcy.w));let _dsg=b_dan(dck,vec2(1.1f),dcj);let ddb=smoothstep(-.3f,.22f,_dsg.x);let _dmb=ddn;let ddc=select(0f,1f,_dmb>=0f);let ddd=max(.0014f,2f*dch);let _dmc=ddr;let dde=saturate((_dmc*dcf)/ddd);let _dmd=dds;let _dme=dds.z;let ddf=vec2f(dot(_dmd.xy,dbv),_dme);ddq.cpf=((.85f*mix(.18f,1f,ddb))*pow(1f-(dcz/dcp),1.6f))*min(1f,.0055f/dch);let _dmf=b_dae(dbv);let _dmg=b_dbi(dbu,_dmf,dbv,dbw);let _dmh=ddo;let _dmi=ddo.y;ddq.cpe=_dmg.yz+(ddc*((.22f*(_dmh-vec2(.5f)))-(((((ddf*ddb)*mix(.5f,1.3f,_dmi))*b_cpm)*(1f-(dde*dde)))/vec2(ddd))));let _dsh=b_cyo(dbu+vec3(.035f*_dsc.y),vec2f(38f,11f),_dmf,dbw);let ddi=_dsh.x;let _dsi=b_ep(dch*900f);let ddj=(smoothstep(.05f,.25f,_dsc.x)*_dsi)*(1f-smoothstep(0f,.035f,abs(ddi)));let _dml=ddo.y;let _dsj=b_cyo(dbu,vec2f(75f,48f),_dmf,dbw);ddq.cpg=(((1.5f*(_dml-.5f))+(1.7f*_dsj.x))+_dmg.x)-(1.8f*ddj);}
let ddk=1f-dce;if(_dsb>0f){let _dmn=ddn;let _dmo=ddn;let ddl=select(0f,saturate((_dmn-dce)/max(ddk,.0001f)),_dmo>=0f);let _dmp=ddw;let _dmq=ddp;let _dmr=ddo.x;let _dsk=b_dbt(_dmq,ddl,_dmr-.5f,dce);ddw=_dmp+(_dsb*((.34f*(1f-ddl))+(.72f*_dsk)));}
if(_dsb<1f){let ddm=b_cpn*(1f-(dce*dce));let _dmt=ddw;let _dsl=b_dbt(dbu,ddm,0f,dce);ddw=_dmt+((1f-_dsb)*((.34f*(1f-ddm))+(.72f*_dsl)));}
let _dmv=ddw;let _dsm=b_crg(saturate(1f-_dmv),dby[0].xyz,dby[1].xyz,dby[2].xyz,dbx);ddq.cpd=_dsm;let _dmx=ddq.cpe;ddq.cpe=_dmx*_dsb;let _dmy=ddq.cpg;ddq.cpg=_dmy*_dsb;let _dmz=ddq.cpf;ddq.cpf=mix(b_cpo*ddk,_dmz,_dsb);let _dna=ddq;return _dna;}
fn b_dgl(ddy:Bcm,ddz:vec3f,dea:f32,deb:vec4f,dec:vec2f,ded:i32,dee:Bch,def:vec3f,deg:vec3f,deh:vec3f,dei:vec3f,dej:vec2f,dek:f32,del:vec3f,dem:vec3f,den:array<vec4f,4>)->Bcow{var dgf:Bcpc;var dgg:bool;var dgh:vec2f=vec2(0f);var dgi:i32=0i;var dgj:Bcph;var dgk:Bcow;let dfe=normalize(ddz.yz);let dff=dfe*dea;let dfg=vec2f(-(dfe.y),dfe.x);let dfh=vec3f(dff,ddz.x)+fract(den[2].w*vec3f(1f,7f,13f));let _dnb=b_ez(dfe);let _dsn=textureDimensions(bark_atlas_a,0i);let dfj=f32(_dsn.x);let dfk=log2(max(1f,max(dej.x/dec.x,dej.y/dec.y)*dfj));let _dnc=b_aat(deb,_dnb,ded,dfk);let dfm=saturate(dek/b_cpi);let dfn=((dfm*b_cpj)*(.05f-_dnc))-(1.1f*(1f-dfm));dgf=Bcpc(vec2(0f),(b_cpk*smoothstep(0f,2f,dfn))*mix(.8f,1.2f,smoothstep(3f,7f,dfn)),0f,1f-smoothstep(0f,1f,dfn),max(dfn,0f));let _dso=b_ep(max(dej.x,dej.y)/.007f);if(dfn>-.35f){dgg=_dso>0f;}else{dgg=false;}
let _dne=dgg;if _dne{loop{let _dnf=dgi;if(_dnf<4i){}else{break;}
{let _dng=dgi;let _dnh=dgi;let _dni=dgi;let dfq=vec2f(f32(_dng&1i),f32((_dnh+1i)&1i))*f32(1i-(_dni&2i));let dfr=deb+(.0015f*vec4f((dfg.x*dfq.x)/dec.x,dfq.y/dec.y,(dfg.y*dfq.x)/dec.x,dfq.y/dec.y));let _dnk=dgh;let _dnl=b_aat(dfr,_dnb,ded,dfk);dgh=_dnk-((((dfq*_dnl)*dfm)*b_cpj)/vec2(2f*.0015f));}
continuing{let _dnj=dgi;dgi=_dnj+1i;}
}
let dfs=normalize(vec3f(0f,1f,0f)-(def*def.y));let dft=cross(dfs,def);let dfu=sign((dot(dee.bx,dft)*dot(dfg,dee.cb))+(dot(dee.by,dft)*dot(dfg,dee.cc)));let dfv=vec2f(dfu*dot(dei,dft),dot(dei,dfs))/vec2(max(dot(dei,def),.15f));let dfw=vec2f(dfu*dot(deh,dft),dot(deh,dfs))/vec2(max(dot(deh,def),.15f*length(deh)));let _dnm=dgh;let dfx=clamp(1f+((dot(_dnm,dfw)*dek)/(dfm*b_cpj)),.25f,2f);let _dnn=dgh;let _dno=dgh;let dfy=dej/mix(vec2(1f),vec2(dfx),abs(_dnn)/vec2(max(length(_dno),1f)));let _dnp=dgh;let _dnq=b_ep(b_cpl*dot(abs(_dnp),dfy));let dfz=_dso*_dnq;if(dfz>0f){let _dnr=dgh;let _dns=b_dae(dfg);let _dsp=b_daa(dfn,_dnr,vec3f(dff,ddz.x),_dns,dfy,dfv,den[2].w);let _dnu=dgf.coy;let _dnv=dgf.cpa;let _dnw=dgf.cpb;dgf=Bcpc(dfz*_dsp.cox,mix(_dnu,_dsp.coy,dfz),dfz*_dsp.coz,mix(_dnv,_dsp.cpa,dfz),mix(_dnw,_dsp.cpb,dfz));}
}
dgj=Bcph(dem,vec2(0f),0f,0f);let _dnx=dgf.cpa;if(_dnx>0f){let _dny=b_ddx(dfh,dfg,dej,dem,den);dgj=_dny;}
let _dnz=dgj.cpd;let dgb=saturate((_dnz+del)-dem);dgk=Bcow(ddy,del,0f);let _doa=dgf.cpa;dgk.cot.ci=normalize(mix(ddy.ci,def,mix(.55f,.85f,_doa)));let _dob=dgk.cot.ci;let _doc=dgf.cpa;let _dod=dgj.cpe;let _doe=dgf.cox;let _dof=b_cxt(dee,dff,deg,_dob,(_doc*_dod)+_doe);dgk.cot.ci=_dof;let _dog=dgk.cot.cl.z;dgk.cot.cl.z=_dog*.25f;let _doh=dgf.cpb;let dgc=saturate(_doh/5f);let dgd=mix(del,vec3(dot(del,vec3f(.2126f,.7152f,.0722f))),.12f+(.38f*dgc))*mix(1f,.74f,dgc);let dge=mix(1f,.45f,smoothstep(5.5f,10.3f,dfn));let _doi=dgf.coz;let _doj=dgj.cpg;let _dok=dgf.cpa;dgk.cou=mix((dgd*dge)*(1f+(.3f*_doi)),dgb*(1f+(.27f*_doj)),_dok);let _dol=dgf.cpa;let _dom=dgj.cpf;let _don=dgf.coy;dgk.cov=max((.8f*_dol)*_dom,.62f*_don);let _doo=dgk;return _doo;}
fn b_dgs(dgm:Bcm,dgn:Bcm,dgo:f32)->Bcm{if(dgo>=1f){return dgn;}
return Bcm(normalize(mix(dgm.ci,dgn.ci,dgo)),dgm.cj,dgm.ck,mix(dgm.cl,dgn.cl,dgo));}
fn b_dgz(dgt:Bcor,dgu:Bcow,dgv:f32)->Bcor{return Bcor(mix(dgt.col,dgu.cou,dgv),dgt.com,dgt.con,mix(dgt.coo,dgu.cov,dgv),mix(dgt.cop,1f,dgv),mix(dgt.coq,1f,dgv));`,
[1368,1402],
`var dhf:Bcor;var bdq:bool;var bdo:f32=0f;var dhg:vec3f=vec3f(.5f,0f,0f);var bdr:bool;`,
[1403,1404],
`var dhh:bool;var dhi:bool;var dhj:bool;`,
[1406,1441],
`let _dop=u.aw.x;let _dsq=u.cos;let _dsr=b_csk(bav,_dop,_dsq);`,
[1441,1442],
`let bbj=max(_dsr,_cam);`,
[1442,1450],
`let bbn=bbj*_cnk;`,
[1451,1460],
`bark_shuts=_cnl;`,
[1460,1470],
`if b_dv{bdj=bbj>0f;`,
[1471,1510],
`let _dss=b_arl(bam.bt,_cbw,bav,ban,bau,bbj*_cbx,mix(.32f,_cni,bbj),i32(_cby),_cbz.xy,bam.bs,mix(1f,bbr,bbj),_cnj,bbn,_cca,_ccb);bdm=_dss;if(bbj<1f){let _ccd=bdm;`,
[1513,1518],
`if(bbj<=0f){let _cci=bdn;`,
[1519,1527],
`let _dst=u.cos[1].w;if(_dst>0f){bdq=_cnl<1f;`,
[1541,1544],
`if _ccx{let dha=u.cos;let _dot=u.aw.x;let _dou=b_cwj(bax,bam.bt.x,bav,_dot,bao,bbi,dha[0],dha[1],dha[2],dha[3]);dhf=_dou;}
let _dsu=u.cos[1].w;bdo=_dsu;`,
[1527,1534],
`let _dow=dhf.coq;if!(max(_dow,_cnl)<1f){let _cdx=u.ao.x;bdr=_cdx!=0f;}else{bdr=true;}
let _ccz=bdr;if _ccz{let _ccr=bdi.x;`,
[1535,1539],
`dhg=_cnr;}
let dhb=dhg;`,
[1539,1540],
`dhh=_ccw>0f;}else{dhh=false;}
let _dox=dhh;if _dox{let _ccy=u.az.y;dhi=_ccy>0f;}else{dhi=false;}
let _doy=dhi;if _doy{let _cda=u.az.z;`,
[1550,1558],
`let _doz=dhf;let _dsv=b_cxf(_doz,_cnl);dhf=_dsv;let _dpb=dhf.cop;if(_dpb>0f){let _dpc=dhf.com;let _dpd=b_crj(_dpc);let _cel=bdm.ci;bdm.ci=normalize(mix(bau,_cel,_dpd));let _dpe=bdm.ci;let _dpf=dhf.con;let _dpg=b_cxt(ban,bax,bam.bs,_dpe,_dpf);bdm.ci=_dpg;`,
[1600,1601],
`let _dph=dhf.cop;let _dpi=b_crq(_ceg,_dpd,_dph);bdm.cl.z=_dpi;let _cdi=bdm.cj;bdm.cj=_cdi*_dpd;let _cec=bdm.ck;bdm.ck=mix(1f,_cec,_dpd);let _dpj=bdp;bdp=_dpj*_dpd;let _cfg=bdh.dc;bdh.dc=mix(1f,_cfg,_dpd);}
if(_cnl>0f){let _cet=bdm;let _cfh=bdh.db;let _cfa=u.an.x;let _dpk=u.bc.y;let _dpl=b_he(_cfa,_dpk);let _dpm=u.bi.x;let _dpn=u.bg;let _cdn=u.bh;let _dpo=u.am;let _dpp=u.av;let _dpq=u.aw.x;if!(_dpq>0f){let _dpr=u.aw.z;dhj=_dpr>0f;}else{dhj=true;}
let _dps=dhj;let _dsw=u.cos;let _dsx=b_dgl(_cet,bam.bt,bav,_cfh,_dpl,i32(_dpm),ban,bau,bam.bs,_dpn.xyz-bam.bs,_cdn.xyz,bao,bbn,bbi,select(_dpo.xyz,_dpp.xyz,_dps),_dsw);let _cfd=bdm;let _dsy=b_dgs(_cfd,_dsx.cot,_cnl);bdm=_dsy;let _dpv=dhf;let _dsz=b_dgz(_dpv,_dsx,_cnl);dhf=_dsz;}
let _cdg=bdp.x;let _dta=b_ayj(bbi,vec3f(bch,_cdg,dhb.y));bds=_dta;let _dpy=dhf.cop;if(_dpy>0f){let _dpz=dhf.col;let _dqa=bdp.x;let _dtb=b_ayj(_dpz,vec3f(bch,_dqa,0f));let _cdk=bds;let _dqc=dhf.coq;bds=mix(_cdk,_dtb,_dqc);}
let _cdj=bdm.cj;let bci=max(_cdj,0f);let _cdy=bdm.cj;let bcj=max(-(_cdy),0f);let _cdl=bds;let bck=dot(_cdl,vec3f(.2126f,.7152f,.0722f));let _cdp=bds;let _cnt=u.as_;let bcl=(vec3(bck)-_cdp)+_cnt.xyz;let _cdo=u.bh;let bcm=smoothstep(-.45f,.65f,-(dot(bau,_cdo.xyz)));let _dqd=u.bh;let bcn=saturate(.5f-(.5f*dot(bau,_dqd.xyz)));`,
[1574,1575],
`let _dqe=bds;`,
[1576,1583],
`let bcp=((_dqe+((_cdq.xyz*_cdr)*bcj))+(((_cds.xyz*_cdt)+(bcl*_cnu))*bci))+((_cdv.xyz*_cdw)*bco);let _dqf=u.ao.x;bdt=_dqf*((2f*dhb.x)-1f);let _cea=bdt;let _dqg=dhf.com;let _dqh=b_crj(_dqg);bdt=_cea*_dqh;let _dqi=bdm.cj;let bcq=smoothstep(-.18f,.14f,_dqi);`,
[1588,1589],
`bdu=dhb.z;let _cdz=bdu;let _dqj=dhf.coq;bdu=_cdz*(1f-_dqj);let _ceq=bdu;let _dqk=bdt;let bcs=vec3(1f+((.1f*bbl)*_ceq))+(((_dqk*mix(.28f,.62f,bcq))*mix(1f,.45f,bcr))*vec3f(.32f,.27f,.19f));`,
[1593,1595],
`let _cem=bdm.ck;`,
[1596,1598],
`let _dql=b_azo(bbo,bav,bau,_ceb,bcj,_cem,bbp,_ced,bch,bam.bv.x,bax,bam.bt.x,bao,_cee);let bcv=_dql.ad;let _dqm=bdm.cl.z;`,
[1601,1604],
`let bcw=(1f+_dqm)+(((.6f*_ceh)*smoothstep(0f,.02f,_cei))*_cej);let _cek=bdf;let bcx=saturate((((bcp*bcs)*_cek)*bcw)*_dql.aa)*(1f-(.28f*bcv));let bcy=mix(bcx,_dql.ab,_dql.ac);if(_dql.ac>.001f){let bcz=normalize(bau+vec3f(0f,.48f,0f));let _dqn=bdm.ci;bdm.ci=normalize(mix(_dqn,bcz,.52f*_dql.ac));`,
[1611,1613],
`let _dqo=bdm.ck;let _cen=u.ap.z;bdv=_dqo*(1f-(_cen*bda));`,
[1616,1618],
`let _dqp=bdu;let bdb=((.018f*_ceo)*_cep)*_dqp;`,
[1620,1623],
`let _dqq=bdm;`,
[1624,1626],
`let _dtc=b_bad(_dqq,_ceu,_cev,_cnh,_cng,bch,bcv);bdw=_dtc;let _cex=bdw;bdw=mix(_cex,.95f,.85f*_dql.ac);let _dqs=dhf.cop;if(_dqs>0f){let _cfe=bdw;let _dqt=dhf.com;bdw=saturate(_cfe-(.19f*_dqt));let _cff=bdv;let _dqu=dhf.coo;bdv=_cff*(1f-_dqu);}
`,
[1630,1632],
`let _cfc=u.an.x;let _dqv=b_ff(_cez,_cfc);let _dqw=u.an.x;let bdd=(_dqv*smoothstep(.015f,.032f,_dqw))*(1f-smoothstep(.08f,.35f,bbr));let _dqx=bdm;let _dqy=bdw;let _dqz=bdv;let _dra=bdh.dc;let _drb=bdh.db;`,
[1641,1642],
`let bde=Bcz(_dqx,bcy,_dqy,bch,_dqz,bdc,_dra,bdd,_drb,_cfi,abs(ban.ce)+abs(ban.cf),_dql.ac);if(bbj<1f){let _cfj=bdn;let _drc=b_bal(_cfj,bde,bbj);return _drc;`,
[1646,1654],
[1663,1796],
`fn tree_bark(bip:vec3f,biq:vec4f,bir:vec3f,bis:vec3f,bit:vec3f,biu:mat4x4f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f,dhk:mat4x4f)->mat4x4f{var bjx:vec3f;`,
[1797,1800],
`u=Bbq(biu[0],biu[1],biu[2],biu[3],biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],vec4f(bis,1f),vec4f(bit,0f),vec4(0u),bjj,bjj,bjj,bjj,bjj,bjj,bjj,array<vec4f,4>(dhk[0],dhk[1],dhk[2],dhk[3]));`,
[1801,1863]];
