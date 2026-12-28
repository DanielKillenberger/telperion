// The Studio on a phone (spec studio-on-a-phone-shows-the-tree-first).
// BROWSER_URL points at npm run dev. Without PHONE_GPU the renderer is held
// pending, so the layout is checked on no adapter; with it the tree is drawn.
// PHONE_SHOTS names a directory for pictures; PHONE_ONLY picks viewports.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright';

const url = process.env.BROWSER_URL ?? 'http://localhost:5173';
const gpu = !!process.env.PHONE_GPU;
const shots = process.env.PHONE_SHOTS;
const only = process.env.PHONE_ONLY?.split(',');
if (shots) mkdirSync(shots, { recursive: true });

const screens = {
  390: { width: 390, height: 844 }, 375: { width: 375, height: 812 },
  768: { width: 768, height: 1024 },
  320: { width: 320, height: 568 }, side: { width: 844, height: 390 },
  low: { width: 667, height: 375 }, short: { width: 320, height: 480 },
};

/** What a hand and an eye would find wrong with what is on screen now. */
function audit() {
  const W = innerWidth, H = innerHeight, wrong = [];
  const name = el => `${el.tagName.toLowerCase()} "${(el.getAttribute('aria-label') ?? el.textContent ?? el.id).trim().slice(0, 28)}"`;
  const seen = el => {
    const s = getComputedStyle(el), r = el.getBoundingClientRect();
    return el.checkVisibility({ visibilityProperty: true }) && s.clipPath === 'none' && r.width > 0 && r.height > 0;
  };
  /* The part of a box its scrolling ancestors let through. */
  const clip = el => {
    let { left, top, right, bottom } = el.getBoundingClientRect();
    for (let up = el.parentElement; up; up = up.parentElement) {
      if (!/auto|scroll|hidden/.test(getComputedStyle(up).overflow)) continue;
      const r = up.getBoundingClientRect();
      left = Math.max(left, r.left); top = Math.max(top, r.top); right = Math.min(right, r.right); bottom = Math.min(bottom, r.bottom);
    }
    return { left, top, right, bottom };
  };
  const root = document.querySelector('dialog[open]') ?? document.querySelector('main');
  const boxes = [];
  for (const el of root.querySelectorAll('button,a,select,summary,input')) {
    if (!seen(el) || el.matches('.age-mark')) continue;
    const hit = el.matches('[type=checkbox],[type=file]') && el.closest('label') || el;
    const r = hit.getBoundingClientRect(), c = clip(hit);
    if (r.width < 43.5 || r.height < 43.5) wrong.push(`${name(el)} is ${r.width.toFixed(0)}x${r.height.toFixed(0)}`);
    // Scrolled out of its panel: only its size can be judged.
    if (c.right - c.left < 2 || c.bottom - c.top < 2) continue;
    if (c.left < -0.5 || c.right > W + 0.5 || c.top < -0.5 || c.bottom > H + 0.5) wrong.push(`${name(el)} runs off the screen`);
    if (el.scrollWidth > el.clientWidth + 1 && el.matches('button')) wrong.push(`${name(el)} is cut off`);
    if (el.closest('.sheet') && !el.closest('.breadcrumbs') && r.right > c.right + 1) wrong.push(`${name(el)} is cut off by its sheet`);
    boxes.push([el, c]);
  }
  const sheet = root.querySelector('.sheet');
  if (sheet) boxes.push([sheet, sheet.getBoundingClientRect()]);
  boxes.forEach(([a, r], i) => boxes.slice(i + 1).forEach(([b, q]) => {
    if (a.contains(b) || b.contains(a)) return;
    const x = Math.min(r.right, q.right) - Math.max(r.left, q.left), y = Math.min(r.bottom, q.bottom) - Math.max(r.top, q.top);
    if (x > 1 && y > 1) wrong.push(`${name(a)} overlaps ${name(b)}`);
  }));
  const words = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (words.nextNode()) {
    const el = words.currentNode.parentElement;
    if (!words.currentNode.data.trim() || !seen(el) || el.closest('option,.said,.poke-status')) continue;
    const size = parseFloat(getComputedStyle(el).fontSize) * (el.closest('svg') ? Math.hypot(el.getScreenCTM().a, el.getScreenCTM().b) : 1);
    if (size < 11.95) wrong.push(`"${words.currentNode.data.trim().slice(0, 24)}" is ${size.toFixed(1)}px`);
  }
  if (document.documentElement.scrollWidth > W) wrong.push('the page scrolls sideways');
  return [...new Set(wrong)];
}

