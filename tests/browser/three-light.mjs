import { mkdir, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';

/* THE LIGHT IN THE CROWN, IN A BROWSER
 *
 * What no Node test can say of packages/three/light.ts: that the shared
 * maths compiles inside Three.js's stock shader beside every kind of light,
 * fog and shadow, and that a tree merged into one mesh is lit as the tree
 * it was merged from, and that the tree keeps its colour far away, also with
 * fewer and larger leaves and with no maps at all, and that the maps of the
 * bark and the leaves are baked and drawn, and that leaves and petals vary as
 * the family's own rule says, and that a white petal stays white in the shade. WebGL 2 on any adapter is enough, as for
 * three-motion.mjs. The page half is three-light.page.mjs. */
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ? pathToFileURL(process.env.PLAYWRIGHT_MODULE).href : 'playwright');
const url = process.env.BROWSER_URL ?? 'http://127.0.0.1:5184';
const out = process.env.BROWSER_EVIDENCE ?? '.flow/tmp/three-light';
await mkdir(out, { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM_EXECUTABLE, headless: true,
  args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
try {
  const page = await browser.newPage({ viewport: { width: 1560, height: 400 }, deviceScaleFactor: 1 });
  page.setDefaultTimeout(300000);
  const said = [];
  page.on('console', message => { if (/THREE\.|shader|GLSL/i.test(message.text())) said.push(message.text()); });
  page.on('pageerror', error => said.push(String(error)));
  await page.route(url + '/', r => r.fulfill({ contentType: 'text/html', body: '<!doctype html><html><body style="margin:0;display:flex"></body></html>' }));
  await page.goto(url + '/');
  const result = await page.evaluate(async () => (await import('/tests/browser/three-light.page.mjs')).run());
  if (!result) throw Error('inconclusive: this browser gave no WebGL 2 context, so nothing was drawn or measured');
  await page.screenshot({ path: out + '/frame.png' });
  await writeFile(out + '/three-light.json', JSON.stringify({ ...result, console: said }, null, 2));
  console.log(JSON.stringify(result));
  // A leaf up close mirrors a little less of a blue sky than its far, plain
  // one, 0.0047 of linear blue in 0.055. Before 0.188 Three.js mirrored an
  // environment but no sky or level light, so this stage could not show it:
  // with its sky given as an environment 0.187 is 8.1% apart, 0.188 8.5%.
  const near = result.revision < 188 ? 0.08 : 0.1;
  // The hundredth more on 0.188 is Three.js's own mirroring of the sky, not the
  // tree: of eight oaks by seed, 1.1 to 2.1% apart on 0.187, each is 0.8 to 1.0
  // more on 0.188 and none past 3.2%. 0.187 keeps its 3%.
  const bare = result.revision < 188 ? 0.03 : 0.04;
  const faults = [
    [result.errors.length || said.length, `the shaders did not compile cleanly: ${[...result.errors, ...said].join(' | ')}`],
    [!(result.crown.covered > 1000), 'the tree drew nothing'],
    [!(result.crown.mean > 5), `the crown's light changes the tree by ${result.crown.mean} of 255`],
    [!(result.merged.mean < 1), `the merged tree is ${result.merged.mean} of 255 off the tree it was merged from`],
    [!(result.close.mean > 1), `the bark's and the leaves' maps change the tree by ${result.close.mean} of 255`],
    // The tree without maps is seen from as far as the one with them.
    ...[['near', 'far', near], ['near', 'step', near], ['far', 'bare', bare]].map(([one, other, most]) => [!result.colours[other].every((c, i) => Math.abs(c / result.colours[one][i] - 1) < most),
      `the tree's mean colour at the ${one} and the ${other} view: ${result.colours[one]} and ${result.colours[other]}`]),
    [!(result.pigments < 0.002), `a varied leaf or petal is ${result.pigments} off the family's own rule`],
    [!(Math.max(...result.shaded.petal) - Math.min(...result.shaded.petal) < 0.002), `a white petal in grey shade returns ${result.shaded.petal}`],
    [!(result.shaded.leaf[1] > result.shaded.leaf[2] + 0.01), `a leaf in grey shade returns no green: ${result.shaded.leaf}`],
  ].filter(([failed]) => failed).map(([, message]) => message);
  if (faults.length) throw Error(faults.join('\n'));
} finally { await browser.close(); }
