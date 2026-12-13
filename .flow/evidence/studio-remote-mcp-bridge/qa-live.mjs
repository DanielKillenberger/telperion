// Live proof of the hosted MCP relay against a real WebGPU Studio tab.
//   npx wrangler dev -c workers/mcp/wrangler.mcp.toml --port 8787 --ip 127.0.0.1
//   npm run dev -- --port 5189 --strictPort --host 127.0.0.1
//   STUDIO_URL=http://127.0.0.1:5189/ node .flow/evidence/studio-remote-mcp-bridge/qa-live.mjs
// Screenshots and returned viewport images go to raw/ beside this file.
// HOLD_RENDERER=1 holds the render Wasm and the adapter request pending, for a desk with no hardware
// WebGPU adapter: the UI, the socket and the tab's refusals are still proven,
// and every call that needs a finished build is expected to time out.
import { mkdir, writeFile } from 'node:fs/promises';
import { chromium } from 'playwright';

const HOLD = process.env.HOLD_RENDERER === '1';
const STUDIO = process.env.STUDIO_URL ?? 'http://127.0.0.1:5189/';
const RELAY = process.env.RELAY_URL ?? 'http://127.0.0.1:8787';
const OUT = new URL('raw/', import.meta.url);
await mkdir(OUT, { recursive: true });
const FLAGS = ['--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist',
  '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding'];

const rpc = async (name, args) => {
  const response = await fetch(RELAY + '/mcp', { method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name, arguments: args } }) });
  return (await response.json()).result;
};
const summary = result => ({
  isError: !!result.isError,
  state: result.isError ? result.content[0].text : JSON.parse(result.content[0].text),
  image: result.content.find(c => c.type === 'image'),
});

