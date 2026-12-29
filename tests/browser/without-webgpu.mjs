// The explorer in a browser that offers no graphics adapter, on a computer and
// on two phones. The stage is a stand-in that fails with the renderer's own
// words, so this needs no graphics card. SHOTS=<directory> keeps the pictures.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';
import { createServer } from 'vite';
import { MOCK_STAGE_ESM } from './mock-stage.mjs';

const RAW = 'WebGPU is unavailable: No suitable graphics adapter found; noop support not compiled in, vulkan support not compiled in';
const NO_STAGE = `export const createStage = () => Promise.reject(new Error(${JSON.stringify(RAW)}));`;
const SIZES = [[1280, 900], [390, 844], [375, 812]];

const server = await createServer({
  configFile: fileURLToPath(new URL('../../vite.site.config.ts', import.meta.url)),
  server: { host: '127.0.0.1', port: 0, hmr: false }, logLevel: 'error',
});
await server.listen();
const site = `http://127.0.0.1:${server.httpServer.address().port}`;
const browser = await chromium.launch({ headless: true, args: ['--no-sandbox', '--disable-gpu'] });

async function visit([width, height], stage) {
  const phone = width < 700;
  const page = await browser.newPage({ viewport: { width, height }, isMobile: phone, hasTouch: phone });
  page.setDefaultTimeout(30_000);
  const errors = [];
  page.on('pageerror', error => errors.push(String(error)));
  await page.route('**/packages/render/rust-stage.ts*', route =>
    route.fulfill({ contentType: 'application/javascript; charset=utf-8', body: stage }));
  await page.route('**/api/trees*', route => route.fulfill({ json: { cards: [], cursor: null } }));
  return { page, errors };
}

/** Nothing of the renderer's own words, and nothing to press that cannot help. */
async function quiet(page) {
  const says = await page.locator('body').innerText();
  assert.doesNotMatch(says, /adapter|vulkan|not compiled|Retry|Try again/i);
  assert.equal(await page.locator('.errors [role=alert]').count(), 0);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'the page is wider than the screen');
}

let failed = 0;
try {
  for (const size of SIZES) {
    const at = size.join('x');
    const look = async (page, name) => { if (process.env.SHOTS) await page.screenshot({ animations: 'disabled', path: `${process.env.SHOTS}/${name}-${at}.png` }); };
    try {
      const { page, errors } = await visit(size, NO_STAGE);
      await page.goto(site);
      const help = page.getByText('Open a picture or browse known trees');
      // Phones discover a missing adapter on the first request to grow.
      // A missing API is known even before a tree is requested.
      if (size[0] > 960 || !await page.evaluate(() => !!navigator.gpu)) await help.waitFor();
      await page.locator('[data-find=o01]').waitFor();
      await look(page, 'sheet');
      await quiet(page);

      // A tree is its picture and one sentence, and the way back keeps the sheet's place.
      await page.locator('[data-find=o48]').scrollIntoViewIfNeeded();
      const scrolled = () => page.locator('.finds').evaluate(sheet => Math.round(sheet.scrollTop));
      const before = await scrolled();
      await page.locator('[data-find=o48]').click();
      await page.getByText('This is a still picture').waitFor();
      await page.locator('.find-picture').evaluate(picture => picture.decode());
      await look(page, 'tree');
      await quiet(page);
      await page.getByRole('button', { name: 'All trees' }).click();
      await help.waitFor();
      assert.equal(await scrolled(), before);

      if (size[0] <= 960) {
        // If the first request is for a generated sheet, keep actual cards
        // instead of leaving twelve empty positions waiting for a device.
        await page.goto(site);
        if (await page.evaluate(() => !!navigator.gpu)) {
          for (let i = 0; i < 3; i++) await page.getByText('Twelve others').click();
          await help.waitFor();
          assert.equal(await page.locator('.tile.growing').count(), 0);
          await page.locator('[data-find=o01]').waitFor();
          await quiet(page);
        }
        await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }));
        await page.goto(site);
        await help.waitFor();
        await quiet(page);
      }

      // So is a tree opened by its link.
      await page.goto(site + '/find/o07');
      await page.getByText('This is a still picture').waitFor();
      await page.locator('.find-picture').waitFor();
      await quiet(page);

      // At another seed and age the picture would be of another tree.
      await page.goto(site + '/find/o07?seed=7&age=12');
      await page.getByText('This is a still picture').waitFor();
      await page.waitForTimeout(500);
      assert.equal(await page.locator('.find-picture').count(), 0);

      // One kept at another age has the picture it was kept with.
      await page.evaluate(async () => {
        const { key, recipe } = (await (await fetch('/finds/finds.json')).json()).finds[6];
        localStorage.setItem('telperion.finds.v1', JSON.stringify([{ key, recipe, seed: 7, age: 12, picture: '/finds/o09.webp', at: 1 }]));
      });
      await page.goto(site);
      if (size[0] <= 960) await page.getByRole('button', { name: 'Site menu' }).click();
      await page.getByRole('button', { name: 'Kept 1' }).click();
      await page.getByRole('button', { name: 'Open kept tree 1' }).click();
      await page.locator('.find-picture[src="/finds/o09.webp"]').waitFor();
      await quiet(page);
      // An incomplete filtered sheet already has its own matching stills.
      await page.goto(site + '/?new&mood=small');
      await help.waitFor();
      await page.locator('button.tile[data-find]').first().waitFor();
      const heights = await page.evaluate(async () => {
        const { finds } = await (await fetch('/finds/finds.json')).json();
        return [...document.querySelectorAll('button.tile')].map(card =>
          finds.find(find => find.key === card.dataset.find)?.glance.height);
      });
      assert.ok(heights.length > 0 && heights.every(h => h < 8), 'Small trees must be under eight metres');
      assert.equal(await page.locator('.tile.growing').count(), 0);
      assert.deepEqual(errors, []);
      await page.close();

      // A turn while the adapter is pending must not discard the stills.
      if (size[0] === 390) {
        const delayed = await visit(size, `export const createStage = () => new Promise((_, reject) => {
          window.refuse = () => reject(new Error(${JSON.stringify(RAW)}));
        });`);
        const phone = delayed.page;
        await phone.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: {} }));
        await phone.goto(site + '/?new&mood=small');
        await phone.waitForFunction(() => !!window.refuse);
        const cards = () => phone.locator('button.tile').evaluateAll(list => list.map(card => card.dataset.find));
        await phone.locator('button.tile[data-find]').first().waitFor();
        const pictured = await cards();
        await phone.getByText('Twelve others').click();
        assert.deepEqual(await cards(), []);
        await phone.evaluate(() => window.refuse());
        await phone.getByText('Open a picture or browse known trees').waitFor();
        assert.deepEqual(await cards(), pictured);
        assert.deepEqual(delayed.errors, []);
        await phone.close();
      }

      const studio = await visit(size, MOCK_STAGE_ESM);
      await studio.page.goto(site + '/studio/');
      await studio.page.locator('.workspace-title').first().waitFor();
      await look(studio.page, 'studio');
      assert.equal(await studio.page.getByText('Unknown route').count(), 0);
      assert.equal(await studio.page.locator('#destinations a[aria-current=page]').textContent(), 'Studio');
      assert.deepEqual(studio.errors, []);
      await studio.page.close();
      console.log('ok   ' + at);
    } catch (error) { failed++; console.log(`FAIL ${at}\n     ${String(error.message).split('\n').slice(0, 12).join('\n     ')}`); }
  }
} finally {
  await browser.close();
  await server.close();
}
process.exitCode = failed ? 1 : 0;
