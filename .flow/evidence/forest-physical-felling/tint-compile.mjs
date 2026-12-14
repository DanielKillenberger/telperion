// Compiles every shipped WGSL module in headless Chromium's own compiler
// (Tint), on whatever adapter it offers; the software one will do, since
// nothing is drawn. It catches what naga accepts and Chrome refuses, such
// as a screen derivative after a branch that differs between pixels.
//
//   SHADERS=<dir> cargo test --profile ci -p telperion-render --lib dump_shaders -- --ignored
//   BROWSER_URL=<served harness> node tint-compile.mjs <dir>
import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

const [dir] = process.argv.slice(2);
const origin = process.env.BROWSER_URL;
if (!dir || !origin) throw new Error('usage: BROWSER_URL=<origin> node tint-compile.mjs <shader dir>');
const names = (await readdir(dir)).filter((name) => name.endsWith('.wgsl')).sort();
const sources = await Promise.all(names.map(async (name) => [name, await readFile(join(dir, name), 'utf8')]));
const browser = await chromium.launch({
  headless: true,
  args: ['--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-unsafe-swiftshader'],
});
try {
  const page = await browser.newPage();
  await page.route(`${origin}/wgsl-compile`, (route) => route.fulfill({ contentType: 'text/html', body: '<!doctype html>' }));
  await page.goto(`${origin}/wgsl-compile`);
  const report = await page.evaluate(async (modules) => {
    const adapter = await navigator.gpu?.requestAdapter()
      ?? await navigator.gpu?.requestAdapter({ forceFallbackAdapter: true });
    if (!adapter) return { adapter: null, errors: [] };
    const device = await adapter.requestDevice();
    const errors = [];
    for (const [name, code] of modules) {
      const info = await device.createShaderModule({ code }).getCompilationInfo();
      for (const m of info.messages) {
        if (m.type === 'error') errors.push(`${name}:${m.lineNum}:${m.linePos} ${m.message}`);
      }
    }
    const { vendor, architecture, description } = adapter.info ?? {};
    return { adapter: `${vendor} ${architecture} ${description}`.trim(), fallback: adapter.isFallbackAdapter, errors };
  }, sources);
  if (!report.adapter) {
    console.log('INCONCLUSIVE: Chromium offered no WebGPU adapter, not even a software one');
    process.exitCode = 2;
  } else {
    console.log(`Tint compiled ${sources.length} modules on "${report.adapter}": ${report.errors.length} errors`);
    for (const error of report.errors) console.error(error);
    if (report.errors.length) process.exitCode = 1;
  }
} finally {
  await browser.close();
}
