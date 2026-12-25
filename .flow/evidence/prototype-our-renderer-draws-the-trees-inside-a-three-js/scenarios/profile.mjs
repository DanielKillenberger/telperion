/* Which functions the script spends its time in while trees are planted and removed. */
export default async ({ page }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async () => { const p = await nativePage; await p.grown; p.look('ground'); });
  await page.waitForTimeout(7000);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Profiler.enable'); await cdp.send('Profiler.setSamplingInterval', { interval: 500 }); await cdp.send('Profiler.start');
  await page.evaluate(async () => { const p = await nativePage; const ids = []; for (let i = 0; i < 20; i++) { ids.push(await p.grove.plant(p.seedling(8000 + i, 14 * Math.cos(i), 14 * Math.sin(i)))); await new Promise(r => setTimeout(r, 300)); } for (const id of ids) { p.grove.remove(id); await new Promise(r => setTimeout(r, 300)); } });
  const { profile } = await cdp.send('Profiler.stop');
  const ms = new Map(), nodes = new Map(profile.nodes.map(n => [n.id, n]));
  profile.samples.forEach((id, i) => { const { functionName, url } = nodes.get(id).callFrame; const k = `${functionName} ${url.split('/').pop().slice(0, 40)}`; ms.set(k, (ms.get(k) ?? 0) + profile.timeDeltas[i] / 1000); });
  return [...ms].sort((a, b) => b[1] - a[1]).slice(0, 22).map(([k, v]) => `${v.toFixed(0)} ms ${k.slice(0, 150)}`);
};