/** How much of the screen the controls cover, and the height they leave. */
async function cover(state) {
  const { covered: read } = await import('/apps/studio/Phone.tsx');
  const canvas = document.querySelector('.gd-canvas');
  let on = 0, all = 0;
  // Only the two resting layouts assert coverage. Keep the same 2px
  // sampling there, and check the frame and every target on every sheet.
  if (state === 'rest' || state === 'pair') for (let y = 1; y < innerHeight; y += 2) for (let x = 1; x < innerWidth; x += 2) { all++; if (document.elementFromPoint(x, y) !== canvas) on++; }
  const main = document.querySelector('main').getBoundingClientRect();
  const top = document.querySelector('.workspace-title, .phone-top')?.getBoundingClientRect().bottom - main.top || 0;
  const low = [...document.querySelectorAll('.phone-foot, aside:not([hidden])')].map(el => el.getBoundingClientRect());
  const foot = Math.min(main.height, ...low.filter(r => r.left < 0.3 * innerWidth).map(r => r.top - main.top));
  const insets = read(document.querySelector('main'));
  return { covered: all ? +(100 * on / all).toFixed(1) : null, frame: +(100 * (foot - top) / main.height).toFixed(1),
    told: +(100 * (main.height - insets.top - insets.bottom) / main.height).toFixed(1) };
}

const browser = await chromium.launch({ headless: true, args: gpu
  ? ['--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist']
  : ['--disable-gpu'] });
