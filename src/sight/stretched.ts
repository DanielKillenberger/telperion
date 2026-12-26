/* The thick wood of a sight object before a stretched ball: what a round
 * target becomes in the space of a tree scaled unevenly (./index). */
import { AXES, below, LIGHT, NODE, type Limbs, type Line } from "./limbs";

/** `shade` (./limbs) for a stretched ball. It walks the limbs by itself,
 * because a single branch more in that loop costs every evenly scaled tree
 * 6 % of a query (measured on 26 Dec 2026). */
export function shadeStretched({ nodes: N, next }: Limbs, line: Line): void {
  const ox = line[0], oy = line[1], oz = line[2], dx = line[3], dy = line[4], dz = line[5], radius = line[6], ax = line[AXES], ay = line[AXES + 1], az = line[AXES + 2];
  const square = dx * dx + dy * dy + dz * dz, inverse = 1 / square, end = next.length;
  const steep = radius * radius * inverse > 0.5, slope = steep ? 1 : 1 - radius * radius * inverse, tube = steep ? radius : 0, opens = radius - tube;
  let worst = 0;
  for (let i = 0; i < end;) {
    const k = i * NODE, x = N[k] - ox, y = N[k + 1] - oy, z = N[k + 2] - oz;
    let u = (x * dx + y * dy + z * dz) * inverse;
    u = u < 0 ? 0 : u > 1 ? 1 : u;
    const nx = x - dx * u, ny = y - dy * u, nz = z - dz * u, reach = N[k + 3] + tube + opens * u;
    if ((nx * nx + ny * ny + nz * nz) * slope > reach * reach) { i = next[i]; continue; }
    if (next[i] !== ++i) continue;
    const rx = ox - N[k + 4], ry = oy - N[k + 5], rz = oz - N[k + 6], ex = N[k + 7], ey = N[k + 8], ez = N[k + 9], long = N[k + 10];
    const f = ex * rx + ey * ry + ez * rz, c = dx * rx + dy * ry + dz * rz, b = dx * ex + dy * ey + dz * ez, apart = square * long - b * b;
    let s = apart > 1e-12 ? (b * f - c * long) / apart : 0;
    s = s < 0 ? 0 : s > 1 ? 1 : s;
    let t = (b * s + f) / long;
    if (t < 0) { t = 0; s = -c * inverse; } else if (t > 1) { t = 1; s = (b - c) * inverse; }
    s = s < 0 ? 0 : s > 1 ? 1 : s;
    const wx = rx + dx * s - ex * t, wy = ry + dy * s - ey * t, wz = rz + dz * s - ez * t, gap = wx * wx + wy * wy + wz * wz;
    const thick = N[k + 11] + N[k + 12] * t, meets = radius * s + 1e-9 + thick;
    if (gap >= meets * meets) continue;
    // The ball is as wide as it is on the way to the limb. Where the two touch,
    // or past the limb's end, its width square to both the line and the limb
    // counts, past the end the less covered of the two. A limb that lies in
    // the line has no such side.
    let to = gap > 1e-12 ? Math.sqrt((wx * wx * ax + wy * wy * ay + wz * wz * az) / gap) : 0, across = to;
    if (to === 0 || t === 0 || t === 1) {
      const cx = dy * ez - dz * ey, cy = dz * ex - dx * ez, cz = dx * ey - dy * ex, side = cx * cx + cy * cy + cz * cz;
      across = side > 1e-12 * square * long ? Math.sqrt((cx * cx * ax + cy * cy * ay + cz * cz * az) / side) : to || radius;
      to = to || across;
    }
    const away = Math.sqrt(gap), one = 1 / (across * s + 1e-9), two = 1 / (to * s + 1e-9);
    const cover = Math.min(below((away + thick) * one) - below((away - thick) * one), below((away + thick) * two) - below((away - thick) * two));
    if (cover > worst) worst = cover;
    if (worst > 0.999) break;
  }
  line[LIGHT] *= 1 - worst;
}
