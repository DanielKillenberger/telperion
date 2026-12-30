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
`const b_cpk:f32=.036f;const b_cpl:f32=22f;const b_cpm:f32=.75f;const b_cpn:f32=3f;const b_cpo:f32=.002f;const b_cpp:f32=.453f;const b_cpq:f32=.11f;var<private>b_bark_shuts:f32=0f;`,
[102,144],
`let _dhp=b_bark_shuts;if(_dhp>0f){let _dhq=b_bark_shuts;return mix(ey,saturate(((ew.x*ew.x)-.27f)/.46f),_dhq);}
`,
[144,453],
`fn b_cpx(cpr:f32,cps:f32,cpt:f32)->f32{let _dhr=b_tw(cpr);return(_dhr*smoothstep(0f,.1f,cps))*(1f-smoothstep(0f,.08f,cpt));`,
[452,457],
`let _dhs=b_bark_shuts;let _dht=ud;ud=_bnj-(_dhs*(1f-_dht));let _dhu=ud;return(_dhu*smoothstep(.025f,.065f,tx))*smoothstep(.005f,.01f,ty);`,
[458,495],
`fn b_cqe(cpy:vec2f)->vec4f{var cqd:vec4<u32>;let cqa=vec2<i32>(floor(cpy));let cqb=bitcast<vec4<u32>>(vec4(cqa.x)+vec4<i32>(0i,1i,0i,1i));let cqc=bitcast<vec4<u32>>(vec4(cqa.y)+vec4<i32>(0i,0i,1i,1i));cqd=((cqb*2654435769u)+(cqc*2246822507u))+vec4(1757159915u);let _dhv=cqd;let _dhw=cqd;cqd=(_dhv^(_dhw>>vec4(16u)))*2146121005u;let _dhx=cqd;let _dhy=cqd;cqd=(_dhx^(_dhy>>vec4(15u)))*2221713035u;let _dhz=cqd;let _dia=cqd;cqd=_dhz^(_dia>>vec4(16u));let _dib=cqd;return vec4f(_dib&vec4(4095u))/vec4(4096f);}
fn b_cql(cqf:vec2f)->f32{let _dic=b_cqe(cqf);let cqi=fract(cqf);let cqj=(cqi*cqi)*(vec2(3f)-(2f*cqi));let cqk=mix(_dic.xz,_dic.yw,cqj.x);return mix(cqk.x,cqk.y,cqj.y)-.5f;}
fn b_cqu(cqm:vec3f,cqn:vec2f,cqo:vec2f)->f32{let _did=b_ep(max(cqo.x*cqn.x,cqo.y*cqn.y));if(_did<=0f){return 0f;}
let cqt=cqm*cqn.xxy;let _die=b_cql(cqt.xz);let _dif=b_cql(-(cqt.yz));return(.72f*_did)*(_die+_dif);`,
[494,583],
`fn b_cri(cqv:f32,cqw:vec3f,cqx:vec3f,cqy:vec3f,cqz:vec3f)->vec3f{let crf=cqv*3f;let crg=mix(cqw,cqx,smoothstep(0f,1f,crf));let crh=mix(crg,cqy,smoothstep(1f,2f,crf));return mix(crh,cqz,smoothstep(2f,3f,crf));}
fn b_crl(crj:f32)->f32{return 1f-(.96f*smoothstep(.08f,.74f,crj));}
fn b_crs(crm:f32,crn:f32,cro:f32)->f32{return(crm*crn)*(1f-((.8f*cro)*smoothstep(.1f,.57f,-(crm))));}
fn b_cse(crt:f32,cru:f32,crv:f32,crw:vec4f)->f32{var csc:vec2f=vec2f(.006f,.022f);var csd:bool;if(cru>0f){csd=cru<.022f;}else{csd=false;}
let _dig=csd;if _dig{let csb=max(.003f,cru);csc=vec2f(max(.0015f,csb*.27272728f),csb);}
let _dih=csc.x;let _dii=csc.y;return(crv*smoothstep(_dih,_dii,crt))*smoothstep(0f,.002f,min(crw.x,crw.w));}
fn b_csm(csf:f32,csg:f32,csh:array<vec4f,4>)->f32{var csl:bool;if!(csg<=0f){csl=csg>=.022f;}else{csl=true;}
let _dij=csl;if _dij{return 0f;}
let _dik=b_cse(csf,csg,csh[1].w,csh[3]);return _dik*(1f-smoothstep(.012f,.022f,csg));}
fn b_cst(csn:vec3f,cso:f32)->f32{let _drk=b_cqu(csn,vec2f(.23f,.17f),vec2(0f));let _dim=b_wt(csn);let _din=b_ww(_dim);let css=_din/max(cso*(1f+(1.4f*_drk)),.0001f);return select(1f,floor(3f*sqrt(css))/3f,css<1f);}
fn b_cwl(csu:vec2f,csv:f32,csw:f32,csx:f32,csy:vec2f,csz:vec3f,cta:vec4f,ctb:vec4f,ctc:vec4f,ctd:vec4f)->Bcot{var cwi:vec2f=vec2(0f);var cwj:array<vec3f,2>;var cwk:i32=0i;let cto=smoothstep(0f,.08f,cta.w);let ctp=mix(smoothstep(0f,.05f,ctb.w),ctb.w,cto);let _dio=b_cse(csw,csx,ctp,ctd);if(_dio<=0f){return Bcot(csz,0f,vec2(0f),0f,0f,0f);}
let ctr=mix(ctp,min(1f,ctb.w/max(cta.w,.0001f)),cto);let cts=(_dio*ctr)/ctp;let ctt=ctp/ctr;let ctu=csw/ctd.w;let ctv=mix(.5f,1f,smoothstep(.006f,.036f,csw));let ctw=ctd.x*(.3f+(.7f*smoothstep(2.5f,20f,ctu)));let ctx=smoothstep(4f,16f,ctd.y);let cty=cto*(1f-smoothstep(0f,1.1f,ctd.y));let ctz=ctw*vec2f((1f+(3f*cta.w))*(1f-(.53f*ctx)),1f+ctd.y);let cua=vec2f(ctz.x*ctv,ctz.y);let cub=max(csy.x,csy.y)/min(cua.x,cua.y);let _dip=b_ep(cub);let cud=mix(mix(csz,((cta.xyz+(3f*ctb.xyz))+(5f*ctc.xyz))/vec3(9f),ctb.w),((cta.xyz+(2f*(ctb.xyz+ctc.xyz)))+csz)/vec3(6f),cto);let cue=mix(1f-(.5185185f*ctb.w),.5f,cto);if(_dip<=0f){return Bcot(mix(csz,cud,ctt),(1f-cue)*_dio,vec2(0f),0f,_dio,cts);}
let cuf=fract(ctc.w*vec3f(1f,7f,13f));let cug=vec3f(csu,csv)+cuf;let _drl=b_cqu(cug,vec2f(9f,5.5f-(2.5f*ctx)),csy);let _drm=b_cqu(cug,vec2f(17f,12f),csy);let cuj=vec3f((csu/vec2(ctv))+cuf.xy,cug.z)/ctz.xxy;let cuk=min(cua.x,cua.y);let cul=vec2f(-(csu.y),csu.x)/vec2(csw);let _drn=b_cqu(cuj,vec2f(1.6f,1.2f),csy/cua);let _dro=b_cqu(cuj,vec2f(4.3f,3.1f),csy/cua);let cuo=mix(vec2f(1f,.21f),vec2f(.22f,1f),cty);let cup=cua.x/cua.y;let _drp=b_cqu(cuj,mix(vec2f(2.6f,2.6f/cup),10f*cuo,cto),csy/cua);let cur=cto*_drp;let _drq=b_cqu(cug,285f*cuo,csy);let cus=cto*_drq;let _drr=b_cqu(cug,vec2f(560f,29f),csy);let cut=cto*_drr;let _drs=b_cqu(cug,mix(vec2(3.7f/cua.x),vec2f(174f,144f),cto),csy);let cuv=cto*_drs;let cuw=(.62f*(1f-cto))*vec2f(_drp,cup*_drs);let cux=smoothstep(-.19f,.19f,cus+(.45f*cut))-.5f;let cuy=((.22f*cur)+(.065f*cux))+(.09f*cus);let cuz=((.075f*cuv)+(.085f*cut))*(1f-(.6f*ctx));let cva=(((.55f*_drn)+(.24f*_dro))+(mix(.35f,1f,cty)*cuy))+cuz;let cvb=(((.39f*_dro)-(.36f*_drn))+(mix(1f,.29f,cty)*cuy))-cuz;let cvc=cty*((.83f*_drm)+(.44f*_dro));let cvd=cuj+vec3f(cul*(cva+cuw.x),(cvb+cvc)+cuw.y);let _drt=b_xv(cvd,vec3(1f),true);let cvf=(((.33f*_drn)+(.2f*_dro))+(.095f*cur))+(.06f*cut);let cvg=(_drl+(.42f*_drm))+(.16f*_dro);loop{let _diz=cwk;if(_diz<2i){}else{break;}
{let _dja=cwk;let cvh=floor((cvd+_drt.aj)+(f32(1i-_dja)*_drt.ak));let _djc=b_wt(cvh);let _djd=b_ww(_djc);let cvj=smoothstep(-.14f,.04f,cvg+(.22f*(.5f-_djd)));let _djb=cwk;let _djf=b_cst(cvh,ctb.w);cwi[_djb]=mix(_djf,mix(1f,saturate(_djd+cvf),cvj),cto);let _dje=cwk;let _djg=cwk;let _dru=cwi[_djg];let _drv=b_cri(_dru,cta.xyz,ctb.xyz,ctc.xyz,csz);cwj[_dje]=_drv;}
continuing{let _djh=cwk;cwk=_djh+1i;}
}
let cvk=length(_drt.ak)/max(length(_drt.ak/cua.xxy),.00001f);let cvl=_drt.ag*cvk;let cvm=max(csy.x,csy.y);let cvn=max(.014f*cuk,cvm*1.08f);let cvo=.5f+(.5f*smoothstep(0f,cvn,cvl));let _djk=cwi.y;let _djl=cwi.x;let cvp=mix(cue,mix(_djk,_djl,cvo),_dip);let _djm=cwi.x;let _djn=cwi.y;let cvq=_djm-_djn;let cvr=smoothstep(0f,.29f,abs(cvq));let cvs=smoothstep(-.27f,.25f,(_dro+(.58f*cur))+(.36f*cuv));let cvt=clamp(.21f*cuk,.0033f,.011f)*mix(.32f,1.15f,cvs);let cvu=cvl/max(cvt,cvm);let _drw=b_ep((.58f*cvm)/cvt);let cvv=_dip*_drw;let cvw=(((ctd.z*cvv)*cvr)*mix(.12f,1f,cvs))*((2f*cvo)-1f);let cvx=(1f-smoothstep(.16f,1f,cvu))*select(0f,cvw,cvq>0f);let cvy=(1f-smoothstep(.1f,1.28f,cvu))*select(0f,cvw,cvq<0f);let cvz=vec2f(dot(_drt.ak.xy,cul),_drt.ak.z)/cua;let cwa=cvz/vec2(max(length(cvz),.00001f));let cwb=mix(1.42f,-.94f,smoothstep(.18f,.56f,cvu));let cwc=smoothstep(.2f,.55f,-(cut)-(.28f*cur));let cwd=((((1f+(.4f*cut))+(.12f*cur))+(.15f*_dro))+(.18f*cuv))-(.47f*cwc);let _djp=cwj[1];let _djq=cwj[0];let cwe=mix(_djp,_djq,cvo)*cwd;let cwf=mix(cwe,vec3f(.86f,.75f,.58f)*cwd,.28f*cvx);let cwg=mix(cud,cwf,_dip);let cwh=(_dio*(1f-cvp))*(1f-(.85f*cvx));return Bcot(mix(csz,saturate(cwg),ctt),cwh,((cwa*cwb)*_dio)*cvx,(.86f*_dio)*cvy,_dio,cts);`,
[582,628],
[646,647],
`let _djr=b_yh();let _djs=b_u.cou[1].w;let _djt=b_u.ba.w;let _dju=b_cpx(zw*_djr,_djs,_djt);zy=_dju;`,
[647,650],
`fn b_zn(zj:f32,zk:f32)->f32{let _djv=b_zz(zk);b_bark_shuts=_djv;let _bpw=b_u.an.x;`,
[629,646],
`fn b_cxb(cwm:f32,cwn:f32,cwo:f32,cwp:f32)->vec2f{var cxa:bool;if!(cwo<=0f){cxa=cwo>=1f;}else{cxa=true;}
let _djw=cxa;if _djw{return vec2f(mix(cwm,cwn,cwo),cwo);}
let cwu=6.2831855f*cwp;let cwv=((.55f*sin(3f*cwu))+(.33f*sin((7f*cwu)+1.3f)))+(.12f*sin((16f*cwu)+4.1f));let cww=cwo+(((1.1f*cwv)*cwo)*(1f-cwo));let cwx=max(cwm,cww*cww);let cwy=max(cwn,(1f-cww)*(1f-cww));let cwz=smoothstep(-.05f,.05f,cwx-cwy);let _djx=b_bark_shuts;return mix(vec2f(mix(cwm,cwn,cwo),cwo),vec2f(mix(cwx,cwy,cwz),cwz),_djx);}
fn b_aai(aaa:f32,aab:f32,aac:f32,aad:f32)->vec2f{let _djy=b_bark_shuts;if(_djy>0f){let _djz=b_cxb(aaa,aab,aac,aad);return _djz;}
return vec2f(mix(aaa,aab,aac),aac);`,
[651,902],
`if true{let _bsy=b_u.az.z;`,
[903,1180],
`let _dka=b_bark_shuts;let aqu=(((((1f-smoothstep(1.4f,2.35f,aqt))*(1f-smoothstep(.0007f,.0016f,apl)))*smoothstep(.18f,.55f,aqk))*app)*apz)*(1f-_dka);`,
[1181,1359],
`if true{ayc=axh.z<=0f;`,
[1360,1372],
`fn b_cxh(cxc:Bcot,cxd:f32)->Bcot{let cxg=1f-cxd;return Bcot(cxc.con,cxc.coo*cxg,cxc.cop*cxg,cxc.coq,cxc.cor*cxg,cxc.cos);`,
[1656,1666],
`fn b_cxv(cxi:Bch,cxj:vec2f,cxk:vec3f,cxl:vec3f,cxm:vec2f)->vec3f{let cxs=vec2f(-(cxj.y),cxj.x);let cxt=vec2f(dot(cxs,cxi.cb),cxi.bz.x);let cxu=vec2f(dot(cxs,cxi.cc),cxi.ca.x);let _dkb=b_bez(cxl,cxk,cxi.bx,cxi.by,dot(cxm,cxt),dot(cxm,cxu));return _dkb;}
fn b_cyf(cxw:vec2f)->vec2f{var cye:vec4<u32>;let cxy=vec2<i32>(floor(cxw));let cxz=fract(cxw);let cya=(cxz*cxz)*(vec2(3f)-(2f*cxz));let cyb=bitcast<vec4<u32>>(vec4(cxy.x)+vec4<i32>(0i,1i,0i,1i));let cyc=bitcast<vec4<u32>>(vec4(cxy.y)+vec4<i32>(0i,0i,1i,1i));cye=((cyb*2654435769u)+(cyc*2246822507u))+vec4(1757159915u);let _dkc=cye;let _dkd=cye;cye=(_dkc^(_dkd>>vec4(16u)))*2146121005u;let _dke=cye;let _dkf=cye;cye=(_dke^(_dkf>>vec4(15u)))*2221713035u;let _dkg=cye;let _dkh=cye;cye=_dkg^(_dkh>>vec4(16u));let cyd=vec4f((1f-cya.x)*(1f-cya.y),cya.x*(1f-cya.y),(1f-cya.x)*cya.y,cya.x*cya.y);let _dki=cye;let _dkj=cye;return(vec2f(dot(vec4f(_dki&vec4(4095u)),cyd),dot(vec4f(_dkj>>vec4(20u)),cyd))/vec2(4096f))-vec2(.5f);}
fn b_cyq(cyg:vec3f,cyh:vec2f,cyi:vec2f,cyj:vec2f)->vec2f{let _dkk=b_ep(max(cyj.x*cyh.x,cyj.y*cyh.y));if(_dkk<=0f){return vec2(0f);}
let cyp=cyg*cyh.xxy;let _dkl=b_cyf(cyp.xz);let _dkm=b_cyf(-(cyp.yz));return(1.4f*_dkk)*((cyi.x*_dkl)+(cyi.y*_dkm));}
fn b_dac(cyr:f32,cys:vec2f,cyt:vec3f,cyu:vec2f,cyv:vec2f,cyw:vec2f,cyx:f32)->Bcpe{var czz:Bcpe=Bcpe(vec2(0f),0f,0f,1f,0f);var daa:f32;var dab:i32=0i;let czf=max(cyv.x,cyv.y);let czg=length(cys);let czh=max(czg,60f);let czi=cys/vec2(czh);let czj=max(floor(cyr)-2f,0f);let czk=max(.0011f,2f*czf);daa=czj;if(czj>0f){czz.cpc=0f;}
czz.cpa=smoothstep(3f,7f,cyr)*(1f-smoothstep(100f,500f,czg));loop{let _dkn=dab;if(_dkn<5i){}else{break;}
{let _dko=dab;let czl=czj+f32(_dko);if((cyr-czl)<-1.9f){break;}
let czm=cyt+((czl+cyx)*vec3f(1.31f,2.17f,.73f));let _drx=b_cyq(czm,vec2f(48f,9f),cyu,cyv);let _dry=b_cyq(czm,vec2f(150f,38f),cyu,cyv);let czn=(1.9f*_drx.x)+dot(_dry,vec2f(1f,.45f));let czo=select(1f,.35f,czl==0f)*smoothstep(0f,160f,czg);let czp=(((cyr-czl)-.5f)-(czo*czn))/length(vec2f(czh,150f*czo));let czq=saturate((czp/czf)+.5f);if(czp>0f){let _dks=daa;daa=max(_dks,czl+1f);}
if(czl==0f){czz.cpc=1f-czq;}
if(czp<=0f){let czr=saturate(-(czp)/czk);let _dkt=czz.coz;czz.coz=_dkt-((((czi*b_cpo)*1.5f)*(1f-(czr*czr)))/vec2(czk));}else{let czs=max(-.002f*dot(cyw,czi),.0006f);let czt=max(czs,2.2f*czf);let czu=saturate(czp/czt);let _dku=czz.cpa;czz.cpa=max(_dku,((1f-(czu*czu))*czs)/czt);}
}
continuing{let _dkp=dab;dab=_dkp+1i;}
}
let _dkv=daa;let czv=cyt+((_dkv+cyx)*vec3f(1.31f,2.17f,.73f));let _dkw=daa;czz.cpd=_dkw;let _dkx=czz.cpc;let czw=(1f-_dkx)*smoothstep(0f,250f,czg);let _drz=b_cyq(czv,vec2f(420f,60f),cyu,cyv);let _dsa=b_cyq(czv,vec2f(170f,26f),cyu,cyv);let _dla=czz.coz;czz.coz=_dla+(czw*vec2f((.75f*_drz.x)+(.45f*_dsa.x),.3f*_drz.y));let _dlb=daa;let _dsb=b_wt(vec3f(_dlb,cyx*4096f,3f));let _dsc=b_cyq(czv,vec2f(30f,7f),cyu,cyv);czz.cpb=((1.2f*(_dsb.x-.5f))+(1.6f*_dsc.x))+((.8f*czw)*_drz.x);let _dle=czz;return _dle;}
fn b_dag(dad:vec2f)->vec2f{let daf=((dad*dad)*dad)*dad;return daf/vec2(daf.x+daf.y);}
fn b_dap(dah:vec3f,dai:vec2f,daj:vec2f)->vec2f{let _dlf=b_ep(max(daj.x*dai.x,daj.y*dai.y));if(_dlf<=0f){return vec2(0f);}
let dao=dah*dai.xxy;let _dlg=b_cyf(dao.xz);let _dlh=b_cyf(-(dao.yz));return(.72f*_dlf)*(_dlg+_dlh);}
fn b_dax(daq:vec2f)->vec3f{let _dli=b_cqe(daq);let dat=fract(daq);let dau=(dat*dat)*(vec2(3f)-(2f*dat));let dav=(6f*dat)*(vec2(1f)-dat);let daw=mix(_dli.xz,_dli.yw,dau.x);return vec3f(mix(daw.x,daw.y,dau.y)-.5f,dav.x*mix(_dli.y-_dli.x,_dli.w-_dli.z,dau.y),dav.y*(daw.y-daw.x));}
fn b_dbk(day:vec3f,daz:vec2f,dba:vec2f,dbb:vec2f)->vec3f{let _dsd=b_ep(max(dbb.x*560f,dbb.y*470f));if(_dsd<=0f){return vec3(0f);}
let dbh=day*vec3f(560f,560f,470f);let _dlk=b_dax(dbh.xz);let dbi=daz.x*_dlk;let _dll=b_dax(-(dbh.yz));let dbj=daz.y*_dll;return _dsd*vec3f(.55f*(dbi.x+dbj.x),vec2f(.2352f,.1974f)*vec2f((dba.x*dbi.y)-(dba.y*dbj.y),dbi.z-dbj.z));}
fn b_dbv(dbl:vec3f,dbm:f32,dbn:f32,dbo:f32)->f32{let _dse=b_cqu(dbl,vec2f(8f,5f),vec2(0f));let _dsf=b_cqu(dbl,vec2f(19f,13f),vec2(0f));let dbt=_dse+(.4f*_dsf);let dbu=mix(.35f,.02f,smoothstep(.1f,.8f,dbo));return smoothstep(dbu,dbu+.24f,(dbt+(.4f*(.5f-dbm)))+(.12f*dbn));}
fn b_ddz(dbw:vec3f,dbx:vec2f,dby:vec2f,dbz:vec3f,dca:array<vec4f,4>)->Bcpj{var ddp:f32=-1f;var ddq:vec2f=vec2(.5f);var ddr:vec3f;var dds:Bcpj;var ddt:f32=0f;var ddu:vec3f=vec3(0f);var ddv:vec4f=vec4(-1f);var ddw:vec4f;var ddx:i32=0i;var ddy:f32=0f;let dcg=dca[1].w;let dch=dca[3].x;let dci=dch*vec3f(1f,1f,1f+(.5f*dca[3].y));let dcj=max(dby.x,dby.y);let _dsg=b_ep(dcj/(.25f*dch));ddr=dbw;dds=Bcpj(dbz,vec2(0f),0f,0f);if(_dsg>0f){let dcl=dby/vec2(dch);let dcm=dbw/dci;let _dsh=b_dap(dcm,vec2(1.7f),dcl);let _dsi=b_dap(dcm,vec2(3.4f),dcl);let _dsj=b_dap(dcm,vec2(7f),dcl);let dco=((.8f*_dsh)+(.2f*_dsi))+(.07f*_dsj);let dcp=dcm+vec3f(dbx*dco.x,dco.y);let dcq=vec3<i32>(floor(dcp));let dcr=max(.0055f,dcj)/dch;ddw=vec4(dcr);ddr=dcp;loop{let _dls=ddx;if(_dls<27i){}else{break;}
{let _dlt=ddx;let _dlu=ddx;let _dlv=ddx;let dcs=vec3f((dcq+vec3<i32>(_dlt%3i,(_dlu/3i)%3i,_dlv/9i))-vec3(1i));let _dlx=b_wt(dcs);let _dly=b_ww(_dlx);if(_dly<dcg){continue;}
let _dsk=b_wt(dcs+vec3f(101f,57f,211f));let dcw=dcs+vec3f(_dlx,_dsk.x);let dcx=mix(.45f,.98f,_dsk.y);let dcy=dcp-dcw;let dcz=length(dcy);if(dcz>=(dcx+dcr)){continue;}
if(dcz>=dcx){let _dma=ddv;ddv=vec4f(_dly,_dma.xyz);let _dmb=ddw;ddw=vec4f(dcz-dcx,_dmb.xyz);}else{let _dmc=ddp;if(_dly>_dmc){ddp=_dly;ddt=dcx-dcz;ddu=dcy/vec3(max(dcz,.0001f));ddq=_dlx;ddr=dcw;}
}
}
continuing{let _dlw=ddx;ddx=_dlw+1i;}
}
let _dmd=ddr;ddr=_dmd*dci;let _dme=ddw;let _dmf=ddv;let _dmg=ddp;let dda=select(vec4(dcr),_dme,_dmf>vec4(_dmg));let ddb=min(min(dda.x,dda.y),min(dda.z,dda.w));let _dsl=b_dap(dcm,vec2(1.1f),dcl);let ddd=smoothstep(-.3f,.22f,_dsl.x);let _dmi=ddp;let dde=select(0f,1f,_dmi>=0f);let ddf=max(.0014f,2f*dcj);let _dmj=ddt;let ddg=saturate((_dmj*dch)/ddf);let _dmk=ddu;let _dml=ddu.z;let ddh=vec2f(dot(_dmk.xy,dbx),_dml);dds.cph=((.85f*mix(.18f,1f,ddd))*pow(1f-(ddb/dcr),1.6f))*min(1f,.0055f/dcj);let _dmm=b_dag(dbx);let _dmn=b_dbk(dbw,_dmm,dbx,dby);let _dmo=ddq;let _dmp=ddq.y;dds.cpg=_dmn.yz+(dde*((.22f*(_dmo-vec2(.5f)))-(((((ddh*ddd)*mix(.5f,1.3f,_dmp))*b_cpo)*(1f-(ddg*ddg)))/vec2(ddf))));let _dsm=b_cyq(dbw+vec3(.035f*_dsh.y),vec2f(38f,11f),_dmm,dby);let ddk=_dsm.x;let _dsn=b_ep(dcj*900f);let ddl=(smoothstep(.05f,.25f,_dsh.x)*_dsn)*(1f-smoothstep(0f,.035f,abs(ddk)));let _dms=ddq.y;let _dso=b_cyq(dbw,vec2f(75f,48f),_dmm,dby);dds.cpi=(((1.5f*(_dms-.5f))+(1.7f*_dso.x))+_dmn.x)-(1.8f*ddl);}
let ddm=1f-dcg;if(_dsg>0f){let _dmu=ddp;let _dmv=ddp;let ddn=select(0f,saturate((_dmu-dcg)/max(ddm,.0001f)),_dmv>=0f);let _dmw=ddy;let _dmx=ddr;let _dmy=ddq.x;let _dsp=b_dbv(_dmx,ddn,_dmy-.5f,dcg);ddy=_dmw+(_dsg*((.34f*(1f-ddn))+(.72f*_dsp)));}
if(_dsg<1f){let ddo=b_cpp*(1f-(dcg*dcg));let _dna=ddy;let _dsq=b_dbv(dbw,ddo,0f,dcg);ddy=_dna+((1f-_dsg)*((.34f*(1f-ddo))+(.72f*_dsq)));}
let _dnc=ddy;let _dsr=b_cri(saturate(1f-_dnc),dca[0].xyz,dca[1].xyz,dca[2].xyz,dbz);dds.cpf=_dsr;let _dne=dds.cpg;dds.cpg=_dne*_dsg;let _dnf=dds.cpi;dds.cpi=_dnf*_dsg;let _dng=dds.cph;dds.cph=mix(b_cpq*ddm,_dng,_dsg);let _dnh=dds;return _dnh;}
fn b_dgn(dea:Bcm,deb:vec3f,dec:f32,ded:vec4f,dee:vec2f,def:i32,deg:Bch,deh:vec3f,dei:vec3f,dej:vec3f,dek:vec3f,del:vec2f,dem:f32,den:vec3f,deo:vec3f,dep:array<vec4f,4>)->Bcoy{var dgh:Bcpe;var dgi:bool;var dgj:vec2f=vec2(0f);var dgk:i32=0i;var dgl:Bcpj;var dgm:Bcoy;let dfg=normalize(deb.yz);let dfh=dfg*dec;let dfi=vec2f(-(dfg.y),dfg.x);let dfj=vec3f(dfh,deb.x)+fract(dep[2].w*vec3f(1f,7f,13f));let _dni=b_ez(dfg);let _dss=textureDimensions(bark_atlas_a,0i);let dfl=f32(_dss.x);let dfm=log2(max(1f,max(del.x/dee.x,del.y/dee.y)*dfl));let _dnj=b_aau(ded,_dni,def,dfm);let dfo=saturate(dem/b_cpk);let dfp=((dfo*b_cpl)*(.05f-_dnj))-(1.1f*(1f-dfo));dgh=Bcpe(vec2(0f),(b_cpm*smoothstep(0f,2f,dfp))*mix(.8f,1.2f,smoothstep(3f,7f,dfp)),0f,1f-smoothstep(0f,1f,dfp),max(dfp,0f));let _dst=b_ep(max(del.x,del.y)/.007f);if(dfp>-.35f){dgi=_dst>0f;}else{dgi=false;}
let _dnl=dgi;if _dnl{loop{let _dnm=dgk;if(_dnm<4i){}else{break;}
{let _dnn=dgk;let _dno=dgk;let _dnp=dgk;let dfs=vec2f(f32(_dnn&1i),f32((_dno+1i)&1i))*f32(1i-(_dnp&2i));let dft=ded+(.0015f*vec4f((dfi.x*dfs.x)/dee.x,dfs.y/dee.y,(dfi.y*dfs.x)/dee.x,dfs.y/dee.y));let _dnr=dgj;let _dns=b_aau(dft,_dni,def,dfm);dgj=_dnr-((((dfs*_dns)*dfo)*b_cpl)/vec2(2f*.0015f));}
continuing{let _dnq=dgk;dgk=_dnq+1i;}
}
let dfu=normalize(vec3f(0f,1f,0f)-(deh*deh.y));let dfv=cross(dfu,deh);let dfw=sign((dot(deg.bx,dfv)*dot(dfi,deg.cb))+(dot(deg.by,dfv)*dot(dfi,deg.cc)));let dfx=vec2f(dfw*dot(dek,dfv),dot(dek,dfu))/vec2(max(dot(dek,deh),.15f));let dfy=vec2f(dfw*dot(dej,dfv),dot(dej,dfu))/vec2(max(dot(dej,deh),.15f*length(dej)));let _dnt=dgj;let dfz=clamp(1f+((dot(_dnt,dfy)*dem)/(dfo*b_cpl)),.25f,2f);let _dnu=dgj;let _dnv=dgj;let dga=del/mix(vec2(1f),vec2(dfz),abs(_dnu)/vec2(max(length(_dnv),1f)));let _dnw=dgj;let _dnx=b_ep(b_cpn*dot(abs(_dnw),dga));let dgb=_dst*_dnx;if(dgb>0f){let _dny=dgj;let _dnz=b_dag(dfi);let _dsu=b_dac(dfp,_dny,vec3f(dfh,deb.x),_dnz,dga,dfx,dep[2].w);let _dob=dgh.cpa;let _doc=dgh.cpc;let _dod=dgh.cpd;dgh=Bcpe(dgb*_dsu.coz,mix(_dob,_dsu.cpa,dgb),dgb*_dsu.cpb,mix(_doc,_dsu.cpc,dgb),mix(_dod,_dsu.cpd,dgb));}
}
dgl=Bcpj(deo,vec2(0f),0f,0f);let _doe=dgh.cpc;if(_doe>0f){let _dof=b_ddz(dfj,dfi,del,deo,dep);dgl=_dof;}
let _dog=dgl.cpf;let dgd=saturate((_dog+den)-deo);dgm=Bcoy(dea,den,0f);let _doh=dgh.cpc;dgm.cov.ci=normalize(mix(dea.ci,deh,mix(.55f,.85f,_doh)));let _doi=dgm.cov.ci;let _doj=dgh.cpc;let _dok=dgl.cpg;let _dol=dgh.coz;let _dom=b_cxv(deg,dfh,dei,_doi,(_doj*_dok)+_dol);dgm.cov.ci=_dom;let _don=dgm.cov.cl.z;dgm.cov.cl.z=_don*.25f;let _doo=dgh.cpd;let dge=saturate(_doo/5f);let dgf=mix(den,vec3(dot(den,vec3f(.2126f,.7152f,.0722f))),.12f+(.38f*dge))*mix(1f,.74f,dge);let dgg=mix(1f,.45f,smoothstep(5.5f,10.3f,dfp));let _dop=dgh.cpb;let _doq=dgl.cpi;let _dor=dgh.cpc;dgm.cow=mix((dgf*dgg)*(1f+(.3f*_dop)),dgd*(1f+(.27f*_doq)),_dor);let _dos=dgh.cpc;let _dot=dgl.cph;let _dou=dgh.cpa;dgm.cox=max((.8f*_dos)*_dot,.62f*_dou);let _dov=dgm;return _dov;}
fn b_dgu(dgo:Bcm,dgp:Bcm,dgq:f32)->Bcm{if(dgq>=1f){return dgp;}
return Bcm(normalize(mix(dgo.ci,dgp.ci,dgq)),dgo.cj,dgo.ck,mix(dgo.cl,dgp.cl,dgq));}
fn b_dhb(dgv:Bcot,dgw:Bcoy,dgx:f32)->Bcot{return Bcot(mix(dgv.con,dgw.cow,dgx),dgv.coo,dgv.cop,mix(dgv.coq,dgw.cox,dgx),mix(dgv.cor,1f,dgx),mix(dgv.cos,1f,dgx));`,
[1371,1405],
`var dhh:Bcot;var bdr:bool;var bdp:f32=0f;var dhi:vec3f=vec3f(.5f,0f,0f);var bds:bool;`,
[1406,1407],
`var dhj:bool;var dhk:bool;var dhl:bool;`,
[1409,1444],
`let _dow=b_u.aw.x;let _dsv=b_u.cou;let _dsw=b_csm(baw,_dow,_dsv);`,
[1444,1445],
`let bbk=max(_dsw,_cao);`,
[1445,1453],
`let bbo=bbk*_cnm;`,
[1454,1473],
`if b_dv{bdk=bbk>0f;`,
[1474,1513],
`let _dsx=b_arm(ban.bt,_cby,baw,bao,bav,bbk*_cbz,mix(.32f,_cnk,bbk),i32(_cca),_ccb.xy,ban.bs,mix(1f,bbs,bbk),_cnl,bbo,_ccc,_ccd);bdn=_dsx;if(bbk<1f){let _ccf=bdn;`,
[1516,1521],
`if(bbk<=0f){let _cck=bdo;`,
[1522,1530],
`let _doz=b_u.cou[1].w;if(_doz>0f){bdr=_cnn<1f;`,
[1544,1547],
`if _ccz{let dhc=b_u.cou;let _dpa=b_u.aw.x;let _dpb=b_cwl(bay,ban.bt.x,baw,_dpa,bap,bbj,dhc[0],dhc[1],dhc[2],dhc[3]);dhh=_dpb;}
let _dpc=b_u.cou[1].w;bdp=_dpc;`,
[1530,1537],
`let _dsy=dhh.cos;if!(max(_dsy,_cnn)<1f){let _cdz=b_u.ao.x;bds=_cdz!=0f;}else{bds=true;}
let _cdb=bds;if _cdb{let _cct=bdj.x;`,
[1538,1542],
`dhi=_cnt;}
let dhd=dhi;`,
[1542,1543],
`dhj=_ccy>0f;}else{dhj=false;}
let _dpe=dhj;if _dpe{let _cda=b_u.az.y;dhk=_cda>0f;}else{dhk=false;}
let _dpf=dhk;if _dpf{let _cdc=b_u.az.z;`,
[1553,1561],
`let _dpg=dhh;let _dsz=b_cxh(_dpg,_cnn);dhh=_dsz;let _dpi=dhh.cor;if(_dpi>0f){let _dpj=dhh.coo;let _dpk=b_crl(_dpj);let _cen=bdn.ci;bdn.ci=normalize(mix(bav,_cen,_dpk));let _dpl=bdn.ci;let _dpm=dhh.cop;let _dpn=b_cxv(bao,bay,ban.bs,_dpl,_dpm);bdn.ci=_dpn;`,
[1603,1604],
`let _dpo=dhh.cor;let _dpp=b_crs(_cei,_dpk,_dpo);bdn.cl.z=_dpp;let _cdk=bdn.cj;bdn.cj=_cdk*_dpk;let _cee=bdn.ck;bdn.ck=mix(1f,_cee,_dpk);let _dpq=bdq;bdq=_dpq*_dpk;let _cfi=bdi.dc;bdi.dc=mix(1f,_cfi,_dpk);}
if(_cnn>0f){let _cev=bdn;let _cfj=bdi.db;`,
[1635,1636],
`let _dpr=b_u.bc.y;let _dps=b_he(_cfc,_dpr);let _dpt=b_u.bi.x;let _dpu=b_u.bg;let _cdp=b_u.bh;let _dpv=b_u.am;let _dpw=b_u.av;let _dpx=b_u.aw.x;if!(_dpx>0f){let _dpy=b_u.aw.z;dhl=_dpy>0f;}else{dhl=true;}
let _dpz=dhl;let _dta=b_u.cou;let _dtb=b_dgn(_cev,ban.bt,baw,_cfj,_dps,i32(_dpt),bao,bav,ban.bs,_dpu.xyz-ban.bs,_cdp.xyz,bap,bbo,bbj,select(_dpv.xyz,_dpw.xyz,_dpz),_dta);let _cff=bdn;let _dtc=b_dgu(_cff,_dtb.cov,_cnn);bdn=_dtc;let _dqc=dhh;let _dtd=b_dhb(_dqc,_dtb,_cnn);dhh=_dtd;}
let _cdi=bdq.x;let _dte=b_ayk(bbj,vec3f(bci,_cdi,dhd.y));bdt=_dte;let _dqf=dhh.cor;if(_dqf>0f){let _dqg=dhh.con;let _dqh=bdq.x;let _dtf=b_ayk(_dqg,vec3f(bci,_dqh,0f));let _cdm=bdt;let _dtg=dhh.cos;bdt=mix(_cdm,_dtf,_dtg);}
let _cdl=bdn.cj;let bcj=max(_cdl,0f);let _cea=bdn.cj;let bck=max(-(_cea),0f);let _cdn=bdt;let bcl=dot(_cdn,vec3f(.2126f,.7152f,.0722f));let _cdr=bdt;`,
[1571,1572],
`let bcm=(vec3(bcl)-_cdr)+_cnv.xyz;let _cdq=b_u.bh;let bcn=smoothstep(-.45f,.65f,-(dot(bav,_cdq.xyz)));let _dqk=b_u.bh;let bco=saturate(.5f-(.5f*dot(bav,_dqk.xyz)));`,
[1577,1578],
`let _dql=bdt;`,
[1579,1586],
`let bcq=((_dql+((_cds.xyz*_cdt)*bck))+(((_cdu.xyz*_cdv)+(bcm*_cnw))*bcj))+((_cdx.xyz*_cdy)*bcp);let _dqm=b_u.ao.x;bdu=_dqm*((2f*dhd.x)-1f);let _cec=bdu;let _dqn=dhh.coo;let _dqo=b_crl(_dqn);bdu=_cec*_dqo;let _dqp=bdn.cj;let bcr=smoothstep(-.18f,.14f,_dqp);`,
[1591,1592],
`bdv=dhd.z;let _ceb=bdv;let _dth=dhh.cos;bdv=_ceb*(1f-_dth);let _ces=bdv;let _dqr=bdu;let bct=vec3(1f+((.1f*bbm)*_ces))+(((_dqr*mix(.28f,.62f,bcr))*mix(1f,.45f,bcs))*vec3f(.32f,.27f,.19f));`,
[1596,1598],
`let _ceo=bdn.ck;`,
[1599,1601],
`let _dqs=b_azp(bbp,baw,bav,_ced,bck,_ceo,bbq,_cef,bci,ban.bv.x,bay,ban.bt.x,bap,_ceg);let bcw=_dqs.ad;let _dqt=bdn.cl.z;`,
[1604,1607],
`let bcx=(1f+_dqt)+(((.6f*_cej)*smoothstep(0f,.02f,_cek))*_cel);let _cem=bdg;let bcy=saturate((((bcq*bct)*_cem)*bcx)*_dqs.aa)*(1f-(.28f*bcw));let bcz=mix(bcy,_dqs.ab,_dqs.ac);if(_dqs.ac>.001f){let bda=normalize(bav+vec3f(0f,.48f,0f));let _dqu=bdn.ci;bdn.ci=normalize(mix(_dqu,bda,.52f*_dqs.ac));`,
[1614,1616],
`let _dqv=bdn.ck;`,
[1617,1618],
`bdw=_dqv*(1f-(_cep*bdb));`,
[1619,1621],
`let _dqw=bdv;let bdc=((.018f*_ceq)*_cer)*_dqw;`,
[1623,1626],
`let _dqx=bdn;`,
[1627,1629],
`let _dti=b_bae(_dqx,_cew,_cex,_cnj,_cni,bci,bcw);bdx=_dti;let _cez=bdx;bdx=mix(_cez,.95f,.85f*_dqs.ac);let _dqz=dhh.cor;if(_dqz>0f){let _cfg=bdx;let _dra=dhh.coo;bdx=saturate(_cfg-(.19f*_dra));let _cfh=bdw;let _drb=dhh.coq;bdw=_cfh*(1f-_drb);}
`,
[1633,1635],
[1637,1638],
`let _drc=b_ff(_cfb,_cfe);let _drd=b_u.an.x;let bde=(_drc*smoothstep(.015f,.032f,_drd))*(1f-smoothstep(.08f,.35f,bbs));let _dre=bdn;let _drf=bdx;let _drg=bdw;let _drh=bdi.dc;let _dri=bdi.db;`,
[1644,1645],
`let bdf=Bcz(_dre,bcz,_drf,bci,_drg,bdd,_drh,bde,_dri,_cfk,abs(bao.ce)+abs(bao.cf),_dqs.ac);if(bbk<1f){let _cfl=bdo;let _drj=b_bam(_cfl,bdf,bbk);return _drj;`,
[1649,1657],
[1666,1799],
`fn tree_bark(biq:vec3f,bir:vec4f,bis:vec3f,bit:vec3f,biu:vec3f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f,biz:mat4x4f,dhm:mat4x4f)->mat4x4f{var bjy:vec3f;`,
[1800,1803],
`let dho=array<vec4f,4>(dhm[0],dhm[1],dhm[2],dhm[3]);b_u=Bbq(biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],biz[0],biz[1],biz[2],biz[3],vec4f(bit,1f),vec4f(biu,0f),vec4(0u),bjk,bjk,bjk,bjk,bjk,bjk,bjk,dho);`,
[1804,1866]];
