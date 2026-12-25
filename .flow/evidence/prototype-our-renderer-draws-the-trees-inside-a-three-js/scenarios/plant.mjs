/* R6: trees planted and removed while the pictures run, the same seed twice at the same place, and what each costs a picture. */
import { createHash } from 'node:crypto';
export default async ({ page, shot }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async PREP => {
    const p = await nativePage; await p.grown;
    p.look(PREP.view); if (PREP.heroes === 0) { p.trees.forest.setMaxHeroes(0); }
    // Every picture's gap and the script it took, with what happened in it.
    const log = globalThis.log = []; let last = performance.now(), script = 0;
    const own = p.picture;
    p.renderer.setAnimationLoop(now => { const n = p.state.frames, t = performance.now(); own(now); if (p.state.frames > n) { const end = performance.now(); log.push({ at: end, gap: end - last, script: end - t }); last = end; } });
  }, { view: process.env.VIEW ?? 'ground', heroes: Number(process.env.HEROES ?? 16) });
  await page.waitForTimeout(9000);
  const window_ = async (name, js) => page.evaluate(`(async () => {
    const p = await nativePage, from = performance.now(), events = [];
    ${js}
    await new Promise(r => setTimeout(r, 1500));
    const part = log.filter(l => l.at > from), sort = k => part.map(l => l[k]).sort((a, b) => a - b), q = (l, s) => +l[Math.min(l.length - 1, Math.floor(s * l.length))].toFixed(1);
    return { name: ${JSON.stringify(name)}, pictures: part.length, gapMedian: q(sort('gap'), .5), gapP99: q(sort('gap'), .99), gapWorst: q(sort('gap'), 1), scriptMedian: q(sort('script'), .5), scriptWorst: q(sort('script'), 1), over33: part.filter(l => l.gap > 33).length, events };
  })()`);
  const tree = '{ ...p.seedling(9001, 0, -2), preset: "european-beech", age: 40 }';
  const rows = [];
  rows.push(await window_('nothing planted', 'await new Promise(r => setTimeout(r, 6000));'));
  rows.push(await window_('20 planted, one every 300 ms', `
    globalThis.added = [];
    for (let i = 0; i < 20; i++) { const t = performance.now(), before = p.grove.plantingMs.length; const id = await p.grove.plant(p.seedling(8000 + i, 14 * Math.cos(i), 14 * Math.sin(i))); added.push(id); events.push([Math.round(performance.now() - t), +p.grove.plantingMs[before].toFixed(1)]); await new Promise(r => setTimeout(r, 300)); }`));
  rows.push(await window_('20 removed, one every 300 ms', `
    for (const id of added) { const t = performance.now(); p.grove.remove(id); events.push(+(performance.now() - t).toFixed(1)); await new Promise(r => setTimeout(r, 300)); }`));
  // The same seed, twice in the same place: still wind and boxes, then compare pixels.
  await page.evaluate(async () => { const p = await nativePage; p.trees.wind.strength = 0; p.state.move = false; });
  const look = async name => { await page.waitForTimeout(6000); const buffer = await page.screenshot(); await shot(name); return createHash('sha256').update(buffer).digest('hex').slice(0, 16); };
  const empty = await look('place-empty');
  await page.evaluate(`(async () => { const p = await nativePage; globalThis.one = await p.grove.plant(${tree}); })()`);
  const first = await look('planted-first');
  await page.evaluate(async () => { (await nativePage).grove.remove(one); });
  const gone = await look('removed');
  await page.evaluate(`(async () => { const p = await nativePage; globalThis.two = await p.grove.plant(${tree}); })()`);
  const again = await look('planted-again');
  return { rows, same: { empty, gone, first, again, placeTaken: await page.evaluate(() => one === two) }, errors: await page.evaluate(async () => (await nativePage).errors) };
};
