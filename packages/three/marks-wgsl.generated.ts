/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const MARKS: readonly (string | [number, number])[] = [[0,12],
`struct Bcot{con:vec3f,
coo:f32,
cop:vec2f,
coq:f32,
cor:f32,
cos:f32,
`,
[11,42],
`cou:array<vec4f,4>,
`,
[42,88],
`struct Bcoy{cov:Bcm,
cow:vec3f,
cox:f32,
}
struct Bcpe{coz:vec2f,
cpa:f32,
cpb:f32,
cpc:f32,
cpd:f32,
}
struct Bcpj{cpf:vec3f,
cpg:vec2f,
cph:f32,
cpi:f32,
`,
[87,99],
`const b_dv:bool=true;`,
[100,102],
`const b_cpk:f32=.036f;const b_cpl:f32=22f;const b_cpm:f32=.75f;const b_cpn:f32=3f;const b_cpo:f32=.002f;const b_cpp:f32=.453f;const b_cpq:f32=.11f;var<private>bark_shuts:f32=0f;`,
[102,144],
`let _dho=bark_shuts;if(_dho>0f){let _dhp=bark_shuts;return mix(ey,saturate(((ew.x*ew.x)-.27f)/.46f),_dhp);}
`,
[144,453],
`fn b_cpx(cpr:f32,cps:f32,cpt:f32)->f32{let _dhq=b_tw(cpr);return(_dhq*smoothstep(0f,.1f,cps))*(1f-smoothstep(0f,.08f,cpt));`,
[452,457],
`let _dhr=bark_shuts;let _dhs=ud;ud=_bnj-(_dhr*(1f-_dhs));let _dht=ud;return(_dht*smoothstep(.025f,.065f,tx))*smoothstep(.005f,.01f,ty);`,
[458,495],
`fn b_cqe(cpy:vec2f)->vec4f{var cqd:vec4<u32>;let cqa=vec2<i32>(floor(cpy));let cqb=bitcast<vec4<u32>>(vec4(cqa.x)+vec4<i32>(0i,1i,0i,1i));let cqc=bitcast<vec4<u32>>(vec4(cqa.y)+vec4<i32>(0i,0i,1i,1i));cqd=((cqb*2654435769u)+(cqc*2246822507u))+vec4(1757159915u);let _dhu=cqd;let _dhv=cqd;cqd=(_dhu^(_dhv>>vec4(16u)))*2146121005u;let _dhw=cqd;let _dhx=cqd;cqd=(_dhw^(_dhx>>vec4(15u)))*2221713035u;let _dhy=cqd;let _dhz=cqd;cqd=_dhy^(_dhz>>vec4(16u));let _dia=cqd;return vec4f(_dia&vec4(4095u))/vec4(4096f);}
fn b_cql(cqf:vec2f)->f32{let _dib=b_cqe(cqf);let cqi=fract(cqf);let cqj=(cqi*cqi)*(vec2(3f)-(2f*cqi));let cqk=mix(_dib.xz,_dib.yw,cqj.x);return mix(cqk.x,cqk.y,cqj.y)-.5f;}
fn b_cqu(cqm:vec3f,cqn:vec2f,cqo:vec2f)->f32{let _dic=b_ep(max(cqo.x*cqn.x,cqo.y*cqn.y));if(_dic<=0f){return 0f;}
let cqt=cqm*cqn.xxy;let _did=b_cql(cqt.xz);let _die=b_cql(-(cqt.yz));return(.72f*_dic)*(_did+_die);`,
[494,583],
`fn b_cri(cqv:f32,cqw:vec3f,cqx:vec3f,cqy:vec3f,cqz:vec3f)->vec3f{let crf=cqv*3f;let crg=mix(cqw,cqx,smoothstep(0f,1f,crf));let crh=mix(crg,cqy,smoothstep(1f,2f,crf));return mix(crh,cqz,smoothstep(2f,3f,crf));}
fn b_crl(crj:f32)->f32{return 1f-(.96f*smoothstep(.08f,.74f,crj));}
fn b_crs(crm:f32,crn:f32,cro:f32)->f32{return(crm*crn)*(1f-((.8f*cro)*smoothstep(.1f,.57f,-(crm))));}
fn b_cse(crt:f32,cru:f32,crv:f32,crw:vec4f)->f32{var csc:vec2f=vec2f(.006f,.022f);var csd:bool;if(cru>0f){csd=cru<.022f;}else{csd=false;}
let _dif=csd;if _dif{let csb=max(.003f,cru);csc=vec2f(max(.0015f,csb*.27272728f),csb);}
let _dig=csc.x;let _dih=csc.y;return(crv*smoothstep(_dig,_dih,crt))*smoothstep(0f,.002f,min(crw.x,crw.w));}
fn b_csm(csf:f32,csg:f32,csh:array<vec4f,4>)->f32{var csl:bool;if!(csg<=0f){csl=csg>=.022f;}else{csl=true;}
let _dii=csl;if _dii{return 0f;}
let _dij=b_cse(csf,csg,csh[1].w,csh[3]);return _dij*(1f-smoothstep(.012f,.022f,csg));}
fn b_cst(csn:vec3f,cso:f32)->f32{let _drj=b_cqu(csn,vec2f(.23f,.17f),vec2(0f));let _dil=b_wt(csn);let _dim=b_ww(_dil);let css=_dim/max(cso*(1f+(1.4f*_drj)),.0001f);return select(1f,floor(3f*sqrt(css))/3f,css<1f);}
fn b_cwl(csu:vec2f,csv:f32,csw:f32,csx:f32,csy:vec2f,csz:vec3f,cta:vec4f,ctb:vec4f,ctc:vec4f,ctd:vec4f)->Bcot{var cwi:vec2f=vec2(0f);var cwj:array<vec3f,2>;var cwk:i32=0i;let cto=smoothstep(0f,.08f,cta.w);let ctp=mix(smoothstep(0f,.05f,ctb.w),ctb.w,cto);let _din=b_cse(csw,csx,ctp,ctd);if(_din<=0f){return Bcot(csz,0f,vec2(0f),0f,0f,0f);}
let ctr=mix(ctp,min(1f,ctb.w/max(cta.w,.0001f)),cto);let cts=(_din*ctr)/ctp;let ctt=ctp/ctr;let ctu=csw/ctd.w;let ctv=mix(.5f,1f,smoothstep(.006f,.036f,csw));let ctw=ctd.x*(.3f+(.7f*smoothstep(2.5f,20f,ctu)));let ctx=smoothstep(4f,16f,ctd.y);let cty=cto*(1f-smoothstep(0f,1.1f,ctd.y));let ctz=ctw*vec2f((1f+(3f*cta.w))*(1f-(.53f*ctx)),1f+ctd.y);let cua=vec2f(ctz.x*ctv,ctz.y);let cub=max(csy.x,csy.y)/min(cua.x,cua.y);let _dio=b_ep(cub);let cud=mix(mix(csz,((cta.xyz+(3f*ctb.xyz))+(5f*ctc.xyz))/vec3(9f),ctb.w),((cta.xyz+(2f*(ctb.xyz+ctc.xyz)))+csz)/vec3(6f),cto);let cue=mix(1f-(.5185185f*ctb.w),.5f,cto);if(_dio<=0f){return Bcot(mix(csz,cud,ctt),(1f-cue)*_din,vec2(0f),0f,_din,cts);}
let cuf=fract(ctc.w*vec3f(1f,7f,13f));let cug=vec3f(csu,csv)+cuf;let _drk=b_cqu(cug,vec2f(9f,5.5f-(2.5f*ctx)),csy);let _drl=b_cqu(cug,vec2f(17f,12f),csy);let cuj=vec3f((csu/vec2(ctv))+cuf.xy,cug.z)/ctz.xxy;let cuk=min(cua.x,cua.y);let cul=vec2f(-(csu.y),csu.x)/vec2(csw);let _drm=b_cqu(cuj,vec2f(1.6f,1.2f),csy/cua);let _drn=b_cqu(cuj,vec2f(4.3f,3.1f),csy/cua);let cuo=mix(vec2f(1f,.21f),vec2f(.22f,1f),cty);let cup=cua.x/cua.y;let _dro=b_cqu(cuj,mix(vec2f(2.6f,2.6f/cup),10f*cuo,cto),csy/cua);let cur=cto*_dro;let _drp=b_cqu(cug,285f*cuo,csy);let cus=cto*_drp;let _drq=b_cqu(cug,vec2f(560f,29f),csy);let cut=cto*_drq;let _drr=b_cqu(cug,mix(vec2(3.7f/cua.x),vec2f(174f,144f),cto),csy);let cuv=cto*_drr;let cuw=(.62f*(1f-cto))*vec2f(_dro,cup*_drr);let cux=smoothstep(-.19f,.19f,cus+(.45f*cut))-.5f;let cuy=((.22f*cur)+(.065f*cux))+(.09f*cus);let cuz=((.075f*cuv)+(.085f*cut))*(1f-(.6f*ctx));let cva=(((.55f*_drm)+(.24f*_drn))+(mix(.35f,1f,cty)*cuy))+cuz;let cvb=(((.39f*_drn)-(.36f*_drm))+(mix(1f,.29f,cty)*cuy))-cuz;let cvc=cty*((.83f*_drl)+(.44f*_drn));let cvd=cuj+vec3f(cul*(cva+cuw.x),(cvb+cvc)+cuw.y);let _drs=b_xv(cvd,vec3(1f),true);let cvf=(((.33f*_drm)+(.2f*_drn))+(.095f*cur))+(.06f*cut);let cvg=(_drk+(.42f*_drl))+(.16f*_drn);loop{let _diy=cwk;if(_diy<2i){}else{break;}
{let _diz=cwk;let cvh=floor((cvd+_drs.aj)+(f32(1i-_diz)*_drs.ak));let _djb=b_wt(cvh);let _djc=b_ww(_djb);let cvj=smoothstep(-.14f,.04f,cvg+(.22f*(.5f-_djc)));let _dja=cwk;let _dje=b_cst(cvh,ctb.w);cwi[_dja]=mix(_dje,mix(1f,saturate(_djc+cvf),cvj),cto);let _djd=cwk;let _djf=cwk;let _drt=cwi[_djf];let _dru=b_cri(_drt,cta.xyz,ctb.xyz,ctc.xyz,csz);cwj[_djd]=_dru;}
continuing{let _djg=cwk;cwk=_djg+1i;}
}
let cvk=length(_drs.ak)/max(length(_drs.ak/cua.xxy),.00001f);let cvl=_drs.ag*cvk;let cvm=max(csy.x,csy.y);let cvn=max(.014f*cuk,cvm*1.08f);let cvo=.5f+(.5f*smoothstep(0f,cvn,cvl));let _djj=cwi.y;let _djk=cwi.x;let cvp=mix(cue,mix(_djj,_djk,cvo),_dio);let _djl=cwi.x;let _djm=cwi.y;let cvq=_djl-_djm;let cvr=smoothstep(0f,.29f,abs(cvq));let cvs=smoothstep(-.27f,.25f,(_drn+(.58f*cur))+(.36f*cuv));let cvt=clamp(.21f*cuk,.0033f,.011f)*mix(.32f,1.15f,cvs);let cvu=cvl/max(cvt,cvm);let _drv=b_ep((.58f*cvm)/cvt);let cvv=_dio*_drv;let cvw=(((ctd.z*cvv)*cvr)*mix(.12f,1f,cvs))*((2f*cvo)-1f);let cvx=(1f-smoothstep(.16f,1f,cvu))*select(0f,cvw,cvq>0f);let cvy=(1f-smoothstep(.1f,1.28f,cvu))*select(0f,cvw,cvq<0f);let cvz=vec2f(dot(_drs.ak.xy,cul),_drs.ak.z)/cua;let cwa=cvz/vec2(max(length(cvz),.00001f));let cwb=mix(1.42f,-.94f,smoothstep(.18f,.56f,cvu));let cwc=smoothstep(.2f,.55f,-(cut)-(.28f*cur));let cwd=((((1f+(.4f*cut))+(.12f*cur))+(.15f*_drn))+(.18f*cuv))-(.47f*cwc);let _djo=cwj[1];let _djp=cwj[0];let cwe=mix(_djo,_djp,cvo)*cwd;let cwf=mix(cwe,vec3f(.86f,.75f,.58f)*cwd,.28f*cvx);let cwg=mix(cud,cwf,_dio);let cwh=(_din*(1f-cvp))*(1f-(.85f*cvx));return Bcot(mix(csz,saturate(cwg),ctt),cwh,((cwa*cwb)*_din)*cvx,(.86f*_din)*cvy,_din,cts);`,
[582,628],
[646,647],
`let _djq=b_yh();let _djr=u.cou[1].w;let _djs=u.ba.w;let _djt=b_cpx(zw*_djq,_djr,_djs);zy=_djt;`,
[647,650],
`fn b_zn(zj:f32,zk:f32)->f32{let _dju=b_zz(zk);bark_shuts=_dju;let _bpw=u.an.x;`,
[629,646],
`fn b_cxb(cwm:f32,cwn:f32,cwo:f32,cwp:f32)->vec2f{var cxa:bool;if!(cwo<=0f){cxa=cwo>=1f;}else{cxa=true;}
let _djv=cxa;if _djv{return vec2f(mix(cwm,cwn,cwo),cwo);}
let cwu=6.2831855f*cwp;let cwv=((.55f*sin(3f*cwu))+(.33f*sin((7f*cwu)+1.3f)))+(.12f*sin((16f*cwu)+4.1f));let cww=cwo+(((1.1f*cwv)*cwo)*(1f-cwo));let cwx=max(cwm,cww*cww);let cwy=max(cwn,(1f-cww)*(1f-cww));let cwz=smoothstep(-.05f,.05f,cwx-cwy);let _djw=bark_shuts;return mix(vec2f(mix(cwm,cwn,cwo),cwo),vec2f(mix(cwx,cwy,cwz),cwz),_djw);}
fn b_aai(aaa:f32,aab:f32,aac:f32,aad:f32)->vec2f{let _djx=bark_shuts;if(_djx>0f){let _djy=b_cxb(aaa,aab,aac,aad);return _djy;}
return vec2f(mix(aaa,aab,aac),aac);`,
[651,902],
`if true{let _bsy=u.az.z;`,
[903,1180],
`let _djz=bark_shuts;let aqu=(((((1f-smoothstep(1.4f,2.35f,aqt))*(1f-smoothstep(.0007f,.0016f,apl)))*smoothstep(.18f,.55f,aqk))*app)*apz)*(1f-_djz);`,
[1181,1359],
`if true{ayc=axh.z<=0f;`,
[1360,1372],
`fn b_cxh(cxc:Bcot,cxd:f32)->Bcot{let cxg=1f-cxd;return Bcot(cxc.con,cxc.coo*cxg,cxc.cop*cxg,cxc.coq,cxc.cor*cxg,cxc.cos);`,
[1656,1666],
`fn b_cxv(cxi:Bch,cxj:vec2f,cxk:vec3f,cxl:vec3f,cxm:vec2f)->vec3f{let cxs=vec2f(-(cxj.y),cxj.x);let cxt=vec2f(dot(cxs,cxi.cb),cxi.bz.x);let cxu=vec2f(dot(cxs,cxi.cc),cxi.ca.x);let _dka=b_bez(cxl,cxk,cxi.bx,cxi.by,dot(cxm,cxt),dot(cxm,cxu));return _dka;}
fn b_cyf(cxw:vec2f)->vec2f{var cye:vec4<u32>;let cxy=vec2<i32>(floor(cxw));let cxz=fract(cxw);let cya=(cxz*cxz)*(vec2(3f)-(2f*cxz));let cyb=bitcast<vec4<u32>>(vec4(cxy.x)+vec4<i32>(0i,1i,0i,1i));let cyc=bitcast<vec4<u32>>(vec4(cxy.y)+vec4<i32>(0i,0i,1i,1i));cye=((cyb*2654435769u)+(cyc*2246822507u))+vec4(1757159915u);let _dkb=cye;let _dkc=cye;cye=(_dkb^(_dkc>>vec4(16u)))*2146121005u;let _dkd=cye;let _dke=cye;cye=(_dkd^(_dke>>vec4(15u)))*2221713035u;let _dkf=cye;let _dkg=cye;cye=_dkf^(_dkg>>vec4(16u));let cyd=vec4f((1f-cya.x)*(1f-cya.y),cya.x*(1f-cya.y),(1f-cya.x)*cya.y,cya.x*cya.y);let _dkh=cye;let _dki=cye;return(vec2f(dot(vec4f(_dkh&vec4(4095u)),cyd),dot(vec4f(_dki>>vec4(20u)),cyd))/vec2(4096f))-vec2(.5f);}
fn b_cyq(cyg:vec3f,cyh:vec2f,cyi:vec2f,cyj:vec2f)->vec2f{let _dkj=b_ep(max(cyj.x*cyh.x,cyj.y*cyh.y));if(_dkj<=0f){return vec2(0f);}
let cyp=cyg*cyh.xxy;let _dkk=b_cyf(cyp.xz);let _dkl=b_cyf(-(cyp.yz));return(1.4f*_dkj)*((cyi.x*_dkk)+(cyi.y*_dkl));}
fn b_dac(cyr:f32,cys:vec2f,cyt:vec3f,cyu:vec2f,cyv:vec2f,cyw:vec2f,cyx:f32)->Bcpe{var czz:Bcpe=Bcpe(vec2(0f),0f,0f,1f,0f);var daa:f32;var dab:i32=0i;let czf=max(cyv.x,cyv.y);let czg=length(cys);let czh=max(czg,60f);let czi=cys/vec2(czh);let czj=max(floor(cyr)-2f,0f);let czk=max(.0011f,2f*czf);daa=czj;if(czj>0f){czz.cpc=0f;}
czz.cpa=smoothstep(3f,7f,cyr)*(1f-smoothstep(100f,500f,czg));loop{let _dkm=dab;if(_dkm<5i){}else{break;}
{let _dkn=dab;let czl=czj+f32(_dkn);if((cyr-czl)<-1.9f){break;}
let czm=cyt+((czl+cyx)*vec3f(1.31f,2.17f,.73f));let _drw=b_cyq(czm,vec2f(48f,9f),cyu,cyv);let _drx=b_cyq(czm,vec2f(150f,38f),cyu,cyv);let czn=(1.9f*_drw.x)+dot(_drx,vec2f(1f,.45f));let czo=select(1f,.35f,czl==0f)*smoothstep(0f,160f,czg);let czp=(((cyr-czl)-.5f)-(czo*czn))/length(vec2f(czh,150f*czo));let czq=saturate((czp/czf)+.5f);if(czp>0f){let _dkr=daa;daa=max(_dkr,czl+1f);}
if(czl==0f){czz.cpc=1f-czq;}
if(czp<=0f){let czr=saturate(-(czp)/czk);let _dks=czz.coz;czz.coz=_dks-((((czi*b_cpo)*1.5f)*(1f-(czr*czr)))/vec2(czk));}else{let czs=max(-.002f*dot(cyw,czi),.0006f);let czt=max(czs,2.2f*czf);let czu=saturate(czp/czt);let _dkt=czz.cpa;czz.cpa=max(_dkt,((1f-(czu*czu))*czs)/czt);}
}
continuing{let _dko=dab;dab=_dko+1i;}
}
let _dku=daa;let czv=cyt+((_dku+cyx)*vec3f(1.31f,2.17f,.73f));let _dkv=daa;czz.cpd=_dkv;let _dkw=czz.cpc;let czw=(1f-_dkw)*smoothstep(0f,250f,czg);let _dry=b_cyq(czv,vec2f(420f,60f),cyu,cyv);let _drz=b_cyq(czv,vec2f(170f,26f),cyu,cyv);let _dkz=czz.coz;czz.coz=_dkz+(czw*vec2f((.75f*_dry.x)+(.45f*_drz.x),.3f*_dry.y));let _dla=daa;let _dsa=b_wt(vec3f(_dla,cyx*4096f,3f));let _dsb=b_cyq(czv,vec2f(30f,7f),cyu,cyv);czz.cpb=((1.2f*(_dsa.x-.5f))+(1.6f*_dsb.x))+((.8f*czw)*_dry.x);let _dld=czz;return _dld;}
fn b_dag(dad:vec2f)->vec2f{let daf=((dad*dad)*dad)*dad;return daf/vec2(daf.x+daf.y);}
fn b_dap(dah:vec3f,dai:vec2f,daj:vec2f)->vec2f{let _dle=b_ep(max(daj.x*dai.x,daj.y*dai.y));if(_dle<=0f){return vec2(0f);}
let dao=dah*dai.xxy;let _dlf=b_cyf(dao.xz);let _dlg=b_cyf(-(dao.yz));return(.72f*_dle)*(_dlf+_dlg);}
fn b_dax(daq:vec2f)->vec3f{let _dlh=b_cqe(daq);let dat=fract(daq);let dau=(dat*dat)*(vec2(3f)-(2f*dat));let dav=(6f*dat)*(vec2(1f)-dat);let daw=mix(_dlh.xz,_dlh.yw,dau.x);return vec3f(mix(daw.x,daw.y,dau.y)-.5f,dav.x*mix(_dlh.y-_dlh.x,_dlh.w-_dlh.z,dau.y),dav.y*(daw.y-daw.x));}
fn b_dbk(day:vec3f,daz:vec2f,dba:vec2f,dbb:vec2f)->vec3f{let _dsc=b_ep(max(dbb.x*560f,dbb.y*470f));if(_dsc<=0f){return vec3(0f);}
let dbh=day*vec3f(560f,560f,470f);let _dlj=b_dax(dbh.xz);let dbi=daz.x*_dlj;let _dlk=b_dax(-(dbh.yz));let dbj=daz.y*_dlk;return _dsc*vec3f(.55f*(dbi.x+dbj.x),vec2f(.2352f,.1974f)*vec2f((dba.x*dbi.y)-(dba.y*dbj.y),dbi.z-dbj.z));}
fn b_dbv(dbl:vec3f,dbm:f32,dbn:f32,dbo:f32)->f32{let _dsd=b_cqu(dbl,vec2f(8f,5f),vec2(0f));let _dse=b_cqu(dbl,vec2f(19f,13f),vec2(0f));let dbt=_dsd+(.4f*_dse);let dbu=mix(.35f,.02f,smoothstep(.1f,.8f,dbo));return smoothstep(dbu,dbu+.24f,(dbt+(.4f*(.5f-dbm)))+(.12f*dbn));}
fn b_ddz(dbw:vec3f,dbx:vec2f,dby:vec2f,dbz:vec3f,dca:array<vec4f,4>)->Bcpj{var ddp:f32=-1f;var ddq:vec2f=vec2(.5f);var ddr:vec3f;var dds:Bcpj;var ddt:f32=0f;var ddu:vec3f=vec3(0f);var ddv:vec4f=vec4(-1f);var ddw:vec4f;var ddx:i32=0i;var ddy:f32=0f;let dcg=dca[1].w;let dch=dca[3].x;let dci=dch*vec3f(1f,1f,1f+(.5f*dca[3].y));let dcj=max(dby.x,dby.y);let _dsf=b_ep(dcj/(.25f*dch));ddr=dbw;dds=Bcpj(dbz,vec2(0f),0f,0f);if(_dsf>0f){let dcl=dby/vec2(dch);let dcm=dbw/dci;let _dsg=b_dap(dcm,vec2(1.7f),dcl);let _dsh=b_dap(dcm,vec2(3.4f),dcl);let _dsi=b_dap(dcm,vec2(7f),dcl);let dco=((.8f*_dsg)+(.2f*_dsh))+(.07f*_dsi);let dcp=dcm+vec3f(dbx*dco.x,dco.y);let dcq=vec3<i32>(floor(dcp));let dcr=max(.0055f,dcj)/dch;ddw=vec4(dcr);ddr=dcp;loop{let _dlr=ddx;if(_dlr<27i){}else{break;}
{let _dls=ddx;let _dlt=ddx;let _dlu=ddx;let dcs=vec3f((dcq+vec3<i32>(_dls%3i,(_dlt/3i)%3i,_dlu/9i))-vec3(1i));let _dlw=b_wt(dcs);let _dlx=b_ww(_dlw);if(_dlx<dcg){continue;}
let _dsj=b_wt(dcs+vec3f(101f,57f,211f));let dcw=dcs+vec3f(_dlw,_dsj.x);let dcx=mix(.45f,.98f,_dsj.y);let dcy=dcp-dcw;let dcz=length(dcy);if(dcz>=(dcx+dcr)){continue;}
if(dcz>=dcx){let _dlz=ddv;ddv=vec4f(_dlx,_dlz.xyz);let _dma=ddw;ddw=vec4f(dcz-dcx,_dma.xyz);}else{let _dmb=ddp;if(_dlx>_dmb){ddp=_dlx;ddt=dcx-dcz;ddu=dcy/vec3(max(dcz,.0001f));ddq=_dlw;ddr=dcw;}
}
}
continuing{let _dlv=ddx;ddx=_dlv+1i;}
}
let _dmc=ddr;ddr=_dmc*dci;let _dmd=ddw;let _dme=ddv;let _dmf=ddp;let dda=select(vec4(dcr),_dmd,_dme>vec4(_dmf));let ddb=min(min(dda.x,dda.y),min(dda.z,dda.w));let _dsk=b_dap(dcm,vec2(1.1f),dcl);let ddd=smoothstep(-.3f,.22f,_dsk.x);let _dmh=ddp;let dde=select(0f,1f,_dmh>=0f);let ddf=max(.0014f,2f*dcj);let _dmi=ddt;let ddg=saturate((_dmi*dch)/ddf);let _dmj=ddu;let _dmk=ddu.z;let ddh=vec2f(dot(_dmj.xy,dbx),_dmk);dds.cph=((.85f*mix(.18f,1f,ddd))*pow(1f-(ddb/dcr),1.6f))*min(1f,.0055f/dcj);let _dml=b_dag(dbx);let _dmm=b_dbk(dbw,_dml,dbx,dby);let _dmn=ddq;let _dmo=ddq.y;dds.cpg=_dmm.yz+(dde*((.22f*(_dmn-vec2(.5f)))-(((((ddh*ddd)*mix(.5f,1.3f,_dmo))*b_cpo)*(1f-(ddg*ddg)))/vec2(ddf))));let _dsl=b_cyq(dbw+vec3(.035f*_dsg.y),vec2f(38f,11f),_dml,dby);let ddk=_dsl.x;let _dsm=b_ep(dcj*900f);let ddl=(smoothstep(.05f,.25f,_dsg.x)*_dsm)*(1f-smoothstep(0f,.035f,abs(ddk)));let _dmr=ddq.y;let _dsn=b_cyq(dbw,vec2f(75f,48f),_dml,dby);dds.cpi=(((1.5f*(_dmr-.5f))+(1.7f*_dsn.x))+_dmm.x)-(1.8f*ddl);}
let ddm=1f-dcg;if(_dsf>0f){let _dmt=ddp;let _dmu=ddp;let ddn=select(0f,saturate((_dmt-dcg)/max(ddm,.0001f)),_dmu>=0f);let _dmv=ddy;let _dmw=ddr;let _dmx=ddq.x;let _dso=b_dbv(_dmw,ddn,_dmx-.5f,dcg);ddy=_dmv+(_dsf*((.34f*(1f-ddn))+(.72f*_dso)));}
if(_dsf<1f){let ddo=b_cpp*(1f-(dcg*dcg));let _dmz=ddy;let _dsp=b_dbv(dbw,ddo,0f,dcg);ddy=_dmz+((1f-_dsf)*((.34f*(1f-ddo))+(.72f*_dsp)));}
let _dnb=ddy;let _dsq=b_cri(saturate(1f-_dnb),dca[0].xyz,dca[1].xyz,dca[2].xyz,dbz);dds.cpf=_dsq;let _dnd=dds.cpg;dds.cpg=_dnd*_dsf;let _dne=dds.cpi;dds.cpi=_dne*_dsf;let _dnf=dds.cph;dds.cph=mix(b_cpq*ddm,_dnf,_dsf);let _dng=dds;return _dng;}
fn b_dgn(dea:Bcm,deb:vec3f,dec:f32,ded:vec4f,dee:vec2f,def:i32,deg:Bch,deh:vec3f,dei:vec3f,dej:vec3f,dek:vec3f,del:vec2f,dem:f32,den:vec3f,deo:vec3f,dep:array<vec4f,4>)->Bcoy{var dgh:Bcpe;var dgi:bool;var dgj:vec2f=vec2(0f);var dgk:i32=0i;var dgl:Bcpj;var dgm:Bcoy;let dfg=normalize(deb.yz);let dfh=dfg*dec;let dfi=vec2f(-(dfg.y),dfg.x);let dfj=vec3f(dfh,deb.x)+fract(dep[2].w*vec3f(1f,7f,13f));let _dnh=b_ez(dfg);let _dsr=textureDimensions(bark_atlas_a,0i);let dfl=f32(_dsr.x);let dfm=log2(max(1f,max(del.x/dee.x,del.y/dee.y)*dfl));let _dni=b_aau(ded,_dnh,def,dfm);let dfo=saturate(dem/b_cpk);let dfp=((dfo*b_cpl)*(.05f-_dni))-(1.1f*(1f-dfo));dgh=Bcpe(vec2(0f),(b_cpm*smoothstep(0f,2f,dfp))*mix(.8f,1.2f,smoothstep(3f,7f,dfp)),0f,1f-smoothstep(0f,1f,dfp),max(dfp,0f));let _dss=b_ep(max(del.x,del.y)/.007f);if(dfp>-.35f){dgi=_dss>0f;}else{dgi=false;}
let _dnk=dgi;if _dnk{loop{let _dnl=dgk;if(_dnl<4i){}else{break;}
{let _dnm=dgk;let _dnn=dgk;let _dno=dgk;let dfs=vec2f(f32(_dnm&1i),f32((_dnn+1i)&1i))*f32(1i-(_dno&2i));let dft=ded+(.0015f*vec4f((dfi.x*dfs.x)/dee.x,dfs.y/dee.y,(dfi.y*dfs.x)/dee.x,dfs.y/dee.y));let _dnq=dgj;let _dnr=b_aau(dft,_dnh,def,dfm);dgj=_dnq-((((dfs*_dnr)*dfo)*b_cpl)/vec2(2f*.0015f));}
continuing{let _dnp=dgk;dgk=_dnp+1i;}
}
let dfu=normalize(vec3f(0f,1f,0f)-(deh*deh.y));let dfv=cross(dfu,deh);let dfw=sign((dot(deg.bx,dfv)*dot(dfi,deg.cb))+(dot(deg.by,dfv)*dot(dfi,deg.cc)));let dfx=vec2f(dfw*dot(dek,dfv),dot(dek,dfu))/vec2(max(dot(dek,deh),.15f));let dfy=vec2f(dfw*dot(dej,dfv),dot(dej,dfu))/vec2(max(dot(dej,deh),.15f*length(dej)));let _dns=dgj;let dfz=clamp(1f+((dot(_dns,dfy)*dem)/(dfo*b_cpl)),.25f,2f);let _dnt=dgj;let _dnu=dgj;let dga=del/mix(vec2(1f),vec2(dfz),abs(_dnt)/vec2(max(length(_dnu),1f)));let _dnv=dgj;let _dnw=b_ep(b_cpn*dot(abs(_dnv),dga));let dgb=_dss*_dnw;if(dgb>0f){let _dnx=dgj;let _dny=b_dag(dfi);let _dst=b_dac(dfp,_dnx,vec3f(dfh,deb.x),_dny,dga,dfx,dep[2].w);let _doa=dgh.cpa;let _dob=dgh.cpc;let _doc=dgh.cpd;dgh=Bcpe(dgb*_dst.coz,mix(_doa,_dst.cpa,dgb),dgb*_dst.cpb,mix(_dob,_dst.cpc,dgb),mix(_doc,_dst.cpd,dgb));}
}
dgl=Bcpj(deo,vec2(0f),0f,0f);let _dod=dgh.cpc;if(_dod>0f){let _doe=b_ddz(dfj,dfi,del,deo,dep);dgl=_doe;}
let _dof=dgl.cpf;let dgd=saturate((_dof+den)-deo);dgm=Bcoy(dea,den,0f);let _dog=dgh.cpc;dgm.cov.ci=normalize(mix(dea.ci,deh,mix(.55f,.85f,_dog)));let _doh=dgm.cov.ci;let _doi=dgh.cpc;let _doj=dgl.cpg;let _dok=dgh.coz;let _dol=b_cxv(deg,dfh,dei,_doh,(_doi*_doj)+_dok);dgm.cov.ci=_dol;let _dom=dgm.cov.cl.z;dgm.cov.cl.z=_dom*.25f;let _don=dgh.cpd;let dge=saturate(_don/5f);let dgf=mix(den,vec3(dot(den,vec3f(.2126f,.7152f,.0722f))),.12f+(.38f*dge))*mix(1f,.74f,dge);let dgg=mix(1f,.45f,smoothstep(5.5f,10.3f,dfp));let _doo=dgh.cpb;let _dop=dgl.cpi;let _doq=dgh.cpc;dgm.cow=mix((dgf*dgg)*(1f+(.3f*_doo)),dgd*(1f+(.27f*_dop)),_doq);let _dor=dgh.cpc;let _dos=dgl.cph;let _dot=dgh.cpa;dgm.cox=max((.8f*_dor)*_dos,.62f*_dot);let _dou=dgm;return _dou;}
fn b_dgu(dgo:Bcm,dgp:Bcm,dgq:f32)->Bcm{if(dgq>=1f){return dgp;}
return Bcm(normalize(mix(dgo.ci,dgp.ci,dgq)),dgo.cj,dgo.ck,mix(dgo.cl,dgp.cl,dgq));}
fn b_dhb(dgv:Bcot,dgw:Bcoy,dgx:f32)->Bcot{return Bcot(mix(dgv.con,dgw.cow,dgx),dgv.coo,dgv.cop,mix(dgv.coq,dgw.cox,dgx),mix(dgv.cor,1f,dgx),mix(dgv.cos,1f,dgx));`,
[1371,1405],
`var dhh:Bcot;var bdr:bool;var bdp:f32=0f;var dhi:vec3f=vec3f(.5f,0f,0f);var bds:bool;`,
[1406,1407],
`var dhj:bool;var dhk:bool;var dhl:bool;`,
[1409,1444],
`let _dov=u.aw.x;let _dsu=u.cou;let _dsv=b_csm(baw,_dov,_dsu);`,
[1444,1445],
`let bbk=max(_dsv,_cao);`,
[1445,1453],
`let bbo=bbk*_cnm;`,
[1454,1473],
`if b_dv{bdk=bbk>0f;`,
[1474,1513],
`let _dsw=b_arm(ban.bt,_cby,baw,bao,bav,bbk*_cbz,mix(.32f,_cnk,bbk),i32(_cca),_ccb.xy,ban.bs,mix(1f,bbs,bbk),_cnl,bbo,_ccc,_ccd);bdn=_dsw;if(bbk<1f){let _ccf=bdn;`,
[1516,1521],
`if(bbk<=0f){let _cck=bdo;`,
[1522,1530],
`let _doy=u.cou[1].w;if(_doy>0f){bdr=_cnn<1f;`,
[1544,1547],
`if _ccz{let dhc=u.cou;let _doz=u.aw.x;let _dpa=b_cwl(bay,ban.bt.x,baw,_doz,bap,bbj,dhc[0],dhc[1],dhc[2],dhc[3]);dhh=_dpa;}
let _dpb=u.cou[1].w;bdp=_dpb;`,
[1530,1537],
`let _dsx=dhh.cos;if!(max(_dsx,_cnn)<1f){let _cdz=u.ao.x;bds=_cdz!=0f;}else{bds=true;}
let _cdb=bds;if _cdb{let _cct=bdj.x;`,
[1538,1542],
`dhi=_cnt;}
let dhd=dhi;`,
[1542,1543],
`dhj=_ccy>0f;}else{dhj=false;}
let _dpd=dhj;if _dpd{let _cda=u.az.y;dhk=_cda>0f;}else{dhk=false;}
let _dpe=dhk;if _dpe{let _cdc=u.az.z;`,
[1553,1561],
`let _dpf=dhh;let _dsy=b_cxh(_dpf,_cnn);dhh=_dsy;let _dph=dhh.cor;if(_dph>0f){let _dpi=dhh.coo;let _dpj=b_crl(_dpi);let _cen=bdn.ci;bdn.ci=normalize(mix(bav,_cen,_dpj));let _dpk=bdn.ci;let _dpl=dhh.cop;let _dpm=b_cxv(bao,bay,ban.bs,_dpk,_dpl);bdn.ci=_dpm;`,
[1603,1604],
`let _dpn=dhh.cor;let _dpo=b_crs(_cei,_dpj,_dpn);bdn.cl.z=_dpo;let _cdk=bdn.cj;bdn.cj=_cdk*_dpj;let _cee=bdn.ck;bdn.ck=mix(1f,_cee,_dpj);let _dpp=bdq;bdq=_dpp*_dpj;let _cfi=bdi.dc;bdi.dc=mix(1f,_cfi,_dpj);}
if(_cnn>0f){let _cev=bdn;let _cfj=bdi.db;let _cfc=u.an.x;let _dpq=u.bc.y;let _dpr=b_he(_cfc,_dpq);let _dps=u.bi.x;let _dpt=u.bg;let _cdp=u.bh;let _dpu=u.am;let _dpv=u.av;let _dpw=u.aw.x;if!(_dpw>0f){let _dpx=u.aw.z;dhl=_dpx>0f;}else{dhl=true;}
let _dpy=dhl;let _dsz=u.cou;let _dta=b_dgn(_cev,ban.bt,baw,_cfj,_dpr,i32(_dps),bao,bav,ban.bs,_dpt.xyz-ban.bs,_cdp.xyz,bap,bbo,bbj,select(_dpu.xyz,_dpv.xyz,_dpy),_dsz);let _cff=bdn;let _dtb=b_dgu(_cff,_dta.cov,_cnn);bdn=_dtb;let _dqb=dhh;let _dtc=b_dhb(_dqb,_dta,_cnn);dhh=_dtc;}
let _cdi=bdq.x;let _dtd=b_ayk(bbj,vec3f(bci,_cdi,dhd.y));bdt=_dtd;let _dqe=dhh.cor;if(_dqe>0f){let _dqf=dhh.con;let _dqg=bdq.x;let _dte=b_ayk(_dqf,vec3f(bci,_dqg,0f));let _cdm=bdt;let _dtf=dhh.cos;bdt=mix(_cdm,_dte,_dtf);}
let _cdl=bdn.cj;let bcj=max(_cdl,0f);let _cea=bdn.cj;let bck=max(-(_cea),0f);let _cdn=bdt;let bcl=dot(_cdn,vec3f(.2126f,.7152f,.0722f));let _cdr=bdt;let _cnv=u.as_;let bcm=(vec3(bcl)-_cdr)+_cnv.xyz;let _cdq=u.bh;let bcn=smoothstep(-.45f,.65f,-(dot(bav,_cdq.xyz)));let _dqj=u.bh;let bco=saturate(.5f-(.5f*dot(bav,_dqj.xyz)));`,
[1577,1578],
`let _dqk=bdt;`,
[1579,1586],
`let bcq=((_dqk+((_cds.xyz*_cdt)*bck))+(((_cdu.xyz*_cdv)+(bcm*_cnw))*bcj))+((_cdx.xyz*_cdy)*bcp);let _dql=u.ao.x;bdu=_dql*((2f*dhd.x)-1f);let _cec=bdu;let _dqm=dhh.coo;let _dqn=b_crl(_dqm);bdu=_cec*_dqn;let _dqo=bdn.cj;let bcr=smoothstep(-.18f,.14f,_dqo);`,
[1591,1592],
`bdv=dhd.z;let _ceb=bdv;let _dtg=dhh.cos;bdv=_ceb*(1f-_dtg);let _ces=bdv;let _dqq=bdu;let bct=vec3(1f+((.1f*bbm)*_ces))+(((_dqq*mix(.28f,.62f,bcr))*mix(1f,.45f,bcs))*vec3f(.32f,.27f,.19f));`,
[1596,1598],
`let _ceo=bdn.ck;`,
[1599,1601],
`let _dqr=b_azp(bbp,baw,bav,_ced,bck,_ceo,bbq,_cef,bci,ban.bv.x,bay,ban.bt.x,bap,_ceg);let bcw=_dqr.ad;let _dqs=bdn.cl.z;`,
[1604,1607],
`let bcx=(1f+_dqs)+(((.6f*_cej)*smoothstep(0f,.02f,_cek))*_cel);let _cem=bdg;let bcy=saturate((((bcq*bct)*_cem)*bcx)*_dqr.aa)*(1f-(.28f*bcw));let bcz=mix(bcy,_dqr.ab,_dqr.ac);if(_dqr.ac>.001f){let bda=normalize(bav+vec3f(0f,.48f,0f));let _dqt=bdn.ci;bdn.ci=normalize(mix(_dqt,bda,.52f*_dqr.ac));`,
[1614,1616],
`let _dqu=bdn.ck;let _cep=u.ap.z;bdw=_dqu*(1f-(_cep*bdb));`,
[1619,1621],
`let _dqv=bdv;let bdc=((.018f*_ceq)*_cer)*_dqv;`,
[1623,1626],
`let _dqw=bdn;`,
[1627,1629],
`let _dth=b_bae(_dqw,_cew,_cex,_cnj,_cni,bci,bcw);bdx=_dth;let _cez=bdx;bdx=mix(_cez,.95f,.85f*_dqr.ac);let _dqy=dhh.cor;if(_dqy>0f){let _cfg=bdx;let _dqz=dhh.coo;bdx=saturate(_cfg-(.19f*_dqz));let _cfh=bdw;let _dra=dhh.coq;bdw=_cfh*(1f-_dra);}
`,
[1633,1635],
`let _cfe=u.an.x;let _drb=b_ff(_cfb,_cfe);let _drc=u.an.x;let bde=(_drb*smoothstep(.015f,.032f,_drc))*(1f-smoothstep(.08f,.35f,bbs));let _drd=bdn;let _dre=bdx;let _drf=bdw;let _drg=bdi.dc;let _drh=bdi.db;`,
[1644,1645],
`let bdf=Bcz(_drd,bcz,_dre,bci,_drf,bdd,_drg,bde,_drh,_cfk,abs(bao.ce)+abs(bao.cf),_dqr.ac);if(bbk<1f){let _cfl=bdo;let _dri=b_bam(_cfl,bdf,bbk);return _dri;`,
[1649,1657],
[1666,1799],
`fn tree_bark(biq:vec3f,bir:vec4f,bis:vec3f,bit:vec3f,biu:vec3f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f,biz:mat4x4f,dhm:mat4x4f)->mat4x4f{var bjy:vec3f;`,
[1800,1803],
`u=Bbq(biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],biz[0],biz[1],biz[2],biz[3],vec4f(bit,1f),vec4f(biu,0f),vec4(0u),bjk,bjk,bjk,bjk,bjk,bjk,bjk,array<vec4f,4>(dhm[0],dhm[1],dhm[2],dhm[3]));`,
[1804,1866]];
