/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const MARKS: readonly (string | [number, number])[] = [[0, 12],
`struct Bbkh{bkb:vec3f,
bkc:f32,
bkd:vec2f,
bke:f32,
bkf:f32,
bkg:f32,`,
[5, 6],
[12, 42],
`bki:array<vec4f,4>,`,
[5, 6],
[43, 88],
`struct Bbkm{bkj:Bcm,
bkk:vec3f,
bkl:f32,`,
[5, 6],
`struct Bbks{bkn:vec2f,
bko:f32,
bkp:f32,
bkq:f32,
bkr:f32,`,
[5, 6],
`struct Bbkx{bkt:vec3f,
bku:vec2f,
bkv:f32,
bkw:f32,`,
[5, 6],
[88, 95],
`const b_dr:f32=1040f;const b_ds:f32=-1048f;const b_dt:f32=.8f;const b_du:vec3f=vec3f(.86f,1f,.46f);const b_dv:bool=true;const b_dw:vec2<i32>=vec2<i32>(1i,0i);const b_dx:vec2<i32>=vec2<i32>(5i,5i);const b_bky:f32=.036f;const b_bkz:f32=22f;const b_bla:f32=.75f;const b_blb:f32=3f;const b_blc:f32=.002f;const b_bld:f32=.453f;const b_ble:f32=.11f;var<private>bark_shuts:f32=0f;var<private>u:Bbq;@group(0)@binding(0)`,
[96, 104],
`fn b_ez(ew:vec2f)->f32{let ey=smoothstep(.36f,.64f,ew.x*ew.x);let _e8=bark_shuts;if(_e8>0f){let _e20=bark_shuts;return mix(ey,saturate(((ew.x*ew.x)-.27f)/.46f),_e20);}
return ey;}`,
[105, 150],
`fn b_bll(blf:f32,blg:f32,blh:f32)->f32{let _e3=b_tw(blf);return(_e3*smoothstep(0f,.1f,blg))*(1f-smoothstep(0f,.08f,blh));}`,
[150, 159],
`fn b_bls(blm:vec2f)->vec4f{var blr:vec4<u32>;let blo=vec2<i32>(floor(blm));let blp=bitcast<vec4<u32>>(vec4(blo.x)+vec4<i32>(0i,1i,0i,1i));let blq=bitcast<vec4<u32>>(vec4(blo.y)+vec4<i32>(0i,0i,1i,1i));blr=((blp*2654435769u)+(blq*2246822507u))+vec4(1757159915u);let _e30=blr;let _e31=blr;blr=(_e30^(_e31>>vec4(16u)))*2146121005u;let _e38=blr;let _e39=blr;blr=(_e38^(_e39>>vec4(15u)))*2221713035u;let _e46=blr;let _e47=blr;blr=_e46^(_e47>>vec4(16u));let _e52=blr;return vec4f(_e52&vec4(4095u))/vec4(4096f);}
fn b_blz(blt:vec2f)->f32{let _e1=b_bls(blt);let blw=fract(blt);let blx=(blw*blw)*(vec2(3f)-(2f*blw));let bly=mix(_e1.xz,_e1.yw,blx.x);return mix(bly.x,bly.y,blx.y)-.5f;}
fn b_bmi(bma:vec3f,bmb:vec2f,bmc:vec2f)->f32{let _e10=b_ep(max(bmc.x*bmb.x,bmc.y*bmb.y));if(_e10<=0f){return 0f;}
let bmh=bma*bmb.xxy;let _e19=b_blz(bmh.xz);let _e22=b_blz(-(bmh.yz));return(.72f*_e10)*(_e19+_e22);}`,
[159, 176],
`fn b_bmw(bmj:f32,bmk:vec3f,bml:vec3f,bmm:vec3f,bmn:vec3f)->vec3f{let bmt=bmj*3f;let bmu=mix(bmk,bml,smoothstep(0f,1f,bmt));let bmv=mix(bmu,bmm,smoothstep(1f,2f,bmt));return mix(bmv,bmn,smoothstep(2f,3f,bmt));}
fn b_bmz(bmx:f32)->f32{return 1f-(.96f*smoothstep(.08f,.74f,bmx));}
fn b_bng(bna:f32,bnb:f32,bnc:f32)->f32{return(bna*bnb)*(1f-((.8f*bnc)*smoothstep(.1f,.57f,-(bna))));}
fn b_bns(bnh:f32,bni:f32,bnj:f32,bnk:vec4f)->f32{var bnq:vec2f=vec2f(.006f,.022f);var bnr:bool;if(bni>0f){bnr=bni<.022f;}else{bnr=false;}
let _e15=bnr;if _e15{let bnp=max(.003f,bni);bnq=vec2f(max(.0015f,bnp*.27272728f),bnp);}
let _e24=bnq.x;let _e26=bnq.y;return(bnj*smoothstep(_e24,_e26,bnh))*smoothstep(0f,.002f,min(bnk.x,bnk.w));}
fn b_boa(bnt:f32,bnu:f32,bnv:array<vec4f,4>)->f32{var bnz:bool;if!(bnu<=0f){bnz=bnu>=.022f;}else{bnz=true;}
let _e11=bnz;if _e11{return 0f;}
let _e16=b_bns(bnt,bnu,bnv[1].w,bnv[3]);return _e16*(1f-smoothstep(.012f,.022f,bnu));}
fn b_boh(bob:vec3f,boc:f32)->f32{let _e7=b_bmi(bob,vec2f(.23f,.17f),vec2(0f));let _e8=b_ws(bob);let _e9=b_wv(_e8);let bog=_e9/max(boc*(1f+(1.4f*_e7)),.0001f);return select(1f,floor(3f*sqrt(bog))/3f,bog<1f);}
fn b_brz(boi:vec2f,boj:f32,bok:f32,bol:f32,bom:vec2f,bon:vec3f,boo:vec4f,bop:vec4f,boq:vec4f,bor:vec4f)->Bbkh{var brw:vec2f=vec2(0f);var brx:array<vec3f,2>;var bry:i32=0i;let bpc=smoothstep(0f,.08f,boo.w);let bpd=mix(smoothstep(0f,.05f,bop.w),bop.w,bpc);let _e20=b_bns(bok,bol,bpd,bor);if(_e20<=0f){return Bbkh(bon,0f,vec2(0f),0f,0f,0f);}
let bpf=mix(bpd,min(1f,bop.w/max(boo.w,.0001f)),bpc);let bpg=(_e20*bpf)/bpd;let bph=bpd/bpf;let bpi=bok/bor.w;let bpj=mix(.5f,1f,smoothstep(.006f,.036f,bok));let bpk=bor.x*(.3f+(.7f*smoothstep(2.5f,20f,bpi)));let bpl=smoothstep(4f,16f,bor.y);let bpm=bpc*(1f-smoothstep(0f,1.1f,bor.y));let bpn=bpk*vec2f((1f+(3f*boo.w))*(1f-(.53f*bpl)),1f+bor.y);let bpo=vec2f(bpn.x*bpj,bpn.y);let bpp=max(bom.x,bom.y)/min(bpo.x,bpo.y);let _e95=b_ep(bpp);let bpr=mix(mix(bon,((boo.xyz+(3f*bop.xyz))+(5f*boq.xyz))/vec3(9f),bop.w),((boo.xyz+(2f*(bop.xyz+boq.xyz)))+bon)/vec3(6f),bpc);let bps=mix(1f-(.5185185f*bop.w),.5f,bpc);if(_e95<=0f){return Bbkh(mix(bon,bpr,bph),(1f-bps)*_e20,vec2(0f),0f,_e20,bpg);}
let bpt=fract(boq.w*vec3f(1f,7f,13f));let bpu=vec3f(boi,boj)+bpt;let _e154=b_bmi(bpu,vec2f(9f,5.5f-(2.5f*bpl)),bom);let _e158=b_bmi(bpu,vec2f(17f,12f),bom);let bpx=vec3f((boi/vec2(bpj))+bpt.xy,bpu.z)/bpn.xxy;let bpy=min(bpo.x,bpo.y);let bpz=vec2f(-(boi.y),boi.x)/vec2(bok);let _e180=b_bmi(bpx,vec2f(1.6f,1.2f),bom/bpo);let _e185=b_bmi(bpx,vec2f(4.3f,3.1f),bom/bpo);let bqc=mix(vec2f(1f,.21f),vec2f(.22f,1f),bpm);let bqd=bpo.x/bpo.y;let _e204=b_bmi(bpx,mix(vec2f(2.6f,2.6f/bqd),10f*bqc,bpc),bom/bpo);let bqf=bpc*_e204;let _e208=b_bmi(bpu,285f*bqc,bom);let bqg=bpc*_e208;let _e213=b_bmi(bpu,vec2f(560f,29f),bom);let bqh=bpc*_e213;let _e223=b_bmi(bpu,mix(vec2(3.7f/bpo.x),vec2f(174f,144f),bpc),bom);let bqj=bpc*_e223;let bqk=(.62f*(1f-bpc))*vec2f(_e204,bqd*_e223);let bql=smoothstep(-.19f,.19f,bqg+(.45f*bqh))-.5f;let bqm=((.22f*bqf)+(.065f*bql))+(.09f*bqg);let bqn=((.075f*bqj)+(.085f*bqh))*(1f-(.6f*bpl));let bqo=(((.55f*_e180)+(.24f*_e185))+(mix(.35f,1f,bpm)*bqm))+bqn;let bqp=(((.39f*_e185)-(.36f*_e180))+(mix(1f,.29f,bpm)*bqm))-bqn;let bqq=bpm*((.83f*_e158)+(.44f*_e185));let bqr=bpx+vec3f(bpz*(bqo+bqk.x),(bqp+bqq)+bqk.y);let _e297=b_xu(bqr,vec3(1f),true);let bqt=(((.33f*_e180)+(.2f*_e185))+(.095f*bqf))+(.06f*bqh);let bqu=(_e154+(.42f*_e158))+(.16f*_e185);loop{let _e321=bry;if(_e321<2i){}else{break;}
{let _e326=bry;let bqv=floor((bqr+_e297.aj)+(f32(1i-_e326)*_e297.ak));let _e334=b_ws(bqv);let _e335=b_wv(_e334);let bqx=smoothstep(-.14f,.04f,bqu+(.22f*(.5f-_e335)));let _e344=bry;let _e347=b_boh(bqv,bop.w);brw[_e344]=mix(_e347,mix(1f,saturate(_e335+bqt),bqx),bpc);let _e353=bry;let _e355=bry;let _e357=brw[_e355];let _e361=b_bmw(_e357,boo.xyz,bop.xyz,boq.xyz,bon);brx[_e353]=_e361;}
continuing{let _e363=bry;bry=_e363+1i;}`,
[5, 6],
`let bqy=length(_e297.ak)/max(length(_e297.ak/bpo.xxy),.00001f);let bqz=_e297.ag*bqy;let bra=max(bom.x,bom.y);let brb=max(.014f*bpy,bra*1.08f);let brc=.5f+(.5f*smoothstep(0f,brb,bqz));let _e391=brw.y;let _e393=brw.x;let brd=mix(bps,mix(_e391,_e393,brc),_e95);let _e397=brw.x;let _e399=brw.y;let bre=_e397-_e399;let brf=smoothstep(0f,.29f,abs(bre));let brg=smoothstep(-.27f,.25f,(_e185+(.58f*bqf))+(.36f*bqj));let brh=clamp(.21f*bpy,.0033f,.011f)*mix(.32f,1.15f,brg);let bri=bqz/max(brh,bra);let _e428=b_ep((.58f*bra)/brh);let brj=_e95*_e428;let brk=(((bor.z*brj)*brf)*mix(.12f,1f,brg))*((2f*brc)-1f);let brl=(1f-smoothstep(.16f,1f,bri))*select(0f,brk,bre>0f);let brm=(1f-smoothstep(.1f,1.28f,bri))*select(0f,brk,bre<0f);let brn=vec2f(dot(_e297.ak.xy,bpz),_e297.ak.z)/bpo;let bro=brn/vec2(max(length(brn),.00001f));let brp=mix(1.42f,-.94f,smoothstep(.18f,.56f,bri));let brq=smoothstep(.2f,.55f,-(bqh)-(.28f*bqf));let brr=((((1f+(.4f*bqh))+(.12f*bqf))+(.15f*_e185))+(.18f*bqj))-(.47f*brq);let _e504=brx[1];let _e506=brx[0];let brs=mix(_e504,_e506,brc)*brr;let brt=mix(brs,vec3f(.86f,.75f,.58f)*brr,.28f*brl);let bru=mix(bpr,brt,_e95);let brv=(_e20*(1f-brd))*(1f-(.85f*brl));return Bbkh(mix(bon,saturate(bru),bph),brv,((bro*brp)*_e20)*brl,(.86f*_e20)*brm,_e20,bpg);}`,
[176, 187],
`fn b_zy(zv:f32)->f32{var zx:f32=0f;let _e3=b_yg();let _e9=u.bki[1].w;let _e13=u.ba.w;let _e14=b_bll(zv*_e3,_e9,_e13);zx=_e14;let _e15=zx;return _e15;}
fn b_bsp(bsa:f32,bsb:f32,bsc:f32,bsd:f32)->vec2f{var bso:bool;if!(bsc<=0f){bso=bsc>=1f;}else{bso=true;}
let _e12=bso;if _e12{return vec2f(mix(bsa,bsb,bsc),bsc);}
let bsi=6.2831855f*bsd;let bsj=((.55f*sin(3f*bsi))+(.33f*sin((7f*bsi)+1.3f)))+(.12f*sin((16f*bsi)+4.1f));let bsk=bsc+(((1.1f*bsj)*bsc)*(1f-bsc));let bsl=max(bsa,bsk*bsk);let bsm=max(bsb,(1f-bsk)*(1f-bsk));let bsn=smoothstep(-.05f,.05f,bsl-bsm);let _e62=bark_shuts;return mix(vec2f(mix(bsa,bsb,bsc),bsc),vec2f(mix(bsl,bsm,bsn),bsn),_e62);}
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->vec2f{let _e5=bark_shuts;if(_e5>0f){let _e8=b_bsp(zz,aaa,aab,aac);return _e8;}
return vec2f(mix(zz,aaa,aab),aab);}`,
[189, 233],
`fn b_aip(aif:vec2f,aig:f32,aih:f32,aii:vec2f)->f32{var ain:bool;var aio:bool;if true{let _e10=u.az.z;ain=_e10<=0f;}else{ain=true;}`,
[234, 263],
`let _e386=u.bg;let aqs=length(_e386.xyz-aof);let _e408=bark_shuts;let aqt=(((((1f-smoothstep(1.4f,2.35f,aqs))*(1f-smoothstep(.0007f,.0016f,apk)))*smoothstep(.18f,.55f,aqj))*apo)*apy)*(1f-_e408);if(aqt>0f){let _e417=ara;if(_e417<1f){let _e422=b_mg(apb.xy,aqo.xy,apk,aqh,aog,_e231);arj=_e422*vec3f(1f,-(apa.y),1f);}
let _e429=ara;if(_e429>0f){let _e434=b_mg(apb.zw,aqo.zw,apk,aqh,aog,_e231);let aqu=_e434*vec3f(1f,apa.x,1f);let _e440=arj;let _e441=ara;arj=mix(_e440,aqu,_e441);}
let aqv=smoothstep(.004f,.02f,aob);let aqw=((aqt*mix(.24f,.56f,apz))*mix(.32f,1f,aqv))*(1f-(.44f*aog));let _e460=ard.z;let _e464=arj.x;ard.z=_e460+((.42f*aqw)*_e464);let _e468=ard.w;let _e474=arj.x;ard.w=_e468+((mix(.26f,.64f,aqv)*aqw)*_e474);let _e477=arh;let _e481=arj.y;let _e484=arj.z;arh=normalize(_e477-((.86f*aqw)*((aqd*_e481)+(aqf*_e484))));}
let _e492=ard;ark=(2f*apy)*(_e492.zw-vec2(.5019608f));let _e503=b_ep(apk*880f);let aqx=((1f-_e177)*apo)*_e503;if(aqx>0f){let aqy=vec2f(any_*(length(anz.cb)+length(anz.cc)),abs(apf.x)+abs(apf.y));let _e520=b_anv(apa,anw.x,any_,aqy,apc);let _e521=arh;arh=normalize(_e521-((aqx*aqk)*((aqd*_e520.y)+(aqf*_e520.z))));let _e532=ark.x;ark.x=_e532+(aqx*(_e520.x+_e520.w));}
let _e538=arh;let _e546=ard;let _e549=ark.x;let _e551=ark.y;return Bcm(_e538,((aqa*aqm)*aqh)*aql,mix(1f,apw.w,aqm*aql),vec4f(_e546.xy,_e549,_e551*apm));}`,
[268, 287],
`let axs=(axa*axc)/vec2(axd);let _e65=b_awt(axs,axb,axd,axo,axe,vec2(.5f),axf,axg);let _e69=b_atl(axf.w,axg.z);let _e71=b_atg(axf.z,_e69,axg.y);let axv=mix(.5f,_e65.df,axq*_e41);let axw=(_e65.de-_e71)*_e41;if true{ayb=axg.z<=0f;}else{ayb=true;}`,
[288, 290],
`fn b_bsv(bsq:Bbkh,bsr:f32)->Bbkh{let bsu=1f-bsr;return Bbkh(bsq.bkb,bsq.bkc*bsu,bsq.bkd*bsu,bsq.bke,bsq.bkf*bsu,bsq.bkg);}`,
[311, 312],
`fn b_btj(bsw:Bch,bsx:vec2f,bsy:vec3f,bsz:vec3f,bta:vec2f)->vec3f{let btg=vec2f(-(bsx.y),bsx.x);let bth=vec2f(dot(btg,bsw.cb),bsw.bz.x);let bti=vec2f(dot(btg,bsw.cc),bsw.ca.x);let _e23=b_bey(bsz,bsy,bsw.bx,bsw.by,dot(bta,bth),dot(bta,bti));return _e23;}
fn b_btt(btk:vec2f)->vec2f{var bts:vec4<u32>;let btm=vec2<i32>(floor(btk));let btn=fract(btk);let bto=(btn*btn)*(vec2(3f)-(2f*btn));let btp=bitcast<vec4<u32>>(vec4(btm.x)+vec4<i32>(0i,1i,0i,1i));let btq=bitcast<vec4<u32>>(vec4(btm.y)+vec4<i32>(0i,0i,1i,1i));bts=((btp*2654435769u)+(btq*2246822507u))+vec4(1757159915u);let _e38=bts;let _e39=bts;bts=(_e38^(_e39>>vec4(16u)))*2146121005u;let _e46=bts;let _e47=bts;bts=(_e46^(_e47>>vec4(15u)))*2221713035u;let _e54=bts;let _e55=bts;bts=_e54^(_e55>>vec4(16u));let btr=vec4f((1f-bto.x)*(1f-bto.y),bto.x*(1f-bto.y),(1f-bto.x)*bto.y,bto.x*bto.y);let _e81=bts;let _e87=bts;return(vec2f(dot(vec4f(_e81&vec4(4095u)),btr),dot(vec4f(_e87>>vec4(20u)),btr))/vec2(4096f))-vec2(.5f);}
fn b_bue(btu:vec3f,btv:vec2f,btw:vec2f,btx:vec2f)->vec2f{let _e11=b_ep(max(btx.x*btv.x,btx.y*btv.y));if(_e11<=0f){return vec2(0f);}
let bud=btu*btv.xxy;let _e22=b_btt(bud.xz);let _e27=b_btt(-(bud.yz));return(1.4f*_e11)*((btw.x*_e22)+(btw.y*_e27));}
fn b_bvq(buf:f32,bug:vec2f,buh:vec3f,bui:vec2f,buj:vec2f,buk:vec2f,bul:f32)->Bbks{var bvn:Bbks=Bbks(vec2(0f),0f,0f,1f,0f);var bvo:f32;var bvp:i32=0i;let but=max(buj.x,buj.y);let buu=length(bug);let buv=max(buu,60f);let buw=bug/vec2(buv);let bux=max(floor(buf)-2f,0f);let buy=max(.0011f,2f*but);bvo=bux;if(bux>0f){bvn.bkq=0f;}
bvn.bko=smoothstep(3f,7f,buf)*(1f-smoothstep(100f,500f,buu));loop{let _e49=bvp;if(_e49<5i){}else{break;}
{let _e52=bvp;let buz=bux+f32(_e52);if((buf-buz)<-1.9f){break;}
let bva=buh+((buz+bul)*vec3f(1.31f,2.17f,.73f));let _e68=b_bue(bva,vec2f(48f,9f),bui,buj);let _e75=b_bue(bva,vec2f(150f,38f),bui,buj);let bvb=(1.9f*_e68.x)+dot(_e75,vec2f(1f,.45f));let bvc=select(1f,.35f,buz==0f)*smoothstep(0f,160f,buu);let bvd=(((buf-buz)-.5f)-(bvc*bvb))/length(vec2f(buv,150f*bvc));let bve=saturate((bvd/but)+.5f);if(bvd>0f){let _e106=bvo;bvo=max(_e106,buz+1f);}
if(buz==0f){bvn.bkq=1f-bve;}
if(bvd<=0f){let bvf=saturate(-(bvd)/buy);let _e121=bvn.bkn;bvn.bkn=_e121-((((buw*b_blc)*1.5f)*(1f-(bvf*bvf)))/vec2(buy));}else{let bvg=max(-.002f*dot(buk,buw),.0006f);let bvh=max(bvg,2.2f*but);let bvi=saturate(bvd/bvh);let _e145=bvn.bko;bvn.bko=max(_e145,((1f-(bvi*bvi))*bvg)/bvh);}`,
[5, 6],
`continuing{let _e153=bvp;bvp=_e153+1i;}`,
[5, 6],
`let _e155=bvo;let bvj=buh+((_e155+bul)*vec3f(1.31f,2.17f,.73f));let _e164=bvo;bvn.bkr=_e164;let _e166=bvn.bkq;let bvk=(1f-_e166)*smoothstep(0f,250f,buu);let _e176=b_bue(bvj,vec2f(420f,60f),bui,buj);let _e180=b_bue(bvj,vec2f(170f,26f),bui,buj);let _e182=bvn.bkn;bvn.bkn=_e182+(bvk*vec2f((.75f*_e176.x)+(.45f*_e180.x),.3f*_e176.y));let _e197=bvo;let _e202=b_ws(vec3f(_e197,bul*4096f,3f));let _e211=b_bue(bvj,vec2f(30f,7f),bui,buj);bvn.bkp=((1.2f*(_e202.x-.5f))+(1.6f*_e211.x))+((.8f*bvk)*_e176.x);let _e221=bvn;return _e221;}
fn b_bvu(bvr:vec2f)->vec2f{let bvt=((bvr*bvr)*bvr)*bvr;return bvt/vec2(bvt.x+bvt.y);}
fn b_bwd(bvv:vec3f,bvw:vec2f,bvx:vec2f)->vec2f{let _e10=b_ep(max(bvx.x*bvw.x,bvx.y*bvw.y));if(_e10<=0f){return vec2(0f);}
let bwc=bvv*bvw.xxy;let _e20=b_btt(bwc.xz);let _e23=b_btt(-(bwc.yz));return(.72f*_e10)*(_e20+_e23);}
fn b_bwl(bwe:vec2f)->vec3f{let _e1=b_bls(bwe);let bwh=fract(bwe);let bwi=(bwh*bwh)*(vec2(3f)-(2f*bwh));let bwj=(6f*bwh)*(vec2(1f)-bwh);let bwk=mix(_e1.xz,_e1.yw,bwi.x);return vec3f(mix(bwk.x,bwk.y,bwi.y)-.5f,bwj.x*mix(_e1.y-_e1.x,_e1.w-_e1.z,bwi.y),bwj.y*(bwk.y-bwk.x));}
fn b_bwy(bwm:vec3f,bwn:vec2f,bwo:vec2f,bwp:vec2f)->vec3f{let _e11=b_ep(max(bwp.x*560f,bwp.y*470f));if(_e11<=0f){return vec3(0f);}
let bwv=bwm*vec3f(560f,560f,470f);let _e20=b_bwl(bwv.xz);let bww=bwn.x*_e20;let _e25=b_bwl(-(bwv.yz));let bwx=bwn.y*_e25;return _e11*vec3f(.55f*(bww.x+bwx.x),vec2f(.2352f,.1974f)*vec2f((bwo.x*bww.y)-(bwo.y*bwx.y),bww.z-bwx.z));}
fn b_bxj(bwz:vec3f,bxa:f32,bxb:f32,bxc:f32)->f32{let _e9=b_bmi(bwz,vec2f(8f,5f),vec2(0f));let _e15=b_bmi(bwz,vec2f(19f,13f),vec2(0f));let bxh=_e9+(.4f*_e15);let bxi=mix(.35f,.02f,smoothstep(.1f,.8f,bxc));return smoothstep(bxi,bxi+.24f,(bxh+(.4f*(.5f-bxa)))+(.12f*bxb));}
fn b_bzn(bxk:vec3f,bxl:vec2f,bxm:vec2f,bxn:vec3f,bxo:array<vec4f,4>)->Bbkx{var bzd:f32=-1f;var bze:vec2f=vec2(.5f);var bzf:vec3f;var bzg:Bbkx;var bzh:f32=0f;var bzi:vec3f=vec3(0f);var bzj:vec4f=vec4(-1f);var bzk:vec4f;var bzl:i32=0i;var bzm:f32=0f;let bxu=bxo[1].w;let bxv=bxo[3].x;let bxw=bxv*vec3f(1f,1f,1f+(.5f*bxo[3].y));let bxx=max(bxm.x,bxm.y);let _e25=b_ep(bxx/(.25f*bxv));bzf=bxk;bzg=Bbkx(bxn,vec2(0f),0f,0f);if(_e25>0f){let bxz=bxm/vec2(bxv);let bya=bxk/bxw;let _e45=b_bwd(bya,vec2(1.7f),bxz);let _e50=b_bwd(bya,vec2(3.4f),bxz);let _e56=b_bwd(bya,vec2(7f),bxz);let byc=((.8f*_e45)+(.2f*_e50))+(.07f*_e56);let byd=bya+vec3f(bxl*byc.x,byc.y);let bye=vec3<i32>(floor(byd));let byf=max(.0055f,bxx)/bxv;bzk=vec4(byf);bzf=byd;loop{let _e82=bzl;if(_e82<27i){}else{break;}
{let _e85=bzl;let _e88=bzl;let _e93=bzl;let byg=vec3f((bye+vec3<i32>(_e85%3i,(_e88/3i)%3i,_e93/9i))-vec3(1i));let _e102=b_ws(byg);let _e103=b_wv(_e102);if(_e103<bxu){continue;}
let _e110=b_ws(byg+vec3f(101f,57f,211f));let byk=byg+vec3f(_e102,_e110.x);let byl=mix(.45f,.98f,_e110.y);let bym=byd-byk;let byn=length(bym);if(byn>=(byl+byf)){continue;}
if(byn>=byl){let _e123=bzj;bzj=vec4f(_e103,_e123.xyz);let _e127=bzk;bzk=vec4f(byn-byl,_e127.xyz);}else{let _e130=bzd;if(_e103>_e130){bzd=_e103;bzh=byl-byn;bzi=bym/vec3(max(byn,.0001f));bze=_e102;bzf=byk;}`,
[5, 6],
[5, 6],
`continuing{let _e138=bzl;bzl=_e138+1i;}`,
[5, 6],
`let _e140=bzf;bzf=_e140*bxw;let _e143=bzk;let _e144=bzj;let _e145=bzd;let byo=select(vec4(byf),_e143,_e144>vec4(_e145));let byp=min(min(byo.x,byo.y),min(byo.z,byo.w));let _e158=b_bwd(bya,vec2(1.1f),bxz);let byr=smoothstep(-.3f,.22f,_e158.x);let _e163=bzd;let bys=select(0f,1f,_e163>=0f);let byt=max(.0014f,2f*bxx);let _e173=bzh;let byu=saturate((_e173*bxv)/byt);let _e177=bzi;let _e181=bzi.z;let byv=vec2f(dot(_e177.xy,bxl),_e181);bzg.bkv=((.85f*mix(.18f,1f,byr))*pow(1f-(byp/byf),1.6f))*min(1f,.0055f/bxx);let _e200=b_bvu(bxl);let _e201=b_bwy(bxk,_e200,bxl,bxm);let _e204=bze;let _e212=bze.y;bzg.bku=_e201.yz+(bys*((.22f*(_e204-vec2(.5f)))-(((((byv*byr)*mix(.5f,1.3f,_e212))*b_blc)*(1f-(byu*byu)))/vec2(byt))));let _e236=b_bue(bxk+vec3(.035f*_e45.y),vec2f(38f,11f),_e200,bxm);let byy=_e236.x;let _e244=b_ep(bxx*900f);let byz=(smoothstep(.05f,.25f,_e45.x)*_e244)*(1f-smoothstep(0f,.035f,abs(byy)));let _e255=bze.y;let _e263=b_bue(bxk,vec2f(75f,48f),_e200,bxm);bzg.bkw=(((1.5f*(_e255-.5f))+(1.7f*_e263.x))+_e201.x)-(1.8f*byz);}
let bza=1f-bxu;if(_e25>0f){let _e279=bzd;let _e285=bzd;let bzb=select(0f,saturate((_e279-bxu)/max(bza,.0001f)),_e285>=0f);let _e290=bzm;let _e295=bzf;let _e297=bze.x;let _e300=b_bxj(_e295,bzb,_e297-.5f,bxu);bzm=_e290+(_e25*((.34f*(1f-bzb))+(.72f*_e300)));}
if(_e25<1f){let bzc=b_bld*(1f-(bxu*bxu));let _e313=bzm;let _e321=b_bxj(bxk,bzc,0f,bxu);bzm=_e313+((1f-_e25)*((.34f*(1f-bzc))+(.72f*_e321)));}
let _e328=bzm;let _e338=b_bmw(saturate(1f-_e328),bxo[0].xyz,bxo[1].xyz,bxo[2].xyz,bxn);bzg.bkt=_e338;let _e340=bzg.bku;bzg.bku=_e340*_e25;let _e343=bzg.bkw;bzg.bkw=_e343*_e25;let _e349=bzg.bkv;bzg.bkv=mix(b_ble*bza,_e349,_e25);let _e351=bzg;return _e351;}
fn b_ccb(bzo:Bcm,bzp:vec3f,bzq:f32,bzr:vec4f,bzs:vec2f,bzt:i32,bzu:Bch,bzv:vec3f,bzw:vec3f,bzx:vec3f,bzy:vec3f,bzz:vec2f,caa:f32,cab:vec3f,cac:vec3f,cad:array<vec4f,4>)->Bbkm{var cbv:Bbks;var cbw:bool;var cbx:vec2f=vec2(0f);var cby:i32=0i;var cbz:Bbkx;var cca:Bbkm;let cau=normalize(bzp.yz);let cav=cau*bzq;let caw=vec2f(-(cau.y),cau.x);let cax=vec3f(cav,bzp.x)+fract(cad[2].w*vec3f(1f,7f,13f));let _e34=b_ez(cau);let _e37=textureDimensions(bark_atlas_a,0i);let caz=f32(_e37.x);let cba=log2(max(1f,max(bzz.x/bzs.x,bzz.y/bzs.y)*caz));let _e51=b_aat(bzr,_e34,bzt,cba);let cbc=saturate(caa/b_bky);let cbd=((cbc*b_bkz)*(.05f-_e51))-(1.1f*(1f-cbc));cbv=Bbks(vec2(0f),(b_bla*smoothstep(0f,2f,cbd))*mix(.8f,1.2f,smoothstep(3f,7f,cbd)),0f,1f-smoothstep(0f,1f,cbd),max(cbd,0f));let _e94=b_ep(max(bzz.x,bzz.y)/.007f);if(cbd>-.35f){cbw=_e94>0f;}else{cbw=false;}
let _e102=cbw;if _e102{loop{let _e109=cby;if(_e109<4i){}else{break;}
{let _e112=cby;let _e116=cby;let _e123=cby;let cbg=vec2f(f32(_e112&1i),f32((_e116+1i)&1i))*f32(1i-(_e123&2i));let cbh=bzr+(.0015f*vec4f((caw.x*cbg.x)/bzs.x,cbg.y/bzs.y,(caw.y*cbg.x)/bzs.x,cbg.y/bzs.y));let _e149=cbx;let _e150=b_aat(cbh,_e34,bzt,cba);cbx=_e149-((((cbg*_e150)*cbc)*b_bkz)/vec2(2f*.0015f));}
continuing{let _e161=cby;cby=_e161+1i;}`,
[5, 6],
`let cbi=normalize(vec3f(0f,1f,0f)-(bzv*bzv.y));let cbj=cross(cbi,bzv);let cbk=sign((dot(bzu.bx,cbj)*dot(caw,bzu.cb))+(dot(bzu.by,cbj)*dot(caw,bzu.cc)));let cbl=vec2f(cbk*dot(bzy,cbj),dot(bzy,cbi))/vec2(max(dot(bzy,bzv),.15f));let cbm=vec2f(cbk*dot(bzx,cbj),dot(bzx,cbi))/vec2(max(dot(bzx,bzv),.15f*length(bzx)));let _e204=cbx;let cbn=clamp(1f+((dot(_e204,cbm)*caa)/(cbc*b_bkz)),.25f,2f);let _e218=cbx;let _e220=cbx;let cbo=bzz/mix(vec2(1f),vec2(cbn),abs(_e218)/vec2(max(length(_e220),1f)));let _e229=cbx;let _e233=b_ep(b_blb*dot(abs(_e229),cbo));let cbp=_e94*_e233;if(cbp>0f){let _e237=cbx;let _e240=b_bvu(caw);let _e243=b_bvq(cbd,_e237,vec3f(cav,bzp.x),_e240,cbo,cbl,cad[2].w);let _e247=cbv.bko;let _e253=cbv.bkq;let _e257=cbv.bkr;cbv=Bbks(cbp*_e243.bkn,mix(_e247,_e243.bko,cbp),cbp*_e243.bkp,mix(_e253,_e243.bkq,cbp),mix(_e257,_e243.bkr,cbp));}`,
[5, 6],
`cbz=Bbkx(cac,vec2(0f),0f,0f);let _e268=cbv.bkq;if(_e268>0f){let _e271=b_bzn(cax,caw,bzz,cac,cad);cbz=_e271;}
let _e273=cbz.bkt;let cbr=saturate((_e273+cab)-cac);cca=Bbkm(bzo,cab,0f);let _e284=cbv.bkq;cca.bkj.ci=normalize(mix(bzo.ci,bzv,mix(.55f,.85f,_e284)));let _e294=cca.bkj.ci;let _e296=cbv.bkq;let _e298=cbz.bku;let _e301=cbv.bkn;let _e303=b_btj(bzu,cav,bzw,_e294,(_e296*_e298)+_e301);cca.bkj.ci=_e303;let _e307=cca.bkj.cl.z;cca.bkj.cl.z=_e307*.25f;let _e311=cbv.bkr;let cbs=saturate(_e311/5f);let cbt=mix(cab,vec3(dot(cab,vec3f(.2126f,.7152f,.0722f))),.12f+(.38f*cbs))*mix(1f,.74f,cbs);let cbu=mix(1f,.3f,smoothstep(5.5f,10.3f,cbd));let _e339=cbv.bkp;let _e346=cbz.bkw;let _e353=cbv.bkq;cca.bkk=mix((cbt*cbu)*(1f+(.3f*_e339)),cbr*(1f+(.27f*_e346)),_e353);let _e357=cbv.bkq;let _e361=cbz.bkv;let _e364=cbv.bko;cca.bkl=max((.8f*_e357)*_e361,.62f*_e364);let _e368=cca;return _e368;}
fn b_cci(ccc:Bcm,ccd:Bcm,cce:f32)->Bcm{if(cce>=1f){return ccd;}
return Bcm(normalize(mix(ccc.ci,ccd.ci,cce)),ccc.cj,ccc.ck,mix(ccc.cl,ccd.cl,cce));}
fn b_ccp(ccj:Bbkh,cck:Bbkm,ccl:f32)->Bbkh{return Bbkh(mix(ccj.bkb,cck.bkk,ccl),ccj.bkc,ccj.bkd,mix(ccj.bke,cck.bkl,ccl),mix(ccj.bkf,1f,ccl),mix(ccj.bkg,1f,ccl));}`,
[290, 294],
`fn b_bdx(bam:Bbw,ban:Bch,bao:vec2f,bap:f32)->Bcz{var bdf:f32=1f;var bdg:bool;var bdh:Bdd;var bdi:vec3f;var bdj:bool;var bdk:bool;var bdl:bool;var bdm:Bcm;var bdn:Bcz;var bdo:Bbkh;var bdp:bool;var bdq:f32=0f;var bdr:vec3f=vec3f(.5f,0f,0f);var bds:bool;var bdt:vec2f=vec2(0f);var bdu:bool;var bdv:bool;var bdw:bool;var ccv:vec3f;var ccw:f32;var ccx:f32;var ccy:f32;var ccz:f32;let bau=normalize(bam.br);let bav=bam.bu.x;let baw=normalize(bam.bt.yz);let bax=baw*bav;let bay=ban.bx;let baz=ban.by;let bba=ban.bz;let bbb=ban.ca;let _e19=u.ap.x;let bbc=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bdg=_e35>0f;}else{bdg=false;}`,
[295, 296],
`let _e67=b_za(bav,max(bam.bu.y,0f));let _e68=b_ze(_e67);let _e71=u.am;let _e75=u.av;let bbg=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gp(bav,_e81);let _e85=u.au;let bbi=mix(bbg,_e85.xyz,_e82);let _e91=u.aw.x;let _e94=u.bki;let _e95=b_boa(bav,_e91,_e94);let _e96=b_zh(bav);let bbj=max(_e95,_e96);let _e101=u.an.x;let _e102=b_gy(_e101,_e68);let _e106=u.bf.w;let _e107=b_fk(bav,_e106);let _e111=u.an.x;let bbl=smoothstep(1f,2.5f,_e107/max(_e111,.0001f));let _e118=b_zm(bav,_e68);let _e119=b_zu(bav,_e68,_e118);let bbn=bbj*_e119;let bbo=max(bam.bs.y,0f);let bbp=bap*smoothstep(1.8f,3.5f,bbo/max(bav,.000001f));let _e135=u.az.z;let _e139=u.az.y;let _e147=u.az.x;let bbq=(_e135*smoothstep(0f,.001f,_e139))*smoothstep(0f,1f,_e147);let _e155=u.ba.w;let bbr=saturate(bbq+_e155);let _e158=b_zy(_e68);bark_shuts=_e158;let _e162=b_yg();let _e169=u.an.x;let _e173=u.bi.x;let _e178=u.ao.y;let _e179=b_aeu(bam.bt,bav,bam.bs,bau,bao,bbn,_e68*_e162,bam.bv.z,_e169,i32(_e173),_e178,ban);bdh=_e179;let _e182=bdh.da;bdi=mix(_e182,bam.bt,bbr*.9f);let _e190=u.bg;let bbt=distance(_e190.xyz,bam.bs);if b_dv{bdj=bbj>0f;}else{bdj=false;}
let _e200=bdj;if _e200{bdk=bbq>0f;}else{bdk=false;}
let _e206=bdk;if _e206{let _e212=u.ao.z;bdl=_e212>0f;}else{bdl=false;}
let _e216=bdl;if _e216{let _e219=u.bg;let bbu=dot(bau,normalize(_e219.xyz-bam.bs));let bbv=max(bao.x,bao.y);let _e231=u.az.y;let _e238=u.ao.z;let bbw=((.03f*_e231)*bbq)*_e238;let _e248=b_ep(bbv/max(bbw,.00000001f));let bbx=(((1f-smoothstep(3f,8f,bbt))*_e248)*smoothstep(.24f,.65f,bbu))*bbl;if(bbx>0f){let _e257=bdi;let bby=normalize(_e257.yz);let _e261=bdi.x;let _e262=b_aip(bby,_e261,bav,bao);if(_e262>0f){let _e266=bdi.x;let _e268=b_ajn(bby,_e266,bav,_e68,bao,0f);let _e269=bdi;let _e274=b_alg(_e269,bba,bbb,bau,bay,baz,bam.bs,_e268-_e262,vec2f(_e268,0f),bav,_e68,bao);let _e275=bdi;bdi=mix(_e275,_e274,bbx);}`,
[5, 6],
[5, 6],
`let _e278=bdh;let _e282=u.an.x;let _e289=u.bi.x;let _e293=u.be;let _e301=u.an.x;let _e305=u.bf.w;let _e306=b_arl(bam.bt,_e278,bav,ban,bau,bbj*_e282,mix(.32f,_e102,bbj),i32(_e289),_e293.xy,bam.bs,mix(1f,bbr,bbj),_e118,bbn,_e301,_e305);bdm=_e306;if(bbj<1f){let _e312=bdm;let _e313=bdf;let _e318=u.am.w;let _e321=u.az;let _e322=b_aso(bam.bt,bav,_e312,ban,bao,bbi*_e313,_e318,_e82,_e321,bap);bdn=_e322;if(bbj<=0f){let _e325=bdn;return _e325;}`,
[5, 6],
`let _e326=bdi;let bcc=normalize(_e326.yz);let _e332=u.az.y;let bcd=((.05f*_e332)*bbq)*smoothstep(.55f,1.2f,bbt);let bce=max(bao,vec2(bcd));let _e347=u.bki[1].w;if(_e347>0f){bdp=_e158<1f;}else{bdp=false;}
let _e355=bdp;if _e355{let bcf=u.bki;let _e364=u.aw.x;let _e369=b_brz(bax,bam.bt.x,bav,_e364,bao,bbi,bcf[0],bcf[1],bcf[2],bcf[3]);bdo=_e369;}
let _e376=u.bki[1].w;bdq=_e376;let _e380=u.bc.x;let _e384=u.bc.y;let _e388=u.ba.w;let _e389=bdq;let _e390=b_asw(_e384,_e388,_e389);let _e393=u.bc;let bcg=vec4f(_e380,_e390,_e393.zw);let _e402=bdo.bkg;if!(max(_e402,_e158)<1f){let _e412=u.ao.x;bds=_e412!=0f;}else{bds=true;}
let _e416=bds;if _e416{let _e418=bdi.x;let _e422=u.an.x;let _e425=u.ao;let _e430=u.ba.w;let _e432=b_ayc(bcc,_e418,bav,_e422,bce,bcg,vec3f(_e425.xw,_e430));bdr=_e432;}
let bci=bdr;if b_dv{let _e443=u.az.z;bdu=_e443>0f;}else{bdu=false;}
let _e447=bdu;if _e447{let _e453=u.az.y;bdv=_e453>0f;}else{bdv=false;}
let _e457=bdv;if _e457{let _e461=u.az.z;let _e463=bdi.x;let _e466=u.az;let _e468=b_ahu(bcc,_e463,bav,bce,_e466,b_dx);bdt=_e461*_e468;}
let _e472=bdm.cl.y;let _e476=u.ay.w;let bcj=_e472*_e476;let _e478=bdo;let _e479=b_bsv(_e478,_e158);bdo=_e479;let _e481=bdo.bkf;if(_e481>0f){let _e485=bdo.bkc;let _e486=b_bmz(_e485);let _e489=bdm.ci;bdm.ci=normalize(mix(bau,_e489,_e486));let _e495=bdm.ci;let _e497=bdo.bkd;let _e498=b_btj(ban,bax,bam.bs,_e495,_e497);bdm.ci=_e498;let _e503=bdm.cl.z;let _e505=bdo.bkf;let _e506=b_bng(_e503,_e486,_e505);bdm.cl.z=_e506;let _e508=bdm.cj;bdm.cj=_e508*_e486;let _e512=bdm.ck;bdm.ck=mix(1f,_e512,_e486);let _e515=bdt;bdt=_e515*_e486;let _e519=bdh.dc;bdh.dc=mix(1f,_e519,_e486);}
if(_e158>0f){let _e524=bdm;let _e527=bdh.db;let _e531=u.an.x;let _e535=u.bc.y;let _e536=b_he(_e531,_e535);let _e540=u.bi.x;let _e545=u.bg;let _e551=u.bh;let _e555=u.am;let _e559=u.av;let _e564=u.aw.x;if!(_e564>0f){let _e573=u.aw.z;bdw=_e573>0f;}else{bdw=true;}
let _e577=bdw;let _e581=u.bki;let _e582=b_ccb(_e524,bam.bt,bav,_e527,_e536,i32(_e540),ban,bau,bam.bs,_e545.xyz-bam.bs,_e551.xyz,bao,bbn,bbi,select(_e555.xyz,_e559.xyz,_e577),_e581);let _e583=bdm;let _e585=b_cci(_e583,_e582.bkj,_e158);bdm=_e585;let _e586=bdo;let _e587=b_ccp(_e586,_e582,_e158);bdo=_e587;}
let _e589=bdt.x;let _e592=b_ayj(bbi,vec3f(bcj,_e589,bci.y));ccv=_e592;let _e595=bdo.bkf;if(_e595>0f){let _e599=bdo.bkb;let _e601=bdt.x;let _e604=b_ayj(_e599,vec3f(bcj,_e601,0f));let _e605=ccv;let _e607=bdo.bkg;ccv=mix(_e605,_e604,_e607);}
let _e610=bdm.cj;let bcn=max(_e610,0f);let _e614=bdm.cj;let bco=max(-(_e614),0f);let _e618=ccv;let bcp=dot(_e618,vec3f(.2126f,.7152f,.0722f));let _e625=ccv;let _e629=u.as_;let bcq=(vec3(bcp)-_e625)+_e629.xyz;let _e634=u.bh;let bcr=smoothstep(-.45f,.65f,-(dot(bau,_e634.xyz)));let _e643=u.bh;let bcs=saturate(.5f-(.5f*dot(bau,_e643.xyz)));let bct=bcs*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbo));let _e660=ccv;let _e663=u.aq;let _e668=u.aq.w;let _e674=u.ar;let _e679=u.ar.w;let _e684=u.as_.w;let _e691=u.at;let _e696=u.at.w;let bcu=((_e660+((_e663.xyz*_e668)*bco))+(((_e674.xyz*_e679)+(bcq*_e684))*bcn))+((_e691.xyz*_e696)*bct);let _e703=u.ao.x;ccw=_e703*((2f*bci.x)-1f);let _e711=ccw;let _e713=bdo.bkc;let _e714=b_bmz(_e713);ccw=_e711*_e714;let _e717=bdm.cj;let bcv=smoothstep(-.18f,.14f,_e717);let bcw=smoothstep(.015f,.003f,max(bao.x,bao.y));ccx=bci.z;let _e729=ccx;let _e731=bdo.bkg;ccx=_e729*(1f-_e731);let _e737=ccx;let _e742=ccw;let bcx=vec3(1f+((.1f*bbl)*_e737))+(((_e742*mix(.28f,.62f,bcv))*mix(1f,.45f,bcw))*vec3f(.32f,.27f,.19f));let bcy=1f-smoothstep(0f,.22f+bav,bbo);let _e763=bdf;let _e765=bdm.ck;let _e769=u.am.w;let _e777=u.bf.x;let _e778=b_azo(bbo,bav,bau,_e763,bco,_e765,bbp,_e769,bcj,bam.bv.x,bax,bam.bt.x,bao,_e777);let bda=_e778.ad;let _e782=bdm.cl.z;let _e788=u.ap.y;let _e794=u.ap.x;let _e801=bdm.cl.w;let bdb=(1f+_e782)+(((.6f*_e788)*smoothstep(0f,.02f,_e794))*_e801);let _e805=bdf;let bdc=saturate((((bcu*bcx)*_e805)*bdb)*_e778.aa)*(1f-(.28f*bda));let bdd=mix(bdc,_e778.ab,_e778.ac);if(_e778.ac>.001f){let bde=normalize(bau+vec3f(0f,.48f,0f));let _e830=bdm.ci;bdm.ci=normalize(mix(_e830,bde,.52f*_e778.ac));}
let ccq=max(bcy,bbp);let _e838=bdm.ck;let _e842=u.ap.z;ccy=_e838*(1f-(_e842*ccq));let _e851=u.bc.x;let _e857=u.ba.w;let _e859=ccx;let ccr=((.018f*_e851)*_e857)*_e859;let _e864=u.az.y;let _e868=bdt.y;let ccs=bbl*(((-.03f*_e864)*_e868)+ccr);let _e872=bdm;let _e876=u.am.w;let _e880=u.an.z;let _e881=b_bad(_e872,_e876,_e880,_e68,_e67,bcj,bda);ccz=_e881;let _e883=ccz;ccz=mix(_e883,.95f,.85f*_e778.ac);let _e890=bdo.bkf;if(_e890>0f){let _e893=ccz;let _e895=bdo.bkc;ccz=saturate(_e893-(.19f*_e895));let _e900=ccy;let _e902=bdo.bke;ccy=_e900*(1f-_e902);}
let _e909=u.bf.w;let _e910=b_fk(bav,_e909);let _e914=u.an.x;let _e915=b_ff(_e910,_e914);let _e919=u.an.x;let cct=(_e915*smoothstep(.015f,.032f,_e919))*(1f-smoothstep(.08f,.35f,bbr));let _e930=bdm;let _e931=ccz;let _e932=ccy;let _e934=bdh.dc;let _e936=bdh.db;let _e937=b_ez(baw);let ccu=Bcz(_e930,bdd,_e931,bcj,_e932,ccs,_e934,cct,_e936,_e937,abs(ban.ce)+abs(ban.cf),_e778.ac);if(bbj<1f){let _e947=bdn;let _e948=b_bal(_e947,ccu,bbj);return _e948;}
return ccu;}`,
[310, 311],
[312, 321],
`fn tree_bark(bip:vec3f,biq:vec4f,bir:vec3f,bis:vec3f,bit:vec3f,biu:mat4x4f,biv:mat4x4f,biw:mat4x4f,bix:mat4x4f,biy:mat4x4f,cda:mat4x4f)->mat4x4f{var bjx:vec3f;var bjy:bool;var bjz:bool;let bjk=vec4(0f);u=Bbq(biu[0],biu[1],biu[2],biu[3],biv[0],biv[1],biv[2],biv[3],biw[0],biw[1],biw[2],biw[3],bix[0],bix[1],bix[2],bix[3],biy[0],biy[1],biy[2],biy[3],vec4f(bis,1f),vec4f(bit,0f),vec4(0u),bjk,bjk,bjk,bjk,bjk,bjk,bjk,array<vec4f,4>(cda[0],cda[1],cda[2],cda[3]));let _e49=u.bf.w;let _e53=u.ba.w;let _e57=u.an.x;let _e66=u.az.z;let _e70=u.az.x;let _e74=u.az.y;let _e79=b_xz(_e53*min(_e57/.002f,1f),_e66*min(_e70*_e74,1f));u.bf.w=_e49*(1f-_e79);let bjl=biq.w;let bjm=normalize(biq.yz);let bjn=bjm*bjl;let bjo=Bbw(bir,bip,vec3f(biq.x,bjm),vec4f(bjl,bip.y,1f,0f),vec3f(0f,0f,1f));let _e98=dpdx(bjn);let _e100=dpdy(bjn);let _e104=fwidth(biq.x);let bjp=vec2f(length(_e98)+length(_e100),_e104);let _e109=u.an.x;let _e113=u.bf.w;let _e114=b_ye(_e109,_e113);let _e115=b_yg();let bjq=_e114*_e115;let _e121=u.an.x;let _e125=u.bc.y;let _e129=u.an.x;let _e130=b_ff(bjl,_e129);let _e132=b_yv(bip,bjo.bt,bjl,_e121,_e125,_e130*bjq);let _e134=b_bdx(bjo,_e132,bjp,0f);let _e136=dpdx(bip);let _e137=dpdy(bip);let _e138=b_bef(_e134.cs,_e136,_e137);bjx=_e134.cn.ci;if b_dv{let _e148=u.az.z;if!(_e148>0f){let _e157=u.ba.w;bjz=_e157>0f;}else{bjz=true;}
let _e161=bjz;bjy=_e161;}else{bjy=false;}
let _e163=bjy;if _e163{let _e164=bjx;let _e165=dpdx(bip);let _e166=dpdy(bip);let _e169=b_bey(_e164,bip,_e165,_e166,_e138.x,_e138.y);bjx=_e169;}
let _e170=bjx;let _e177=u.bb.x;let _e186=u.ax;let _e190=u.as_.w;let _e195=u.an.x;let _e199=u.bc.y;let _e200=b_he(_e195,_e199);let _e202=b_bij(_e170,bip,_e134.co,_e134.cn,_e134.cp,_e177,0f,_e134.cq,_e134.cu,_e134.cv,_e134.cw,_e134.cx,_e186,_e190,_e134.cy,_e200,bjn,biq.x);let bjv=max(-(_e134.cn.cj),0f);let bjw=max(dot(_e202.dp,bit),0f);let _e215=u.ao.y;let _e216=b_bio(bjv,bjw);let cdb=1f-(_e215*_e216);return mat4x4f(vec4f(_e202.dk,_e202.dm),vec4f(_e202.dp,_e134.cr),vec4f(_e134.ct*cdb,_e202.dn,0f,0f),bjk);}`];
