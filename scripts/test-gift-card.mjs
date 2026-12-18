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
  const { front, cubes } = await spruce(151);
  for (const list of [cubes.wood, cubes.foliage]) {
    assert.ok(list instanceof Uint32Array && list.length > 0);
  }
  assert.ok(front.some(depth => depth < 0), "missing projected wood");
  assert.ok(front.some(depth => depth > 0), "missing projected foliage");
});

test("both printed formats decode to the exact redemption URL", async t => {
  const dir = await mkdtemp(join(tmpdir(), "gift-card-"));
  t.after(() => rm(dir, { recursive: true }));
  const path = "/gift/this-is-a-dummy-print-preview-42";
  let minted = 0;
  const server = createServer((request, response) => {
    assert.equal(request.method, "POST");
    assert.equal(request.url, "/api/admin/gifts");
    minted++;
    response.end(JSON.stringify({ id: "demo", slotIndex: 1, url: "https://local.invalid" + path }));
  });
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  t.after(() => server.close());
  const base = "https://example.invalid";
  const mint = file => promisify(execFile)(process.execPath, [
    "scripts/gift-mint.mjs", "--server", "http://127.0.0.1:" + server.address().port,
    "--base", base, "--out", join(dir, file),
  ], { env: {} });
  for (const file of ["card.svg", "card.html"]) {
    const { stdout } = await mint(file);
    assert.ok(stdout.includes(base + path));
    const output = await readFile(join(dir, file), "utf8");
    if (file.endsWith(".html")) assert.match(output, /@page/);
    const svg = output.match(/<svg[^]*<\/svg>/)[0];
    assert.ok(!svg.includes(path));
    checkCard(svg, base + path);
  }
  await assert.rejects(mint("card.svg"), /already exists/);
  await assert.rejects(mint("card.pdf"), /Use --out/);
  assert.equal(minted, 2, "bad destinations must not spend another clearing");
});

function checkCard(svg, link) {
  const pitch = 6;
  const image = new Resvg(svg, { fitTo: { mode: "width", value: 151 * pitch } }).render();
  const { width, height, pixels } = image;
  const decoded = jsQR(new Uint8ClampedArray(pixels), width, height);
  assert.equal(decoded?.data, link);

  // Decoder correction alone could hide damaged modules or an inked margin.
  const matrix = new QRCode(-1, levels.H);
  matrix.addData(link);
  matrix.make();
  const size = matrix.getModuleCount();
  const { x, y } = decoded.location.topLeftCorner;
  const colours = new Set();
  for (let row = -4; row < size + 4; row++) {
    for (let col = -4; col < size + 4; col++) {
      const i = Math.round(y + pitch * (row + 0.5)) * width + Math.round(x + pitch * (col + 0.5));
      const rgba = pixels.subarray(4 * i, 4 * i + 4);
      if (matrix.modules[row]?.[col]) {
        assert.ok(Math.max(...rgba.subarray(0, 3)) < 90 && rgba[3] === 255);
        colours.add(rgba.toString("hex"));
      } else {
        assert.ok(rgba.every(channel => channel === 255), `ink at ${col},${row}`);
      }
    }
  }
  assert.ok(colours.size > 1, "expected spruce-tinted modules");
}
