// The address of the Studio while an agent works on it over MCP (spec
// the-address-follows-the-tree-an-agent-chooses). It walks the page itself in a
// plain headless Chromium: the stage, the library and the relay are stand-ins.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { createServer } from 'vite';
import { CATALOGUE } from '../../src/browser/presets.generated.ts';
import { MOCK_STAGE_ESM } from './mock-stage.mjs';

const REFUSED_AGE = 11;
const entry = (id, name, preset, age, status = 'ok') => {
  const family = { ...structuredClone(CATALOGUE.find(tree => tree.id === preset).family), age };
  return { id, common_name: name, author: 'ada', licence: 'CC0 1.0', provenance_json: { notes: '', sources: [], citations: {} },
    family_json: family, seed: family.skeleton.seed, age, status };
};
const LIBRARY = [entry('alder', 'Alder of ada', 'japanese-maple', 5), entry('birch', 'Birch of ada', 'silver-birch', 6),
  entry('long-name', 'Long name '.repeat(7) + 'by the sea', 'silver-birch', 45),
  entry('refused', 'Refused tree', 'silver-birch', REFUSED_AGE), entry('stale', 'Stale tree', 'silver-birch', 7, 'stale')];
const GIFT = { id: 'g1', recipientName: 'Mira', favoriteTree: 'japanese-maple', familyJson: LIBRARY[0].family_json, seed: LIBRARY[0].seed,
  age: 5, carving: { yMin: 0.2, yMax: 0.4, yaw: 0, halfAngle: 0.5, relief: 0.01, burn: 0.5 }, faceUrl: '/api/gifts/assets/face' };
const DOT = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64');
const A = '/?tree=alder&tab=fit', B = '/?tree=birch&tab=fit';
const LIFT = '/canopy/upward';

const server = await createServer({
  configFile: fileURLToPath(new URL('../../vite.site.config.ts', import.meta.url)),
  server: { host: '127.0.0.1', port: 0, hmr: false }, logLevel: 'error',
});
await server.listen();
const site = `http://127.0.0.1:${server.httpServer.address().port}`;
// The mock draws a 2D label. Leave the graphics card to live renderer checks.
const browser = await chromium.launch({ headless: true, args: ['--no-sandbox', '--disable-gpu',
  '--disable-gpu-compositing', '--disable-vulkan', '--disable-webgpu'] });

/** The Studio at `path` with an agent paired. */
async function studio(path, phone = false) {
  const page = await browser.newPage({ hasTouch: phone, viewport: phone ? { width: 390, height: 664 } : { width: 1280, height: 900 } });
  page.setDefaultTimeout(30_000);
  const errors = [], waiting = new Map();
  page.on('pageerror', error => errors.push(String(error)));
  let socket;
  await page.addInitScript(age => {
    window.__mockRefusedAge = age;
    // A held page keeps the selected tree from settling.
    const next = window.requestAnimationFrame.bind(window), held = [];
    window.requestAnimationFrame = run => window.__held ? held.push(run) : next(run);
    window.__release = () => { window.__held = false; held.splice(0).forEach(next); };
  }, REFUSED_AGE);
  await page.route('**/packages/render/rust-stage.ts*', route =>
    route.fulfill({ contentType: 'application/javascript; charset=utf-8', body: MOCK_STAGE_ESM }));
  await page.route('**/api/trees/*', route => {
    const found = LIBRARY.find(tree => route.request().url().endsWith('/' + tree.id));
    return route.fulfill(found ? { json: found } : { status: 404, json: {} });
  });
  await page.route('**/api/trees?*', route => route.fulfill({ json: { cards: LIBRARY.slice(0, 2).map(tree => ({ ...tree, tags: [], tier: 'community' })), cursor: '' } }));
  await page.route('**/looks/oak-gold.json', route => route.fulfill({ json: { canopy: { upward: 0.3 } } }));
  await page.route('**/api/gifts/planted/*', route => route.fulfill({ json: GIFT }));
  await page.route('**/api/gifts/assets/*', route => route.fulfill({ contentType: 'image/png', body: DOT }));
  await page.route('**/api/mcp/sessions', route => route.fulfill({
    headers: { 'access-control-allow-origin': '*' }, json: { sessionCode: 'TEST-CODE', hostToken: 'token' } }));
  await page.routeWebSocket('**/api/mcp/sessions/*/ws', ws => {
    socket = ws;
    ws.onMessage(data => {
      if (data === 'ping') return;
      const reply = JSON.parse(data);
      waiting.get(reply.id)(reply);
    });
  });
  await page.goto(site + path);
  // Polled by the clock, since a held page gives no frames.
  const stands = name => page.waitForFunction(name => document.querySelector('.workspace-title h2, .find-name h2')?.textContent.startsWith(name)
    && document.querySelector('.gd-canvas')?.dataset.built === 'true', name, { polling: 50 });
  let calls = 0;
  return {
    page, stands,
    entries: () => page.evaluate(() => history.length),
    /** The address once it has rested past the page's debounce. */
    async rests() { await page.waitForTimeout(400); return page.evaluate(() => location.pathname + location.search); },
    async close() { assert.deepEqual(errors, []); await page.close(); },
    async pair() {
      if (!await page.locator('#drawer').isVisible()) await page.locator('[data-opens=edit]').click();
      await page.locator('.task').selectOption('AI Fit');
      await page.getByRole('button', { name: 'Start live session' }).click();
      await page.getByText('Session code').waitFor();
    },
    call(tool, args) {
      const id = String(++calls);
      const reply = new Promise(done => { waiting.set(id, done); });
      socket.send(JSON.stringify({ type: 'call', id, tool, args }));
      return reply;
    },
  };
}

