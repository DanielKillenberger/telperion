/* One tree, a solid box inside its crown, a see-through pane before it and one behind it. */
export default async ({ page, shot }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async () => {
    const p = await nativePage; await p.grown; p.state.move = false; p.trees.wind.strength = 0;
    p.camera.position.set(-2, 4, 13); p.controls.target.set(0, 4, 0); p.controls.update();
    const [solid, front, behind] = p.boxes; solid.position.set(0.6, 4.5, 0.4);
    for (const [pane, x, z] of [[front, -1.5, 4], [behind, 1.8, -4]]) { pane.material = pane.material.clone(); pane.material.transparent = true; pane.material.opacity = 0.45; pane.castShadow = false; pane.scale.setScalar(1.8); pane.position.set(x, 4, z); }
  });
  await page.waitForTimeout(5000); await shot(process.env.NAME ?? 'panes');
  return page.evaluate(async () => (await nativePage).errors);
};
