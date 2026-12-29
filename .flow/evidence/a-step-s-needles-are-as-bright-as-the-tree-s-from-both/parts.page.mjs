/* What the light of a tree's leaves and of a step's is made of, term by term:
 * the shader says each instead of the colour it draws. */
import { BufferAttribute, DoubleSide, MeshStandardMaterial, Vector3 } from "three";
import { bakeMaps } from "telperion";
import { applied, lightTree } from "../../../packages/three/light.ts";
import { bare } from "../../../packages/three/surface.ts";
import { stage } from "/tests/browser/three-steps.page.mjs";

/** How far the smooth normals of a leaf's finest mesh turn from its faces, as
 * the turn at the edges of a strip whose own turn evenly across it. */
export function turned({ positions, indices }) {
  const P = i => new Vector3().fromArray(positions, 3 * i), smooth = Array.from({ length: positions.length / 3 }, () => new Vector3()), faces = [];
  for (let i = 0; i < indices.length; i += 3) {
    const t = [...indices.subarray(i, i + 3)], [a, b, c] = t.map(P), n = b.sub(a).cross(c.sub(a));
    faces.push([t, n]);
    for (const v of t) smooth[v].add(n);
  }
  for (const n of smooth) n.normalize();
  let sum = 0, all = 0;
  for (const [t, n] of faces) {
    const area = n.length(), f = n.clone().normalize();
    if (!area) continue;
    // The mean over a few points of the face.
    for (const w of [[1, 1, 1], [4, 1, 1], [1, 4, 1], [1, 1, 4]]) {
      const own = new Vector3();
      t.forEach((v, k) => own.addScaledVector(smooth[v], w[k]));
      sum += area * own.normalize().dot(f); all += area;
    }
  }
  const mean = sum / all;
  let low = 1e-3, high = 1.5;
  for (let k = 0; k < 40; k++) { const b = (low + high) / 2, of = Math.asinh(Math.tan(b)) / Math.tan(b); if (of > mean) low = b; else high = b; }
  return { mean, edge: low };
}
/** Turns the normals of every strip of `g` out by `edge` at its two sides. */
function round(g, edge) {
  const p = g.getAttribute("position").array, n = g.getAttribute("normal").array, index = g.index.array, on = new Int32Array(p.length / 3).map((_, v) => v);
  for (let more = true; more;) { more = false; for (let i = 0; i < index.length; i += 3) { const l = Math.min(on[index[i]], on[index[i + 1]], on[index[i + 2]]); for (let k = 0; k < 3; k++) if (on[index[i + k]] !== l) { on[index[i + k]] = l; more = true; } } }
  const parts = new Map();
  on.forEach((o, v) => parts.set(o, [...parts.get(o) ?? [], v]));
  for (const own of parts.values()) {
    const at = own.map(v => new Vector3().fromArray(p, 3 * v)), mid = at.reduce((s, a) => s.add(a), new Vector3()).multiplyScalar(1 / own.length);
    let axis = new Vector3();
    for (const a of at) for (const b of at) if (a.distanceToSquared(b) > axis.lengthSq()) axis.copy(a).sub(b);
    // Along the strip: its longest edge would be its diagonal, so halve the two ends.
    const ends = at.map(a => a.clone().sub(mid)), end = ends.filter(a => a.dot(axis) > 0).reduce((s, a) => s.add(a), new Vector3()), start = ends.filter(a => a.dot(axis) <= 0).reduce((s, a) => s.add(a), new Vector3());
    axis = end.sub(start).normalize();
    const look = new Vector3(n[4 * own[0]], n[4 * own[0] + 1], n[4 * own[0] + 2]), side = axis.clone().cross(look).normalize();
    const most = Math.max(...ends.map(a => Math.abs(a.dot(side))), 1e-9);
    own.forEach((v, k) => {
      const own = new Vector3(n[4 * v], n[4 * v + 1], n[4 * v + 2]).normalize().applyAxisAngle(axis, edge * ends[k].dot(side) / most);
      own.toArray().forEach((c, i) => n[4 * v + i] = Math.round(127 * c));
    });
  }
  g.getAttribute("normal").needsUpdate = true;
}

