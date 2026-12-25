/* Stills in time for a short clip: every picture is drawn for its own moment, so the clip is steady however fast the card is. Not a speed figure. */
export default async ({ page, out }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async () => { const p = await nativePage; await p.grown; p.look('ground'); document.querySelector('#status').style.display = 'none'; });
  await page.waitForTimeout(8000);
  const frames = Number(process.env.FRAMES ?? 300);
  for (let i = 0; i < frames; i++) {
    await page.evaluate(async ({ i, frames }) => {
      const p = await nativePage; p.renderer.setAnimationLoop(null);
      await p.trees.device.queue.onSubmittedWorkDone();
      const s = i / (frames - 1), ease = s * s * (3 - 2 * s);
      p.camera.position.set(1 + 14 * Math.sin(ease * 1.6), 1.7 + 60 * ease ** 3, 13 + 85 * ease ** 3);
      p.controls.target.set(-4 + 4 * ease, 4 * (1 - ease), -40 + 40 * ease);
      p.controls.update();
      p.picture(5000 + i * 1000 / 30);
      await p.trees.device.queue.onSubmittedWorkDone();
      await new Promise(r => requestAnimationFrame(r));
    }, { i, frames });
    await page.screenshot({ path: `${out}/${String(i).padStart(4, '0')}.jpg`, quality: 92, type: 'jpeg' });
  }
  return { frames, errors: await page.evaluate(async () => (await nativePage).errors) };
};