const failed = [];
try {
  for (const [size, viewport] of Object.entries(screens)) {
    if (only && !only.includes(size)) continue;
    const context = await browser.newContext({ viewport, deviceScaleFactor: 3, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => { errors.push(error.message); console.error(error.stack.slice(0, 900)); });
    page.on('crash', () => console.error('the page crashed'));
    page.on('console', msg => { if (msg.type() === 'error' && !/favicon|401|404|Failed to load/.test(msg.text())) errors.push(msg.text()); });
    if (!gpu) await page.route('**/telperion-render*.wasm*', () => new Promise(() => {}));
    const rested = () => page.waitForFunction(() => document.querySelector('.gd-canvas[data-built=true]')
      && !document.querySelector('.progress'), null, { timeout: 60_000 });
    const look = async (state, { checks = true } = {}) => {
      await page.waitForTimeout(gpu ? 700 : 280);
      if (shots) await page.screenshot({ path: `${shots}/${size}-${state}.png` });
      if (checks) for (const wrong of await page.evaluate(audit)) failed.push(`${size} ${state}: ${wrong}`);
      const { covered, frame, told } = await page.evaluate(cover, state);
      if (checks) assert(Math.abs(told - frame) < 0.5, `${size} ${state}: the stage is told ${told} % of the height is free`);
      console.log(`${size} ${state}: ${covered === null ? "" : "controls cover " + covered + " %, "}the tree's frame is ${frame} % of the height`);
      return { covered, frame };
    };
    const tap = name => page.getByRole('button', { name, exact: true }).tap();

    await page.goto(url + '/tree/european-beech');
    await page.locator('.phone-bar').waitFor();
    if (gpu) await rested();
    const rest = await look('rest');
    if (viewport.height > 800) {
      assert(rest.covered <= 25, `${size}: controls cover ${rest.covered} %`);
      assert(rest.frame >= 65, `${size}: the tree gets ${rest.frame} %`);
    }
    await tap('Tree actions');
    await tap('Hide controls');
    await look('hidden');
    assert.equal(await page.locator('main :is(button,a,input,select):visible').count(), 1, 'one button remains');
    const back = await page.locator('.restore').boundingBox();
    assert(back.x + back.width <= viewport.width && back.y > 0, 'Show controls stays in reach');
    await page.touchscreen.tap(viewport.width / 2, viewport.height / 2);
    assert.equal(await page.locator('main.clear').count(), 1, 'a tap on the tree leaves the controls hidden');
    await tap('Show controls');
    assert.equal(await page.locator('main.clear').count(), 0);

    // The notch and the home bar, upright and on its side.
    const cdp = await context.newCDPSession(page);
    const insets = viewport.height > viewport.width ? { top: 47, bottom: 34 } : { left: 47, right: 47, bottom: 21 };
    await cdp.send('Emulation.setSafeAreaInsetsOverride', { insets });
    await look('notch');
    const { top = 0, left = 0, right = 0, bottom = 0 } = insets;
    for (const part of ['.workspace-title', '[data-opens=menu]', '.phone-bar']) {
      const box = await page.locator(part).boundingBox();
      assert(box.y >= top && box.x >= left && box.x + box.width <= viewport.width - right && box.y + box.height <= viewport.height - bottom,
        `${size}: ${part} is under the notch or the home bar`);
    }
    await cdp.send('Emulation.setSafeAreaInsetsOverride', { insets: {} });

    for (const name of ['Grow', 'Light', 'Wind', 'View', 'Tree actions']) {
      await tap(name);
      const sheet = page.getByRole('dialog');
      assert.equal(await sheet.evaluate(el => el === document.activeElement), true, `${name} takes the focus`);
      await look(name.toLowerCase());
      const { height } = await sheet.boundingBox();
      if (viewport.height > viewport.width) assert(height <= 0.45 * viewport.height, `${name} is ${height} px tall`);
      if (name === 'Light') await tap(name);
      else if (name === 'View') {
        const head = await sheet.getByRole('heading').boundingBox();
        await page.mouse.move(head.x + 20, head.y + 10);
        await page.mouse.down();
        await page.mouse.move(head.x + 20, head.y + 110, { steps: 6 });
        await page.mouse.up();
      } else await page.getByRole('button', { name: /^Close/ }).tap();
      await sheet.waitFor({ state: 'detached' });
      await page.waitForFunction(label => document.activeElement?.getAttribute('aria-label') === label, name);
    }

    await tap('Shape this tree');
    await page.waitForFunction(() => document.activeElement?.id === 'drawer');
    if (await page.getByRole('button', { name: 'Tree actions', exact: true }).isVisible()) {
      await tap('Tree actions');
      await page.waitForTimeout(100);
      assert.equal(await page.getByRole('dialog').evaluate(el => el === document.activeElement), true, 'Menu keeps the focus as Edit closes');
      await tap('Shape this tree');
    }
    for (const name of ['Trees', 'Sculpt', 'All Traits', 'AI Fit', 'Scene']) {
      await page.locator('.task').selectOption(name);
      const open = 'edit-' + name.toLowerCase().replace(' ', '-');
      await look(open);
      // What is folded away (over 4 GB with a tree drawn, so without one), then the panel's other faces.
      const folded = !gpu && await page.locator('aside .scroll:not([hidden])').evaluate(at => {
        const folds = [...at.querySelectorAll('details:not([open])')];
        folds.forEach(fold => { fold.open = true; });
        return folds.length;
      });
      if (folded) await look(open + '-unfolded');
      for (const face of { Scene: ['Obstacles & Pruning'] }[name] ?? []) {
        await page.locator('aside').getByRole('button', { name: face, exact: true }).tap();
        await look(open + '-' + face.split(' ')[0].toLowerCase());
      }
    }
    if (viewport.height > 800) {
      const bar = page.locator('.env-bar');
      for (const [tool, action] of [['Pruning', 'Cut above a plane'], ['Obstacles', 'Wall']]) {
        await tap(tool);
        await tap(action);
        await bar.waitFor();
        assert(await page.locator('.workspace-title').isHidden(), `${size}: tree controls cover ${action}`);
        if (tool === 'Pruning') {
          await bar.getByRole('button', { name: 'Edit' }).tap();
          const height = page.locator('#env-cut-height');
          await height.fill('1');
          await height.press('Enter');
          await look('edit-cut');
          const scroll = await page.locator('#drawer .scroll:not([hidden])').boundingBox();
          const hint = await page.locator('.env-inspector .env-hint').boundingBox();
          assert(hint.y >= scroll.y, `${size}: cut instructions are clipped`);
          const row = await page.locator('.env-inspector .env-actions').boundingBox();
          const footer = await page.locator('#drawer .stuck').boundingBox();
          assert(row.y + row.height <= footer.y, `${size}: cut actions run under Tell us`);
          if (gpu) {
            await tap('Apply cut');
            await page.getByRole('button', { name: /^Back to \d+y$/ }).waitFor();
            assert(await page.locator('.workspace-title').isVisible(), `${size}: tree controls return after Apply cut`);
            await tap('Undo scene edit');
            await rested();
          } else await tap('Cancel');
        } else {
          await bar.getByRole('button', { name: 'Done' }).tap();
          await tap('Shape this tree');
        }
        assert(await page.locator('.workspace-title').isVisible(), `${size}: tree controls return after ${action}`);
      }
    }
    await page.locator('.task').selectOption('Trees');
    for (const name of ['Browse Library', 'Add to library']) {
      await tap(name);
      await look(name.split(' ')[0].toLowerCase());
      await page.locator('dialog[open]').getByRole('button', { name: 'Close', exact: true }).tap();
    }
    if (gpu) {
      await tap('Close Shape');
      await tap('Tree actions');
      // Safari taps a button without focusing it; the dialog must still lead back there.
      await page.locator('.export-open').evaluate(at => { document.activeElement.blur(); at.click(); });
      await look('export');
      await page.locator('dialog[open]').getByRole('button', { name: 'Cancel' }).tap();
      await page.waitForFunction(() => document.activeElement?.matches('.sheet .export-open'));
      await tap('Shape this tree');
    }
    await page.locator('.task').selectOption('Blend');
    await look('mix-chooser');
    await page.locator('.mix-dialog').getByRole('button', { name: 'Silver birch', exact: true }).tap();
    if (gpu) await rested();
    await look('blend');
    await tap('+ Add a third tree');
    await page.locator('.mix-dialog').getByRole('button', { name: 'Scots pine', exact: true }).tap();
    await look('blend-three');
    await tap('Compare in detail');
    await look('space-map');

    // The keyboard: the page keeps its size and the visible part shrinks.
    await page.goto(url + '/tree/european-beech');
    await page.locator('.phone-bar').waitFor();
    if (gpu) await rested();
    const keyboard = Math.round(viewport.height * (viewport.height > viewport.width ? 0.4 : 0.52));
    const type = up => page.evaluate(by => {
      Object.defineProperty(visualViewport, 'height', { configurable: true, value: innerHeight - by });
      visualViewport.dispatchEvent(new Event('resize'));
    }, up);
    for (const [field, open] of [['#years'], ['#gd-seed', 'Grow'], ['#years']]) {
      if (open) await tap(open);
      await page.locator(field).tap();
      await type(keyboard);
      await look('keyboard-' + field.slice(1), { checks: false });
      const box = await page.locator(field).boundingBox();
      assert(box.y >= 0 && box.y + box.height <= viewport.height - keyboard, `${size}: ${field} is under the keyboard`);
      const top = await page.locator('.phone-foot').boundingBox();
      const head = await page.locator('.workspace-title').boundingBox();
      assert(await page.locator(field).isVisible(), `${size}: ${field} is gone once the keyboard is up`);
      if (viewport.height > viewport.width) assert(top.y >= head.y + head.height - 1, `${size}: ${field} pushes the bar into the top row`);
      await page.locator(field).blur();
      await type(0);
    }
    if (gpu) {
      await page.goto(url + '/two-trees');
      await page.locator('.phone-cycle').waitFor({ timeout: 60_000 });
      const pair = await look('pair');
      if (viewport.height > 800) assert(pair.covered <= 25 && pair.frame >= 65, 'the pair rests as one tree does');
      for (const name of ['Light', 'Trees', 'View']) {
        await tap(name);
        await look('pair-' + name.toLowerCase());
        await tap(name);
      }
      await tap('Hide controls');
      await look('pair-hidden');
      assert.equal(await page.locator('main :is(button,a,input,select):visible').count(), 1, 'one button remains with two trees');
      await tap('Show controls');
      // A paused light keeps its place as the layout changes, and one tree is two taps away.
      const light = page.getByRole('slider', { name: 'Light cycle position' });
      await tap('Pause the light cycle');
      const at = await light.inputValue();
      assert.notEqual(at, '0');
      await page.setViewportSize({ width: 1280, height: 900 });
      await page.locator('.cycle').waitFor();
      assert.equal(await light.inputValue(), at);
      await page.setViewportSize(viewport);
      await page.locator('.phone-cycle').waitFor();
      assert.equal(await light.inputValue(), at);
      await tap('Trees');
      await tap('One tree in Studio');
      await page.locator('#drawer').waitFor();
      await page.waitForFunction(() => document.activeElement?.id === 'drawer');
      await tap('Close Shape');
      await page.locator('.phone-bar').waitFor();
      assert.equal(await page.getByRole('dialog').count(), 0, 'no sheet of the pair outlives it');
    }
    assert.deepEqual(errors, []);
    await context.close();
  }
} finally { await browser.close(); }
if (failed.length) throw new Error(`\n${failed.join('\n')}`);
console.log(`PASS the Studio on a phone${gpu ? '' : ' (layout only, no tree drawn)'}`);