/** The steps' leaves with what `gives` of the near leaf's own surface: its
 * `skin` (the mirror, the roughness and the mean of its maps), and `front`,
 * that a strip of round needles shows no underside. */
export async function given({ skin, front, turn }, { family, output, steps }) {
  const m = applied(family), geometries = steps.map(s => s.parts[0].geometry);
  if (front) for (const g of geometries) {
    const at = new Float32Array(3 * g.getAttribute("position").count);
    for (let v = 0; v < at.length; v += 3) at[v + 2] = 0.25;
    g.setAttribute("aAlong", new BufferAttribute(at, 3));
  }
  if (turn) { const by = turned(output.foliage); console.log("needles turn", JSON.stringify(by)); for (const g of geometries) round(g, by.edge); }
  if (!skin) return;
  const made = new MeshStandardMaterial({ vertexColors: true, side: DoubleSide, roughness: 1 - m.cuticleGloss }), leaf = { ...bare(false), margin: output.maps.margin, shown: { value: 1 } };
  const { maps } = await bakeMaps(output.maps.leaf, 64);
  // The last level of each is its mean.
  leaf.maps.forEach((map, k) => { map.value.image.data.set(maps[k].slice(-4)); map.value.mipmaps[0].data.set(maps[k].slice(-4)); map.value.needsUpdate = true; });
  lightTree(made, family, undefined, { leaf });
  const old = steps[0].parts[0].material;
  Object.assign(made, { map: old.map, alphaTest: old.alphaTest });
  for (const s of steps) s.parts[0].material = made;
}

export const mode = { value: 0 }, all = { value: 1 };
const SAID = /* glsl */ `
{ float leafy = step(0.25, vShade.y);
vec3 lum = vec3(0.2126, 0.7152, 0.0722), toEye = isOrthographic ? vec3(0, 0, 1) : normalize(vViewPosition);
vec3 face = normalize(cross(dFdx(vViewPosition), dFdy(vViewPosition)));
if (dot(face, toEye) < 0.0) face = -face;
vec3 toSun = directionalLights[0].direction;
if (treeMode == 1) gl_FragColor.rgb = leafy * vec3(dot(reflectedLight.directDiffuse, lum), dot(reflectedLight.indirectDiffuse, lum), dot(reflectedLight.directSpecular, lum));
if (treeMode == 2) gl_FragColor.rgb = leafy * vec3(1.0, saturate(dot(normal, toSun)), vWithin);
if (treeMode == 3) gl_FragColor.rgb = leafy * vec3(saturate(dot(face, toSun)), saturate(-dot(face, toSun)), dot(face, toEye));
if (treeMode == 4) gl_FragColor.rgb = leafy * vec3(vShade.x, dot(diffuseColor.rgb, lum), 0.5 + 0.5 * dot(normal, toEye));
if (treeMode == 5) gl_FragColor.rgb = leafy * vec3(0.5 + 0.5 * dot(normal, normalize(viewMatrix[1].xyz)), 0.5 + 0.5 * dot(face, normalize(viewMatrix[1].xyz)), treeSeen);
if (treeMode == 6) gl_FragColor.rgb = (1.0 - leafy) * vec3(dot(reflectedLight.directDiffuse, lum), dot(reflectedLight.indirectDiffuse, lum), 1.0);
}`;
export const NAMES = [[], ["direct", "ambient", "mirrored"], ["leaf", "n.sun", "lit"], ["f.sun", "-f.sun", "f.eye"], ["hidden", "albedo", "n.eye'"], ["n.up'", "f.up'", "sunlit"], ["w direct", "w ambient", "wood"]];

