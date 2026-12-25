/* The obvious settings one after another, from the high camera, at the size SIZE names. */
import { readFileSync } from 'node:fs';
const install = readFileSync(new URL('./passes.mjs', import.meta.url), 'utf8').match(/const install = (\(\) => \{[\s\S]*?\n\});/)[1];
export default async ({ page, shot }) => {
  await page.evaluate(`(${install})()`);
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async () => { const p = await nativePage; await p.grown; });
  const tries = [
    ['as the landscape page', ''],
    ['8 heroes', 'f.setTierPolicy(8, 220, 150, 0.3, 0.08); f.enableSmoothTransitions()'],
    ['no heroes', 'f.setTierPolicy(0, 220, 150, 0.3, 0.08); f.enableSmoothTransitions()'],
    ['no heroes, half the leaves', 'f.setTierPolicy(0, 220, 150, 0.15, 0.04); f.enableSmoothTransitions()'],
    ['no heroes, a quarter of the leaves', 'f.setTierPolicy(0, 220, 150, 0.075, 0.02); f.enableSmoothTransitions()'],
    ['no heroes, a quarter of the leaves, calm', 'p.trees.wind.strength = 0'],
  ];
  const rows = [];
  for (const [name, js] of tries) {
    await page.evaluate(`(async () => { const p = await nativePage, f = p.trees.forest; ${js} })()`);
    await page.waitForTimeout(4000);
    const got = await page.evaluate(async () => {
      const p = await nativePage, from = p.camera.position.clone();
      let i = 0;
      const turn = setInterval(() => { p.camera.position.copy(from).applyAxisAngle({ x: 0, y: 1, z: 0 }, 0.2 * Math.sin(i++ / 60)); p.controls.update(); }, 15);
      const r = await __passes(90);
      clearInterval(turn); p.camera.position.copy(from); p.controls.update();
      return { sum: +Object.values(r.perPicture).reduce((a, b) => a + b, 0).toFixed(1), ...r.perPicture, leaves: p.state.stats.foliageInstances };
    });
    rows.push({ name, ...got });
    await shot(`remedy-${rows.length}`);
  }
  return rows.map(r => JSON.stringify(r));
};
