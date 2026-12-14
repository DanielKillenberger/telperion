import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, readlinkSync, renameSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyWorld } from "./world-browser.mjs";

const LOCK_PATH = "/tmp/telperion-gpu.lock";
const out = ".flow/evidence/living-forest-cinema";
const run = (cmd, args, env = process.env) => execFileSync(cmd, args, { stdio: "inherit", env });

function holdsGpuLock() {
  if (process.env.TELPERION_GPU_LOCKED === "1") return true;
  let pid = process.pid;
  for (let depth = 0; depth < 16 && pid > 1; depth++) {
    try {
      for (const fd of readdirSync(`/proc/${pid}/fd`)) {
        try {
          if (readlinkSync(`/proc/${pid}/fd/${fd}`) === LOCK_PATH) return true;
        } catch {
          // Ignore closed or ephemeral file descriptors.
        }
      }
      const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
      const ppid = Number(stat.slice(stat.lastIndexOf(")") + 2).split(" ")[1]);
      if (!Number.isInteger(ppid) || ppid === pid) break;
      pid = ppid;
    } catch {
      break;
    }
  }
  return false;
}

if (process.argv[2] !== "--locked" && !holdsGpuLock()) {
  run("cargo", ["build", "--profile", "ci", "-p", "telperion-render", "--example", "world_cinema"]);
  mkdirSync(out + "/raw", { recursive: true });
  run(
    "npx",
    ["vitest", "run", "--config", "scripts/world-growth-bench.config.ts"],
    { ...process.env, WORLD_GROWTH_OUT: out + "/raw/worker-growth.json" },
  );
  try {
    run("flock", [
      LOCK_PATH,
      "env",
      "TELPERION_GPU_LOCKED=1",
      "VK_LOADER_LAYERS_DISABLE=~implicit~",
      "WGPU_BACKEND=vulkan",
      process.execPath,
      fileURLToPath(import.meta.url),
      "--locked",
    ]);
  } catch (err) {
    process.exitCode = typeof err?.status === "number" ? err.status : 1;
  }
} else {
  if (process.argv[2] !== "--locked") {
    // Caller already holds /tmp/telperion-gpu.lock (e.g. `flock /tmp/telperion-gpu.lock npm run bench:world`).
    run("cargo", ["build", "--profile", "ci", "-p", "telperion-render", "--example", "world_cinema"]);
    mkdirSync(out + "/raw", { recursive: true });
    run(
      "npx",
      ["vitest", "run", "--config", "scripts/world-growth-bench.config.ts"],
      { ...process.env, WORLD_GROWTH_OUT: out + "/raw/worker-growth.json" },
    );
  }
  mkdirSync(out + "/raw", { recursive: true });
  run(
    resolve(process.env.CARGO_TARGET_DIR ?? "target", "ci/examples/world_cinema"),
    [out],
    {
      ...process.env,
      VK_LOADER_LAYERS_DISABLE: process.env.VK_LOADER_LAYERS_DISABLE ?? "~implicit~",
      WGPU_BACKEND: process.env.WGPU_BACKEND ?? "vulkan",
    },
  );
  const native = JSON.parse(readFileSync(out + "/native.json", "utf8"));
  renameSync(out + "/native.json", out + "/raw/native.json");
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
  const growth = JSON.parse(readFileSync(out + "/raw/worker-growth.json", "utf8"));
  const hardwareBrowser = !browser.browserAdapter?.isFallbackAdapter;
  const metrics = {
    ...native,
    ...browser,
    firstSproutMs: browser.hardwareBrowserMetrics?.firstSproutMs ?? growth.firstSproutMs,
    maturity256Sec: browser.hardwareBrowserMetrics?.maturity256Sec ?? growth.maturity256Sec,
    clearingStep5YrSec: browser.hardwareBrowserMetrics?.clearingStep5YrSec ?? growth.clearingStep5YrSec,
    forestStep5YrSec: browser.hardwareBrowserMetrics?.forestStep5YrSec ?? growth.forestStep5YrSec,
    flythrough1024P95Ms: browser.hardwareBrowserMetrics?.flythrough1024P95Ms ?? native.flythrough1024P95Ms,
    dominoNeighborMaxDeflectionDeg:
      browser.hardwareBrowserMetrics?.dominoNeighborMaxDeflectionDeg ?? native.dominoNeighborMaxDeflectionDeg,
    recoveryDeg: browser.hardwareBrowserMetrics?.recoveryDeg ?? native.recoveryDeg,
    treesBesideTheFelling: growth.treesBesideTheFelling,
    growthSource: hardwareBrowser ? { benchmark: "live hardware Chromium WebGPU (/world)", scope: "Full browser presentation." } : growth.growthSource,
  };
  const gates = {
    firstSprout: metrics.firstSproutMs <= 1000,
    maturity: metrics.maturity256Sec <= 20,
    clearing: metrics.clearingStep5YrSec <= 1.5,
    flight: metrics.flythrough1024P95Ms > 0 && metrics.flythrough1024P95Ms <= 16.8,
    memory: metrics.peakVramMiB > 0 && metrics.peakVramMiB <= 1100,
    domino: metrics.dominoNeighborMaxDeflectionDeg > 3 && metrics.recoveryDeg < 1,
    release: metrics.postFellNeighborLeafAreaGainPct > 0,
    browserErrors: !metrics.consoleErrors && !metrics.pageErrors && !metrics.webgpuErrors,
  };
  const nativeAndWorkerGatesPassed = Object.values(gates).every(Boolean);
  const hardwareBrowserStatus = hardwareBrowser ? "passed" : "inconclusive";
  const allPassed = nativeAndWorkerGatesPassed && hardwareBrowser;
  const json = JSON.stringify(
    { ...metrics, gates, nativeAndWorkerGatesPassed, hardwareBrowserStatus, allPassed },
    null,
    2,
  );
  writeFileSync(out + "/metrics.json", json + "\n");
  console.log(json);
  if (!nativeAndWorkerGatesPassed) {
    process.exitCode = 1;
  } else if (!hardwareBrowser) {
    console.log(`INCONCLUSIVE: hardware Chromium WebGPU unavailable (${browser.browserMode}); native RTX 3080 + worker + UI functional gates all passed.`);
    process.exitCode = 2;
  }
}
