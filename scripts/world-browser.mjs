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
    const attachMonitors = async (targetPage) => {
      targetPage.on("console", (m) => {
        if (m.type() === "error") {
          errors.consoleErrors++;
          console.error(m.location().url, m.text());
        }
        if (/uncaptured|GPUValidationError|device lost|WebGPU.*error/i.test(m.text())) errors.webgpuErrors++;
      });
      targetPage.on("pageerror", (e) => {
        errors.pageErrors++;
        console.error(e);
      });
      await targetPage.addInitScript(() => {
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
    };
    await attachMonitors(page);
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
    } else {
      await draw();
    }
    const actions = await exercise(page, draw);
    await page.evaluate(() => window.idle());
    let hardwareBrowserMetrics = null;
    if (!software) {
      // On a hardware-WebGPU host, measure live browser 256-tree growth, domino bend/recovery,
      // +5 yr clearing regrowth, and 1,024-tree Demo flight p95 directly in one Chromium session.
      const hwPage = await browser.newPage({ viewport: { width: 1280, height: 720 } });
      hwPage.setDefaultTimeout(120000);
      await attachMonitors(hwPage);
      try {
        const t0 = performance.now();
        await hwPage.goto(base + "/world?bench=1&density=256");
        await hwPage.waitForFunction(
          () => {
            const stand = window.__worldBench?.stand;
            return (
              !!stand &&
              stand.settled &&
              stand.year >= 25 &&
              stand.placed.size >= 256 &&
              [...stand.placed.values()].every((p) => p.age >= 25)
            );
          },
          null,
          { timeout: 60000 },
        );
        const maturity256Sec = +((performance.now() - t0) / 1000).toFixed(2);
        const firstSproutMs = Math.round(
          await hwPage.evaluate(() => window.__worldBench.stand.metrics.firstTreeMs),
        );
        // Select Calm wind before measuring pure domino impact and calm elastic recovery.
        await hwPage.getByLabel("Wind", { exact: true }).selectOption("Calm");
        // Choose the placed (felled, neighbor) pair with the largest guaranteed fall-height overlap
        // (felledHeight - horizontalDist > 3 m) using real renderer indices, diagnostics, and specimen IDs.
        const target = await hwPage.evaluate(() => {
          const { stand, renderer } = window.__worldBench;
          const diag = renderer.treeDiagnostics();
          const bySpecimen = new Map();
          for (const [rendererIdx, entry] of stand.placed.entries()) bySpecimen.set(entry.id, rendererIdx);
          let best = null;
          for (const [rendererIdx, entry] of stand.placed.entries()) {
            const felledHeight = diag[2 * rendererIdx] ?? 0;
            const ring = (stand.neighbors[entry.id] ?? []).filter((nid) => bySpecimen.has(nid));
            if (ring.length === 0) continue;
            const [tx, ty, tz] = stand.trees[entry.id].placement;
            for (const nid of ring) {
              const neighborRendererIdx = bySpecimen.get(nid);
              const neighborHeight = diag[2 * neighborRendererIdx] ?? 0;
              const [nx, , nz] = stand.trees[nid].placement;
              const dist = Math.hypot(nx - tx, nz - tz);
              const overlap = felledHeight - dist;
              if (overlap > 3 && neighborHeight >= 4 && (!best || overlap > best.overlap)) {
                best = {
                  overlap,
                  rendererIdx,
                  specimenId: entry.id,
                  ringSpecimenIds: ring,
                  neighborRendererIdx,
                  dx: nx - tx,
                  dz: nz - tz,
                  pos: [tx, ty, tz],
                };
              }
            }
          }
          return best;
        });
        assert.ok(target, "expected a placed pair with guaranteed fall overlap (> 3 m) for domino benchmark");
        // Aim camera close to the pair so the target and neighbor promote to Hero, then fell and measure bend + recovery.
        await hwPage.evaluate(({ pos }) => {
          window.__worldBench.view.pose({
            position: [pos[0] + 14, pos[1] + 4.5, pos[2] + 10],
            target: [pos[0], pos[1] + 4, pos[2]],
          });
        }, target);
        await hwPage.waitForFunction(
          (idx) => Number.isFinite(window.__worldBench?.renderer.heroBendDegrees(idx)),
          target.neighborRendererIdx,
          { timeout: 15000 },
        );
        const domino = await hwPage.evaluate(async ({ rendererIdx, neighborRendererIdx, dx, dz }) => {
          const { stand, renderer } = window.__worldBench;
          stand.fell(rendererIdx, dx, dz);
          let peak = 0;
          const deadline = performance.now() + 8000;
          while (performance.now() < deadline) {
            await new Promise(requestAnimationFrame);
            const bend = renderer.heroBendDegrees(neighborRendererIdx);
            if (Number.isFinite(bend) && bend > peak) peak = bend;
            const states = JSON.parse(renderer.fellingStatesJson());
            if (states.some((s) => s.index === rendererIdx && s.state === "resting")) break;
          }
          // Wait up to 15 s of calm elastic recovery (stopping early once deflection settles below 1 deg).
          const recoverDeadline = performance.now() + 15000;
          let recovery = renderer.heroBendDegrees(neighborRendererIdx);
          while (performance.now() < recoverDeadline) {
            await new Promise(requestAnimationFrame);
            recovery = renderer.heroBendDegrees(neighborRendererIdx);
            if (Number.isFinite(recovery) && recovery < 1) break;
          }
          return {
            dominoNeighborMaxDeflectionDeg: +peak.toFixed(3),
            recoveryDeg: Number.isFinite(recovery) ? +recovery.toFixed(3) : NaN,
          };
        }, target);
        const tClear = performance.now();
        await hwPage.evaluate(() => window.__worldBench.stand.advance(5));
        await hwPage.waitForFunction(
          (ringIds) => {
            const stand = window.__worldBench?.stand;
            if (!stand) return false;
            const ages = new Map();
            for (const entry of stand.placed.values()) ages.set(entry.id, entry.age);
            return ringIds.every((nid) => (ages.get(nid) ?? 0) >= 30);
          },
          target.ringSpecimenIds,
          { timeout: 30000 },
        );
        const clearingStep5YrSec = +((performance.now() - tClear) / 1000).toFixed(2);
        await hwPage.waitForFunction(
          () => window.__worldBench?.stand.settled && window.__worldBench.stand.year >= 30,
          null,
          { timeout: 60000 },
        );
        const forestStep5YrSec = +((performance.now() - tClear) / 1000).toFixed(2);
        // Sample 1,024-tree live hardware browser Demo flight p95 over 120 consecutive rendered frames at 1920x1080.
        await hwPage.setViewportSize({ width: 1920, height: 1080 });
        await hwPage.goto(base + "/world?bench=1&density=1024");
        await hwPage.waitForFunction(
          () => {
            const stand = window.__worldBench?.stand;
            return (
              !!stand &&
              stand.settled &&
              stand.year >= 25 &&
              stand.placed.size >= 1024 &&
              [...stand.placed.values()].every((p) => p.age >= 25)
            );
          },
          null,
          { timeout: 120000 },
        );
        const flythrough1024P95Ms = await hwPage.evaluate(async () => {
          window.__worldBench.demo();
          if (!(window.__worldBench.demoStart > 0)) throw Error("Demo reel did not start");
          const dts = [];
          let lastFrame = window.__worldBench.frames;
          let prev = performance.now();
          while (dts.length < 120) {
            await new Promise(requestAnimationFrame);
            if (window.__worldBench.frames > lastFrame) {
              const now = performance.now();
              dts.push(now - prev);
              prev = now;
              lastFrame = window.__worldBench.frames;
            }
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
          ...domino,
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
  const clickCenter = async () => {
    const vp = page.viewportSize();
    await page.mouse.click(vp.width / 2, vp.height / 2);
  };
  const tree = await aim(0);
  assert.ok(Number.isInteger(tree));
  await clickCenter();
  const link = await page.getByText("Open in Tree Studio").getAttribute("href");
  const recipe = new URL(link, page.url()).searchParams.get("worldTree");
  assert.equal(new URLSearchParams(recipe).get("age"), "25");
  const download = page.waitForEvent("download");
  await page.getByText("Export GLB").click();
  assert.equal(await (await download).failure(), null);
  await tool("3", "Prune");
  const before = await page.evaluate((i) => window.__worldBench.renderer.treeDiagnostics()[2 * i], tree);
  await clickCenter();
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
  await clickCenter();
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
  await clickCenter();
  await page.waitForFunction(() => typeof window.__worldBench.renderer.heroBendDegrees === "function");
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
