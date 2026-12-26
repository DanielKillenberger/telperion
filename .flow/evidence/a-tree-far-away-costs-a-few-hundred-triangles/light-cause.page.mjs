/* The page half of light-cause.mjs: the light of the leaves alone, sun against
 * the viewer, with one cause of darkness after another taken away. */
import { MeshBasicMaterial } from "three";
import { read, stage } from "/tests/browser/three-steps.page.mjs";

export async function cause({ share = 0.03, dense = 240, sides = 8, lit = 4, ...tree }) {
  const out = [], black = new MeshBasicMaterial({ color: 0 });
  for (const shadows of [true, false]) for (const [name, open, sky, round] of [["as it is", false, false], ["all sun through", true, false], ["and all sky", true, true]]) {
    const { steps, whole, look, draw, dispose, height, extent, scene } = await stage({ api: "webgl", shadows, ...tree });
    for (const p of [...whole, ...steps.flatMap(s => s.parts)]) p.traverse(o => {
      if (!o.isMesh) return;
      const shade = o.geometry.getAttribute("aShade"), within = o.geometry.getAttribute("aWithin");
      if (!o.geometry.getAttribute("aAlong") && !within) o.material = black;
      if (sky && shade) for (let i = 0; i < shade.count; i++) shade.array[4 * i] = 0;
      if (open && within) for (let i = 0; i < within.count; i++) within.array[4 * i + 3] = 127;
    });
    for (const { error, parts } of steps.filter(s => s.error > share * height)) for (const side of [1, -1]) {
      const metre = 6 / error, fine = Math.max(1, Math.round(dense / metre)), sums = [[0, 0], [0, 0]];
      for (let k = 0; k < sides; k += sides / lit) {
        const size = look(k, sides, side, metre, extent);
        const a = read(await draw(whole, size, fine), size), b = read(await draw(parts, size), size);
        sums[0][0] += a.light * a.area; sums[0][1] += a.area; sums[1][0] += b.light * b.area; sums[1][1] += b.area;
      }
      out.push(`${shadows ? "shadows" : "none   "} ${side > 0 ? "with   " : "against"} ${name.padEnd(16)} ${error.toFixed(2)} m tree ${(sums[0][0] / sums[0][1]).toFixed(4)} step ${(sums[1][0] / sums[1][1]).toFixed(4)} ratio ${(sums[1][0] / sums[1][1] / sums[0][0] * sums[0][1]).toFixed(3)}`);
    }
    dispose();
  }
  return out;
}
