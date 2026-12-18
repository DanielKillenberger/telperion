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

/** A shaded synthetic portrait drawn in the page: a stand-in selfie, so no real face is used. */
function portrait() {
  const c = document.createElement('canvas');
  c.width = 720; c.height = 900;
  const g = c.getContext('2d');
  const bg = g.createLinearGradient(0, 0, 0, 900);
  bg.addColorStop(0, '#9aa7b0'); bg.addColorStop(1, '#5d6870');
  g.fillStyle = bg; g.fillRect(0, 0, 720, 900);
  g.fillStyle = '#3b2a20';
  g.beginPath(); g.ellipse(360, 360, 230, 270, 0, 0, Math.PI * 2); g.fill();
  const skin = g.createRadialGradient(320, 380, 40, 360, 450, 260);
  skin.addColorStop(0, '#f1c9a8'); skin.addColorStop(0.7, '#d9a37f'); skin.addColorStop(1, '#a8714f');
  g.fillStyle = skin;
  g.beginPath(); g.ellipse(360, 470, 185, 240, 0, 0, Math.PI * 2); g.fill();
  g.fillStyle = '#3b2a20';
  g.beginPath(); g.ellipse(360, 270, 200, 95, 0, Math.PI, Math.PI * 2); g.fill();
  for (const x of [290, 430]) {
    g.fillStyle = 'rgba(90,50,30,0.35)';
    g.beginPath(); g.ellipse(x, 435, 52, 30, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#fbf7f2';
    g.beginPath(); g.ellipse(x, 440, 34, 17, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#3d2a1c';
    g.beginPath(); g.arc(x, 440, 13, 0, Math.PI * 2); g.fill();
    g.strokeStyle = '#3b2a20'; g.lineWidth = 11; g.lineCap = 'round';
    g.beginPath(); g.moveTo(x - 45, 392); g.quadraticCurveTo(x, 372, x + 45, 390); g.stroke();
  }
  g.strokeStyle = 'rgba(120,70,45,0.7)'; g.lineWidth = 7;
  g.beginPath(); g.moveTo(360, 450); g.lineTo(345, 540); g.quadraticCurveTo(360, 556, 382, 540); g.stroke();
  g.strokeStyle = '#8c3f35'; g.lineWidth = 12;
  g.beginPath(); g.moveTo(295, 612); g.quadraticCurveTo(360, 660, 425, 612); g.stroke();
  return new Promise((ok) => c.toBlob(async (b) => {
    const bytes = new Uint8Array(await b.arrayBuffer());
    let s = '';
    for (const v of bytes) s += String.fromCharCode(v);
    ok(btoa(s));
  }, 'image/png'));
}

const errors = [];
async function open(browser, url, viewport) {
  const page = await browser.newPage({ viewport });
  page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(`console.error: ${m.text()}`); });
  await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 30_000 });
  return page;
}
const shot = (page, name) => page.screenshot({ path: join(DIR, `${name}.png`) });
const idle = (page, ms = 240_000) => page.waitForFunction(() => !document.querySelector('.gift-busy'), null, { timeout: ms });

const ready = (page) => page.getByRole('heading', { name: 'Describe your favourite tree' }).waitFor({ timeout: 60_000 });

async function design(page, chip) {
  await page.getByRole('button', { name: chip }).click();
  await page.locator('.gift-busy').waitFor({ timeout: 10_000 });
  await idle(page);
  await page.waitForTimeout(1500);
}

async function face(page) {
  const png = Buffer.from(await page.evaluate(portrait), 'base64');
  await page.getByRole('button', { name: 'Next: your face on the trunk' }).click();
  await page.locator('input[type=file]:not([capture])').setInputFiles({ name: 'me.png', mimeType: 'image/png', buffer: png });
  await page.getByRole('button', { name: 'Look at the face' }).waitFor({ timeout: 20_000 });
  await page.waitForTimeout(800);
}

const browser = await chromium.launch({ headless: true, args: FLAGS });
const result = { stills: [], errors };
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
  await page.getByRole('button', { name: 'Next: plant it' }).click();
  await page.getByLabel('Your name (optional)').fill('Mia');
  await page.getByLabel('A dedication (optional)').fill('For the forest walks we never finished. Frohe Weihnachten!');
  await page.getByRole('checkbox').check();
  await page.getByRole('button', { name: 'Plant my tree in the forest' }).click();
  await page.getByRole('heading', { name: 'Mia’s tree' }).waitFor({ timeout: 60_000 });
  await page.waitForTimeout(1000);
  await shot(page, 'desktop-5-certificate');
  result.clue = await page.locator('.gift-clue').textContent().catch(() => null);
  const finder = await page.getByRole('link', { name: 'Help me find it' }).getAttribute('href');
  result.finder = finder;
  await page.close();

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
  await cert.getByRole('heading', { name: 'Mia’s tree' }).waitFor({ timeout: 60_000 });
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
    await face(phone);
    await shot(phone, 'phone-3-face');
    await phone.close();
  }
} finally {
  await browser.close();
  console.log(JSON.stringify(result, null, 2));
}
