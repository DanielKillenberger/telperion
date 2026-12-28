import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';
import { alone, complains, keeper, seedsOf, unsound } from '../../scripts/steps-kept.mjs';

/* A TREE'S STEPS OF DETAIL, IN PICTURES
 *
 * What the core's own test cannot say of `buildThreeSteps`: that Three.js
 * draws each step as high, as wide, as dense and as bright as the tree it
 * stands for, seen from as near as a game draws it, a group six pixels
 * wide. The bar is the host's of 23 Dec 2026. A pull request draws two small
 * trees, a conifer and a broadleaf, in the steps seen from near. Before a
 * release a bare oak is drawn too, `STEPS_TREES=winter`, and the grown trees
 * are measured on a graphics card, by the same page, with each renderer,
 * `webgl` and `webgpu`, all seven in a run or the species named:
 * `STEPS_TREES="webgl silver-birch" npm run test:three -- three-steps`.
 * Each of them is ten trees, read one after another and kept for the commit, so
 * a run goes on where one stopped, and reads only some of them with
 * `STEPS_SEEDS=0-3` (docs/gpu-tests.md). */
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ? pathToFileURL(process.env.PLAYWRIGHT_MODULE).href : 'playwright');
/* What a step may miss of the tree: pixels at its top, and a share of its light. */
const BAR = { top: 2, outline: 2, cover: [0.95, 1.05], least: 0.9, above: [0.95, 1.05], with: [0.9, 1.1], against: [0.9, 1.1], overhead: [0.9, 1.1] };
const LIGHT = [['with', 'with the sun'], ['against', 'against the sun'], ['overhead', 'from above']];
/* The steps that may miss it, by name, and how far each (host, 25 Dec 2026).
 * A top of one shoot moves by a pixel more in so small a crown. */