const browser = await chromium.launch({ headless: true, args: FLAGS });
const report = [];
const log = line => { report.push(line); console.log(line); };
try {
  for (const [label, width, height] of [['desktop', 1280, 900], ['phone', 390, 844]]) {
    const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 });
    await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: new URL(STUDIO).origin });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push('pageerror: ' + e.message));
    page.on('console', m => { if (m.type() === 'error') errors.push('console: ' + m.text()); });
    if (HOLD) {
      await page.route('**/telperion-render-*.wasm', () => new Promise(() => {}));
      // With no adapter at all Studio shows its WebGPU card; hold the request instead.
      await page.addInitScript(() => { if (navigator.gpu) navigator.gpu.requestAdapter = () => new Promise(() => {}); });
    }
    await page.goto(STUDIO, { waitUntil: 'domcontentloaded' });
    if (HOLD) await page.getByText('Starting renderer…').waitFor({ timeout: 30_000 });
    else {
      const ready = await Promise.race([
        page.getByText(/foliage/).first().waitFor({ timeout: 60_000 }).then(() => true),
        page.getByText(/WebGPU (couldn’t|needs)/).waitFor({ timeout: 60_000 }).then(() => false),
      ]);
      if (!ready) { log(`${label}: INCONCLUSIVE no WebGPU adapter`); continue; }
    }
    if (label === 'phone') await page.getByRole('button', { name: 'Show panel' }).click();
    await page.getByRole('button', { name: 'AI Fit', exact: true }).click();
    const fit = page.locator('section.fit');
    await page.screenshot({ path: new URL(`${label}-1-idle.png`, OUT).pathname });
    await fit.locator('details.fit-dev').scrollIntoViewIfNeeded();
    log(`${label}: developer section open by default = ${await fit.locator('details.fit-dev').evaluate(d => d.open)}`);
    await page.screenshot({ path: new URL(`${label}-2-developer-collapsed.png`, OUT).pathname });

    await page.getByRole('button', { name: 'Start live session' }).click();
    await page.getByText('Waiting for AI…').waitFor({ timeout: 15_000 });
    const code = await fit.locator('.fit-code strong').innerText();
    await page.getByLabel('Research notes for the AI (optional)').fill('Hedgerow beech, Fagus sylvatica. https://en.wikipedia.org/wiki/Fagus_sylvatica');
    await page.getByRole('button', { name: 'Copy prompt for Claude / ChatGPT' }).click();
    const copied = await page.evaluate(() => navigator.clipboard.readText());
    log(`${label}: code ${code}; prompt has code ${copied.includes(code)}, notes ${copied.includes('Hedgerow beech')}, url ${copied.includes('localhost:8787/mcp')}`);
    await fit.locator('.fit-card').first().scrollIntoViewIfNeeded();
    await page.screenshot({ path: new URL(`${label}-3-live-session.png`, OUT).pathname });

    if (HOLD) {
      const plain = summary(await rpc('telperion_get_tree', { session_code: code, include_screenshot: false }));
      log(`${label}: get_tree ${plain.state.species} age ${plain.state.age} seed ${plain.state.seed} step ${plain.state.step} view ${plain.state.view} notes ${!!plain.state.notes} timeline ${plain.state.timeline.length}`);
      const shot = summary(await rpc('telperion_get_tree', { session_code: code }));
      log(`${label}: get_tree with screenshot, renderer held: image ${shot.image ? 'yes' : 'no'}, screenshot "${shot.state.screenshot}"`);
      await page.getByText('Waiting for AI…').waitFor({ timeout: 5000 });
      await page.screenshot({ path: new URL(`${label}-4-after-inspect.png`, OUT).pathname });
      const unknown = summary(await rpc('telperion_patch_tree', { session_code: code, patch: { '/traits/form/nope': 1 }, note: 'x' }));
      log(`${label}: unknown path refused ${unknown.isError}: ${unknown.state}`);
      const uncited = summary(await rpc('telperion_patch_tree', { session_code: code, patch: { '/traits/wood/rhoDry': 600 }, note: 'x' }));
      log(`${label}: uncited wood refused ${uncited.isError}: ${uncited.state}`);
      const badView = summary(await rpc('telperion_set_view', { session_code: code, view: 'roots' }));
      log(`${label}: bad view refused ${badView.isError}: ${badView.state}`);
      if (label === 'desktop') {
        const started = Date.now();
        const valid = summary(await rpc('telperion_patch_tree', { session_code: code, patch: { '/traits/form/shootMaxM': 1.6 }, note: 'longer shoots' }));
        log(`${label}: valid patch with renderer held, after ${Math.round((Date.now() - started) / 1000)} s: ${valid.isError ? valid.state : 'step ' + valid.state.step}`);
        const second = summary(await rpc('telperion_patch_tree', { session_code: code, patch: { '/traits/form/shootMaxM': 1.2 }, note: 'again' }));
        log(`${label}: second patch while the first grows: ${second.isError ? second.state : 'step ' + second.state.step}`);
        await fit.locator('details').filter({ hasText: 'How to add the MCP URL' }).locator('summary').click();
        log(`${label}: Codex snippet: ${JSON.stringify(await fit.locator('pre').innerText())}`);
        await page.screenshot({ path: new URL(`${label}-5-connect-guide.png`, OUT).pathname });
      }
    } else {
      const tree = summary(await rpc('telperion_get_tree', { session_code: code }));
      log(`${label}: get_tree ${tree.state.species} age ${tree.state.age} step ${tree.state.step} height ${tree.state.metrics?.heightM} image ${tree.image?.mimeType} ${tree.image ? Buffer.from(tree.image.data, 'base64').length : 0} bytes`);
      if (tree.image) await writeFile(new URL(`${label}-mcp-before.webp`, OUT), Buffer.from(tree.image.data, 'base64'));
      const patched = summary(await rpc('telperion_patch_tree', { session_code: code,
        patch: { '/traits/form/shootMaxM': 1.6 }, note: 'longer shoots' }));
      log(`${label}: patch step ${patched.state.step} edited ${JSON.stringify(patched.state.edited)} image ${patched.image ? Buffer.from(patched.image.data, 'base64').length : 0} bytes`);
      if (patched.image) await writeFile(new URL(`${label}-mcp-after.webp`, OUT), Buffer.from(patched.image.data, 'base64'));
      const refused = summary(await rpc('telperion_patch_tree', { session_code: code, patch: { '/traits/wood/rhoDry': 600 }, note: 'x' }));
      log(`${label}: uncited wood refused ${refused.isError}: ${String(refused.state).slice(0, 90)}`);
      await page.getByText(`Applied Step ${patched.state.step}`).waitFor({ timeout: 5000 });
      await page.screenshot({ path: new URL(`${label}-4-applied.png`, OUT).pathname });
      const viewed = summary(await rpc('telperion_set_view', { session_code: code, view: 'bare' }));
      log(`${label}: set_view ${viewed.state.view} image ${viewed.image ? 'yes' : 'no'}`);
      if (viewed.image) await writeFile(new URL(`${label}-mcp-bare.webp`, OUT), Buffer.from(viewed.image.data, 'base64'));
      const reverted = summary(await rpc('telperion_revert_tree', { session_code: code, step: 0 }));
      log(`${label}: revert step ${reverted.state.step} edited ${JSON.stringify(reverted.state.edited)}`);
      log(`${label}: timeline entries in Fit tab ${await fit.locator('ol > li').count()}`);
    }
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth > innerWidth
      || [...document.querySelectorAll('section.fit *')].some(e => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflowX === 'visible'));
    log(`${label}: horizontal overflow ${overflow}`);
    await page.getByRole('button', { name: 'Disconnect' }).click();
    await new Promise(r => setTimeout(r, 500));
    const offline = summary(await rpc('telperion_get_tree', { session_code: code }));
    log(`${label}: after Disconnect ${String(offline.state).slice(0, 40)}`);
    log(`${label}: page errors ${errors.length ? errors.join(' | ') : 'none'}`);
    await context.close();
  }
} finally {
  await browser.close();
  await writeFile(new URL('qa-live.txt', OUT), report.join('\n') + '\n');
}
