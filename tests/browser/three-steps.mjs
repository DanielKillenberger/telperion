import { pathToFileURL } from 'node:url';

/* A TREE'S STEPS OF DETAIL, IN PICTURES
 *
 * What the core's own test cannot say of `buildThreeSteps`: that Three.js
 * draws each step as high, as wide, as dense and as bright as the tree it
 * stands for, seen from as near as a game draws it, a group six pixels
 * wide. The bar is the host's of 23 Dec 2026. Young trees, so a software
 * renderer draws them needle by needle in a minute; the grown ones are
 * measured on a graphics card with the same page
 * (`node tests/browser/three-steps.mjs` with STEPS_TREES and STEPS_ARGS). */
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ? pathToFileURL(process.env.PLAYWRIGHT_MODULE).href : 'playwright');
/* What the trees below may miss the bar by, and no others (host, 24 Dec 2026).
 * One of their groups is a large part of so small a crown: the shade its leaves
 * throw on each other, which the one piece in their place cannot, is a larger
 * share of the tree's light, and a top of one shoot moves by a pixel more. */
const YOUNG = { top: 3, light: 0.2 }, BAR = { top: 2, light: 0.1 };
const bar = process.env.STEPS_TREES ? BAR : YOUNG;
const url = process.env.BROWSER_URL ?? 'http://127.0.0.1:5184';
const trees = JSON.parse(process.env.STEPS_TREES ?? JSON.stringify([
  { presetId: 'norway-spruce', age: 9, seed: 2, fine: 16 },
  { presetId: 'yoshino-cherry', age: 8, fine: 8 },
  { presetId: 'silver-birch', age: 8, fine: 8 },
  { presetId: 'oregon-white-oak', age: 12, bare: true, fine: 8 },
]));
const args = process.env.STEPS_ARGS?.split(' ') ?? ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'];
const percent = share => `${(100 * share).toFixed(1)} %`;

/** What a step misses the bar by, in words. A bare tree is held to its shape
 * alone: its twigs are a fraction of a pixel wide in every step. */
function faults(tree, bare, s) {
  const held = [
    [s.top <= Math.max(bar.top, 0.015 * s.height), `its top is ${s.top} of ${s.height} pixels off`],
    [s.outline <= Math.max(2, 0.025 * s.height), `its outline is ${s.outline.toFixed(1)} of ${s.height} pixels off`],
    [s.cover >= 0.95 && s.cover <= 1.05, `it covers ${percent(s.cover)} of what the tree does`],
    [s.least >= 0.9, `from one side it covers ${percent(s.least)}`],
    ...(bare ? [] : s.light).map((l, k) => [Math.abs(l - 1) <= bar.light, `${k ? 'against' : 'with'} the sun it is ${percent(l)} as bright`]),
  ];
  return held.filter(([ok]) => !ok).map(([, why]) => `${tree}, groups of ${s.error} m: ${why}`);
}

const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_EXECUTABLE, headless: true, args: ['--no-sandbox', ...args] });
try {
  const page = await browser.newPage(), said = [];
  page.setDefaultTimeout(600000);
  page.on('console', m => { if (/THREE\.|shader|GLSL/i.test(m.text())) said.push(m.text()); });
  page.on('pageerror', error => said.push(String(error)));
  await page.route(url + '/', r => r.fulfill({ contentType: 'text/html', body: '<!doctype html><html><body></body></html>' }));
  await page.goto(url + '/');
  for (const tree of trees) {
    const start = performance.now();
    const r = await page.evaluate(async t => (await import('/tests/browser/three-steps.page.mjs')).measure(t), tree);
    const name = `${r.presetId} at ${r.age}${r.bare ? ', bare' : ''}`;
    console.log(`${name}, on ${r.adapter}, ${((performance.now() - start) / 1000).toFixed(0)} s`);
    if (!r.report.length) said.push(`${name} has no step`);
    for (const s of r.report) {
      console.log(`  ${s.error} m from ${s.away.toFixed(0)} m, ${s.crown} + ${s.wood} triangles: cover ${percent(s.cover)}, least ${percent(s.least)}, top ${s.top} and outline ${s.outline.toFixed(1)} of ${s.height} px, light ${s.light.map(percent).join(' and ')} (the tree in the same pixels ${s.full.map(percent).join(' and ')})`);
      said.push(...faults(name, r.bare, s));
    }
  }
  if (said.length) throw Error(said.join('\n'));
} finally { await browser.close(); }
