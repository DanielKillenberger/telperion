/* The page half of light.mjs: the mean light of the tree drawn sharply and of
 * its steps, each on its own scale, so that a change of either is told apart. */
import { MeshBasicMaterial, ShaderChunk } from "three";
import { read, stage } from "/tests/browser/three-steps.page.mjs";

/** `inside` reads every normal inside its triangle, by a swap in Three.js's own
 * WebGL shader, for a package that does not do so yet; `denses` are the pixels a metre the sharp tree is drawn at.
 * `sunny` and `sky` scale the two lights, `within` false leaves out the shade
 * inside a group, `open` stands every leaf under an open sky,
 * `bark` paints the wood white and the leaves black, `once` draws the
 * sharp tree for the coarsest step alone, and `part` draws the leaves or the wood alone. */
export async function light({ inside = false, denses = [240], pixels = 6, only, half, lit = 2, sunny = 1, sky = 1, within = true, open = false, bark = false, once = true, part, ...tree }) {
  if (inside) for (const [name, way] of [["normal_pars_vertex", "out"], ["normal_pars_fragment", "in"]])
    ShaderChunk[name] = ShaderChunk[name].replace("varying vec3 vNormal", `centroid ${way} vec3 vNormal`);
  const kept = {}, { steps, whole, look, draw, dispose, adapter, scene, sun } = await stage(tree), rows = [];
  sun.intensity *= sunny;
  scene.children.find(o => o.isHemisphereLight).intensity *= sky;
  if (!within) steps.forEach(s => s.parts[0].geometry.deleteAttribute("aWithin"));
  if (open) for (const o of [...whole[0].children, ...steps.flatMap(s => s.parts)]) {
    const { array } = o.geometry.attributes.aShade;
    for (let i = 0; i < array.length; i += 4) array[i] = 0;
  }
  if (bark) for (const o of [...whole[0].children, ...steps.flatMap(s => s.parts)]) {
    const { map, alphaTest, side } = o.material, wood = o.name.startsWith("wood") || steps.some(s => s.parts[1] === o);
    o.material = new MeshBasicMaterial({ map, alphaTest, side, color: wood ? 0xffffff : 0 });
  }
  // Only the leaves, or only the wood, seen and shading alike.
  if (part) for (const s of steps) s.parts = [s.parts[part === "leaves" ? 0 : 1]];
  if (part) whole[0].children.forEach(o => { o.visible = o.name.startsWith("wood") === (part !== "leaves"); });
  for (const { error, parts } of steps) {
    if (only && !only.some(e => Math.abs(e - error) < 0.01)) continue;
    const metre = pixels / error, row = { error, step: [], sharp: [], cover: [] };
    for (const side of [1, -1]) {
      const mean = async (drawn, fine) => {
        let sum = 0, area = 0;
        for (let k = 0; k < 8; k += 8 / lit) {
          const size = look(k, 8, side, metre, half), seen = read(await draw(drawn, size, fine), size);
          sum += seen.light / lit;
          area += seen.area / lit;
        }
        return [sum, area];
      };
      const [own, area] = await mean(parts, 1), sharp = [], cover = [];
      row.step.push(own);
      for (const dense of denses) {
        // Light holds from any distance; cover is of its own view, in square metres.
        const [l, a] = (once && kept[[side, dense]]) || await mean(whole, Math.max(1, Math.round(dense / metre))).then(([l, a]) => [l, a / metre ** 2]);
        kept[[side, dense]] = [l, a];
        sharp.push(l);
        cover.push(area / metre ** 2 / a);
      }
      row.sharp.push(sharp);
      row.cover.push(cover);
    }
    rows.push(row);
  }
  dispose();
  return { adapter, rows };
}