export function saying(material) {
  const prior = material.onBeforeCompile, key = material.customProgramCacheKey();
  material.customProgramCacheKey = () => key + ":said";
  material.onBeforeCompile = (shader, renderer) => {
    prior(shader, renderer);
    shader.uniforms.treeMode = mode;
    shader.uniforms.treeAll = all;
    shader.fragmentShader = "uniform int treeMode;\nuniform float treeAll;\n" + shader.fragmentShader.replace("treeSunlit += saturate(", "treeSeen = light.color.g / directionalLights[0].color.g;\ntreeSunlit += saturate(").replace("tree_within(vWithin,", "tree_within(mix(vWithin, 1.0, treeAll),").replace("vec3 treePassed,", "float treeSeen = 0.0;\nvec3 treePassed,").replace("#include <opaque_fragment>", `#include <opaque_fragment>\n${SAID}`);
  };
  material.needsUpdate = true;
}

export async function parts({ least = 0, most = 9, dense = 480, sides = 2, views = [[1, false], [-1, false], [1, true]], open = true, shadows = false, only, gives = {}, bias, ...tree }) {
  const made0 = await stage({ api: "webgl", shadows, ...tree }), { steps, whole, look, draw, dispose } = made0, lines = [];
  if (bias !== undefined) made0.sun.shadow.normalBias = bias;
  await given(gives, made0);
  const made = new Set(), told = NAMES.map(names => !only || names.some(n => only.includes(n) || only.includes("all") && [1, 2, 6].includes(NAMES.indexOf(names))));
  all.value = open ? 1 : 0;
  for (const p of [...whole, ...steps.flatMap(s => s.parts)]) p.traverse(o => {
    if (!o.isMesh) return;
    for (const m of [o.material].flat()) if (!made.has(m)) { made.add(m); saying(m); }
  });
  const said = async (drawn, metre, fine, side, above) => {
    const out = {};
    for (let m = 1; m < NAMES.length; m++) if (told[m]) {
      mode.value = m;
      const sums = [0, 0, 0]; let area = 0;
      for (let k = 0; k < 8; k += 8 / sides) {
        const size = look(k, 8, side, metre, undefined, above), raw = await draw(drawn, size, fine);
        for (let i = 0; i < raw.length; i += 4) { area += raw[i + 3]; for (let c = 0; c < 3; c++) sums[c] += raw[i + c]; }
      }
      NAMES[m].forEach((n, c) => out[n] = sums[c] / area);
    }
    // What is said of leaves is a mean over leaves, and of wood over wood.
    for (const n in out) if (n.startsWith("w ")) out[n] /= out.wood; else if (n !== "leaf" && n !== "wood") out[n] /= out.leaf;
    for (const n in out) if (n.endsWith("'")) out[n] = 2 * out[n] - 1;
    out.all = out.leaf * (out.direct + out.ambient + out.mirrored) + out.wood * (out["w direct"] + out["w ambient"]);
    return out;
  };
  for (const [side, above] of views) {
    let own;
    const kept = v => only ? Object.fromEntries(only.map(n => [n, v[n]])) : v;
    const row = (name, v) => lines.push(`${name.padEnd(8)} ` + Object.entries(kept(v)).map(([n, x]) => `${n} ${x.toFixed(4)}`).join("  "));
    lines.push(`== ${above ? "above" : side > 0 ? "sun behind" : "sun ahead"}`);
    for (const { error, parts } of steps.filter(s => s.error >= least && s.error <= most)) {
      const metre = 6 / error;
      if (!own) row("tree", own = await said(whole, metre, Math.max(1, Math.round(dense / metre)), side, above));
      const v = await said(parts, metre, 1, side, above);
      row(`${error.toFixed(2)} m`, v);
      lines.push(`${"".padEnd(8)} ` + Object.keys(kept(v)).map(n => `${n} ${(v[n] / own[n]).toFixed(3)}`).join("   "));
    }
  }
  dispose();
  return lines;
}
