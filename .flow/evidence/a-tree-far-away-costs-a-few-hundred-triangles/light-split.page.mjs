/* The page half of light-split.mjs: how much of what is seen is wood, and how
 * bright the leaves and the wood are apart, in the tree and in its steps. */
import { MeshBasicMaterial } from "three";
import { read, stage } from "/tests/browser/three-steps.page.mjs";

export async function split({ share = 1 / 8, dense = 240, sides = 8, lit = 4, shadows = true, ...tree }) {
  const { steps, whole, look, draw, dispose, height, extent } = await stage({ api: "webgl", shadows, ...tree }), report = [];
  const white = new MeshBasicMaterial({ color: 0xffffff }), black = new MeshBasicMaterial({ color: 0 });
  const woods = parts => { const found = []; for (const p of parts) p.traverse(o => { if (o.isMesh && !o.geometry.getAttribute("aAlong")) found.push(o); }); return found; };
  const names = woods(whole).map(o => `${o.name}:${o.geometry.index?.count / 3}`);
  for (const { error, parts } of steps.filter(s => s.error > share * height)) {
    const metre = 6 / error, fine = Math.max(1, Math.round(dense / metre)), row = { error, names, views: [] };
    for (const [above, side] of [[false, 1], [false, -1], [true, 1]]) {
      const sums = [];
      for (const [drawn, sharper] of [[whole, fine], [parts, 1], [parts, fine]]) {
        const s = { area: 0, wood: 0, leaf: 0, all: 0 }, own = woods(drawn === parts ? [parts[1]] : whole), kept = own.map(o => o.material);
        for (let k = 0; k < sides; k += sides / lit) {
          const size = look(k, sides, side, metre, extent, above);
          const shot = async m => { own.forEach((o, i) => o.material = m ?? kept[i]); const r = read(await draw(drawn, size, sharper), size); return [r.area, r.light * r.area]; };
          const [area, all] = await shot(), dark = (await shot(black))[1], lightest = (await shot(white))[1];
          s.area += area; s.all += all; s.leaf += dark; s.wood += lightest - dark;
        }
        own.forEach((o, i) => o.material = kept[i]);
        sums.push({ area: s.area, wood: s.wood / s.area, leafLight: s.leaf / (s.area - s.wood), woodLight: (s.all - s.leaf) / s.wood, light: s.all / s.area });
      }
      row.views.push(sums);
    }
    report.push(row);
  }
  dispose();
  return report;
}