const YOUNG = { top: 3 };
const PAST = { 'silver-birch at 8': YOUNG, 'norway-spruce at 9': YOUNG, 'oregon-white-oak at 12, bare': YOUNG,
  // Its topmost twigs are thinner than a pixel, and master is as far off (25 Dec 2026).
  'oregon-white-oak at 12, bare, groups of 0.57 m': { top: 4 },
  // Its shoots hang loose, and the tree itself strays by more than that when it
  // turns by 0.01 radian (28 Dec 2026): 2.3 here.
  'silver-birch at 8, groups of 0.40 m': { ...YOUNG, outline: 2.5 },
  // Known limits, each with what it was measured at for 0.6.1 (26 Dec 2026).
  // Every needle of it is drawn, and seeds 44, 45 and 46 are 0.829, 0.869 and 0.872 on a card, 0.801, 0.828 and
  // 0.840 in software. The owner's word, 28 Dec 2026: "Yes, allow it until the cure is built". The cure,
  // `a-step-s-needles-are-as-bright-as-the-tree-s-from-both`, first puts them back, 0.85 to 0.89 and 0.82 to 0.87.
  'norway-spruce at 9, groups of 0.28 m': { ...YOUNG, against: [0.85, 1.1] },
  'norway-spruce at 9, groups of 0.28 m, software': { against: [0.82, 1.1] },
  // On a card two of ten trees fall below 0.90 here, four before the trees of
  // 27 Dec 2026, and 0.94 on average, 0.91 before. This seed is one of the two, 0.885 in software.
  'norway-spruce at 9, groups of 0.40 m': { ...YOUNG, against: [0.88, 1.1] },
  'scots-pine at 40, groups of 0.28 m': { with: [0.86, 1.1] },
  'scots-pine at 40, webgpu, groups of 0.28 m': { with: [0.89, 1.1] },
  'scots-pine at 40, groups of 0.20 m': { with: [0.89, 1.1] },
  'oregon-white-oak at 40, groups of 1.13 m': { with: [0.9, 1.12] },
  'oregon-white-oak at 40, webgpu, groups of 1.13 m': { with: [0.9, 1.13] },
  // The spruce's on the fuller one of 27 Dec 2026: with the sun behind the
  // camera a step's needles are too bright, which the spec
  // a-step-s-needles-are-as-bright-as-the-tree-s-from-both takes away again.
  'norway-spruce at 25, groups of 0.10 m': { with: [0.9, 1.11] },
  'norway-spruce at 25, groups of 0.07 m': { with: [0.9, 1.13] },
  'norway-spruce at 25, webgpu, groups of 0.07 m': { with: [0.9, 1.11] },
  'norway-spruce at 40, groups of 1.60 m': { with: [0.9, 1.11] },
  'norway-spruce at 40, groups of 0.07 m': { with: [0.9, 1.13] },
  'norway-spruce at 40, webgpu, groups of 0.07 m': { with: [0.9, 1.12] },
  // The steps wider than an eighth of the tree, with either renderer: a hundred
  // triangles or a few hundred, as measured on 26 Dec 2026. Beside a bound that
  // ten trees set: the mean of the ten in the step furthest off, and the worst
  // mean of any three of them where the bound leaves room for it.
  'oregon-white-oak at 12, bare, far': { least: 0.79, above: [0.55, 1.05] }, // From one side 0.87, any three 0.79.
  // They cover 0.96 and 0.97, any three 0.91 and 0.936 (27 Dec 2026).
  'oregon-white-oak at 12, bare, groups of 1.60 m': { cover: [0.91, 1.05] },
  'oregon-white-oak at 12, bare, groups of 1.13 m': { cover: [0.93, 1.05] },
  'norway-spruce at 25, far': { with: [0.9, 1.16], against: [0.89, 1.1], overhead: [0.87, 1.1] }, // With the sun 1.154 at 3.20 m, a tree 21 pixels tall; the needles spec named above takes it back.
  'norway-spruce at 40, far': { above: [0.94, 1.05], with: [0.9, 1.18], against: [0.89, 1.1], overhead: [0.86, 1.1] }, // With the sun 1.18.
  'scots-pine at 40, far': { least: 0.86, above: [0.93, 1.05], with: [0.9, 1.14], against: [0.83, 1.1] },
  'oregon-white-oak at 40, far': { above: [0.95, 1.07], with: [0.9, 1.13] }, // With the sun 1.12.
  // From above it covers 0.94, and is 1.05 as bright, any three 1.10.
  'silver-birch at 40, far': { least: 0.86, above: [0.93, 1.05], with: [0.9, 1.12], against: [0.9, 1.16], overhead: [0.9, 1.11] },
  'yoshino-cherry at 40, far': { overhead: [0.9, 1.21] }, // 1.14, any three 1.20.
  // Against the sun it is 0.86 as bright, any three 0.80 (27 Dec 2026); 0.75 before
  // its steps went by the leaf's outline. The cause is the share of the sun let through a group, worked out as if
  // its leaves were strewn evenly: 0.50 here where 0.7 to 0.8 would be right. Without it the step is 1.12 to 1.18
  // (`a-step-s-needles-are-as-bright-as-the-tree-s-from-both`).
  'japanese-maple at 40, far': { against: [0.79, 1.1], overhead: [0.86, 1.1] },
  'japanese-maple at 40, groups of 1.60 m': { above: [0.93, 1.05] }, // From above it covers 0.94.
  // A graphics card cuts too much off its leaves under WebGPU, master's steps too: 75, 80 and 91 % from one
  // side at 4, 8 and 15 pixels a metre where these cover 89, 92 and 98. The software renderer does not
  // (27 Dec 2026, `a-cut-leaf-keeps-its-size-under-webgpu`).
  'japanese-maple at 40, webgpu, groups of 2.26 m': { cover: [0.84, 1.05], least: 0.79, against: [0.7, 1.1] },
  'japanese-maple at 40, webgpu, groups of 1.60 m': { cover: [0.88, 1.05], least: 0.83, above: [0.91, 1.05], against: [0.73, 1.1] },
  'japanese-maple at 40, webgpu, groups of 1.13 m': { cover: [0.89, 1.05], least: 0.85 },
  'japanese-maple at 40, webgpu, groups of 0.80 m': { cover: [0.91, 1.05], least: 0.88, against: [0.78, 1.1] },
  'japanese-maple at 40, webgpu, groups of 0.57 m': { cover: [0.93, 1.05], against: [0.87, 1.1] },
  'japanese-maple at 40, webgpu, groups of 0.40 m': { outline: 2.5 },
  'japanese-maple at 40, groups of 0.80 m': { against: [0.86, 1.1] }, // Not a far one in a seed of ten: 0.87.
};
const url = process.env.BROWSER_URL ?? 'http://127.0.0.1:5184';
/** A needle is a few millimetres wide: only a sharper picture reads its light right. */
/* In every step a forest asks for, down to groups of 7 cm. `STEPS_TREES` names
 * the renderer, and after it the trees where they are not all seven, one age of
 * a species as `norway-spruce@40`. */
