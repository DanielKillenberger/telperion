/* R2, R3, R4: the wood once grown, from above, from the ground and at a box close up. */
export default async ({ page, shot }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  const grown = await page.evaluate(async () => { const p = await nativePage; await Promise.race([p.grown, new Promise(r => setTimeout(r, 540000))]); return { size: p.grove.size, ms: p.state.grownMs }; });
  await page.waitForTimeout(4000);
  await shot('high');
  await page.evaluate(async () => (await nativePage).look('ground'));
  await page.waitForTimeout(9000);
  await shot('ground');
  await page.waitForTimeout(700);
  await shot('ground-later');
  return page.evaluate(async grown => { const p = await nativePage; return { grown, stats: p.state.stats, errors: p.errors, failed: p.grove.failed, memory: JSON.parse(p.trees.forest.memoryJson()), frameError: p.trees.forest.frameError?.() ?? null }; }, grown);
};
