import { webPBytes } from "./webp";

/** The 512px local carving texture. Height above bark is (R - 0.30) * B.
 * Green is wood burn, blue is coverage and alpha stays opaque. */
export const SIDE = 512;
export type Tone = Float32Array;
interface Point { x: number; y: number; z: number }
export interface Mesh {
  points: Point[];
  triangles: number[];
  outline: number[];
}

/** Separable box blur by running sums: `passes` passes approach a Gaussian. */
export function blur(src: Tone, side: number, radius: number, passes = 2): Tone {
  let a = Float32Array.from(src), b = new Float32Array(src.length);
  const width = 2 * radius + 1;
  for (let pass = 0; pass < passes; pass++) {
    for (const stride of [1, side]) {
      for (let line = 0; line < side; line++) {
        const start = stride === 1 ? line * side : line;
        let sum = (radius + 1) * a[start];
        for (let i = 1; i <= radius; i++) sum += a[start + i * stride];
        for (let i = 0; i < side; i++) {
          b[start + i * stride] = sum / width;
          sum += a[start + Math.min(side - 1, i + radius + 1) * stride]
            - a[start + Math.max(0, i - radius) * stride];
        }
      }
      [a, b] = [b, a];
    }
  }
  return a;
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/** Rasterise the frontmost triangles. FaceLandmarker z decreases toward
 * the camera. Align the temples in depth to take yaw out of the relief. */
function depthField({ points, triangles }: Mesh) {
  const depth = new Float32Array(SIDE * SIDE);
  const coverage = new Float32Array(depth.length);
  const left = points[234], right = points[454];
  const slope = (right.z - left.z) / Math.max(1, right.x - left.x);
  const fromTip = (p: Point) => (p.z - points[1].z) - (p.x - points[1].x) * slope;
  const range = Math.max(1, fromTip(left));
  // Reserve more depth for the tip and bridge than the shallow cheek
  // and brow planes. Keep the bark level and the tip fixed.
  const heights = points.map(p => {
    const h = clamp01(1 - 0.92 * fromTip(p) / range);
    return h - 0.65 * Math.max(0, h - 0.3) * (1 - h);
  });
  for (let i = 0; i < triangles.length; i += 3) {
    const ia = triangles[i], ib = triangles[i + 1], ic = triangles[i + 2];
    const a = points[ia], b = points[ib], c = points[ic];
    const ux = b.x - a.x, uy = b.y - a.y, vx = c.x - a.x, vy = c.y - a.y;
    const det = ux * vy - uy * vx;
    if (Math.abs(det) < 1e-5) continue;
    const x0 = Math.max(0, Math.floor(Math.min(a.x, b.x, c.x)));
    const x1 = Math.min(SIDE, Math.ceil(Math.max(a.x, b.x, c.x)));
    const y0 = Math.max(0, Math.floor(Math.min(a.y, b.y, c.y)));
    const y1 = Math.min(SIDE, Math.ceil(Math.max(a.y, b.y, c.y)));
    for (let y = y0; y < y1; y++) {
      for (let x = x0; x < x1; x++) {
        const dx = x + 0.5 - a.x, dy = y + 0.5 - a.y;
        const u = (dx * vy - dy * vx) / det, v = (dy * ux - dx * uy) / det;
        if (u < 0 || v < 0 || u + v > 1) continue;
        const k = y * SIDE + x;
        depth[k] = Math.max(depth[k], heights[ia] * (1 - u - v) + heights[ib] * u + heights[ic] * v);
        coverage[k] = 1;
      }
    }
  }
  // Normalised convolution fills the mesh openings between eyelids and
  // lips from their rims, without pulling the rim height down to zero.
  const near = blur(depth, SIDE, 5, 3), weight = blur(coverage, SIDE, 5, 3);
  const broad = blur(depth, SIDE, 16), support = blur(coverage, SIDE, 16);
  // Roll the upper forehead back from the brow (9) to the hairline
  // (10) so the edge of the mesh does not make a shelf in profile.
  const brow = points[9].y, forehead = Math.max(1, brow - points[10].y);
  for (let k = 0; k < depth.length; k++) {
    const base = (broad[k] + 0.03) / (support[k] + 0.1);
    const height = (near[k] + 0.1 * base) / (weight[k] + 0.1);
    const t = clamp01((brow - Math.floor(k / SIDE)) / forehead);
    depth[k] = height - 0.6 * t * t * (3 - 2 * t) * Math.max(0, height - 0.3);
  }
  return depth;
}

/** Scan the actual jaw and temple contour, allowing extra room for hair. */
function silhouette({ points, outline }: Mesh) {
  const mask = new Float32Array(SIDE * SIDE);
  const contour = outline.map(i => {
    const { x, y } = points[i];
    return { x: x + 0.08 * (x - SIDE / 2), y: y - 42 * clamp01((220 - y) / 140) };
  });
  for (let y = 0; y < SIDE; y++) {
    const cuts: number[] = [];
    let a = contour[contour.length - 1];
    for (const b of contour) {
      if ((a.y > y) !== (b.y > y)) cuts.push(a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y));
      a = b;
    }
    cuts.sort((l, r) => l - r);
    for (let i = 0; i < cuts.length; i += 2)
      mask.fill(1, y * SIDE + Math.max(0, Math.round(cuts[i])), y * SIDE + Math.min(SIDE, Math.round(cuts[i + 1])));
  }
  return blur(mask, SIDE, 17, 3);
}