const [api, ...only] = (process.env.STEPS_TREES ?? '').split(' '), grown = ['webgl', 'webgpu'].includes(api);
const GROWN = [['norway-spruce', 25, 480], ['norway-spruce', 40, 480], ['scots-pine', 40, 480], ['oregon-white-oak', 40, 240], ['silver-birch', 40, 480], ['yoshino-cherry', 40, 480], ['japanese-maple', 40, 240]]
  .filter(([presetId, age]) => !only.length || only.includes(presetId) || only.includes(`${presetId}@${age}`)).map(([presetId, age, dense]) => ({ presetId, age, dense, api, finest: 0.07, tile: 4096 }));
for (const name of grown ? only : []) if (!GROWN.some(tree => name === tree.presetId || name === `${tree.presetId}@${tree.age}`)) throw Error(`${name} is none of the grown trees`);
const ON_CARD = '--headless=new --ignore-gpu-blocklist --enable-features=Vulkan --use-angle=vulkan --disable-vulkan-surface --enable-unsafe-webgpu';
// The shipped seed: three bare oaks in ten have a topmost twig that a step draws
// four pixels off, seven before the trees of 27 Dec 2026, and the next seed is
// one of them.
const WINTER = [{ presetId: 'oregon-white-oak', age: 12, bare: true }];
const SMALL = [
  // The step that shows best what was wrong on 25 Dec 2026, a spruce drawn too
  // dark: 81 % on b991dd371 and 94 % now. A younger tree does not show it. From
  // one side, since the whole tree takes long to draw; the core's own test and
  // the birch hold the shape from eight. One tree from one side strays by 0.03,
  // so it is the mean of three (28 Dec 2026).
  { presetId: 'norway-spruce', age: 9, seed: 2, dense: 480, near: 0.28, sides: 1, suns: [-1], lit: 1, seeds: 3 },
  // The shader language of WebGPURenderer, drawn on its WebGL backend.
  { presetId: 'silver-birch', age: 8, near: true, api: 'nodes' },
];
// A pull request's two, or the one named: the spruce takes as long as all else does.
const named = SMALL.filter(tree => tree.presetId === api);
const trees = grown ? GROWN : api === 'winter' ? WINTER : named.length ? named : api ? JSON.parse(process.env.STEPS_TREES) : SMALL;
const args = (process.env.STEPS_ARGS ?? (grown ? ON_CARD : undefined))?.split(' ') ?? ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'];
const within = (share, [low, high]) => share >= low && share <= high;
const mean = values => values.reduce((sum, v) => sum + v, 0) / values.length;
/** Some hundred triangles show one tree more and its neighbour less, by
 * chance: a far step is held to its bar by the mean of a few trees of fixed
 * seeds, none of them off by more than three times as much. Ten on the card,
 * for every step down to 0.4 m; three in software, where each takes a minute.
 * A far step that fewer than half of them have has no mean to speak of. */
