// Run after npm run build, against the package a real mint imports.
import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { promisify } from "node:util";
import { Resvg } from "@resvg/resvg-js";
import jsQR from "jsqr";
import QRCode from "qrcode-terminal/vendor/QRCode/index.js";
import levels from "qrcode-terminal/vendor/QRCode/QRErrorCorrectLevel.js";
import { spruce } from "./gift-card.mjs";

test("the Norway spruce projects both wood and foliage", async () => {
  const { front, cubes } = await spruce(249);
  for (const list of [cubes.wood, cubes.foliage]) {
    assert.ok(list instanceof Uint32Array && list.length > 0);
  }
  assert.ok(front.some(depth => depth < 0), "missing projected wood");
  assert.ok(front.some(depth => depth > 0), "missing projected foliage");
});

test("both printed formats decode to the exact redemption URL", async t => {
  const dir = await mkdtemp(join(tmpdir(), "gift-card-"));
  t.after(() => rm(dir, { recursive: true }));
  const path = "/gift/this-is-a-dummy-print-preview-42_abC9876XYZ";
  let minted = 0;
  const server = createServer((request, response) => {
    assert.equal(request.method, "POST");
    assert.equal(request.url, "/api/admin/gifts");
    minted++;
    response.end(JSON.stringify({ id: "demo", slotIndex: 1, url: "https://local.invalid" + path }));
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  t.after(() => server.close());
  const mint = (file, base = "https://example.invalid") => promisify(execFile)(process.execPath, [
    "scripts/gift-mint.mjs", "--server", "http://127.0.0.1:" + server.address().port,
    "--base", base, "--out", join(dir, file),
  ], { env: {} });
  for (const [file, base] of [
    ["card.svg", "https://example.invalid"],
    ["card.html", "https://preview.gift-tree.example.invalid"],
  ]) {
    const { stdout } = await mint(file, base);
    assert.ok(stdout.includes(base + path));
    const output = await readFile(join(dir, file), "utf8");
    if (file.endsWith(".html")) assert.match(output, /@page/);
    const svg = output.match(/<svg[^]*<\/svg>/)[0];
    assert.ok(!svg.includes(path));
    assert.match(svg, /<rect x="0" y="0" width="249" height="351" fill="#ffffff"\/>/);
    checkCard(svg, base + path);
  }
  await assert.rejects(mint("card.svg"), /already exists/);
  await assert.rejects(mint("card.pdf"), /Use --out/);
  assert.equal(minted, 2, "bad destinations must not spend another clearing");
});

// A separable Gaussian (sigma 0.75 px, truncated at two pixels).
function blurred(pixels, width, height) {
  const temp = new Uint8ClampedArray(pixels);
  const result = new Uint8ClampedArray(pixels);
  function pass(src, dst, step) {
    for (let y = 2; y < height - 2; y++) {
      const end = 4 * (y * width + width - 2);
      for (let i = 4 * (y * width + 2); i < end; i++) {
        dst[i] = (src[i - 2 * step] + 14 * src[i - step] + 35 * src[i]
          + 14 * src[i + step] + src[i + 2 * step]) / 65;
      }
    }
  }
  pass(pixels, temp, 4);
  pass(temp, result, 4 * width);
  return result;
}

function checkCard(svg, link) {
  for (const value of [498, 624, 747, 1240]) {
    const { width, height, pixels } = new Resvg(svg, { fitTo: { mode: "width", value } }).render();
    const data = new Uint8ClampedArray(pixels);
    const decoded = jsQR(data, width, height);
    assert.equal(decoded?.data, link, `sharp ${width}px`);
    assert.equal(jsQR(blurred(data, width, height), width, height)?.data, link, `blurred ${width}px`);
    if (value === 747) checkModules(decoded, data, width, link);
  }
}

// The decoder can repair damage. Check every module centre independently,
// and verify that wood and foliage still run between the centres.
function checkModules(decoded, data, width, link) {
  const matrix = new QRCode(-1, levels.H);
  matrix.addData(link);
  matrix.make();
  const size = matrix.getModuleCount();
  const { topLeftCorner, topRightCorner } = decoded.location;
  const pitch = (topRightCorner.x - topLeftCorner.x) / size;
  let green = 0, brown = 0;
  for (let row = 0; row < size; row++) {
    for (let col = 0; col < size; col++) {
      const x = Math.floor(topLeftCorner.x + pitch * (col + 0.5));
      const y = Math.floor(topLeftCorner.y + pitch * (row + 0.5));
      const i = 4 * (y * width + x);
      if (matrix.isDark(row, col)) {
        assert.ok(data[i + 1] < 90 && data[i + 3] === 255, `dark ${col},${row}`);
      } else {
        assert.ok(data.subarray(i, i + 4).every(channel => channel === 255), `light ${col},${row}`);
      }
      const j = i + 4 * Math.round(pitch / 3);
      if (data[j + 1] > 80 && data[j + 1] > data[j]) green++;
      if (data[j] > 100 && data[j + 1] > data[j + 2] && data[j] > data[j + 1]) brown++;
    }
  }
  assert.ok(green > size * size / 3 && brown > 0, "spruce missing from QR interior");
}
