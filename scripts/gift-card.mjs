// The terminal encoder's matrix, before it pairs rows into Unicode blocks.
import QRCode from "qrcode-terminal/vendor/QRCode/index.js";
import levels from "qrcode-terminal/vendor/QRCode/QRErrorCorrectLevel.js";
import QRUtil from "qrcode-terminal/vendor/QRCode/QRUtil.js";
import { growField } from "telperion/field";
import { voxelize } from "telperion/field/voxelize";
import { presetById } from "telperion/presets";

const SIDE = 249;
const MID = (SIDE - 1) / 2;
const star = [
  "       #",
  "       #",
  "      ###",
  "      ###",
  "     #####",
  " #############",
  "  ###########",
  "   #########",
  "    #######",
  "    #######",
  "   #### ####",
  "   ##     ##",
];

// Turn the spruce to show the lower boughs. The nearest cube wins,
// with positive depth for foliage and negative depth for wood.
// Each QR module spans a 3 × 3 patch of projected cubes.
export async function spruce(n) {
  const family = presetById("norway-spruce");
  family.age = 20;
  const field = await growField(family, n);
  const cubes = voxelize(field, { woodCutoff: 0.01, thin: { rule: "density", keep: 0.38 } });
  const front = new Int16Array(n * n);
  const mid = (n - 1) / 2, sin = Math.sin(-0.55), cos = Math.cos(-0.55);
  for (const [kind, list] of [[1, cubes.foliage], [-1, cubes.wood]]) {
    for (const index of list) {
      const u = index % n - mid, v = Math.floor(index / (n * n)) - mid;
      const x = mid + Math.round(u * cos - v * sin);
      if (x < 0 || x >= n) continue;
      const y = n - 1 - Math.floor(index / n) % n;
      const depth = mid + 1 + Math.round(u * sin + v * cos);
      const i = y * n + x;
      if (depth > Math.abs(front[i])) front[i] = kind * depth;
    }
  }
  return { front, cubes };
}

const needles = ["#125447", "#19654d", "#247959", "#328969", "#54a080", "#87c29e"];
const bark = ["#784430", "#a5683f", "#ca8854"];
const pine = "#041f1d";

// The three corner targets need their white separators. Other alignment
// targets occupy 5 × 5 modules, except for the three skipped at the corners.
function targets(code) {
  const size = code.getModuleCount();
  const marks = [[3, 3], [size - 4, 3], [3, size - 4]];
  const positions = QRUtil.getPatternPosition(code.typeNumber);
  for (const y of positions) {
    for (const x of positions) {
      if (marks.every(([a, b]) => Math.abs(x - a) > 4 || Math.abs(y - b) > 4))
        marks.push([x, y]);
    }
  }
  return marks;
}

// Preserve the horizontal, vertical and diagonal 1:1:3:1:1 finder ratios.
// Even a one-voxel bevel can make needle clusters score as better matches.
function paintTargets(code, left, top, n, pixel) {
  const reserved = new Set();
  for (const [j, [col, row]] of targets(code).entries()) {
    const finder = j < 3;
    const rim = finder ? 10 : 7;
    const radius = finder ? rim + 3 : rim; // one white module around each finder
    const cx = left + col * 3 + 1, cy = top + row * 3 + 1;
    for (let v = -radius; v <= radius; v++) {
      for (let u = -radius; u <= radius; u++) {
        reserved.add((cy + v) * n + cx + u);
        const d = Math.max(Math.abs(u), Math.abs(v));
        if (d > rim) continue;
        if (d >= rim - 2)
          pixel(cx + u, cy + v, u + v < -4 ? "#124735" : "#062f28");
        else if (d <= rim - 6)
          pixel(cx + u, cy + v, u + v < -2 ? "#8a2030" : "#561e28");
      }
    }
  }
  return reserved;
}