const did = async reply => { const got = await reply; assert(got.ok, got.error); return got.result; };
const refused = async (reply, why) => { const got = await reply; assert(!got.ok && why.test(got.error), JSON.stringify(got)); };

/** The Studio on alder with an agent paired, before anything is selected. */
async function onAlder() {
  const at = await studio('/?tree=alder');
  await at.stands('Alder of ada');
  await at.pair();
  assert.equal(await at.rests(), A);
  return at;
}

const cases = {
  async 'Drawing wind and sending a gust leave only the slider in the address'() {
    const { page, rests, close } = await studio('/tree/silver-birch', true);
    await page.locator('.gd-canvas[data-built=true]').waitFor();
    await page.locator('[data-opens=motion]').tap();
    const slider = page.locator('#phone-sheet input[type=range]');
    await slider.fill('25');
    const steady = await rests();
    assert.equal(new URL(steady, site).searchParams.get('wind'), '0.25');
    await page.getByRole('button', { name: 'Send gust' }).tap();
    assert.deepEqual(await page.evaluate(() => window.__gusts), [[0, 0, 16, 2]]);
    const chart = page.locator('.wind-chart svg');
    const { width } = await chart.boundingBox();
    await chart.tap({ position: { x: width / 2, y: 5 } });
    await page.waitForFunction(() => window.__wind > 0.6);
    assert.equal(await rests(), steady);
    await page.getByRole('button', { name: 'Replay wind' }).tap();
    await page.getByRole('button', { name: 'Close Wind and push' }).tap();
    await chart.waitFor({ state: 'hidden' });
    await page.waitForFunction(() => window.__wind === 0.25);
    assert.equal(await rests(), steady);
    await close();
  },

  async 'Year and comparison controls are reachable above a phone tree'() {
    const { page, close, stands } = await studio('/tree/silver-birch', true);
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const tap = name => page.getByRole('button', { name, exact: true }).tap();
    const bar = page.locator('.env-bar');
    const done = async () => {
      const button = bar.getByRole('button', { name: 'Done' });
      await button.waitFor();
      assert(await button.evaluate(el => {
        const r = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
      }), `${page.viewportSize().width}: Done is covered`);
      await button.tap();
      await bar.waitFor({ state: 'hidden' });
    };
    for (const [width, height] of [[375, 812], [390, 844], [768, 1024], [844, 390]]) {
      await page.setViewportSize({ width, height });
      if (width === 375) {
        await page.goto(site + '/?tree=long-name');
        await stands('Long name');
      }
      await tap('Shape this tree');
      await page.locator('.task').selectOption('Scene');
      await tap('Obstacles & Pruning');
      await page.locator('.env-scenes button', { hasText: 'Topped Trunk' }).tap();
      if (width === 375) {
        await tap('Use on my tree');
        await stands('Long name');
      }
      await page.locator('.env-face button', { hasText: 'Pruning' }).tap();
      await page.locator('.env-list li > button').tap();
      await tap('Before');
      await done();
      await tap('After');
      await tap('Close Shape');
      await done();
      const tool = width === 768 ? 'Light' : 'Wind';
      assert(await page.getByRole('button', { name: tool, exact: true }).evaluate(el => {
        const r = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + 3));
      }), `${width}: cut marker covers ${tool}`);
      await tap('Shape this tree');
      await tap('Obstacles');
      await page.locator('.env-scenes button', { hasText: 'Side Wall' }).tap();
      if (width < 400) {
        const title = page.locator('.workspace-title');
        await title.getByText('European beech', { exact: true }).waitFor();
        const count = await title.locator('.env-chip').boundingBox();
        const mix = await title.locator('.mix-open').boundingBox();
        assert(count.y >= mix.y + mix.height, `${width}: obstacle crowds the name`);
        assert(await title.locator('h2').evaluate(el =>
          el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight
        ), `${width}: clipped tree name`);
      }
      await tap('Compare open sky');
      await done();
      await page.goto(site + '/tree/silver-birch');
    }
    await page.setViewportSize({ width: 375, height: 812 });
    await page.goto(site + '/blend?a=oregon-white-oak&b=japanese-maple&c=european-beech&w=0.3,0.3,0.4');
    await tap('Keep this tree');
    await tap('Shape this tree');
    await page.locator('.task').selectOption('Scene');
    await tap('Obstacles & Pruning');
    await tap('Wall');
    await tap('Edit');
    await tap('Place beside the tree');
    await page.locator('.mix-source summary').tap();
    await tap('Compare open sky');
    const box = await bar.boundingBox();
    assert(box.y + box.height <= (await page.locator('#drawer').boundingBox()).y, 'mix pushes Done into Shape');
    await done();
    await page.locator('.mix-source[open]').waitFor();
    await close();
  },
  async 'Blend shares stay inside the bar and clear of Light, Wind and View'() {
    const two = '/blend?a=japanese-maple&b=scots-pine&w=0.5,0.5';
    const three = '/blend?a=japanese-maple&b=scots-pine&c=silver-birch&w=0.334,0.333,0.333';
    for (const [width, height] of [[1280, 900], [390, 664], [844, 390], [480, 320]]) {
      const phone = width < 960;
      const { page, close } = await studio(two, phone);
      await page.setViewportSize({ width, height });
      await page.emulateMedia({ reducedMotion: 'reduce' });
      for (const path of [two, three]) {
        if (path === three) await page.goto(site + path);
        const weights = page.locator('.phone-bar .ingredients');
        await weights.waitFor();
        const shares = await weights.locator('.mix-share').all();
        assert.equal(shares.length, path === two ? 2 : 3);
        const bar = await page.locator('.phone-bar').boundingBox();
        if (width === 844) {
          const sides = await page.evaluate(y => [40, innerWidth - 40].map(x =>
            document.elementFromPoint(x, y)?.matches('.gd-canvas')), bar.y + bar.height / 2);
          assert.deepEqual(sides, [true, true], 'a drag beside the bar reaches the tree');
        }
        const boxes = await Promise.all([weights, ...shares].map(share => share.boundingBox()));
        for (const box of boxes) {
          assert(box.x >= bar.x && box.x + box.width <= bar.x + bar.width, `${width}: ${path} shares fit in the bar`);
        }
        for (const name of ['Light', 'Wind', 'View']) {
          const tool = page.getByRole('button', { name, exact: true });
          const b = await tool.boundingBox();
          for (const box of boxes) {
            assert(b.x >= box.x + box.width || box.x >= b.x + b.width || b.y >= box.y + box.height || box.y >= b.y + b.height,
              `${width}: ${path} shares overlap ${name}`);
          }
          await tool.click();
          const panel = page.locator('#phone-sheet');
          await panel.waitFor();
          // Both in one frame: the bar grows once while the page loads.
          const [sheet, visible] = await page.evaluate(() => ['#phone-sheet', '.phone-bar .ingredients']
            .map(at => document.querySelector(at).getBoundingClientRect().toJSON()));
          assert(sheet.y + sheet.height <= visible.y, `${width}: ${name} sheet covers the shares`);
          if (phone && width > height) {
            const left = await page.evaluate(async () => {
              const { covered } = await import('/apps/studio/Phone.tsx');
              const root = document.querySelector('main');
              return root.getBoundingClientRect().right - covered(root).right;
            });
            assert(Math.abs(left - sheet.x) <= 1, `${width}: frame ends at ${left} but ${name} starts at ${sheet.x}`);
          }
          await panel.getByRole('button', { name: /^Close / }).click();
        }
      }
      await close();
    }
  },
  async 'A mix from Kept shares and returns to the saved recipe even if its number changed'() {
    const { page, close } = await studio('/');
    await page.evaluate(() => localStorage.setItem('telperion.finds.v1', JSON.stringify([{
      key: 'o01', recipe: '?species=japanese-maple&seed=17&age=19', seed: 17, age: 19,
      picture: '/finds/t_japanese-maple.webp', at: 1,
    }])));
    await page.reload();
    const button = name => page.getByRole('button', { name, exact: true });
    await button('Kept 1').click();
    await button('Open kept tree 1').click();
    await page.waitForURL('**/find/o01');
    const mix = async () => {
      await button('Mix').click();
      await page.getByRole('searchbox', { name: 'Search trees' }).fill('Betula');
      await button('Silver birch').click();
      await page.waitForURL('**/blend?*');
      return new URL(page.url()).searchParams.get('a');
    };
    const id = await mix();
    assert.match(id, /^@r_/);
    await button('Leave mix').click();
    await page.waitForURL('**/find/o01');
    assert.equal(await mix(), id);
    await page.goto(site + '/studio?resume=1');
    assert.equal(await mix(), id);
    await close();
  },
  async 'Back from Two Trees still finds the mix'() {
    const { page, close } = await studio('/blend?a=japanese-maple&b=scots-pine');
    const button = name => page.getByRole('button', { name, exact: true });
    await page.locator('.ingredients').waitFor();
    await button('Tree actions').click();
    await button('Two Trees').click();
    await page.waitForURL('**/two-trees**');
    await page.goBack();
    await page.locator('.ingredients').waitFor();
    assert.equal(new URL(page.url()).pathname, '/blend');
    await close();
  },
  async 'Phone opens the prepared sheet without a stage and recovers from device loss'() {
    const { page, close } = await studio('/', true);
    const card = page.locator('[data-find=o01]');
    await card.waitFor();
    assert.equal(await page.evaluate(() => !!window.__failStage), false);
    await card.click();
    const drawn = () => page.waitForSelector('.gd-canvas[data-built=true]');
    await drawn();
    await page.evaluate(() => window.__failStage('the GPU device was lost: test'));
    await page.getByRole('button', { name: 'Start again' }).click();
    await drawn();
    await page.reload();
    await drawn();
    await close();
  },
  async 'Phone warns before growing a shared random tree and keeps its address'() {
    const { page, close } = await studio('/find/c_3-c7ph', true);
    await page.getByText('Growing this tree may need a lot of memory.').waitFor();
    assert.equal(await page.locator('canvas').count(), 0);
    await page.getByRole('button', { name: 'Start', exact: true }).click();
    await page.waitForSelector('.gd-canvas[data-built=true]');
    assert.equal(new URL(page.url()).pathname, '/find/c_3-c7ph');
    await page.goto(site + '/find/9-c7ph');
    await page.getByText('Growing this tree may need a lot of memory.').waitFor();
    assert.equal(await page.locator('canvas').count(), 0);
    await close();
  },
  async 'Phone keeps the warning on an encoded shared link after interruption'() {
    const { page, close } = await studio('/', true);
    await page.evaluate(() => sessionStorage.setItem('telperion.active.trees', '1'));
    await page.goto(site + '/find/%63_3-c7ph');
    await page.getByText('This page closed unexpectedly last time.').waitFor();
    await page.getByText('Growing this tree may need a lot of memory.').waitFor();
    assert.equal(await page.locator('canvas').count(), 0);
    await close();
  },
  async 'Phone uses prepared portraits in Choose a tree'() {
    const { page, close } = await studio('/find/o01', true);
    await page.waitForSelector('.walk > button:first-child:enabled');
    const workers = [];
    page.on('worker', w => workers.push(w.url()));
    await page.locator('[data-opens=edit]').click();
    await page.locator('.task').selectOption('Trees');
    const photos = page.locator('#drawer .cards img.portrait');
    await photos.first().waitFor();
    assert.ok(await photos.evaluateAll(images => images.every(image => image.getAttribute('src').startsWith('/finds/t_'))));
    await page.getByRole('link', { name: 'Explore', exact: true }).click();
    await page.locator('.finds:not([inert])').waitFor();
    assert.equal(workers.some(url => url.includes('portrait-worker')), false);
    await close();
  },
  async 'Phone keeps both trees through device loss'() {
    const path = '/two-trees?left=oregon-white-oak&right=japanese-maple';
    const { page, close, rests } = await studio(path, true);
    const names = page.locator('.phone-name strong');
    await names.waitFor();
    const before = await names.textContent();
    await page.evaluate(() => window.__failStage('the GPU device was lost: test'));
    await page.getByRole('button', { name: 'Start again' }).click();
    await names.waitFor();
    assert.equal(await names.textContent(), before);
    assert.equal(await rests(), path);
    await close();
  },
  async 'Phone waits for Start after an interrupted visit'() {
    const { page, close } = await studio('/', true);
    await page.locator('[data-find=o01]').waitFor();
    for (const [place, path] of [['valley', '/landscape'], ['trees', '/find/o01']]) {
      await page.evaluate(place => sessionStorage.setItem('telperion.active.' + place, '1'), place);
      await page.goto(site + path);
      await page.getByText('This page closed unexpectedly last time.').waitFor();
      assert.equal(await page.locator('canvas').count(), 0);
    }
    await page.getByRole('button', { name: 'Start', exact: true }).click();
    await page.waitForSelector('.gd-canvas[data-built=true]');
    await close();
  },
  async 'Phone relinquishes the stage while cached and restores the same tree'() {
    const { page, stands, close } = await studio('/?tree=alder', true);
    await stands('Alder of ada');
    await page.evaluate(() => { window.__cachedOrbit = { yaw: 1, elevation: 0.6, distance: 4, target: [0, 2, 0] }; });
    const transition = type => page.evaluate(type =>
      dispatchEvent(new PageTransitionEvent(type, { persisted: true })), type);
    await page.evaluate(() => {
      window.__held = true;
      document.querySelector('#gd-age').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }));
    });
    assert.equal(await page.locator('#gd-age').getAttribute('aria-valuetext'), '6 years');
    await transition('pagehide');
    assert.equal(await page.locator('.gd-canvas[data-built=true]').count(), 0);
    await transition('pageshow');
    await page.evaluate(() => { window.__cachedOrbit = null; });
    await transition('pagehide');
    await transition('pageshow');
    await page.evaluate(() => window.__release());
    await stands('Alder of ada');
    await page.waitForFunction(() => window.__restoredOrbit?.distance === 4);
    await close();
  },
  async 'Back across Explore cannot undo a wall deleted on another tree'() {
    const at = await studio('/tree/european-beech/scene'), { page } = at;
    await at.stands('European beech');
    const button = name => page.getByRole('button', { name, exact: true });
    await page.getByRole('link', { name: 'Explore', exact: true }).click();
    await page.locator('[data-find=o26]').click();
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.locator('[data-opens=edit]').click();
    await at.rests();
    await page.locator('.task').selectOption('Scene');
    await button('Obstacles & Pruning').click();
    await button('Wall').click();
    await button('Place beside the tree').click();
    await page.locator('.env-chip').first().waitFor();
    await page.locator('.env-inspector button').last().click();
    await page.locator('.env-chip').first().waitFor({ state: 'hidden' });
    assert.ok(await button('Undo scene edit').isEnabled());
    await at.rests();
    await page.goBack();
    await page.goBack();
    await page.goBack();
    await at.stands('European beech');
    assert.ok(await button('Undo scene edit').isDisabled());
    await at.close();
  },
  async 'Tree actions only appear with the single tree controls'() {
    const at = await studio('/find/o01'), { page } = at;
    await page.waitForSelector('.walk > button:first-child:enabled');
    const button = name => page.getByRole('button', { name, exact: true });
    await button('Tree actions').click();
    await button('Further out').click();
    await button('Done').waitFor();
    assert.equal(await button('Tree actions').count(), 0);
    await button('Done').click();
    await button('Tree actions').click();
    await button('Two Trees').click();
    await page.waitForURL('**/two-trees**');
    assert.equal(await button('Tree actions').count(), 0);
    await at.close();
  },
  async 'Keeping a library edit preserves the change and reports a full browser store'() {
    const at = await studio('/?tree=alder'), { page } = at;
    await at.stands('Alder of ada');
    if (!await page.locator('#drawer').isVisible()) await page.locator('[data-opens=edit]').click();
    await page.locator('.task').selectOption('Sculpt');
    const angle = page.getByLabel('Branch angle slider');
    await angle.press('ArrowLeft');
    const value = await angle.inputValue();
    await page.waitForSelector('.gd-canvas[data-built=true]');
    await page.evaluate(() => {
      window.__allowPictures = true;
      const save = Storage.prototype.setItem;
      Storage.prototype.setItem = function (key, data) {
        if (key === 'telperion.finds.v1') {
          Storage.prototype.setItem = save;
          throw new DOMException('full', 'QuotaExceededError');
        }
        save.call(this, key, data);
      };
    });
    const button = name => page.getByRole('button', { name, exact: true });
    await button('Tree actions').click();
    await button('Keep it').click();
    await page.getByText(/no room left/).waitFor();
    await button('Keep it').click();
    await button('Kept').waitFor();
    assert.equal(await page.getByText(/no room left/).count(), 0);
    assert.equal(await page.evaluate(() => JSON.parse(localStorage.getItem('telperion.finds.v1'))[0].from.id), 'alder');
    await page.getByRole('link', { name: 'Explore', exact: true }).click();
    await button('Kept 1').click();
    await button('Open kept tree 1').click();
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.locator('[data-opens=edit]').click();
    assert.equal(await angle.inputValue(), value);
    await at.close();
  },
  async 'Back from Sculpt to the same scene keeps Undo'() {
    for (const [path, name] of [
      ['/tree/european-beech/scene', 'European beech'],
      ['/tree/gift/g1?tab=scene', GIFT.recipientName],
      ['/?tree=alder&tab=scene', LIBRARY[0].common_name],
    ]) {
      const at = await studio(path), { page } = at;
      await at.stands(name);
      const button = name => page.getByRole('button', { name, exact: true });
      await button('Obstacles & Pruning').click();
      await button('Wall').click();
      await button('Place beside the tree').click();
      await page.locator('.env-list li').first().waitFor();
      await at.rests();
      await page.locator('.task').selectOption('Sculpt');
      await at.rests();
      await page.goBack();
      await button('Undo scene edit').click();
      await page.locator('.env-list li').first().waitFor({ state: 'hidden' });
      await at.close();
    }
  },
  async 'Shape starts with branch controls and explains how to grow taller'() {
    const at = await studio('/find/o01'), { page } = at;
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.locator('[data-opens=edit]').click();
    const sliders = page.locator('#drawer .dial input[type=range]:visible');
    await sliders.first().waitFor();
    assert.deepEqual(await sliders.evaluateAll(items => items.slice(0, 5).map(i => i.getAttribute('aria-label'))), [
      'Side buds slider', 'Branch droop slider', 'Angle between buds slider',
      'Branch angle slider', 'Height potential slider',
    ]);
    await page.getByText('About side buds', { exact: true }).click();
    await page.getByText(/Average side buds per flush/).waitFor();
    const hint = page.getByText('For a taller tree, try increasing Age.', { exact: true });
    await hint.waitFor();
    const id = await hint.getAttribute('id');
    assert.ok(id);
    for (const label of ['Height potential', 'Height potential slider']) {
      assert.equal(await page.getByLabel(label, { exact: true }).getAttribute('aria-describedby'), id);
    }
    await at.close();
  },
  async 'Studio resumes the edited tree after Explore and a visit to another page'() {
    const at = await studio('/'), { page } = at;
    const link = name => page.getByRole('banner').getByRole('link', { name, exact: true });
    const height = page.getByLabel('Height potential slider');
    await link('Studio').click();
    await at.stands('Japanese maple');
    await height.waitFor();
    await page.goBack();
    await page.locator('.finds:not([data-hidden])').waitFor();
    await page.locator('[data-find=o01]').click();
    await page.waitForSelector('.walk > button:first-child:enabled');
    assert.equal(await link('Studio').getAttribute('aria-current'), 'page');
    await page.locator('[data-opens=light]').click();
    await page.getByRole('button', { name: 'Overcast' }).click();
    await page.locator('[data-opens=edit]').click();
    const before = await height.inputValue();
    await height.press('ArrowRight');
    const value = await height.inputValue();
    assert.notEqual(before, value);
    await page.waitForSelector('.gd-canvas[data-built=true]');
    const address = await at.rests();
    await link('Explore').click();
    await page.getByRole('button', { name: 'Your tree' }).waitFor();
    for (const via of ['Explore', 'About']) {
      if (via === 'About') {
        await link('About').click();
        await page.waitForURL('**/about');
        await page.evaluate(() => document.activeViewTransition?.finished);
      }
      await link('Studio').click();
      await height.waitFor();
      await page.waitForSelector('.gd-canvas[data-built=true]');
      assert.equal(await height.inputValue(), value);
      assert.equal(await at.rests(), address);
      await page.locator('[data-opens=light]').click();
      assert.equal(await page.getByRole('button', { name: 'Overcast' }).getAttribute('aria-pressed'), 'true');
      await page.locator('[data-opens=light]').click();
    }
    await page.addInitScript(() => { window.__holdStage = true; });
    await page.goto(site + '/');
    await link('Studio').click();
    await page.waitForFunction(() => !!window.__startStage);
    await page.evaluate(() => window.__startStage());
    await page.waitForSelector('.gd-canvas[data-built=true]');
    await page.locator('[data-opens=light]').click();
    assert.equal(await page.getByRole('button', { name: 'Overcast' }).getAttribute('aria-pressed'), 'true');
    // A second cold start leaves Studio again before the renderer arrives.
    await page.goto(site + '/');
    await link('Studio').click();
    await link('Explore').click();
    await page.waitForFunction(() => !!window.__startStage);
    await page.evaluate(() => window.__startStage());
    await page.locator('[data-find=o26]').click();
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.locator('[data-opens=light]').click();
    assert.equal(await page.getByRole('button', { name: 'Dusk' }).getAttribute('aria-pressed'), 'true');
    await at.close();
  },
  async 'Back restores a search in Claimed from its first page'() {
    const at = await studio('/'), { page } = at;
    const button = name => page.getByRole('button', { name, exact: true });
    await page.route('**/api/trees?*', route => {
      const query = new URL(route.request().url()).searchParams;
      const name = (query.get('q') || 'all') + (query.get('cursor') || '1');
      return route.fulfill({ json: { cards: [{ id: name, common_name: name, author: 'a' }], cursor: '2' } });
    });
    await button('Claimed').click();
    await page.getByLabel('Search claimed trees').fill('oak');
    await page.getByText('oak1').waitFor();
    await button('New trees').click();
    await button('Claimed').click();
    await button('More claimed trees').click();
    await page.getByText('all2').waitFor();
    await page.goBack();
    await page.goBack();
    await page.getByText('oak1').waitFor();
    assert.equal(await page.locator('.tile .species').count(), 1);
    await at.close();
  },
  async 'Back restores obstacles without applying them to a new find'() {
    const at = await studio('/tree/european-beech/scene'), { page } = at;
    await at.stands('European beech');
    await page.getByRole('button', { name: 'Obstacles & Pruning' }).click();
    await page.locator('.env-scenes button').first().click();
    await page.locator('.env-chip').first().waitFor();
    await page.getByRole('link', { name: 'Explore', exact: true }).click();
    await page.locator('[data-find=o26]').click();
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.locator('[data-opens=edit]').click();
    await page.waitForSelector('#drawer');
    assert.equal(await page.locator('.env-chip').count(), 0);
    await at.rests();
    await page.goBack();
    await page.goBack();
    await page.locator('.env-chip').first().waitFor();
    assert.equal(await page.locator('.env-list li').count(), 2);
    await at.close();
  },
  async 'reselecting Claimed keeps its cards and long captions clear the next row'() {
    const at = await studio('/'), { page } = at;
    await page.setViewportSize({ width: 375, height: 812 });
    const cards = Array.from({ length: 4 }, (_, i) => ({
      id: 'find-' + i, common_name: 'A'.repeat(80), author: 'B'.repeat(64),
    }));
    await page.route('**/api/trees?*', route => route.fulfill({ json: { cards } }));
    const claimed = page.getByRole('button', { name: 'Claimed', exact: true });
    await claimed.click();
    await page.locator('.tile .species').nth(3).waitFor();
    await claimed.click();
    const boxes = await page.locator('.tile .species').evaluateAll(elements =>
      elements.map(el => [el.getBoundingClientRect().bottom, el.closest('button').getBoundingClientRect().top]));
    assert.equal(boxes.length, 4);
    assert.ok(boxes[0][0] <= boxes[2][1]);
    await at.close();
  },
  async 'Back restores the original find and the claim guard after opening another tree'() {
    const at = await studio('/find/o25'), { page } = at;
    const button = name => page.getByRole('button', { name, exact: true });
    const check = async () => {
      await button('Tree actions').click();
      await button('Add to library').first().click();
      await page.getByText('This tree is as you found it.').waitFor();
    };
    await page.waitForSelector('.walk > button:first-child:enabled');
    await check();
    await button('Go and claim it').click();
    await button('Shape this tree').click();
    await page.waitForSelector('#drawer');
    await page.getByRole('link', { name: 'Explore', exact: true }).click();
    await page.locator('[data-find=o26]').click();
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.goBack();
    await page.goBack();
    await page.waitForSelector('#drawer');
    await check();
    await button('Go and claim it').click();
    assert.equal(await at.rests(), '/find/o25');
    await at.close();
  },
  async 'a cold shared find outside the opening sheet gets a card and Undo'() {
    const at = await studio('/find/o44'), { page } = at;
    await page.waitForSelector('.walk > button:first-child:enabled');
    await page.locator('[data-opens=edit]').click();
    await page.getByLabel('Branch angle slider').press('ArrowLeft');
    await page.waitForSelector('.gd-canvas[data-built=true]');
    await page.getByRole('link', { name: 'Explore', exact: true }).click();
    await page.getByRole('button', { name: 'Your tree' }).waitFor();
    await page.getByRole('button', { name: 'Undo', exact: true }).click();
    assert.equal(await page.locator('[data-find=o44]').count(), 0);
    await at.close();
  },
  async 'R12 opening Shape, reopening a hand edit and undoing keep the same sheet'() {
    const at = await studio('/?known');
    const { page } = at;
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const search = page.getByLabel('Search species');
    await search.fill('Fagus');
    await page.getByRole('button', { name: 'New trees' }).click();
    await page.goBack();
    await page.waitForFunction(() => document.querySelector('[type=search]')?.value === 'Fagus');
    const beech = page.locator('button.tile').first();
    await beech.filter({ hasText: 'European beech' }).waitFor();
    const canvas = await page.locator('.gd-canvas').elementHandle();
    let last;
    for (const visit of [1, 2]) {
      await beech.click();
      await page.waitForSelector('.walk > button:first-child:enabled');
      await page.locator('[data-opens=edit]').click();
      const angle = page.getByLabel('Branch angle slider');
      if (visit === 2) assert.equal(await angle.inputValue(), last);
      const before = await angle.inputValue();
      await angle.press('ArrowLeft');
      last = await angle.inputValue();
      assert.notEqual(last, before);
      await page.waitForSelector('.gd-canvas[data-built=true]');
      await page.getByRole('button', { name: 'Close Shape' }).click();
      await page.getByRole('link', { name: 'Explore', exact: true }).click();
      await page.getByRole('button', { name: 'Your tree' }).waitFor();
      assert.equal(await search.inputValue(), 'Fagus');
      assert.equal(await canvas.evaluate(node => node === document.querySelector('.gd-canvas')), true);
    }
    await page.getByRole('button', { name: 'Undo', exact: true }).click();
    assert.match(await beech.innerText(), /European beech/);
    assert.equal(await at.rests(), '/?known');
    await at.close();
  },
  async 'R1 the address names the chosen tree, and reloading shows it'() {
    for (const opened of ['/?tree=alder', '/tree/european-beech']) {
      const at = await studio(opened);
      await at.stands(opened.startsWith('/tree') ? 'European beech' : 'Alder of ada');
      await at.pair();
      await did(at.call('select_preset', { id: 'birch' }));
      assert.equal(await at.rests(), B, opened);
      await at.page.reload();
      await at.stands('Birch of ada');
      assert.equal(await at.rests(), B, opened);
      await at.close();
    }
  },
  async 'R2 an edit keeps the tree with its age, seed and overrides'() {
    const at = await onAlder();
    await did(at.call('select_preset', { id: 'birch' }));
    await did(at.call('set_tree_basics', { age: 9, seed: 77 }));
    await did(at.call('apply_patch', { set: { [LIFT]: 0.3 } }));
    const address = new URL(await at.rests(), site);
    assert.deepEqual(Object.fromEntries(address.searchParams), { tree: 'birch', tab: 'fit', age: '9', seed: '77', [LIFT]: '0.3' });
    await at.close();
  },
  async 'R3 a step back names the tree that step shows'() {
    const at = await onAlder();
    const { step } = await did(at.call('get_studio_state', {}));
    await did(at.call('select_preset', { id: 'birch' }));
    await did(at.call('revert_to_step', { step }));
    assert.equal(await at.rests(), A);
    await did(at.call('revert_to_step', { step: step + 1 }));
    assert.equal(await at.rests(), B);
    // The person's own button, and the tree the page began with.
    await at.page.getByRole('button', { name: 'Revert' }).last().click();
    await at.stands('European beech');
    assert.equal(await at.rests(), '/tree/european-beech/fit');
    await at.close();
  },
  async 'R4 a selection that comes to nothing changes neither tree nor address'() {
    const at = await onAlder();
    const entries = await at.entries();
    await refused(at.call('select_preset', { id: 'missing' }), /unavailable/);
    await refused(at.call('select_preset', { id: 'stale' }), /^Stale tree/);
    await refused(at.call('select_preset', { id: 'refused' }), /^build-refused/);
    await at.stands('Alder of ada');
    assert.equal(await at.rests(), A);
    // A step taken while birch still grows overtakes it.
    await did(at.call('set_tree_basics', { age: 8 }));
    await at.page.evaluate(() => { window.__held = true; });
    const late = at.call('select_preset', { id: 'birch' });
    await at.stands('Birch of ada');
    assert.equal(await at.rests(), A + '&age=8');
    await at.page.getByRole('button', { name: 'Revert' }).first().click();
    await at.page.evaluate(() => window.__release());
    await refused(late, /^stale-step/);
    await at.stands('Alder of ada');
    assert.equal(await at.rests(), A);
    assert.equal(await at.entries(), entries);
    await at.close();
  },
  async 'R5 one selection is one entry of the history'() {
    const at = await onAlder();
    const entries = await at.entries();
    await did(at.call('select_preset', { id: 'birch' }));
    assert.equal(await at.rests(), B);
    assert.equal(await at.entries(), entries + 1);
    await at.page.goBack();
    await at.stands('Alder of ada');
    assert.equal(await at.rests(), A);
    await at.page.goForward();
    await at.stands('Birch of ada');
    assert.equal(await at.rests(), B);
    assert.equal(await at.entries(), entries + 1);
    // Choosing the tree that stands already adds none, and neither does the wind after it.
    await did(at.call('select_preset', { id: 'birch' }));
    const { scene } = await did(at.call('set_scene', { wind: 0.5 }));
    assert.equal(scene.windStrength, 0.5);
    assert.equal(await at.rests(), B + '&wind=0.5');
    assert.equal(await at.entries(), entries + 1);
    await at.close();
  },
  async 'R1, R3 the address follows an agent while a typed seed still has the focus'() {
    const at = await onAlder();
    await at.page.locator('[data-opens=grow]').click();
    const seed = at.page.getByRole('textbox', { name: 'Seed', exact: true });
    const { step } = await did(at.call('get_studio_state', {}));
    await seed.fill('4711');
    await at.stands('Alder of ada');
    await did(at.call('select_preset', { id: 'birch' }));
    assert.equal(await at.rests(), B);
    await seed.fill('4712');
    await at.stands('Birch of ada');
    assert.equal(await at.rests(), B, 'a seed is an entry once it is done');
    await did(at.call('revert_to_step', { step }));
    assert.equal(await at.rests(), A);
    await at.close();
  },
  async 'R5 a refused selection leaves the entry of the one still growing'() {
    const at = await onAlder();
    const entries = await at.entries();
    await at.page.evaluate(() => { window.__held = true; });
    // Past its deadline a call is answered, and its tree goes on growing.
    await refused(at.call('select_preset', { id: 'birch' }), /^still-growing/);
    await refused(at.call('select_preset', { id: 'refused' }), /^pending/);
    await at.page.evaluate(() => window.__release());
    await at.stands('Birch of ada');
    assert.equal(await at.rests(), B);
    assert.equal(await at.entries(), entries + 1);
    await at.page.goBack();
    await at.stands('Alder of ada');
    await at.close();
  },
  async 'a person opens a library tree under the same address'() {
    const at = await studio('/tree/european-beech');
    await at.stands('European beech');
    const entries = await at.entries();
    await at.page.locator('[data-opens=menu]').click();
    await at.page.getByRole('button', { name: 'Browse Library' }).click();
    await at.page.getByRole('dialog').getByRole('button', { name: /Birch of ada/ }).click();
    await at.stands('Birch of ada');
    assert.equal(await at.rests(), '/?tree=birch');
    assert.equal(await at.entries(), entries + 1);
    await at.close();
  },
  async 'a saved look keeps its address until another tree stands, and has it again'() {
    const at = await studio('/?look=oak-gold&species=japanese-maple');
    await at.stands('oak-gold');
    await at.pair();
    const look = await at.rests();
    assert.match(look, /^\/\?look=oak-gold&species=japanese-maple&tab=fit/);
    const { step } = await did(at.call('get_studio_state', {}));
    await refused(at.call('select_preset', { id: 'refused' }), /^build-refused/);
    await at.stands('oak-gold');
    assert.equal(await at.rests(), look);
    await did(at.call('select_preset', { id: 'birch' }));
    assert.equal(await at.rests(), B);
    await did(at.call('revert_to_step', { step }));
    assert.equal(await at.rests(), look);
    await did(at.call('select_preset', { id: 'birch' }));
    assert.equal(await at.rests(), B);
    await at.page.goBack();
    await at.stands('oak-gold');
    assert.equal(await at.rests(), look);
    await at.close();
  },
  async 'a gift keeps its address until another tree stands, and has it again'() {
    const at = await studio('/tree/gift/g1');
    await at.stands('Mira’s tree');
    await at.pair();
    const gift = await at.rests(), carved = () => at.page.evaluate(() => window.__mockCarved);
    assert.equal(new URL(gift, site).pathname, '/tree/gift/g1');
    assert.equal(await carved(), true);
    const { step } = await did(at.call('get_studio_state', {}));
    await refused(at.call('select_preset', { id: 'refused' }), /^build-refused/);
    await at.stands('Mira’s tree');
    assert.equal(await at.rests(), gift);
    await did(at.call('select_preset', { id: 'birch' }));
    assert.equal(await at.rests(), B);
    assert.equal(await carved(), false);
    await did(at.call('revert_to_step', { step }));
    await at.stands('Mira’s tree');
    assert.equal(await at.rests(), gift);
    assert.equal(await carved(), true);
    await at.close();
  },
};

let failed = 0;
try {
  // Four pages at a time: most of a case is waiting for its page to rest.
  const waiting = Object.entries(cases);
  await Promise.all(Array.from({ length: 4 }, async () => {
    for (let next; (next = waiting.shift());) {
      const [name, run] = next;
      try { await run(); console.log('ok   ' + name); }
      catch (error) { failed++; console.log(`FAIL ${name}\n     ${String(error.message).split('\n').slice(0, 12).join('\n     ')}`); }
    }
  }));
} finally {
  await browser.close();
  await server.close();
}
process.exitCode = failed ? 1 : 0;
