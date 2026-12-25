/* Where a picture's time goes: each part finished on the card before the next begins, then the same with one thing taken away at a time. */
export default async ({ page }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async () => { const p = await nativePage; await p.grown; });
  const measure = name => page.evaluate(async name => {
    const p = await nativePage, { queue } = p.trees.device, done = () => queue.onSubmittedWorkDone();
    p.renderer.setAnimationLoop(null); await done();
    const parts = { cast: [], trees: [], game: [], treesScript: [], whole: [] };
    for (let i = -30; i < 150; i++) {
      const now = performance.now(), t = [now];
      p.camera.position.x += 0.02 * Math.sin(i / 40);
      p.grove.tend(false); p.trees.light(p.sun, p.sky); p.trees.aim(p.camera);
      if (p.trees.wind.strength > 0) p.trees.forest.setWindTime(now / 1000);
      p.trees.shade?.cast(p.scene); await done(); t.push(performance.now());
      p.state.stats = JSON.parse(p.trees.forest.draw()); t.push(performance.now()); await done(); t.push(performance.now());
      p.trees.picture.show(p.trees.forest.picture());
      p.renderer.render(p.scene, p.camera); await done(); t.push(performance.now());
      if (i < 0) continue;
      parts.cast.push(t[1] - t[0]); parts.treesScript.push(t[2] - t[1]); parts.trees.push(t[3] - t[1]); parts.game.push(t[4] - t[3]); parts.whole.push(t[4] - t[0]);
    }
    const row = { name };
    for (const [k, v] of Object.entries(parts)) { v.sort((a, b) => a - b); row[k] = [v[75], v[148]].map(x => +x.toFixed(1)); }
    const s = p.state.stats; return { ...row, hero: s.hero, mid: s.mid, far: s.far, tris: s.triangles, fol: s.foliageInstances, draws: s.drawCalls, cached: s.shadowCached };
  }, name);
  const set = async (js) => { await page.evaluate(`(async () => { const p = await nativePage; ${js}; p.renderer.setAnimationLoop(p.picture); })()`); await page.waitForTimeout(5000); };
  const rows = [];
  for (const view of ['high', 'ground']) {
    await set(`p.look('${view}')`); await page.waitForTimeout(6000); rows.push(await measure(view));
    await set('p.trees.wind.strength = 0'); rows.push(await measure(view + ', no wind'));
    await set('p.trees.wind.strength = 0; p.trees.forest.setMaxHeroes(0)'); rows.push(await measure(view + ', no wind, no heroes'));
    await set('p.trees.wind.strength = 0.5; p.trees.forest.setMaxHeroes(0)'); rows.push(await measure(view + ', wind, no heroes'));
    await set('p.trees.forest.setMaxHeroes(16)');
  }
  return rows.map(r => JSON.stringify(r));
};
