/* R1: 60 seconds with a moving box and two resizes; every GPU error is listed. Then leaf edges close up. */
export default async ({ page, shot }) => {
  await page.waitForFunction(() => globalThis.nativeState?.frames > 30, null, { timeout: 600000 });
  await page.waitForTimeout(20000);
  await page.setViewportSize({ width: 900, height: 700 });
  await page.waitForTimeout(20000);
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.waitForTimeout(20000);
  await page.evaluate(async () => {
    const p = await nativePage;
    p.state.move = false;
    p.box?.position.set(1.2, 3.6, -0.6);
    p.camera.position.set(1.6, 3.8, 2.6);
    p.controls.target.set(1.2, 3.6, 0);
    p.controls.update();
  });
  await page.waitForTimeout(1500);
  await shot('edges-close');
  return page.evaluate(async () => { const p = await nativePage; return { frames: p.state.frames, gpu: p.errors, frameError: p.trees.forest.frameError?.() ?? null }; });
};
