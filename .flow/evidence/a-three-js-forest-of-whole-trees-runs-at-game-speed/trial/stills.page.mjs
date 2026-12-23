/* Stills of a tree and its steps for a person to judge, over a pale sky: the
 * tree in full detail as a card draws it, the same drawn sharply, and the step
 * a game would draw there. The sun is behind the camera in the first three
 * columns and before it in the last three. One row a view. */
import { stage } from "/tests/browser/three-steps.page.mjs";

/** `heights`: the tree's height in pixels, one row each, drawn with the step
 * whose groups are at most 12 pixels wide; without them one row a step, its
 * groups exactly 12 pixels wide, up to `largest` pixels a side. */
export async function stills({ heights, fine = 16, largest = 900, ...tree }) {
  const { height, steps, whole, look, draw, dispose } = await stage(tree), rows = [];
  const views = heights
    ? heights.map(h => { const metre = h / height; return { metre, step: steps.find(s => s.error * metre <= 12) ?? steps.at(-1) }; })
    : steps.map(step => ({ metre: 12 / step.error, step }));
  for (const { metre, step } of views) {
    const size = look(0, 8, 1, metre);
    if (size > largest) break;
    const row = { size, step: step.error, pictures: [] };
    for (const side of [1, -1]) {
      look(0, 8, side, metre);
      row.pictures.push(draw(whole, size), draw(whole, size, fine), draw(step.parts, size));
    }
    rows.push(row);
  }
  dispose();
  const canvas = document.createElement("canvas"), on = canvas.getContext("2d");
  canvas.width = 6 * Math.max(...rows.map(r => r.size));
  canvas.height = rows.reduce((sum, r) => sum + r.size, 0);
  const sky = [0.485, 0.578, 0.672], code = v => 255 * Math.min(1, v) ** (1 / 2.2);
  on.fillStyle = `rgb(${sky.map(code)})`;
  on.fillRect(0, 0, canvas.width, canvas.height);
  let top = 0;
  for (const { size, pictures } of rows) {
    pictures.forEach((raw, k) => {
      const image = on.createImageData(size, size);
      for (let i = 0; i < size * size; i++) {
        const y = Math.floor(i / size), from = 4 * ((size - 1 - y) * size + i % size);
        for (let c = 0; c < 3; c++) image.data[4 * i + c] = code(raw[from + c] + sky[c] * (1 - raw[from + 3]));
        image.data[4 * i + 3] = 255;
      }
      on.putImageData(image, k * size, top);
    });
    top += size;
  }
  return { rows: rows.map(r => ({ size: r.size, step: r.step })), png: canvas.toDataURL("image/png") };
}
