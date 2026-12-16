import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {chromium} from 'playwright';
import {join} from 'node:path';
const root = join(import.meta.dirname,'raw',process.argv[2]);
// For an A/B run in the same dev server, save the baseline wasm, glue and
// presets before rebuilding, then set BASELINE_DIR to that directory.
const baseline=process.env.BASELINE_DIR;
const browser = await chromium.launch({args:['--enable-unsafe-webgpu','--enable-features=Vulkan','--use-angle=vulkan','--disable-vulkan-surface','--ignore-gpu-blocklist']});
try {
 const page=await browser.newPage({viewport:{width:1024,height:1024}});
 if(baseline){
    await page.route('**/packages/render/telperion-render.wasm*',route=>route.fulfill({path:join(baseline,'telperion-render.wasm'),contentType:'application/wasm'}));
    await page.route('**/packages/render/render/telperion_render.js*',route=>route.fulfill({path:join(baseline,'render/telperion_render.js'),contentType:'application/javascript'}));
    const presets=await readFile(join(baseline,'presets.generated.ts'),'utf8');
    await page.route('**/src/browser/presets.generated.ts*',route=>route.fulfill({body:'export const CATALOGUE = '+presets.slice(presets.indexOf(' = [')+3),contentType:'application/javascript'}));
 }
 page.on('console',m=>{if(m.type()==='error') console.error(m.text())});
 await page.goto('http://localhost:5284/package.json');
 await page.evaluate(async()=>{
   document.body.innerHTML='<canvas width="1024" height="1024"></canvas>';
   document.body.style.margin=0;
   window.r=await (await import('/packages/render/render.ts')).createRenderer(document.querySelector('canvas'));
   window.catalogue=(await import('/src/browser/presets.generated.ts')).CATALOGUE;
 });
 for(const id of ['oregon-white-oak','japanese-maple','european-beech','silver-birch','norway-spruce']){
  if(process.env.TIMING_ONLY && id!=='oregon-white-oak') continue;
  const dir=join(root,'webgpu',id);
  await mkdir(dir,{recursive:true});
  const nominal=await page.evaluate(id=>{
    const f=structuredClone(catalogue.find(x=>x.id===id).family);
    f.age=20; f.skeleton.seed=42;
    r.setTree(f);r.setTime(0);r.setView('whole');
    r.setScene({...r.scene(),sunAzimuth:40,sunElevation:30,sunRed:3,sunGreen:2.88,sunBlue:2.7});
    return r.hero();
  },id);
  console.log(id,nominal);
  const poses=await readFile(join(import.meta.dirname,'raw','before','ue',id,'cameras.txt'),'utf8');
  for(const line of poses.trim().split('\n')){
   const [name,...v]=line.split(' ');
   if(process.env.TIMING_ONLY && name!=='front')continue;
   const point=i=>[-v[i+1]/100,v[i+2]/100,v[i]/100];
   const target=point(3);
   const position=point(0).map((a,j)=>target[j]+(a-target[j])*Math.tan(v[6]*Math.PI/360)/Math.tan(19*Math.PI/180));
   const stats=await page.evaluate(async pose=>{
     r.setCamera(pose);
     for(let i=0;i<12;i++){await new Promise(requestAnimationFrame); r.requestRedraw();r.frame()}
     return r.stats();
   },{position,target});
   await page.screenshot({path:join(dir,name+'.png')});
   console.log(name,stats);
   if(name==='front'&&id==='oregon-white-oak'){
    const timing=await page.evaluate(async()=>{
      const samples=[];
      for(let i=0;i<5;i++) samples.push(await r.timing());
      return samples;
    });
    console.log(timing);await writeFile(join(dir,'metrics.json'),JSON.stringify({stats,timing}));
   }
  }
 }
}finally{await browser.close()}
