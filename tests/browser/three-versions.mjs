import { mkdir, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { alone } from '../../scripts/steps-kept.mjs';

/* ONE TREE, BOTH RENDERERS, TWO VERSIONS OF THREE.JS
 *
 * The crown's light is written into Three.js's own shaders and lighting
 * model, whose inner names change between releases. This draws an oak and a
 * cherry with WebGLRenderer and WebGPURenderer, one under a sky and one under an environment,
 * and holds the two renderers together and, where BROWSER_LOWEST serves the
 * lowest version of three beside BROWSER_URL's newest, the two versions.
 * WebGPURenderer draws on WebGL 2 here, with the same node graph in GLSL;
 * THREE_GPU=1 asks for WebGPU itself and needs an adapter. The page half is
 * three-versions.page.mjs. */
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ? pathToFileURL(process.env.PLAYWRIGHT_MODULE).href : 'playwright');
const gpu = !!process.env.THREE_GPU, out = process.env.BROWSER_EVIDENCE ?? '.flow/tmp/three-versions';
const urls = [process.env.BROWSER_URL ?? 'http://127.0.0.1:5184', process.env.BROWSER_LOWEST].filter(Boolean);
// Of 255, over the tree's pixels. The renderers were measured at most 0.75
// apart. Two versions were 0.14 apart under an environment. Under a sky and a
// level light the oak was 2.5 and the cherry 4.2, since from 0.188 on Three.js
// mirrors those two in every material (an oak on its plain material moved by
// 11.2): with that one line taken out of 0.188's shader both were 0.
const RENDERERS = 1.5, VERSIONS = { environment: 0.5, sky: 5 };
await mkdir(out, { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM_EXECUTABLE, headless: true,
  args: gpu ? ['--use-angle=metal', '--enable-unsafe-webgpu'] : ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});

/** The mean of each channel over the tree's own pixels, and of the change to `other`. */
function measure(picture, ground, other = picture) {
  let covered = 0, off = 0;
  const colour = [0, 0, 0];
  for (let i = 0; i < picture.length; i += 4) {
    if (![0, 1, 2].some(c => Math.abs(picture[i + c] - ground[i + c]) > 2)) continue;
    covered++;
    for (let c = 0; c < 3; c++) { colour[c] += picture[i + c]; off += Math.abs(picture[i + c] - other[i + c]) / 3; }
  }
  return { covered, off: off / Math.max(covered, 1), colour: colour.map(sum => sum / Math.max(covered, 1)) };
}

try {
  const faults = [], drawn = [];
  for (const url of urls) {
    const page = await browser.newPage({ viewport: { width: 1560, height: 1560 }, deviceScaleFactor: 1 });
    page.setDefaultTimeout(300000);
    const said = [];
    page.on('console', message => { if (/THREE\.|shader|GLSL|WGSL/i.test(message.text()) && !/GPU stall/.test(message.text())) said.push(message.text()); });
    page.on('pageerror', error => said.push(String(error)));
    await page.route(url + '/', r => r.fulfill({ contentType: 'text/html', body: '<!doctype html><html><body style="margin:0;display:flex;flex-wrap:wrap"></body></html>' }));
    await page.goto(url + '/');
    const result = await alone(gpu ? process.env.CARD_LOCK : undefined, () => page.evaluate(async gpu => (await import('/tests/browser/three-versions.page.mjs')).run(gpu), gpu));
    if (!result) throw Error('inconclusive: this browser gave no WebGPU adapter, so nothing was drawn or measured');
    await page.screenshot({ path: `${out}/three-${result.revision}.png` });
    await page.close();
    drawn.push(result);
    const faulty = [...result.errors, ...said];
    if (faulty.length) faults.push(`three ${result.revision} did not draw cleanly: ${[...new Set(faulty)].join(' | ').slice(0, 2000)}`);
  }
  const [now, lowest] = drawn, table = [];
  for (const [renderer, parts] of Object.entries(now.pictures)) for (const [part, picture] of Object.entries(parts)) {
    const [kind, light] = part.split(', ');
    if (kind === 'no tree') continue;
    const ground = parts[`no tree, ${light}`], { covered, colour } = measure(picture, ground), was = lowest && measure(picture, ground, lowest.pictures[renderer][part]);
    const beside = measure(picture, ground, now.pictures.WebGLRenderer[part]);
    const crown = kind === 'crown' && measure(picture, ground, parts[`plain, ${light}`]).off, name = `three ${now.revision}, ${renderer}, ${part}`;
    if (!(covered > 5000)) faults.push(`${name}: the tree covers ${covered} pixels`);
    if (kind === 'crown' && !(crown > 5)) faults.push(`${name}: the crown's light changes the tree by ${crown} of 255`);
    if (!(beside.off < RENDERERS)) faults.push(`${name}: ${beside.off} of 255 off WebGLRenderer's`);
    if (was && kind !== 'plain' && !(was.off < VERSIONS[light])) faults.push(`${name}: ${was.off} of 255 off three ${lowest.revision}'s`);
    table.push({ renderer, part, covered, colour, versions: was?.off, renderers: beside.off });
  }
  console.table(table.map(row => ({ ...row, colour: row.colour.map(c => c.toFixed(1)).join(' ') })));
  await writeFile(`${out}/three-versions.json`, JSON.stringify({ versions: drawn.map(d => d.revision), table, faults }, null, 2));
  if (faults.length) throw Error(faults.join('\n'));
} finally { await browser.close(); }
