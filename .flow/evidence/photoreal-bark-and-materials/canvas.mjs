// Run from the repository root with fresh Wasm and the bundled headless Chromium.
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';
import { createServer } from 'vite';

const out = join(import.meta.dirname, 'raw/browser');
await mkdir(out, { recursive: true });
const server = await createServer({ server: { host: '127.0.0.1', port: 0 } });
let browser;
try {
  await server.listen();
  const origin = 'http://127.0.0.1:' + server.httpServer.address().port;
  browser = await chromium.launch({ headless: true, args: [
    '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
    '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist',
  ] });
  const failures = [];
  for (const [name, url] of [
    ['grove-hero', '/grove.html'], ['landscape', '/landscape.html?density=64'], ['tree', '/index.html'],
  ]) {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
    page.on('console', msg => {
      if (msg.type() === 'error' || /validation error|invalid texture/i.test(msg.text())) failures.push(msg.text());
    });
    page.on('pageerror', error => failures.push(error.message));
    page.on('requestfailed', req => failures.push([req.url(), req.failure().errorText]));
    page.on('response', res => { if (res.status() >= 400) failures.push([res.url(), res.status()]); });
    await page.addInitScript(() => {
      const p = window.probe = { count: 0, errors: [], views: [] };
      const request = GPUAdapter.prototype.requestDevice;
      GPUAdapter.prototype.requestDevice = async function (...args) {
        p.adapter = [this.info.vendor, this.info.architecture, this.info.isFallbackAdapter];
        const device = await request.apply(this, args);
        device.addEventListener('uncapturederror', e => p.errors.push(e.error.message));
        return device;
      };
      const canvas = GPUCanvasContext.prototype;
      const configure = canvas.configure;
      canvas.configure = function (config) {
        p.preferred = navigator.gpu.getPreferredCanvasFormat();
        p.format = config.format;
        p.allowed = Array.from(config.viewFormats ?? []);
        return configure.call(this, config);
      };
      const textures = new WeakSet();
      const acquire = canvas.getCurrentTexture;
      canvas.getCurrentTexture = function () {
        const texture = acquire.call(this);
        textures.add(texture);
        return texture;
      };
      const view = GPUTexture.prototype.createView;
      GPUTexture.prototype.createView = function (desc) {
        if (textures.has(this)) {
          const format = desc?.format ?? this.format;
          if (!p.views.includes(format)) p.views.push(format);
          p.count++;
        }
        return view.call(this, desc);
      };
    });
    try {
      await page.goto(origin + url, { waitUntil: 'domcontentloaded' });
      await page.waitForFunction(() => window.probe.count || window.probe.errors.length ||
        document.querySelector('.grove-error-body, .ls-error-body'), null, { timeout: 60000 });
      if (name === 'grove-hero') {
        await page.locator('.grove-status').waitFor({ state: 'hidden' });
        await page.getByRole('slider').first().press('Home');
        await page.getByRole('button', { name: 'Hero Close-up' }).click();
      }
      if (name === 'landscape') {
        await page.waitForFunction(() => {
          const m = window.__landscapeMetrics;
          return m?.ready && !m.loading && m.treesMature === 64;
        }, null, { timeout: 180000 });
        if (await page.evaluate(() => window.__landscapeMetrics.tourPlaying)) await page.keyboard.press('Space');
        await page.getByRole('button', { name: /Creekside/ }).click();
      }
      await page.waitForTimeout(1800);
      const p = await page.evaluate(() => window.probe);
      console.log(name, JSON.stringify(p));
      const expected = p.preferred + '-srgb';
      const srgb = p.views.length === 1 && p.views[0] === expected;
      const suffix = srgb ? '-srgb.png' : '-linear.png';
      const png = await page.screenshot({ path: join(out, name + suffix) });
      if (name === 'grove-hero') {
        // Pan from the crown to the lower bole and roll in, using the grove controls.
        await page.mouse.move(970, 610);
        await page.mouse.down({ button: 'right' });
        await page.mouse.move(970, 398, { steps: 8 });
        await page.mouse.up({ button: 'right' });
        for (let i = 0; i < 3; i++) {
          await page.mouse.wheel(0, -455);
          await page.waitForTimeout(150);
        }
        await page.waitForTimeout(600);
        await page.screenshot({ path: join(out, 'grove-trunk' + suffix) });
      }
      failures.push(...p.errors);
      if (png.length < 20000 || !p.count) failures.push(name + ' blank');
      if (p.adapter?.[0] !== 'nvidia' || p.adapter[2]) failures.push(name + ' needs hardware NVIDIA');
      if (p.format !== p.preferred || !p.allowed?.includes(expected) || !srgb) {
        failures.push(name + ' expected ' + expected + ', got ' + p.views.join());
      }
    } catch (e) {
      console.log(await page.evaluate(() => [window.probe, document.body.innerText.slice(0, 450)]), failures);
      throw e;
    } finally {
      await page.close();
    }
  }
  console.log('Canvas failures', failures);
  assert.deepEqual(failures, []);
} finally {
  await browser?.close();
  await server.close();
}
