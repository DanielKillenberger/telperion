/* R1, R2 with one tree and one box: the box in, behind and before the crown. */
export default async ({ page, shot, errors }) => {
  await page.waitForTimeout(1500);
  await page.waitForFunction(() => globalThis.nativeState?.frames > 30, null, { timeout: 90000 })
    .catch(e => errors.push(String(e)));
  const put = async (name, x, y, z) => {
    await page.evaluate(async at => { const p = await nativePage; p.state.move = false; p.box.position.set(...at); }, [x, y, z]);
    await page.waitForTimeout(400);
    await shot(name);
  };
  await put('one-in-crown', 0.8, 3.2, 0);
  await put('one-behind', 0.3, 4, -4);
  await put('one-before', 0.3, 4, 4);
  return page.evaluate(async () => {
    const p = await nativePage;
    return { frames: p.state.frames, stats: p.state.stats, gpu: p.errors, features: [...p.trees.device.features] };
  });
};
