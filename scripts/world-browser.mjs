import { chromium } from "playwright";
import { preview } from "vite";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";

async function probeHardwareWebGpu(base) {
  let probe;
  try {
    probe = await chromium.launch({
      channel: "chromium",
      headless: true,
      args: [
        "--headless=new",
        "--no-sandbox",
        "--enable-unsafe-webgpu",
        "--enable-features=Vulkan",
        "--use-gl=angle",
        "--use-angle=vulkan",
        "--use-vulkan=native",
        "--ignore-gpu-blocklist",
      ],
    });
    const page = await probe.newPage();
    await page.goto(base + "/favicon.svg", { waitUntil: "domcontentloaded", timeout: 15000 });
    return await page.evaluate(async () => {
      const adapter = await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" });
      if (!adapter || adapter.info?.isFallbackAdapter) return { ok: false, reason: "no hardware adapter" };
      try {
        const device = await adapter.requestDevice();
        device.destroy();
        return { ok: true, reason: "hardware adapter ready" };
      } catch (e) {
        return { ok: false, reason: String(e) };
      }
    });
  } catch (e) {
    return { ok: false, reason: String(e) };
  } finally {
    await probe?.close();
  }
}

function nvidiaDriverVersion() {
  try {
    return execFileSync("nvidia-smi", ["--query-gpu=driver_version", "--format=csv,noheader"], {
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
  } catch {
    return null;
  }
}

export async function verifyWorld(out, { captureStills = true } = {}) {
  mkdirSync(out + "/raw", { recursive: true });
  mkdirSync(out + "/stills", { recursive: true });
  const server = await preview({
    configFile: "vite.site.config.ts",
    preview: { host: "127.0.0.1", port: 0 },
  });
  const base = "http://127.0.0.1:" + server.httpServer.address().port;
  let browser;
  try {
    const driver = nvidiaDriverVersion();
    const hwProbe = await probeHardwareWebGpu(base);
    const software = !hwProbe.ok;
    browser = await chromium.launch({
      channel: "chromium",
      headless: true,
      args: [
        "--headless=new",
        "--no-sandbox",
        "--enable-unsafe-webgpu",
        "--enable-features=Vulkan",
        "--use-gl=angle",
        "--ignore-gpu-blocklist",
        ...(software
          ? ["--use-angle=swiftshader", "--use-vulkan=swiftshader", "--enable-unsafe-swiftshader"]
          : ["--use-angle=vulkan", "--use-vulkan=native"]),
      ],
    });
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
    page.setDefaultTimeout(120000);
    const errors = { consoleErrors: 0, pageErrors: 0, webgpuErrors: 0 };
    page.on("console", (m) => {
      if (m.type() === "error") {
        errors.consoleErrors++;
        console.error(m.location().url, m.text());
      }
      if (/uncaptured|GPUValidationError|device lost|WebGPU.*error/i.test(m.text())) errors.webgpuErrors++;
    });
    page.on("pageerror", (e) => {
      errors.pageErrors++;
      console.error(e);
    });
    // Follow the redirect without starting a second simulation on each navigation.
    await page.route("**/world.html?*", (route) =>
      route.fulfill({
        contentType: "text/html",
        body: "<link rel=icon href=/favicon.svg><title>Redirect</title>",
      }),
    );
    for (const route of ["grove", "grove.html", "landscape", "landscape.html"]) {
      const suffix = "?bench=1&density=64#valley";
      await page.goto(base + "/" + route + suffix);
      await page.waitForURL(base + "/world.html" + suffix);
    }
    await page.unroute("**/world.html?*");
    await page.addInitScript(() => {
      const request = GPUAdapter.prototype.requestDevice;
      GPUAdapter.prototype.requestDevice = async function (...args) {
        const device = await request.apply(this, args);
        device.addEventListener("uncapturederror", (e) =>
          console.error("Uncaptured WebGPU error", e.error.message),
        );
        window.idle = () => device.queue.onSubmittedWorkDone();
        return device;
      };
    });
    await page.goto(base + "/world?bench=1&manual=1&density=64" + (software ? "&software=1" : ""));
    const browserAdapter = await page.evaluate(async () => {
      const adapter = await navigator.gpu?.requestAdapter({ powerPreference: "high-performance" });
      if (!adapter) throw Error("Inconclusive: no WebGPU adapter");
      const { vendor, architecture, description, isFallbackAdapter } = adapter.info;
      return { vendor, architecture, description, isFallbackAdapter };
    });
    console.log("Browser adapter", browserAdapter);
    await page.waitForFunction(
      () =>
        (window.__worldBench?.stand.metrics.packsApplied === 64 && window.__worldBench.stand.floorReady) ||
        document.querySelector("[role=alert]"),
    );
    assert.equal(await page.locator("[role=alert]").count(), 0);
    const draw = async () => {
      console.log(
        "Drawing",
        await page.evaluate(() => [window.__worldBench.frames, window.__worldBench.stand.year]),
      );
      await page.evaluate(() => (window.__worldBench.drawRequested = true));
      await page.waitForFunction(() => !window.__worldBench.drawRequested);
      await page.evaluate(() => window.idle());
      await page.waitForFunction(() => window.__worldBench.stand.settled);
    };
    const capture = async (name, width, height) => {
      await page.setViewportSize({ width, height });
      await draw();
      await page.waitForFunction(() => document.querySelector(".play")?.textContent === "Play");
      await page.screenshot({ path: out + "/raw/" + name + ".png" });
      console.log("Captured", name);
    };
    if (captureStills) {
      await capture("desktop", 1280, 900);
      await capture("compact", 375, 812);
      await capture("mobile", 390, 844);
      execFileSync("magick", [
        "-size",
        "1920x1080",
        "xc:#10221f",
        out + "/raw/desktop.png",
        "-geometry",
        "+83+90",
        "-composite",
        out + "/raw/mobile.png",
        "-geometry",
        "+1447+118",
        "-composite",
        out + "/stills/10-ui-desktop-and-mobile.png",
      ]);
    }
    const actions = await exercise(page, draw);
    await page.evaluate(() => window.idle());
    let hardwareBrowserMetrics = null;
    if (!software) {
      // On a hardware-WebGPU host, measure live browser 256-tree growth + +5 yr clearing directly.
      const hwPage = await browser.newPage({ viewport: { width: 1280, height: 720 } });
      hwPage.setDefaultTimeout(120000);
      try {
        const t0 = performance.now();
        await hwPage.goto(base + "/world?bench=1&density=256");
        await hwPage.waitForFunction(
          () =>
            (window.__worldBench?.stand.metrics.treesMature ?? 0) >= 256 &&
            window.__worldBench.stand.settled,
          null,
          { timeout: 60000 },
        );
        const maturity256Sec = +((performance.now() - t0) / 1000).toFixed(2);
        const firstSproutMs = Math.round(
          await hwPage.evaluate(() => window.__worldBench.stand.metrics.firstTreeMs),
        );
        const tClear = performance.now();
        await hwPage.evaluate(() => {
          window.__worldBench.stand.fell(0, 0, -5);
          window.__worldBench.stand.advance(5);
        });
        await hwPage.waitForFunction(
          () => {
            const stand = window.__worldBench?.stand;
            if (!stand) return false;
            const ring = stand.neighbors[0] ?? [];
            return ring.every((id) => (stand.placed.get(id)?.age ?? 0) >= 30);
          },
          null,
          { timeout: 30000 },
        );
        const clearingStep5YrSec = +((performance.now() - tClear) / 1000).toFixed(2);
        await hwPage.waitForFunction(
          () => window.__worldBench?.stand.settled && window.__worldBench.stand.year >= 30,
          null,
          { timeout: 60000 },
        );
        const forestStep5YrSec = +((performance.now() - tClear) / 1000).toFixed(2);
        // Sample 1,024-tree live hardware browser flight frame time at 1920x1080.
        await hwPage.setViewportSize({ width: 1920, height: 1080 });
        await hwPage.goto(base + "/world?bench=1&density=1024");
        await hwPage.waitForFunction(
          () => (window.__worldBench?.stand.metrics.treesMature ?? 0) >= 1024 && window.__worldBench.stand.settled,
          null,
          { timeout: 120000 },
        );
        const flythrough1024P95Ms = await hwPage.evaluate(async () => {
          window.__worldBench.demoStart = performance.now();
          const dts = [];
          let prev = performance.now();
          for (let i = 0; i < 120; i++) {
            await new Promise(requestAnimationFrame);
            const now = performance.now();
            dts.push(now - prev);
            prev = now;
          }
          window.__worldBench.demoStart = 0;
          dts.sort((a, b) => a - b);
          return +dts[Math.min(dts.length - 1, Math.floor(dts.length * 0.95))].toFixed(3);
        });
        hardwareBrowserMetrics = {
          firstSproutMs,
          maturity256Sec,
          clearingStep5YrSec,
          forestStep5YrSec,
          flythrough1024P95Ms,
        };
      } finally {
        await hwPage.close();
      }
    }
    const browserMode = software
      ? `SwiftShader fallback after live hardware WebGPU probe failed (${hwProbe.reason})`
      : "native ANGLE Vulkan";
    return { browserAdapter, browserMode, driver, actions, hardwareBrowserMetrics, ...errors };
  } finally {
    await browser?.close();
    await server.close();
  }
}

async function exercise(page, draw) {
  for (const [name, values] of Object.entries({
    Season: ["Spring", "Autumn", "Winter", "Summer"],
    Wind: ["Storm", "Calm", "Breeze"],
    "X-Ray": ["LOD Tiers", "Light / Shade", "Capsules", "Off"],
  }))
    for (const value of values) {
      await page.getByLabel(name, { exact: true }).selectOption(value);
      assert.equal(await page.getByLabel(name, { exact: true }).inputValue(), value);
      await page.evaluate(() => window.__worldBench.view.overlayFrame());
    }
  await page.evaluate(() => document.activeElement.blur());
  const tool = async (key, name) => {
    console.log("Checking", name);
    await page.keyboard.press(key);
    assert.equal(await page.evaluate(() => window.__worldBench.view.tool), name);
  };
  const aim = async (id) =>
    page.evaluate((id) => {
      const { view, stand, renderer } = window.__worldBench;
      const index = [...stand.placed].find(([, p]) => p.id === id)[0];
      const [x, y, z] = stand.trees[id].placement;
      const target = [x, y + renderer.treeDiagnostics()[index * 2] * 0.38, z];
      view.pose({ position: [x + 7, y + 3, z + 3], target });
      return view.pick(innerWidth / 2, innerHeight / 2)?.index;
    }, id);
  await page.getByRole("button", { name: /Demo/ }).click();
  await page.waitForFunction(() => window.__worldBench.demoStart > 0);
  // Plain pointer hover must not cancel the Demo reel; key/click does.
  await page.mouse.move(260, 260);
  assert.ok(await page.evaluate(() => window.__worldBench.demoStart > 0));
  await tool("5", "Inspect");
  assert.equal(await page.evaluate(() => window.__worldBench.demoStart), 0);
  const tree = await aim(0);
  assert.ok(Number.isInteger(tree));
  await page.mouse.click(195, 422);
  const link = await page.getByText("Open in Tree Studio").getAttribute("href");
  const recipe = new URL(link, page.url()).searchParams.get("worldTree");
  assert.equal(new URLSearchParams(recipe).get("age"), "25");
  const download = page.waitForEvent("download");
  await page.getByText("Export GLB").click();
  assert.equal(await (await download).failure(), null);
  await tool("3", "Prune");
  const before = await page.evaluate((i) => window.__worldBench.renderer.treeDiagnostics()[2 * i], tree);
  await page.mouse.click(195, 422);
  await page.waitForFunction(
    ([i, h]) => window.__worldBench.renderer.treeDiagnostics()[2 * i] < h,
    [tree, before],
  );
  await tool("2", "Plant");
  await page.evaluate((recipe) => {
    localStorage.setItem("telperion:studio-tree", recipe);
    const { stand, renderer, view } = window.__worldBench;
    const [x, , z] = stand.trees[0].placement;
    const y = renderer.terrainHeightAt(x + 3, z);
    view.pose({ position: [x + 7, y + 5, z], target: [x + 3, y, z] });
  }, recipe);
  await page.locator("footer label select").selectOption("studio");
  await page.mouse.click(195, 422);
  await page.waitForFunction(() => window.__worldBench.stand.placed.size === 65);
  assert.equal(
    await page.evaluate(() => window.__worldBench.stand.trees[64].params.seed),
    Number(new URLSearchParams(recipe).get("seed")),
  );
  await draw();
  await tool("4", "Walk");
  await page.waitForFunction(() => window.__worldBench.view.contacts.length > 0);
  await tool("1", "Fell");
  assert.ok(Number.isInteger(await aim(1)));
  await page.mouse.click(195, 422);
  await page.waitForFunction(() => JSON.parse(window.__worldBench.renderer.fellingContactsJson()).length > 0);
  await page.waitForFunction(
    () => JSON.parse(window.__worldBench.renderer.fellingStatesJson())[0]?.state === "resting",
  );
  await draw();
  await page.getByText("+5 yr", { exact: true }).click();
  await page.waitForFunction(
    () =>
      window.__worldBench.stand.metrics.maxTreeAge === 30 &&
      [...window.__worldBench.stand.placed.values()].filter((p) => p.age === 30).length === 63 &&
      [...window.__worldBench.stand.placed.values()].some((p) => p.age === 6),
  );
  await draw();
  assert.equal(
    await page.evaluate(() => JSON.parse(window.__worldBench.renderer.fellingStatesJson())[0].state),
    "stump",
  );
  return [
    "Demo interrupted",
    "Inspect",
    "Studio recipe",
    "GLB",
    "Prune",
    "Plant Studio tree",
    "Walk",
    "Fell",
    "+5 yr",
    "Seasons",
    "Wind",
    "X-Ray",
  ];
}
