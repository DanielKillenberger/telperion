/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const MARKS: readonly (string | [number, number])[] = [[0,12],
`struct Bcor{vec3 col;float com;vec2 con;float coo;float cop;float coq;`,
[11,42],
`vec4 cos_[4];`,
[42,88],
`struct Bcow{Bcm cot;vec3 cou;float cov;};struct Bcpc{vec2 cox;float coy;float coz;float cpa;float cpb;};struct Bcph{vec3 cpd;vec2 cpe;float cpf;float cpg;`,
[87,99],
`const bool b_dv=true;`,
[100,102],
`const float b_cpi=.036;const float b_cpj=22.0;const float b_cpk=.75;const float b_cpl=3.0;const float b_cpm=.002;const float b_cpn=.453;const float b_cpo=.11;float bark_shuts=.0;Bbq u=Bbq(vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),uvec4(0u),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4(.0),vec4[4](vec4(.0),vec4(.0),vec4(.0),vec4(.0)));`,
[103,140],
`float _dhm=bark_shuts;if(_dhm>.0){float _dhn=bark_shuts;return mix(ey,clamp(((ew.x*ew.x)-.27)/.46,.0,1.0),_dhn);}
`,
[140,449],
`float b_cpv(float cpp,float cpq,float cpr){float _dho=b_tw(cpp);return(_dho*smoothstep(.0,.1,cpq))*(1.0-smoothstep(.0,.08,cpr));`,
[448,488],
`vec4 b_cqc(vec2 cpw){uvec4 cqb=uvec4(0u);ivec2 cpy=ivec2(floor(cpw));uvec4 cpz=uvec4(ivec4(cpy.x)+ivec4(0,1,0,1));uvec4 cqa=uvec4(ivec4(cpy.y)+ivec4(0,0,1,1));cqb=((cpz*2654435769u)+(cqa*2246822507u))+uvec4(1757159915u);uvec4 _dhp=cqb;uvec4 _dhq=cqb;cqb=(_dhp^(_dhq>>uvec4(16u)))*2146121005u;uvec4 _dhr=cqb;uvec4 _dhs=cqb;cqb=(_dhr^(_dhs>>uvec4(15u)))*2221713035u;uvec4 _dht=cqb;uvec4 _dhu=cqb;cqb=_dht^(_dhu>>uvec4(16u));uvec4 _dhv=cqb;return vec4(_dhv&uvec4(4095u))/vec4(4096.0);}
float b_cqj(vec2 cqd){vec4 _dhw=b_cqc(cqd);vec2 cqg=fract(cqd);vec2 cqh=(cqg*cqg)*(vec2(3.0)-(2.0*cqg));vec2 cqi=mix(_dhw.xz,_dhw.yw,cqh.x);return mix(cqi.x,cqi.y,cqh.y)-.5;}
float b_cqs(vec3 cqk,vec2 cql,vec2 cqm){float _dhx=b_ep(max(cqm.x*cql.x,cqm.y*cql.y));if(_dhx<=.0){return .0;}
vec3 cqr=cqk*cql.xxy;float _dhy=b_cqj(cqr.xz);float _dhz=b_cqj(-(cqr.yz));return(.72*_dhx)*(_dhy+_dhz);`,
[487,582],
`vec3 b_crg(float cqt,vec3 cqu,vec3 cqv,vec3 cqw,vec3 cqx){float crd=cqt*3.0;vec3 cre=mix(cqu,cqv,smoothstep(.0,1.0,crd));vec3 crf=mix(cre,cqw,smoothstep(1.0,2.0,crd));return mix(crf,cqx,smoothstep(2.0,3.0,crd));}
float b_crj(float crh){return 1.0-(.96*smoothstep(.08,.74,crh));}
float b_crq(float crk,float crl,float crm){return(crk*crl)*(1.0-((.8*crm)*smoothstep(.1,.57,-(crk))));}
float b_csc(float crr,float crs,float crt,vec4 cru){vec2 csa=vec2(.006,.022);bool csb=false;if(crs>.0){csb=crs<.022;}else{csb=false;}
bool _dia=csb;if(_dia){float crz=max(.003,crs);csa=vec2(max(.0015,crz*.27272728),crz);}
float _dib=csa.x;float _dic=csa.y;return(crt*smoothstep(_dib,_dic,crr))*smoothstep(.0,.002,min(cru.x,cru.w));}
float b_csk(float csd,float cse,vec4 csf[4]){bool csj=false;if(!(cse<=.0)){csj=cse>=.022;}else{csj=true;}
bool _did=csj;if(_did){return .0;}
float _die=b_csc(csd,cse,csf[1].w,csf[3]);return _die*(1.0-smoothstep(.012,.022,cse));}
float b_csr(vec3 csl,float csm){float _dif=b_cqs(csl,vec2(.23,.17),vec2(.0));vec2 _dig=b_ws(csl);float _dih=b_wv(_dig);float csq=_dih/max(csm*(1.0+(1.4*_dif)),.0001);return(csq<1.0)?(floor(3.0*sqrt(csq))/3.0):1.0;}
Bcor b_cwj(vec2 css,float cst,float csu,float csv,vec2 csw,vec3 csx,vec4 csy,vec4 csz,vec4 cta,vec4 ctb){vec2 cwg=vec2(.0);vec3 cwh[2]=vec3[2](vec3(.0),vec3(.0));int cwi=0;float ctm=smoothstep(.0,.08,csy.w);float ctn=mix(smoothstep(.0,.05,csz.w),csz.w,ctm);float _dii=b_csc(csu,csv,ctn,ctb);if(_dii<=.0){return Bcor(csx,.0,vec2(.0),.0,.0,.0);}
float ctp=mix(ctn,min(1.0,csz.w/max(csy.w,.0001)),ctm);float ctq=(_dii*ctp)/ctn;float ctr=ctn/ctp;float cts=csu/ctb.w;float ctt=mix(.5,1.0,smoothstep(.006,.036,csu));float ctu=ctb.x*(.3+(.7*smoothstep(2.5,20.0,cts)));float ctv=smoothstep(4.0,16.0,ctb.y);float ctw=ctm*(1.0-smoothstep(.0,1.1,ctb.y));vec2 ctx=ctu*vec2((1.0+(3.0*csy.w))*(1.0-(.53*ctv)),1.0+ctb.y);vec2 cty=vec2(ctx.x*ctt,ctx.y);float ctz=max(csw.x,csw.y)/min(cty.x,cty.y);float _dij=b_ep(ctz);vec3 cub=mix(mix(csx,((csy.xyz+(3.0*csz.xyz))+(5.0*cta.xyz))/vec3(9.0),csz.w),((csy.xyz+(2.0*(csz.xyz+cta.xyz)))+csx)/vec3(6.0),ctm);float cuc=mix(1.0-(.5185185*csz.w),.5,ctm);if(_dij<=.0){return Bcor(mix(csx,cub,ctr),(1.0-cuc)*_dii,vec2(.0),.0,_dii,ctq);}
vec3 cud=fract(cta.w*vec3(1.0,7.0,13.0));vec3 cue=vec3(css,cst)+cud;float _dik=b_cqs(cue,vec2(9.0,5.5-(2.5*ctv)),csw);float _dil=b_cqs(cue,vec2(17.0,12.0),csw);vec3 cuh=vec3((css/vec2(ctt))+cud.xy,cue.z)/ctx.xxy;float cui=min(cty.x,cty.y);vec2 cuj=vec2(-(css.y),css.x)/vec2(csu);float _dim=b_cqs(cuh,vec2(1.6,1.2),csw/cty);float _din=b_cqs(cuh,vec2(4.3,3.1),csw/cty);vec2 cum=mix(vec2(1.0,.21),vec2(.22,1.0),ctw);float cun=cty.x/cty.y;float _dio=b_cqs(cuh,mix(vec2(2.6,2.6/cun),10.0*cum,ctm),csw/cty);float cup=ctm*_dio;float _dip=b_cqs(cue,285.0*cum,csw);float cuq=ctm*_dip;float _diq=b_cqs(cue,vec2(560.0,29.0),csw);float cur=ctm*_diq;float _dir=b_cqs(cue,mix(vec2(3.7/cty.x),vec2(174.0,144.0),ctm),csw);float cut=ctm*_dir;vec2 cuu=(.62*(1.0-ctm))*vec2(_dio,cun*_dir);float cuv=smoothstep(-.19,.19,cuq+(.45*cur))-.5;float cuw=((.22*cup)+(.065*cuv))+(.09*cuq);float cux=((.075*cut)+(.085*cur))*(1.0-(.6*ctv));float cuy=(((.55*_dim)+(.24*_din))+(mix(.35,1.0,ctw)*cuw))+cux;float cuz=(((.39*_din)-(.36*_dim))+(mix(1.0,.29,ctw)*cuw))-cux;float cva=ctw*((.83*_dil)+(.44*_din));vec3 cvb=cuh+vec3(cuj*(cuy+cuu.x),(cuz+cva)+cuu.y);Bal _dis=b_xu(cvb,vec3(1.0),true);float cvd=(((.33*_dim)+(.2*_din))+(.095*cup))+(.06*cur);float cve=(_dik+(.42*_dil))+(.16*_din);`,
[670,671],
`while(true){if(!loop_init_3){int _dit=cwi;cwi=_dit+1;`,
[673,675],
`int _diu=cwi;if(_diu<2){}else{break;}
{int _div=cwi;vec3 cvf=floor((cvb+_dis.aj)+(float(1-_div)*_dis.ak));vec2 _diw=b_ws(cvf);float _dix=b_wv(_diw);float cvh=smoothstep(-.14,.04,cve+(.22*(.5-_dix)));int _diy=cwi;float _diz=b_csr(cvf,csz.w);cwg[_diy]=mix(_diz,mix(1.0,clamp(_dix+cvd,.0,1.0),cvh),ctm);int _dja=cwi;int _djb=cwi;float _djc=cwg[_djb];vec3 _djd=b_crg(_djc,csy.xyz,csz.xyz,cta.xyz,csx);cwh[_dja]=_djd;}
}
float cvi=length(_dis.ak)/max(length(_dis.ak/cty.xxy),1e-5);float cvj=_dis.ag*cvi;float cvk=max(csw.x,csw.y);float cvl=max(.014*cui,cvk*1.08);float cvm=.5+(.5*smoothstep(.0,cvl,cvj));float _dje=cwg.y;float _djf=cwg.x;float cvn=mix(cuc,mix(_dje,_djf,cvm),_dij);float _djg=cwg.x;float _djh=cwg.y;float cvo=_djg-_djh;float cvp=smoothstep(.0,.29,abs(cvo));float cvq=smoothstep(-.27,.25,(_din+(.58*cup))+(.36*cut));float cvr=clamp(.21*cui,.0033,.011)*mix(.32,1.15,cvq);float cvs=cvj/max(cvr,cvk);float _dji=b_ep((.58*cvk)/cvr);float cvt=_dij*_dji;float cvu=(((ctb.z*cvt)*cvp)*mix(.12,1.0,cvq))*((2.0*cvm)-1.0);float cvv=(1.0-smoothstep(.16,1.0,cvs))*((cvo>.0)?cvu:.0);float cvw=(1.0-smoothstep(.1,1.28,cvs))*((cvo<.0)?cvu:.0);vec2 cvx=vec2(dot(_dis.ak.xy,cuj),_dis.ak.z)/cty;vec2 cvy=cvx/vec2(max(length(cvx),1e-5));float cvz=mix(1.42,-.94,smoothstep(.18,.56,cvs));float cwa=smoothstep(.2,.55,-(cur)-(.28*cup));float cwb=((((1.0+(.4*cur))+(.12*cup))+(.15*_din))+(.18*cut))-(.47*cwa);vec3 _djj=cwh[1];vec3 _djk=cwh[0];vec3 cwc=mix(_djj,_djk,cvm)*cwb;vec3 cwd=mix(cwc,vec3(.86,.75,.58)*cwb,.28*cvv);vec3 cwe=mix(cub,cwd,_dij);float cwf=(_dii*(1.0-cvn))*(1.0-(.85*cvv));return Bcor(mix(csx,clamp(cwe,vec3(.0),vec3(1.0)),ctr),cwf,((cvy*cvz)*_dii)*cvv,(.86*_dii)*cvw,_dii,ctq);`,
[581,646],
`float _djl=b_yg();float _djm=u.cos_[1].w;float _djn=u.ba.w;float _djo=b_cpv(zv*_djl,_djm,_djn);zx=_djo;`,
[646,649],
`vec2 b_cwz(float cwk,float cwl,float cwm,float cwn){bool cwy=false;if(!(cwm<=.0)){cwy=cwm>=1.0;}else{cwy=true;}
bool _djp=cwy;if(_djp){return vec2(mix(cwk,cwl,cwm),cwm);}
float cws=6.2831855*cwn;float cwt=((.55*sin(3.0*cws))+(.33*sin((7.0*cws)+1.3)))+(.12*sin((16.0*cws)+4.1));float cwu=cwm+(((1.1*cwt)*cwm)*(1.0-cwm));float cwv=max(cwk,cwu*cwu);float cww=max(cwl,(1.0-cwu)*(1.0-cwu));float cwx=smoothstep(-.05,.05,cwv-cww);float _djq=bark_shuts;return mix(vec2(mix(cwk,cwl,cwm),cwm),vec2(mix(cwv,cww,cwx),cwx),_djq);}
vec2 b_aah(float zz,float aaa,float aab,float aac){float _djr=bark_shuts;if(_djr>.0){vec2 _djs=b_cwz(zz,aaa,aab,aac);return _djs;}
return vec2(mix(zz,aaa,aab),aab);`,
[650,670],
[698,699],
`while(true){if(!loop_init_4){int _bqo=abl;abl=_bqo+1;`,
[701,703],
[675,698],
[832,833],
`while(true){if(!loop_init_5){int _bqw=acf;acf=_bqw+1;`,
[835,837],
[703,832],
[841,842],
`while(true){if(!loop_init_6){int _bsa=ahr;ahr=_bsa+1;`,
[844,846],
[837,841],
[855,856],
`while(true){if(!loop_init_7){int _bsc=ahs;ahs=_bsc+1;`,
[858,860],
[846,855],
[967,968],
`while(true){if(!loop_init_8){int _bsg=aht;aht=_bsg+1;`,
[970,972],
[860,910],
`if(true){float _bsw=u.az.z;`,
[911,967],
`bool loop_init_9=true;while(true){if(!loop_init_9){uint _btr=alf;alf=_btr+1u;}
loop_init_9=false;`,
[972,1187],
`float _djt=bark_shuts;float aqt=(((((1.0-smoothstep(1.4,2.35,aqs))*(1.0-smoothstep(.0007,.0016,apk)))*smoothstep(.18,.55,aqj))*apo)*apy)*(1.0-_djt);`,
[1188,1366],
`if(true){ayb=axg.z<=.0;`,
[1367,1379],
`Bcor b_cxf(Bcor cxa,float cxb){float cxe=1.0-cxb;return Bcor(cxa.col,cxa.com*cxe,cxa.con*cxe,cxa.coo,cxa.cop*cxe,cxa.coq);`,
[1663,1673],
`vec3 b_cxt(Bch cxg,vec2 cxh,vec3 cxi,vec3 cxj,vec2 cxk){vec2 cxq=vec2(-(cxh.y),cxh.x);vec2 cxr=vec2(dot(cxq,cxg.cb),cxg.bz.x);vec2 cxs=vec2(dot(cxq,cxg.cc),cxg.ca.x);vec3 _dju=b_bey(cxj,cxi,cxg.bx,cxg.by,dot(cxk,cxr),dot(cxk,cxs));return _dju;}
vec2 b_cyd(vec2 cxu){uvec4 cyc=uvec4(0u);ivec2 cxw=ivec2(floor(cxu));vec2 cxx=fract(cxu);vec2 cxy=(cxx*cxx)*(vec2(3.0)-(2.0*cxx));uvec4 cxz=uvec4(ivec4(cxw.x)+ivec4(0,1,0,1));uvec4 cya=uvec4(ivec4(cxw.y)+ivec4(0,0,1,1));cyc=((cxz*2654435769u)+(cya*2246822507u))+uvec4(1757159915u);uvec4 _djv=cyc;uvec4 _djw=cyc;cyc=(_djv^(_djw>>uvec4(16u)))*2146121005u;uvec4 _djx=cyc;uvec4 _djy=cyc;cyc=(_djx^(_djy>>uvec4(15u)))*2221713035u;uvec4 _djz=cyc;uvec4 _dka=cyc;cyc=_djz^(_dka>>uvec4(16u));vec4 cyb=vec4((1.0-cxy.x)*(1.0-cxy.y),cxy.x*(1.0-cxy.y),(1.0-cxy.x)*cxy.y,cxy.x*cxy.y);uvec4 _dkb=cyc;uvec4 _dkc=cyc;return(vec2(dot(vec4(_dkb&uvec4(4095u)),cyb),dot(vec4(_dkc>>uvec4(20u)),cyb))/vec2(4096.0))-vec2(.5);}
vec2 b_cyo(vec3 cye,vec2 cyf,vec2 cyg,vec2 cyh){float _dkd=b_ep(max(cyh.x*cyf.x,cyh.y*cyf.y));if(_dkd<=.0){return vec2(.0);}
vec3 cyn=cye*cyf.xxy;vec2 _dke=b_cyd(cyn.xz);vec2 _dkf=b_cyd(-(cyn.yz));return(1.4*_dkd)*((cyg.x*_dke)+(cyg.y*_dkf));}
Bcpc b_daa(float cyp,vec2 cyq,vec3 cyr,vec2 cys,vec2 cyt,vec2 cyu,float cyv){Bcpc czx=Bcpc(vec2(.0),.0,.0,1.0,.0);float czy=.0;int czz=0;float czd=max(cyt.x,cyt.y);float cze=length(cyq);float czf=max(cze,60.0);vec2 czg=cyq/vec2(czf);float czh=max(floor(cyp)-2.0,.0);float czi=max(.0011,2.0*czd);czy=czh;if(czh>.0){czx.cpa=.0;}
czx.coy=smoothstep(3.0,7.0,cyp)*(1.0-smoothstep(100.0,500.0,cze));bool loop_init_10=true;while(true){if(!loop_init_10){int _dkg=czz;czz=_dkg+1;}
loop_init_10=false;int _dkh=czz;if(_dkh<5){}else{break;}
{int _dki=czz;float czj=czh+float(_dki);if((cyp-czj)<-1.9){break;}
vec3 czk=cyr+((czj+cyv)*vec3(1.31,2.17,.73));vec2 _dkj=b_cyo(czk,vec2(48.0,9.0),cys,cyt);vec2 _dkk=b_cyo(czk,vec2(150.0,38.0),cys,cyt);float czl=(1.9*_dkj.x)+dot(_dkk,vec2(1.0,.45));float czm=((czj==.0)?.35:1.0)*smoothstep(.0,160.0,cze);float czn=(((cyp-czj)-.5)-(czm*czl))/length(vec2(czf,150.0*czm));float czo=clamp((czn/czd)+.5,.0,1.0);if(czn>.0){float _dkl=czy;czy=max(_dkl,czj+1.0);}
if(czj==.0){czx.cpa=1.0-czo;}
if(czn<=.0){float czp=clamp(-(czn)/czi,.0,1.0);vec2 _dkm=czx.cox;czx.cox=_dkm-((((czg*b_cpm)*1.5)*(1.0-(czp*czp)))/vec2(czi));}else{float czq=max(-.002*dot(cyu,czg),.0006);float czr=max(czq,2.2*czd);float czs=clamp(czn/czr,.0,1.0);float _dkn=czx.coy;czx.coy=max(_dkn,((1.0-(czs*czs))*czq)/czr);}
}
}
float _dko=czy;vec3 czt=cyr+((_dko+cyv)*vec3(1.31,2.17,.73));float _dkp=czy;czx.cpb=_dkp;float _dkq=czx.cpa;float czu=(1.0-_dkq)*smoothstep(.0,250.0,cze);vec2 _dkr=b_cyo(czt,vec2(420.0,60.0),cys,cyt);vec2 _dks=b_cyo(czt,vec2(170.0,26.0),cys,cyt);vec2 _dkt=czx.cox;czx.cox=_dkt+(czu*vec2((.75*_dkr.x)+(.45*_dks.x),.3*_dkr.y));float _dku=czy;vec2 _dkv=b_ws(vec3(_dku,cyv*4096.0,3.0));vec2 _dkw=b_cyo(czt,vec2(30.0,7.0),cys,cyt);czx.coz=((1.2*(_dkv.x-.5))+(1.6*_dkw.x))+((.8*czu)*_dkr.x);Bcpc _dkx=czx;return _dkx;}
vec2 b_dae(vec2 dab){vec2 dad=((dab*dab)*dab)*dab;return dad/vec2(dad.x+dad.y);}
vec2 b_dan(vec3 daf,vec2 dag,vec2 dah){float _dky=b_ep(max(dah.x*dag.x,dah.y*dag.y));if(_dky<=.0){return vec2(.0);}
vec3 dam=daf*dag.xxy;vec2 _dkz=b_cyd(dam.xz);vec2 _dla=b_cyd(-(dam.yz));return(.72*_dky)*(_dkz+_dla);}
vec3 b_dav(vec2 dao){vec4 _dlb=b_cqc(dao);vec2 dar=fract(dao);vec2 das=(dar*dar)*(vec2(3.0)-(2.0*dar));vec2 dat=(6.0*dar)*(vec2(1.0)-dar);vec2 dau=mix(_dlb.xz,_dlb.yw,das.x);return vec3(mix(dau.x,dau.y,das.y)-.5,dat.x*mix(_dlb.y-_dlb.x,_dlb.w-_dlb.z,das.y),dat.y*(dau.y-dau.x));}
vec3 b_dbi(vec3 daw,vec2 dax,vec2 day,vec2 daz){float _dlc=b_ep(max(daz.x*560.0,daz.y*470.0));if(_dlc<=.0){return vec3(.0);}
vec3 dbf=daw*vec3(560.0,560.0,470.0);vec3 _dld=b_dav(dbf.xz);vec3 dbg=dax.x*_dld;vec3 _dle=b_dav(-(dbf.yz));vec3 dbh=dax.y*_dle;return _dlc*vec3(.55*(dbg.x+dbh.x),vec2(.2352,.1974)*vec2((day.x*dbg.y)-(day.y*dbh.y),dbg.z-dbh.z));}
float b_dbt(vec3 dbj,float dbk,float dbl,float dbm){float _dlf=b_cqs(dbj,vec2(8.0,5.0),vec2(.0));float _dlg=b_cqs(dbj,vec2(19.0,13.0),vec2(.0));float dbr=_dlf+(.4*_dlg);float dbs=mix(.35,.02,smoothstep(.1,.8,dbm));return smoothstep(dbs,dbs+.24,(dbr+(.4*(.5-dbk)))+(.12*dbl));}
Bcph b_ddx(vec3 dbu,vec2 dbv,vec2 dbw,vec3 dbx,vec4 dby[4]){float ddn=-1.0;vec2 ddo=vec2(.5);vec3 ddp=vec3(.0);Bcph ddq=Bcph(vec3(.0),vec2(.0),.0,.0);float ddr=.0;vec3 dds=vec3(.0);vec4 ddt=vec4(-1.0);vec4 ddu=vec4(.0);int ddv=0;float ddw=.0;float dce=dby[1].w;float dcf=dby[3].x;vec3 dcg=dcf*vec3(1.0,1.0,1.0+(.5*dby[3].y));float dch=max(dbw.x,dbw.y);float _dlh=b_ep(dch/(.25*dcf));ddp=dbu;ddq=Bcph(dbx,vec2(.0),.0,.0);if(_dlh>.0){vec2 dcj=dbw/vec2(dcf);vec3 dck=dbu/dcg;vec2 _dli=b_dan(dck,vec2(1.7),dcj);vec2 _dlj=b_dan(dck,vec2(3.4),dcj);vec2 _dlk=b_dan(dck,vec2(7.0),dcj);vec2 dcm=((.8*_dli)+(.2*_dlj))+(.07*_dlk);vec3 dcn=dck+vec3(dbv*dcm.x,dcm.y);ivec3 dco=ivec3(floor(dcn));float dcp=max(.0055,dch)/dcf;ddu=vec4(dcp);ddp=dcn;bool loop_init_11=true;while(true){if(!loop_init_11){int _dll=ddv;ddv=_dll+1;}
loop_init_11=false;int _dlm=ddv;if(_dlm<27){}else{break;}
{int _dln=ddv;int _dlo=ddv;int _dlp=ddv;vec3 dcq=vec3((dco+ivec3(_dln%3,(_dlo/3)%3,_dlp/9))-ivec3(1));vec2 _dlq=b_ws(dcq);float _dlr=b_wv(_dlq);if(_dlr<dce){continue;}
vec2 _dls=b_ws(dcq+vec3(101.0,57.0,211.0));vec3 dcu=dcq+vec3(_dlq,_dls.x);float dcv=mix(.45,.98,_dls.y);vec3 dcw=dcn-dcu;float dcx=length(dcw);if(dcx>=(dcv+dcp)){continue;}
if(dcx>=dcv){vec4 _dlt=ddt;ddt=vec4(_dlr,_dlt.xyz);vec4 _dlu=ddu;ddu=vec4(dcx-dcv,_dlu.xyz);}else{float _dlv=ddn;if(_dlr>_dlv){ddn=_dlr;ddr=dcv-dcx;dds=dcw/vec3(max(dcx,.0001));ddo=_dlq;ddp=dcu;}
}
}
}
vec3 _dlw=ddp;ddp=_dlw*dcg;vec4 _dlx=ddu;vec4 _dly=ddt;float _dlz=ddn;vec4 dcy=mix(vec4(dcp),_dlx,greaterThan(_dly,vec4(_dlz)));float dcz=min(min(dcy.x,dcy.y),min(dcy.z,dcy.w));vec2 _dma=b_dan(dck,vec2(1.1),dcj);float ddb=smoothstep(-.3,.22,_dma.x);float _dmb=ddn;float ddc=(_dmb>=.0)?1.0:.0;float ddd=max(.0014,2.0*dch);float _dmc=ddr;float dde=clamp((_dmc*dcf)/ddd,.0,1.0);vec3 _dmd=dds;float _dme=dds.z;vec2 ddf=vec2(dot(_dmd.xy,dbv),_dme);ddq.cpf=((.85*mix(.18,1.0,ddb))*pow(1.0-(dcz/dcp),1.6))*min(1.0,.0055/dch);vec2 _dmf=b_dae(dbv);vec3 _dmg=b_dbi(dbu,_dmf,dbv,dbw);vec2 _dmh=ddo;float _dmi=ddo.y;ddq.cpe=_dmg.yz+(ddc*((.22*(_dmh-vec2(.5)))-(((((ddf*ddb)*mix(.5,1.3,_dmi))*b_cpm)*(1.0-(dde*dde)))/vec2(ddd))));vec2 _dmj=b_cyo(dbu+vec3(.035*_dli.y),vec2(38.0,11.0),_dmf,dbw);float ddi=_dmj.x;float _dmk=b_ep(dch*900.0);float ddj=(smoothstep(.05,.25,_dli.x)*_dmk)*(1.0-smoothstep(.0,.035,abs(ddi)));float _dml=ddo.y;vec2 _dmm=b_cyo(dbu,vec2(75.0,48.0),_dmf,dbw);ddq.cpg=(((1.5*(_dml-.5))+(1.7*_dmm.x))+_dmg.x)-(1.8*ddj);}
float ddk=1.0-dce;if(_dlh>.0){float _dmn=ddn;float _dmo=ddn;float ddl=(_dmo>=.0)?clamp((_dmn-dce)/max(ddk,.0001),.0,1.0):.0;float _dmp=ddw;vec3 _dmq=ddp;float _dmr=ddo.x;float _dms=b_dbt(_dmq,ddl,_dmr-.5,dce);ddw=_dmp+(_dlh*((.34*(1.0-ddl))+(.72*_dms)));}
if(_dlh<1.0){float ddm=b_cpn*(1.0-(dce*dce));float _dmt=ddw;float _dmu=b_dbt(dbu,ddm,.0,dce);ddw=_dmt+((1.0-_dlh)*((.34*(1.0-ddm))+(.72*_dmu)));}
float _dmv=ddw;vec3 _dmw=b_crg(clamp(1.0-_dmv,.0,1.0),dby[0].xyz,dby[1].xyz,dby[2].xyz,dbx);ddq.cpd=_dmw;vec2 _dmx=ddq.cpe;ddq.cpe=_dmx*_dlh;float _dmy=ddq.cpg;ddq.cpg=_dmy*_dlh;float _dmz=ddq.cpf;ddq.cpf=mix(b_cpo*ddk,_dmz,_dlh);Bcph _dna=ddq;return _dna;}
Bcow b_dgl(Bcm ddy,vec3 ddz,float dea,vec4 deb,vec2 dec,int ded,Bch dee,vec3 def,vec3 deg,vec3 deh,vec3 dei,vec2 dej,float dek,vec3 del,vec3 dem,vec4 den[4]){Bcpc dgf=Bcpc(vec2(.0),.0,.0,.0,.0);bool dgg=false;vec2 dgh=vec2(.0);int dgi=0;Bcph dgj=Bcph(vec3(.0),vec2(.0),.0,.0);Bcow dgk=Bcow(Bcm(vec3(.0),.0,.0,vec4(.0)),vec3(.0),.0);vec2 dfe=normalize(ddz.yz);vec2 dff=dfe*dea;vec2 dfg=vec2(-(dfe.y),dfe.x);vec3 dfh=vec3(dff,ddz.x)+fract(den[2].w*vec3(1.0,7.0,13.0));float _dnb=b_ez(dfe);float dfj=float(uvec2(textureSize(bark_atlas_a,0).xy).x);float dfk=log2(max(1.0,max(dej.x/dec.x,dej.y/dec.y)*dfj));float _dnc=b_aat(deb,_dnb,ded,dfk);float dfm=clamp(dek/b_cpi,.0,1.0);float dfn=((dfm*b_cpj)*(.05-_dnc))-(1.1*(1.0-dfm));dgf=Bcpc(vec2(.0),(b_cpk*smoothstep(.0,2.0,dfn))*mix(.8,1.2,smoothstep(3.0,7.0,dfn)),.0,1.0-smoothstep(.0,1.0,dfn),max(dfn,.0));float _dnd=b_ep(max(dej.x,dej.y)/.007);if(dfn>-.35){dgg=_dnd>.0;}else{dgg=false;}
bool _dne=dgg;if(_dne){bool loop_init_12=true;while(true){if(!loop_init_12){int _dnf=dgi;dgi=_dnf+1;}
loop_init_12=false;int _dng=dgi;if(_dng<4){}else{break;}
{int _dnh=dgi;int _dni=dgi;int _dnj=dgi;vec2 dfq=vec2(float(_dnh&1),float((_dni+1)&1))*float(1-(_dnj&2));vec4 dfr=deb+(.0015*vec4((dfg.x*dfq.x)/dec.x,dfq.y/dec.y,(dfg.y*dfq.x)/dec.x,dfq.y/dec.y));vec2 _dnk=dgh;float _dnl=b_aat(dfr,_dnb,ded,dfk);dgh=_dnk-((((dfq*_dnl)*dfm)*b_cpj)/vec2(2.0*.0015));}
}
vec3 dfs=normalize(vec3(.0,1.0,.0)-(def*def.y));vec3 dft=cross(dfs,def);float dfu=sign((dot(dee.bx,dft)*dot(dfg,dee.cb))+(dot(dee.by,dft)*dot(dfg,dee.cc)));vec2 dfv=vec2(dfu*dot(dei,dft),dot(dei,dfs))/vec2(max(dot(dei,def),.15));vec2 dfw=vec2(dfu*dot(deh,dft),dot(deh,dfs))/vec2(max(dot(deh,def),.15*length(deh)));vec2 _dnm=dgh;float dfx=clamp(1.0+((dot(_dnm,dfw)*dek)/(dfm*b_cpj)),.25,2.0);vec2 _dnn=dgh;vec2 _dno=dgh;vec2 dfy=dej/mix(vec2(1.0),vec2(dfx),abs(_dnn)/vec2(max(length(_dno),1.0)));vec2 _dnp=dgh;float _dnq=b_ep(b_cpl*dot(abs(_dnp),dfy));float dfz=_dnd*_dnq;if(dfz>.0){vec2 _dnr=dgh;vec2 _dns=b_dae(dfg);Bcpc _dnt=b_daa(dfn,_dnr,vec3(dff,ddz.x),_dns,dfy,dfv,den[2].w);float _dnu=dgf.coy;float _dnv=dgf.cpa;float _dnw=dgf.cpb;dgf=Bcpc(dfz*_dnt.cox,mix(_dnu,_dnt.coy,dfz),dfz*_dnt.coz,mix(_dnv,_dnt.cpa,dfz),mix(_dnw,_dnt.cpb,dfz));}
}
dgj=Bcph(dem,vec2(.0),.0,.0);float _dnx=dgf.cpa;if(_dnx>.0){Bcph _dny=b_ddx(dfh,dfg,dej,dem,den);dgj=_dny;}
vec3 _dnz=dgj.cpd;vec3 dgb=clamp((_dnz+del)-dem,vec3(.0),vec3(1.0));dgk=Bcow(ddy,del,.0);float _doa=dgf.cpa;dgk.cot.ci=normalize(mix(ddy.ci,def,mix(.55,.85,_doa)));vec3 _dob=dgk.cot.ci;float _doc=dgf.cpa;vec2 _dod=dgj.cpe;vec2 _doe=dgf.cox;vec3 _dof=b_cxt(dee,dff,deg,_dob,(_doc*_dod)+_doe);dgk.cot.ci=_dof;float _dog=dgk.cot.cl.z;dgk.cot.cl.z=_dog*.25;float _doh=dgf.cpb;float dgc=clamp(_doh/5.0,.0,1.0);vec3 dgd=mix(del,vec3(dot(del,vec3(.2126,.7152,.0722))),.12+(.38*dgc))*mix(1.0,.74,dgc);float dge=mix(1.0,.45,smoothstep(5.5,10.3,dfn));float _doi=dgf.coz;float _doj=dgj.cpg;float _dok=dgf.cpa;dgk.cou=mix((dgd*dge)*(1.0+(.3*_doi)),dgb*(1.0+(.27*_doj)),_dok);float _dol=dgf.cpa;float _dom=dgj.cpf;float _don=dgf.coy;dgk.cov=max((.8*_dol)*_dom,.62*_don);Bcow _doo=dgk;return _doo;}
Bcm b_dgs(Bcm dgm,Bcm dgn,float dgo){if(dgo>=1.0){return dgn;}
return Bcm(normalize(mix(dgm.ci,dgn.ci,dgo)),dgm.cj,dgm.ck,mix(dgm.cl,dgn.cl,dgo));}
Bcor b_dgz(Bcor dgt,Bcow dgu,float dgv){return Bcor(mix(dgt.col,dgu.cou,dgv),dgt.com,dgt.con,mix(dgt.coo,dgu.cov,dgv),mix(dgt.cop,1.0,dgv),mix(dgt.coq,1.0,dgv));`,
[1378,1412],
`Bcor dhf=Bcor(vec3(.0),.0,vec2(.0),.0,.0,.0);bool bdq=false;float bdo=.0;vec3 dhg=vec3(.5,.0,.0);bool bdr=false;`,
[1413,1414],
`bool dhh=false;bool dhi=false;bool dhj=false;`,
[1416,1451],
`float _dop=u.aw.x;vec4 _e94[4]=u.cos_;float _doq=b_csk(bav,_dop,_e94);`,
[1451,1452],
`float bbj=max(_doq,_cam);`,
[1452,1460],
`float bbn=bbj*_cat;`,
[1461,1470],
`bark_shuts=_cay;`,
[1470,1480],
`if(b_dv){bdj=bbj>.0;`,
[1481,1520],
`Bcm _dor=b_arl(bam.bt,_cbw,bav,ban,bau,bbj*_cbx,mix(.32,_cao,bbj),int(_cby),_cbz.xy,bam.bs,mix(1.0,bbr,bbj),_cas,bbn,_cca,_ccb);bdm=_dor;if(bbj<1.0){Bcm _ccd=bdm;`,
[1523,1528],
`if(bbj<=.0){Bcz _cci=bdn;`,
[1529,1537],
`float _dos=u.cos_[1].w;if(_dos>.0){bdq=_cay<1.0;`,
[1551,1554],
`if(_ccx){vec4 dha[4]=u.cos_;float _dot=u.aw.x;Bcor _dou=b_cwj(bax,bam.bt.x,bav,_dot,bao,bbi,dha[0],dha[1],dha[2],dha[3]);dhf=_dou;}
float _dov=u.cos_[1].w;bdo=_dov;`,
[1537,1544],
`float _dow=dhf.coq;if(!(max(_dow,_cay)<1.0)){float _cdx=u.ao.x;bdr=_cdx!=.0;}else{bdr=true;}
bool _ccz=bdr;if(_ccz){float _ccr=bdi.x;`,
[1545,1549],
`dhg=_ccv;}
vec3 dhb=dhg;`,
[1549,1550],
`dhh=_ccw>.0;}else{dhh=false;}
bool _dox=dhh;if(_dox){float _ccy=u.az.y;dhi=_ccy>.0;}else{dhi=false;}
bool _doy=dhi;if(_doy){float _cda=u.az.z;`,
[1560,1568],
`Bcor _doz=dhf;Bcor _dpa=b_cxf(_doz,_cay);dhf=_dpa;float _dpb=dhf.cop;if(_dpb>.0){float _dpc=dhf.com;float _dpd=b_crj(_dpc);`,
[1619,1620],
`bdm.ci=normalize(mix(bau,_cel,_dpd));vec3 _dpe=bdm.ci;vec2 _dpf=dhf.con;vec3 _dpg=b_cxt(ban,bax,bam.bs,_dpe,_dpf);bdm.ci=_dpg;`,
[1610,1611],
`float _dph=dhf.cop;float _dpi=b_crq(_ceg,_dpd,_dph);bdm.cl.z=_dpi;`,
[1571,1572],
`bdm.cj=_cdi*_dpd;`,
[1605,1606],
`bdm.ck=mix(1.0,_cec,_dpd);vec2 _dpj=bdp;bdp=_dpj*_dpd;`,
[1649,1650],
`bdh.dc=mix(1.0,_cfg,_dpd);}
if(_cay>.0){Bcm _cet=bdm;`,
[1650,1651],
[1642,1643],
`float _dpk=u.bc.y;vec2 _dpl=b_he(_cfa,_dpk);uint _dpm=u.bi.x;vec4 _dpn=u.bg;vec4 _cdn=u.bh;vec4 _dpo=u.am;vec4 _dpp=u.av;float _dpq=u.aw.x;if(!(_dpq>.0)){float _dpr=u.aw.z;dhj=_dpr>.0;}else{dhj=true;}
bool _dps=dhj;vec4 _e581[4]=u.cos_;Bcow _dpt=b_dgl(_cet,bam.bt,bav,_cfh,_dpl,int(_dpm),ban,bau,bam.bs,_dpn.xyz-bam.bs,_cdn.xyz,bao,bbn,bbi,_dps?_dpp.xyz:_dpo.xyz,_e581);Bcm _cfd=bdm;Bcm _dpu=b_dgs(_cfd,_dpt.cot,_cay);bdm=_dpu;Bcor _dpv=dhf;Bcor _dpw=b_dgz(_dpv,_dpt,_cay);dhf=_dpw;}
`,
[1568,1569],
`vec3 _dpx=b_ayj(bbi,vec3(bch,_cdg,dhb.y));bds=_dpx;float _dpy=dhf.cop;if(_dpy>.0){vec3 _dpz=dhf.col;float _dqa=bdp.x;vec3 _dqb=b_ayj(_dpz,vec3(bch,_dqa,.0));vec3 _cdk=bds;float _dqc=dhf.coq;bds=mix(_cdk,_dqb,_dqc);}
`,
[1573,1574],
`float bci=max(_cdj,.0);`,
[1596,1597],
`float bcj=max(-(_cdy),.0);vec3 _cdl=bds;float bck=dot(_cdl,vec3(.2126,.7152,.0722));vec3 _cdp=bds;vec4 _cdm=u.as;vec3 bcl=(vec3(bck)-_cdp)+_cdm.xyz;vec4 _cdo=u.bh;float bcm=smoothstep(-.45,.65,-(dot(bau,_cdo.xyz)));vec4 _dqd=u.bh;float bcn=clamp(.5-(.5*dot(bau,_dqd.xyz)),.0,1.0);`,
[1584,1585],
`vec3 _dqe=bds;`,
[1586,1593],
`vec3 bcp=((_dqe+((_cdq.xyz*_cdr)*bcj))+(((_cds.xyz*_cdt)+(bcl*_cdu))*bci))+((_cdv.xyz*_cdw)*bco);float _dqf=u.ao.x;bdt=_dqf*((2.0*dhb.x)-1.0);float _cea=bdt;float _dqg=dhf.com;float _dqh=b_crj(_dqg);bdt=_cea*_dqh;float _dqi=bdm.cj;float bcq=smoothstep(-.18,.14,_dqi);`,
[1598,1599],
`bdu=dhb.z;float _cdz=bdu;float _dqj=dhf.coq;bdu=_cdz*(1.0-_dqj);float _ceq=bdu;float _dqk=bdt;vec3 bcs=vec3(1.0+((.1*bbl)*_ceq))+(((_dqk*mix(.28,.62,bcq))*mix(1.0,.45,bcr))*vec3(.32,.27,.19));`,
[1603,1605],
[1623,1624],
[1606,1608],
`Baf _dql=b_azo(bbo,bav,bau,_ceb,bcj,_cem,bbp,_ced,bch,bam.bv.x,bax,bam.bt.x,bao,_cee);float bcv=_dql.ad;float _dqm=bdm.cl.z;`,
[1611,1614],
`float bcw=(1.0+_dqm)+(((.6*_ceh)*smoothstep(.0,.02,_cei))*_cej);float _cek=bdf;vec3 bcx=clamp((((bcp*bcs)*_cek)*bcw)*_dql.aa,vec3(.0),vec3(1.0))*(1.0-(.28*bcv));vec3 bcy=mix(bcx,_dql.ab,_dql.ac);if(_dql.ac>.001){vec3 bcz=normalize(bau+vec3(.0,.48,.0));vec3 _dqn=bdm.ci;bdm.ci=normalize(mix(_dqn,bcz,.52*_dql.ac));`,
[1621,1623],
`float _dqo=bdm.ck;`,
[1624,1625],
`bdv=_dqo*(1.0-(_cen*bda));`,
[1626,1628],
`float _dqp=bdu;float bdb=((.018*_ceo)*_cep)*_dqp;`,
[1630,1633],
`Bcm _dqq=bdm;`,
[1634,1636],
`float _dqr=b_bad(_dqq,_ceu,_cev,_cag,_caf,bch,bcv);bdw=_dqr;float _cex=bdw;bdw=mix(_cex,.95,.85*_dql.ac);float _dqs=dhf.cop;if(_dqs>.0){float _cfe=bdw;float _dqt=dhf.com;bdw=clamp(_cfe-(.19*_dqt),.0,1.0);float _cff=bdv;float _dqu=dhf.coo;bdv=_cff*(1.0-_dqu);}
`,
[1640,1642],
[1644,1645],
`float _dqv=b_ff(_cez,_cfc);float _dqw=u.an.x;float bdd=(_dqv*smoothstep(.015,.032,_dqw))*(1.0-smoothstep(.08,.35,bbr));Bcm _dqx=bdm;float _dqy=bdw;float _dqz=bdv;float _dra=bdh.dc;vec4 _drb=bdh.db;`,
[1651,1652],
`Bcz bde=Bcz(_dqx,bcy,_dqy,bch,_dqz,bdc,_dra,bdd,_drb,_cfi,abs(ban.ce)+abs(ban.cf),_dql.ac);if(bbj<1.0){Bcz _cfj=bdn;Bcz _drc=b_bal(_cfj,bde,bbj);return _drc;`,
[1656,1664],
[1673,1806],
`mat4x4 tree_bark(vec3 bip,vec4 biq,vec3 bir,vec3 bis,vec3 bit,mat4x4 biu,mat4x4 biv,mat4x4 biw,mat4x4 bix,mat4x4 biy,mat4x4 dhk){vec3 bjx=vec3(.0);`,
[1807,1810],
`u=Bbq(biu[0],biu[1],biu[2],biu[3],biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],vec4(bis,1.0),vec4(bit,.0),uvec4(0u),bjj,bjj,bjj,bjj,bjj,bjj,bjj,vec4[4](dhk[0],dhk[1],dhk[2],dhk[3]));`,
[1811,1873]];
