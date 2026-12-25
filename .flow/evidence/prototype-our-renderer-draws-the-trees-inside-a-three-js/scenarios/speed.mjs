/* R5: whole pictures, Three.js and shadows included, one after another: from
 * the first line of script to the card having finished. The camera turns, the
 * wind blows and the boxes move. SIZES, FRAMES, VIEWS in the environment. */
import { execSync } from 'node:child_process';
const card = () => execSync('nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader,nounits').toString().trim();
/** Megabytes the browser and its workers hold in this job's scope. */
const memory = () => Math.round(Number(execSync('cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.current').toString()) / 1e6);
export default async ({ page }) => {
  const before = card(), load = execSync('cut -d" " -f1-3 /proc/loadavg').toString().trim();
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  const grown = await page.evaluate(async () => { const p = await nativePage; await p.grown; return p.state.grownMs; });
  if (process.env.HEROES) await page.evaluate(async n => { const f = (await nativePage).trees.forest; f.setTierPolicy(n, 220, 150, 0.3, 0.08); f.enableSmoothTransitions(); }, Number(process.env.HEROES));
  const grownMB = memory(), rows = [];
  for (const size of (process.env.SIZES ?? '1920x1080,2560x1440').split(',')) {
    const [width, height] = size.split('x').map(Number);
    await page.setViewportSize({ width, height });
    for (const view of (process.env.VIEWS ?? 'high,ground').split(',')) {
      await page.evaluate(async view => { (await nativePage).look(view); }, view);
      await page.waitForTimeout(9000);
      rows.push({ size, view, card: card(), ...await page.evaluate(async frames => {
        const p = await nativePage, { queue } = p.trees.device;
        p.renderer.setAnimationLoop(null);
        await queue.onSubmittedWorkDone();
        const whole = [], script = [], from = p.camera.position.clone(), to = p.controls.target.clone();
        for (let i = -60; i < frames; i++) {
          // A slow turn about the wood, or on the spot for a player.
          const a = 0.35 * Math.sin(i / 240);
          if (from.y > 20) p.camera.position.copy(from).applyAxisAngle({ x: 0, y: 1, z: 0 }, a);
          else { const d = to.clone().sub(from).applyAxisAngle({ x: 0, y: 1, z: 0 }, a); p.controls.target.copy(from).add(d); }
          p.controls.update();
          const t0 = performance.now();
          const drawn = p.state.frames;
          p.picture(t0);
          const t1 = performance.now();
          await queue.onSubmittedWorkDone();
          const t2 = performance.now();
          if (p.state.frames === drawn) throw Error('a picture was skipped');
          if (i >= 0) { whole.push(t2 - t0); script.push(t1 - t0); }
        }
        p.renderer.setAnimationLoop(p.picture);
        const at = (list, share) => +[...list].sort((a, b) => a - b)[Math.min(list.length - 1, Math.floor(share * list.length))].toFixed(1);
        const { hero, mid, far, culled, triangles, foliageInstances } = p.state.stats;
        return { frames, median: at(whole, 0.5), p99: at(whole, 0.99), worst: at(whole, 1), scriptMedian: at(script, 0.5), scriptP99: at(script, 0.99), hero, mid, far, culled, triangles, foliageInstances };
      }, Number(process.env.FRAMES ?? 600)) });
    }
  }
  const end = await page.evaluate(async () => { const p = await nativePage; return { trees: p.grove.size, forestBytes: p.trees.forest.gpuBytes(), planting: p.grove.plantingMs.length && Math.max(...p.grove.plantingMs), pageHeap: performance.memory?.usedJSHeapSize, errors: p.errors }; });
  return { load, browserMB: memory(), loadAfter: execSync('cut -d" " -f1-3 /proc/loadavg').toString().trim(), before, grownMs: grown, grownMB, rows, ...end };
};
