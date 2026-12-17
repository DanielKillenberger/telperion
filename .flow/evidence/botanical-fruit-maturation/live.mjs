// Run with telperion-heavy against the site's dev server. Exercise the
// public streaming API directly since Landscape's smallest density is 64.
import { chromium } from 'playwright';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const recipe = process.argv[3] && JSON.parse(await readFile(process.argv[3], 'utf8'));

const base = process.argv[2];
const browser = await chromium.launch({ headless: true, args: [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist',
  '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows',
  '--disable-renderer-backgrounding',
] });
try {
  const page = await browser.newPage({ viewport: {width: 1280, height: 900} });
  const errors = [];
  page.on('console', m => {
    if (m.type() === 'warning' && /WGSL|GPUValidation|WebGPU/.test(m.text())) {
      errors.push(m.text().slice(0, 800));
    }
  });
  page.on('pageerror', e => errors.push(e.message));
  page.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
  const still = async name => page.screenshot({path:fileURLToPath(new URL((recipe ? 'raw/realism/' : 'raw/') + name + '.png', import.meta.url))});
  const query = new URLSearchParams('species=yoshino-cherry&age=14&seed=1&/bloom/fruitSet=0.9&/bloom/ovaryExpansion=3&/bloom/seasonAdvance=0.55');
  if (recipe) {
    query.set('species', 'european-beech');
    const overlay = (path, value) => {
      if (typeof value !== 'object') query.set(path, String(value));
      else for (const [k, v] of Object.entries(value)) overlay(path + '/' + k, v);
    };
    for (const [k, v] of Object.entries(recipe)) overlay(k === 'age' ? k : '/' + k, v);
  }
  await page.goto(base + '/index.html?' + query);
  const adapter = await page.evaluate(async () => {
    const a = await navigator.gpu?.requestAdapter();
    return a && [a.info.vendor, a.info.architecture, a.info.isFallbackAdapter];
  });
  console.log({adapter});
  assert(adapter && !adapter[2] && adapter[0] === 'nvidia', 'inconclusive GPU');
  await page.waitForFunction(() => /[0-9] foliage/.test(document.querySelector('.summary-meta')?.textContent ?? ''), null, {timeout:90000});
  await page.getByRole('button', {name:'Reframe', exact:true}).click();
  await page.evaluate(async () => {
    for (let frame = 0; frame < 65; frame++) await new Promise(requestAnimationFrame);
  });
  await still('live-studio');
  console.log('Studio', (await page.locator('body').innerText()).slice(0,350), errors);
  await page.getByText("Sculpt", {exact:true}).first().click();
  const section = page.locator("summary").filter({hasText:"Flowers"}).first();
  await section.click();
  for (const [width, height] of [[1280,900],[390,844],[375,812]]) {
    await page.setViewportSize({width,height});
    await page.waitForTimeout(350);
    const show = page.getByRole("button", {name:"Show panel"});
    if (await show.isVisible()) await show.click();
    await page.getByText("Fruit set", {exact:true}).first().evaluate(s => s.scrollIntoView({block:"center"}));
    await page.waitForTimeout(250);
    await still("controls-" + width);
  }
  await page.setViewportSize({width:1280,height:900});
  await page.goto(base + '/src/browser/wire.ts');
  await page.evaluate(() => {
    document.body.style.margin='0';
    document.body.innerHTML='<canvas width="1280" height="900"></canvas>';
  });
  const results = await page.evaluate(async recipe => {
    const {default:init,WebForestRenderer,WebTreeWorker} = await import('/packages/render/render/telperion_render.js');
    const {presetById} = await import('/src/browser/presets.ts');
    const {wire} = await import('/src/browser/wire.ts');
    await init({module_or_path:fetch('/packages/render/telperion-render.wasm')});
    const forest = await WebForestRenderer.create(document.querySelector('canvas'));
    const worker = new WebTreeWorker();
    forest.setScene(JSON.stringify({sunAzimuth:110,sunElevation:32,windStrength:.32,windDirection:35,windGust:.7}));
    forest.setCamera(0,2.7,6,0,2,0);
    forest.setMaxHeroes(8);
    const frame = async i => {
      await new Promise(requestAnimationFrame);
      forest.setWindTime(i/60);
      forest.setCamera(1.8*Math.sin(i/30),2.7,6-i*.012,0,2,0);
      return JSON.parse(forest.draw());
    };
    const packets = [];
    for(let i=0;i<8;i++){
      const family = presetById(recipe ? 'european-beech' : 'yoshino-cherry');
      family.age=recipe?.age ?? 14;
      family.skeleton.seed=i+1;
      if (recipe) {
        family.supernatural.enabled = true;
        Object.assign(family.supernatural.flowering, recipe.supernatural.flowering);
        Object.assign(family.traits.form, recipe.traits.form);
        for (const group of ['bloom','element','material']) Object.assign(family[group],recipe[group]);
      } else {
        Object.assign(family.bloom,{fruitSet:.9,seasonAdvance:.55,ovaryExpansion:3,oldWoodFlowering:.5,florets:1});
      }
      const f = wire(family);
      const {index} = JSON.parse(forest.addTreeStreaming(f, ((i+1)%3-1)*3,0,-Math.floor((i+1)/3)*3,0,.4,.005));
      await frame(i);
      worker.growCoarse(i,f,.4,.005);
      packets.push([index,worker.refineHero(i)]);
    }
    const before=await frame(8);
    forest.setTierMode('hero');
    for (const [index,packet] of packets) {
      forest.submitHeroMeshBytes(index,packet);
      await frame(9+index);
    }
    let final, promoted=0;
    for(let k=17;k<95;k++) {
      final=await frame(k);
      if(!final.skipped && final.hero>0) promoted++;
    }
    return {before,final,promoted,bytes:packets.map(p=>p[1].length)};
  },recipe);
  console.log(results, errors);
  await page.waitForTimeout(350);
  const pixels = await still('live-forest');
  assert(pixels.length > 65536, 'empty Forest screenshot');
  assert(results.promoted>0 && results.final.hero===8);
  assert.deepEqual(errors,[]);
} finally {
  await browser.close();
}
