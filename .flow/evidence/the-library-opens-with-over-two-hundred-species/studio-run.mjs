import {createRequire} from 'node:module'; import {execFileSync} from 'node:child_process';
const {chromium}=createRequire(process.argv[2]+'/x.js')('playwright');
const free=process.argv[3]==='free', out=process.argv[4];
const A=['--headless=new','--enable-unsafe-webgpu','--ignore-gpu-blocklist','--disable-background-timer-throttling','--enable-precise-memory-info']; if(free)A.push('--disable-frame-rate-limit','--disable-gpu-vsync');
for(const id of process.argv.slice(5)){
 const b=await chromium.launch({channel:'chrome',headless:true,args:A});
 const cdp=await b.newBrowserCDPSession(); const pg=await b.newPage({viewport:{width:1440,height:900},deviceScaleFactor:+(process.env.S||2)}); const errs=[]; pg.on('pageerror',e=>errs.push(e.message)); pg.on('console',m=>m.type()==='error'&&errs.push(m.text().slice(0,200)));
 await pg.addInitScript(()=>{window.gb=0;window.gbPeak=0;window.gpuMs=[];
  if(!self.GPUDevice)return; const live=new Map; const add=n=>{gb+=n;gbPeak=Math.max(gbPeak,gb)};
  const cb=GPUDevice.prototype.createBuffer; GPUDevice.prototype.createBuffer=function(d){const x=cb.call(this,d);live.set(x,d.size);add(d.size);return x};
  const ds=GPUBuffer.prototype.destroy; GPUBuffer.prototype.destroy=function(){if(live.has(this)){add(-live.get(this));live.delete(this)}return ds.call(this)};
  const sb=GPUQueue.prototype.submit; GPUQueue.prototype.submit=function(a){const t=performance.now();const r=sb.call(this,a);(window.sub??=[]).push(0);const k=sub.length-1;sub[k]=[t,null,!!window.rec];this.onSubmittedWorkDone().then(()=>{sub[k][1]=performance.now()});return r}});
 const mem=async()=>{const {processInfo}=await cdp.send('SystemInfo.getProcessInfo');const o={};for(const p of processInfo){try{o[p.type]=(o[p.type]||0)+Number(execFileSync('ps',['-o','rss=','-p',String(p.id)]))/1024}catch{}}return o};
 let peak={};let on=true; const poll=(async()=>{while(on){const m=await mem();for(const k in m)peak[k]=Math.max(peak[k]||0,m[k]);await new Promise(r=>setTimeout(r,150))}})();
 const t0=Date.now(); await pg.goto(`http://127.0.0.1:${process.env.P||4317}/?tree=t${id}`,{waitUntil:'domcontentloaded'});
 let r={id}; try{
 r.adapter=await pg.evaluate(async()=>{const a=await navigator.gpu?.requestAdapter();return a?{v:a.info.vendor,a:a.info.architecture,fallback:a.info.isFallbackAdapter}:null});
 r.name=await pg.evaluate(async id=>{const j=await(await fetch('/api/trees/t'+id)).json();return window.want=j.common_name},id); await pg.waitForFunction(()=>window.want===undefined?0:(document.querySelector('nav[aria-label=Breadcrumb] strong')?.textContent===want&&/foliage/.test(document.querySelector('span.gd-note')?.textContent||''))&&!document.querySelector('.progress'),null,{timeout:120000,polling:50});
 await pg.evaluate(()=>new Promise(d=>requestAnimationFrame(()=>requestAnimationFrame(d)))); r.loadMs=Date.now()-t0; r.note=await pg.locator('span.gd-note').textContent();
 const tn=await pg.evaluate(()=>performance.now());
 // the picture: every submission so far has finished and none has followed for a second
 await pg.waitForFunction(()=>{const o=sub;const l=o[o.length-1];return l[1]!==null&&o.every(x=>x[1]!==null)&&performance.now()-l[1]>1000},null,{timeout:15000,polling:50}).catch(()=>{r.neverSettled=true});
 r.picture=await pg.evaluate(tn=>{const d=sub.filter(x=>x[1]!==null);const f=d.filter(x=>x[1]>=tn-400);return {firstDoneMs:f[0]&&Math.round(f[0][1]),lastDoneMs:d.length&&Math.round(d[d.length-1][1]),firstTook:f[0]&&Math.round(f[0][1]-f[0][0]),pending:sub.length-d.length}},tn);
 await pg.evaluate(()=>{window.rec=1;window.r0=performance.now()});
 await pg.mouse.move(500,450);await pg.mouse.down();const T=Date.now();for(let i=0;Date.now()-T<2500;i++){await pg.mouse.move(500+(i*2)%500,450);await pg.waitForTimeout(12)}
 r.orbit=await pg.evaluate(()=>{const e=performance.now()-r0;const d=sub.filter(x=>x[2]&&x[1]!==null).map(x=>x[1]);const g=d.slice(1).map((x,i)=>x-d[i]).sort((a,b)=>a-b);const l=sub.filter(x=>x[2]&&x[1]!==null).map(x=>x[1]-x[0]).sort((a,b)=>a-b);const q=(a,p)=>a.length?+a[Math.floor(a.length*p)].toFixed(1):null;return {frames:d.length,overMs:Math.round(e),gap50:q(g,.5),gap95:q(g,.95),gpu50:q(l,.5),gpu95:q(l,.95)}}); await pg.mouse.up();
 r.gpuBufMB=await pg.evaluate(()=>[Math.round(gb/1e6),Math.round(gbPeak/1e6)]);
 r.now=await mem(); if(out!=='-')await pg.screenshot({timeout:8000,path:`${out}/st_${id}.png`});
 }catch(e){r.fail=e.message.slice(0,300);r.body=(await pg.locator('body').innerText().catch(()=>'')).slice(0,300);r.waited=Date.now()-t0}
 on=false;await poll;r.peak=peak;for(const o of [r.now||{},r.peak])for(const k in o)o[k]=Math.round(o[k]);r.errs=errs;console.log(JSON.stringify(r));await b.close();
}
