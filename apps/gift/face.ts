/* ------------------------------------------------------------------ *
 * A FACE, CARVED
 *
 * A cropped photo becomes the trunk carving map the renderer reads
 * (512 × 512 RGBA8): R the relief (light stays proud, dark is cut deep),
 * G the wood-burning (edges and shadows scorched), B a soft oval that
 * fades the carving into the bark. Everything runs here in the browser;
 * the photo itself is never uploaded, only this map.
 *
 * The arithmetic is plain arrays so a test can time it and hold its
 * channels to account; `faceTone` is the only part that needs a canvas.
 * ------------------------------------------------------------------ */

export const SIDE = 512;

/** A square tone image, 0 dark to 1 light, `side` × `side`. */
export type Tone = Float32Array;

/** Separable box blur by running sums: `passes` passes approach a Gaussian. */
export function blur(src: Tone, side: number, radius: number, passes = 2): Tone {
  let a = Float32Array.from(src), b = new Float32Array(src.length);
  const width = 2 * radius + 1;
  for (let pass = 0; pass < passes; pass++) {
    for (const horizontal of [true, false]) {
      for (let line = 0; line < side; line++) {
        const at = (i: number) => {
          const k = Math.min(side - 1, Math.max(0, i));
          return horizontal ? line * side + k : k * side + line;
        };
        let sum = 0;
        for (let i = -radius; i <= radius; i++) sum += a[at(i)];
        for (let i = 0; i < side; i++) {
          b[at(i)] = sum / width;
          sum += a[at(i + radius + 1)] - a[at(i - radius)];
        }
      }
      [a, b] = [b, a];
    }
  }
  return a;
}

/** The soft oval the carving fades out at: 1 inside, 0 at the corners. */
export function ovalMask(side: number): Float32Array {
  const mask = new Float32Array(side * side);
  const [rx, ry, soft] = [0.43, 0.48, 0.07];
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      const u = (x + 0.5) / side - 0.5, v = (y + 0.5) / side - 0.5;
      const d = Math.hypot(u / rx, v / ry);
      const t = Math.min(1, Math.max(0, (1 - d) / soft));
      mask[y * side + x] = t * t * (3 - 2 * t);
    }
  }
  return mask;
}

/** The tone at the 2nd and 98th percentile inside the mask. */
function spread(tone: Tone, mask: Float32Array): [number, number] {
  const bins = new Float64Array(256);
  let total = 0;
  for (let i = 0; i < tone.length; i++) {
    if (mask[i] < 0.5) continue;
    bins[Math.min(255, Math.max(0, Math.round(tone[i] * 255)))]++;
    total++;
  }
  const at = (share: number) => {
    let seen = 0;
    for (let k = 0; k < 256; k++) if ((seen += bins[k]) >= share * total) return k / 255;
    return 1;
  };
  const [low, high] = [at(0.02), at(0.98)];
  return high - low < 0.05 ? [0, 1] : [low, high];
}

const clamp01 = (v: number) => (v < 0 ? 0 : v > 1 ? 1 : v);

/** The carving map of a face's tone, `side` × `side` RGBA8. */
export function carvingMap(tone: Tone, side = SIDE): Uint8Array {
  const mask = ovalMask(side);
  const [low, high] = spread(tone, mask);
  // Even out the light falling across the face, keep its features.
  const light = blur(tone, side, Math.round(side / 20));
  const toned = new Float32Array(tone.length);
  for (let i = 0; i < tone.length; i++) {
    const global = (tone[i] - low) / (high - low);
    const local = 0.5 + 1.6 * (tone[i] - light[i]) / (high - low);
    toned[i] = clamp01(0.55 * global + 0.45 * local);
  }
  const relief = blur(toned, side, 2, 1);
  const out = new Uint8Array(side * side * 4);
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      const i = y * side + x;
      const r = (dx: number, dy: number) =>
        relief[Math.min(side - 1, Math.max(0, y + dy)) * side + Math.min(side - 1, Math.max(0, x + dx))];
      const gx = r(1, -1) + 2 * r(1, 0) + r(1, 1) - r(-1, -1) - 2 * r(-1, 0) - r(-1, 1);
      const gy = r(-1, 1) + 2 * r(0, 1) + r(1, 1) - r(-1, -1) - 2 * r(0, -1) - r(1, -1);
      const edge = clamp01(Math.hypot(gx, gy) * 2.2);
      const shade = (1 - relief[i]) ** 2;
      // Outside the oval nothing is carved: zeros there keep the file small.
      const inside = mask[i] > 0 ? 1 : 0;
      out[i * 4] = inside * Math.round(255 * relief[i]);
      out[i * 4 + 1] = inside * Math.round(255 * clamp01(0.7 * edge + 0.55 * shade));
      out[i * 4 + 2] = Math.round(255 * mask[i]);
      out[i * 4 + 3] = 255;
    }
  }
  return out;
}

/** Where the photo's square crop stands, in the photo's own pixels. */
export interface Crop { x: number; y: number; size: number }

/** The tone of `crop` of `image`, drawn to `side` × `side` on a canvas. */
export function faceTone(image: CanvasImageSource, crop: Crop, side = SIDE): Tone {
  const canvas = new OffscreenCanvas(side, side);
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.fillStyle = "#808080";
  context.fillRect(0, 0, side, side);
  context.drawImage(image, crop.x, crop.y, crop.size, crop.size, 0, 0, side, side);
  const { data } = context.getImageData(0, 0, side, side);
  const tone = new Float32Array(side * side);
  for (let i = 0; i < tone.length; i++)
    tone[i] = (0.2126 * data[i * 4] + 0.7152 * data[i * 4 + 1] + 0.0722 * data[i * 4 + 2]) / 255;
  return tone;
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
