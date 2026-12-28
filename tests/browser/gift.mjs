import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { join } from 'node:path';
import { chromium } from 'playwright';

/* Live headless proof of the gift flow against a running `wrangler pages dev`
 * (the page needs the gift API and D1): GIFT_URL is a freshly minted
 * /gift/<token> link, GIFT_PHONE_URL an optional second one for the phone
 * layout, GIFT_STILLS_DIR where the screenshots go. Strictly headless. */
const GIFT_URL = process.env.GIFT_URL;
const PHONE_URL = process.env.GIFT_PHONE_URL;
const DIR = process.env.GIFT_STILLS_DIR || 'gift-stills';
if (!GIFT_URL) {
  console.error('GIFT_URL is required: mint one with `npm run gift:mint -- --server <url>`.');
  process.exit(1);
}
const FLAGS = [
  '--headless=new', '--no-sandbox', '--enable-unsafe-webgpu', '--enable-features=Vulkan',
  '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist',
  '--disable-background-timer-throttling', '--disable-backgrounding-occluded-windows',
  '--disable-renderer-backgrounding',
];

const PHOTO = process.env.GIFT_PHOTO;
if (!PHOTO) throw Error("Set GIFT_PHOTO to a real portrait file. See docs/gift-agent.md.");

const errors = [];
async function open(browser, url, viewport) {
  const page = await browser.newPage({ viewport });
  // Count failed loads without putting a redemption URL in test logs.
  page.on('requestfailed', r => {
    if (!page.isClosed()) errors.push(`failed ${r.resourceType()}: ${r.failure()?.errorText}`);
  });
  page.on('response', r => {
    if (r.status() >= 400) errors.push(`${r.request().resourceType()}: HTTP ${r.status()}`);
  });
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
  page.on('console', m => {
    if (m.type() !== 'error') return;
    // TFLite writes this one startup notice to stderr, even on success.
    if (m.text() === 'INFO: Created TensorFlow Lite XNNPACK delegate for CPU.') result.modelStarts++;
    else errors.push(`console.error: ${m.text()}`);
  });
  const response = await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 30_000 });
  if (new URL(url).pathname.startsWith('/tree/gift/')) {
    assert.equal(await response.headerValue('x-robots-tag'), 'noindex, nofollow');
  }
  return page;
}
const shot = (page, name) => page.screenshot({ path: join(DIR, `${name}.png`) });
const idle = (page, ms = 240_000) => page.waitForFunction(() => !document.querySelector('.gift-busy'), null, { timeout: ms });

async function ready(page, name = 'Describe your favourite tree') {
  await page.getByRole('heading', { name }).waitFor({ timeout: 60_000 });
  await idle(page, 60_000);
  await page.getByRole('heading', { name }).waitFor({ timeout: 5000 });
}

async function design(page, chip) {
  await page.getByRole('button', { name: chip }).click();
  await page.locator('.gift-busy').waitFor({ timeout: 10_000 });
  await idle(page);
  await page.waitForTimeout(1500);
}

async function face(page, photo = PHOTO) {
  await page.getByRole('button', { name: 'Next: your face on the trunk' }).click();
  await page.locator('input[type=file]:not([capture])').setInputFiles(photo);
  await page.getByRole('button', { name: 'Look at the face' }).waitFor({ timeout: 20_000 });
  await page.waitForTimeout(800);
}

async function studioLink(page, finder) {
  const url = await page.getByRole('link', { name: 'Open your tree in Tree Studio' }).getAttribute('href');
  const tree = new URL(finder, page.url()).searchParams.get('gift');
  assert.equal(url, new URL('/tree/gift/' + tree, page.url()).href);
  assert.equal(await page.getByLabel('Unlisted Tree Studio link').inputValue(), url);
  await page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.getByRole('button', { name: 'Copy link' }).click();
  await page.getByText('Link copied.').waitFor();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), url);
  return url;
}

async function inStudio(browser, url, mobile) {
  const page = await open(browser, url, mobile ? { width: 390, height: 844 } : { width: 1280, height: 900 });
  const prefix = mobile ? 'phone' : 'desktop';
  const focus = page.getByRole('button', { name: 'View carving' });
  // This button enables when the stored tree has been submitted and its carving attached.
  await focus.click({ trial: true, timeout: 90_000 });
  await page.waitForTimeout(1500);
  assert.equal(new URL(page.url()).pathname, new URL(url).pathname);
  assert.equal(await page.locator('meta[name=robots]').getAttribute('content'), 'noindex, nofollow');
  await shot(page, prefix + '-studio-grown');
  await focus.click();
  await page.waitForTimeout(1200);
  await shot(page, prefix + '-studio-carving');
  await page.getByRole('button', { name: 'Light', exact: true }).click();
  await page.getByRole('button', { name: 'Low sun', exact: true }).click();
  await page.getByRole('button', { name: 'Close Light', exact: true }).click();
  await page.waitForTimeout(900);
  await shot(page, prefix + '-studio-low-sun');
  if (!mobile) {
    await page.getByRole('button', { name: 'Shape this tree' }).click();
    await page.getByLabel('What to edit').selectOption('Trees');
    await page.getByRole('button', { name: 'silver birch', exact: true }).click();
    await page.waitForURL('**/tree/silver-birch*');
    await focus.waitFor({ state: 'detached' });
    assert.equal(await page.locator('meta[name=robots][content*="noindex"]').count(), 0);
    // Studio enables this only after the replacement has been presented.
    await page.getByRole('button', { name: 'More like this', exact: true }).click({ trial: true });
    await shot(page, prefix + '-studio-switched');
  }
  await page.close();
}

