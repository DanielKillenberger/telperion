// Run with the dev server origin as argv[2]. Headless Chromium uses the
// same WebGPU launch flags as tests/browser/landscape.mjs.
import { chromium } from 'playwright';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const [species, patch] = JSON.parse(readFileSync("probes.json"))["12z"];
const query = new URLSearchParams({species, seed:patch["/skeleton/seed"], age:patch["/age"], "/canopy/branchRosette":1});
for (const [key, value] of Object.entries(patch)) {
  if (!["/skeleton/seed","/age"].includes(key)) query.set(key,value);
}
const browser = await chromium.launch({headless:true,args:[
  '--headless=new','--no-sandbox','--enable-unsafe-webgpu','--enable-features=Vulkan',
  '--use-angle=vulkan','--disable-vulkan-surface','--ignore-gpu-blocklist',
  '--disable-background-timer-throttling','--disable-backgrounding-occluded-windows','--disable-renderer-backgrounding'
]});
try {
  const page = await browser.newPage({viewport:{width:1280,height:900}});
  const errors = [];
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => { if(m.type()==="error") errors.push(m.text()); });
  await page.goto(process.argv[2]+"/?"+query);
  console.log('adapter', await page.evaluate(async()=>{
    const a = await navigator.gpu?.requestAdapter();
    if (!a) throw Error("no adapter");
    return [a.info.vendor,a.info.architecture,a.info.description,a.info.isFallbackAdapter];
  }));
  await page.waitForFunction(()=>/foliage instances/i.test(document.body.textContent)||document.querySelector('[role=alert]'));
  console.log('Studio',await page.locator('.gd-note').allTextContents(),errors);
  for (const [width,height] of [[1280,900],[390,844],[375,812]]) {
    await page.setViewportSize({width,height});
    await page.waitForTimeout(850);
    await page.screenshot({path:'raw/studio-'+width+'.png'});
  }
  await page.setViewportSize({width:1280,height:900});
  await page.goto(process.argv[2]+"/landscape.html",{waitUntil:'domcontentloaded'});
  await page.waitForFunction(()=>window.__landscapeMetrics?.treesSprouted>0,null,{timeout:120000});
  const read=()=>page.evaluate(()=>{
    const m=window.__landscapeMetrics;
    return [m.treesSprouted,m.treesMature,m.growthStepsApplied,m.totalFrames,m.heroUploads,m.stats.hero];
  });
  console.log("Growing",await read());
  await page.screenshot({path:'raw/landscape-growing.png'});
  await page.waitForFunction(()=>{ const m=window.__landscapeMetrics;return m.ready&&!m.loading&&m.totalFrames>10; },null,{timeout:240000});
  console.log('Mature',await read());
  await page.mouse.move(650,450);
  await page.mouse.wheel(0,-640);
  await page.waitForTimeout(1600);
  console.log('Moved',await read(),errors);
  await page.screenshot({path:'raw/landscape.png'});
  assert.deepEqual(errors,[]);
} finally {await browser.close();}
