/* What the page's thread does in its slowest pictures while the camera turns
 * over the finished wood. HEROES as in speed.mjs. */
export default async ({ page }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async n => { const p = await nativePage; await p.grown; const f = p.trees.forest; f.setTierPolicy(n, 220, 150, 0.3, 0.08); f.enableSmoothTransitions(); p.look('high'); }, Number(process.env.HEROES ?? 16));
  await page.waitForTimeout(9000);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Profiler.enable'); await cdp.send('Profiler.setSamplingInterval', { interval: 250 }); await cdp.send('Profiler.start');
  const script = await page.evaluate(async () => {
    const p = await nativePage, { queue } = p.trees.device, from = p.camera.position.clone(), ms = [];
    p.renderer.setAnimationLoop(null);
    globalThis.slowPicture = f => f(); globalThis.quickPicture = f => f();
    for (let i = 0; i < 600; i++) {
      p.camera.position.copy(from).applyAxisAngle({ x: 0, y: 1, z: 0 }, 0.35 * Math.sin(i / 240)); p.controls.update();
      const t = performance.now(); p.picture(t); ms.push([t, performance.now() - t]);
      await queue.onSubmittedWorkDone();
    }
    return ms.map(([, d]) => +d.toFixed(1));
  });
  const { profile } = await cdp.send('Profiler.stop');
  const nodes = new Map(profile.nodes.map(n => [n.id, n])), up = new Map();
  profile.nodes.forEach(n => n.children?.forEach(c => up.set(c, n.id)));
  const name = id => nodes.get(id).callFrame.functionName;
  const inPicture = id => { for (let i = id; i; i = up.get(i)) if (name(i) === 'picture') return true; return false; };
  const slow = new Map(), all = new Map(); let run = [], total = 0;
  const flush = () => { if (total > 12) run.forEach(([k, v]) => slow.set(k, (slow.get(k) ?? 0) + v)); run.forEach(([k, v]) => all.set(k, (all.get(k) ?? 0) + v)); run = []; total = 0; };
  profile.samples.forEach((id, i) => { const v = profile.timeDeltas[i] / 1000; if (inPicture(id)) { run.push([name(id), v]); total += v; } else flush(); });
  flush();
  const top = m => [...m].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([k, v]) => `${v.toFixed(0)} ms ${k.slice(0, 130)}`);
  return { over8: script.filter(d => d > 8).length, over16: script.filter(d => d > 16).length, spikes: script.map((d, i) => [i, d]).filter(([, d]) => d > 12).map(([i, d]) => `${i}:${d}`).join(' '), slow: top(slow), all: top(all) };
};
