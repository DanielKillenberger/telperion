import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyWorld } from "./world-browser.mjs";

const out = ".flow/evidence/living-forest-cinema";
const run = (cmd, args) => execFileSync(cmd, args, { stdio: "inherit" });
if (process.argv[2] !== "--locked") {
  run("cargo", ["build", "--profile", "ci", "-p", "telperion-render", "--example", "world_cinema"]);
  run("flock", [
    "/tmp/telperion-gpu.lock",
    "env",
    "VK_LOADER_LAYERS_DISABLE=~implicit~",
    "WGPU_BACKEND=vulkan",
    process.execPath,
    fileURLToPath(import.meta.url),
    "--locked",
  ]);
} else {
  mkdirSync(out + "/raw", { recursive: true });
  run(resolve(process.env.CARGO_TARGET_DIR ?? "target", "ci/examples/world_cinema"), [out]);
  const native = JSON.parse(readFileSync(out + "/native.json"));
  assert.match(native.adapter, /RTX 3080/);
  assert.equal(native.backend, "Vulkan");
  assert.equal(native.treeCount, 1024);
  assert.equal(native.speciesCount, 12);
  const browser = await verifyWorld(out);
  native.stills.push("stills/10-ui-desktop-and-mobile.png");
  assert.equal(native.stills.length, 10);
  for (const file of native.stills) {
    const png = readFileSync(resolve(out, file));
    assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [1920, 1080], file);
  }
  const metrics = { ...native, ...browser, ...workerResults() };
  const gates = {
    firstSprout: metrics.firstSproutMs <= 1000,
    maturity: metrics.maturity256Sec <= 20,
    clearing: metrics.clearingStep5YrSec <= 1.5,
    flight: metrics.flythrough1024P95Ms > 0 && metrics.flythrough1024P95Ms <= 16.8,
    memory: metrics.peakVramMiB > 0 && metrics.peakVramMiB <= 1100,
    domino: metrics.dominoNeighborMaxDeflectionDeg > 3 && metrics.recoveryDeg < 1,
    release: metrics.postFellNeighborLeafAreaGainPct > 0,
    browser: !metrics.consoleErrors && !metrics.pageErrors && !metrics.webgpuErrors,
  };
  const allPassed = Object.values(gates).every(Boolean);
  const json = JSON.stringify({ ...metrics, gates, allPassed }, null, 2);
  writeFileSync(out + "/metrics.json", json + "\n");
  console.log(json);
  if (!allPassed) process.exitCode = 1;
}

// The worker-only G1 protocol deliberately excludes rendering. Pull the
// measured opening-camera run and the five-ID clearing, never SwiftShader FPS.
function workerResults() {
  const evidence = ".flow/evidence/fast-live-forest-growth/";
  const table = readFileSync(evidence + "RESULT.md", "utf8");
  const [, duration, first] = table.match(/opening camera, warm \| ([\d.]+) s \| (\d+) ms/);
  const data = JSON.parse(readFileSync(evidence + "worker-bench.json"));
  const clearing = data.fiveYearsAfterAFelling.find((x) => x.workers === 12);
  assert.equal(clearing.treesBesideTheFelling, 5);
  return {
    firstSproutMs: Number(first),
    maturity256Sec: Number(duration),
    clearingStep5YrSec: clearing.clearingS,
    growthSource: {
      maturity: evidence + "RESULT.md (G1 warm browser, opening camera, 12 workers, counting renderer)",
      clearing: evidence + "worker-bench.json (G1 Node 12 workers, 5 specific IDs, counting renderer)",
      scope: "Prior four-stand worker measurements. Excludes GPU presentation and the new palette.",
    },
  };
}
