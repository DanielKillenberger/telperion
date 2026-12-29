/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const MARKS: readonly (string | [number, number])[] = [[0,12],
`struct Bcot{vec3 con;float coo;vec2 cop;float coq;float cor;float cos_;`,
[11,42],
`vec4 cou[4];`,
[42,88],
`struct Bcoy{Bcm cov;vec3 cow;float cox;};struct Bcpe{vec2 coz;float cpa;float cpb;float cpc;float cpd;};struct Bcpj{vec3 cpf;vec2 cpg;float cph;float cpi;`,
[87,99],
`const bool b_dv=true;`,
[100,102],
`const float b_cpk=.036;const float b_cpl=22.0;const float b_cpm=.75;const float b_cpn=3.0;const float b_cpo=.002;const float b_cpp=.453;const float b_cpq=.11;float b_bark_shuts=.0;Bbq b_u=Bbq(vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),uvec4(0u),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4[4](vec4(.0),vec4(.0),vec4(.0),vec4(.0)));`,
[103,140],
`float _dhp=b_bark_shuts;if(_dhp>.0){float _dhq=b_bark_shuts;return mix(ey,clamp(((ew.x*ew.x)-.27)/.46,.0,1.0),_dhq);}
`,
[140,449],
`float b_cpx(float cpr,float cps,float cpt){float _dhr=b_tw(cpr);return(_dhr*smoothstep(.0,.1,cps))*(1.0-smoothstep(.0,.08,cpt));`,
[448,453],
`float _dhs=b_bark_shuts;float _dht=ud;ud=_bnj-(_dhs*(1.0-_dht));float _dhu=ud;return(_dhu*smoothstep(.025,.065,tx))*smoothstep(.005,.01,ty);`,
[454,491],
`vec4 b_cqe(vec2 cpy){uvec4 cqd=uvec4(0u);ivec2 cqa=ivec2(floor(cpy));uvec4 cqb=uvec4(ivec4(cqa.x)+ivec4(0,1,0,1));uvec4 cqc=uvec4(ivec4(cqa.y)+ivec4(0,0,1,1));cqd=((cqb*2654435769u)+(cqc*2246822507u))+uvec4(1757159915u);uvec4 _dhv=cqd;uvec4 _dhw=cqd;cqd=(_dhv^(_dhw>>uvec4(16u)))*2146121005u;uvec4 _dhx=cqd;uvec4 _dhy=cqd;cqd=(_dhx^(_dhy>>uvec4(15u)))*2221713035u;uvec4 _dhz=cqd;uvec4 _dia=cqd;cqd=_dhz^(_dia>>uvec4(16u));uvec4 _dib=cqd;return vec4(_dib&uvec4(4095u))/vec4(4096.0);}
float b_cql(vec2 cqf){vec4 _dic=b_cqe(cqf);vec2 cqi=fract(cqf);vec2 cqj=(cqi*cqi)*(vec2(3.0)-(2.0*cqi));vec2 cqk=mix(_dic.xz,_dic.yw,cqj.x);return mix(cqk.x,cqk.y,cqj.y)-.5;}
float b_cqu(vec3 cqm,vec2 cqn,vec2 cqo){float _did=b_ep(max(cqo.x*cqn.x,cqo.y*cqn.y));if(_did<=.0){return .0;}
vec3 cqt=cqm*cqn.xxy;float _die=b_cql(cqt.xz);float _dif=b_cql(-(cqt.yz));return(.72*_did)*(_die+_dif);`,
[490,585],
`vec3 b_cri(float cqv,vec3 cqw,vec3 cqx,vec3 cqy,vec3 cqz){float crf=cqv*3.0;vec3 crg=mix(cqw,cqx,smoothstep(.0,1.0,crf));vec3 crh=mix(crg,cqy,smoothstep(1.0,2.0,crf));return mix(crh,cqz,smoothstep(2.0,3.0,crf));}
float b_crl(float crj){return 1.0-(.96*smoothstep(.08,.74,crj));}
float b_crs(float crm,float crn,float cro){return(crm*crn)*(1.0-((.8*cro)*smoothstep(.1,.57,-(crm))));}
float b_cse(float crt,float cru,float crv,vec4 crw){vec2 csc=vec2(.006,.022);bool csd=false;if(cru>.0){csd=cru<.022;}else{csd=false;}
bool _dig=csd;if(_dig){float csb=max(.003,cru);csc=vec2(max(.0015,csb*.27272728),csb);}
float _dih=csc.x;float _dii=csc.y;return(crv*smoothstep(_dih,_dii,crt))*smoothstep(.0,.002,min(crw.x,crw.w));}
float b_csm(float csf,float csg,vec4 csh[4]){bool csl=false;if(!(csg<=.0)){csl=csg>=.022;}else{csl=true;}
bool _dij=csl;if(_dij){return .0;}
float _dik=b_cse(csf,csg,csh[1].w,csh[3]);return _dik*(1.0-smoothstep(.012,.022,csg));}
float b_cst(vec3 csn,float cso){float _dil=b_cqu(csn,vec2(.23,.17),vec2(.0));vec2 _dim=b_wt(csn);float _din=b_ww(_dim);float css=_din/max(cso*(1.0+(1.4*_dil)),.0001);return(css<1.0)?(floor(3.0*sqrt(css))/3.0):1.0;}
Bcot b_cwl(vec2 csu,float csv,float csw,float csx,vec2 csy,vec3 csz,vec4 cta,vec4 ctb,vec4 ctc,vec4 ctd){vec2 cwi=vec2(.0);vec3 cwj[2]=vec3[2](vec3(.0),vec3(.0));int cwk=0;float cto=smoothstep(.0,.08,cta.w);float ctp=mix(smoothstep(.0,.05,ctb.w),ctb.w,cto);float _dio=b_cse(csw,csx,ctp,ctd);if(_dio<=.0){return Bcot(csz,.0,vec2(.0),.0,.0,.0);}
float ctr=mix(ctp,min(1.0,ctb.w/max(cta.w,.0001)),cto);float cts=(_dio*ctr)/ctp;float ctt=ctp/ctr;float ctu=csw/ctd.w;float ctv=mix(.5,1.0,smoothstep(.006,.036,csw));float ctw=ctd.x*(.3+(.7*smoothstep(2.5,20.0,ctu)));float ctx=smoothstep(4.0,16.0,ctd.y);float cty=cto*(1.0-smoothstep(.0,1.1,ctd.y));vec2 ctz=ctw*vec2((1.0+(3.0*cta.w))*(1.0-(.53*ctx)),1.0+ctd.y);vec2 cua=vec2(ctz.x*ctv,ctz.y);float cub=max(csy.x,csy.y)/min(cua.x,cua.y);float _dip=b_ep(cub);vec3 cud=mix(mix(csz,((cta.xyz+(3.0*ctb.xyz))+(5.0*ctc.xyz))/vec3(9.0),ctb.w),((cta.xyz+(2.0*(ctb.xyz+ctc.xyz)))+csz)/vec3(6.0),cto);float cue=mix(1.0-(.5185185*ctb.w),.5,cto);if(_dip<=.0){return Bcot(mix(csz,cud,ctt),(1.0-cue)*_dio,vec2(.0),.0,_dio,cts);}
vec3 cuf=fract(ctc.w*vec3(1.0,7.0,13.0));vec3 cug=vec3(csu,csv)+cuf;float _diq=b_cqu(cug,vec2(9.0,5.5-(2.5*ctx)),csy);float _dir=b_cqu(cug,vec2(17.0,12.0),csy);vec3 cuj=vec3((csu/vec2(ctv))+cuf.xy,cug.z)/ctz.xxy;float cuk=min(cua.x,cua.y);vec2 cul=vec2(-(csu.y),csu.x)/vec2(csw);float _dis=b_cqu(cuj,vec2(1.6,1.2),csy/cua);float _dit=b_cqu(cuj,vec2(4.3,3.1),csy/cua);vec2 cuo=mix(vec2(1.0,.21),vec2(.22,1.0),cty);float cup=cua.x/cua.y;float _diu=b_cqu(cuj,mix(vec2(2.6,2.6/cup),10.0*cuo,cto),csy/cua);float cur=cto*_diu;float _div=b_cqu(cug,285.0*cuo,csy);float cus=cto*_div;float _diw=b_cqu(cug,vec2(560.0,29.0),csy);float cut=cto*_diw;float _dix=b_cqu(cug,mix(vec2(3.7/cua.x),vec2(174.0,144.0),cto),csy);float cuv=cto*_dix;vec2 cuw=(.62*(1.0-cto))*vec2(_diu,cup*_dix);float cux=smoothstep(-.19,.19,cus+(.45*cut))-.5;float cuy=((.22*cur)+(.065*cux))+(.09*cus);float cuz=((.075*cuv)+(.085*cut))*(1.0-(.6*ctx));float cva=(((.55*_dis)+(.24*_dit))+(mix(.35,1.0,cty)*cuy))+cuz;float cvb=(((.39*_dit)-(.36*_dis))+(mix(1.0,.29,cty)*cuy))-cuz;float cvc=cty*((.83*_dir)+(.44*_dit));vec3 cvd=cuj+vec3(cul*(cva+cuw.x),(cvb+cvc)+cuw.y);Bal _diy=b_xv(cvd,vec3(1.0),true);float cvf=(((.33*_dis)+(.2*_dit))+(.095*cur))+(.06*cut);float cvg=(_diq+(.42*_dir))+(.16*_dit);`,
[673,674],
`while(true){if(!loop_init_3){int _diz=cwk;cwk=_diz+1;`,
[676,678],
`int _dja=cwk;if(_dja<2){}else{break;}
{int _djb=cwk;vec3 cvh=floor((cvd+_diy.aj)+(float(1-_djb)*_diy.ak));vec2 _djc=b_wt(cvh);float _djd=b_ww(_djc);float cvj=smoothstep(-.14,.04,cvg+(.22*(.5-_djd)));int _dje=cwk;float _djf=b_cst(cvh,ctb.w);cwi[_dje]=mix(_djf,mix(1.0,clamp(_djd+cvf,.0,1.0),cvj),cto);int _djg=cwk;int _djh=cwk;float _dji=cwi[_djh];vec3 _djj=b_cri(_dji,cta.xyz,ctb.xyz,ctc.xyz,csz);cwj[_djg]=_djj;}
}
float cvk=length(_diy.ak)/max(length(_diy.ak/cua.xxy),1e-5);float cvl=_diy.ag*cvk;float cvm=max(csy.x,csy.y);float cvn=max(.014*cuk,cvm*1.08);float cvo=.5+(.5*smoothstep(.0,cvn,cvl));float _djk=cwi.y;float _djl=cwi.x;float cvp=mix(cue,mix(_djk,_djl,cvo),_dip);float _djm=cwi.x;float _djn=cwi.y;float cvq=_djm-_djn;float cvr=smoothstep(.0,.29,abs(cvq));float cvs=smoothstep(-.27,.25,(_dit+(.58*cur))+(.36*cuv));float cvt=clamp(.21*cuk,.0033,.011)*mix(.32,1.15,cvs);float cvu=cvl/max(cvt,cvm);float _djo=b_ep((.58*cvm)/cvt);float cvv=_dip*_djo;float cvw=(((ctd.z*cvv)*cvr)*mix(.12,1.0,cvs))*((2.0*cvo)-1.0);float cvx=(1.0-smoothstep(.16,1.0,cvu))*((cvq>.0)?cvw:.0);float cvy=(1.0-smoothstep(.1,1.28,cvu))*((cvq<.0)?cvw:.0);vec2 cvz=vec2(dot(_diy.ak.xy,cul),_diy.ak.z)/cua;vec2 cwa=cvz/vec2(max(length(cvz),1e-5));float cwb=mix(1.42,-.94,smoothstep(.18,.56,cvu));float cwc=smoothstep(.2,.55,-(cut)-(.28*cur));float cwd=((((1.0+(.4*cut))+(.12*cur))+(.15*_dit))+(.18*cuv))-(.47*cwc);vec3 _djp=cwj[1];vec3 _djq=cwj[0];vec3 cwe=mix(_djp,_djq,cvo)*cwd;vec3 cwf=mix(cwe,vec3(.86,.75,.58)*cwd,.28*cvx);vec3 cwg=mix(cud,cwf,_dip);float cwh=(_dio*(1.0-cvp))*(1.0-(.85*cvx));return Bcot(mix(csz,clamp(cwg,vec3(.0),vec3(1.0)),ctt),cwh,((cwa*cwb)*_dio)*cvx,(.86*_dio)*cvy,_dio,cts);`,
[584,630],
[648,649],
`float _djr=b_yh();float _djs=b_u.cou[1].w;float _djt=b_u.ba.w;float _dju=b_cpx(zw*_djr,_djs,_djt);zy=_dju;`,
[649,652],
`float b_zn(float zj,float zk){float _djv=b_zz(zk);b_bark_shuts=_djv;float _bpw=b_u.an.x;`,
[631,648],
`vec2 b_cxb(float cwm,float cwn,float cwo,float cwp){bool cxa=false;if(!(cwo<=.0)){cxa=cwo>=1.0;}else{cxa=true;}
bool _djw=cxa;if(_djw){return vec2(mix(cwm,cwn,cwo),cwo);}
float cwu=6.2831855*cwp;float cwv=((.55*sin(3.0*cwu))+(.33*sin((7.0*cwu)+1.3)))+(.12*sin((16.0*cwu)+4.1));float cww=cwo+(((1.1*cwv)*cwo)*(1.0-cwo));float cwx=max(cwm,cww*cww);float cwy=max(cwn,(1.0-cww)*(1.0-cww));float cwz=smoothstep(-.05,.05,cwx-cwy);float _djx=b_bark_shuts;return mix(vec2(mix(cwm,cwn,cwo),cwo),vec2(mix(cwx,cwy,cwz),cwz),_djx);}
vec2 b_aai(float aaa,float aab,float aac,float aad){float _djy=b_bark_shuts;if(_djy>.0){vec2 _djz=b_cxb(aaa,aab,aac,aad);return _djz;}
return vec2(mix(aaa,aab,aac),aac);`,
[653,673],
[701,702],
`while(true){if(!loop_init_4){int _bqq=abm;abm=_bqq+1;`,
[704,706],
[678,701],
[835,836],
`while(true){if(!loop_init_5){int _bqy=acg;acg=_bqy+1;`,
[838,840],
[706,835],
[844,845],
`while(true){if(!loop_init_6){int _bsc=ahs;ahs=_bsc+1;`,
[847,849],
[840,844],
[858,859],
`while(true){if(!loop_init_7){int _bse=aht;aht=_bse+1;`,
[861,863],
[849,858],
[970,971],
`while(true){if(!loop_init_8){int _bsi=ahu;ahu=_bsi+1;`,
[973,975],
[863,913],
`if(true){float _bsy=b_u.az.z;`,
[914,970],
`bool loop_init_9=true;while(true){if(!loop_init_9){uint _btt=alg;alg=_btt+1u;}
loop_init_9=false;`,
[975,1190],
`float _dka=b_bark_shuts;float aqu=(((((1.0-smoothstep(1.4,2.35,aqt))*(1.0-smoothstep(.0007,.0016,apl)))*smoothstep(.18,.55,aqk))*app)*apz)*(1.0-_dka);`,
[1191,1369],
`if(true){ayc=axh.z<=.0;`,
[1370,1382],
`Bcot b_cxh(Bcot cxc,float cxd){float cxg=1.0-cxd;return Bcot(cxc.con,cxc.coo*cxg,cxc.cop*cxg,cxc.coq,cxc.cor*cxg,cxc.cos_);`,
[1666,1676],
`vec3 b_cxv(Bch cxi,vec2 cxj,vec3 cxk,vec3 cxl,vec2 cxm){vec2 cxs=vec2(-(cxj.y),cxj.x);vec2 cxt=vec2(dot(cxs,cxi.cb),cxi.bz.x);vec2 cxu=vec2(dot(cxs,cxi.cc),cxi.ca.x);vec3 _dkb=b_bez(cxl,cxk,cxi.bx,cxi.by,dot(cxm,cxt),dot(cxm,cxu));return _dkb;}
vec2 b_cyf(vec2 cxw){uvec4 cye=uvec4(0u);ivec2 cxy=ivec2(floor(cxw));vec2 cxz=fract(cxw);vec2 cya=(cxz*cxz)*(vec2(3.0)-(2.0*cxz));uvec4 cyb=uvec4(ivec4(cxy.x)+ivec4(0,1,0,1));uvec4 cyc=uvec4(ivec4(cxy.y)+ivec4(0,0,1,1));cye=((cyb*2654435769u)+(cyc*2246822507u))+uvec4(1757159915u);uvec4 _dkc=cye;uvec4 _dkd=cye;cye=(_dkc^(_dkd>>uvec4(16u)))*2146121005u;uvec4 _dke=cye;uvec4 _dkf=cye;cye=(_dke^(_dkf>>uvec4(15u)))*2221713035u;uvec4 _dkg=cye;uvec4 _dkh=cye;cye=_dkg^(_dkh>>uvec4(16u));vec4 cyd=vec4((1.0-cya.x)*(1.0-cya.y),cya.x*(1.0-cya.y),(1.0-cya.x)*cya.y,cya.x*cya.y);uvec4 _dki=cye;uvec4 _dkj=cye;return(vec2(dot(vec4(_dki&uvec4(4095u)),cyd),dot(vec4(_dkj>>uvec4(20u)),cyd))/vec2(4096.0))-vec2(.5);}
vec2 b_cyq(vec3 cyg,vec2 cyh,vec2 cyi,vec2 cyj){float _dkk=b_ep(max(cyj.x*cyh.x,cyj.y*cyh.y));if(_dkk<=.0){return vec2(.0);}
vec3 cyp=cyg*cyh.xxy;vec2 _dkl=b_cyf(cyp.xz);vec2 _dkm=b_cyf(-(cyp.yz));return(1.4*_dkk)*((cyi.x*_dkl)+(cyi.y*_dkm));}
Bcpe b_dac(float cyr,vec2 cys,vec3 cyt,vec2 cyu,vec2 cyv,vec2 cyw,float cyx){Bcpe czz=Bcpe(vec2(.0),.0,.0,1.0,.0);float daa=.0;int dab=0;float czf=max(cyv.x,cyv.y);float czg=length(cys);float czh=max(czg,60.0);vec2 czi=cys/vec2(czh);float czj=max(floor(cyr)-2.0,.0);float czk=max(.0011,2.0*czf);daa=czj;if(czj>.0){czz.cpc=.0;}
czz.cpa=smoothstep(3.0,7.0,cyr)*(1.0-smoothstep(100.0,500.0,czg));bool loop_init_10=true;while(true){if(!loop_init_10){int _dkn=dab;dab=_dkn+1;}
loop_init_10=false;int _dko=dab;if(_dko<5){}else{break;}
{int _dkp=dab;float czl=czj+float(_dkp);if((cyr-czl)<-1.9){break;}
vec3 czm=cyt+((czl+cyx)*vec3(1.31,2.17,.73));vec2 _dkq=b_cyq(czm,vec2(48.0,9.0),cyu,cyv);vec2 _dkr=b_cyq(czm,vec2(150.0,38.0),cyu,cyv);float czn=(1.9*_dkq.x)+dot(_dkr,vec2(1.0,.45));float czo=((czl==.0)?.35:1.0)*smoothstep(.0,160.0,czg);float czp=(((cyr-czl)-.5)-(czo*czn))/length(vec2(czh,150.0*czo));float czq=clamp((czp/czf)+.5,.0,1.0);if(czp>.0){float _dks=daa;daa=max(_dks,czl+1.0);}
if(czl==.0){czz.cpc=1.0-czq;}
if(czp<=.0){float czr=clamp(-(czp)/czk,.0,1.0);vec2 _dkt=czz.coz;czz.coz=_dkt-((((czi*b_cpo)*1.5)*(1.0-(czr*czr)))/vec2(czk));}else{float czs=max(-.002*dot(cyw,czi),.0006);float czt=max(czs,2.2*czf);float czu=clamp(czp/czt,.0,1.0);float _dku=czz.cpa;czz.cpa=max(_dku,((1.0-(czu*czu))*czs)/czt);}
}
}
float _dkv=daa;vec3 czv=cyt+((_dkv+cyx)*vec3(1.31,2.17,.73));float _dkw=daa;czz.cpd=_dkw;float _dkx=czz.cpc;float czw=(1.0-_dkx)*smoothstep(.0,250.0,czg);vec2 _dky=b_cyq(czv,vec2(420.0,60.0),cyu,cyv);vec2 _dkz=b_cyq(czv,vec2(170.0,26.0),cyu,cyv);vec2 _dla=czz.coz;czz.coz=_dla+(czw*vec2((.75*_dky.x)+(.45*_dkz.x),.3*_dky.y));float _dlb=daa;vec2 _dlc=b_wt(vec3(_dlb,cyx*4096.0,3.0));vec2 _dld=b_cyq(czv,vec2(30.0,7.0),cyu,cyv);czz.cpb=((1.2*(_dlc.x-.5))+(1.6*_dld.x))+((.8*czw)*_dky.x);Bcpe _dle=czz;return _dle;}
vec2 b_dag(vec2 dad){vec2 daf=((dad*dad)*dad)*dad;return daf/vec2(daf.x+daf.y);}
vec2 b_dap(vec3 dah,vec2 dai,vec2 daj){float _dlf=b_ep(max(daj.x*dai.x,daj.y*dai.y));if(_dlf<=.0){return vec2(.0);}
vec3 dao=dah*dai.xxy;vec2 _dlg=b_cyf(dao.xz);vec2 _dlh=b_cyf(-(dao.yz));return(.72*_dlf)*(_dlg+_dlh);}
vec3 b_dax(vec2 daq){vec4 _dli=b_cqe(daq);vec2 dat=fract(daq);vec2 dau=(dat*dat)*(vec2(3.0)-(2.0*dat));vec2 dav=(6.0*dat)*(vec2(1.0)-dat);vec2 daw=mix(_dli.xz,_dli.yw,dau.x);return vec3(mix(daw.x,daw.y,dau.y)-.5,dav.x*mix(_dli.y-_dli.x,_dli.w-_dli.z,dau.y),dav.y*(daw.y-daw.x));}
vec3 b_dbk(vec3 day,vec2 daz,vec2 dba,vec2 dbb){float _dlj=b_ep(max(dbb.x*560.0,dbb.y*470.0));if(_dlj<=.0){return vec3(.0);}
vec3 dbh=day*vec3(560.0,560.0,470.0);vec3 _dlk=b_dax(dbh.xz);vec3 dbi=daz.x*_dlk;vec3 _dll=b_dax(-(dbh.yz));vec3 dbj=daz.y*_dll;return _dlj*vec3(.55*(dbi.x+dbj.x),vec2(.2352,.1974)*vec2((dba.x*dbi.y)-(dba.y*dbj.y),dbi.z-dbj.z));}
float b_dbv(vec3 dbl,float dbm,float dbn,float dbo){float _dlm=b_cqu(dbl,vec2(8.0,5.0),vec2(.0));float _dln=b_cqu(dbl,vec2(19.0,13.0),vec2(.0));float dbt=_dlm+(.4*_dln);float dbu=mix(.35,.02,smoothstep(.1,.8,dbo));return smoothstep(dbu,dbu+.24,(dbt+(.4*(.5-dbm)))+(.12*dbn));}
Bcpj b_ddz(vec3 dbw,vec2 dbx,vec2 dby,vec3 dbz,vec4 dca[4]){float ddp=-1.0;vec2 ddq=vec2(.5);vec3 ddr=vec3(.0);Bcpj dds=Bcpj(vec3(.0),vec2(.0),.0,.0);float ddt=.0;vec3 ddu=vec3(.0);vec4 ddv=vec4(-1.0);vec4 ddw=vec4(.0);int ddx=0;float ddy=.0;float dcg=dca[1].w;float dch=dca[3].x;vec3 dci=dch*vec3(1.0,1.0,1.0+(.5*dca[3].y));float dcj=max(dby.x,dby.y);float _dlo=b_ep(dcj/(.25*dch));ddr=dbw;dds=Bcpj(dbz,vec2(.0),.0,.0);if(_dlo>.0){vec2 dcl=dby/vec2(dch);vec3 dcm=dbw/dci;vec2 _dlp=b_dap(dcm,vec2(1.7),dcl);vec2 _dlq=b_dap(dcm,vec2(3.4),dcl);vec2 _dlr=b_dap(dcm,vec2(7.0),dcl);vec2 dco=((.8*_dlp)+(.2*_dlq))+(.07*_dlr);vec3 dcp=dcm+vec3(dbx*dco.x,dco.y);ivec3 dcq=ivec3(floor(dcp));float dcr=max(.0055,dcj)/dch;ddw=vec4(dcr);ddr=dcp;bool loop_init_11=true;while(true){if(!loop_init_11){int _dls=ddx;ddx=_dls+1;}
loop_init_11=false;int _dlt=ddx;if(_dlt<27){}else{break;}
{int _dlu=ddx;int _dlv=ddx;int _dlw=ddx;vec3 dcs=vec3((dcq+ivec3(_dlu%3,(_dlv/3)%3,_dlw/9))-ivec3(1));vec2 _dlx=b_wt(dcs);float _dly=b_ww(_dlx);if(_dly<dcg){continue;}
vec2 _dlz=b_wt(dcs+vec3(101.0,57.0,211.0));vec3 dcw=dcs+vec3(_dlx,_dlz.x);float dcx=mix(.45,.98,_dlz.y);vec3 dcy=dcp-dcw;float dcz=length(dcy);if(dcz>=(dcx+dcr)){continue;}
if(dcz>=dcx){vec4 _dma=ddv;ddv=vec4(_dly,_dma.xyz);vec4 _dmb=ddw;ddw=vec4(dcz-dcx,_dmb.xyz);}else{float _dmc=ddp;if(_dly>_dmc){ddp=_dly;ddt=dcx-dcz;ddu=dcy/vec3(max(dcz,.0001));ddq=_dlx;ddr=dcw;}
}
}
}
vec3 _dmd=ddr;ddr=_dmd*dci;vec4 _dme=ddw;vec4 _dmf=ddv;float _dmg=ddp;vec4 dda=mix(vec4(dcr),_dme,greaterThan(_dmf,vec4(_dmg)));float ddb=min(min(dda.x,dda.y),min(dda.z,dda.w));vec2 _dmh=b_dap(dcm,vec2(1.1),dcl);float ddd=smoothstep(-.3,.22,_dmh.x);float _dmi=ddp;float dde=(_dmi>=.0)?1.0:.0;float ddf=max(.0014,2.0*dcj);float _dmj=ddt;float ddg=clamp((_dmj*dch)/ddf,.0,1.0);vec3 _dmk=ddu;float _dml=ddu.z;vec2 ddh=vec2(dot(_dmk.xy,dbx),_dml);dds.cph=((.85*mix(.18,1.0,ddd))*pow(1.0-(ddb/dcr),1.6))*min(1.0,.0055/dcj);vec2 _dmm=b_dag(dbx);vec3 _dmn=b_dbk(dbw,_dmm,dbx,dby);vec2 _dmo=ddq;float _dmp=ddq.y;dds.cpg=_dmn.yz+(dde*((.22*(_dmo-vec2(.5)))-(((((ddh*ddd)*mix(.5,1.3,_dmp))*b_cpo)*(1.0-(ddg*ddg)))/vec2(ddf))));vec2 _dmq=b_cyq(dbw+vec3(.035*_dlp.y),vec2(38.0,11.0),_dmm,dby);float ddk=_dmq.x;float _dmr=b_ep(dcj*900.0);float ddl=(smoothstep(.05,.25,_dlp.x)*_dmr)*(1.0-smoothstep(.0,.035,abs(ddk)));float _dms=ddq.y;vec2 _dmt=b_cyq(dbw,vec2(75.0,48.0),_dmm,dby);dds.cpi=(((1.5*(_dms-.5))+(1.7*_dmt.x))+_dmn.x)-(1.8*ddl);}
float ddm=1.0-dcg;if(_dlo>.0){float _dmu=ddp;float _dmv=ddp;float ddn=(_dmv>=.0)?clamp((_dmu-dcg)/max(ddm,.0001),.0,1.0):.0;float _dmw=ddy;vec3 _dmx=ddr;float _dmy=ddq.x;float _dmz=b_dbv(_dmx,ddn,_dmy-.5,dcg);ddy=_dmw+(_dlo*((.34*(1.0-ddn))+(.72*_dmz)));}
if(_dlo<1.0){float ddo=b_cpp*(1.0-(dcg*dcg));float _dna=ddy;float _dnb=b_dbv(dbw,ddo,.0,dcg);ddy=_dna+((1.0-_dlo)*((.34*(1.0-ddo))+(.72*_dnb)));}
float _dnc=ddy;vec3 _dnd=b_cri(clamp(1.0-_dnc,.0,1.0),dca[0].xyz,dca[1].xyz,dca[2].xyz,dbz);dds.cpf=_dnd;vec2 _dne=dds.cpg;dds.cpg=_dne*_dlo;float _dnf=dds.cpi;dds.cpi=_dnf*_dlo;float _dng=dds.cph;dds.cph=mix(b_cpq*ddm,_dng,_dlo);Bcpj _dnh=dds;return _dnh;}
Bcoy b_dgn(Bcm dea,vec3 deb,float dec,vec4 ded,vec2 dee,int def,Bch deg,vec3 deh,vec3 dei,vec3 dej,vec3 dek,vec2 del,float dem,vec3 den,vec3 deo,vec4 dep[4]){Bcpe dgh=Bcpe(vec2(.0),.0,.0,.0,.0);bool dgi=false;vec2 dgj=vec2(.0);int dgk=0;Bcpj dgl=Bcpj(vec3(.0),vec2(.0),.0,.0);Bcoy dgm=Bcoy(Bcm(vec3(.0),.0,.0,vec4(.0)),vec3(.0),.0);vec2 dfg=normalize(deb.yz);vec2 dfh=dfg*dec;vec2 dfi=vec2(-(dfg.y),dfg.x);vec3 dfj=vec3(dfh,deb.x)+fract(dep[2].w*vec3(1.0,7.0,13.0));float _dni=b_ez(dfg);float dfl=float(uvec2(textureSize(bark_atlas_a,0).xy).x);float dfm=log2(max(1.0,max(del.x/dee.x,del.y/dee.y)*dfl));float _dnj=b_aau(ded,_dni,def,dfm);float dfo=clamp(dem/b_cpk,.0,1.0);float dfp=((dfo*b_cpl)*(.05-_dnj))-(1.1*(1.0-dfo));dgh=Bcpe(vec2(.0),(b_cpm*smoothstep(.0,2.0,dfp))*mix(.8,1.2,smoothstep(3.0,7.0,dfp)),.0,1.0-smoothstep(.0,1.0,dfp),max(dfp,.0));float _dnk=b_ep(max(del.x,del.y)/.007);if(dfp>-.35){dgi=_dnk>.0;}else{dgi=false;}
bool _dnl=dgi;if(_dnl){bool loop_init_12=true;while(true){if(!loop_init_12){int _dnm=dgk;dgk=_dnm+1;}
loop_init_12=false;int _dnn=dgk;if(_dnn<4){}else{break;}
{int _dno=dgk;int _dnp=dgk;int _dnq=dgk;vec2 dfs=vec2(float(_dno&1),float((_dnp+1)&1))*float(1-(_dnq&2));vec4 dft=ded+(.0015*vec4((dfi.x*dfs.x)/dee.x,dfs.y/dee.y,(dfi.y*dfs.x)/dee.x,dfs.y/dee.y));vec2 _dnr=dgj;float _dns=b_aau(dft,_dni,def,dfm);dgj=_dnr-((((dfs*_dns)*dfo)*b_cpl)/vec2(2.0*.0015));}
}
vec3 dfu=normalize(vec3(.0,1.0,.0)-(deh*deh.y));vec3 dfv=cross(dfu,deh);float dfw=sign((dot(deg.bx,dfv)*dot(dfi,deg.cb))+(dot(deg.by,dfv)*dot(dfi,deg.cc)));vec2 dfx=vec2(dfw*dot(dek,dfv),dot(dek,dfu))/vec2(max(dot(dek,deh),.15));vec2 dfy=vec2(dfw*dot(dej,dfv),dot(dej,dfu))/vec2(max(dot(dej,deh),.15*length(dej)));vec2 _dnt=dgj;float dfz=clamp(1.0+((dot(_dnt,dfy)*dem)/(dfo*b_cpl)),.25,2.0);vec2 _dnu=dgj;vec2 _dnv=dgj;vec2 dga=del/mix(vec2(1.0),vec2(dfz),abs(_dnu)/vec2(max(length(_dnv),1.0)));vec2 _dnw=dgj;float _dnx=b_ep(b_cpn*dot(abs(_dnw),dga));float dgb=_dnk*_dnx;if(dgb>.0){vec2 _dny=dgj;vec2 _dnz=b_dag(dfi);Bcpe _doa=b_dac(dfp,_dny,vec3(dfh,deb.x),_dnz,dga,dfx,dep[2].w);float _dob=dgh.cpa;float _doc=dgh.cpc;float _dod=dgh.cpd;dgh=Bcpe(dgb*_doa.coz,mix(_dob,_doa.cpa,dgb),dgb*_doa.cpb,mix(_doc,_doa.cpc,dgb),mix(_dod,_doa.cpd,dgb));}
}
dgl=Bcpj(deo,vec2(.0),.0,.0);float _doe=dgh.cpc;if(_doe>.0){Bcpj _dof=b_ddz(dfj,dfi,del,deo,dep);dgl=_dof;}
vec3 _dog=dgl.cpf;vec3 dgd=clamp((_dog+den)-deo,vec3(.0),vec3(1.0));dgm=Bcoy(dea,den,.0);float _doh=dgh.cpc;dgm.cov.ci=normalize(mix(dea.ci,deh,mix(.55,.85,_doh)));vec3 _doi=dgm.cov.ci;float _doj=dgh.cpc;vec2 _dok=dgl.cpg;vec2 _dol=dgh.coz;vec3 _dom=b_cxv(deg,dfh,dei,_doi,(_doj*_dok)+_dol);dgm.cov.ci=_dom;float _don=dgm.cov.cl.z;dgm.cov.cl.z=_don*.25;float _doo=dgh.cpd;float dge=clamp(_doo/5.0,.0,1.0);vec3 dgf=mix(den,vec3(dot(den,vec3(.2126,.7152,.0722))),.12+(.38*dge))*mix(1.0,.74,dge);float dgg=mix(1.0,.45,smoothstep(5.5,10.3,dfp));float _dop=dgh.cpb;float _doq=dgl.cpi;float _dor=dgh.cpc;dgm.cow=mix((dgf*dgg)*(1.0+(.3*_dop)),dgd*(1.0+(.27*_doq)),_dor);float _dos=dgh.cpc;float _dot=dgl.cph;float _dou=dgh.cpa;dgm.cox=max((.8*_dos)*_dot,.62*_dou);Bcoy _dov=dgm;return _dov;}
Bcm b_dgu(Bcm dgo,Bcm dgp,float dgq){if(dgq>=1.0){return dgp;}
return Bcm(normalize(mix(dgo.ci,dgp.ci,dgq)),dgo.cj,dgo.ck,mix(dgo.cl,dgp.cl,dgq));}
Bcot b_dhb(Bcot dgv,Bcoy dgw,float dgx){return Bcot(mix(dgv.con,dgw.cow,dgx),dgv.coo,dgv.cop,mix(dgv.coq,dgw.cox,dgx),mix(dgv.cor,1.0,dgx),mix(dgv.cos_,1.0,dgx));`,
[1381,1415],
`Bcot dhh=Bcot(vec3(.0),.0,vec2(.0),.0,.0,.0);bool bdr=false;float bdp=.0;vec3 dhi=vec3(.5,.0,.0);bool bds=false;`,
[1416,1417],
`bool dhj=false;bool dhk=false;bool dhl=false;`,
[1419,1454],
`float _dow=b_u.aw.x;vec4 _e94[4]=b_u.cou;float _dox=b_csm(baw,_dow,_e94);`,
[1454,1455],
`float bbk=max(_dox,_cao);`,
[1455,1463],
`float bbo=bbk*_cav;`,
[1464,1483],
`if(b_dv){bdk=bbk>.0;`,
[1484,1523],
`Bcm _doy=b_arm(ban.bt,_cby,baw,bao,bav,bbk*_cbz,mix(.32,_caq,bbk),int(_cca),_ccb.xy,ban.bs,mix(1.0,bbs,bbk),_cau,bbo,_ccc,_ccd);bdn=_doy;if(bbk<1.0){Bcm _ccf=bdn;`,
[1526,1531],
`if(bbk<=.0){Bcz _cck=bdo;`,
[1532,1540],
`float _doz=b_u.cou[1].w;if(_doz>.0){bdr=_cba<1.0;`,
[1554,1557],
`if(_ccz){vec4 dhc[4]=b_u.cou;float _dpa=b_u.aw.x;Bcot _dpb=b_cwl(bay,ban.bt.x,baw,_dpa,bap,bbj,dhc[0],dhc[1],dhc[2],dhc[3]);dhh=_dpb;}
float _dpc=b_u.cou[1].w;bdp=_dpc;`,
[1540,1547],
`float _dpd=dhh.cos_;if(!(max(_dpd,_cba)<1.0)){float _cdz=b_u.ao.x;bds=_cdz!=.0;}else{bds=true;}
bool _cdb=bds;if(_cdb){float _cct=bdj.x;`,
[1548,1552],
`dhi=_ccx;}
vec3 dhd=dhi;`,
[1552,1553],
`dhj=_ccy>.0;}else{dhj=false;}
bool _dpe=dhj;if(_dpe){float _cda=b_u.az.y;dhk=_cda>.0;}else{dhk=false;}
bool _dpf=dhk;if(_dpf){float _cdc=b_u.az.z;`,
[1563,1571],
`Bcot _dpg=dhh;Bcot _dph=b_cxh(_dpg,_cba);dhh=_dph;float _dpi=dhh.cor;if(_dpi>.0){float _dpj=dhh.coo;float _dpk=b_crl(_dpj);`,
[1622,1623],
`bdn.ci=normalize(mix(bav,_cen,_dpk));vec3 _dpl=bdn.ci;vec2 _dpm=dhh.cop;vec3 _dpn=b_cxv(bao,bay,ban.bs,_dpl,_dpm);bdn.ci=_dpn;`,
[1613,1614],
`float _dpo=dhh.cor;float _dpp=b_crs(_cei,_dpk,_dpo);bdn.cl.z=_dpp;`,
[1574,1575],
`bdn.cj=_cdk*_dpk;`,
[1608,1609],
`bdn.ck=mix(1.0,_cee,_dpk);vec2 _dpq=bdq;bdq=_dpq*_dpk;`,
[1652,1653],
`bdi.dc=mix(1.0,_cfi,_dpk);}
if(_cba>.0){Bcm _cev=bdn;`,
[1653,1654],
[1645,1646],
`float _dpr=b_u.bc.y;vec2 _dps=b_he(_cfc,_dpr);uint _dpt=b_u.bi.x;vec4 _dpu=b_u.bg;`,
[1583,1584],
`vec4 _dpv=b_u.am;vec4 _dpw=b_u.av;float _dpx=b_u.aw.x;if(!(_dpx>.0)){float _dpy=b_u.aw.z;dhl=_dpy>.0;}else{dhl=true;}
bool _dpz=dhl;vec4 _e580[4]=b_u.cou;Bcoy _dqa=b_dgn(_cev,ban.bt,baw,_cfj,_dps,int(_dpt),bao,bav,ban.bs,_dpu.xyz-ban.bs,_cdp.xyz,bap,bbo,bbj,_dpz?_dpw.xyz:_dpv.xyz,_e580);Bcm _cff=bdn;Bcm _dqb=b_dgu(_cff,_dqa.cov,_cba);bdn=_dqb;Bcot _dqc=dhh;Bcot _dqd=b_dhb(_dqc,_dqa,_cba);dhh=_dqd;}
`,
[1571,1572],
`vec3 _dqe=b_ayk(bbj,vec3(bci,_cdi,dhd.y));bdt=_dqe;float _dqf=dhh.cor;if(_dqf>.0){vec3 _dqg=dhh.con;float _dqh=bdq.x;vec3 _dqi=b_ayk(_dqg,vec3(bci,_dqh,.0));vec3 _cdm=bdt;float _dqj=dhh.cos_;bdt=mix(_cdm,_dqi,_dqj);}
`,
[1576,1577],
`float bcj=max(_cdl,.0);`,
[1599,1600],
`float bck=max(-(_cea),.0);vec3 _cdn=bdt;float bcl=dot(_cdn,vec3(.2126,.7152,.0722));vec3 _cdr=bdt;`,
[1581,1582],
`vec3 bcm=(vec3(bcl)-_cdr)+_cdo.xyz;`,
[1585,1586],
`float bcn=smoothstep(-.45,.65,-(dot(bav,_cdq.xyz)));vec4 _dqk=b_u.bh;float bco=clamp(.5-(.5*dot(bav,_dqk.xyz)),.0,1.0);`,
[1587,1588],
`vec3 _dql=bdt;`,
[1589,1596],
`vec3 bcq=((_dql+((_cds.xyz*_cdt)*bck))+(((_cdu.xyz*_cdv)+(bcm*_cdw))*bcj))+((_cdx.xyz*_cdy)*bcp);float _dqm=b_u.ao.x;bdu=_dqm*((2.0*dhd.x)-1.0);float _cec=bdu;float _dqn=dhh.coo;float _dqo=b_crl(_dqn);bdu=_cec*_dqo;float _dqp=bdn.cj;float bcr=smoothstep(-.18,.14,_dqp);`,
[1601,1602],
`bdv=dhd.z;float _ceb=bdv;float _dqq=dhh.cos_;bdv=_ceb*(1.0-_dqq);float _ces=bdv;float _dqr=bdu;vec3 bct=vec3(1.0+((.1*bbm)*_ces))+(((_dqr*mix(.28,.62,bcr))*mix(1.0,.45,bcs))*vec3(.32,.27,.19));`,
[1606,1608],
[1626,1627],
[1609,1611],
`Baf _dqs=b_azp(bbp,baw,bav,_ced,bck,_ceo,bbq,_cef,bci,ban.bv.x,bay,ban.bt.x,bap,_ceg);float bcw=_dqs.ad;float _dqt=bdn.cl.z;`,
[1614,1617],
`float bcx=(1.0+_dqt)+(((.6*_cej)*smoothstep(.0,.02,_cek))*_cel);float _cem=bdg;vec3 bcy=clamp((((bcq*bct)*_cem)*bcx)*_dqs.aa,vec3(.0),vec3(1.0))*(1.0-(.28*bcw));vec3 bcz=mix(bcy,_dqs.ab,_dqs.ac);if(_dqs.ac>.001){vec3 bda=normalize(bav+vec3(.0,.48,.0));vec3 _dqu=bdn.ci;bdn.ci=normalize(mix(_dqu,bda,.52*_dqs.ac));`,
[1624,1626],
`float _dqv=bdn.ck;`,
[1627,1628],
`bdw=_dqv*(1.0-(_cep*bdb));`,
[1629,1631],
`float _dqw=bdv;float bdc=((.018*_ceq)*_cer)*_dqw;`,
[1633,1636],
`Bcm _dqx=bdn;`,
[1637,1639],
`float _dqy=b_bae(_dqx,_cew,_cex,_cai,_cah,bci,bcw);bdx=_dqy;float _cez=bdx;bdx=mix(_cez,.95,.85*_dqs.ac);float _dqz=dhh.cor;if(_dqz>.0){float _cfg=bdx;float _dra=dhh.coo;bdx=clamp(_cfg-(.19*_dra),.0,1.0);float _cfh=bdw;float _drb=dhh.coq;bdw=_cfh*(1.0-_drb);}
`,
[1643,1645],
[1647,1648],
`float _drc=b_ff(_cfb,_cfe);float _drd=b_u.an.x;float bde=(_drc*smoothstep(.015,.032,_drd))*(1.0-smoothstep(.08,.35,bbs));Bcm _dre=bdn;float _drf=bdx;float _drg=bdw;float _drh=bdi.dc;vec4 _dri=bdi.db;`,
[1654,1655],
`Bcz bdf=Bcz(_dre,bcz,_drf,bci,_drg,bdd,_drh,bde,_dri,_cfk,abs(bao.ce)+abs(bao.cf),_dqs.ac);if(bbk<1.0){Bcz _cfl=bdo;Bcz _drj=b_bam(_cfl,bdf,bbk);return _drj;`,
[1659,1667],
[1676,1809],
`mat4x4 tree_bark(vec3 biq,vec4 bir,vec3 bis,vec3 bit,vec3 biu,mat4x4 biv,mat4x4 biw,mat4x4 bix,mat4x4 biy,mat4x4 biz,mat4x4 dhm){vec3 bjy=vec3(.0);`,
[1810,1813],
`vec4 dho[4]=vec4[4](dhm[0],dhm[1],dhm[2],dhm[3]);b_u=Bbq(biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],biz[0],biz[1],biz[2],biz[3],vec4(bit,1.0),vec4(biu,.0),uvec4(0u),bjk,bjk,bjk,bjk,bjk,bjk,bjk,dho);`,
[1814,1876]];
