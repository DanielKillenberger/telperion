// Run after the site's Wasm builds. The native runner and the two browser
// pages share the checkout. Only the camera, light and tree settings change.
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright';
import { createServer } from 'vite';
import { digest } from './readme.mjs';

const dir = 'docs/readme', work = mkdtempSync(join(tmpdir(), 'gallery-'));
const file = name => join(work, name);
const run = (command, ...args) => execFileSync(command, args, { stdio: 'inherit' });
const pictures = {};
function webp(name, ...images) {
  const path = join(dir, name);
  run('magick', ...images, '-quality', '93', path);
  pictures[name] = digest(path);
}

function still(name, preset, seed, size, camera, sunAzimuth, sunElevation, family) {
  const scene = { sunAzimuth, sunElevation, sunRed: 5.2, sunGreen: 3.1, sunBlue: 1.4,
    skyZenithRed: 0.06, skyZenithGreen: 0.15, skyZenithBlue: 0.4, skyHorizonRed: 1,
    skyHorizonGreen: 0.68, skyHorizonBlue: 0.48, skyGlow: 1.6, hazeDistance: 900, volumetricFog: 0.08 };
  writeFileSync(file('family.json'), JSON.stringify(family));
  run('cargo', 'run', '--profile', 'ci', '-p', 'telperion-render', '--example', 'headless', '--',
    '--preset', preset, '--seed', String(seed), '--no-figure', '--size', size,
    '--camera', JSON.stringify(camera), '--scene', JSON.stringify(scene),
    '--family', file('family.json'), '--out', file(name));
}

function closeUps() {
  still('maple.png', 'japanese-maple', 5, '2000x850',
    { azimuth: 76, elevation: -19, distance: 3.4, targetHeight: 0.52, fov: 35 }, 218, 16, {});
  webp('maple.webp', file('maple.png'));

  still('flower.png', 'yoshino-cherry', 6, '2000x1140',
    { azimuth: 90, elevation: -10, distance: 3.4, targetHeight: 0.6, fov: 34 }, 240, 20,
    { age: 30, bloom: { petalody: 0.85, stamens: 26, petalLength: 0.019,
      flowering: 1, anthocyanin: 0.35, displayPhase: 0.255 } });
  still('cone.png', 'norway-spruce', 7, '2000x1140',
    { azimuth: 115, elevation: -4, distance: 1.9, targetHeight: 0.72, fov: 15 }, 155, 28,
    { age: 22, material: { fruitRed: 0.32, fruitGreen: 0.17, fruitBlue: 0.08 },
      bloom: { flowering: 1, florets: 1, rachis: 0, pedicel: 0.006, lasts: 0.05, stagger: 0,
        fruitSet: 1, ovaryExpansion: 1, ovaryElongation: 30, petals: 1, petalLength: 0.002,
        petalWidth: 0.002, stamens: 64, petalody: 1, axisGrowth: 1, persistence: 1.5, fruitRipening: 0.6,
        fruitHang: 0.4, stamenLength: 0.024, stamenWidth: 0.02, open: 45, displayPhase: 0.75 } });
  webp('details.webp', '(', file('flower.png'), '-crop', '850x540+123+5', '+repage', ')',
    '(', file('cone.png'), '-crop', '850x540+1000+15', '+repage', ')', '+append');
}
async function pages() {
  const server = await createServer({ configFile: 'vite.site.config.ts',
    server: { host: '127.0.0.1', port: 0, hmr: false } });
  await server.listen();
  const browser = await chromium.launch({ args: ['--enable-unsafe-webgpu', '--enable-features=Vulkan',
    '--use-angle=vulkan', '--disable-vulkan-surface', '--ignore-gpu-blocklist'] });
  try {
    const site = server.resolvedUrls.local[0];
    const page = await browser.newPage({ viewport: { width: 1760, height: 700 } });
    page.on('pageerror', e => console.error(e.message));
    await page.goto(site + 'three-forest.html?trees=0');
    await page.evaluate(async () => {
      const { camera, scene, controls, renderer, forest } = await window.forestPage;
      const { Fog, Matrix4 } = await import('/node_modules/three/build/three.module.js');
      renderer.setAnimationLoop(null);
      for (let i = 0; i < 800; i++) {
        const a = i * 2.4, r = 2.2 * Math.sqrt(i);
        forest.plant(i % 7, new Matrix4().makeRotationY(i).setPosition(r * Math.cos(a), 0, r * Math.sin(a)));
      }
      camera.position.set(-5, 17, 34);
      controls.target.set(0, 9, 0);
      controls.update();
      const sun = scene.children.find(light => light.isDirectionalLight);
      sun.color.set('#ffce90');
      sun.intensity = 7;
      sun.position.set(62, 35, 24);
      scene.background.set('#ffd69a');
      scene.fog = new Fog(scene.background, 13, 83);
      forest.update(camera, renderer.domElement.height, sun);
      renderer.render(scene, camera);
      document.querySelector('#status').hidden = true;
    });
    await page.screenshot({ path: file('forest.png') });
    webp('forest.webp', file('forest.png'));

    await page.setViewportSize({ width: 1100, height: 740 });
    await page.goto(site + 'tree/yoshino-cherry');
    await page.locator('.more-like:enabled').waitFor();
    const light = page.locator('[data-opens="light"]');
    await light.click();
    await page.getByRole('button', { name: 'Low sun', exact: true }).first().click();
    await light.click();
    await page.mouse.move(550, 370);
    await page.mouse.down();
    await page.mouse.move(570, 310, { steps: 5 });
    await page.mouse.up();
    await page.mouse.wheel(0, -275);
    await page.mouse.move(0, 0);
    await page.locator('.more-like:enabled').waitFor();
    await page.waitForTimeout(1200);
    await page.screenshot({ path: file('studio.png') });
    webp('studio.webp', file('studio.png'));
  } finally {
    await browser.close();
    await server.close();
  }
}

try {
  mkdirSync(dir, { recursive: true });
  closeUps();
  await pages();
  const { version } = JSON.parse(readFileSync('package.json'));
  writeFileSync(join(dir, 'gallery.json'), JSON.stringify({ version, pictures }, null, 2) + '\n');
} finally { rmSync(work, { recursive: true, force: true }); }
