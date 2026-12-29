/* How bright every step of a tree is beside the tree, with the sun behind the
 * camera, before it, and seen from above: each the mean of a few seeds, with
 * the lowest and the highest of them. */
import { read, stage } from "/tests/browser/three-steps.page.mjs";

const VIEWS = [[1, false], [-1, false], [1, true]];
export async function light({ seeds = [0, 1, 2], sides = 4, dense = 240, ...tree }) {
  const all = new Map(), triangles = new Map();
  for (const seed of seeds) {
    const { steps, whole, look, draw, dispose } = await stage({ tile: 4096, ...tree, seed });
    const seen = async (drawn, metre, fine, [side, above]) => {
      let sum = 0;
      for (let k = 0; k < sides; k++) sum += read(await draw(drawn, look(k, sides, side, metre, undefined, above), fine), look(k, sides, side, metre, undefined, above)).light;
      return sum / sides;
    };
    // The tree from as far as its middle step: its light hangs on that by less than a percent.
    const middle = 6 / steps[steps.length >> 1].error, own = [];
    for (const view of VIEWS) own.push(await seen(whole, middle, Math.max(1, Math.round(dense / middle)), view));
    for (const { error, far, parts } of steps) {
      const name = `${error.toFixed(2)} m${far ? ", far" : ""}`, row = [];
      for (const [v, view] of VIEWS.entries()) row.push(await seen(parts, 6 / error, 1, view) / own[v]);
      all.set(name, [...all.get(name) ?? [], row]);
      triangles.set(name, parts.map(p => p.geometry.index.count / 3).join(" + "));
    }
    dispose();
  }
  const say = values => `${(values.reduce((a, b) => a + b) / values.length).toFixed(3)} (${Math.min(...values).toFixed(2)}-${Math.max(...values).toFixed(2)})`;
  return [...all].sort(([a], [b]) => parseFloat(b) - parseFloat(a)).map(([name, rows]) => `${name.padEnd(12)} n${rows.length}  behind ${say(rows.map(r => r[0]))}  ahead ${say(rows.map(r => r[1]))}  above ${say(rows.map(r => r[2]))}  ${triangles.get(name)}`);
}
