/* What one leaf or flower hides, from its own mesh and outline (./index). */
import type { LeafMask } from "../browser/core";

export interface LeafMesh { positions: Float32Array; indices: Uint32Array; mask: LeafMask | null }

const VIEWS = 48, EDGE = 96;

/** The leaf's silhouette area averaged over every direction, at scale one,
 * and the middle of its surface. The leaf is drawn from directions spread
 * evenly over half a sphere, the other half showing the same outlines, into a
 * square of `EDGE` points a side: a flat blade hides half its area on
 * average, a needle shoot far less, because its needles hide each other. */
export function silhouette({ positions: P, indices, mask }: LeafMesh): { area: number; centre: [number, number, number] } {
  let reach = 0, surface = 0;
  const centre: [number, number, number] = [0, 0, 0];
  for (let i = 0; i < P.length; i += 3) reach = Math.max(reach, Math.hypot(P[i], P[i + 1], P[i + 2]));
  for (let k = 0; k < indices.length; k += 3) {
    const a = 3 * indices[k], b = 3 * indices[k + 1], c = 3 * indices[k + 2];
    const ex = P[b] - P[a], ey = P[b + 1] - P[a + 1], ez = P[b + 2] - P[a + 2], fx = P[c] - P[a], fy = P[c + 1] - P[a + 1], fz = P[c + 2] - P[a + 2];
    const area = Math.hypot(ey * fz - ez * fy, ez * fx - ex * fz, ex * fy - ey * fx);
    surface += area;
    for (let x = 0; x < 3; x++) centre[x] += area * (P[a + x] + P[b + x] + P[c + x]) / 3;
  }
  if (!(surface > 0)) return { area: 0, centre };
  const flat = new Float64Array(P.length / 3 * 2), scale = EDGE / (2 * reach);
  let filled = 0;
  for (let view = 0; view < VIEWS; view++) {
    // A spiral of even steps in height is even over the sphere (Archimedes).
    const h = (view + 0.5) / VIEWS, r = Math.sqrt(1 - h * h), turn = view * Math.PI * (3 - Math.sqrt(5)), cos = Math.cos(turn), sin = Math.sin(turn);
    for (let i = 0, j = 0; i < P.length; i += 3, j += 2) {
      flat[j] = EDGE / 2 + scale * (cos * P[i + 2] - sin * P[i]);
      flat[j + 1] = EDGE / 2 + scale * (r * P[i + 1] - h * (sin * P[i + 2] + cos * P[i]));
    }
    filled += drawn(flat, indices, mask);
  }
  return { area: filled / VIEWS / scale ** 2, centre: [centre[0] / surface, centre[1] / surface, centre[2] / surface] };
}

/** The points of the square that the leaf covers in one view. */
function drawn(flat: Float64Array, indices: Uint32Array, mask: LeafMask | null): number {
  const seen = new Uint8Array(EDGE * EDGE);
  let count = 0;
  for (let k = 0; k < indices.length; k += 3) {
    const a = indices[k], b = indices[k + 1], c = indices[k + 2];
    const ax = flat[2 * a], ay = flat[2 * a + 1], bx = flat[2 * b] - ax, by = flat[2 * b + 1] - ay, cx = flat[2 * c] - ax, cy = flat[2 * c + 1] - ay;
    const twice = bx * cy - by * cx;
    if (!twice) continue;
    const top = Math.min(EDGE, ay + Math.max(0, by, cy)), right = Math.min(EDGE, ax + Math.max(0, bx, cx)), left = Math.max(0, Math.ceil(ax + Math.min(0, bx, cx) - 0.5));
    for (let y = Math.max(0, Math.ceil(ay + Math.min(0, by, cy) - 0.5)); y + 0.5 <= top; y++) for (let x = left; x + 0.5 <= right; x++) {
      const px = x + 0.5 - ax, py = y + 0.5 - ay, u = (px * cy - py * cx) / twice, v = (bx * py - by * px) / twice;
      if (u < 0 || v < 0 || u + v > 1 || seen[y * EDGE + x] || (mask && !solid(mask, a, b, c, u, v))) continue;
      seen[y * EDGE + x] = 1;
      count++;
    }
  }
  return count;
}

/** Whether the leaf's outline fills a point of triangle `a b c`. */
function solid({ uv, edge, texels }: LeafMask, a: number, b: number, c: number, u: number, v: number): boolean {
  const texel = (k: 0 | 1) => Math.min(edge - 1, Math.max(0, Math.floor(edge * (uv[2 * a + k] * (1 - u - v) + uv[2 * b + k] * u + uv[2 * c + k] * v))));
  return texels[4 * (texel(1) * edge + texel(0)) + 3] >= 128;
}
