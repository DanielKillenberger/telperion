/* Stills of a tree and its steps for a person to judge, over a pale sky: the
 * tree in full detail as a card draws it, the same drawn sharply, and the step
 * a game would draw there. The sun is behind the camera in the first three
 * columns and before it in the last three. One row a view. */
import { Color, Mesh, MeshStandardMaterial, PlaneGeometry, Vector3 } from "three";
import { LEAF_WORDS, leafScale, leafWords } from "telperion";
import { read, stage } from "/tests/browser/three-steps.page.mjs";

/** `heights`: the tree's height in pixels, one row each, drawn with the step
 * whose groups are at most `group` pixels wide; without them one row a step, its
 * groups exactly that, up to `largest` pixels a side. */
export async function stills({ heights, group = 6, fine = 16, largest = 900, ...tree }) {
  const { height, steps, whole, look, draw, dispose } = await stage(tree), rows = [];
  const views = heights
    ? heights.map(h => { const metre = h / height; return { metre, step: steps.find(s => s.error * metre <= group) ?? steps.at(-1) }; })
    : steps.map(step => ({ metre: group / step.error, step }));
  for (const { metre, step } of views) {
    const size = look(0, 8, 1, metre);
    if (size > largest) break;
    const row = { size, step: step.error, pictures: [] };
    for (const side of [1, -1]) {
      look(0, 8, side, metre);
      row.pictures.push(await draw(whole, size), await draw(whole, size, fine), await draw(step.parts, size));
    }
    rows.push(row);
  }
  dispose();
  return sheet(rows);
}

/** The rows of pictures over a pale sky, as one PNG. */
function sheet(rows) {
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
  return { rows: rows.map(({ pictures, ...r }) => r), png: canvas.toDataURL("image/png") };
}

/** The levels of the leaf's mesh, each with what the tree's largest leaf
 * strays on it, a hair over so that a level is picked by its own number. */
function strays({ foliage: { leaves, levels } }) {
  let largest = 0;
  for (let i = 0; i < leaves.length / LEAF_WORDS; i++) largest = Math.max(largest, leafScale(leafWords(leaves, i)));
  return levels.map(({ indices, error }) => ({ indices, error: error * largest * (1 + 1e-9) }));
}

/** The nearest views: a row for each level of the leaf's own mesh, seen where
 * it strays exactly `pixels`, on a window into the crown. */
export async function shoots({ pixels = 1, fine = 8, largest = 420, ...tree }) {
  const { output, extent, whole, near, look, draw, dispose } = await stage(tree), rows = [];
  const ladder = strays(output).filter(l => l.error > 0 && l.error < 1);
  for (const { error, indices } of ladder) {
    const metre = pixels / error, half = Math.min(extent, largest / 2 / metre);
    const size = look(0, 8, 1, metre, half), level = near(error);
    if (level.getObjectByName("foliage").geometry.index.count !== indices.length) throw Error(`the level of ${error} m is not the one drawn`);
    await level.ready;
    const row = { size, error, triangles: indices.length / 3, away: 1500 / metre, cover: [], light: [], full: [], pictures: [] };
    for (const side of [1, -1]) {
      look(0, 8, side, metre, half);
      const seen = [await draw(whole, size), await draw(whole, size, fine), await draw([level], size)], [full, sharp, own] = seen.map(raw => read(raw, size));
      row.pictures.push(...seen);
      row.cover.push(own.area / sharp.area); row.light.push(own.light / sharp.light); row.full.push(full.light / sharp.light);
    }
    level.dispose();
    rows.push(row);
  }
  dispose();
  return sheet(rows);
}

/** A walk to a tree's foot in `frames` pictures, `wide` by `high`, each step
 * and level changed at exactly the two limits: a group `group` pixels wide, a
 * leaf straying `leaf`. `keep` takes each picture as it is drawn. Where the drawing
 * changes, both are drawn from the same place and compared. */
export async function walk({ frames = 240, wide = 960, high = 720, from = 160, to = 6, group = 6, leaf = 1, ...tree }, keep) {
  const { height, extent, output, scene, camera, renderer, sun, steps, near, dispose } = await stage(tree);
  const ladder = strays(output).filter(l => l.error < 1), fov = 40, sky = new Color(0.485, 0.578, 0.672);
  const ground = new Mesh(new PlaneGeometry(4000, 4000).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x59633f, roughness: 1 }));
  ground.receiveShadow = true;
  scene.background = sky;
  scene.add(ground);
  sun.position.set(2, 2.4, 1).multiplyScalar(2 * extent).add(sun.target.position);
  renderer.setSize(wide, high);
  const levels = ladder.map(l => ({ name: `leaf ${(1000 * l.error).toFixed(1)} mm`, error: l.error }));
  const held = new Map(), changes = [];
  /** What is drawn where a metre spans `metre` pixels: a step while its
   * groups are small enough, then the tree at a level of its leaf. */
  const drawn = async metre => {
    const step = steps.find(s => s.error * metre <= group);
    if (step) return { name: `groups ${step.error} m`, parts: step.parts };
    const level = levels.find(l => l.error * metre <= leaf) ?? levels.at(-1);
    if (!held.has(level)) {
      // The one before stays for the comparison.
      while (held.size > 1) { const [old, t] = held.entries().next().value; t.dispose(); held.delete(old); }
      held.set(level, near(level.error));
      await held.get(level).ready;
    }
    return { name: level.name, parts: [held.get(level)] };
  };
  const canvas = new OffscreenCanvas(wide, high), on = canvas.getContext("2d", { willReadFrequently: true });
  const picture = parts => {
    scene.add(...parts);
    renderer.setRenderTarget(null);
    renderer.render(scene, camera);
    on.drawImage(renderer.domElement, 0, 0);
    scene.remove(...parts);
    return on.getImageData(0, 0, wide, high).data;
  };
  let last;
  for (let f = 0; f < frames; f++) {
    // Even steps of size on the screen, not of ground.
    const away = from * (to / from) ** (f / (frames - 1)), metre = high / 2 / Math.tan(fov * Math.PI / 360) / away;
    Object.assign(camera, { fov, aspect: wide / high, near: 0.1, far: 1000 }).updateProjectionMatrix();
    camera.position.set(away, 1.7, 0.3 * away).multiply(new Vector3(0.958, 1, 0.958));
    camera.lookAt(0, Math.min(height / 2, 1.7 + 0.3 * away), 0);
    const now = await drawn(metre);
    if (last && last.name !== now.name) {
      const [a, b] = [last.parts, now.parts].map(p => picture(p).slice());
      let off = 0, tree = 0, sum = [0, 0];
      for (let i = 0; i < a.length; i += 4) {
        const d = Math.abs(a[i + 1] - b[i + 1]);
        off += d; if (d > 0) { tree++; sum[0] += a[i + 1]; sum[1] += b[i + 1]; }
      }
      changes.push({ frame: f, away, from: last.name, to: now.name, meanChange: off / tree, brighter: sum[1] / sum[0] });
    }
    picture(now.parts);
    await keep(f, await canvas.convertToBlob({ type: "image/jpeg", quality: 0.95 }));
    last = now;
  }
  held.forEach(t => t.dispose());
  dispose();
  return { height, changes };
}