const SEEDS = grown ? 10 : 3;
const held = (shares, bar, few) => (few || within(mean(shares), bar)) && shares.every(share => within(share, bar.map(v => 3 * v - 2)));
const SOFTWARE = /swiftshader|llvmpipe/i;
const percent = share => `${(100 * share).toFixed(1)} %`;

/** What a step misses the bar by, in words. A bare tree is held to its shape
 * alone: its twigs are a fraction of a pixel wide in every step. */
function faults(tree, { bare, suns, adapter }, s) {
  const step = `${tree}, groups of ${s.error.toFixed(2)} m`, names = [tree, ...s.far ? [`${tree.replace(', webgpu', '')}, far`] : [], step, ...SOFTWARE.test(adapter) ? [`${step}, software`] : []];
  const bar = names.reduce((held, name) => ({ ...held, ...PAST[name] }), BAR);
  const all = read => s.trees.map(read), few = s.far && s.trees.length < SEEDS / 2, said = read => all(read).map(percent).join(', ');
  const checks = [
    // Both of the first tree alone; the others' were not measured, and are 0.
    [s.top <= Math.max(bar.top, 0.015 * s.height), `its top is ${s.top} of ${s.height} pixels off`],
    [s.outline <= Math.max(bar.outline, 0.025 * s.height), `its outline is ${s.outline.toFixed(1)} of ${s.height} pixels off`],
    [held(all(t => t.cover), bar.cover, few), `it covers ${said(t => t.cover)} of what the tree does`],
    [held(all(t => t.least), [bar.least, 9], few), `from one side it covers ${said(t => t.least)}`],
    [!s.far || held(all(t => t.above), bar.above, few), `from above it covers ${said(t => t.above)}`],
    ...(bare ? [] : s.light).map((_, k) => [LIGHT[suns?.[k] === -1 ? 1 : k], k]).map(([[at, from], k]) => [held(all(t => t.light[k]), bar[at], few), `${from} it is ${said(t => t.light[k])} as bright`]),
  ];
  return checks.filter(([ok]) => !ok).map(([, why]) => `${step}: ${why}`);
}

/* WHAT IS READ */
const PAGE = '/tests/browser/three-steps.page.mjs';
const nameOf = tree => `${tree.presetId} at ${tree.age}${tree.bare ? ', bare' : ''}${tree.api === 'webgpu' ? ', webgpu' : ''}`;
const heard = [];
let browser, page;

/** The page's reading of one tree; the browser starts with the first. */
async function measure(tree) {
  if (!page) {
    browser = await chromium.launch({ executablePath: process.env.CHROMIUM_EXECUTABLE, headless: true, args: ['--no-sandbox', ...args] });
    page = await browser.newPage();
    page.setDefaultTimeout(600000);
    page.on('console', m => { if (complains(m.text())) heard.push(m.text()); });
    page.on('pageerror', error => heard.push(String(error)));
    await page.route(url + '/', r => r.fulfill({ contentType: 'text/html', body: '<!doctype html><html><body></body></html>' }));
    await page.goto(url + '/');
  }
  return page.evaluate(async ([module, t]) => (await import(module)).measure(t), [PAGE, tree]);
}

const asked = seedsOf(grown ? process.env.STEPS_SEEDS : undefined, SEEDS), kept = keeper(process.env.STEPS_COMMIT ?? '');
if (grown && !process.env.STEPS_COMMIT) {
  const why = 'no tree is kept: a file differs from the commit, or this run did not build and serve the checkout itself on the installed three';
  if (asked.length < SEEDS) throw Error(`${why}, so some of the trees are of no use`);
  console.log(why);
}
/** The card and its driver, which a kept reading is from. */
function card() {
  try { return execFileSync('nvidia-smi', ['--query-gpu=name,driver_version', '--format=csv,noheader'], { encoding: 'utf8' }).trim(); } catch { return ''; }
}

