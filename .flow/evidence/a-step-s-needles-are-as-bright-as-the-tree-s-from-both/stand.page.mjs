/* Pictures of a stand, or of one tree, as a camera of 1080 rows and 45 degrees
 * sees it from `far` metres: in full, drawn sharply, and in the step a forest
 * draws there. The sun is behind the camera, before it, or looked at from above. */
import { stage } from "/tests/browser/three-steps.page.mjs";

const VIEWS = { behind: [1, false], ahead: [-1, false], above: [1, true] };
const STAND = [[0, 0, 0, 1], [6, 2, 2, 0.9], [-5.5, 3, 4, 1.05], [2.5, -6, 1, 0.8], [-4, -5, 5, 0.95]];

export async function stand({ name, far, views = Object.keys(VIEWS), trees = 5, half = 14, panel = 360, bright = 3, whole: full = true, ...tree }) {
  const { steps, whole, look, draw, dispose } = await stage({ tile: 4096, api: "webgl", ...tree }), pictures = {}, lines = [];
  const several = parts => STAND.slice(0, trees).flatMap(([x, z, turn, by]) => parts.map(part => {
    const one = part.clone();
    one.position.set(x, 0, z); one.rotation.y = turn; one.scale.setScalar(by);
    return one;
  }));
  for (const away of far) {
    const metre = 1080 / (2 * Math.tan(Math.PI / 8) * away), size = Math.min(half, panel / 2 / metre), fits = steps.filter(s => s.error * metre <= 6);
    const step = fits[0] ?? steps.at(-1), triangles = step.parts.map(p => p.geometry.index.count / 3);
    lines.push(`${name}, ${away} m: groups of ${step.error.toFixed(2)} m, ${triangles.join(" + ")} triangles`);
    for (const view of views) for (const [label, parts, fine] of [...full ? [["tree", whole, Math.max(1, Math.round(200 / metre))]] : [], ["step", step.parts, 1]]) {
      const [side, above] = VIEWS[view], edge = look(0, 8, side, metre, size, above), raw = await draw(several(parts), edge, fine);
      const small = Object.assign(document.createElement("canvas"), { width: edge, height: edge }), image = new ImageData(edge, edge);
      const srgb = v => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.min(1, v) ** (1 / 2.4) - 0.055), sky = [0.42, 0.52, 0.62];
      for (let y = 0; y < edge; y++) for (let x = 0; x < edge; x++) {
        const from = 4 * ((edge - 1 - y) * edge + x), to = 4 * (y * edge + x), rest = Math.max(0, 1 - raw[from + 3]);
        for (let c = 0; c < 3; c++) image.data[to + c] = srgb(raw[from + c] * bright + rest * sky[c]);
        image.data[to + 3] = 255;
      }
      small.getContext("2d").putImageData(image, 0, 0);
      const shown = Object.assign(document.createElement("canvas"), { width: panel, height: panel }), g = shown.getContext("2d");
      g.imageSmoothingEnabled = false;
      g.drawImage(small, 0, 0, panel, panel);
      pictures[`${name}-${away}-${view}-${label}.png`] = shown.toDataURL("image/png");
    }
  }
  dispose();
  return { pictures, lines };
}
