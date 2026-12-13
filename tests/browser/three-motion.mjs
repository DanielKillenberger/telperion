import { mkdir, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';

/* THE MOVING THREE.JS TREE, IN A BROWSER
 *
 * What no Node test can say of packages/three: that the bend written into
 * Three.js's stock shaders compiles, that the GPU puts each wood vertex and
 * each leaf where `deformPoint` puts it, and that a drawn tree and its
 * shadow move in wind and return to the still tree's frame in calm air.
 * WebGL 2 on any adapter is enough, so this runs in a plain headless
 * Chromium on its software renderer; with no WebGL 2 at all the run is
 * inconclusive and fails. The page half is three-motion.page.mjs. */
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ? pathToFileURL(process.env.PLAYWRIGHT_MODULE).href : 'playwright');
const url = process.env.BROWSER_URL ?? 'http://127.0.0.1:5184';
const out = process.env.BROWSER_EVIDENCE ?? '.flow/tmp/three-motion';
// A gust carries this oak's wood 1.4 m. The software renderer's 32-bit
// sines and cosines land within 0.12 mm of the CPU, and leave a rotated
// length off by 4 parts in 10,000 (both measured on SwiftShader); a fault
// in the bend is centimetres.
const TOLERANCE_M = 1e-3, TOLERANCE_LENGTH = 2e-3;
await mkdir(out, { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM_EXECUTABLE, headless: true,
  args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
try {
  const page = await browser.newPage({ viewport: { width: 800, height: 420 }, deviceScaleFactor: 1 });
  page.setDefaultTimeout(300000);
  const said = [];
  // Three.js reports a shader it could not compile or link on the console.
  page.on('console', message => { if (/THREE\.|shader|GLSL/i.test(message.text())) said.push(message.text()); });
  page.on('pageerror', error => said.push(String(error)));
  await page.route(url + '/', r => r.fulfill({ contentType: 'text/html', body: '<!doctype html><html><body style="margin:0;display:flex"></body></html>' }));
  await page.goto(url + '/');
  const result = await page.evaluate(async () => (await import('/tests/browser/three-motion.page.mjs')).run());
  if (!result) throw Error('inconclusive: this browser gave no WebGL 2 context, so nothing was drawn or measured');
  await page.screenshot({ path: out + '/frame.png' });
  await writeFile(out + '/three-motion.json', JSON.stringify({ ...result, console: said }, null, 2));
  console.log(result);
  const { drawn: d, gpu: g } = result;
  const faults = [
    [d.errors.length || said.length, `the shaders did not compile cleanly: ${[...d.errors, ...said].join(' | ')}`],
    [!(d.treePixels > 1000), 'the still tree drew nothing'],
    [d.stillVsRest !== 0, `a moving tree at rest differs from the still tree in ${d.stillVsRest} pixels`],
    [!d.moving || !(d.windVsRest > 100), `wind moved ${d.windVsRest} pixels of the drawn tree`],
    [!(d.shadowVsEmpty > 100) || !(d.shadowWindVsRest > 20), `the shadow covers ${d.shadowVsEmpty} pixels and wind moved ${d.shadowWindVsRest} of them`],
    [!d.calmed || d.calmVsRest !== 0, `calm air left ${d.calmVsRest} pixels off the rest frame`],
    [!(g.woodMoved > 0.01), `the gust moved the wood ${g.woodMoved} m at most`],
    [!(g.woodError < TOLERANCE_M), `the GPU puts a wood vertex ${g.woodError} m from deformPoint`],
    [!(g.seatError < TOLERANCE_M), `the GPU puts a leaf's seat ${g.seatError} m from deformPoint`],
    [!(g.rigidError < TOLERANCE_M && g.turnError < TOLERANCE_LENGTH && g.normalError < TOLERANCE_LENGTH), `a leaf or a normal is stretched: ${g.rigidError} m, ${g.turnError}, ${g.normalError}`],
  ].filter(([failed]) => failed).map(([, message]) => message);
  if (faults.length) throw Error(faults.join('\n'));
  console.log(`three motion on ${result.renderer}: ${g.vertices} wood vertices within ${g.woodError.toExponential(1)} m and ${g.leaves} leaves within ${g.seatError.toExponential(1)} m of deformPoint; wind moved ${d.windVsRest} drawn pixels and ${d.shadowWindVsRest} shadow pixels; at rest the frame is the still tree's.`);
} finally { await browser.close(); }
