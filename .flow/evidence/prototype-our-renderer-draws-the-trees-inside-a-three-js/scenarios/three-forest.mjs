/* `telperion/forest` on the same wood and views: GPU ms by pass and triangles. PAGE=three-forest.html, query wood=1000&api=webgpu */
import { readFileSync } from 'node:fs';
const src = readFileSync(new URL("./passes.mjs", import.meta.url), "utf8");
const install = src.slice(src.indexOf('const install = ') + 16, src.indexOf('\n};\n') + 2);
export default async ({ page, shot }) => {
  await page.evaluate(`(${install})()`);
  await page.waitForFunction(() => globalThis.forestPage, null, { timeout: 120000 });
  await page.evaluate(async () => { await forestPage; });
  const rows = [];
  for (const [w, h] of [[2560, 1440], [1920, 1080], [1280, 720], [640, 360]]) {
    await page.setViewportSize({ width: w, height: h });
    for (const [view, from, to] of [['high', [0, 95, 150], [0, 0, 0]], ['ground', [1, 1.7, 13], [-4, 4, -40]]]) {
      await page.evaluate(async ([from, to]) => { const p = await forestPage; p.camera.position.fromArray(from); p.controls.target.fromArray(to); p.controls.update(); }, [from, to]);
      await page.waitForTimeout(3000);
      const r = await page.evaluate(async () => { const r = await __passes(60); const p = await forestPage; return { ...r, triangles: p.renderer.info.render.triangles, size: [p.renderer.domElement.width, p.renderer.domElement.height] }; });
      rows.push({ view, size: r.size.join('x'), triangles: r.triangles, sum: +(Object.values(r.perPicture).reduce((a, b) => a + b, 0) * r.pictures / 60).toFixed(2), passes: Object.fromEntries(Object.entries(r.perPicture).map(([k, v]) => [k, +(v * r.pictures / 60).toFixed(2)])) });
      if (w === 2560) await shot(`forest-${view}`);
    }
  }
  return rows.map(r => JSON.stringify(r));
};
