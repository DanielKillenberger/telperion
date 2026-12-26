/* The page half of far-sheet.mjs: what a tree and its coarsest steps look like
 * where each step is drawn, and how far they stray, from eight sides and from
 * above. */
import { read, stage } from "/tests/browser/three-steps.page.mjs";

const GROUND = [0.13, 0.17, 0.07], shown = v => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);

/** A picture of premultiplied linear light over the ground, `by` times as large. */
function picture(raw, size, by) {
  const small = new OffscreenCanvas(size, size), data = new ImageData(size, size);
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const from = 4 * ((size - 1 - y) * size + x), to = 4 * (y * size + x);
    for (let c = 0; c < 3; c++) data.data[to + c] = shown(Math.min(1, raw[from + c] + GROUND[c] * (1 - raw[from + 3])));
    data.data[to + 3] = 255;
  }
  small.getContext("2d").putImageData(data, 0, 0);
  const large = new OffscreenCanvas(size * by, size * by), context = large.getContext("2d");
  context.imageSmoothingEnabled = false;
  context.drawImage(small, 0, 0, size * by, size * by);
  return large;
}

/** Strays of the steps wider than `share` of the tree, and a row of pictures of the last `drawn`. */
export async function far({ share = 1 / 8, dense = 240, tall = 160, sides = 8, lit = 4, ...tree }) {
  const { steps, whole, look, draw, dispose, height, extent } = await stage({ api: "webgl", ...tree }), report = [], rows = [];
  const across = Math.max(height, extent), views = [...Array(sides).keys()].map(k => [k, false]).concat([[0, true], [2, true]]);
  for (const { error, parts } of steps.filter(s => s.error > share * height)) {
    const metre = 6 / error, fine = Math.max(1, Math.round(dense / metre)), half = Math.max(1, Math.round(120 / metre));
    const row = { error, tall: height * metre, crown: parts[0].geometry.index.count / 3, wood: parts[1].geometry.index.count / 3, cover: [], above: [], top: 0, outline: 0, outlineAbove: 0, light: [], full: [] };
    for (const [k, above] of views) {
      const size = look(k, sides, 1, metre, extent, above);
      const a = read(await draw(whole, size), size), b = read(await draw(parts, size), size), own = read(await draw(whole, size, half), size);
      row[above ? "above" : "cover"].push(b.area / own.area);
      const ends = own.rows.flatMap((r, y) => r && b.rows[y] ? r.map((x, i) => Math.abs(x - b.rows[y][i])) : []);
      const off = ends.reduce((sum, x) => sum + x, 0) / ends.length;
      if (above) row.outlineAbove = Math.max(row.outlineAbove, off);
      else { row.outline = Math.max(row.outline, off); row.top = Math.max(row.top, Math.abs(own.top - b.top)); }
    }
    for (const [above, side] of [[false, 1], [false, -1], [true, 1], [true, -1]]) {
      const sum = [0, 0, 0];
      for (let k = 0; k < sides; k += sides / lit) {
        const size = look(k, sides, side, metre, extent, above);
        sum[0] += read(await draw(whole, size, fine), size).light;
        sum[1] += read(await draw(parts, size), size).light;
        sum[2] += read(await draw(whole, size), size).light;
      }
      row.light.push(sum[1] / sum[0]);
      row.full.push(sum[2] / sum[0]);
    }
    report.push(row);
    // The tree drawn sharply, the tree in the same pixels, the step.
    for (const [above, side] of [[false, 1], [false, -1], [true, 1]]) {
      const size = look(1, sides, side, metre, extent, above), by = Math.max(1, Math.round(tall / size));
      rows.push({ error, tiles: [picture(await draw(whole, size, fine), size, by), picture(await draw(whole, size), size, by), picture(await draw(parts, size), size, by)] });
    }
  }
  dispose();
  const wide = Math.max(...rows.map(r => r.tiles[0].width)), sheet = new OffscreenCanvas(9 * (wide + 6), report.length * (wide + 26)), context = sheet.getContext("2d");
  context.fillStyle = "#111"; context.fillRect(0, 0, sheet.width, sheet.height);
  context.fillStyle = "#eee"; context.font = "13px sans-serif";
  rows.forEach(({ tiles }, i) => {
    const line = Math.floor(i / 3), at = 3 * (i % 3), r = report[line], y = line * (wide + 26);
    if (at === 0) context.fillText(`${tree.presetId} ${tree.age}: groups ${r.error.toFixed(2)} m, tree ${r.tall.toFixed(0)} px tall, ${r.crown}+${r.wood} triangles. Three times [tree sharp | tree in these pixels | step]: sun behind, against, from above`, 4, y + 14);
    tiles.forEach((t, k) => context.drawImage(t, (at + k) * (wide + 6), y + 20));
  });
  const bytes = new Uint8Array(await (await sheet.convertToBlob({ type: "image/png" })).arrayBuffer());
  let text = ""; for (const b of bytes) text += String.fromCharCode(b);
  return { report, sheet: btoa(text) };
}
