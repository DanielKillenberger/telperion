/* The tree, a step as master draws it and the step with the near leaf's own
 * surface and turn, side by side: the whole light, and the mirrored alone. */
import { stage } from "/tests/browser/three-steps.page.mjs";
import { given, mode, saying } from "./parts.page.mjs";

export async function picture({ name, step = 0.28, wide = 3, gives, ...tree }) {
  const said = { api: "webgl", shadows: false, finest: 0.27, ...tree }, shots = [];
  for (const cured of [false, true]) {
    const made = await stage(said), { steps, whole, look, draw, dispose } = made;
    if (cured) await given(gives, made);
    const own = steps.find(s => Math.abs(s.error / step - 1) < 0.05), metre = 6 / own.error * wide, seen = new Set();
    for (const p of [...whole, ...own.parts]) p.traverse(o => {
      if (!o.isMesh) return;
      if (!seen.has(o.material)) { seen.add(o.material); saying(o.material); }
      const within = o.geometry.getAttribute("aWithin");
      if (within) { for (let i = 0; i < within.count; i++) within.array[4 * i + 3] = 127; within.needsUpdate = true; }
    });
    for (const m of [0, 1]) for (const [label, drawn, fine] of [...cured ? [] : [["tree", whole, 8]], [cured ? "step, cured" : "step, today", own.parts, 1]]) {
      mode.value = m;
      const size = look(0, 8, 1, metre), raw = await draw(drawn, size, fine);
      shots.push({ m, label, size, raw });
    }
    dispose();
  }
  const order = ["tree", "step, today", "step, cured"], size = Math.max(...shots.map(s => s.size)), top = 26;
  const canvas = Object.assign(document.createElement("canvas"), { width: 3 * size, height: 2 * (size + top) }), g = canvas.getContext("2d");
  g.fillStyle = "#101418"; g.fillRect(0, 0, canvas.width, canvas.height);
  for (const { m, label, size: own, raw } of shots) {
    const image = new ImageData(own, own), srgb = v => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
    for (let y = 0; y < own; y++) for (let x = 0; x < own; x++) {
      const from = 4 * ((own - 1 - y) * own + x), to = 4 * (y * own + x), rest = 1 - raw[from + 3];
      for (let c = 0; c < 3; c++) image.data[to + c] = srgb(Math.min(1, (m ? raw[from + 2] * 12 : raw[from + c] * 4) + rest * 0.006));
      image.data[to + 3] = 255;
    }
    g.putImageData(image, order.indexOf(label) * size, m * (size + top) + top);
    g.fillStyle = "#e8ecef"; g.font = "15px sans-serif";
    g.fillText(`${label}: ${m ? "mirrored sun alone, x12" : "all light, x4"}`, order.indexOf(label) * size + 8, m * (size + top) + 18);
  }
  return { pictures: { [name]: canvas.toDataURL("image/png") }, lines: [name] };
}
