// Use the public instructions in an empty project. Only the package source
// changes, so a version that isn't on npm yet gets the same test.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright';
import { examples, figures, installation, links } from './readme.mjs';

const cwd = mkdtempSync(join(tmpdir(), 'readme-'));
try {
  const [{ filename, files }] = JSON.parse(execFileSync('npm', ['pack', '--ignore-scripts', '--json', '--pack-destination', cwd]));
  assert(!files.some(f => f.path.startsWith('docs/readme/')), 'Pictures must stay out of npm');
  const read = file => readFileSync(join(cwd, file), 'utf8');
  const source = readFileSync('README.md', 'utf8');
  const { install, config, page, forest, cut } = examples(source);
  installation(install);
  for (const line of install.split('\n')) {
    const [npm, ...args] = line.split(' ');
    execFileSync(npm, args.map(arg => arg === 'telperion' ? './' + filename : arg), { cwd });
  }
  const text = read('node_modules/telperion/README.md');
  assert.equal(text, source);
  const module = file => import(pathToFileURL(join(cwd, 'node_modules', file)));
  figures(text, (await module('telperion/dist/presets.js')).PRESETS.length);
  await links(text, JSON.parse(readFileSync('docs/readme/gallery.json')));

  // The same dev server as npx vite, with its own port and no hot reload.
  const { createServer } = await module('vite/dist/node/index.js');
  writeFileSync(join(cwd, 'vite.config.mjs'), config);
  for (const [name, code, proof] of [
    ['index', '', 'window.leaves = output.foliage.leaves.length / 3'],
    ['forest', forest, 'await forest.ready'],
    ['cut', cut, 'if (!pieces.length) throw Error("Cut missed the oak")'],
  ]) {
    const html = page.replace('</script>', () => `\n${code}\n${proof};\nwindow.done = true;\n</script>`);
    writeFileSync(join(cwd, name + '.html'), html);
  }
  const server = await createServer({ root: cwd, server: { port: 0, hmr: false } });
  try {
    await server.listen();
    const browser = await chromium.launch({ args: ['--disable-gpu', '--disable-vulkan', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
    try {
      const url = server.resolvedUrls.local[0];
      const leaves = await draw(browser, url, 'oak');
      assert.equal(/\b([\d,]+) leaves/.exec(text)?.[1], leaves.toLocaleString('en-US'), 'Wrong leaf count on the README oak');
      await draw(browser, url + 'forest.html', 'forest');
      await draw(browser, url + 'cut.html', 'cut');
    } finally { await browser.close(); }
  } finally { await server.close(); }
} finally { rmSync(cwd, { recursive: true, force: true }); }

async function draw(browser, url, name) {
  const tab = await browser.newPage({ viewport: { width: 320, height: 200 } });
  const errors = [];
  tab.on('pageerror', e => errors.push(e.message));
  tab.on('console', m => { if (m.type() === 'error') errors.push(m.text()); });
  tab.on('response', r => { if (r.status() >= 400) errors.push(`${r.url()} ${r.status()}`); });
  try {
    await tab.goto(url);
    await tab.waitForFunction(() => window.done, null, { timeout: 30000 });
    await checkCanvas(tab, name);
    await tab.setViewportSize({ width: 200, height: 320 });
    await tab.waitForFunction(() => {
      const canvas = document.querySelector('canvas');
      return canvas.width === innerWidth && canvas.height === innerHeight;
    }, null, { timeout: 3000 });
    await checkCanvas(tab, name);
    console.log(`README: drew the ${name}`);
    return await tab.evaluate(() => window.leaves);
  } finally {
    await tab.close();
    assert.deepEqual(errors, [], name + ': ' + errors.join('\n'));
  }
}

async function checkCanvas(tab, name) {
  const png = await tab.locator('canvas').screenshot();
  const colours = await tab.evaluate(async data => {
    const frame = new Image();
    frame.src = 'data:image/png;base64,' + data;
    await frame.decode();
    const ctx = document.createElement('canvas').getContext('2d');
    ctx.drawImage(frame, 0, 0, 100, 100);
    return new Set(new Uint32Array(ctx.getImageData(0, 0, 100, 100).data.buffer)).size;
  }, png.toString('base64'));
  assert(colours > 16, name + ' drew a blank canvas');
}