/** The mesh carries the broad form. Differences of blurred log luminance
 * cancel multiplicative light, leaving narrow creases and wider features
 * (brows, eyes, lips, beard) to incise into that surface. */
export function carvingMap(tone: Tone, mesh: Mesh): Uint8Array {
  const depth = depthField(mesh), mask = silhouette(mesh);
  const log = tone.map(v => Math.log(Math.max(v, 0.025)));
  const fine = blur(log, SIDE, 2), middle = blur(log, SIDE, 7), broad = blur(log, SIDE, 22);
  const out = new Uint8Array(SIDE * SIDE * 4);
  for (let i = 0; i < tone.length; i++) {
    const detail = Math.tanh((fine[i] - middle[i]) * 1.9 + (middle[i] - broad[i]) * 1.15);
    const relief = depth[i] + (detail < 0 ? 0.078 : 0.026) * detail;
    const burn = clamp01(-detail * 1.3);
    const coverage = Math.round(255 * mask[i]);
    out[4 * i] = coverage ? Math.round(255 * clamp01(relief)) : 77;
    out[4 * i + 1] = coverage ? Math.round(255 * burn) : 0;
    out[4 * i + 2] = coverage;
    out[4 * i + 3] = 255;
  }
  return out;
}

/** Reframe the already aligned carving, never resampling a previous crop. */
export function frameMap(texture: OffscreenCanvas, tx = 0, ty = 0, zoom = 1): Uint8Array {
  let ctx = texture.getContext("2d")!;
  if (tx !== 0 || ty !== 0 || zoom !== 1) {
    ctx = new OffscreenCanvas(SIDE, SIDE).getContext("2d")!;
    ctx.fillStyle = "#4d0000";
    ctx.fillRect(0, 0, SIDE, SIDE);
    ctx.drawImage(texture, tx * SIDE, ty * SIDE, zoom * SIDE, zoom * SIDE);
  }
  return finishMap(new Uint8Array(ctx.getImageData(0, 0, SIDE, SIDE).data.buffer));
}

/** Keep even a manually enlarged crop from ending in a rectangular seam.
 * On exceptionally noisy photos soften the detail before previewing, so
 * the exact same RGBA bytes can always be planted losslessly. */
export function finishMap(map: Uint8Array): Uint8Array {
  for (let i = 0; i < SIDE * SIDE; i++) {
    const x = i % SIDE, y = Math.floor(i / SIDE);
    const t = clamp01(Math.min(x, y, SIDE - 1 - x, SIDE - 1 - y) / 28);
    map[4 * i + 2] = Math.round(map[4 * i + 2] * t * t * (3 - 2 * t));
  }
  for (let radius = 1; webPBytes(map, SIDE, SIDE) >= 256 * 1024; radius *= 2) {
    if (radius >= SIDE) throw Error("The carving is too detailed to save. Try a closer crop.");
    for (const channel of [0, 1]) {
      const values = new Float32Array(SIDE * SIDE);
      for (let i = 0; i < values.length; i++) values[i] = map[i * 4 + channel];
      const softened = blur(values, SIDE, radius);
      for (let i = 0; i < values.length; i++) map[i * 4 + channel] = Math.round(softened[i]);
    }
  }
  return map;
}

/** The map as a picture a person can read: the burn over the relief, on
 *  pale wood, faded out at the oval. For the cropper's preview. */
export function mapPreview(map: Uint8Array, side = SIDE): ImageData {
  const pixels = new Uint8ClampedArray(map.length);
  for (let i = 0; i < map.length; i += 4) {
    const [relief, burn, mask] = [map[i] / 255, map[i + 1] / 255, map[i + 2] / 255];
    const wood = 0.55 + 0.4 * relief;
    const shade = (1 - 0.85 * burn) * wood;
    const mix = (base: number, c: number) => Math.round(255 * (base * (1 - mask) + c * mask));
    pixels[i] = mix(0.42, shade * 0.95);
    pixels[i + 1] = mix(0.3, shade * 0.74);
    pixels[i + 2] = mix(0.2, shade * 0.52);
    pixels[i + 3] = 255;
  }
  return new ImageData(pixels, side, side);
}

/** A carving map served as WebP, decoded back to its RGBA bytes with no
 *  colour management, as the renderer takes it. */
export async function decodeMap(url: string, side = SIDE): Promise<Uint8Array> {
  const response = await fetch(url);
  if (!response.ok) throw Error(`Carving map unavailable (${response.status})`);
  const bitmap = await createImageBitmap(await response.blob(),
    { premultiplyAlpha: "none", colorSpaceConversion: "none" });
  const canvas = new OffscreenCanvas(side, side);
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.drawImage(bitmap, 0, 0, side, side);
  bitmap.close();
  return new Uint8Array(context.getImageData(0, 0, side, side).data.buffer);
}
