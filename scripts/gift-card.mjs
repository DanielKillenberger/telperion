// The terminal encoder's matrix, before it pairs rows into Unicode blocks.
import QRCode from "qrcode-terminal/vendor/QRCode/index.js";
import levels from "qrcode-terminal/vendor/QRCode/QRErrorCorrectLevel.js";
import { growField } from "telperion/field";
import { voxelize } from "telperion/field/voxelize";
import { presetById } from "telperion/presets";

const star = [
  "       #",
  "       #",
  "      ###",
  "      ###",
  "     #####",
  "###############",
  "  ###########",
  "   #########",
  "    #######",
  "    #######",
  "   #### ####",
  "   ##     ##",
  "  #         #",
];

// Turn the spruce to show the lower boughs. The nearest cube wins,
// with positive depth for foliage and negative depth for wood.
// One projected cube, one QR module, one SVG unit.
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

const needles = ["#103e33", "#13533e", "#1b6a4d", "#318260", "#5ca17a", "#99c8a0"];
const bark = ["#553428", "#895535", "#ae7643"];
const ink = ["#071e20", "#092f2b", "#0b4035", "#154c38"];

export async function giftCard(link, html) {
  const code = new QRCode(-1, levels.H);
  code.addData(link);
  code.make();
  const size = code.getModuleCount();
  // Grow the frame for longer URLs up to the largest odd field side.
  const n = Math.min(255, Math.max(151, 2 * size + 45));
  const { front } = await spruce(n);
  const mid = (n - 1) / 2, left = (n - size) / 2;
  const top = Math.round(n * 0.62) - Math.floor(size / 2);
  const layers = new Map();
  function pixel(x, y, colour) {
    layers.set(colour, (layers.get(colour) ?? "") + `M${x} ${y}h1v1h-1z`);
  }
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      const i = y * n + x, depth = front[i];
      const row = y - top, col = x - left;
      // Light the upper left edges, including the layered tips of boughs.
      const slope = 2 * depth - Math.abs(front[i - n] ?? 0) - Math.abs(front[i - 1] ?? 0);
      const light = Math.max(0, Math.min(5, Math.round(1 + slope / 3 + (depth - mid) / 17)));
      if (row >= -4 && row < size + 4 && col >= -4 && col < size + 4) {
        if (row >= 0 && row < size && col >= 0 && col < size && code.isDark(row, col))
          pixel(x, y, depth < 0 ? "#402a22" : ink[Math.floor(light * 0.75)]);
      } else if (depth > 0) {
        pixel(x, y, needles[light]);
      } else if (depth < 0) {
        pixel(x, y, bark[Math.abs(depth) % 3]);
      }
    }
  }
  for (const [y, row] of star.entries()) {
    for (let x = 0; x < row.length; x++) {
      if (row[x] === "#") pixel(mid + x - 7, y - 10, x < 7 ? "#ffcb49" : "#dfa128");
    }
  }
  const paths = Array.from(layers, ([fill, d]) => `<path fill="${fill}" d="${d}"/>`).join("\n");
  const height = Math.round(n * 148 / 105);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="105mm" height="148mm" viewBox="0 0 ${n} ${height}">
<rect width="100%" height="100%" fill="white"/>
<g transform="translate(0 22)" shape-rendering="crispEdges">${paths}</g>
<g text-anchor="middle" fill="#103e33">
<text x="${n / 2}" y="${n + 37}" font-family="Georgia,Noto Serif,serif" font-size="9" font-style="italic">Frohe Weihnachten</text>
<text x="${n / 2}" y="${n + 48}" font-family="Noto Sans,sans-serif" font-size="3.5" letter-spacing="0.7">SCAN TO GROW YOUR TREE</text>
</g>
</svg>`;
  if (!html) return svg;
  return `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Christmas gift tree</title>
<style>@page { size: 105mm 148mm; margin: 0 } body { margin: 0 } svg { display:block; margin:auto; max-width:100%; height:auto }</style>
<body>${svg}</body></html>`;
}
