// BROWSER_URL points at npm run dev. Observe every camera write in the
// served module so a transient reframe during playback also fails the test.
import assert from 'node:assert/strict';
import { chromium } from 'playwright';

const browser = await chromium.launch({ headless: true, args: [
  '--enable-unsafe-webgpu', '--enable-features=Vulkan', '--use-angle=vulkan',
  '--disable-vulkan-surface', '--ignore-gpu-blocklist',
] });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  page.on('console', msg => { if (msg.type() === 'error') errors.push(msg.text()); });
  page.on('response', r => { if (r.status() >= 400) errors.push(r.url()); });
  await page.route('**/packages/render/rust-stage.ts*', async route => {
    const response = await route.fetch();
    const body = (await response.text()).replace('orbit = next;', 'orbit = next; (window.poses ??= []).push(next);');
    await route.fulfill({ response, body });
  });
  const button = name => page.getByRole('button', { name, exact: true });
  const age = page.locator('#years');
  const poses = () => page.evaluate(() => window.poses);
  const ready = async () => {
    await page.waitForFunction(() => document.querySelector('.gd-canvas[data-built=true]')
      && !document.querySelector('.progress'));
    await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  };
  await page.goto((process.env.BROWSER_URL ?? 'http://localhost:5173') + '/tree/european-beech?age=8&seed=7');
  await ready();
  assert.equal((await poses()).length, 1);
  await page.mouse.move(430, 330);
  await page.mouse.wheel(0, -320);
  await page.waitForFunction(() => window.poses.length > 1);
  const zoom = await poses();
  const check = async expected => {
    await ready();
    assert.equal(await age.inputValue(), String(expected));
    assert.deepEqual(await poses(), zoom);
  };

  await button('Grow').click();
  await button('10y').click();
  await check(10);
  await button('−1y').click();
  await check(9);
  await button('+1y').click();
  await check(10);
  await age.fill('1');
  await age.press('Enter');
  await check(1);
  assert.ok(await button('−1y').isDisabled());
  await page.locator('#gd-age').press('ArrowRight');
  await check(2);
  for (const action of ['Grow In', 'Play Year']) {
    await button(action).click();
    await page.locator('.progress').waitFor();
    await check(2);
  }
  await button('Grow from here').click();
  await page.waitForFunction(() => document.querySelector('#years').value === '3');
  await button('Pause').click();
  await page.waitForTimeout(750);
  await check(3);
  await button('Grow from here').click();
  await button('+1y').click();
  await page.waitForTimeout(750);
  await check(4);
  assert.ok(await button('Grow from here').isEnabled());
  await button('Reroll').click();
  await check(4);
  await page.locator('#gd-seed').fill('12');
  await page.locator('#gd-seed').press('Enter');
  await check(4);
  await button('Shape this tree').click();
  const task = page.getByLabel('What to edit');
  await task.selectOption('Sculpt');
  const slider = page.locator('aside .dial input[type=range]:visible').first();
  const before = await slider.inputValue();
  await slider.press('ArrowRight');
  assert.notEqual(await slider.inputValue(), before);
  await check(4);
  await button('View').click();
  await button('Reframe').click();
  assert.notDeepEqual((await poses()).at(-1), zoom.at(-1));
  // An accepted selection with no change must not leave a deferred frame.
  await button('Close View').click();
  await task.selectOption('Trees');
  await button('european beech').click();
  await ready();
  await button('european beech').click();
  await ready();
  const selected = await poses();
  await button('Grow').click();
  await button('+1y').click();
  await ready();
  assert.deepEqual(await poses(), selected);

  await button('Close Grow').click();
  await task.selectOption('Scene');
  await button('Obstacles & Pruning').click();
  await page.locator('.env-scenes button').filter({ hasText: /topped/i }).click();
  await page.waitForFunction(count => document.querySelector('.progress') && window.poses.length > count, selected.length);
  await page.mouse.move(430, 330);
  const opening = (await poses()).length;
  await page.mouse.wheel(0, -200);
  await page.waitForFunction(count => window.poses.length > count, opening);
  await page.waitForTimeout(250);
  const inspected = await poses();
  await ready();
  assert.deepEqual(await poses(), inspected);
  assert.equal(await age.inputValue(), '45');
  const scene = await poses();
  assert.ok(scene.length > selected.length);
  await button('Cut at year 25').click();
  await ready();
  assert.equal(await age.inputValue(), '25');
  await button('Grow').click();
  await button('Grow from here').click();
  await page.waitForFunction(() => document.querySelector('#years').value === '27');
  await button('Pause').click();
  assert.deepEqual(await poses(), scene);
  assert.deepEqual(errors, []);
  console.log('PASS Studio growth, pause, edits and camera');
} finally {
  await browser.close();
}
