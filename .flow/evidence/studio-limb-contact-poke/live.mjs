import { chromium } from "playwright";
import { writeFileSync } from "node:fs";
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
const shot = async name => {assert.equal(await page.locator(".errors").innerText(),""); await page.screenshot({ path:`/tmp/telperion-gallery/limb-poke/${device}-${name}.png` }); };
async function run() {
  await page.addInitScript(() => {
    const raf = requestAnimationFrame.bind(window);
    window.requests = 0;
    window.requestAnimationFrame = fn => { window.requests++; return raf(fn); };
  });
  await page.goto((process.env.BROWSER_URL || "http://localhost:5381") + "/?species=oregon-white-oak&age=20&seed=1");
  await page.waitForSelector(".poke-pill button:enabled"); await wait(1300);
  console.log(browser.version(), await page.evaluate(async () => {
    const adapter = await navigator.gpu?.requestAdapter();
    return [adapter?.info.vendor, adapter?.info.architecture, devicePixelRatio, document.body.innerText.slice(0,150)];
  }));

  const box = await canvas.boundingBox();
  console.log(box);
  const x = box.width * .593, y = box.y + box.height * .49;
  const mouse = page.mouse;
  const push = () => click("Push branches");
  const settings = () => click("Push settings");
  const wind = page.locator(".motion input");
  assert.equal(await wind.inputValue(), "0");
  const read = async name => {
    const data = await canvas.evaluate(c => c.toDataURL());
    const bytes = Buffer.from(data.split(",")[1],"base64");
    console.log(name, bytes.length);
    writeFileSync(`/tmp/poke-${device}-${name}.png`, bytes);
  };
  async function brush() {
    if (phone) {
      await touch("touchStart",x-32,y);
      for (let i=1;i<=8;i++) await touch("touchMove",x-32+4*i,y);
      await wait(1400);
      return;
    }
    await mouse.move(x-32, y);
    await mouse.down();
    await mouse.move(x, y, { steps:6 });
    await wait(1400);
  }
  const cdp = await page.context().newCDPSession(page);
  const touch = (type, x, y) => cdp.send("Input.dispatchTouchEvent", {
    type, touchPoints:type === "touchEnd" ? [] : [{x,y}],
  });
  if (process.argv.includes("extra")) {
    await push(); await settings(); await shot("settings");
    await page.keyboard.press("Escape"); await page.keyboard.press("Escape");
    await page.setViewportSize({width:375,height:812});
    await wait(500);
    const sky = {x:158, y:190};
    await button("Push branches").focus();
    await page.keyboard.press("Space");
    await settings();
    await page.screenshot({path:"/tmp/poke-extra-settings.png"});
    await touch("touchStart",sky.x,sky.y);
    await page.waitForSelector(".poke-guide[data-state=pressing]");
    assert.equal(await button("Push settings").getAttribute("aria-expanded"),"false");
    await page.screenshot({path:"/tmp/poke-extra-sky.png"});
    await cdp.send("Input.dispatchTouchEvent",{type:"touchCancel",touchPoints:[]});
    await page.waitForSelector(".poke-guide",{state:"hidden"});
    const pen = type => cdp.send("Input.dispatchMouseEvent",{
      type, x:186, y:285, pointerType:"pen", button:"left", clickCount:1,
    });
    await pen("mousePressed");
    await page.waitForSelector(".poke-guide[data-state=pressing]");
    await pen("mouseReleased");
    await page.waitForSelector(".poke-guide",{state:"hidden"});
    await settings();
    await page.getByLabel("Pin obstacle").check();
    await page.touchscreen.tap(201,278);
    await button("Release").waitFor();
    await click("Show panel");
    await button("Release").waitFor();
    await page.screenshot({path:"/tmp/poke-extra-drawer.png"});
    await click("Blend");
    await button("Release").waitFor({state:"hidden"});
    await click("Trees");
    await click("Hide panel");
    await wait(1000);
    await push();
    await page.touchscreen.tap(200,280);
    await button("Release").waitFor();
    await click("Release");
    assert.equal(await button("Release").count(),0);
    assert.equal(await page.locator(".errors").innerText(),"");
    assert.deepEqual(errors,[]);
    console.log("extra passed");
    return;
  }
  async function measure(active) {
    if (active) {
      await push();
      if (phone) await touch("touchStart",x,y);
      else { await mouse.move(x,y); await mouse.down(); }
      await page.waitForSelector(".poke-guide[data-state=pressing]");
    }
    const result = await canvas.evaluate(async (canvas,{phone,active,x,y}) => {
      const t = [];
      const pointerId = window.lastId;
      for (;;) {
        const now = await new Promise(requestAnimationFrame);
        t.push(now);
        const dt = now - t[0];
        if (dt >= 10000) break;
        if (active) canvas.dispatchEvent(new PointerEvent("pointermove",{
          pointerId, pointerType: phone?"touch":"mouse", buttons:1, bubbles:true,
          clientX:x+canvas.clientWidth*.12*Math.sin(dt*.004),clientY:y+25*Math.sin(dt*.002),
        }));
      }
      const intervals = t.slice(1).map((v,i)=>v-t[i]).sort((a,b)=>a-b);
      return { frames:intervals.length, fps:1000*intervals.length/(t.at(-1)-t[0]),
        median:intervals[Math.floor(.5*intervals.length)],p95:intervals[Math.floor(.95*intervals.length)] };
    },{phone,active,x,y});
    if (active) {
      if (phone) await touch("touchEnd");
      else await mouse.up();
    }
    console.log({active,result,errors});
    assert.equal(await page.locator(".errors").innerText(),"");
  }
  if (process.argv.includes("sweep")) {
    await page.evaluate(()=>document.querySelector(".gd-canvas").addEventListener("pointerdown", e=>window.lastId=e.pointerId));
    await measure(false);
    await measure(true);
    return;
  }
  if (process.argv.includes("bare")) {
    await click("bare");
    await wait(800);
  }
  async function settle() {
    const start = Date.now();
    let previous = -1;
    for (;;) {
      const requests = await page.evaluate(() => window.requests);
      if (requests === previous || Date.now() - start > 85000) break;
      previous = requests;
      await wait(500);
    }
    console.log("settle seconds", (Date.now()-start)/1000);
  }
  await read("cold");
  await push();
  await brush();
  if (phone) await touch("touchEnd"); else await mouse.up();
  await mouse.move(0,0);
  await settle();
  await page.keyboard.press("Escape");
  await shot("off");
  await read("rest");
  await push();
  await mouse.move(x, y);
  await shot("armed");
  await settings();
  await shot("settings");
  await click("Close settings");
  await brush();
  assert.equal(await button("Push settings").getAttribute("aria-expanded"), "false");
  assert.deepEqual(await canvas.boundingBox(), box);
  await shot("pressing");
  await read("pressing");
  if (phone) await touch("touchEnd"); else await mouse.up();
  await mouse.move(0,0);
  await wait(750);
  await read("recovering");
  await settle();
  await read("released");
  await page.keyboard.press("Escape");
  await shot("released");
  if (process.argv.includes("bare")) return;
  await push();
  await settings();
  await page.getByLabel("Pin obstacle").check();
  await page.getByLabel("Radius",{exact:true}).press("PageUp");
  await page.getByLabel("Push",{exact:true}).press("End");
  await click("Close settings");
  if (phone) await page.touchscreen.tap(x,y);
  else { await brush(); await mouse.up(); }
  await button("Release").waitFor();
  await mouse.move(x,y);
  await mouse.down();
  await mouse.move(x+68,y+12,{steps:8});
  await mouse.up();
  await mouse.wheel(0,53);
  await wait(1100);
  assert.deepEqual(await canvas.boundingBox(), box);
  await shot("pinned");
  await settings();
  await page.getByLabel("Push",{exact:true}).press("ArrowLeft");
  await page.keyboard.press("Escape");
  assert.equal(await button("Release").count(),1);
  await page.keyboard.press("Escape");
  assert.equal(await button("Release").count(),0);
  await click("Reframe");
  await click("bare");
  await wait(500);
  await settings();
  await page.getByLabel("Pin obstacle").uncheck();
  await click("Close settings");
  await read("bare-rest");
  await push();
  await brush();
  if (phone) await touch("touchEnd"); else await mouse.up();
  await read("bare");
  await page.keyboard.press("Escape");
  await click("whole");
  await wind.press("End");
  await push();
  await brush();
  await canvas.screenshot({path:`/tmp/poke-${device}-wind-push.png`});
  if (phone) await touch("touchEnd"); else await mouse.up();
  await wait(1500);
  await canvas.screenshot({path:`/tmp/poke-${device}-wind-release.png`});
  assert.equal(await wind.inputValue(),"100");
  await click("leaf");
  assert(await button("Push branches").isDisabled());
  await click("whole");
  await click(phone ? "Show panel" : "Hide panel");
  if (!phone) { await button("Push branches").waitFor(); await click("Show panel"); }
  else await click("Hide panel");
  await wind.press("Home");
  await click("10y");
  await wait(1600);
  await push();
  await brush();
  await read("small");
  if (phone) await touch("touchEnd"); else await mouse.up();
  assert.equal(await page.locator(".errors").innerText(),"");
  assert.deepEqual(errors,[]);
}
try { await run(); } finally { console.log(errors); await browser.close(); }
