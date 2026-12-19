import type { Mesh } from "./face";

/** Flat-lit, eight-sided test mesh with the tip and temple landmark indices. */
export function fixture(): Mesh {
  const points = Array.from({ length: 468 }, () => ({ x: 256, y: 256, z: -60 }));
  points[9].y = 160; // brow
  points[10].y = 84; // hairline
  const outline = [234, 2, 3, 4, 454, 5, 6, 7];
  const triangles: number[] = [];
  for (const [i, index] of outline.entries()) {
    const theta = Math.PI * (1 + i / 4);
    points[index] = { x: 256 + 162 * Math.cos(theta), y: 270 + 186 * Math.sin(theta), z: 110 };
    triangles.push(index, outline[(i + 1) % outline.length], 1);
  }
  return { points, outline, triangles };
}
