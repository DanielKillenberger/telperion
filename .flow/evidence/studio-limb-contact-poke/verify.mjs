import { chromium } from "playwright";
import assert from "node:assert/strict";

const browser = await chromium.launch({ headless: true, args: [
  "--headless=new", "--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=gl", "--use-gl=angle", "--disable-gpu-sandbox", ...(process.argv.includes("software-compositor")
    ? ["--disable-gpu-compositing", "--disable-gpu-rasterization"] : []), "--disable-vulkan-surface", "--ignore-gpu-blocklist", "--disable-background-timer-throttling", "--disable-renderer-backgrounding",
] });
const phone = process.argv.includes("phone");
const device = (phone ? "phone" : "desktop") + (process.argv.includes("bare") ? "-bare" : "");
const viewport = phone ? { width:390, height:844 } : { width:1280, height:900 };
const page = await browser.newPage({ viewport, hasTouch:phone });
const errors = [];
page.on("pageerror", e => errors.push(String(e)));
page.on("console", m => { if (m.type()==="error") errors.push(m.text()); });
page.on("requestfailed", r => errors.push(r.url()));
const button = name => page.getByRole("button",{ name, exact:true });
const click = name => button(name).click();
const wait = ms => page.waitForTimeout(ms);
const canvas = page.locator("canvas.gd-canvas");
const specimens=['oregon-white-oak','silver-birch','norway-spruce','european-beech'];
const dest='/tmp/telperion-gallery/limb-poke-v2';
await page.addInitScript(()=>{
  const raf = requestAnimationFrame.bind(window);
  window.requests = 0;
  window.requestAnimationFrame = fn => { window.requests++;return raf(fn) };
});
const m=page.mouse;
const cdp=await page.context().newCDPSession(page);
const touch=(type,x,y)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints:type==='touchEnd'?[]:[{x,y}]});
async function settle(){
 let prev=-1,start=Date.now();
 for(let i=0;i<160;i++){
   await wait(500);let now=await page.evaluate(()=>window.requests);
   if(now===prev){console.log('settled',Date.now()-start);return}
   prev=now
 }
 throw Error('not settled')
}
async function diff(key,save=false) {
 return canvas.evaluate(async (c,{key,save})=>{
   const tmp=document.createElement('canvas');tmp.width=c.width;tmp.height=c.height;
   const ctx=tmp.getContext('2d');const img=new Image();img.src=c.toDataURL();await img.decode();ctx.drawImage(img,0,0);
   let px=ctx.getImageData(0,0,c.width,c.height).data,n=0,m=0,t=0;
   const last=window[key]||px;
   for(let i=0;i<px.length;i+=4){let d=Math.abs(px[i]-last[i])+Math.abs(px[i+1]-last[i+1])+Math.abs(px[i+2]-last[i+2]);n+=d>0;m+=d>=60;t+=d}
   if(save) window[key]=px;
   return [n,m,t];
 },{key,save})
}
async function loadTree(tree){
 await page.goto((process.env.BROWSER_URL||'http://localhost:5382')+'/?species='+tree+'&age=20&seed=1');
 await page.waitForSelector('.gd-canvas-tools button:last-of-type:enabled',{timeout:20000});await wait(1400);
 console.log(tree,browser.version(),await page.evaluate(async()=>{const a=await navigator.gpu?.requestAdapter(); return [a?.info.vendor,a?.info.architecture, document.body.innerText.slice(0,110),document.querySelector('.errors')?.innerText]}))
}
async function drag(x,y,dx,dy,steps){
 if(phone){await touch('touchStart',x,y);for(let i=1;i<=steps;i++) await touch('touchMove',x+dx*i/steps,y+dy*i/steps)}
 else {await m.move(x,y);await m.down();await m.move(x+dx,y+dy,{steps})}
}
const release=async()=>{if(phone)await touch('touchEnd');else await m.up();await m.move(0,0)}
try {
for(const tree of specimens.slice(0,process.argv.includes('single')?1:2)){
 const name=tree==='silver-birch'?'birch':'oak';
 await loadTree(tree);
 const box=await canvas.boundingBox();
 const shot=async id=>{
   assert.deepEqual(await canvas.boundingBox(),box);
   assert.equal(await page.locator('.errors').innerText(),'');
   await page.screenshot({path:dest+'/'+device+'-'+name+'-'+id+'.png'})
 };
 const arm=()=>click('Push branches');
 const orbit=()=>click('Orbit');
 const run=async()=>{
   await drag(box.x+box.width*.478,box.y+box.height*.405,box.width*.092,-box.height*.028,24);
   await wait(880);
 };
 if(name==='oak')await shot('orbit');
 await arm();
 await shot('before');
 await diff('initial',true);
 await run();
 await shot('drag');
 console.log('initial',await diff('initial'));
 await release();
 await wait(600);console.log('recovering',await diff('initial'));
 await settle();
 await shot('released');console.log('released',await diff('initial'));
 if(!process.argv.includes('fast')){
 await diff('calm',true);
 await run();
 console.log('repeat',await diff('calm'));
 await release();
 await wait(700);console.log('recovering',await diff('calm'));
 await settle();
 console.log('settled',await diff('calm'));
 }
 await page.keyboard.press('Escape');
 assert.equal(await button('Orbit').getAttribute('aria-pressed'),'true');
 await drag(box.width*.5,box.y+box.height*.5,60,30,5);
 await release();
 await click('Reframe');
 if(name==='oak'){
   await click('leaf');assert(await button('Push branches').isDisabled());await click('whole');
   if(phone){
     await page.setViewportSize({width:375,height:812}); await wait(350);
     await page.reload(); await page.waitForSelector('.gd-canvas-tools button:last-of-type:enabled');await wait(1300);await arm();await page.screenshot({path:'/tmp/poke375.png'});
     await touch('touchStart',200,300);
     await cdp.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]});
     assert(await page.locator('.poke-guide').isHidden());
     await click('Show panel'); assert(await button('Orbit').isHidden());
     await click('Hide panel'); assert.equal(await button('Orbit').getAttribute('aria-pressed'),'true');
     await page.setViewportSize(viewport);
   }else {
     await click('Hide panel');await arm();await page.screenshot({path:'/tmp/pokehidden.png'});
     await orbit();await click('Show panel');
   }
 }
 assert.deepEqual(errors,[])
}
} finally {console.log((await page.locator('body').innerText()).slice(0,260), errors);await browser.close()}
