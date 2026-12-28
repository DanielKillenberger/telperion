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
`const b_dr:f32=1040f;const b_ds:f32=-1048f;const b_dt:f32=.8f;const b_du:vec3f=vec3f(.86f,1f,.46f);const b_dv:bool=true;const b_dw:vec2<i32>=vec2<i32>(1i,0i);const b_dx:vec2<i32>=vec2<i32>(5i,5i);const b_blf:f32=22f;const b_blg:f32=.002f;const b_blh:f32=.08f;var<private>bark_shuts:f32=0f;var<private>u:Bbq;@group(0)@binding(0)`,
[96, 104],
`fn b_ez(ew:vec2f)->f32{let ey=smoothstep(.36f,.64f,ew.x*ew.x);let _e8=bark_shuts;if(_e8>0f){let _e20=bark_shuts;return mix(ey,saturate(((ew.x*ew.x)-.27f)/.46f),_e20);}
return ey;}`,
[105, 150],
`fn b_blo(bli:f32,blj:f32,blk:f32)->f32{let _e3=b_tw(bli);return(_e3*smoothstep(0f,.1f,blj))*(1f-smoothstep(0f,.08f,blk));}`,
[150, 159],
`fn b_blv(blp:vec2f)->vec4f{var blu:vec4<u32>;let blr=vec2<i32>(floor(blp));let bls=bitcast<vec4<u32>>(vec4(blr.x)+vec4<i32>(0i,1i,0i,1i));let blt=bitcast<vec4<u32>>(vec4(blr.y)+vec4<i32>(0i,0i,1i,1i));blu=((bls*2654435769u)+(blt*2246822507u))+vec4(1757159915u);let _e30=blu;let _e31=blu;blu=(_e30^(_e31>>vec4(16u)))*2146121005u;let _e38=blu;let _e39=blu;blu=(_e38^(_e39>>vec4(15u)))*2221713035u;let _e46=blu;let _e47=blu;blu=_e46^(_e47>>vec4(16u));let _e52=blu;return vec4f(_e52&vec4(4095u))/vec4(4096f);}
fn b_bmc(blw:vec2f)->f32{let _e1=b_blv(blw);let blz=fract(blw);let bma=(blz*blz)*(vec2(3f)-(2f*blz));let bmb=mix(_e1.xz,_e1.yw,bma.x);return mix(bmb.x,bmb.y,bma.y)-.5f;}
fn b_bml(bmd:vec3f,bme:vec2f,bmf:vec2f)->f32{let _e10=b_ep(max(bmf.x*bme.x,bmf.y*bme.y));if(_e10<=0f){return 0f;}
let bmk=bmd*bme.xxy;let _e19=b_bmc(bmk.xz);let _e22=b_bmc(-(bmk.yz));return(.72f*_e10)*(_e19+_e22);}`,
[159, 176],
`fn b_bmz(bmm:f32,bmn:vec3f,bmo:vec3f,bmp:vec3f,bmq:vec3f)->vec3f{let bmw=bmm*3f;let bmx=mix(bmn,bmo,smoothstep(0f,1f,bmw));let bmy=mix(bmx,bmp,smoothstep(1f,2f,bmw));return mix(bmy,bmq,smoothstep(2f,3f,bmw));}
fn b_bnc(bna:f32)->f32{return 1f-(.96f*smoothstep(.08f,.74f,bna));}
fn b_bnj(bnd:f32,bne:f32,bnf:f32)->f32{return(bnd*bne)*(1f-((.8f*bnf)*smoothstep(.1f,.57f,-(bnd))));}
fn b_bnv(bnk:f32,bnl:f32,bnm:f32,bnn:vec4f)->f32{var bnt:vec2f=vec2f(.006f,.022f);var bnu:bool;if(bnl>0f){bnu=bnl<.022f;}else{bnu=false;}
let _e15=bnu;if _e15{let bns=max(.003f,bnl);bnt=vec2f(max(.0015f,bns*.27272728f),bns);}
let _e24=bnt.x;let _e26=bnt.y;return(bnm*smoothstep(_e24,_e26,bnk))*smoothstep(0f,.002f,min(bnn.x,bnn.w));}
fn b_bod(bnw:f32,bnx:f32,bny:array<vec4f,4>)->f32{var boc:bool;if!(bnx<=0f){boc=bnx>=.022f;}else{boc=true;}
let _e11=boc;if _e11{return 0f;}
let _e16=b_bnv(bnw,bnx,bny[1].w,bny[3]);return _e16*(1f-smoothstep(.012f,.022f,bnx));}
fn b_bok(boe:vec3f,bof:f32)->f32{let _e7=b_bml(boe,vec2f(.23f,.17f),vec2(0f));let _e8=b_ws(boe);let _e9=b_wv(_e8);let boj=_e9/max(bof*(1f+(1.4f*_e7)),.0001f);return select(1f,floor(3f*sqrt(boj))/3f,boj<1f);}
fn b_bsc(bol:vec2f,bom:f32,bon:f32,boo:f32,bop:vec2f,boq:vec3f,bor:vec4f,bos:vec4f,bot:vec4f,bou:vec4f)->Bbko{var brz:vec2f=vec2(0f);var bsa:array<vec3f,2>;var bsb:i32=0i;let bpf=smoothstep(0f,.08f,bor.w);let bpg=mix(smoothstep(0f,.05f,bos.w),bos.w,bpf);let _e20=b_bnv(bon,boo,bpg,bou);if(_e20<=0f){return Bbko(boq,0f,vec2(0f),0f,0f,0f);}
let bpi=mix(bpg,min(1f,bos.w/max(bor.w,.0001f)),bpf);let bpj=(_e20*bpi)/bpg;let bpk=bpg/bpi;let bpl=bon/bou.w;let bpm=mix(.5f,1f,smoothstep(.006f,.036f,bon));let bpn=bou.x*(.3f+(.7f*smoothstep(2.5f,20f,bpl)));let bpo=smoothstep(4f,16f,bou.y);let bpp=bpf*(1f-smoothstep(0f,1.1f,bou.y));let bpq=bpn*vec2f((1f+(3f*bor.w))*(1f-(.53f*bpo)),1f+bou.y);let bpr=vec2f(bpq.x*bpm,bpq.y);let bps=max(bop.x,bop.y)/min(bpr.x,bpr.y);let _e95=b_ep(bps);let bpu=mix(mix(boq,((bor.xyz+(3f*bos.xyz))+(5f*bot.xyz))/vec3(9f),bos.w),((bor.xyz+(2f*(bos.xyz+bot.xyz)))+boq)/vec3(6f),bpf);let bpv=mix(1f-(.5185185f*bos.w),.5f,bpf);if(_e95<=0f){return Bbko(mix(boq,bpu,bpk),(1f-bpv)*_e20,vec2(0f),0f,_e20,bpj);}
let bpw=fract(bot.w*vec3f(1f,7f,13f));let bpx=vec3f(bol,bom)+bpw;let _e154=b_bml(bpx,vec2f(9f,5.5f-(2.5f*bpo)),bop);let _e158=b_bml(bpx,vec2f(17f,12f),bop);let bqa=vec3f((bol/vec2(bpm))+bpw.xy,bpx.z)/bpq.xxy;let bqb=min(bpr.x,bpr.y);let bqc=vec2f(-(bol.y),bol.x)/vec2(bon);let _e180=b_bml(bqa,vec2f(1.6f,1.2f),bop/bpr);let _e185=b_bml(bqa,vec2f(4.3f,3.1f),bop/bpr);let bqf=mix(vec2f(1f,.21f),vec2f(.22f,1f),bpp);let bqg=bpr.x/bpr.y;let _e204=b_bml(bqa,mix(vec2f(2.6f,2.6f/bqg),10f*bqf,bpf),bop/bpr);let bqi=bpf*_e204;let _e208=b_bml(bpx,285f*bqf,bop);let bqj=bpf*_e208;let _e213=b_bml(bpx,vec2f(560f,29f),bop);let bqk=bpf*_e213;let _e223=b_bml(bpx,mix(vec2(3.7f/bpr.x),vec2f(174f,144f),bpf),bop);let bqm=bpf*_e223;let bqn=(.62f*(1f-bpf))*vec2f(_e204,bqg*_e223);let bqo=smoothstep(-.19f,.19f,bqj+(.45f*bqk))-.5f;let bqp=((.22f*bqi)+(.065f*bqo))+(.09f*bqj);let bqq=((.075f*bqm)+(.085f*bqk))*(1f-(.6f*bpo));let bqr=(((.55f*_e180)+(.24f*_e185))+(mix(.35f,1f,bpp)*bqp))+bqq;let bqs=(((.39f*_e185)-(.36f*_e180))+(mix(1f,.29f,bpp)*bqp))-bqq;let bqt=bpp*((.83f*_e158)+(.44f*_e185));let bqu=bqa+vec3f(bqc*(bqr+bqn.x),(bqs+bqt)+bqn.y);let _e297=b_xu(bqu,vec3(1f),true);let bqw=(((.33f*_e180)+(.2f*_e185))+(.095f*bqi))+(.06f*bqk);let bqx=(_e154+(.42f*_e158))+(.16f*_e185);loop{let _e321=bsb;if(_e321<2i){}else{break;}
{let _e326=bsb;let bqy=floor((bqu+_e297.aj)+(f32(1i-_e326)*_e297.ak));let _e334=b_ws(bqy);let _e335=b_wv(_e334);let bra=smoothstep(-.14f,.04f,bqx+(.22f*(.5f-_e335)));let _e344=bsb;let _e347=b_bok(bqy,bos.w);brz[_e344]=mix(_e347,mix(1f,saturate(_e335+bqw),bra),bpf);let _e353=bsb;let _e355=bsb;let _e357=brz[_e355];let _e361=b_bmz(_e357,bor.xyz,bos.xyz,bot.xyz,boq);bsa[_e353]=_e361;}
continuing{let _e363=bsb;bsb=_e363+1i;}`,
[5, 6],
`let brb=length(_e297.ak)/max(length(_e297.ak/bpr.xxy),.00001f);let brc=_e297.ag*brb;let brd=max(bop.x,bop.y);let bre=max(.014f*bqb,brd*1.08f);let brf=.5f+(.5f*smoothstep(0f,bre,brc));let _e391=brz.y;let _e393=brz.x;let brg=mix(bpv,mix(_e391,_e393,brf),_e95);let _e397=brz.x;let _e399=brz.y;let brh=_e397-_e399;let bri=smoothstep(0f,.29f,abs(brh));let brj=smoothstep(-.27f,.25f,(_e185+(.58f*bqi))+(.36f*bqm));let brk=clamp(.21f*bqb,.0033f,.011f)*mix(.32f,1.15f,brj);let brl=brc/max(brk,brd);let _e428=b_ep((.58f*brd)/brk);let brm=_e95*_e428;let brn=(((bou.z*brm)*bri)*mix(.12f,1f,brj))*((2f*brf)-1f);let bro=(1f-smoothstep(.16f,1f,brl))*select(0f,brn,brh>0f);let brp=(1f-smoothstep(.1f,1.28f,brl))*select(0f,brn,brh<0f);let brq=vec2f(dot(_e297.ak.xy,bqc),_e297.ak.z)/bpr;let brr=brq/vec2(max(length(brq),.00001f));let brs=mix(1.42f,-.94f,smoothstep(.18f,.56f,brl));let brt=smoothstep(.2f,.55f,-(bqk)-(.28f*bqi));let bru=((((1f+(.4f*bqk))+(.12f*bqi))+(.15f*_e185))+(.18f*bqm))-(.47f*brt);let _e504=bsa[1];let _e506=bsa[0];let brv=mix(_e504,_e506,brf)*bru;let brw=mix(brv,vec3f(.86f,.75f,.58f)*bru,.28f*bro);let brx=mix(bpu,brw,_e95);let bry=(_e20*(1f-brg))*(1f-(.85f*bro));return Bbko(mix(boq,saturate(brx),bpk),bry,((brr*brs)*_e20)*bro,(.86f*_e20)*brp,_e20,bpj);}`,
[176, 187],
`fn b_zy(zv:f32)->f32{var zx:f32=0f;let _e3=b_yg();let _e9=u.bkp[1].w;let _e13=u.ba.w;let _e14=b_blo(zv*_e3,_e9,_e13);zx=_e14;let _e15=zx;return _e15;}
fn b_bss(bsd:f32,bse:f32,bsf:f32,bsg:f32)->vec2f{var bsr:bool;if!(bsf<=0f){bsr=bsf>=1f;}else{bsr=true;}
let _e12=bsr;if _e12{return vec2f(mix(bsd,bse,bsf),bsf);}
let bsl=6.2831855f*bsg;let bsm=((.55f*sin(3f*bsl))+(.33f*sin((7f*bsl)+1.3f)))+(.12f*sin((16f*bsl)+4.1f));let bsn=bsf+(((1.1f*bsm)*bsf)*(1f-bsf));let bso=max(bsd,bsn*bsn);let bsp=max(bse,(1f-bsn)*(1f-bsn));let bsq=smoothstep(-.05f,.05f,bso-bsp);let _e62=bark_shuts;return mix(vec2f(mix(bsd,bse,bsf),bsf),vec2f(mix(bso,bsp,bsq),bsq),_e62);}
fn b_aah(zz:f32,aaa:f32,aab:f32,aac:f32)->f32{let _e5=bark_shuts;if(_e5>0f){let _e8=b_bss(zz,aaa,aab,aac);return _e8.x;}
return mix(zz,aaa,aab);}`,
[189, 233],
`fn b_aip(aif:vec2f,aig:f32,aih:f32,aii:vec2f)->f32{var ain:bool;var aio:bool;if true{let _e10=u.az.z;ain=_e10<=0f;}else{ain=true;}`,
[234, 246],
`fn b_alp(alh:f32,ali:f32,alj:f32,alk:f32)->f32{let _e5=bark_shuts;if(_e5>0f){let _e8=b_bss(alh,ali,alj,alk);return _e8.y;}
return alj;}`,
[247, 288],
`let axz=(axh*axj)/vec2(axk);let _e65=b_axa(axz,axi,axk,axv,axl,vec2(.5f),axm,axn);let _e69=b_ats(axm.w,axn.z);let _e71=b_atn(axm.z,_e69,axn.y);let ayc=mix(.5f,_e65.df,axx*_e41);let ayd=(_e65.de-_e71)*_e41;if true{ayi=axn.z<=0f;}else{ayi=true;}`,
[289, 291],
[312, 313],
`fn b_btg(bst:Bch,bsu:vec2f,bsv:vec3f,bsw:vec3f,bsx:vec2f)->vec3f{let btd=vec2f(-(bsu.y),bsu.x);let bte=vec2f(dot(btd,bst.cb),bst.bz.x);let btf=vec2f(dot(btd,bst.cc),bst.ca.x);let _e23=b_bff(bsw,bsv,bst.bx,bst.by,dot(bsx,bte),dot(bsx,btf));return _e23;}
fn b_btq(bth:vec2f)->vec2f{var btp:vec4<u32>;let btj=vec2<i32>(floor(bth));let btk=fract(bth);let btl=(btk*btk)*(vec2(3f)-(2f*btk));let btm=bitcast<vec4<u32>>(vec4(btj.x)+vec4<i32>(0i,1i,0i,1i));let btn=bitcast<vec4<u32>>(vec4(btj.y)+vec4<i32>(0i,0i,1i,1i));btp=((btm*2654435769u)+(btn*2246822507u))+vec4(1757159915u);let _e38=btp;let _e39=btp;btp=(_e38^(_e39>>vec4(16u)))*2146121005u;let _e46=btp;let _e47=btp;btp=(_e46^(_e47>>vec4(15u)))*2221713035u;let _e54=btp;let _e55=btp;btp=_e54^(_e55>>vec4(16u));let bto=vec4f((1f-btl.x)*(1f-btl.y),btl.x*(1f-btl.y),(1f-btl.x)*btl.y,btl.x*btl.y);let _e81=btp;let _e87=btp;return(vec2f(dot(vec4f(_e81&vec4(4095u)),bto),dot(vec4f(_e87>>vec4(20u)),bto))/vec2(4096f))-vec2(.5f);}
fn b_bub(btr:vec3f,bts:vec2f,btt:vec2f,btu:vec2f)->vec2f{let _e11=b_ep(max(btu.x*bts.x,btu.y*bts.y));if(_e11<=0f){return vec2(0f);}
let bua=btr*bts.xxy;let _e22=b_btq(bua.xz);let _e27=b_btq(-(bua.yz));return(1.4f*_e11)*((btt.x*_e22)+(btt.y*_e27));}
fn b_bvl(buc:f32,bud:vec2f,bue:vec3f,buf:vec2f,bug:vec2f,buh:vec2f,bui:f32)->Bbkz{var bvi:Bbkz=Bbkz(vec2(0f),0f,0f,1f,0f);var bvj:f32;var bvk:i32=0i;let buq=max(bug.x,bug.y);let bur=length(bud);let bus=max(bur,60f);let but=bud/vec2(bus);let buu=max(floor(buc)-2f,0f);let buv=max(.0011f,.7f*buq);bvj=buu;if(buu>0f){bvi.bkx=0f;}
bvi.bkv=smoothstep(3f,7f,buc)*(1f-smoothstep(100f,500f,bur));loop{let _e49=bvk;if(_e49<5i){}else{break;}
{let _e52=bvk;let buw=buu+f32(_e52);if((buc-buw)<-1.9f){break;}
let bux=bue+((buw+bui)*vec3f(1.31f,2.17f,.73f));let _e68=b_bub(bux,vec2f(48f,9f),buf,bug);let _e75=b_bub(bux,vec2f(150f,38f),buf,bug);let buy=(1.9f*_e68.x)+dot(_e75,vec2f(1f,.45f));let buz=select(1f,.35f,buw==0f)*smoothstep(0f,160f,bur);let bva=(((buc-buw)-.5f)-(buz*buy))/bus;let bvb=saturate((bva/buq)+.5f);if(bva>0f){let _e102=bvj;bvj=max(_e102,buw+1f);}
if(buw==0f){bvi.bkx=1f-bvb;}
if(bva<=0f){let bvc=saturate(-(bva)/buv);let _e117=bvi.bku;bvi.bku=_e117-((((but*b_blg)*1.5f)*(1f-(bvc*bvc)))/vec2(buv));}else{let bvd=max(-.002f*dot(buh,but),.0006f);let bve=saturate(bva/max(bvd,buq));let _e139=bvi.bkv;bvi.bkv=max(_e139,(1f-(bve*bve))*min(1f,bvd/buq));}`,
[5, 6],
`continuing{let _e149=bvk;bvk=_e149+1i;}`,
[5, 6],
`let _e151=bvj;let bvf=bue+((_e151+bui)*vec3f(1.31f,2.17f,.73f));let _e160=bvj;bvi.bky=_e160;let _e164=b_bub(bvf,vec2f(420f,60f),buf,bug);let _e168=b_bub(bvf,vec2f(170f,26f),buf,bug);let _e170=bvi.bku;let _e172=bvi.bkx;bvi.bku=_e170+((1f-_e172)*vec2f((.75f*_e164.x)+(.45f*_e168.x),.3f*_e164.y));let _e189=bvj;let _e194=b_ws(vec3f(_e189,bui*4096f,3f));let _e203=b_bub(bvf,vec2f(30f,7f),buf,bug);bvi.bkw=((1.2f*(_e194.x-.5f))+(1.6f*_e203.x))+(.8f*_e164.x);let _e212=bvi;return _e212;}
fn b_bvp(bvm:vec2f)->vec2f{let bvo=((bvm*bvm)*bvm)*bvm;return bvo/vec2(bvo.x+bvo.y);}
fn b_bvy(bvq:vec3f,bvr:vec2f,bvs:vec2f)->vec2f{let _e10=b_ep(max(bvs.x*bvr.x,bvs.y*bvr.y));if(_e10<=0f){return vec2(0f);}
let bvx=bvq*bvr.xxy;let _e20=b_btq(bvx.xz);let _e23=b_btq(-(bvx.yz));return(.72f*_e10)*(_e20+_e23);}
fn b_bwg(bvz:vec2f)->vec3f{let _e1=b_blv(bvz);let bwc=fract(bvz);let bwd=(bwc*bwc)*(vec2(3f)-(2f*bwc));let bwe=(6f*bwc)*(vec2(1f)-bwc);let bwf=mix(_e1.xz,_e1.yw,bwd.x);return vec3f(mix(bwf.x,bwf.y,bwd.y)-.5f,bwe.x*mix(_e1.y-_e1.x,_e1.w-_e1.z,bwd.y),bwe.y*(bwf.y-bwf.x));}
fn b_bwt(bwh:vec3f,bwi:vec2f,bwj:vec2f,bwk:vec2f)->vec3f{let _e11=b_ep(max(bwk.x*560f,bwk.y*470f));if(_e11<=0f){return vec3(0f);}
let bwq=bwh*vec3f(560f,560f,470f);let _e20=b_bwg(bwq.xz);let bwr=bwi.x*_e20;let _e25=b_bwg(-(bwq.yz));let bws=bwi.y*_e25;return _e11*vec3f(.55f*(bwr.x+bws.x),vec2f(.2352f,.1974f)*vec2f((bwj.x*bwr.y)-(bwj.y*bws.y),bwr.z-bws.z));}
fn b_bxe(bwu:vec3f,bwv:f32,bww:f32,bwx:f32)->f32{let _e9=b_bml(bwu,vec2f(8f,5f),vec2(0f));let _e15=b_bml(bwu,vec2f(19f,13f),vec2(0f));let bxc=_e9+(.4f*_e15);let bxd=mix(.35f,.02f,smoothstep(.1f,.8f,bwx));return smoothstep(bxd,bxd+.24f,(bxc+(.4f*(.5f-bwv)))+(.12f*bww));}
fn b_bzg(bxf:vec3f,bxg:vec2f,bxh:vec2f,bxi:vec3f,bxj:array<vec4f,4>)->Bble{var byx:f32=-1f;var byy:vec2f=vec2(.5f);var byz:vec3f;var bza:Bble;var bzb:f32=0f;var bzc:vec3f=vec3(0f);var bzd:vec4f=vec4(-1f);var bze:vec4f;var bzf:i32=0i;let bxp=bxj[1].w;let bxq=bxj[3].x;let bxr=bxq*vec3f(1f,1f,1f+(.5f*bxj[3].y));let bxs=max(bxh.x,bxh.y);let _e25=b_ep(bxs/(.6f*bxq));byz=bxf;bza=Bble(bxi,vec2(0f),0f,0f);if(_e25>0f){let bxu=bxh/vec2(bxq);let bxv=bxf/bxr;let _e45=b_bvy(bxv,vec2(1.7f),bxu);let _e50=b_bvy(bxv,vec2(3.4f),bxu);let _e56=b_bvy(bxv,vec2(7f),bxu);let bxx=((.8f*_e45)+(.2f*_e50))+(.07f*_e56);let bxy=bxv+vec3f(bxg*bxx.x,bxx.y);let bxz=vec3<i32>(floor(bxy));let bya=max(.0055f,bxs)/bxq;bze=vec4(bya);byz=bxy;loop{let _e82=bzf;if(_e82<27i){}else{break;}
{let _e85=bzf;let _e88=bzf;let _e93=bzf;let byb=vec3f((bxz+vec3<i32>(_e85%3i,(_e88/3i)%3i,_e93/9i))-vec3(1i));let _e102=b_ws(byb);let _e103=b_wv(_e102);if(_e103<bxp){continue;}
let _e110=b_ws(byb+vec3f(101f,57f,211f));let byf=byb+vec3f(_e102,_e110.x);let byg=mix(.45f,.98f,_e110.y);let byh=bxy-byf;let byi=length(byh);if(byi>=(byg+bya)){continue;}
if(byi>=byg){let _e123=bzd;bzd=vec4f(_e103,_e123.xyz);let _e127=bze;bze=vec4f(byi-byg,_e127.xyz);}else{let _e130=byx;if(_e103>_e130){byx=_e103;bzb=byg-byi;bzc=byh/vec3(max(byi,.0001f));byy=_e102;byz=byf;}`,
[5, 6],
[5, 6],
`continuing{let _e138=bzf;bzf=_e138+1i;}`,
[5, 6],
`let _e140=byz;byz=_e140*bxr;let _e143=bze;let _e144=bzd;let _e145=byx;let byj=select(vec4(bya),_e143,_e144>vec4(_e145));let byk=min(min(byj.x,byj.y),min(byj.z,byj.w));let _e158=b_bvy(bxv,vec2(1.1f),bxu);let bym=smoothstep(-.3f,.22f,_e158.x);let _e163=byx;let byn=select(0f,1f,_e163>=0f);let byo=max(.0014f,.7f*bxs);let _e173=bzb;let byp=saturate((_e173*bxq)/byo);let _e177=bzc;let _e181=bzc.z;let byq=vec2f(dot(_e177.xy,bxg),_e181);bza.blc=((.85f*mix(.18f,1f,bym))*pow(1f-(byk/bya),1.6f))*min(1f,.0055f/bxs);let _e200=b_bvp(bxg);let _e201=b_bwt(bxf,_e200,bxg,bxh);let _e204=byy;let _e212=byy.y;bza.blb=_e201.yz+(byn*((.22f*(_e204-vec2(.5f)))-(((((byq*bym)*mix(.5f,1.3f,_e212))*b_blg)*(1f-(byp*byp)))/vec2(byo))));let _e236=b_bub(bxf+vec3(.035f*_e45.y),vec2f(38f,11f),_e200,bxh);let byt=_e236.x;let _e244=b_ep(bxs*500f);let byu=(smoothstep(.05f,.25f,_e45.x)*_e244)*(1f-smoothstep(0f,.035f,abs(byt)));let _e255=byy.y;let _e263=b_bub(bxf,vec2f(75f,48f),_e200,bxh);bza.bld=(((1.5f*(_e255-.5f))+(1.7f*_e263.x))+_e201.x)-(1.8f*byu);}
let _e273=byx;let _e279=byx;let byv=mix(.42f,select(0f,saturate((_e273-bxp)/(1f-bxp)),_e279>=0f),_e25);let _e286=byz;let _e288=byy.x;let _e292=b_bxe(_e286,byv,_e25*(_e288-.5f),bxp);let _e310=b_bmz(saturate((1f-(.34f*(1f-byv)))-(.72f*_e292)),bxj[0].xyz,bxj[1].xyz,bxj[2].xyz,bxi);bza.bla=_e310;let _e312=bza.blb;bza.blb=_e312*_e25;let _e315=bza.bld;bza.bld=_e315*_e25;let _e320=bza.blc;bza.blc=mix(b_blh,_e320,_e25);let _e322=bza;return _e322;}
fn b_cbf(bzh:Bcm,bzi:vec3f,bzj:f32,bzk:vec4f,bzl:vec2f,bzm:i32,bzn:Bch,bzo:vec3f,bzp:vec3f,bzq:vec3f,bzr:vec2f,bzs:vec3f,bzt:array<vec4f,4>)->Bbkt{var cba:Bbkz=Bbkz(vec2(0f),0f,0f,1f,0f);var cbb:vec2f=vec2(0f);var cbc:i32=0i;var cbd:Bble;var cbe:Bbkt;let cah=normalize(bzi.yz);let cai=cah*bzj;let caj=vec2f(-(cah.y),cah.x);let cak=vec3f(cai,bzi.x)+fract(bzt[2].w*vec3f(1f,7f,13f));let _e31=b_ez(cah);let _e34=textureDimensions(bark_atlas_a,0i);let cam=f32(_e34.x);let can=log2(max(1f,max(bzr.x/bzl.x,bzr.y/bzl.y)*cam));let _e48=b_aat(bzk,_e31,bzm,can);let cap=b_blf*(.05f-_e48);if(cap>-.35f){loop{let _e69=cbc;if(_e69<4i){}else{break;}
{let _e72=cbc;let _e76=cbc;let _e83=cbc;let car=vec2f(f32(_e72&1i),f32((_e76+1i)&1i))*f32(1i-(_e83&2i));let cas=bzk+(.0015f*vec4f((caj.x*car.x)/bzl.x,car.y/bzl.y,(caj.y*car.x)/bzl.x,car.y/bzl.y));let _e109=cbb;let _e110=b_aat(cas,_e31,bzm,can);cbb=_e109-(((car*_e110)*b_blf)/vec2(2f*.0015f));}
continuing{let _e120=cbc;cbc=_e120+1i;}`,
[5, 6],
`let cat=max(dot(bzq,bzo),.15f);let cau=normalize(vec3f(0f,1f,0f)-(bzo*bzo.y));let cav=cross(cau,bzo);let caw=sign((dot(bzn.bx,cav)*dot(caj,bzn.cb))+(dot(bzn.by,cav)*dot(caj,bzn.cc)));let _e146=cbb;let _e149=b_bvp(caj);let _e158=b_bvl(cap,_e146,vec3f(cai,bzi.x),_e149,bzr,vec2f(caw*dot(bzq,cav),dot(bzq,cau))/vec2(cat),bzt[2].w);cba=_e158;}
cbd=Bble(bzs,vec2(0f),0f,0f);let _e166=cba.bkx;if(_e166>0f){let _e169=b_bzg(cak,caj,bzr,bzs,bzt);cbd=_e169;}
cbe=Bbkt(bzh,bzs,0f);let _e177=cba.bkx;cbe.bkq.ci=normalize(mix(bzh.ci,bzo,mix(.55f,.85f,_e177)));let _e187=cbe.bkq.ci;let _e189=cba.bkx;let _e191=cbd.blb;let _e194=cba.bku;let _e196=b_btg(bzn,cai,bzp,_e187,(_e189*_e191)+_e194);cbe.bkq.ci=_e196;let _e200=cbe.bkq.cl.z;cbe.bkq.cl.z=_e200*.25f;let _e204=cba.bky;let cax=saturate(_e204/5f);let cay=mix(bzs,vec3(dot(bzs,vec3f(.2126f,.7152f,.0722f))),.12f+(.38f*cax))*mix(1f,.74f,cax);let caz=mix(1f,.3f,1f-smoothstep(-.42f,-.2f,_e48));let _e234=cba.bkw;let _e241=cbd.bla;let _e243=cbd.bld;let _e250=cba.bkx;cbe.bkr=mix((cay*caz)*(1f+(.3f*_e234)),_e241*(1f+(.27f*_e243)),_e250);let _e254=cba.bkx;let _e258=cbd.blc;let _e261=cba.bkv;cbe.bks=max((.8f*_e254)*_e258,.62f*_e261);let _e265=cbe;return _e265;}
fn b_cbm(cbg:Bcm,cbh:Bcm,cbi:f32)->Bcm{if(cbi>=1f){return cbh;}
return Bcm(normalize(mix(cbg.ci,cbh.ci,cbi)),cbg.cj,cbg.ck,mix(cbg.cl,cbh.cl,cbi));}
fn b_cbt(cbn:Bbko,cbo:Bbkt,cbp:f32)->Bbko{return Bbko(mix(cbn.bki,cbo.bkr,cbp),cbn.bkj*(1f-cbp),cbn.bkk*(1f-cbp),mix(cbn.bkl,cbo.bks,cbp),mix(cbn.bkm,1f,cbp),mix(cbn.bkn,1f,cbp));}`,
[291, 295],
`fn b_bee(bat:Bbw,bau:Bch,bav:vec2f,baw:f32)->Bcz{var bdm:f32=1f;var bdn:bool;var bdo:Bdd;var bdp:vec3f;var bdq:bool;var bdr:bool;var bds:bool;var bdt:Bcm;var bdu:Bcz;var bdv:Bbko;var bdw:bool;var bdx:f32=0f;var bdy:vec3f=vec3f(.5f,0f,0f);var bdz:bool;var bea:vec2f=vec2(0f);var beb:bool;var bec:bool;var bed:vec3f;var cbz:f32;var cca:f32;var ccb:f32;var ccc:f32;let bbb=normalize(bat.br);let bbc=bat.bu.x;let bbd=normalize(bat.bt.yz);let bbe=bbd*bbc;let bbf=bau.bx;let bbg=bau.by;let bbh=bau.bz;let bbi=bau.ca;let _e19=u.ap.x;let bbj=max(_e19,.0001f);let _e27=u.ap.x;if(_e27>0f){let _e35=u.ap.y;bdn=_e35>0f;}else{bdn=false;}`,
[296, 297],
`let _e67=b_za(bbc,max(bat.bu.y,0f));let _e68=b_ze(_e67);let _e71=u.am;let _e75=u.av;let bbn=mix(_e71.xyz,_e75.xyz,_e67);let _e81=u.au.w;let _e82=b_gp(bbc,_e81);let _e85=u.au;let bbp=mix(bbn,_e85.xyz,_e82);let _e91=u.aw.x;let _e94=u.bkp;let _e95=b_bod(bbc,_e91,_e94);let _e96=b_zh(bbc);let bbq=max(_e95,_e96);let _e101=u.an.x;let _e102=b_gy(_e101,_e68);let _e106=u.bf.w;let _e107=b_fk(bbc,_e106);let _e111=u.an.x;let bbs=smoothstep(1f,2.5f,_e107/max(_e111,.0001f));let _e118=b_zm(bbc,_e68);let _e119=b_zu(bbc,_e68,_e118);let bbu=bbq*_e119;let bbv=max(bat.bs.y,0f);let bbw=baw*smoothstep(1.8f,3.5f,bbv/max(bbc,.000001f));let _e135=u.az.z;let _e139=u.az.y;let _e147=u.az.x;let bbx=(_e135*smoothstep(0f,.001f,_e139))*smoothstep(0f,1f,_e147);let _e155=u.ba.w;let bby=saturate(bbx+_e155);let _e158=b_zy(_e68);bark_shuts=_e158;let _e162=b_yg();let _e169=u.an.x;let _e173=u.bi.x;let _e178=u.ao.y;let _e179=b_aeu(bat.bt,bbc,bat.bs,bbb,bav,bbu,_e68*_e162,bat.bv.z,_e169,i32(_e173),_e178,bau);bdo=_e179;let _e182=bdo.da;bdp=mix(_e182,bat.bt,bby*.9f);let _e190=u.bg;let bca=distance(_e190.xyz,bat.bs);if b_dv{bdq=bbq>0f;}else{bdq=false;}
let _e200=bdq;if _e200{bdr=bbx>0f;}else{bdr=false;}
let _e206=bdr;if _e206{let _e212=u.ao.z;bds=_e212>0f;}else{bds=false;}
let _e216=bds;if _e216{let _e219=u.bg;let bcb=dot(bbb,normalize(_e219.xyz-bat.bs));let bcc=max(bav.x,bav.y);let _e231=u.az.y;let _e238=u.ao.z;let bcd=((.03f*_e231)*bbx)*_e238;let _e248=b_ep(bcc/max(bcd,.00000001f));let bce=(((1f-smoothstep(3f,8f,bca))*_e248)*smoothstep(.24f,.65f,bcb))*bbs;if(bce>0f){let _e257=bdp;let bcf=normalize(_e257.yz);let _e261=bdp.x;let _e262=b_aip(bcf,_e261,bbc,bav);if(_e262>0f){let _e266=bdp.x;let _e268=b_ajn(bcf,_e266,bbc,_e68,bav,0f);let _e269=bdp;let _e274=b_alg(_e269,bbh,bbi,bbb,bbf,bbg,bat.bs,_e268-_e262,vec2f(_e268,0f),bbc,_e68,bav);let _e275=bdp;bdp=mix(_e275,_e274,bce);}`,
[5, 6],
[5, 6],
`let _e278=bdo;let _e282=u.an.x;let _e289=u.bi.x;let _e293=u.be;let _e301=u.an.x;let _e305=u.bf.w;let _e306=b_ars(bat.bt,_e278,bbc,bau,bbb,bbq*_e282,mix(.32f,_e102,bbq),i32(_e289),_e293.xy,bat.bs,mix(1f,bby,bbq),_e118,bbu,_e301,_e305);bdt=_e306;if(bbq<1f){let _e312=bdt;let _e313=bdm;let _e318=u.am.w;let _e321=u.az;let _e322=b_asv(bat.bt,bbc,_e312,bau,bav,bbp*_e313,_e318,_e82,_e321,baw);bdu=_e322;if(bbq<=0f){let _e325=bdu;return _e325;}`,
[5, 6],
`let _e326=bdp;let bcj=normalize(_e326.yz);let _e332=u.az.y;let bck=((.05f*_e332)*bbx)*smoothstep(.55f,1.2f,bca);let bcl=max(bav,vec2(bck));let _e347=u.bkp[1].w;if(_e347>0f){bdw=_e158<1f;}else{bdw=false;}
let _e355=bdw;if _e355{let bcm=u.bkp;let _e364=u.aw.x;let _e369=b_bsc(bbe,bat.bt.x,bbc,_e364,bav,bbp,bcm[0],bcm[1],bcm[2],bcm[3]);bdv=_e369;}
let _e376=u.bkp[1].w;bdx=_e376;let _e380=u.bc.x;let _e384=u.bc.y;let _e388=u.ba.w;let _e389=bdx;let _e390=b_atd(_e384,_e388,_e389);let _e393=u.bc;let bcn=vec4f(_e380,_e390,_e393.zw);let _e402=bdv.bkn;if!(max(_e402,_e158)<1f){let _e412=u.ao.x;bdz=_e412!=0f;}else{bdz=true;}
let _e416=bdz;if _e416{let _e418=bdp.x;let _e422=u.an.x;let _e425=u.ao;let _e430=u.ba.w;let _e432=b_ayj(bcj,_e418,bbc,_e422,bcl,bcn,vec3f(_e425.xw,_e430));bdy=_e432;}
let bcp=bdy;if b_dv{let _e443=u.az.z;beb=_e443>0f;}else{beb=false;}
let _e447=beb;if _e447{let _e453=u.az.y;bec=_e453>0f;}else{bec=false;}
let _e457=bec;if _e457{let _e461=u.az.z;let _e463=bdp.x;let _e466=u.az;let _e468=b_ahu(bcj,_e463,bbc,bcl,_e466,b_dx);bea=_e461*_e468;}
let _e472=bdt.cl.y;let _e476=u.ay.w;let bcq=_e472*_e476;let _e479=bdv.bkm;if(_e479>0f){let _e483=bdv.bkj;let _e484=b_bnc(_e483);let _e487=bdt.ci;bdt.ci=normalize(mix(bbb,_e487,_e484));let _e493=bdt.ci;let _e495=bdv.bkk;let _e496=b_btg(bau,bbe,bat.bs,_e493,_e495);bdt.ci=_e496;let _e501=bdt.cl.z;let _e503=bdv.bkm;let _e504=b_bnj(_e501,_e484,_e503);bdt.cl.z=_e504;let _e506=bdt.cj;bdt.cj=_e506*_e484;let _e510=bdt.ck;bdt.ck=mix(1f,_e510,_e484);let _e513=bea;bea=_e513*_e484;let _e517=bdo.dc;bdo.dc=mix(1f,_e517,_e484);}
if(_e158>0f){let _e522=bdt;let _e525=bdo.db;let _e529=u.an.x;let _e533=u.bc.y;let _e534=b_he(_e529,_e533);let _e538=u.bi.x;let _e543=u.bh;let _e547=u.bkp;let _e548=b_cbf(_e522,bat.bt,bbc,_e525,_e534,i32(_e538),bau,bbb,bat.bs,_e543.xyz,bav,bbp,_e547);let _e549=bdt;let _e551=b_cbm(_e549,_e548.bkq,_e158);bdt=_e551;let _e552=bdv;let _e553=b_cbt(_e552,_e548,_e158);bdv=_e553;}
let _e555=bea.x;let _e558=b_ayq(bbp,vec3f(bcq,_e555,bcp.y));bed=_e558;let _e561=bdv.bkm;if(_e561>0f){let _e565=bdv.bki;let _e567=bea.x;let _e570=b_ayq(_e565,vec3f(bcq,_e567,0f));let _e571=bed;let _e573=bdv.bkn;bed=mix(_e571,_e570,_e573);}
let _e576=bdt.cj;let bcu=max(_e576,0f);let _e580=bdt.cj;let bcv=max(-(_e580),0f);let _e584=bed;let bcw=dot(_e584,vec3f(.2126f,.7152f,.0722f));let _e591=bed;let _e595=u.as_;let bcx=(vec3(bcw)-_e591)+_e595.xyz;let _e600=u.bh;let bcy=smoothstep(-.45f,.65f,-(dot(bbb,_e600.xyz)));let _e609=u.bh;let bcz=saturate(.5f-(.5f*dot(bbb,_e609.xyz)));let bda=bcz*mix(.55f,1f,1f-smoothstep(0f,2.5f,bbv));let _e626=bed;let _e629=u.aq;let _e634=u.aq.w;let _e640=u.ar;let _e645=u.ar.w;let _e650=u.as_.w;let _e657=u.at;let _e662=u.at.w;let bdb=((_e626+((_e629.xyz*_e634)*bcv))+(((_e640.xyz*_e645)+(bcx*_e650))*bcu))+((_e657.xyz*_e662)*bda);let _e669=u.ao.x;cbz=_e669*((2f*bcp.x)-1f);let _e677=cbz;let _e679=bdv.bkj;let _e680=b_bnc(_e679);cbz=_e677*_e680;let _e683=bdt.cj;let bdc=smoothstep(-.18f,.14f,_e683);let bdd=smoothstep(.015f,.003f,max(bav.x,bav.y));cca=bcp.z;let _e695=cca;let _e697=bdv.bkn;cca=_e695*(1f-_e697);let _e703=cca;let _e708=cbz;let bde=vec3(1f+((.1f*bbs)*_e703))+(((_e708*mix(.28f,.62f,bdc))*mix(1f,.45f,bdd))*vec3f(.32f,.27f,.19f));let bdf=1f-smoothstep(0f,.22f+bbc,bbv);let _e729=bdm;let _e731=bdt.ck;let _e735=u.am.w;let _e743=u.bf.x;let _e744=b_azv(bbv,bbc,bbb,_e729,bcv,_e731,bbw,_e735,bcq,bat.bv.x,bbe,bat.bt.x,bav,_e743);let bdh=_e744.ad;let _e748=bdt.cl.z;let _e754=u.ap.y;let _e760=u.ap.x;let _e767=bdt.cl.w;let bdi=(1f+_e748)+(((.6f*_e754)*smoothstep(0f,.02f,_e760))*_e767);let _e771=bdm;let bdj=saturate((((bdb*bde)*_e771)*bdi)*_e744.aa)*(1f-(.28f*bdh));let bdk=mix(bdj,_e744.ab,_e744.ac);if(_e744.ac>.001f){let bdl=normalize(bbb+vec3f(0f,.48f,0f));let _e796=bdt.ci;bdt.ci=normalize(mix(_e796,bdl,.52f*_e744.ac));}
let cbu=max(bdf,bbw);let _e804=bdt.ck;let _e808=u.ap.z;ccb=_e804*(1f-(_e808*cbu));let _e817=u.bc.x;let _e823=u.ba.w;let _e825=cca;let cbv=((.018f*_e817)*_e823)*_e825;let _e830=u.az.y;let _e834=bea.y;let cbw=bbs*(((-.03f*_e830)*_e834)+cbv);let _e838=bdt;let _e842=u.am.w;let _e846=u.an.z;let _e847=b_bak(_e838,_e842,_e846,_e68,_e67,bcq,bdh);ccc=_e847;let _e849=ccc;ccc=mix(_e849,.95f,.85f*_e744.ac);let _e856=bdv.bkm;if(_e856>0f){let _e859=ccc;let _e861=bdv.bkj;ccc=saturate(_e859-(.19f*_e861));let _e866=ccb;let _e868=bdv.bkl;ccb=_e866*(1f-_e868);}
let _e875=u.bf.w;let _e876=b_fk(bbc,_e875);let _e880=u.an.x;let _e881=b_ff(_e876,_e880);let _e885=u.an.x;let cbx=(_e881*smoothstep(.015f,.032f,_e885))*(1f-smoothstep(.08f,.35f,bby));let _e896=bdt;let _e897=ccc;let _e898=ccb;let _e900=bdo.dc;let _e902=bdo.db;let _e903=b_ez(bbd);let cby=Bcz(_e896,bdk,_e897,bcq,_e898,cbw,_e900,cbx,_e902,_e903,abs(bau.ce)+abs(bau.cf),_e744.ac);if(bbq<1f){let _e913=bdu;let _e914=b_bas(_e913,cby,bbq);return _e914;}
return cby;}`,
[311, 312],
[313, 322],
`fn tree_bark(biw:vec3f,bix:vec4f,biy:vec3f,biz:vec3f,bja:vec3f,bjb:mat4x4f,bjc:mat4x4f,bjd:mat4x4f,bje:mat4x4f,bjf:mat4x4f,ccd:mat4x4f)->mat4x4f{var bke:vec3f;var bkf:bool;var bkg:bool;let bjr=vec4(0f);u=Bbq(bjb[0],bjb[1],bjb[2],bjb[3],bjc[0],bjc[1],bjc[2],bjc[3],bjd[0],bjd[1],bjd[2],bjd[3],bje[0],bje[1],bje[2],bje[3],bjf[0],bjf[1],bjf[2],bjf[3],vec4f(biz,1f),vec4f(bja,0f),vec4(0u),bjr,bjr,bjr,bjr,bjr,bjr,bjr,array<vec4f,4>(ccd[0],ccd[1],ccd[2],ccd[3]));let _e49=u.bf.w;let _e53=u.ba.w;let _e57=u.an.x;let _e66=u.az.z;let _e70=u.az.x;let _e74=u.az.y;let _e79=b_xz(_e53*min(_e57/.002f,1f),_e66*min(_e70*_e74,1f));u.bf.w=_e49*(1f-_e79);let bjs=bix.w;let bjt=normalize(bix.yz);let bju=bjt*bjs;let bjv=Bbw(biy,biw,vec3f(bix.x,bjt),vec4f(bjs,biw.y,1f,0f),vec3f(0f,0f,1f));let _e98=dpdx(bju);let _e100=dpdy(bju);let _e104=fwidth(bix.x);let bjw=vec2f(length(_e98)+length(_e100),_e104);let _e109=u.an.x;let _e113=u.bf.w;let _e114=b_ye(_e109,_e113);let _e115=b_yg();let bjx=_e114*_e115;let _e121=u.an.x;let _e125=u.bc.y;let _e129=u.an.x;let _e130=b_ff(bjs,_e129);let _e132=b_yv(biw,bjv.bt,bjs,_e121,_e125,_e130*bjx);let _e134=b_bee(bjv,_e132,bjw,0f);let _e136=dpdx(biw);let _e137=dpdy(biw);let _e138=b_bem(_e134.cs,_e136,_e137);bke=_e134.cn.ci;if b_dv{let _e148=u.az.z;if!(_e148>0f){let _e157=u.ba.w;bkg=_e157>0f;}else{bkg=true;}
let _e161=bkg;bkf=_e161;}else{bkf=false;}
let _e163=bkf;if _e163{let _e164=bke;let _e165=dpdx(biw);let _e166=dpdy(biw);let _e169=b_bff(_e164,biw,_e165,_e166,_e138.x,_e138.y);bke=_e169;}
let _e170=bke;let _e177=u.bb.x;let _e186=u.ax;let _e190=u.as_.w;let _e195=u.an.x;let _e199=u.bc.y;let _e200=b_he(_e195,_e199);let _e202=b_biq(_e170,biw,_e134.co,_e134.cn,_e134.cp,_e177,0f,_e134.cq,_e134.cu,_e134.cv,_e134.cw,_e134.cx,_e186,_e190,_e134.cy,_e200,bju,bix.x);let bkc=max(-(_e134.cn.cj),0f);let bkd=max(dot(_e202.dp,bja),0f);let _e215=u.ao.y;let _e216=b_biv(bkc,bkd);let cce=1f-(_e215*_e216);return mat4x4f(vec4f(_e202.dk,_e202.dm),vec4f(_e202.dp,_e134.cr),vec4f(_e134.ct*cce,_e202.dn,0f,0f),bjr);}`];
