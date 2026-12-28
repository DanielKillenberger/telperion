/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_bark.wgsl`):
 * change that, never this. */
export const MARKS: readonly (string | [number, number])[] = [[0, 12],
`struct Bbko{bki:vec3f,
bkj:f32,
bkk:vec2f,
bkl:f32,
bkm:f32,
bkn:f32,`,
[5, 6],
[12, 42],
`bkp:array<vec4f,4>,`,
[5, 6],
[43, 88],
`struct Bbkt{bkq:Bcm,
bkr:vec3f,
bks:f32,`,
[5, 6],
`struct Bbkz{bku:vec2f,
bkv:f32,
bkw:f32,
bkx:f32,
bky:f32,`,
[5, 6],
`struct Bble{bla:vec3f,
blb:vec2f,
blc:f32,
bld:f32,`,
[5, 6],
[88, 95],
`const b_dr:f32=1040f;const b_ds:f32=-1048f;const b_dt:f32=.8f;const b_du:vec3f=vec3f(.86f,1f,.46f);const b_dv:bool=true;const b_dw:vec2<i32>=vec2<i32>(1i,0i);const b_dx:vec2<i32>=vec2<i32>(5i,5i);const b_blf:f32=.036f;const b_blg:f32=22f;const b_blh:f32=.75f;const b_bli:f32=3f;const b_blj:f32=.002f;const b_blk:f32=.08f;var<private>bark_shuts:f32=0f;var<private>u:Bbq;@group(0)@binding(0)`,
[96, 104],
`fn b_ez(ew:vec2f)->f32{let ey=smoothstep(.36f,.64f,ew.x*ew.x);let _e8=bark_shuts;if(_e8>0f){let _e20=bark_shuts;return mix(ey,saturate(((ew.x*ew.x)-.27f)/.46f),_e20);}
return ey;}`,
[105, 150],
`fn b_blr(bll:f32,blm:f32,bln:f32)->f32{let _e3=b_tw(bll);return(_e3*smoothstep(0f,.1f,blm))*(1f-smoothstep(0f,.08f,bln));}`,
[150, 159],
`fn b_bly(bls:vec2f)->vec4f{var blx:vec4<u32>;let blu=vec2<i32>(floor(bls));let blv=bitcast<vec4<u32>>(vec4(blu.x)+vec4<i32>(0i,1i,0i,1i));let blw=bitcast<vec4<u32>>(vec4(blu.y)+vec4<i32>(0i,0i,1i,1i));blx=((blv*2654435769u)+(blw*2246822507u))+vec4(1757159915u);let _e30=blx;let _e31=blx;blx=(_e30^(_e31>>vec4(16u)))*2146121005u;let _e38=blx;let _e39=blx;blx=(_e38^(_e39>>vec4(15u)))*2221713035u;let _e46=blx;let _e47=blx;blx=_e46^(_e47>>vec4(16u));let _e52=blx;return vec4f(_e52&vec4(4095u))/vec4(4096f);}
fn b_bmf(blz:vec2f)->f32{let _e1=b_bly(blz);let bmc=fract(blz);let bmd=(bmc*bmc)*(vec2(3f)-(2f*bmc));let bme=mix(_e1.xz,_e1.yw,bmd.x);return mix(bme.x,bme.y,bmd.y)-.5f;}
fn b_bmo(bmg:vec3f,bmh:vec2f,bmi:vec2f)->f32{let _e10=b_ep(max(bmi.x*bmh.x,bmi.y*bmh.y));if(_e10<=0f){return 0f;}
let bmn=bmg*bmh.xxy;let _e19=b_bmf(bmn.xz);let _e22=b_bmf(-(bmn.yz));return(.72f*_e10)*(_e19+_e22);}`,
[159, 176],
`fn b_bnc(bmp:f32,bmq:vec3f,bmr:vec3f,bms:vec3f,bmt:vec3f)->vec3f{let bmz=bmp*3f;let bna=mix(bmq,bmr,smoothstep(0f,1f,bmz));let bnb=mix(bna,bms,smoothstep(1f,2f,bmz));return mix(bnb,bmt,smoothstep(2f,3f,bmz));}
fn b_bnf(bnd:f32)->f32{return 1f-(.96f*smoothstep(.08f,.74f,bnd));}
fn b_bnm(bng:f32,bnh:f32,bni:f32)->f32{return(bng*bnh)*(1f-((.8f*bni)*smoothstep(.1f,.57f,-(bng))));}
fn b_bny(bnn:f32,bno:f32,bnp:f32,bnq:vec4f)->f32{var bnw:vec2f=vec2f(.006f,.022f);var bnx:bool;if(bno>0f){bnx=bno<.022f;}else{bnx=false;}
let _e15=bnx;if _e15{let bnv=max(.003f,bno);bnw=vec2f(max(.0015f,bnv*.27272728f),bnv);}
let _e24=bnw.x;let _e26=bnw.y;return(bnp*smoothstep(_e24,_e26,bnn))*smoothstep(0f,.002f,min(bnq.x,bnq.w));}
fn b_bog(bnz:f32,boa:f32,bob:array<vec4f,4>)->f32{var bof:bool;if!(boa<=0f){bof=boa>=.022f;}else{bof=true;}
let _e11=bof;if _e11{return 0f;}
let _e16=b_bny(bnz,boa,bob[1].w,bob[3]);return _e16*(1f-smoothstep(.012f,.022f,boa));}
fn b_bon(boh:vec3f,boi:f32)->f32{let _e7=b_bmo(boh,vec2f(.23f,.17f),vec2(0f));let _e8=b_ws(boh);let _e9=b_wv(_e8);let bom=_e9/max(boi*(1f+(1.4f*_e7)),.0001f);return select(1f,floor(3f*sqrt(bom))/3f,bom<1f);}
fn b_bsf(boo:vec2f,bop:f32,boq:f32,bor:f32,bos:vec2f,bot:vec3f,bou:vec4f,bov:vec4f,bow:vec4f,box:vec4f)->Bbko{var bsc:vec2f=vec2(0f);var bsd:array<vec3f,2>;var bse:i32=0i;let bpi=smoothstep(0f,.08f,bou.w);let bpj=mix(smoothstep(0f,.05f,bov.w),bov.w,bpi);let _e20=b_bny(boq,bor,bpj,box);if(_e20<=0f){return Bbko(bot,0f,vec2(0f),0f,0f,0f);}
let bpl=mix(bpj,min(1f,bov.w/max(bou.w,.0001f)),bpi);let bpm=(_e20*bpl)/bpj;let bpn=bpj/bpl;let bpo=boq/box.w;let bpp=mix(.5f,1f,smoothstep(.006f,.036f,boq));let bpq=box.x*(.3f+(.7f*smoothstep(2.5f,20f,bpo)));let bpr=smoothstep(4f,16f,box.y);let bps=bpi*(1f-smoothstep(0f,1.1f,box.y));let bpt=bpq*vec2f((1f+(3f*bou.w))*(1f-(.53f*bpr)),1f+box.y);let bpu=vec2f(bpt.x*bpp,bpt.y);let bpv=max(bos.x,bos.y)/min(bpu.x,bpu.y);let _e95=b_ep(bpv);let bpx=mix(mix(bot,((bou.xyz+(3f*bov.xyz))+(5f*bow.xyz))/vec3(9f),bov.w),((bou.xyz+(2f*(bov.xyz+bow.xyz)))+bot)/vec3(6f),bpi);let bpy=mix(1f-(.5185185f*bov.w),.5f,bpi);if(_e95<=0f){return Bbko(mix(bot,bpx,bpn),(1f-bpy)*_e20,vec2(0f),0f,_e20,bpm);}
let bpz=fract(bow.w*vec3f(1f,7f,13f));let bqa=vec3f(boo,bop)+bpz;let _e154=b_bmo(bqa,vec2f(9f,5.5f-(2.5f*bpr)),bos);let _e158=b_bmo(bqa,vec2f(17f,12f),bos);let bqd=vec3f((boo/vec2(bpp))+bpz.xy,bqa.z)/bpt.xxy;let bqe=min(bpu.x,bpu.y);let bqf=vec2f(-(boo.y),boo.x)/vec2(boq);let _e180=b_bmo(bqd,vec2f(1.6f,1.2f),bos/bpu);let _e185=b_bmo(bqd,vec2f(4.3f,3.1f),bos/bpu);let bqi=mix(vec2f(1f,.21f),vec2f(.22f,1f),bps);let bqj=bpu.x/bpu.y;let _e204=b_bmo(bqd,mix(vec2f(2.6f,2.6f/bqj),10f*bqi,bpi),bos/bpu);let bql=bpi*_e204;let _e208=b_bmo(bqa,285f*bqi,bos);let bqm=bpi*_e208;let _e213=b_bmo(bqa,vec2f(560f,29f),bos);let bqn=bpi*_e213;let _e223=b_bmo(bqa,mix(vec2(3.7f/bpu.x),vec2f(174f,144f),bpi),bos);let bqp=bpi*_e223;let bqq=(.62f*(1f-bpi))*vec2f(_e204,bqj*_e223);let bqr=smoothstep(-.19f,.19f,bqm+(.45f*bqn))-.5f;let bqs=((.22f*bql)+(.065f*bqr))+(.09f*bqm);let bqt=((.075f*bqp)+(.085f*bqn))*(1f-(.6f*bpr));let bqu=(((.55f*_e180)+(.24f*_e185))+(mix(.35f,1f,bps)*bqs))+bqt;let bqv=(((.39f*_e185)-(.36f*_e180))+(mix(1f,.29f,bps)*bqs))-bqt;let bqw=bps*((.83f*_e158)+(.44f*_e185));let bqx=bqd+vec3f(bqf*(bqu+bqq.x),(bqv+bqw)+bqq.y);let _e297=b_xu(bqx,vec3(1f),true);let bqz=(((.33f*_e180)+(.2f*_e185))+(.095f*bql))+(.06f*bqn);let bra=(_e154+(.42f*_e158))+(.16f*_e185);loop{let _e321=bse;if(_e321<2i){}else{break;}
{let _e326=bse;let brb=floor((bqx+_e297.aj)+(f32(1i-_e326)*_e297.ak));let _e334=b_ws(brb);let _e335=b_wv(_e334);let brd=smoothstep(-.14f,.04f,bra+(.22f*(.5f-_e335)));let _e344=bse;let _e347=b_bon(brb,bov.w);bsc[_e344]=mix(_e347,mix(1f,saturate(_e335+bqz),brd),bpi);let _e353=bse;let _e355=bse;let _e357=bsc[_e355];let _e361=b_bnc(_e357,bou.xyz,bov.xyz,bow.xyz,bot);bsd[_e353]=_e361;}
continuing{let _e363=bse;bse=_e363+1i;}`,
[5, 6],
`let bre=length(_e297.ak)/max(length(_e297.ak/bpu.xxy),.00001f);let brf=_e297.ag*bre;let brg=max(bos.x,bos.y);let brh=max(.014f*bqe,brg*1.08f);let bri=.5f+(.5f*smoothstep(0f,brh,brf));let _e391=bsc.y;let _e393=bsc.x;let brj=mix(bpy,mix(_e391,_e393,bri),_e95);let _e397=bsc.x;let _e399=bsc.y;let brk=_e397-_e399;let brl=smoothstep(0f,.29f,abs(brk));let brm=smoothstep(-.27f,.25f,(_e185+(.58f*bql))+(.36f*bqp));let brn=clamp(.21f*bqe,.0033f,.011f)*mix(.32f,1.15f,brm);let bro=brf/max(brn,brg);let _e428=b_ep((.58f*brg)/brn);let brp=_e95*_e428;let brq=(((box.z*brp)*brl)*mix(.12f,1f,brm))*((2f*bri)-1f);let brr=(1f-smoothstep(.16f,1f,bro))*select(0f,brq,brk>0f);let brs=(1f-smoothstep(.1f,1.28f,bro))*select(0f,brq,brk<0f);let brt=vec2f(dot(_e297.ak.xy,bqf),_e297.ak.z)/bpu;let bru=brt/vec2(max(length(brt),.00001f));let brv=mix(1.42f,-.94f,smoothstep(.18f,.56f,bro));let brw=smoothstep(.2f,.55f,-(bqn)-(.28f*bql));let brx=((((1f+(.4f*bqn))+(.12f*bql))+(.15f*_e185))+(.18f*bqp))-(.47f*brw);let _e504=bsd[1];let _e506=bsd[0];let bry=mix(_e504,_e506,bri)*brx;let brz=mix(bry,vec3f(.86f,.75f,.58f)*brx,.28f*brr);let bsa=mix(bpx,brz,_e95);let bsb=(_e20*(1f-brj))*(1f-(.85f*brr));return Bbko(mix(bot,saturate(bsa),bpn),bsb,((bru*brv)*_e20)*brr,(.86f*_e20)*brs,_e20,bpm);}`,
[176, 187],
`fn b_zy(zv:f32)->f32{var zx:f32=0f;let _e3=b_yg();let _e9=u.bkp[1].w;let _e13=u.ba.w;let _e14=b_blr(zv*_e3,_e9,_e13);zx=_e14;let _e15=zx;return _e15;}
fn b_bsv(bsg:f32,bsh:f32,bsi:f32,bsj:f32)->vec2f{var bsu:bool;if!(bsi<=0f){bsu=bsi>=1f;}else{bsu=true;}
let _e12=bsu;if _e12{return vec2f(mix(bsg,bsh,bsi),bsi);}
let bso=6.2831855f*bsj;let bsp=((.55f*sin(3f*bso))+(.33f*sin((7f*bso)+1.3f)))+(.12f*sin((16f*bso)+4.1f));let bsq=bsi+(((1.1f*bsp)*bsi)*(1f-bsi));let bsr=max(bsg,bsq*bsq);let bss=max(bsh,(1f-bsq)*(1f-bsq));let bst=smoothstep(-.05f,.05f,bsr-bss);let _e62=bark_shuts;return mix(vec2f(mix(bsg,bsh,bsi),bsi),vec2f(mix(bsr,bss,bst),bst),_e62);}
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->f32{let _e5=bark_shuts;if(_e5>0f){let _e8=b_bsv(zz,aaa,aab,aac);return _e8.x;}
return mix(zz,aaa,aab);}`,
[189, 233],
`fn b_aip(aif:vec2f,aig:f32,aih:f32,aii:vec2f)->f32{var ain:bool;var aio:bool;if true{let _e10=u.az.z;ain=_e10<=0f;}else{ain=true;}`,
[234, 246],
`fn b_alp(alh:f32,ali:f32,alj:f32,alk:f32)->f32{let _e5=bark_shuts;if(_e5>0f){let _e8=b_bsv(alh,ali,alj,alk);return _e8.y;}
return alj;}`,
[247, 264],
`let _e381=u.bg;let ara=length(_e381.xyz-aoo);let _e403=bark_shuts;let arb=(((((1f-smoothstep(1.4f,2.35f,ara))*(1f-smoothstep(.0007f,.0016f,apt)))*smoothstep(.18f,.55f,aqr))*apx)*aqg)*(1f-_e403);if(arb>0f){let _e412=ari;if(_e412<1f){let _e417=b_mg(apk.xy,aqw.xy,apt,aqp,aop,_e226);arq=_e417*vec3f(1f,-(apj.y),1f);}
let _e424=ari;if(_e424>0f){let _e429=b_mg(apk.zw,aqw.zw,apt,aqp,aop,_e226);let arc=_e429*vec3f(1f,apj.x,1f);let _e435=arq;let _e436=ari;arq=mix(_e435,arc,_e436);}
let ard=smoothstep(.004f,.02f,aok);let are=((arb*mix(.24f,.56f,aqh))*mix(.32f,1f,ard))*(1f-(.44f*aop));let _e455=arl.z;let _e459=arq.x;arl.z=_e455+((.42f*are)*_e459);let _e463=arl.w;let _e469=arq.x;arl.w=_e463+((mix(.26f,.64f,ard)*are)*_e469);let _e472=aro;let _e476=arq.y;let _e479=arq.z;aro=normalize(_e472-((.86f*are)*((aql*_e476)+(aqn*_e479))));}
let _e487=arl;arr=(2f*aqg)*(_e487.zw-vec2(.5019608f));let _e498=b_ep(apt*880f);let arf=((1f-_e172)*apx)*_e498;if(arf>0f){let arg=vec2f(aoh*(length(aoi.cb)+length(aoi.cc)),abs(apo.x)+abs(apo.y));let _e515=b_aoe(apj,aof.x,aoh,arg,apl);let _e516=aro;aro=normalize(_e516-((arf*aqs)*((aql*_e515.y)+(aqn*_e515.z))));let _e527=arr.x;arr.x=_e527+(arf*(_e515.x+_e515.w));}
let _e533=aro;let _e541=arl;let _e544=arr.x;let _e546=arr.y;return Bcm(_e533,((aqi*aqu)*aqp)*aqt,mix(1f,aqe.w,aqu*aqt),vec4f(_e541.xy,_e544,_e546*apv));}`,
[269, 288],
`let axz=(axh*axj)/vec2(axk);let _e65=b_axa(axz,axi,axk,axv,axl,vec2(.5f),axm,axn);let _e69=b_ats(axm.w,axn.z);let _e71=b_atn(axm.z,_e69,axn.y);let ayc=mix(.5f,_e65.df,axx*_e41);let ayd=(_e65.de-_e71)*_e41;if true{ayi=axn.z<=0f;}else{ayi=true;}`,
[289, 291],
[312, 313],
`fn b_btj(bsw:Bch,bsx:vec2f,bsy:vec3f,bsz:vec3f,bta:vec2f)->vec3f{let btg=vec2f(-(bsx.y),bsx.x);let bth=vec2f(dot(btg,bsw.cb),bsw.bz.x);let bti=vec2f(dot(btg,bsw.cc),bsw.ca.x);let _e23=b_bff(bsz,bsy,bsw.bx,bsw.by,dot(bta,bth),dot(bta,bti));return _e23;}
fn b_btt(btk:vec2f)->vec2f{var bts:vec4<u32>;let btm=vec2<i32>(floor(btk));let btn=fract(btk);let bto=(btn*btn)*(vec2(3f)-(2f*btn));let btp=bitcast<vec4<u32>>(vec4(btm.x)+vec4<i32>(0i,1i,0i,1i));let btq=bitcast<vec4<u32>>(vec4(btm.y)+vec4<i32>(0i,0i,1i,1i));bts=((btp*2654435769u)+(btq*2246822507u))+vec4(1757159915u);let _e38=bts;let _e39=bts;bts=(_e38^(_e39>>vec4(16u)))*2146121005u;let _e46=bts;let _e47=bts;bts=(_e46^(_e47>>vec4(15u)))*2221713035u;let _e54=bts;let _e55=bts;bts=_e54^(_e55>>vec4(16u));let btr=vec4f((1f-bto.x)*(1f-bto.y),bto.x*(1f-bto.y),(1f-bto.x)*bto.y,bto.x*bto.y);let _e81=bts;let _e87=bts;return(vec2f(dot(vec4f(_e81&vec4(4095u)),btr),dot(vec4f(_e87>>vec4(20u)),btr))/vec2(4096f))-vec2(.5f);}
fn b_bue(btu:vec3f,btv:vec2f,btw:vec2f,btx:vec2f)->vec2f{let _e11=b_ep(max(btx.x*btv.x,btx.y*btv.y));if(_e11<=0f){return vec2(0f);}
let bud=btu*btv.xxy;let _e22=b_btt(bud.xz);let _e27=b_btt(-(bud.yz));return(1.4f*_e11)*((btw.x*_e22)+(btw.y*_e27));}
fn b_bvq(buf:f32,bug:vec2f,buh:vec3f,bui:vec2f,buj:vec2f,buk:vec2f,bul:f32)->Bbkz{var bvn:Bbkz=Bbkz(vec2(0f),0f,0f,1f,0f);var bvo:f32;var bvp:i32=0i;let but=max(buj.x,buj.y);let buu=length(bug);let buv=max(buu,60f);let buw=bug/vec2(buv);let bux=max(floor(buf)-2f,0f);let buy=max(.0011f,2f*but);bvo=bux;if(bux>0f){bvn.bkx=0f;}
bvn.bkv=smoothstep(3f,7f,buf)*(1f-smoothstep(100f,500f,buu));loop{let _e49=bvp;if(_e49<5i){}else{break;}
{let _e52=bvp;let buz=bux+f32(_e52);if((buf-buz)<-1.9f){break;}
let bva=buh+((buz+bul)*vec3f(1.31f,2.17f,.73f));let _e68=b_bue(bva,vec2f(48f,9f),bui,buj);let _e75=b_bue(bva,vec2f(150f,38f),bui,buj);let bvb=(1.9f*_e68.x)+dot(_e75,vec2f(1f,.45f));let bvc=select(1f,.35f,buz==0f)*smoothstep(0f,160f,buu);let bvd=(((buf-buz)-.5f)-(bvc*bvb))/length(vec2f(buv,150f*bvc));let bve=saturate((bvd/but)+.5f);if(bvd>0f){let _e106=bvo;bvo=max(_e106,buz+1f);}
if(buz==0f){bvn.bkx=1f-bve;}
if(bvd<=0f){let bvf=saturate(-(bvd)/buy);let _e121=bvn.bku;bvn.bku=_e121-((((buw*b_blj)*1.5f)*(1f-(bvf*bvf)))/vec2(buy));}else{let bvg=max(-.002f*dot(buk,buw),.0006f);let bvh=max(bvg,2.2f*but);let bvi=saturate(bvd/bvh);let _e145=bvn.bkv;bvn.bkv=max(_e145,((1f-(bvi*bvi))*bvg)/bvh);}`,
[5, 6],
`continuing{let _e153=bvp;bvp=_e153+1i;}`,
[5, 6],
`let _e155=bvo;let bvj=buh+((_e155+bul)*vec3f(1.31f,2.17f,.73f));let _e164=bvo;bvn.bky=_e164;let _e166=bvn.bkx;let bvk=(1f-_e166)*smoothstep(0f,250f,buu);let _e176=b_bue(bvj,vec2f(420f,60f),bui,buj);let _e180=b_bue(bvj,vec2f(170f,26f),bui,buj);let _e182=bvn.bku;bvn.bku=_e182+(bvk*vec2f((.75f*_e176.x)+(.45f*_e180.x),.3f*_e176.y));let _e197=bvo;let _e202=b_ws(vec3f(_e197,bul*4096f,3f));let _e211=b_bue(bvj,vec2f(30f,7f),bui,buj);bvn.bkw=((1.2f*(_e202.x-.5f))+(1.6f*_e211.x))+((.8f*bvk)*_e176.x);let _e221=bvn;return _e221;}
fn b_bvu(bvr:vec2f)->vec2f{let bvt=((bvr*bvr)*bvr)*bvr;return bvt/vec2(bvt.x+bvt.y);}
fn b_bwd(bvv:vec3f,bvw:vec2f,bvx:vec2f)->vec2f{let _e10=b_ep(max(bvx.x*bvw.x,bvx.y*bvw.y));if(_e10<=0f){return vec2(0f);}
let bwc=bvv*bvw.xxy;let _e20=b_btt(bwc.xz);let _e23=b_btt(-(bwc.yz));return(.72f*_e10)*(_e20+_e23);}
fn b_bwl(bwe:vec2f)->vec3f{let _e1=b_bly(bwe);let bwh=fract(bwe);let bwi=(bwh*bwh)*(vec2(3f)-(2f*bwh));let bwj=(6f*bwh)*(vec2(1f)-bwh);let bwk=mix(_e1.xz,_e1.yw,bwi.x);return vec3f(mix(bwk.x,bwk.y,bwi.y)-.5f,bwj.x*mix(_e1.y-_e1.x,_e1.w-_e1.z,bwi.y),bwj.y*(bwk.y-bwk.x));}
fn b_bwy(bwm:vec3f,bwn:vec2f,bwo:vec2f,bwp:vec2f)->vec3f{let _e11=b_ep(max(bwp.x*560f,bwp.y*470f));if(_e11<=0f){return vec3(0f);}
let bwv=bwm*vec3f(560f,560f,470f);let _e20=b_bwl(bwv.xz);let bww=bwn.x*_e20;let _e25=b_bwl(-(bwv.yz));let bwx=bwn.y*_e25;return _e11*vec3f(.55f*(bww.x+bwx.x),vec2f(.2352f,.1974f)*vec2f((bwo.x*bww.y)-(bwo.y*bwx.y),bww.z-bwx.z));}
fn b_bxj(bwz:vec3f,bxa:f32,bxb:f32,bxc:f32)->f32{let _e9=b_bmo(bwz,vec2f(8f,5f),vec2(0f));let _e15=b_bmo(bwz,vec2f(19f,13f),vec2(0f));let bxh=_e9+(.4f*_e15);let bxi=mix(.35f,.02f,smoothstep(.1f,.8f,bxc));return smoothstep(bxi,bxi+.24f,(bxh+(.4f*(.5f-bxa)))+(.12f*bxb));}
fn b_bzl(bxk:vec3f,bxl:vec2f,bxm:vec2f,bxn:vec3f,bxo:array<vec4f,4>)->Bble{var bzc:f32=-1f;var bzd:vec2f=vec2(.5f);var bze:vec3f;var bzf:Bble;var bzg:f32=0f;var bzh:vec3f=vec3(0f);var bzi:vec4f=vec4(-1f);var bzj:vec4f;var bzk:i32=0i;let bxu=bxo[1].w;let bxv=bxo[3].x;let bxw=bxv*vec3f(1f,1f,1f+(.5f*bxo[3].y));let bxx=max(bxm.x,bxm.y);let _e25=b_ep(bxx/(.25f*bxv));bze=bxk;bzf=Bble(bxn,vec2(0f),0f,0f);if(_e25>0f){let bxz=bxm/vec2(bxv);let bya=bxk/bxw;let _e45=b_bwd(bya,vec2(1.7f),bxz);let _e50=b_bwd(bya,vec2(3.4f),bxz);let _e56=b_bwd(bya,vec2(7f),bxz);let byc=((.8f*_e45)+(.2f*_e50))+(.07f*_e56);let byd=bya+vec3f(bxl*byc.x,byc.y);let bye=vec3<i32>(floor(byd));let byf=max(.0055f,bxx)/bxv;bzj=vec4(byf);bze=byd;loop{let _e82=bzk;if(_e82<27i){}else{break;}
{let _e85=bzk;let _e88=bzk;let _e93=bzk;let byg=vec3f((bye+vec3<i32>(_e85%3i,(_e88/3i)%3i,_e93/9i))-vec3(1i));let _e102=b_ws(byg);let _e103=b_wv(_e102);if(_e103<bxu){continue;}
let _e110=b_ws(byg+vec3f(101f,57f,211f));let byk=byg+vec3f(_e102,_e110.x);let byl=mix(.45f,.98f,_e110.y);let bym=byd-byk;let byn=length(bym);if(byn>=(byl+byf)){continue;}
if(byn>=byl){let _e123=bzi;bzi=vec4f(_e103,_e123.xyz);let _e127=bzj;bzj=vec4f(byn-byl,_e127.xyz);}else{let _e130=bzc;if(_e103>_e130){bzc=_e103;bzg=byl-byn;bzh=bym/vec3(max(byn,.0001f));bzd=_e102;bze=byk;}`,
[5, 6],
[5, 6],
`continuing{let _e138=bzk;bzk=_e138+1i;}`,
[5, 6],
`let _e140=bze;bze=_e140*bxw;let _e143=bzj;let _e144=bzi;let _e145=bzc;let byo=select(vec4(byf),_e143,_e144>vec4(_e145));let byp=min(min(byo.x,byo.y),min(byo.z,byo.w));let _e158=b_bwd(bya,vec2(1.1f),bxz);let byr=smoothstep(-.3f,.22f,_e158.x);let _e163=bzc;let bys=select(0f,1f,_e163>=0f);let byt=max(.0014f,2f*bxx);let _e173=bzg;let byu=saturate((_e173*bxv)/byt);let _e177=bzh;let _e181=bzh.z;let byv=vec2f(dot(_e177.xy,bxl),_e181);bzf.blc=((.85f*mix(.18f,1f,byr))*pow(1f-(byp/byf),1.6f))*min(1f,.0055f/bxx);let _e200=b_bvu(bxl);let _e201=b_bwy(bxk,_e200,bxl,bxm);let _e204=bzd;let _e212=bzd.y;bzf.blb=_e201.yz+(bys*((.22f*(_e204-vec2(.5f)))-(((((byv*byr)*mix(.5f,1.3f,_e212))*b_blj)*(1f-(byu*byu)))/vec2(byt))));let _e236=b_bue(bxk+vec3(.035f*_e45.y),vec2f(38f,11f),_e200,bxm);let byy=_e236.x;let _e244=b_ep(bxx*900f);let byz=(smoothstep(.05f,.25f,_e45.x)*_e244)*(1f-smoothstep(0f,.035f,abs(byy)));let _e255=bzd.y;let _e263=b_bue(bxk,vec2f(75f,48f),_e200,bxm);bzf.bld=(((1.5f*(_e255-.5f))+(1.7f*_e263.x))+_e201.x)-(1.8f*byz);}
let _e273=bzc;let _e279=bzc;let bza=mix(.42f,select(0f,saturate((_e273-bxu)/(1f-bxu)),_e279>=0f),_e25);let _e286=bze;let _e288=bzd.x;let _e292=b_bxj(_e286,bza,_e25*(_e288-.5f),bxu);let _e310=b_bnc(saturate((1f-(.34f*(1f-bza)))-(.72f*_e292)),bxo[0].xyz,bxo[1].xyz,bxo[2].xyz,bxn);bzf.bla=_e310;let _e312=bzf.blb;bzf.blb=_e312*_e25;let _e315=bzf.bld;bzf.bld=_e315*_e25;let _e320=bzf.blc;bzf.blc=mix(b_blk,_e320,_e25);let _e322=bzf;return _e322;}
fn b_cbz(bzm:Bcm,bzn:vec3f,bzo:f32,bzp:vec4f,bzq:vec2f,bzr:i32,bzs:Bch,bzt:vec3f,bzu:vec3f,bzv:vec3f,bzw:vec3f,bzx:vec2f,bzy:f32,bzz:vec3f,caa:vec3f,cab:array<vec4f,4>)->Bbkt{var cbt:Bbkz;var cbu:bool;var cbv:vec2f=vec2(0f);var cbw:i32=0i;var cbx:Bble;var cby:Bbkt;let cas=normalize(bzn.yz);let cat=cas*bzo;let cau=vec2f(-(cas.y),cas.x);let cav=vec3f(cat,bzn.x)+fract(cab[2].w*vec3f(1f,7f,13f));let _e34=b_ez(cas);let _e37=textureDimensions(bark_atlas_a,0i);let cax=f32(_e37.x);let cay=log2(max(1f,max(bzx.x/bzq.x,bzx.y/bzq.y)*cax));let _e51=b_aat(bzp,_e34,bzr,cay);let cba=saturate(bzy/b_blf);let cbb=((cba*b_blg)*(.05f-_e51))-(1.1f*(1f-cba));cbt=Bbkz(vec2(0f),(b_blh*smoothstep(0f,2f,cbb))*mix(.8f,1.2f,smoothstep(3f,7f,cbb)),0f,1f-smoothstep(0f,1f,cbb),max(cbb,0f));let _e94=b_ep(max(bzx.x,bzx.y)/.007f);if(cbb>-.35f){cbu=_e94>0f;}else{cbu=false;}
let _e102=cbu;if _e102{loop{let _e109=cbw;if(_e109<4i){}else{break;}
{let _e112=cbw;let _e116=cbw;let _e123=cbw;let cbe=vec2f(f32(_e112&1i),f32((_e116+1i)&1i))*f32(1i-(_e123&2i));let cbf=bzp+(.0015f*vec4f((cau.x*cbe.x)/bzq.x,cbe.y/bzq.y,(cau.y*cbe.x)/bzq.x,cbe.y/bzq.y));let _e149=cbv;let _e150=b_aat(cbf,_e34,bzr,cay);cbv=_e149-((((cbe*_e150)*cba)*b_blg)/vec2(2f*.0015f));}
continuing{let _e161=cbw;cbw=_e161+1i;}`,
[5, 6],
`let cbg=normalize(vec3f(0f,1f,0f)-(bzt*bzt.y));let cbh=cross(cbg,bzt);let cbi=sign((dot(bzs.bx,cbh)*dot(cau,bzs.cb))+(dot(bzs.by,cbh)*dot(cau,bzs.cc)));let cbj=vec2f(cbi*dot(bzw,cbh),dot(bzw,cbg))/vec2(max(dot(bzw,bzt),.15f));let cbk=vec2f(cbi*dot(bzv,cbh),dot(bzv,cbg))/vec2(max(dot(bzv,bzt),.15f*length(bzv)));let _e204=cbv;let cbl=clamp(1f+((dot(_e204,cbk)*bzy)/(cba*b_blg)),.25f,2f);let _e218=cbv;let _e220=cbv;let cbm=bzx/mix(vec2(1f),vec2(cbl),abs(_e218)/vec2(max(length(_e220),1f)));let _e229=cbv;let _e233=b_ep(b_bli*dot(abs(_e229),cbm));let cbn=_e94*_e233;if(cbn>0f){let _e237=cbv;let _e240=b_bvu(cau);let _e243=b_bvq(cbb,_e237,vec3f(cat,bzn.x),_e240,cbm,cbj,cab[2].w);let _e247=cbt.bkv;let _e253=cbt.bkx;let _e257=cbt.bky;cbt=Bbkz(cbn*_e243.bku,mix(_e247,_e243.bkv,cbn),cbn*_e243.bkw,mix(_e253,_e243.bkx,cbn),mix(_e257,_e243.bky,cbn));}`,
[5, 6],
`cbx=Bble(caa,vec2(0f),0f,0f);let _e268=cbt.bkx;if(_e268>0f){let _e271=b_bzl(cav,cau,bzx,caa,cab);cbx=_e271;}
let _e273=cbx.bla;let cbp=saturate((_e273+bzz)-caa);cby=Bbkt(bzm,bzz,0f);let _e284=cbt.bkx;cby.bkq.ci=normalize(mix(bzm.ci,bzt,mix(.55f,.85f,_e284)));let _e294=cby.bkq.ci;let _e296=cbt.bkx;let _e298=cbx.blb;let _e301=cbt.bku;let _e303=b_btj(bzs,cat,bzu,_e294,(_e296*_e298)+_e301);cby.bkq.ci=_e303;let _e307=cby.bkq.cl.z;cby.bkq.cl.z=_e307*.25f;let _e311=cbt.bky;let cbq=saturate(_e311/5f);let cbr=mix(bzz,vec3(dot(bzz,vec3f(.2126f,.7152f,.0722f))),.12f+(.38f*cbq))*mix(1f,.74f,cbq);let cbs=mix(1f,.3f,smoothstep(5.5f,10.3f,cbb));let _e339=cbt.bkw;let _e346=cbx.bld;let _e353=cbt.bkx;cby.bkr=mix((cbr*cbs)*(1f+(.3f*_e339)),cbp*(1f+(.27f*_e346)),_e353);let _e357=cbt.bkx;let _e361=cbx.blc;let _e364=cbt.bkv;cby.bks=max((.8f*_e357)*_e361,.62f*_e364);let _e368=cby;return _e368;}
fn b_ccg(cca:Bcm,ccb:Bcm,ccc:f32)->Bcm{if(ccc>=1f){return ccb;}
return Bcm(normalize(mix(cca.ci,ccb.ci,ccc)),cca.cj,cca.ck,mix(cca.cl,ccb.cl,ccc));}
fn b_ccn(cch:Bbko,cci:Bbkt,ccj:f32)->Bbko{return Bbko(mix(cch.bki,cci.bkr,ccj),cch.bkj*(1f-ccj),cch.bkk*(1f-ccj),mix(cch.bkl,cci.bks,ccj),mix(cch.bkm,1f,ccj),mix(cch.bkn,1f,ccj));}`,
[291, 295],
`fn b_bee(bat:Bbw,bau:Bch,bav:vec2f,baw:f32)->Bcz{var bdm:f32=1f;var bdn:bool;var bdo:Bdd;var bdp:vec3f;var bdq:bool;var bdr:bool;var bds:bool;var bdt:Bcm;var bdu:Bcz;var bdv:Bbko;var bdw:bool;var bdx:f32=0f;var bdy:vec3f=vec3f(.5f,0f,0f);var bdz:bool;var bea:vec2f=vec2(0f);var beb:bool;var bec:bool;var bed:bool;var cct:vec3f;var ccu:f32;var ccv:f32;var ccw:f32;var ccx:f32;let bbb=normalize(bat.br);let bbc=bat.bu.x;let bbd=normalize(bat.bt.yz);let bbe=bbd*bbc;let bbf=bau.bx;let bbg=bau.by;let bbh=bau.bz;let bbi=bau.ca;let _e19=u.ap.x;let bbj=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bdn=_e35>0f;}else{bdn=false;}`,
[296, 297],
`let _e67=b_za(bbc,max(bat.bu.y,0f));let _e68=b_ze(_e67);let _e71=u.am;let _e75=u.av;let bbn=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gp(bbc,_e81);let _e85=u.au;let bbp=mix(bbn,_e85.xyz,_e82);let _e91=u.aw.x;let _e94=u.bkp;let _e95=b_bog(bbc,_e91,_e94);let _e96=b_zh(bbc);let bbq=max(_e95,_e96);let _e101=u.an.x;let _e102=b_gy(_e101,_e68);let _e106=u.bf.w;let _e107=b_fk(bbc,_e106);let _e111=u.an.x;let bbs=smoothstep(1f,2.5f,_e107/max(_e111,.0001f));let _e118=b_zm(bbc,_e68);let _e119=b_zu(bbc,_e68,_e118);let bbu=bbq*_e119;let bbv=max(bat.bs.y,0f);let bbw=baw*smoothstep(1.8f,3.5f,bbv/max(bbc,.000001f));let _e135=u.az.z;let _e139=u.az.y;let _e147=u.az.x;let bbx=(_e135*smoothstep(0f,.001f,_e139))*smoothstep(0f,1f,_e147);let _e155=u.ba.w;let bby=saturate(bbx+_e155);let _e158=b_zy(_e68);bark_shuts=_e158;let _e162=b_yg();let _e169=u.an.x;let _e173=u.bi.x;let _e178=u.ao.y;let _e179=b_aeu(bat.bt,bbc,bat.bs,bbb,bav,bbu,_e68*_e162,bat.bv.z,_e169,i32(_e173),_e178,bau);bdo=_e179;let _e182=bdo.da;bdp=mix(_e182,bat.bt,bby*.9f);let _e190=u.bg;let bca=distance(_e190.xyz,bat.bs);if b_dv{bdq=bbq>0f;}else{bdq=false;}
let _e200=bdq;if _e200{bdr=bbx>0f;}else{bdr=false;}
let _e206=bdr;if _e206{let _e212=u.ao.z;bds=_e212>0f;}else{bds=false;}
let _e216=bds;if _e216{let _e219=u.bg;let bcb=dot(bbb,normalize(_e219.xyz-bat.bs));let bcc=max(bav.x,bav.y);let _e231=u.az.y;let _e238=u.ao.z;let bcd=((.03f*_e231)*bbx)*_e238;let _e248=b_ep(bcc/max(bcd,.00000001f));let bce=(((1f-smoothstep(3f,8f,bca))*_e248)*smoothstep(.24f,.65f,bcb))*bbs;if(bce>0f){let _e257=bdp;let bcf=normalize(_e257.yz);let _e261=bdp.x;let _e262=b_aip(bcf,_e261,bbc,bav);if(_e262>0f){let _e266=bdp.x;let _e268=b_ajn(bcf,_e266,bbc,_e68,bav,0f);let _e269=bdp;let _e274=b_alg(_e269,bbh,bbi,bbb,bbf,bbg,bat.bs,_e268-_e262,vec2f(_e268,0f),bbc,_e68,bav);let _e275=bdp;bdp=mix(_e275,_e274,bce);}`,
[5, 6],
[5, 6],
`let _e278=bdo;let _e282=u.an.x;let _e289=u.bi.x;let _e293=u.be;let _e301=u.an.x;let _e305=u.bf.w;let _e306=b_ars(bat.bt,_e278,bbc,bau,bbb,bbq*_e282,mix(.32f,_e102,bbq),i32(_e289),_e293.xy,bat.bs,mix(1f,bby,bbq),_e118,bbu,_e301,_e305);bdt=_e306;if(bbq<1f){let _e312=bdt;let _e313=bdm;let _e318=u.am.w;let _e321=u.az;let _e322=b_asv(bat.bt,bbc,_e312,bau,bav,bbp*_e313,_e318,_e82,_e321,baw);bdu=_e322;if(bbq<=0f){let _e325=bdu;return _e325;}`,
[5, 6],
`let _e326=bdp;let bcj=normalize(_e326.yz);let _e332=u.az.y;let bck=((.05f*_e332)*bbx)*smoothstep(.55f,1.2f,bca);let bcl=max(bav,vec2(bck));let _e347=u.bkp[1].w;if(_e347>0f){bdw=_e158<1f;}else{bdw=false;}
let _e355=bdw;if _e355{let bcm=u.bkp;let _e364=u.aw.x;let _e369=b_bsf(bbe,bat.bt.x,bbc,_e364,bav,bbp,bcm[0],bcm[1],bcm[2],bcm[3]);bdv=_e369;}
let _e376=u.bkp[1].w;bdx=_e376;let _e380=u.bc.x;let _e384=u.bc.y;let _e388=u.ba.w;let _e389=bdx;let _e390=b_atd(_e384,_e388,_e389);let _e393=u.bc;let bcn=vec4f(_e380,_e390,_e393.zw);let _e402=bdv.bkn;if!(max(_e402,_e158)<1f){let _e412=u.ao.x;bdz=_e412!=0f;}else{bdz=true;}
let _e416=bdz;if _e416{let _e418=bdp.x;let _e422=u.an.x;let _e425=u.ao;let _e430=u.ba.w;let _e432=b_ayj(bcj,_e418,bbc,_e422,bcl,bcn,vec3f(_e425.xw,_e430));bdy=_e432;}
let bcp=bdy;if b_dv{let _e443=u.az.z;beb=_e443>0f;}else{beb=false;}
let _e447=beb;if _e447{let _e453=u.az.y;bec=_e453>0f;}else{bec=false;}
let _e457=bec;if _e457{let _e461=u.az.z;let _e463=bdp.x;let _e466=u.az;let _e468=b_ahu(bcj,_e463,bbc,bcl,_e466,b_dx);bea=_e461*_e468;}
let _e472=bdt.cl.y;let _e476=u.ay.w;let bcq=_e472*_e476;let _e479=bdv.bkm;if(_e479>0f){let _e483=bdv.bkj;let _e484=b_bnf(_e483);let _e487=bdt.ci;bdt.ci=normalize(mix(bbb,_e487,_e484));let _e493=bdt.ci;let _e495=bdv.bkk;let _e496=b_btj(bau,bbe,bat.bs,_e493,_e495);bdt.ci=_e496;let _e501=bdt.cl.z;let _e503=bdv.bkm;let _e504=b_bnm(_e501,_e484,_e503);bdt.cl.z=_e504;let _e506=bdt.cj;bdt.cj=_e506*_e484;let _e510=bdt.ck;bdt.ck=mix(1f,_e510,_e484);let _e513=bea;bea=_e513*_e484;let _e517=bdo.dc;bdo.dc=mix(1f,_e517,_e484);}
if(_e158>0f){let _e522=bdt;let _e525=bdo.db;let _e529=u.an.x;let _e533=u.bc.y;let _e534=b_he(_e529,_e533);let _e538=u.bi.x;let _e543=u.bg;let _e549=u.bh;let _e553=u.am;let _e557=u.av;let _e562=u.aw.x;if!(_e562>0f){let _e571=u.aw.z;bed=_e571>0f;}else{bed=true;}
let _e575=bed;let _e579=u.bkp;let _e580=b_cbz(_e522,bat.bt,bbc,_e525,_e534,i32(_e538),bau,bbb,bat.bs,_e543.xyz-bat.bs,_e549.xyz,bav,bbu,bbp,select(_e553.xyz,_e557.xyz,_e575),_e579);let _e581=bdt;let _e583=b_ccg(_e581,_e580.bkq,_e158);bdt=_e583;let _e584=bdv;let _e585=b_ccn(_e584,_e580,_e158);bdv=_e585;}
let _e587=bea.x;let _e590=b_ayq(bbp,vec3f(bcq,_e587,bcp.y));cct=_e590;let _e593=bdv.bkm;if(_e593>0f){let _e597=bdv.bki;let _e599=bea.x;let _e602=b_ayq(_e597,vec3f(bcq,_e599,0f));let _e603=cct;let _e605=bdv.bkn;cct=mix(_e603,_e602,_e605);}
let _e608=bdt.cj;let bcu=max(_e608,0f);let _e612=bdt.cj;let bcv=max(-(_e612),0f);let _e616=cct;let bcw=dot(_e616,vec3f(.2126f,.7152f,.0722f));let _e623=cct;let _e627=u.as_;let bcx=(vec3(bcw)-_e623)+_e627.xyz;let _e632=u.bh;let bcy=smoothstep(-.45f,.65f,-(dot(bbb,_e632.xyz)));let _e641=u.bh;let bcz=saturate(.5f-(.5f*dot(bbb,_e641.xyz)));let bda=bcz*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbv));let _e658=cct;let _e661=u.aq;let _e666=u.aq.w;let _e672=u.ar;let _e677=u.ar.w;let _e682=u.as_.w;let _e689=u.at;let _e694=u.at.w;let bdb=((_e658+((_e661.xyz*_e666)*bcv))+(((_e672.xyz*_e677)+(bcx*_e682))*bcu))+((_e689.xyz*_e694)*bda);let _e701=u.ao.x;ccu=_e701*((2f*bcp.x)-1f);let _e709=ccu;let _e711=bdv.bkj;let _e712=b_bnf(_e711);ccu=_e709*_e712;let _e715=bdt.cj;let bdc=smoothstep(-.18f,.14f,_e715);let bdd=smoothstep(.015f,.003f,max(bav.x,bav.y));ccv=bcp.z;let _e727=ccv;let _e729=bdv.bkn;ccv=_e727*(1f-_e729);let _e735=ccv;let _e740=ccu;let bde=vec3(1f+((.1f*bbs)*_e735))+(((_e740*mix(.28f,.62f,bdc))*mix(1f,.45f,bdd))*vec3f(.32f,.27f,.19f));let bdf=1f-smoothstep(0f,.22f+bbc,bbv);let _e761=bdm;let _e763=bdt.ck;let _e767=u.am.w;let _e775=u.bf.x;let _e776=b_azv(bbv,bbc,bbb,_e761,bcv,_e763,bbw,_e767,bcq,bat.bv.x,bbe,bat.bt.x,bav,_e775);let bdh=_e776.ad;let _e780=bdt.cl.z;let _e786=u.ap.y;let _e792=u.ap.x;let _e799=bdt.cl.w;let bdi=(1f+_e780)+(((.6f*_e786)*smoothstep(0f,.02f,_e792))*_e799);let _e803=bdm;let bdj=saturate((((bdb*bde)*_e803)*bdi)*_e776.aa)*(1f-(.28f*bdh));let bdk=mix(bdj,_e776.ab,_e776.ac);if(_e776.ac>.001f){let bdl=normalize(bbb+vec3f(0f,.48f,0f));let _e828=bdt.ci;bdt.ci=normalize(mix(_e828,bdl,.52f*_e776.ac));}
let cco=max(bdf,bbw);let _e836=bdt.ck;let _e840=u.ap.z;ccw=_e836*(1f-(_e840*cco));let _e849=u.bc.x;let _e855=u.ba.w;let _e857=ccv;let ccp=((.018f*_e849)*_e855)*_e857;let _e862=u.az.y;let _e866=bea.y;let ccq=bbs*(((-.03f*_e862)*_e866)+ccp);let _e870=bdt;let _e874=u.am.w;let _e878=u.an.z;let _e879=b_bak(_e870,_e874,_e878,_e68,_e67,bcq,bdh);ccx=_e879;let _e881=ccx;ccx=mix(_e881,.95f,.85f*_e776.ac);let _e888=bdv.bkm;if(_e888>0f){let _e891=ccx;let _e893=bdv.bkj;ccx=saturate(_e891-(.19f*_e893));let _e898=ccw;let _e900=bdv.bkl;ccw=_e898*(1f-_e900);}
let _e907=u.bf.w;let _e908=b_fk(bbc,_e907);let _e912=u.an.x;let _e913=b_ff(_e908,_e912);let _e917=u.an.x;let ccr=(_e913*smoothstep(.015f,.032f,_e917))*(1f-smoothstep(.08f,.35f,bby));let _e928=bdt;let _e929=ccx;let _e930=ccw;let _e932=bdo.dc;let _e934=bdo.db;let _e935=b_ez(bbd);let ccs=Bcz(_e928,bdk,_e929,bcq,_e930,ccq,_e932,ccr,_e934,_e935,abs(bau.ce)+abs(bau.cf),_e776.ac);if(bbq<1f){let _e945=bdu;let _e946=b_bas(_e945,ccs,bbq);return _e946;}
return ccs;}`,
[311, 312],
[313, 322],
`fn tree_bark(biw:vec3f,bix:vec4f,biy:vec3f,biz:vec3f,bja:vec3f,bjb:mat4x4f,bjc:mat4x4f,bjd:mat4x4f,bje:mat4x4f,bjf:mat4x4f,ccy:mat4x4f)->mat4x4f{var bke:vec3f;var bkf:bool;var bkg:bool;let bjr=vec4(0f);u=Bbq(bjb[0],bjb[1],bjb[2],bjb[3],bjc[0],bjc[1],bjc[2],bjc[3],bjd[0],bjd[1],bjd[2],bjd[3],bje[0],bje[1],bje[2],bje[3],bjf[0],bjf[1],bjf[2],bjf[3],vec4f(biz,1f),vec4f(bja,0f),vec4(0u),bjr,bjr,bjr,bjr,bjr,bjr,bjr,array<vec4f,4>(ccy[0],ccy[1],ccy[2],ccy[3]));let _e49=u.bf.w;let _e53=u.ba.w;let _e57=u.an.x;let _e66=u.az.z;let _e70=u.az.x;let _e74=u.az.y;let _e79=b_xz(_e53*min(_e57/.002f,1f),_e66*min(_e70*_e74,1f));u.bf.w=_e49*(1f-_e79);let bjs=bix.w;let bjt=normalize(bix.yz);let bju=bjt*bjs;let bjv=Bbw(biy,biw,vec3f(bix.x,bjt),vec4f(bjs,biw.y,1f,0f),vec3f(0f,0f,1f));let _e98=dpdx(bju);let _e100=dpdy(bju);let _e104=fwidth(bix.x);let bjw=vec2f(length(_e98)+length(_e100),_e104);let _e109=u.an.x;let _e113=u.bf.w;let _e114=b_ye(_e109,_e113);let _e115=b_yg();let bjx=_e114*_e115;let _e121=u.an.x;let _e125=u.bc.y;let _e129=u.an.x;let _e130=b_ff(bjs,_e129);let _e132=b_yv(biw,bjv.bt,bjs,_e121,_e125,_e130*bjx);let _e134=b_bee(bjv,_e132,bjw,0f);let _e136=dpdx(biw);let _e137=dpdy(biw);let _e138=b_bem(_e134.cs,_e136,_e137);bke=_e134.cn.ci;if b_dv{let _e148=u.az.z;if!(_e148>0f){let _e157=u.ba.w;bkg=_e157>0f;}else{bkg=true;}
let _e161=bkg;bkf=_e161;}else{bkf=false;}
let _e163=bkf;if _e163{let _e164=bke;let _e165=dpdx(biw);let _e166=dpdy(biw);let _e169=b_bff(_e164,biw,_e165,_e166,_e138.x,_e138.y);bke=_e169;}
let _e170=bke;let _e177=u.bb.x;let _e186=u.ax;let _e190=u.as_.w;let _e195=u.an.x;let _e199=u.bc.y;let _e200=b_he(_e195,_e199);let _e202=b_biq(_e170,biw,_e134.co,_e134.cn,_e134.cp,_e177,0f,_e134.cq,_e134.cu,_e134.cv,_e134.cw,_e134.cx,_e186,_e190,_e134.cy,_e200,bju,bix.x);let bkc=max(-(_e134.cn.cj),0f);let bkd=max(dot(_e202.dp,bja),0f);let _e215=u.ao.y;let _e216=b_biv(bkc,bkd);let ccz=1f-(_e215*_e216);return mat4x4f(vec4f(_e202.dk,_e202.dm),vec4f(_e202.dp,_e134.cr),vec4f(_e134.ct*ccz,_e202.dn,0f,0f),bjr);}`];