function ornaments(pixel) {
  for (const [cx, cy, r] of [[69, 40, 3], [159, 18, 2], [178, 49, 3], [98, 8, 1],
    [40, 94, 1], [215, 112, 2], [29, 172, 3], [227, 195, 1], [63, 226, 2], [173, 234, 3]]) {
    if (r === 3) {
      for (const x of [-1, 1])
        for (const y of [-1, 1]) pixel(cx + x, cy + y, "#f5c24f");
    }
    for (let i = -r; i <= r; i++) {
      pixel(cx + i, cy, "#dda440");
      if (i) pixel(cx, cy + i, "#dda440");
    }
  }
  for (const [y, row] of star.entries()) {
    for (let x = 0; x < row.length; x++) {
      if (row[x] === "#") {
        for (let j = 0; j < 4; j++)
          pixel(MID + 2 * (x - 7) + j % 2, 2 * y - 20 + Math.floor(j / 2), x < 7 ? "#ffcb49" : "#dfa128");
      }
    }
  }
}

function paintSpruce(front, code, n, pixel) {
  const size = code.getModuleCount();
  const left = (n - 3 * size) / 2;
  const top = left + Math.round(17 * n / SIDE);
  const reserved = paintTargets(code, left, top, n, pixel);
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      if (reserved.has(y * n + x)) continue;
      // A normal gift link fits at native pitch. For longer hostnames
      // resample the same projection onto the finer 3 × 3 module grid.
      const i = Math.floor(y * SIDE / n) * SIDE + Math.floor(x * SIDE / n);
      const depth = front[i];
      const dx = x - left, dy = y - top;
      const inside = dx >= 0 && dy >= 0 && dx < size * 3 && dy < size * 3;
      if (inside && dx % 3 === 1 && dy % 3 === 1) {
        // Only the centre changes. A light bit shows the white paper.
        if (code.isDark(Math.floor(dy / 3), Math.floor(dx / 3)))
          pixel(x, y, depth < 0 ? "#321c14" : pine);
      } else if (depth > 0) {
        const slope = 2 * depth - Math.abs(front[i - SIDE] ?? 0) - Math.abs(front[i - 1] ?? 0);
        const light = Math.max(0, Math.min(5, Math.round(1 + slope / 6 + (depth - MID) / 32)));
        pixel(x, y, needles[light]);
      } else if (depth < 0) {
        pixel(x, y, bark[Math.abs(depth) % 3]);
      }
    }
  }
}

function paths(draw) {
  const layers = new Map();
  draw((x, y, colour) => {
    layers.set(colour, (layers.get(colour) ?? "") + `M${x} ${y}h1v1h-1z`);
  });
  return Array.from(layers, ([fill, d]) => `<path fill="${fill}" d="${d}"/>`).join("\n");
}

export async function giftCard(link, html) {
  const code = new QRCode(-1, levels.H);
  code.addData(link);
  code.make();
  const n = Math.max(SIDE, 5 * code.getModuleCount());
  const { front } = await spruce(SIDE);
  const tree = paths(pixel => paintSpruce(front, code, n, pixel));
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="105mm" height="148mm" viewBox="0 0 249 351">
<rect x="0" y="0" width="249" height="351" fill="#ffffff"/>
<g transform="translate(0 36)" shape-rendering="crispEdges">
<g transform="scale(${SIDE / n})">${tree}</g>
${paths(ornaments)}
</g>
<g text-anchor="middle" fill="#103e33">
<text x="124.5" y="309" font-family="Georgia,Noto Serif,serif" font-size="15" font-style="italic">Frohe Weihnachten</text>
<text x="124.5" y="327" font-family="Noto Sans,sans-serif" font-size="5.5" letter-spacing="1.3">SCAN TO GROW YOUR TREE</text>
</g>
</svg>`;
  if (!html) return svg;
  return `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Christmas gift tree</title>
<style>@page { size: 105mm 148mm; margin: 0 } body { margin: 0 } svg { display:block; margin:auto; max-width:100%; height:auto }</style>
<body>${svg}</body></html>`;
}
