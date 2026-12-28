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
`const float b_cpk=.036;const float b_cpl=22.0;const float b_cpm=.75;const float b_cpn=3.0;const float b_cpo=.002;const float b_cpp=.453;const float b_cpq=.11;float bark_shuts=.0;Bbq u=Bbq(vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),uvec4(0u),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4[4](vec4(.0),vec4(.0),vec4(.0),vec4(.0)));`,
[103,140],
`float _dho=bark_shuts;if(_dho>.0){float _dhp=bark_shuts;return mix(ey,clamp(((ew.x*ew.x)-.27)/.46,.0,1.0),_dhp);}
`,
[140,449],
`float b_cpx(float cpr,float cps,float cpt){float _dhq=b_tw(cpr);return(_dhq*smoothstep(.0,.1,cps))*(1.0-smoothstep(.0,.08,cpt));`,
[448,453],
`float _dhr=bark_shuts;float _dhs=ud;ud=_bnj-(_dhr*(1.0-_dhs));float _dht=ud;return(_dht*smoothstep(.025,.065,tx))*smoothstep(.005,.01,ty);`,
[454,491],
`vec4 b_cqe(vec2 cpy){uvec4 cqd=uvec4(0u);ivec2 cqa=ivec2(floor(cpy));uvec4 cqb=uvec4(ivec4(cqa.x)+ivec4(0,1,0,1));uvec4 cqc=uvec4(ivec4(cqa.y)+ivec4(0,0,1,1));cqd=((cqb*2654435769u)+(cqc*2246822507u))+uvec4(1757159915u);uvec4 _dhu=cqd;uvec4 _dhv=cqd;cqd=(_dhu^(_dhv>>uvec4(16u)))*2146121005u;uvec4 _dhw=cqd;uvec4 _dhx=cqd;cqd=(_dhw^(_dhx>>uvec4(15u)))*2221713035u;uvec4 _dhy=cqd;uvec4 _dhz=cqd;cqd=_dhy^(_dhz>>uvec4(16u));uvec4 _dia=cqd;return vec4(_dia&uvec4(4095u))/vec4(4096.0);}
float b_cql(vec2 cqf){vec4 _dib=b_cqe(cqf);vec2 cqi=fract(cqf);vec2 cqj=(cqi*cqi)*(vec2(3.0)-(2.0*cqi));vec2 cqk=mix(_dib.xz,_dib.yw,cqj.x);return mix(cqk.x,cqk.y,cqj.y)-.5;}
float b_cqu(vec3 cqm,vec2 cqn,vec2 cqo){float _dic=b_ep(max(cqo.x*cqn.x,cqo.y*cqn.y));if(_dic<=.0){return .0;}
vec3 cqt=cqm*cqn.xxy;float _did=b_cql(cqt.xz);float _die=b_cql(-(cqt.yz));return(.72*_dic)*(_did+_die);`,
[490,585],
`vec3 b_cri(float cqv,vec3 cqw,vec3 cqx,vec3 cqy,vec3 cqz){float crf=cqv*3.0;vec3 crg=mix(cqw,cqx,smoothstep(.0,1.0,crf));vec3 crh=mix(crg,cqy,smoothstep(1.0,2.0,crf));return mix(crh,cqz,smoothstep(2.0,3.0,crf));}
float b_crl(float crj){return 1.0-(.96*smoothstep(.08,.74,crj));}
float b_crs(float crm,float crn,float cro){return(crm*crn)*(1.0-((.8*cro)*smoothstep(.1,.57,-(crm))));}
float b_cse(float crt,float cru,float crv,vec4 crw){vec2 csc=vec2(.006,.022);bool csd=false;if(cru>.0){csd=cru<.022;}else{csd=false;}
bool _dif=csd;if(_dif){float csb=max(.003,cru);csc=vec2(max(.0015,csb*.27272728),csb);}
float _dig=csc.x;float _dih=csc.y;return(crv*smoothstep(_dig,_dih,crt))*smoothstep(.0,.002,min(crw.x,crw.w));}
float b_csm(float csf,float csg,vec4 csh[4]){bool csl=false;if(!(csg<=.0)){csl=csg>=.022;}else{csl=true;}
bool _dii=csl;if(_dii){return .0;}
float _dij=b_cse(csf,csg,csh[1].w,csh[3]);return _dij*(1.0-smoothstep(.012,.022,csg));}
float b_cst(vec3 csn,float cso){float _dik=b_cqu(csn,vec2(.23,.17),vec2(.0));vec2 _dil=b_wt(csn);float _dim=b_ww(_dil);float css=_dim/max(cso*(1.0+(1.4*_dik)),.0001);return(css<1.0)?(floor(3.0*sqrt(css))/3.0):1.0;}
Bcot b_cwl(vec2 csu,float csv,float csw,float csx,vec2 csy,vec3 csz,vec4 cta,vec4 ctb,vec4 ctc,vec4 ctd){vec2 cwi=vec2(.0);vec3 cwj[2]=vec3[2](vec3(.0),vec3(.0));int cwk=0;float cto=smoothstep(.0,.08,cta.w);float ctp=mix(smoothstep(.0,.05,ctb.w),ctb.w,cto);float _din=b_cse(csw,csx,ctp,ctd);if(_din<=.0){return Bcot(csz,.0,vec2(.0),.0,.0,.0);}
float ctr=mix(ctp,min(1.0,ctb.w/max(cta.w,.0001)),cto);float cts=(_din*ctr)/ctp;float ctt=ctp/ctr;float ctu=csw/ctd.w;float ctv=mix(.5,1.0,smoothstep(.006,.036,csw));float ctw=ctd.x*(.3+(.7*smoothstep(2.5,20.0,ctu)));float ctx=smoothstep(4.0,16.0,ctd.y);float cty=cto*(1.0-smoothstep(.0,1.1,ctd.y));vec2 ctz=ctw*vec2((1.0+(3.0*cta.w))*(1.0-(.53*ctx)),1.0+ctd.y);vec2 cua=vec2(ctz.x*ctv,ctz.y);float cub=max(csy.x,csy.y)/min(cua.x,cua.y);float _dio=b_ep(cub);vec3 cud=mix(mix(csz,((cta.xyz+(3.0*ctb.xyz))+(5.0*ctc.xyz))/vec3(9.0),ctb.w),((cta.xyz+(2.0*(ctb.xyz+ctc.xyz)))+csz)/vec3(6.0),cto);float cue=mix(1.0-(.5185185*ctb.w),.5,cto);if(_dio<=.0){return Bcot(mix(csz,cud,ctt),(1.0-cue)*_din,vec2(.0),.0,_din,cts);}
vec3 cuf=fract(ctc.w*vec3(1.0,7.0,13.0));vec3 cug=vec3(csu,csv)+cuf;float _dip=b_cqu(cug,vec2(9.0,5.5-(2.5*ctx)),csy);float _diq=b_cqu(cug,vec2(17.0,12.0),csy);vec3 cuj=vec3((csu/vec2(ctv))+cuf.xy,cug.z)/ctz.xxy;float cuk=min(cua.x,cua.y);vec2 cul=vec2(-(csu.y),csu.x)/vec2(csw);float _dir=b_cqu(cuj,vec2(1.6,1.2),csy/cua);float _dis=b_cqu(cuj,vec2(4.3,3.1),csy/cua);vec2 cuo=mix(vec2(1.0,.21),vec2(.22,1.0),cty);float cup=cua.x/cua.y;float _dit=b_cqu(cuj,mix(vec2(2.6,2.6/cup),10.0*cuo,cto),csy/cua);float cur=cto*_dit;float _diu=b_cqu(cug,285.0*cuo,csy);float cus=cto*_diu;float _div=b_cqu(cug,vec2(560.0,29.0),csy);float cut=cto*_div;float _diw=b_cqu(cug,mix(vec2(3.7/cua.x),vec2(174.0,144.0),cto),csy);float cuv=cto*_diw;vec2 cuw=(.62*(1.0-cto))*vec2(_dit,cup*_diw);float cux=smoothstep(-.19,.19,cus+(.45*cut))-.5;float cuy=((.22*cur)+(.065*cux))+(.09*cus);float cuz=((.075*cuv)+(.085*cut))*(1.0-(.6*ctx));float cva=(((.55*_dir)+(.24*_dis))+(mix(.35,1.0,cty)*cuy))+cuz;float cvb=(((.39*_dis)-(.36*_dir))+(mix(1.0,.29,cty)*cuy))-cuz;float cvc=cty*((.83*_diq)+(.44*_dis));vec3 cvd=cuj+vec3(cul*(cva+cuw.x),(cvb+cvc)+cuw.y);Bal _dix=b_xv(cvd,vec3(1.0),true);float cvf=(((.33*_dir)+(.2*_dis))+(.095*cur))+(.06*cut);float cvg=(_dip+(.42*_diq))+(.16*_dis);`,
[673,674],
`while(true){if(!loop_init_3){int _diy=cwk;cwk=_diy+1;`,
[676,678],
`int _diz=cwk;if(_diz<2){}else{break;}
{int _dja=cwk;vec3 cvh=floor((cvd+_dix.aj)+(float(1-_dja)*_dix.ak));vec2 _djb=b_wt(cvh);float _djc=b_ww(_djb);float cvj=smoothstep(-.14,.04,cvg+(.22*(.5-_djc)));int _djd=cwk;float _dje=b_cst(cvh,ctb.w);cwi[_djd]=mix(_dje,mix(1.0,clamp(_djc+cvf,.0,1.0),cvj),cto);int _djf=cwk;int _djg=cwk;float _djh=cwi[_djg];vec3 _dji=b_cri(_djh,cta.xyz,ctb.xyz,ctc.xyz,csz);cwj[_djf]=_dji;}
}
float cvk=length(_dix.ak)/max(length(_dix.ak/cua.xxy),1e-5);float cvl=_dix.ag*cvk;float cvm=max(csy.x,csy.y);float cvn=max(.014*cuk,cvm*1.08);float cvo=.5+(.5*smoothstep(.0,cvn,cvl));float _djj=cwi.y;float _djk=cwi.x;float cvp=mix(cue,mix(_djj,_djk,cvo),_dio);float _djl=cwi.x;float _djm=cwi.y;float cvq=_djl-_djm;float cvr=smoothstep(.0,.29,abs(cvq));float cvs=smoothstep(-.27,.25,(_dis+(.58*cur))+(.36*cuv));float cvt=clamp(.21*cuk,.0033,.011)*mix(.32,1.15,cvs);float cvu=cvl/max(cvt,cvm);float _djn=b_ep((.58*cvm)/cvt);float cvv=_dio*_djn;float cvw=(((ctd.z*cvv)*cvr)*mix(.12,1.0,cvs))*((2.0*cvo)-1.0);float cvx=(1.0-smoothstep(.16,1.0,cvu))*((cvq>.0)?cvw:.0);float cvy=(1.0-smoothstep(.1,1.28,cvu))*((cvq<.0)?cvw:.0);vec2 cvz=vec2(dot(_dix.ak.xy,cul),_dix.ak.z)/cua;vec2 cwa=cvz/vec2(max(length(cvz),1e-5));float cwb=mix(1.42,-.94,smoothstep(.18,.56,cvu));float cwc=smoothstep(.2,.55,-(cut)-(.28*cur));float cwd=((((1.0+(.4*cut))+(.12*cur))+(.15*_dis))+(.18*cuv))-(.47*cwc);vec3 _djo=cwj[1];vec3 _djp=cwj[0];vec3 cwe=mix(_djo,_djp,cvo)*cwd;vec3 cwf=mix(cwe,vec3(.86,.75,.58)*cwd,.28*cvx);vec3 cwg=mix(cud,cwf,_dio);float cwh=(_din*(1.0-cvp))*(1.0-(.85*cvx));return Bcot(mix(csz,clamp(cwg,vec3(.0),vec3(1.0)),ctt),cwh,((cwa*cwb)*_din)*cvx,(.86*_din)*cvy,_din,cts);`,
[584,630],
[648,649],
`float _djq=b_yh();float _djr=u.cou[1].w;float _djs=u.ba.w;float _djt=b_cpx(zw*_djq,_djr,_djs);zy=_djt;`,
[649,652],
`float b_zn(float zj,float zk){float _dju=b_zz(zk);bark_shuts=_dju;float _bpw=u.an.x;`,
[631,648],
`vec2 b_cxb(float cwm,float cwn,float cwo,float cwp){bool cxa=false;if(!(cwo<=.0)){cxa=cwo>=1.0;}else{cxa=true;}
bool _djv=cxa;if(_djv){return vec2(mix(cwm,cwn,cwo),cwo);}
float cwu=6.2831855*cwp;float cwv=((.55*sin(3.0*cwu))+(.33*sin((7.0*cwu)+1.3)))+(.12*sin((16.0*cwu)+4.1));float cww=cwo+(((1.1*cwv)*cwo)*(1.0-cwo));float cwx=max(cwm,cww*cww);float cwy=max(cwn,(1.0-cww)*(1.0-cww));float cwz=smoothstep(-.05,.05,cwx-cwy);float _djw=bark_shuts;return mix(vec2(mix(cwm,cwn,cwo),cwo),vec2(mix(cwx,cwy,cwz),cwz),_djw);}
vec2 b_aai(float aaa,float aab,float aac,float aad){float _djx=bark_shuts;if(_djx>.0){vec2 _djy=b_cxb(aaa,aab,aac,aad);return _djy;}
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
`if(true){float _bsy=u.az.z;`,
[914,970],
`bool loop_init_9=true;while(true){if(!loop_init_9){uint _btt=alg;alg=_btt+1u;}
loop_init_9=false;`,
[975,1190],
`float _djz=bark_shuts;float aqu=(((((1.0-smoothstep(1.4,2.35,aqt))*(1.0-smoothstep(.0007,.0016,apl)))*smoothstep(.18,.55,aqk))*app)*apz)*(1.0-_djz);`,
[1191,1369],
`if(true){ayc=axh.z<=.0;`,
[1370,1382],
`Bcot b_cxh(Bcot cxc,float cxd){float cxg=1.0-cxd;return Bcot(cxc.con,cxc.coo*cxg,cxc.cop*cxg,cxc.coq,cxc.cor*cxg,cxc.cos_);`,
[1666,1676],
`vec3 b_cxv(Bch cxi,vec2 cxj,vec3 cxk,vec3 cxl,vec2 cxm){vec2 cxs=vec2(-(cxj.y),cxj.x);vec2 cxt=vec2(dot(cxs,cxi.cb),cxi.bz.x);vec2 cxu=vec2(dot(cxs,cxi.cc),cxi.ca.x);vec3 _dka=b_bez(cxl,cxk,cxi.bx,cxi.by,dot(cxm,cxt),dot(cxm,cxu));return _dka;}
vec2 b_cyf(vec2 cxw){uvec4 cye=uvec4(0u);ivec2 cxy=ivec2(floor(cxw));vec2 cxz=fract(cxw);vec2 cya=(cxz*cxz)*(vec2(3.0)-(2.0*cxz));uvec4 cyb=uvec4(ivec4(cxy.x)+ivec4(0,1,0,1));uvec4 cyc=uvec4(ivec4(cxy.y)+ivec4(0,0,1,1));cye=((cyb*2654435769u)+(cyc*2246822507u))+uvec4(1757159915u);uvec4 _dkb=cye;uvec4 _dkc=cye;cye=(_dkb^(_dkc>>uvec4(16u)))*2146121005u;uvec4 _dkd=cye;uvec4 _dke=cye;cye=(_dkd^(_dke>>uvec4(15u)))*2221713035u;uvec4 _dkf=cye;uvec4 _dkg=cye;cye=_dkf^(_dkg>>uvec4(16u));vec4 cyd=vec4((1.0-cya.x)*(1.0-cya.y),cya.x*(1.0-cya.y),(1.0-cya.x)*cya.y,cya.x*cya.y);uvec4 _dkh=cye;uvec4 _dki=cye;return(vec2(dot(vec4(_dkh&uvec4(4095u)),cyd),dot(vec4(_dki>>uvec4(20u)),cyd))/vec2(4096.0))-vec2(.5);}
vec2 b_cyq(vec3 cyg,vec2 cyh,vec2 cyi,vec2 cyj){float _dkj=b_ep(max(cyj.x*cyh.x,cyj.y*cyh.y));if(_dkj<=.0){return vec2(.0);}
vec3 cyp=cyg*cyh.xxy;vec2 _dkk=b_cyf(cyp.xz);vec2 _dkl=b_cyf(-(cyp.yz));return(1.4*_dkj)*((cyi.x*_dkk)+(cyi.y*_dkl));}
Bcpe b_dac(float cyr,vec2 cys,vec3 cyt,vec2 cyu,vec2 cyv,vec2 cyw,float cyx){Bcpe czz=Bcpe(vec2(.0),.0,.0,1.0,.0);float daa=.0;int dab=0;float czf=max(cyv.x,cyv.y);float czg=length(cys);float czh=max(czg,60.0);vec2 czi=cys/vec2(czh);float czj=max(floor(cyr)-2.0,.0);float czk=max(.0011,2.0*czf);daa=czj;if(czj>.0){czz.cpc=.0;}
czz.cpa=smoothstep(3.0,7.0,cyr)*(1.0-smoothstep(100.0,500.0,czg));bool loop_init_10=true;while(true){if(!loop_init_10){int _dkm=dab;dab=_dkm+1;}
loop_init_10=false;int _dkn=dab;if(_dkn<5){}else{break;}
{int _dko=dab;float czl=czj+float(_dko);if((cyr-czl)<-1.9){break;}
vec3 czm=cyt+((czl+cyx)*vec3(1.31,2.17,.73));vec2 _dkp=b_cyq(czm,vec2(48.0,9.0),cyu,cyv);vec2 _dkq=b_cyq(czm,vec2(150.0,38.0),cyu,cyv);float czn=(1.9*_dkp.x)+dot(_dkq,vec2(1.0,.45));float czo=((czl==.0)?.35:1.0)*smoothstep(.0,160.0,czg);float czp=(((cyr-czl)-.5)-(czo*czn))/length(vec2(czh,150.0*czo));float czq=clamp((czp/czf)+.5,.0,1.0);if(czp>.0){float _dkr=daa;daa=max(_dkr,czl+1.0);}
if(czl==.0){czz.cpc=1.0-czq;}
if(czp<=.0){float czr=clamp(-(czp)/czk,.0,1.0);vec2 _dks=czz.coz;czz.coz=_dks-((((czi*b_cpo)*1.5)*(1.0-(czr*czr)))/vec2(czk));}else{float czs=max(-.002*dot(cyw,czi),.0006);float czt=max(czs,2.2*czf);float czu=clamp(czp/czt,.0,1.0);float _dkt=czz.cpa;czz.cpa=max(_dkt,((1.0-(czu*czu))*czs)/czt);}
}
}
float _dku=daa;vec3 czv=cyt+((_dku+cyx)*vec3(1.31,2.17,.73));float _dkv=daa;czz.cpd=_dkv;float _dkw=czz.cpc;float czw=(1.0-_dkw)*smoothstep(.0,250.0,czg);vec2 _dkx=b_cyq(czv,vec2(420.0,60.0),cyu,cyv);vec2 _dky=b_cyq(czv,vec2(170.0,26.0),cyu,cyv);vec2 _dkz=czz.coz;czz.coz=_dkz+(czw*vec2((.75*_dkx.x)+(.45*_dky.x),.3*_dkx.y));float _dla=daa;vec2 _dlb=b_wt(vec3(_dla,cyx*4096.0,3.0));vec2 _dlc=b_cyq(czv,vec2(30.0,7.0),cyu,cyv);czz.cpb=((1.2*(_dlb.x-.5))+(1.6*_dlc.x))+((.8*czw)*_dkx.x);Bcpe _dld=czz;return _dld;}
vec2 b_dag(vec2 dad){vec2 daf=((dad*dad)*dad)*dad;return daf/vec2(daf.x+daf.y);}
vec2 b_dap(vec3 dah,vec2 dai,vec2 daj){float _dle=b_ep(max(daj.x*dai.x,daj.y*dai.y));if(_dle<=.0){return vec2(.0);}
vec3 dao=dah*dai.xxy;vec2 _dlf=b_cyf(dao.xz);vec2 _dlg=b_cyf(-(dao.yz));return(.72*_dle)*(_dlf+_dlg);}
vec3 b_dax(vec2 daq){vec4 _dlh=b_cqe(daq);vec2 dat=fract(daq);vec2 dau=(dat*dat)*(vec2(3.0)-(2.0*dat));vec2 dav=(6.0*dat)*(vec2(1.0)-dat);vec2 daw=mix(_dlh.xz,_dlh.yw,dau.x);return vec3(mix(daw.x,daw.y,dau.y)-.5,dav.x*mix(_dlh.y-_dlh.x,_dlh.w-_dlh.z,dau.y),dav.y*(daw.y-daw.x));}
vec3 b_dbk(vec3 day,vec2 daz,vec2 dba,vec2 dbb){float _dli=b_ep(max(dbb.x*560.0,dbb.y*470.0));if(_dli<=.0){return vec3(.0);}
vec3 dbh=day*vec3(560.0,560.0,470.0);vec3 _dlj=b_dax(dbh.xz);vec3 dbi=daz.x*_dlj;vec3 _dlk=b_dax(-(dbh.yz));vec3 dbj=daz.y*_dlk;return _dli*vec3(.55*(dbi.x+dbj.x),vec2(.2352,.1974)*vec2((dba.x*dbi.y)-(dba.y*dbj.y),dbi.z-dbj.z));}
float b_dbv(vec3 dbl,float dbm,float dbn,float dbo){float _dll=b_cqu(dbl,vec2(8.0,5.0),vec2(.0));float _dlm=b_cqu(dbl,vec2(19.0,13.0),vec2(.0));float dbt=_dll+(.4*_dlm);float dbu=mix(.35,.02,smoothstep(.1,.8,dbo));return smoothstep(dbu,dbu+.24,(dbt+(.4*(.5-dbm)))+(.12*dbn));}
Bcpj b_ddz(vec3 dbw,vec2 dbx,vec2 dby,vec3 dbz,vec4 dca[4]){float ddp=-1.0;vec2 ddq=vec2(.5);vec3 ddr=vec3(.0);Bcpj dds=Bcpj(vec3(.0),vec2(.0),.0,.0);float ddt=.0;vec3 ddu=vec3(.0);vec4 ddv=vec4(-1.0);vec4 ddw=vec4(.0);int ddx=0;float ddy=.0;float dcg=dca[1].w;float dch=dca[3].x;vec3 dci=dch*vec3(1.0,1.0,1.0+(.5*dca[3].y));float dcj=max(dby.x,dby.y);float _dln=b_ep(dcj/(.25*dch));ddr=dbw;dds=Bcpj(dbz,vec2(.0),.0,.0);if(_dln>.0){vec2 dcl=dby/vec2(dch);vec3 dcm=dbw/dci;vec2 _dlo=b_dap(dcm,vec2(1.7),dcl);vec2 _dlp=b_dap(dcm,vec2(3.4),dcl);vec2 _dlq=b_dap(dcm,vec2(7.0),dcl);vec2 dco=((.8*_dlo)+(.2*_dlp))+(.07*_dlq);vec3 dcp=dcm+vec3(dbx*dco.x,dco.y);ivec3 dcq=ivec3(floor(dcp));float dcr=max(.0055,dcj)/dch;ddw=vec4(dcr);ddr=dcp;bool loop_init_11=true;while(true){if(!loop_init_11){int _dlr=ddx;ddx=_dlr+1;}
loop_init_11=false;int _dls=ddx;if(_dls<27){}else{break;}
{int _dlt=ddx;int _dlu=ddx;int _dlv=ddx;vec3 dcs=vec3((dcq+ivec3(_dlt%3,(_dlu/3)%3,_dlv/9))-ivec3(1));vec2 _dlw=b_wt(dcs);float _dlx=b_ww(_dlw);if(_dlx<dcg){continue;}
vec2 _dly=b_wt(dcs+vec3(101.0,57.0,211.0));vec3 dcw=dcs+vec3(_dlw,_dly.x);float dcx=mix(.45,.98,_dly.y);vec3 dcy=dcp-dcw;float dcz=length(dcy);if(dcz>=(dcx+dcr)){continue;}
if(dcz>=dcx){vec4 _dlz=ddv;ddv=vec4(_dlx,_dlz.xyz);vec4 _dma=ddw;ddw=vec4(dcz-dcx,_dma.xyz);}else{float _dmb=ddp;if(_dlx>_dmb){ddp=_dlx;ddt=dcx-dcz;ddu=dcy/vec3(max(dcz,.0001));ddq=_dlw;ddr=dcw;}
}
}
}
vec3 _dmc=ddr;ddr=_dmc*dci;vec4 _dmd=ddw;vec4 _dme=ddv;float _dmf=ddp;vec4 dda=mix(vec4(dcr),_dmd,greaterThan(_dme,vec4(_dmf)));float ddb=min(min(dda.x,dda.y),min(dda.z,dda.w));vec2 _dmg=b_dap(dcm,vec2(1.1),dcl);float ddd=smoothstep(-.3,.22,_dmg.x);float _dmh=ddp;float dde=(_dmh>=.0)?1.0:.0;float ddf=max(.0014,2.0*dcj);float _dmi=ddt;float ddg=clamp((_dmi*dch)/ddf,.0,1.0);vec3 _dmj=ddu;float _dmk=ddu.z;vec2 ddh=vec2(dot(_dmj.xy,dbx),_dmk);dds.cph=((.85*mix(.18,1.0,ddd))*pow(1.0-(ddb/dcr),1.6))*min(1.0,.0055/dcj);vec2 _dml=b_dag(dbx);vec3 _dmm=b_dbk(dbw,_dml,dbx,dby);vec2 _dmn=ddq;float _dmo=ddq.y;dds.cpg=_dmm.yz+(dde*((.22*(_dmn-vec2(.5)))-(((((ddh*ddd)*mix(.5,1.3,_dmo))*b_cpo)*(1.0-(ddg*ddg)))/vec2(ddf))));vec2 _dmp=b_cyq(dbw+vec3(.035*_dlo.y),vec2(38.0,11.0),_dml,dby);float ddk=_dmp.x;float _dmq=b_ep(dcj*900.0);float ddl=(smoothstep(.05,.25,_dlo.x)*_dmq)*(1.0-smoothstep(.0,.035,abs(ddk)));float _dmr=ddq.y;vec2 _dms=b_cyq(dbw,vec2(75.0,48.0),_dml,dby);dds.cpi=(((1.5*(_dmr-.5))+(1.7*_dms.x))+_dmm.x)-(1.8*ddl);}
float ddm=1.0-dcg;if(_dln>.0){float _dmt=ddp;float _dmu=ddp;float ddn=(_dmu>=.0)?clamp((_dmt-dcg)/max(ddm,.0001),.0,1.0):.0;float _dmv=ddy;vec3 _dmw=ddr;float _dmx=ddq.x;float _dmy=b_dbv(_dmw,ddn,_dmx-.5,dcg);ddy=_dmv+(_dln*((.34*(1.0-ddn))+(.72*_dmy)));}
if(_dln<1.0){float ddo=b_cpp*(1.0-(dcg*dcg));float _dmz=ddy;float _dna=b_dbv(dbw,ddo,.0,dcg);ddy=_dmz+((1.0-_dln)*((.34*(1.0-ddo))+(.72*_dna)));}
float _dnb=ddy;vec3 _dnc=b_cri(clamp(1.0-_dnb,.0,1.0),dca[0].xyz,dca[1].xyz,dca[2].xyz,dbz);dds.cpf=_dnc;vec2 _dnd=dds.cpg;dds.cpg=_dnd*_dln;float _dne=dds.cpi;dds.cpi=_dne*_dln;float _dnf=dds.cph;dds.cph=mix(b_cpq*ddm,_dnf,_dln);Bcpj _dng=dds;return _dng;}
Bcoy b_dgn(Bcm dea,vec3 deb,float dec,vec4 ded,vec2 dee,int def,Bch deg,vec3 deh,vec3 dei,vec3 dej,vec3 dek,vec2 del,float dem,vec3 den,vec3 deo,vec4 dep[4]){Bcpe dgh=Bcpe(vec2(.0),.0,.0,.0,.0);bool dgi=false;vec2 dgj=vec2(.0);int dgk=0;Bcpj dgl=Bcpj(vec3(.0),vec2(.0),.0,.0);Bcoy dgm=Bcoy(Bcm(vec3(.0),.0,.0,vec4(.0)),vec3(.0),.0);vec2 dfg=normalize(deb.yz);vec2 dfh=dfg*dec;vec2 dfi=vec2(-(dfg.y),dfg.x);vec3 dfj=vec3(dfh,deb.x)+fract(dep[2].w*vec3(1.0,7.0,13.0));float _dnh=b_ez(dfg);float dfl=float(uvec2(textureSize(bark_atlas_a,0).xy).x);float dfm=log2(max(1.0,max(del.x/dee.x,del.y/dee.y)*dfl));float _dni=b_aau(ded,_dnh,def,dfm);float dfo=clamp(dem/b_cpk,.0,1.0);float dfp=((dfo*b_cpl)*(.05-_dni))-(1.1*(1.0-dfo));dgh=Bcpe(vec2(.0),(b_cpm*smoothstep(.0,2.0,dfp))*mix(.8,1.2,smoothstep(3.0,7.0,dfp)),.0,1.0-smoothstep(.0,1.0,dfp),max(dfp,.0));float _dnj=b_ep(max(del.x,del.y)/.007);if(dfp>-.35){dgi=_dnj>.0;}else{dgi=false;}
bool _dnk=dgi;if(_dnk){bool loop_init_12=true;while(true){if(!loop_init_12){int _dnl=dgk;dgk=_dnl+1;}
loop_init_12=false;int _dnm=dgk;if(_dnm<4){}else{break;}
{int _dnn=dgk;int _dno=dgk;int _dnp=dgk;vec2 dfs=vec2(float(_dnn&1),float((_dno+1)&1))*float(1-(_dnp&2));vec4 dft=ded+(.0015*vec4((dfi.x*dfs.x)/dee.x,dfs.y/dee.y,(dfi.y*dfs.x)/dee.x,dfs.y/dee.y));vec2 _dnq=dgj;float _dnr=b_aau(dft,_dnh,def,dfm);dgj=_dnq-((((dfs*_dnr)*dfo)*b_cpl)/vec2(2.0*.0015));}
}
vec3 dfu=normalize(vec3(.0,1.0,.0)-(deh*deh.y));vec3 dfv=cross(dfu,deh);float dfw=sign((dot(deg.bx,dfv)*dot(dfi,deg.cb))+(dot(deg.by,dfv)*dot(dfi,deg.cc)));vec2 dfx=vec2(dfw*dot(dek,dfv),dot(dek,dfu))/vec2(max(dot(dek,deh),.15));vec2 dfy=vec2(dfw*dot(dej,dfv),dot(dej,dfu))/vec2(max(dot(dej,deh),.15*length(dej)));vec2 _dns=dgj;float dfz=clamp(1.0+((dot(_dns,dfy)*dem)/(dfo*b_cpl)),.25,2.0);vec2 _dnt=dgj;vec2 _dnu=dgj;vec2 dga=del/mix(vec2(1.0),vec2(dfz),abs(_dnt)/vec2(max(length(_dnu),1.0)));vec2 _dnv=dgj;float _dnw=b_ep(b_cpn*dot(abs(_dnv),dga));float dgb=_dnj*_dnw;if(dgb>.0){vec2 _dnx=dgj;vec2 _dny=b_dag(dfi);Bcpe _dnz=b_dac(dfp,_dnx,vec3(dfh,deb.x),_dny,dga,dfx,dep[2].w);float _doa=dgh.cpa;float _dob=dgh.cpc;float _doc=dgh.cpd;dgh=Bcpe(dgb*_dnz.coz,mix(_doa,_dnz.cpa,dgb),dgb*_dnz.cpb,mix(_dob,_dnz.cpc,dgb),mix(_doc,_dnz.cpd,dgb));}
}
dgl=Bcpj(deo,vec2(.0),.0,.0);float _dod=dgh.cpc;if(_dod>.0){Bcpj _doe=b_ddz(dfj,dfi,del,deo,dep);dgl=_doe;}
vec3 _dof=dgl.cpf;vec3 dgd=clamp((_dof+den)-deo,vec3(.0),vec3(1.0));dgm=Bcoy(dea,den,.0);float _dog=dgh.cpc;dgm.cov.ci=normalize(mix(dea.ci,deh,mix(.55,.85,_dog)));vec3 _doh=dgm.cov.ci;float _doi=dgh.cpc;vec2 _doj=dgl.cpg;vec2 _dok=dgh.coz;vec3 _dol=b_cxv(deg,dfh,dei,_doh,(_doi*_doj)+_dok);dgm.cov.ci=_dol;float _dom=dgm.cov.cl.z;dgm.cov.cl.z=_dom*.25;float _don=dgh.cpd;float dge=clamp(_don/5.0,.0,1.0);vec3 dgf=mix(den,vec3(dot(den,vec3(.2126,.7152,.0722))),.12+(.38*dge))*mix(1.0,.74,dge);float dgg=mix(1.0,.45,smoothstep(5.5,10.3,dfp));float _doo=dgh.cpb;float _dop=dgl.cpi;float _doq=dgh.cpc;dgm.cow=mix((dgf*dgg)*(1.0+(.3*_doo)),dgd*(1.0+(.27*_dop)),_doq);float _dor=dgh.cpc;float _dos=dgl.cph;float _dot=dgh.cpa;dgm.cox=max((.8*_dor)*_dos,.62*_dot);Bcoy _dou=dgm;return _dou;}
Bcm b_dgu(Bcm dgo,Bcm dgp,float dgq){if(dgq>=1.0){return dgp;}
return Bcm(normalize(mix(dgo.ci,dgp.ci,dgq)),dgo.cj,dgo.ck,mix(dgo.cl,dgp.cl,dgq));}
Bcot b_dhb(Bcot dgv,Bcoy dgw,float dgx){return Bcot(mix(dgv.con,dgw.cow,dgx),dgv.coo,dgv.cop,mix(dgv.coq,dgw.cox,dgx),mix(dgv.cor,1.0,dgx),mix(dgv.cos_,1.0,dgx));`,
[1381,1415],
`Bcot dhh=Bcot(vec3(.0),.0,vec2(.0),.0,.0,.0);bool bdr=false;float bdp=.0;vec3 dhi=vec3(.5,.0,.0);bool bds=false;`,
[1416,1417],
`bool dhj=false;bool dhk=false;bool dhl=false;`,
[1419,1454],
`float _dov=u.aw.x;vec4 _e94[4]=u.cou;float _dow=b_csm(baw,_dov,_e94);`,
[1454,1455],
`float bbk=max(_dow,_cao);`,
[1455,1463],
`float bbo=bbk*_cav;`,
[1464,1483],
`if(b_dv){bdk=bbk>.0;`,
[1484,1523],
`Bcm _dox=b_arm(ban.bt,_cby,baw,bao,bav,bbk*_cbz,mix(.32,_caq,bbk),int(_cca),_ccb.xy,ban.bs,mix(1.0,bbs,bbk),_cau,bbo,_ccc,_ccd);bdn=_dox;if(bbk<1.0){Bcm _ccf=bdn;`,
[1526,1531],
`if(bbk<=.0){Bcz _cck=bdo;`,
[1532,1540],
`float _doy=u.cou[1].w;if(_doy>.0){bdr=_cba<1.0;`,
[1554,1557],
`if(_ccz){vec4 dhc[4]=u.cou;float _doz=u.aw.x;Bcot _dpa=b_cwl(bay,ban.bt.x,baw,_doz,bap,bbj,dhc[0],dhc[1],dhc[2],dhc[3]);dhh=_dpa;}
float _dpb=u.cou[1].w;bdp=_dpb;`,
[1540,1547],
`float _dpc=dhh.cos_;if(!(max(_dpc,_cba)<1.0)){float _cdz=u.ao.x;bds=_cdz!=.0;}else{bds=true;}
bool _cdb=bds;if(_cdb){float _cct=bdj.x;`,
[1548,1552],
`dhi=_ccx;}
vec3 dhd=dhi;`,
[1552,1553],
`dhj=_ccy>.0;}else{dhj=false;}
bool _dpd=dhj;if(_dpd){float _cda=u.az.y;dhk=_cda>.0;}else{dhk=false;}
bool _dpe=dhk;if(_dpe){float _cdc=u.az.z;`,
[1563,1571],
`Bcot _dpf=dhh;Bcot _dpg=b_cxh(_dpf,_cba);dhh=_dpg;float _dph=dhh.cor;if(_dph>.0){float _dpi=dhh.coo;float _dpj=b_crl(_dpi);`,
[1622,1623],
`bdn.ci=normalize(mix(bav,_cen,_dpj));vec3 _dpk=bdn.ci;vec2 _dpl=dhh.cop;vec3 _dpm=b_cxv(bao,bay,ban.bs,_dpk,_dpl);bdn.ci=_dpm;`,
[1613,1614],
`float _dpn=dhh.cor;float _dpo=b_crs(_cei,_dpj,_dpn);bdn.cl.z=_dpo;`,
[1574,1575],
`bdn.cj=_cdk*_dpj;`,
[1608,1609],
`bdn.ck=mix(1.0,_cee,_dpj);vec2 _dpp=bdq;bdq=_dpp*_dpj;`,
[1652,1653],
`bdi.dc=mix(1.0,_cfi,_dpj);}
if(_cba>.0){Bcm _cev=bdn;`,
[1653,1654],
[1645,1646],
`float _dpq=u.bc.y;vec2 _dpr=b_he(_cfc,_dpq);uint _dps=u.bi.x;vec4 _dpt=u.bg;vec4 _cdp=u.bh;vec4 _dpu=u.am;vec4 _dpv=u.av;float _dpw=u.aw.x;if(!(_dpw>.0)){float _dpx=u.aw.z;dhl=_dpx>.0;}else{dhl=true;}
bool _dpy=dhl;vec4 _e580[4]=u.cou;Bcoy _dpz=b_dgn(_cev,ban.bt,baw,_cfj,_dpr,int(_dps),bao,bav,ban.bs,_dpt.xyz-ban.bs,_cdp.xyz,bap,bbo,bbj,_dpy?_dpv.xyz:_dpu.xyz,_e580);Bcm _cff=bdn;Bcm _dqa=b_dgu(_cff,_dpz.cov,_cba);bdn=_dqa;Bcot _dqb=dhh;Bcot _dqc=b_dhb(_dqb,_dpz,_cba);dhh=_dqc;}
`,
[1571,1572],
`vec3 _dqd=b_ayk(bbj,vec3(bci,_cdi,dhd.y));bdt=_dqd;float _dqe=dhh.cor;if(_dqe>.0){vec3 _dqf=dhh.con;float _dqg=bdq.x;vec3 _dqh=b_ayk(_dqf,vec3(bci,_dqg,.0));vec3 _cdm=bdt;float _dqi=dhh.cos_;bdt=mix(_cdm,_dqh,_dqi);}
`,
[1576,1577],
`float bcj=max(_cdl,.0);`,
[1599,1600],
`float bck=max(-(_cea),.0);vec3 _cdn=bdt;float bcl=dot(_cdn,vec3(.2126,.7152,.0722));vec3 _cdr=bdt;vec4 _cdo=u.as;vec3 bcm=(vec3(bcl)-_cdr)+_cdo.xyz;vec4 _cdq=u.bh;float bcn=smoothstep(-.45,.65,-(dot(bav,_cdq.xyz)));vec4 _dqj=u.bh;float bco=clamp(.5-(.5*dot(bav,_dqj.xyz)),.0,1.0);`,
[1587,1588],
`vec3 _dqk=bdt;`,
[1589,1596],
`vec3 bcq=((_dqk+((_cds.xyz*_cdt)*bck))+(((_cdu.xyz*_cdv)+(bcm*_cdw))*bcj))+((_cdx.xyz*_cdy)*bcp);float _dql=u.ao.x;bdu=_dql*((2.0*dhd.x)-1.0);float _cec=bdu;float _dqm=dhh.coo;float _dqn=b_crl(_dqm);bdu=_cec*_dqn;float _dqo=bdn.cj;float bcr=smoothstep(-.18,.14,_dqo);`,
[1601,1602],
`bdv=dhd.z;float _ceb=bdv;float _dqp=dhh.cos_;bdv=_ceb*(1.0-_dqp);float _ces=bdv;float _dqq=bdu;vec3 bct=vec3(1.0+((.1*bbm)*_ces))+(((_dqq*mix(.28,.62,bcr))*mix(1.0,.45,bcs))*vec3(.32,.27,.19));`,
[1606,1608],
[1626,1627],
[1609,1611],
`Baf _dqr=b_azp(bbp,baw,bav,_ced,bck,_ceo,bbq,_cef,bci,ban.bv.x,bay,ban.bt.x,bap,_ceg);float bcw=_dqr.ad;float _dqs=bdn.cl.z;`,
[1614,1617],
`float bcx=(1.0+_dqs)+(((.6*_cej)*smoothstep(.0,.02,_cek))*_cel);float _cem=bdg;vec3 bcy=clamp((((bcq*bct)*_cem)*bcx)*_dqr.aa,vec3(.0),vec3(1.0))*(1.0-(.28*bcw));vec3 bcz=mix(bcy,_dqr.ab,_dqr.ac);if(_dqr.ac>.001){vec3 bda=normalize(bav+vec3(.0,.48,.0));vec3 _dqt=bdn.ci;bdn.ci=normalize(mix(_dqt,bda,.52*_dqr.ac));`,
[1624,1626],
`float _dqu=bdn.ck;`,
[1627,1628],
`bdw=_dqu*(1.0-(_cep*bdb));`,
[1629,1631],
`float _dqv=bdv;float bdc=((.018*_ceq)*_cer)*_dqv;`,
[1633,1636],
`Bcm _dqw=bdn;`,
[1637,1639],
`float _dqx=b_bae(_dqw,_cew,_cex,_cai,_cah,bci,bcw);bdx=_dqx;float _cez=bdx;bdx=mix(_cez,.95,.85*_dqr.ac);float _dqy=dhh.cor;if(_dqy>.0){float _cfg=bdx;float _dqz=dhh.coo;bdx=clamp(_cfg-(.19*_dqz),.0,1.0);float _cfh=bdw;float _dra=dhh.coq;bdw=_cfh*(1.0-_dra);}
`,
[1643,1645],
[1647,1648],
`float _drb=b_ff(_cfb,_cfe);float _drc=u.an.x;float bde=(_drb*smoothstep(.015,.032,_drc))*(1.0-smoothstep(.08,.35,bbs));Bcm _drd=bdn;float _dre=bdx;float _drf=bdw;float _drg=bdi.dc;vec4 _drh=bdi.db;`,
[1654,1655],
`Bcz bdf=Bcz(_drd,bcz,_dre,bci,_drf,bdd,_drg,bde,_drh,_cfk,abs(bao.ce)+abs(bao.cf),_dqr.ac);if(bbk<1.0){Bcz _cfl=bdo;Bcz _dri=b_bam(_cfl,bdf,bbk);return _dri;`,
[1659,1667],
[1676,1809],
`mat4x4 tree_bark(vec3 biq,vec4 bir,vec3 bis,vec3 bit,vec3 biu,mat4x4 biv,mat4x4 biw,mat4x4 bix,mat4x4 biy,mat4x4 biz,mat4x4 dhm){vec3 bjy=vec3(.0);`,
[1810,1813],
`u=Bbq(biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],biz[0],biz[1],biz[2],biz[3],vec4(bit,1.0),vec4(biu,.0),uvec4(0u),bjk,bjk,bjk,bjk,bjk,bjk,bjk,vec4[4](dhm[0],dhm[1],dhm[2],dhm[3]));`,
[1814,1876]];
