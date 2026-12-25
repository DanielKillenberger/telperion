/* R3: one tree and one box. The box stands between the sun and the tree, first casting, then not; then the tree shades the box. */
export default async ({ page, shot }) => {
  await page.waitForFunction(() => globalThis.nativeState, null, { timeout: 120000 });
  await page.evaluate(async () => {
    const p = await nativePage; await p.grown; p.state.move = false; p.trees.wind.strength = 0;
    p.camera.position.set(-6, 5, 15); p.controls.target.set(0, 4, 0); p.controls.update();
    const to = p.sun.position.clone().normalize();
    p.boxes[0].scale.setScalar(2); p.boxes[0].position.copy(to.multiplyScalar(6)).add({ x: 0, y: 2.5, z: 0 });
    window.at = p.boxes[0].position.clone();
  });
  await page.waitForTimeout(5000); await shot('box-shades-tree');
  await page.evaluate(async () => { (await nativePage).boxes[0].castShadow = false; });
  await page.waitForTimeout(800); await shot('box-casts-nothing');
  await page.evaluate(async () => { const p = await nativePage; const b = p.boxes[0]; b.castShadow = true; const to = p.sun.position.clone().normalize(); b.position.set(-to.x * 3, 1.2, -to.z * 3); });
  await page.waitForTimeout(800); await shot('tree-shades-box');
  return page.evaluate(async () => { const p = await nativePage; return { errors: p.errors, lights: Array.from(p.trees.forest.lights()).slice(32) }; });
};