/** Tree `k` of a grown species: the kept reading, else a new one if it is asked
 * for, with the card held for it alone. An unsound one ends the run and is not kept. */
async function readGrown(tree, k, settings) {
  const under = { tree: settings, args, chromium: process.env.CHROMIUM_EXECUTABLE ?? '', card: card() }, found = kept.find(under);
  if (found || !asked.includes(k)) return found;
  let reading, start;
  await alone(process.env.CARD_LOCK, async () => {
    start = performance.now();
    try { reading = await measure(settings); } catch (error) { heard.push(String(error)); }
  });
  const why = unsound(reading, heard);
  if (why) throw Error(`inconclusive: ${nameOf(tree)}, tree ${k}, is not kept: ${why}. Run this again: it goes on from there.`);
  const held = kept.keep(under, reading);
  if (!held && process.env.STEPS_COMMIT) throw Error(`inconclusive: ${nameOf(tree)}, tree ${k}, is not kept: the checkout changed since the run started. Commit first and leave its files alone.`);
  console.log(`${nameOf(tree)}, tree ${k}, ${((performance.now() - start) / 1000).toFixed(0)} s${held ? ', kept' : ''}`);
  return reading;
}

/** The readings of a tree and its fellows of fixed seeds. */
async function readAll(tree) {
  const readings = [];
  for (let k = 0; k < (tree.near ? tree.seeds ?? 1 : SEEDS); k++) {
    const settings = { ...tree, ...k && { seed: (tree.seed ?? 0) + k, ...!tree.near && { chance: grown ? 0.4 : Infinity } } };
    readings.push(grown ? await readGrown(tree, k, settings) : await measure(settings));
  }
  return readings;
}

/** Says each step's figures, and gives what they miss. */
function judge(tree, readings) {
  const [r] = readings, name = nameOf({ ...tree, presetId: r.presetId, age: r.age }), missed = r.report.length ? [] : [`${name} has no step`];
  // Every step that any of the trees has, each with all that have it.
  const steps = new Map();
  for (const s of readings.flatMap(r => r.report)) steps.set(`${s.error} ${s.far}`, [...steps.get(`${s.error} ${s.far}`) ?? [], s]);
  for (const [s, ...more] of steps.values()) {
    s.trees = [s, ...more];
    console.log(`  ${s.error} m from ${s.away.toFixed(0)} m, ${s.crown} + ${s.wood} triangles: cover ${percent(s.cover)}, least ${percent(s.least)}${s.above ? `, above ${percent(s.above)}` : ''}, ${r.report.includes(s) ? `top ${s.top} and outline ${s.outline.toFixed(1)} of ${s.height} px` : 'not in the first tree'}, light ${s.light.map(percent).join(' and ')}${s.full.length ? ` (the tree in the same pixels ${s.full.map(percent).join(' and ')})` : ''}`);
    for (const t of more) console.log(`    another: cover ${percent(t.cover)}, least ${percent(t.least)}${t.above ? `, above ${percent(t.above)}` : ''}, light ${t.light.map(percent).join(' and ')}`);
    missed.push(...faults(name, { ...tree, adapter: r.adapter }, s));
  }
  return missed;
}

try {
  const missed = [];
  for (const tree of trees) {
    const start = performance.now(), readings = await readAll(tree), missing = readings.flatMap((r, k) => r ? [] : [k]);
    if (missing.length) {
      const still = `${nameOf(tree)} is not judged: tree ${missing.join(', ')} of 0 to ${SEEDS - 1} is not read yet`;
      if (!asked.length) missed.push(`inconclusive: ${still}`);
      console.log(still);
      continue;
    }
    const [r] = readings;
    console.log(`${nameOf({ ...tree, presetId: r.presetId, age: r.age })}, on ${r.adapter}, ${((performance.now() - start) / 1000).toFixed(0)} s`);
    missed.push(...judge(tree, readings));
  }
  missed.unshift(...heard);
  if (missed.length) throw Error(missed.join('\n'));
} finally { await browser?.close(); }
