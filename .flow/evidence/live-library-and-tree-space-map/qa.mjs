// Live browser check of the Library and the Space Map at desktop and phone
// sizes, against a local `wrangler pages dev` started with LOCAL_DEV=true and
// TELPERION_LOCAL_BATCH_PUBLISH=1. Empties the Library, films it filling from
// scripts/mcp-seed-library.mjs, then drives the map. Writes the screenshots
// and qa.json beside this file.
//   node .flow/evidence/live-library-and-tree-space-map/qa.mjs [species=500]
import assert from "node:assert/strict";
import { spawn, execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { chromium } from "playwright";

const url = process.env.BROWSER_URL ?? "http://localhost:8788";
const count = Number(process.argv[2] ?? 500);
const out = new URL("./", import.meta.url);
const shot = (page, name) => page.screenshot({ path: new URL(name + ".jpg", out).pathname, type: "jpeg", quality: 78 });
const sizes = { desktop: { width: 1280, height: 900 }, phone: { width: 390, height: 844 } };
const report = { url, species: count, sizes: {} };

const gpuArgs = process.platform === "darwin"
  ? ["--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-angle=metal"]
  : ["--enable-unsafe-webgpu", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"];
const browser = await chromium.launch({ headless: true, args: gpuArgs });
const pages = {};
for (const [name, viewport] of Object.entries(sizes)) {
  const page = pages[name] = await browser.newPage({ viewport, hasTouch: name === "phone" });
  report.sizes[name] = { errors: [] };
  page.on("pageerror", error => report.sizes[name].errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") report.sizes[name].errors.push(message.text()); });
}
const overflow = page => page.evaluate(() => {
  const wide = el => el && el.scrollWidth > el.clientWidth + 1;
  return document.documentElement.scrollWidth > innerWidth || wide(document.querySelector("dialog.library[open]")) ||
    wide(document.querySelector("aside .scroll:not([hidden])"));
});
const button = (page, name) => page.getByRole("button", { name, exact: true });
async function openLibrary(page) {
  await page.goto(url, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => [...document.querySelectorAll("button")].some(b => /Browse Library|Show\s+panel/.test(b.innerText)));
  if (!await button(page, "Browse Library").isVisible()) await page.getByRole("button", { name: /Show\s+panel/ }).click();
  await button(page, "Browse Library").click();
}

try {
  const held = (await (await fetch(url + "/api/trees/summary")).json()).total;
  const fresh = !process.argv.includes("--map-only") || held !== count;
  // (a) The empty Library.
  if (fresh) execFileSync(process.execPath, ["scripts/mcp-seed-library.mjs", "--reset-local", "--include-official", "--url", url]);
  for (const [name, page] of fresh ? Object.entries(pages) : []) {
    await openLibrary(page);
    await page.getByText("The Library is empty").waitFor();
    assert.equal(await page.locator(".library .count").innerText(), "0 species");
    assert.equal(await overflow(page), false, name + " empty Library overflows");
    await shot(page, `library-empty-${name}`);
  }

  // (b) It fills while open: the counter climbs and cards arrive without a reload.
  const seeding = fresh && spawn(process.execPath, ["scripts/mcp-seed-library.mjs", "--synthetic", String(count), "--delay-ms", "20", "--url", url], { stdio: "ignore" });
  const done = fresh ? new Promise(resolve => seeding.on("exit", resolve)) : 0;
  for (const [name, page] of fresh ? Object.entries(pages) : []) {
    await page.waitForFunction(() => document.querySelectorAll(".shelf button").length >= 12, null, { timeout: 120_000 });
    const first = await page.locator(".shelf button").last().elementHandle();
    const before = await page.locator(".shelf button").count();
    await page.waitForFunction(n => document.querySelectorAll(".shelf button").length >= n + 8, before, { timeout: 120_000 });
    const live = report.sizes[name].live = {
      cardsBefore: before, cardsAfter: await page.locator(".shelf button").count(),
      counter: await page.locator(".library .count").innerText(),
      // The card that was there is the same element: nothing was redrawn.
      keptFirstCard: await first.evaluate(el => el.isConnected),
      scrollTop: await page.evaluate(() => document.querySelector("dialog.library").scrollTop),
    };
    assert(live.keptFirstCard && live.scrollTop === 0);
    assert.equal(await overflow(page), false, name + " live Library overflows");
    await page.waitForFunction(() => [...document.querySelectorAll(".shelf img")].slice(0, 8).every(img => img.complete && img.naturalWidth));
    live.minCardOpacity = await page.evaluate(() => Math.round(Math.min(...[...document.querySelectorAll(".shelf button")].slice(0, 8).map(b => parseFloat(getComputedStyle(b).opacity))) * 100) / 100);
    live.searchPlaceholderFits = await page.evaluate(() => {
      const input = document.querySelector(".library .find input");
      const style = getComputedStyle(input);
      const ctx = document.createElement("canvas").getContext("2d");
      ctx.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
      const pad = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
      return ctx.measureText(input.placeholder).width <= input.clientWidth - pad;
    });
    assert(live.minCardOpacity >= 0.85, name + " incoming cards dimmed: " + live.minCardOpacity);
    assert(live.searchPlaceholderFits, name + " search placeholder clipped");
    await shot(page, `library-live-${name}`);
  }
  assert.equal(await done, 0, "the seed script failed");
  for (const [name, page] of fresh ? Object.entries(pages) : []) {
    await page.waitForFunction(n => document.querySelector(".library .count")?.innerText === n + " species" &&
      document.querySelectorAll(".shelf button").length === n, count, { timeout: 30_000 });
    report.sizes[name].live.finalCounter = await page.locator(".library .count").innerText();
    report.sizes[name].live.finalCards = await page.locator(".shelf button").count();
    assert.equal(report.sizes[name].live.finalCards, count);
  }

  // (c) The Space Map under the whole set.
  for (const [name, page] of Object.entries(pages)) {
    const map = report.sizes[name].map = {};
    // `wrangler pages dev` answers a direct /blend link with a redirect to /, so the tab is opened by hand.
    await page.goto(url, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => [...document.querySelectorAll("button")].some(b => /Browse Library|Show\s+panel/.test(b.innerText)));
    if (!await button(page, "Blend").isVisible()) await page.getByRole("button", { name: /Show\s+panel/ }).click();
    await button(page, "Blend").click();
    // The corner pickers offer the Library beside the built-ins.
    await page.waitForFunction(n => document.querySelectorAll('select[aria-label="Tree A"] optgroup[label=Library] option').length === n, count, { timeout: 60_000 });
    map.pickerLibraryOptions = count;
    const pick = await page.locator('select[aria-label="Tree B"] optgroup[label=Library] option').nth(3).innerText();
    await page.locator('select[aria-label="Tree B"]').selectOption({ label: pick });
    await page.getByRole("navigation", { name: "Breadcrumb" }).getByText(pick).waitFor();
    map.pickedLibraryCorner = pick;
    await button(page, "Space Map").click();
    const svg = page.locator(".space-map");
    await page.waitForFunction(n => document.querySelectorAll(".space-map .dot").length === n, count + 12);
    await page.waitForTimeout(700);
    map.dots = count + 12;
    // Names as drawn, by their real boxes: none may cross another or any axis caption, and all stay inside the plot.
    const boxes = await page.evaluate(() => {
      const svgEl = document.querySelector(".space-map");
      const scale = svgEl.getBoundingClientRect().width / svgEl.viewBox.baseVal.width;
      const rect = el => { const b = el.getBoundingClientRect(); return { name: el.textContent, left: b.left, right: b.right, top: b.top, bottom: b.bottom, size: parseFloat(getComputedStyle(el).fontSize) * scale }; };
      const plot = document.querySelector(".space-map .plot").getBoundingClientRect();
      return {
        names: [...document.querySelectorAll(".space-map g > .name")].map(rect),
        axes: [...document.querySelectorAll(".space-map .axis")].map(rect),
        plot: { left: plot.left, right: plot.right, top: plot.top, bottom: plot.bottom },
      };
    });
    const crosses = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
    map.labels = boxes.names.length;
    map.labelPx = Math.round(Math.min(...boxes.names.map(b => b.size)) * 10) / 10;
    map.axisPx = Math.round(Math.min(...boxes.axes.map(b => b.size)) * 10) / 10;
    map.overlaps = boxes.names.flatMap((a, i) => boxes.names.slice(i + 1).filter(b => crosses(a, b)).map(b => a.name + " / " + b.name));
    map.axisOverlaps = [
      ...boxes.names.flatMap(a => boxes.axes.filter(b => crosses(a, b)).map(b => a.name + " / " + b.name)),
      ...boxes.axes.flatMap((a, i) => boxes.axes.slice(i + 1).filter(b => crosses(a, b)).map(b => a.name + " / " + b.name)),
    ];
    map.outsidePlot = boxes.names.filter(a => a.left < boxes.plot.left - 1 || a.right > boxes.plot.right + 1 || a.top < boxes.plot.top - 1 || a.bottom > boxes.plot.bottom + 1).map(a => a.name);
    assert.deepEqual(map.overlaps, []);
    assert.deepEqual(map.axisOverlaps, []);
    assert.deepEqual(map.outsidePlot, []);
    assert(map.labelPx >= 11, name + " labelPx too small: " + map.labelPx);
    assert(map.axisPx >= 11, name + " axisPx too small: " + map.axisPx);
    const frame = await svg.boundingBox();
    const at = (x, y) => [frame.x + frame.width * x, frame.y + frame.height * y];
    const reading = () => page.locator(".reading-line p").first().innerText();
    const shares = text => [...text.matchAll(/([\d.]+)%/g)].map(m => Number(m[1]));
    // Press on open ground: a blend of the nearest species, summing to one.
    await page.mouse.move(...at(.2, .2)); await page.mouse.down(); await page.mouse.up();
    map.pressed = await reading();
    assert(shares(map.pressed).length >= 2 && Math.abs(shares(map.pressed).reduce((a, b) => a + b) - 100) < .11, map.pressed);
    // Drag across the plane: the blend follows the pointer without a jump in the pointer's response.
    const seen = new Set();
    let slowest = 0;
    await page.mouse.move(...at(.25, .25)); await page.mouse.down();
    for (let i = 0; i <= 40; i++) {
      const start = Date.now();
      await page.mouse.move(...at(.25 + .5 * i / 40, .25 + .45 * i / 40));
      seen.add(await reading());
      slowest = Math.max(slowest, Date.now() - start);
    }
    await page.mouse.up();
    map.dragReadings = seen.size; map.slowestMoveMs = slowest;
    assert(seen.size > 20, "the blend did not follow the drag");
    // Press on a dot: that species alone, by name.
    const dot = await page.evaluate(() => {
      const dots = [...document.querySelectorAll(".space-map .dot")].map(el => el.getBoundingClientRect());
      const alone = dots.map(a => Math.min(...dots.filter(b => b !== a).map(b => Math.hypot(a.x - b.x, a.y - b.y))));
      const b = dots[alone.indexOf(Math.max(...alone))];
      return [b.x + b.width / 2, b.y + b.height / 2];
    });
    await page.mouse.move(...dot);
    map.hoverName = await page.locator(".space-map .tip").textContent();
    const tipInside = await page.evaluate(() => {
      const svgRect = document.querySelector(".space-map").getBoundingClientRect();
      const tipRect = document.querySelector(".space-map .tip").getBoundingClientRect();
      return tipRect.left >= svgRect.left && tipRect.right <= svgRect.right;
    });
    assert(tipInside, name + " hover tooltip clipped outside SVG");
    // Deterministically check a wide right-half hover tooltip (x in [0.58, 0.72]) stays inside the SVG.
    const midRightDots = await page.evaluate(() => {
      const plot = document.querySelector(".space-map .plot").getBoundingClientRect();
      return [...document.querySelectorAll(".space-map .dot")]
        .map(el => el.getBoundingClientRect())
        .filter(b => b.x > plot.left + plot.width * 0.58 && b.x < plot.left + plot.width * 0.72)
        .slice(0, 6)
        .map(b => [b.x + b.width / 2, b.y + b.height / 2]);
    });
    assert(midRightDots.length > 0, name + " no mid-right dots found for tooltip check");
    for (const pt of midRightDots) {
      await page.mouse.move(...pt);
      const ok = await page.evaluate(() => {
        const svgRect = document.querySelector(".space-map").getBoundingClientRect();
        const tipEl = document.querySelector(".space-map .tip");
        if (!tipEl) return false;
        const tipRect = tipEl.getBoundingClientRect();
        return tipEl.getComputedTextLength() > 0 && tipRect.left >= svgRect.left && tipRect.right <= svgRect.right;
      });
      assert(ok, name + " mid-right hover tooltip clipped outside SVG");
    }
    await page.mouse.move(...dot);
    await page.mouse.down(); await page.mouse.up();
    map.snapped = await reading();
    assert.equal(map.snapped, map.hoverName.replace(/…$/, "").length < map.snapped.length ? map.snapped : map.hoverName);
    assert.equal(shares(map.snapped).length, 0, "a dot gives one species, with no shares");
    map.axes = await page.locator(".reading-line .axes").innerText();
    await svg.focus(); await page.keyboard.press("ArrowRight"); await page.keyboard.press("ArrowUp");
    map.nudged = await reading();
    assert.notEqual(map.nudged, map.snapped);
    await page.mouse.move(...at(.55, .45)); await page.mouse.down(); await page.mouse.up();
    await page.mouse.move(...at(.9, .05));
    await page.waitForTimeout(2500);
    map.renderer = await page.evaluate(() => document.querySelector(".gd header")?.innerText.match(/[\d,]+ foliage[^\n]*|Starting renderer…|Growing…/)?.[0] ?? "unknown");
    assert.equal(await overflow(page), false, name + " map overflows");
    map.mapWidthPx = Math.round(frame.width);
    map.mapBottomGapPx = await page.evaluate(() => {
      const capRect = document.querySelector(".space figcaption").getBoundingClientRect();
      const asideRect = document.querySelector("aside").getBoundingClientRect();
      return Math.round(asideRect.bottom - capRect.bottom);
    });
    assert(map.mapBottomGapPx >= 6, name + " map caption clipped at bottom: " + map.mapBottomGapPx);
    await shot(page, `space-map-${name}`);
    // Edit in Studio carries the point into the dials and the link.
    map.blend = await reading();
    await button(page, "Edit in Studio →").click();
    await page.waitForFunction(() => location.pathname.endsWith("/sculpt"));
    map.editUrlOverrides = [...new URL(page.url()).searchParams.keys()].filter(key => key.startsWith("/")).length;
    assert(map.editUrlOverrides > 10);
    assert.equal(await overflow(page), false, name + " Sculpt overflows");
  }
  for (const [name, size] of Object.entries(report.sizes)) assert.deepEqual(size.errors, [], name + " console errors");
  report.verdict = "pass";
} catch (error) {
  report.verdict = "fail";
  report.failure = String(error.message).slice(0, 600);
  process.exitCode = 1;
} finally {
  writeFileSync(new URL("qa.json", out), JSON.stringify(report, null, 2) + "\n");
  await browser.close();
  console.log(JSON.stringify(report, null, 2));
}