const browser = await chromium.launch({ headless: true, args: FLAGS });
const result = { modelStarts: 0, errors };
try {
  await mkdir(DIR, { recursive: true });
  const page = await open(browser, GIFT_URL, { width: 1280, height: 900 });
  await ready(page);
  await page.waitForTimeout(1000);
  await shot(page, 'desktop-1-design');
  await design(page, 'A weeping willow in pink blossom');
  result.reply = await page.locator('.gift-reply').textContent();
  await shot(page, 'desktop-2-grown');
  await face(page);
  await page.waitForTimeout(2500);
  await shot(page, 'desktop-3-face');
  await page.getByRole('slider').nth(4).fill('0.9');
  await page.waitForTimeout(800);
  await shot(page, 'desktop-4-face-burned');
  await page.getByRole('button', { name: 'Next: save' }).click();
  await page.getByLabel('Your name (optional)').fill('Mia');
  await page.getByLabel('A dedication (optional)').fill('For the forest walks we never finished. Frohe Weihnachten!');
  await page.getByRole('checkbox').check();
  await page.getByRole('button', { name: 'Plant my tree in the forest' }).click();
  await page.getByRole('heading', { name: 'Mia’s tree' }).waitFor({ timeout: 60_000 });
  await page.waitForTimeout(1000);
  await shot(page, 'desktop-5-certificate');
  result.clue = await page.locator('.gift-clue').textContent().catch(() => null);
  const finder = await page.getByRole('link', { name: 'Find it in the Valley Forest' }).getAttribute('href');
  result.finder = finder;
  const studio = await studioLink(page, finder);
  await page.close();
  await inStudio(browser, studio, false);

  const valley = await open(browser, new URL(finder, GIFT_URL).href, { width: 1280, height: 900 });
  await valley.waitForFunction(() => {
    const m = window.__landscapeMetrics;
    return m?.ready && !m.loading;
  }, null, { timeout: 420_000, polling: 1000 });
  await valley.waitForTimeout(1500);
  await shot(valley, 'desktop-6-valley-finder');
  result.finderText = await valley.locator('.ls-finder').textContent();
  await valley.getByRole('button', { name: 'Take me there' }).click();
  await valley.waitForTimeout(4000);
  await shot(valley, 'desktop-7-valley-gift');
  result.finderAfter = await valley.locator('.ls-finder').textContent();
  await valley.close();

  const narrow = await open(browser, new URL(finder, GIFT_URL).href, { width: 390, height: 844 });
  await narrow.locator('.ls-finder').waitFor({ timeout: 120_000 });
  await narrow.waitForTimeout(5000);
  await shot(narrow, 'phone-valley-finder');
  await narrow.close();

  const cert = await open(browser, GIFT_URL, { width: 390, height: 844 });
  await ready(cert, 'Mia’s tree');
  await cert.waitForTimeout(3000);
  await shot(cert, 'phone-certificate');
  await cert.close();

  if (PHONE_URL) {
    const phone = await open(browser, PHONE_URL, { width: 390, height: 844 });
    await ready(phone);
    await phone.waitForTimeout(1000);
    await shot(phone, 'phone-1-design');
    await design(phone, 'An ancient, gnarled oak with a wide crown');
    await shot(phone, 'phone-2-grown');
    await face(phone, process.env.GIFT_PHONE_PHOTO);
    await shot(phone, 'phone-3-face');
    await phone.setViewportSize({ width: 375, height: 812 });
    await phone.waitForTimeout(700);
    await shot(phone, 'phone-4-narrow');
    await phone.getByRole('button', { name: 'Next: save' }).click();
    await phone.getByRole('checkbox').check();
    await phone.getByRole('button', { name: 'Plant my tree in the forest' }).click();
    const link = await phone.getByRole('link', { name: 'Find it in the Valley Forest' }).getAttribute('href');
    await shot(phone, 'phone-5-planted');
    const studioPhone = await studioLink(phone, link);
    await phone.close();
    await inStudio(browser, studioPhone, true);
    const clearing = await open(browser, new URL(link, PHONE_URL).href, { width: 390, height: 844 });
    await clearing.waitForFunction(() => {
      const m = window.__landscapeMetrics;
      return m?.ready && !m.loading;
    }, null, { timeout: 420_000, polling: 1000 });
    await clearing.getByRole('button', { name: 'Take me there' }).click();
    await clearing.waitForTimeout(4000);
    await shot(clearing, 'phone-6-valley');
    result.phoneFinder = await clearing.locator('.ls-finder').textContent();
    await clearing.close();
  }
} finally {
  await browser.close();
  console.log(JSON.stringify(result, null, 2));
}

if (errors.length) process.exitCode = 1;
