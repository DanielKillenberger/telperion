import {chromium} from 'playwright'
import assert from 'node:assert/strict'
const b=await chromium.launch({headless:true,args:['--enable-unsafe-webgpu','--enable-features=Vulkan','--use-angle=vulkan','--disable-vulkan-surface','--ignore-gpu-blocklist']})
try {
const page=await b.newPage({viewport:{width:1280,height:900}})
page.on('pageerror', e=>console.log('error',e.message))
page.on('console', msg=>{if(msg.type()==='error')console.log(msg.text())})
page.on('response', r=>{if(r.status()>=400)console.log(r.status(),r.url())})
await page.route('**/packages/render/rust-stage.ts*',async route=>{
const r=await route.fetch()
const body=(await r.text()).replace('orbit = next;', 'orbit = next; (window.poses ??= []).push(next);')
await route.fulfill({response:r,body})
})
await page.goto('http://localhost:5197/?age=8&seed=7')
const button=name=>page.getByRole('button',{name,exact:true})
const ready=async()=>{ await page.waitForFunction(()=>document.querySelector('.gd-note')?.innerText.includes('foliage')); await page.waitForTimeout(180)}
await page.waitForTimeout(1800)
console.log((await page.locator('body').innerText()).slice(0,300))
await ready()
const poses=()=>page.evaluate(()=>window.poses)
console.log('start',await poses())
await page.mouse.move(430,330)
await page.mouse.wheel(0,-320)
await page.waitForTimeout(300)
const zoom=await poses()
assert.ok(zoom.length>=2)
await button('10y').click()
await ready()
console.log('milestone',await poses())
assert.deepEqual(await poses(),zoom)
} finally { await b.close() }
