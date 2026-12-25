/* GPU milliseconds a frame by pass label, from timestamps this script adds to
 * every pass; works on `three-native.html` and on `landscape.html` alike. */
const install = () => {
  const SLOTS = 4096;
  const probe = globalThis.__probe = { on: false, labels: [], frames: 0, device: null, set: null };
  const make = GPUDevice.prototype.createCommandEncoder;
  GPUDevice.prototype.createCommandEncoder = function (...a) { probe.device ??= this; return make.apply(this, a); };
  for (const kind of ['beginRenderPass', 'beginComputePass']) {
    const own = GPUCommandEncoder.prototype[kind];
    GPUCommandEncoder.prototype[kind] = function (desc) {
      if (probe.on && probe.labels.length * 2 < SLOTS) {
        const at = probe.labels.length * 2;
        probe.labels.push(`${desc?.label || 'three.js'}`);
        desc = Object.assign({}, desc, { timestampWrites: { querySet: probe.set, beginningOfPassWriteIndex: at, endOfPassWriteIndex: at + 1 } });
        if (kind === 'beginRenderPass') for (const k of ['colorAttachments', 'depthStencilAttachment']) if (desc[k] === undefined) delete desc[k];
      }
      return own.call(this, desc);
    };
  }
  globalThis.__passes = async frames => {
    const { device } = probe;
    probe.set = device.createQuerySet({ type: 'timestamp', count: SLOTS });
    probe.labels = [];
    const submit = device.queue.submit; let submitted = 0;
    probe.on = true;
    for (let i = 0; i < frames; i++) await new Promise(r => requestAnimationFrame(r));
    probe.on = false;
    await device.queue.onSubmittedWorkDone();
    const n = probe.labels.length * 2, size = n * 8;
    const a = device.createBuffer({ size, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC }), b = device.createBuffer({ size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST });
    const e = device.createCommandEncoder(); e.resolveQuerySet(probe.set, 0, n, a, 0); e.copyBufferToBuffer(a, 0, b, 0, size); device.queue.submit([e.finish()]);
    await b.mapAsync(GPUMapMode.READ);
    const t = new BigInt64Array(b.getMappedRange()), by = {};
    probe.labels.forEach((label, i) => { (by[label] ??= []).push(Number(t[2 * i + 1] - t[2 * i]) / 1e6); });
    const pictures = Math.max(1, by['forest selection and pack']?.length ?? 1, by['forest vegetation']?.length ?? 1);
    return { pictures, perPicture: Object.fromEntries(Object.entries(by).map(([k, v]) => [k, +(v.reduce((x, y) => x + y, 0) / pictures).toFixed(2)]).sort((x, y) => y[1] - x[1]).slice(0, 14)) };
  };
};
export default async ({ page, shot }) => {
  await page.evaluate(install);
  const landscape = (process.env.PAGE ?? '').startsWith('landscape');
  if (landscape) await page.waitForFunction(() => { const m = window.__landscapeMetrics; return m && m.ready && !m.loading && m.totalFrames >= 10; }, null, { timeout: 300000 });
  else { await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 }); await page.evaluate(async () => { const p = await nativePage; await p.grown; }); }
  const rows = [];
  for (const view of landscape ? ['tour 1', 'tour 2', 'tour 3', 'tour 4'] : ['high', 'ground']) {
    if (!landscape) await page.evaluate(async view => (await nativePage).look(view), view);
    await page.waitForTimeout(landscape ? 5000 : 9000);
    rows.push({ view, ...await page.evaluate(() => __passes(60)) });
    if (landscape) await shot(view.replace(' ', '-'));
  }
  return rows.map(r => JSON.stringify(r));
};
