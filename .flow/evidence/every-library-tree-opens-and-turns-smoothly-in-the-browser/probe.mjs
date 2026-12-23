// node probe.mjs <node_modules dir> <port> <json cfg> <label> id...   ; env S scale, SHOT dir, SECS
import {createRequire} from 'node:module'; import {readFileSync,appendFileSync} from 'node:fs'; import os from 'node:os'; import {execFileSync} from 'node:child_process';
const [,,nm,port,cfgText,label,...ids]=process.argv; const {chromium}=createRequire(nm+'/x.js')('playwright');
const cfg=JSON.parse(cfgText||'{}'); const hook=readFileSync(new URL('hook.js',import.meta.url),'utf8'); const S=+(process.env.S||2), SECS=+(process.env.SECS||4);
const LOG='/private/tmp/smooth-probe/chrome.log'; const med=a=>{a=[...a].sort((x,y)=>x-y);return a.length?+a[Math.floor(a.length/2)].toFixed(1):null};
for(const id of ids){
 const b=await chromium.launch({env:{...process.env,CHROME_LOG_FILE:LOG},channel:'chrome',headless:true,args:['--headless=new','--enable-unsafe-webgpu','--ignore-gpu-blocklist','--disable-background-timer-throttling','--enable-logging',...(process.env.ARGS||'').split(' ').filter(Boolean)],logger:{isEnabled:n=>n==='browser',log:(n,s,m)=>{if(/gpu|metal|dawn|watchdog|device/i.test(String(m))&&/ERROR|FATAL|WARN/.test(String(m)))chromeLog.push(String(m).slice(0,260))}}});
 var chromeLog=[]; const cdp=await b.newBrowserCDPSession(); const gpuPid=async()=>(await cdp.send('SystemInfo.getProcessInfo')).processInfo.find(p=>p.type==='GPU')?.id;
 const pid0=await gpuPid(); let gpuMB=0,on=true;const poll=(async()=>{while(on){try{const p=await gpuPid();gpuMB=Math.max(gpuMB,Number(execFileSync('ps',['-o','rss=','-p',String(p)]))/1024)}catch{}await new Promise(r=>setTimeout(r,300))}})();
 const pg=await b.newPage({viewport:{width:1440,height:900},deviceScaleFactor:S});
 await pg.addInitScript('window.__cfg='+JSON.stringify(cfg)+';'+hook);
 const load0=os.loadavg()[0].toFixed(1); const url=/^\d+$/.test(id)?`/?tree=t${id}`:(id.startsWith('/')?id:`/${id}`);
 const r={label,id,S,load:load0}; try{
 await pg.goto(`http://127.0.0.1:${port}${url}`,{waitUntil:'domcontentloaded'});
 const want=/^\d+$/.test(id)?await pg.evaluate(async id=>(await(await fetch('/api/trees/t'+id)).json()).common_name,id):null; r.name=want;
 await pg.waitForFunction(want=>(!want||document.querySelector('nav[aria-label=Breadcrumb] strong')?.textContent===want)&&/foliage/.test(document.querySelector('span.gd-note')?.textContent||'')&&!document.querySelector('.progress'),want,{timeout:120000,polling:50});
 r.note=(await pg.locator('span.gd-note').textContent());
 await pg.waitForFunction(()=>{const o=__probe.frames;if(__probe.lost)return true;const l=o[o.length-1];return l&&l.done!==null&&o.every(x=>x.done!==null)&&performance.now()-l.done>800},null,{timeout:25000,polling:50}).catch(()=>{r.neverSettled=true});
 if(process.env.SHOT)await pg.screenshot({timeout:15000,path:`${process.env.SHOT}/${label}_${id.replace(/\W+/g,'_')}.png`}).catch(e=>{r.shot=e.message.slice(0,80)});
 await pg.evaluate(()=>{window.rec=1});
 await pg.mouse.move(500,450);await pg.mouse.down();const T=Date.now();for(let i=0;Date.now()-T<SECS*1000;i++){await pg.mouse.move(500+(i*2)%500,450);await pg.waitForTimeout(12)}
 await pg.mouse.up(); await pg.waitForTimeout(1500);
 }catch(e){r.fail=e.message.slice(0,200)}
 const p=await pg.evaluate(()=>{const p=__probe;const ag={};for(const [l,s] of p.bufs)ag[l]=Math.max(ag[l]||0,s);const src=p.src;return {lost:p.lost,log:[...new Set(p.log)].slice(0,8),peakBuf:p.peakBuf,maxOne:p.maxOne,limits:p.limits,frames:p.frames,top:Object.entries(ag).sort((a,b)=>b[1]-a[1]).slice(0,6),ladder:[...(p.ladder?.values()||[])].map(e=>e.l==='selection'?{l:'sel',px:e.f[27],r:e.f[35],thin:e.f[56],n:e.u[44],levels:e.u[45],scaleExt:e.f.slice(40,44)}:e.l==='foliage level deviations'?{l:'dev',d:e.f}:{l:'arg',tri:e.u.filter((_,i)=>i%5===0).map(x=>x/3)}),ts:p.adapterFeatures?.includes('timestamp-query')}}).catch(e=>({frames:[],log:[e.message.slice(0,100)]}));
 r.ladder=p.ladder;r.lost=p.lost;r.log=p.log;r.bufMB=Math.round(p.peakBuf/1e6);r.oneMB=Math.round(p.maxOne/1e6);r.limMB=p.limits&&[Math.round(p.limits.maxBufferSize/1e6),Math.round(p.limits.maxStorage/1e6)];r.top=p.top?.map(([l,s])=>l+':'+(s/1e6).toFixed(1));
 const f=p.frames.filter(x=>x.rec&&x.done&&x.draws&&x.draws.length); const all=p.frames.filter(x=>x.done&&x.draws&&x.draws.length);
 const d=f.map(x=>x.done);r.frames=f.length;r.gap=med(d.slice(1).map((x,i)=>x-d[i]));r.submitToDone=med(f.map(x=>x.done-x.sub));
 r.maxS2D=Math.round(Math.max(0,...p.frames.filter(x=>x.done).map(x=>x.done-x.sub)));if(!f.length){r.allFrames=all.length;r.last=p.frames.slice(-3).map(x=>[Math.round(x.sub),x.done&&Math.round(x.done)])}
 const g=f.length?f:all; const ps={},ds={};for(const x of g){const s={};for(const q of x.passes||[])s[q.label]=(s[q.label]||0)+(q.ms||0);for(const k in s)(ps[k]??=[]).push(s[k]);const t={};for(const q of x.draws){const k=q.pass+' | '+q.pipe+' | '+Math.round(q.n/3)+' tri each';(t[k]??=[0,0]);t[k][0]+=q.i;t[k][1]+=q.i*q.n/3}for(const k in t)(ds[k]??=[]).push(t[k])}
 r.pass=Object.fromEntries(Object.entries(ps).map(([k,v])=>[k,med(v)+(v.length<g.length?` (${v.length}/${g.length})`:'')]));
 r.draws=Object.fromEntries(Object.entries(ds).map(([k,v])=>[k,[Math.round(med(v.map(x=>x[0]))),(med(v.map(x=>x[1]))/1e6).toFixed(2)+'M tri']]));
 on=false;await poll; r.gpuMB=Math.round(gpuMB); r.gpuRestarted=(await gpuPid().catch(()=>0))!==pid0; try{r.chrome=[...new Set(readFileSync(LOG,'utf8').split('\n').filter(l=>/gpu|metal|dawn|watchdog|device/i.test(l)&&/ERROR|FATAL|WARN/.test(l)).map(l=>l.replace(/^\[[^\]]*\]/,'')))].slice(0,8).map(l=>l.slice(0,240))}catch{r.chrome=['nolog']};
 if(process.env.DUMP){const s=await pg.evaluate(()=>__probe.src);appendFileSync(process.env.DUMP,JSON.stringify(s))}
 appendFileSync(new URL('results.jsonl',import.meta.url),JSON.stringify(r)+'\n'); for(const k in r.draws)if(r.draws[k][0]===0||/person|scene|sky|hdr/.test(k))delete r.draws[k];const {top,pass,draws,...h}=r;console.log(JSON.stringify(h)+'\n  pass '+JSON.stringify(pass)+'\n'+Object.entries(draws).map(([k,v])=>'  '+k+' -> '+v.join(' = ')).join('\n')); await b.close();
}
