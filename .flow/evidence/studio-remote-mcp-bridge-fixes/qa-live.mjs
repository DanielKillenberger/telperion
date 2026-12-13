// Live hardware WebGPU MCP capture proof for studio-remote-mcp-bridge-fixes.
// Usage:
//   npx wrangler dev -c workers/mcp/wrangler.mcp.toml --port 8787 --ip 127.0.0.1
//   npx vite --config vite.site.config.ts --port 5189 --strictPort --host 127.0.0.1
//   STUDIO_URL=http://127.0.0.1:5189/ RELAY_URL=http://127.0.0.1:8787 node .flow/evidence/studio-remote-mcp-bridge-fixes/qa-live.mjs
import { mkdir, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { execFileSync, spawnSync } from "node:child_process";
import { chromium, firefox } from "playwright";

const STUDIO = process.env.STUDIO_URL ?? "http://127.0.0.1:5189/";
const RELAY = process.env.RELAY_URL ?? "http://127.0.0.1:8787";
const OUT_DIR = process.env.GALLERY_DIR ?? "/tmp/telperion-gallery/remote-mcp-fixes";
await mkdir(OUT_DIR, { recursive: true });

const FLAGS = [
  "--headless=new",
  "--enable-unsafe-webgpu",
  "--enable-features=Vulkan",
  "--use-angle=gl",
  "--use-gl=angle",
  "--disable-gpu-sandbox",
  "--disable-vulkan-surface",
  "--ignore-gpu-blocklist",
  "--disable-background-timer-throttling",
  "--disable-renderer-backgrounding",
];

let rpcId = 1;
async function rpc(name, args) {
  const response = await fetch(RELAY + "/mcp", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ jsonrpc: "2.0", id: rpcId++, method: "tools/call", params: { name, arguments: args } }),
  });
  const body = await response.json();
  if (body.error) throw Error(`RPC error on ${name}: ${JSON.stringify(body.error)}`);
  const result = body.result;
  return {
    isError: !!result.isError,
    state: result.isError ? result.content[0].text : JSON.parse(result.content[0].text),
    image: result.content.find(c => c.type === "image") ?? null,
    raw: result,
  };
}

function inspectImage(filePath) {
  const info = execFileSync("magick", [
    filePath,
    "-format", "%wx%h %m colors=%k p0=%[pixel:p{0,0}]",
    "info:",
  ], { encoding: "utf8" }).trim();
  const alpha = execFileSync("magick", [
    filePath,
    "-alpha", "set",
    "-channel", "A",
    "-separate",
    "-format", "alphaMin=%[min] alphaMax=%[max]",
    "info:",
  ], { encoding: "utf8" }).trim();
  const colors = Number(info.match(/colors=(\d+)/)?.[1] ?? "0");
  const alphaMax = Number(alpha.match(/alphaMax=([0-9.eE+-]+)/)?.[1] ?? "0");
  return { info, alpha, colors, alphaMax };
}

function compareImages(pathA, pathB) {
  const res = spawnSync("magick", ["compare", "-metric", "RMSE", pathA, pathB, "null:"], {
    encoding: "utf8",
  });
  if (res.error) throw res.error;
  if (res.status !== 0 && res.status !== 1) {
    throw Error(`magick compare failed (exit ${res.status}): ${(res.stderr || res.stdout || "").trim()}`);
  }
  // ImageMagick writes the metric to stderr on both exit 0 (identical) and exit 1 (different).
  const raw = (res.stderr || res.stdout || "").trim();
  const norm = raw.match(/\(([0-9.eE+-]+)\)/);
  const lead = raw.match(/^([0-9.eE+-]+)/);
  const rmse = norm ? Number(norm[1]) : lead ? Number(lead[1]) : Number.NaN;
  if (!Number.isFinite(rmse)) throw Error(`Unparseable magick compare metric: ${JSON.stringify(raw)}`);
  return { raw, rmse };
}

function assert(cond, msg) {
  if (!cond) throw Error("ASSERTION FAILED: " + msg);
}

const report = [];
const log = line => {
  report.push(line);
  console.log(line);
};

async function launchHardwareWebGpuBrowser() {
  let chromiumReason = "skipped via BROWSER_ENGINE=firefox";
  const tryChromium = async () => {
    const b = await chromium.launch({ headless: true, args: FLAGS });
    try {
      const p = await b.newPage();
      await p.goto(STUDIO, { waitUntil: "domcontentloaded", timeout: 10_000 });
      const probe = await Promise.race([
        p.evaluate(async () => {
          const a = await navigator.gpu?.requestAdapter();
          if (!a) return { ok: false, reason: "requestAdapter returned null" };
          try {
            const d = await a.requestDevice();
            d.destroy();
            return { ok: true, reason: `${a.info?.vendor ?? ""} ${a.info?.architecture ?? ""}`.trim() };
          } catch (e) {
            return { ok: false, reason: String(e).split("\n")[0] };
          }
        }).catch(e => ({ ok: false, reason: String(e) })),
        new Promise(r => setTimeout(() => r({ ok: false, reason: "requestDevice timed out (4s)" }), 4000)),
      ]);
      await p.close();
      if (probe.ok) return { browser: b, engine: "chromium", chromiumReason: `ok (${probe.reason})` };
      chromiumReason = probe.reason;
      await b.close();
      return null;
    } catch (e) {
      chromiumReason = String(e).split("\n")[0];
      await b.close().catch(() => {});
      return null;
    }
  };
  if (process.env.BROWSER_ENGINE !== "firefox") {
    const chrome = await tryChromium();
    if (chrome) return chrome;
  }
  const ffPath = process.env.FIREFOX_EXECUTABLE ?? "/tmp/tt-playwright/firefox-1543/firefox/firefox";
  const ff = await firefox.launch({
    ...(existsSync(ffPath) ? { executablePath: ffPath } : {}),
    headless: true,
    firefoxUserPrefs: { "dom.webgpu.enabled": true, "gfx.webgpu.ignore-blocklist": true },
  });
  return { browser: ff, engine: "firefox", chromiumReason };
}

const { browser, engine, chromiumReason } = await launchHardwareWebGpuBrowser();
log(`browser: ${engine} (hardware WebGPU; chromium probe: ${chromiumReason})`);
try {
  // 1. Desktop (1280x900) full R1-R5 live hardware WebGPU MCP proof
  {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1 });
    try { await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(STUDIO).origin }); } catch {}
    const page = await context.newPage();
    await page.addInitScript(() => {
      window.__lastCopied = null;
      const orig = navigator.clipboard?.writeText?.bind(navigator.clipboard);
      try {
        Object.defineProperty(navigator, "clipboard", {
          configurable: true,
          value: {
            writeText: async text => {
              window.__lastCopied = text;
              if (orig) try { await orig(text); } catch {}
            },
            readText: async () => window.__lastCopied ?? "",
          },
        });
      } catch {}
    });
    const errors = [];
    page.on("pageerror", e => errors.push("pageerror: " + e.message));
    page.on("console", m => { if (m.type() === "error") errors.push("console: " + m.text()); });

    await page.goto(STUDIO, { waitUntil: "domcontentloaded" });
    try {
      await page.locator(".gd-note").filter({ hasText: /foliage/ }).first().waitFor({ timeout: 60_000 });
    } catch {
      const body = await page.evaluate(() => document.body.innerText.slice(0, 300));
      assert(false, `INCONCLUSIVE: hardware WebGPU renderer did not become ready (${body})`);
    }

    await page.getByRole("button", { name: "AI Fit", exact: true }).click();
    await page.getByRole("button", { name: "Start live session" }).click();
    await page.getByText("Waiting for AI…").waitFor({ timeout: 15_000 });

    const fit = page.locator("section.fit");
    const liveCard = fit.locator('section.fit-card[aria-labelledby="fit-live"]');
    const code = (await liveCard.locator(".fit-code strong").innerText()).trim();
    assert(/^[0-9A-Z]{4}-[0-9A-Z]{4}$/.test(code), `Unexpected session code: ${code}`);
    assert(await liveCard.locator(".fit-code").isVisible(), "Session code should be visible while waiting");

    // Verify copied connect-and-wait prompt (R2)
    await page.getByRole("button", { name: "Copy prompt for Claude / ChatGPT" }).click();
    const copied = await page.evaluate(() => navigator.clipboard.readText());
    assert(copied.includes("Connect to Telperion Tree Studio using the MCP server at"), "Prompt missing connect text");
    assert(copied.includes(`My live session code is ${code}.`), "Prompt missing session code");
    assert(copied.includes("Use get_studio_state to verify the connection, confirm you’re connected, then wait for my next message. Leave Studio unchanged."), "Prompt missing connect-and-wait line");
    assert(!copied.includes("apply_patch") && !copied.includes("publish_to_library"), "Prompt must not instruct immediate editing/publishing");
    log(`desktop: R2 prompt verified (${code})`);

    await page.screenshot({ path: `${OUT_DIR}/ui-desktop-waiting.png` });

    // Step 1: get_studio_state -> Studio transitions to "AI connected" and HIDES session code (R3)
    const st0 = await rpc("get_studio_state", { session_code: code });
    assert(!st0.isError, `get_studio_state failed: ${st0.state}`);
    assert(st0.state.tree.base_preset === "european-beech", `Expected beech preset, got ${st0.state.tree.base_preset}`);
    assert(st0.state.tree.draft_name === null, "Initial draft_name should be null");
    assert(st0.state.metrics.floret_instances === 0, `Expected 0 florets on beech, got ${st0.state.metrics.floret_instances}`);
    assert(st0.state.metrics.flowering.enabled === false, "Beech flowering should be dormant");
    assert(typeof st0.state.metrics.flowering.hint === "string" && st0.state.metrics.flowering.hint.includes("/supernatural/enabled"), "Missing flowering hint");

    await page.getByText("AI connected").waitFor({ timeout: 10_000 });
    assert((await liveCard.locator(".fit-code").count()) === 0, "Session code must be hidden after AI connects");
    assert((await liveCard.locator(".fit-field").count()) === 0, "MCP URL box must be hidden after AI connects");
    assert((await liveCard.locator("details").count()) === 0, "Setup guide must be hidden after AI connects");
    assert((await page.getByRole("button", { name: "Copy prompt for Claude / ChatGPT" }).count()) === 0, "Copy prompt button must be hidden after AI connects");
    assert(await page.getByRole("button", { name: "Disconnect" }).isVisible(), "Disconnect button must remain visible");
    log(`desktop: R3 transitioned to AI connected and hid code/copy/guide`);
    await page.screenshot({ path: `${OUT_DIR}/ui-desktop-connected.png` });

    // Step 2: capture_view whole/front (R1.1)
    const shot1 = await rpc("capture_view", { session_code: code, view: "whole", camera: "front" });
    assert(!shot1.isError, `capture_view whole/front error: ${shot1.state}`);
    assert(shot1.image && shot1.image.data, `capture_view whole/front missing image: ${JSON.stringify(shot1.state)}`);
    const ext1 = shot1.image.mimeType === "image/jpeg" ? "jpg" : "webp";
    const p1 = `${OUT_DIR}/mcp-1-whole-front.${ext1}`;
    await writeFile(p1, Buffer.from(shot1.image.data, "base64"));
    const m1 = inspectImage(p1);
    assert(m1.alphaMax > 0 && m1.colors > 1, `mcp-1 blank: ${m1.info} ${m1.alpha}`);
    log(`desktop: mcp-1-whole-front (${shot1.image.mimeType}, ${Buffer.from(shot1.image.data, "base64").length} B) -> ${m1.info} ${m1.alpha}`);

    // Confirm connected state persists after read and code stays hidden
    await page.getByText("AI connected").waitFor({ timeout: 5_000 });
    assert((await fit.locator(".fit-code").count()) === 0, "Session code reappeared after capture_view");

    // Step 3: Wait idle (calm, 0 rAF running) and recapture (R1.2)
    await new Promise(r => setTimeout(r, 1500));
    const shot2 = await rpc("capture_view", { session_code: code });
    assert(!shot2.isError && shot2.image, `idle recapture failed: ${JSON.stringify(shot2.state)}`);
    const ext2 = shot2.image.mimeType === "image/jpeg" ? "jpg" : "webp";
    const p2 = `${OUT_DIR}/mcp-2-idle-recapture.${ext2}`;
    await writeFile(p2, Buffer.from(shot2.image.data, "base64"));
    const m2 = inspectImage(p2);
    assert(m2.alphaMax > 0 && m2.colors > 1, `mcp-2 idle recapture blank: ${m2.info} ${m2.alpha}`);
    log(`desktop: mcp-2-idle-recapture (${shot2.image.mimeType}, ${Buffer.from(shot2.image.data, "base64").length} B) -> ${m2.info} ${m2.alpha}`);

    // Step 4: capture_view bare/side (R1.3)
    const shot3 = await rpc("capture_view", { session_code: code, view: "bare", camera: "side" });
    assert(!shot3.isError && shot3.image, `bare/side capture failed: ${JSON.stringify(shot3.state)}`);
    const ext3 = shot3.image.mimeType === "image/jpeg" ? "jpg" : "webp";
    const p3 = `${OUT_DIR}/mcp-3-bare-side.${ext3}`;
    await writeFile(p3, Buffer.from(shot3.image.data, "base64"));
    const m3 = inspectImage(p3);
    assert(m3.alphaMax > 0 && m3.colors > 1, `mcp-3 bare/side blank: ${m3.info} ${m3.alpha}`);
    const selfDiff = compareImages(p1, p1);
    assert(selfDiff.rmse === 0, `Identical image self-check failed: ${selfDiff.raw}`);
    const diff13 = compareImages(p1, p3);
    assert(diff13.rmse > 0.01, `mcp-3 bare/side too close to whole/front: ${diff13.raw}`);
    log(`desktop: mcp-3-bare-side (${shot3.image.mimeType}, ${Buffer.from(shot3.image.data, "base64").length} B) -> ${m3.info} ${m3.alpha} | RMSE vs whole/front: ${diff13.raw} (self=${selfDiff.raw})`);

    // Restore whole/front before edit so edit comparison is apples-to-apples
    await rpc("set_view", { session_code: code, view: "whole", camera: "front" });

    // Step 5: apply_patch changing /traits/form/crownClearFrac 0.26 -> 0.17 (R1.4)
    const edit = await rpc("apply_patch", {
      session_code: code,
      set: { "/traits/form/crownClearFrac": 0.17 },
      note: "lower crown clearance",
    });
    assert(!edit.isError && edit.image, `apply_patch failed or missing image: ${JSON.stringify(edit.state)}`);
    const ext4 = edit.image.mimeType === "image/jpeg" ? "jpg" : "webp";
    const p4 = `${OUT_DIR}/mcp-4-after-edit.${ext4}`;
    await writeFile(p4, Buffer.from(edit.image.data, "base64"));
    const m4 = inspectImage(p4);
    assert(m4.alphaMax > 0 && m4.colors > 1, `mcp-4 after-edit blank: ${m4.info} ${m4.alpha}`);
    const diff14 = compareImages(p1, p4);
    assert(diff14.rmse > 0.005, `mcp-4 after-edit too close to step 0: ${diff14.raw}`);
    log(`desktop: mcp-4-after-edit step=${edit.state.step} (${edit.image.mimeType}, ${Buffer.from(edit.image.data, "base64").length} B) -> ${m4.info} ${m4.alpha} | RMSE vs step 0: ${diff14.raw}`);

    // R4 checks: draft_name in header + incomplete_draft preview + revert_to_step(0)
    await rpc("set_tree_metadata", { session_code: code, common_name: "Yoshino cherry" });
    await page.locator("header .summary strong").filter({ hasText: "Yoshino cherry" }).waitFor({ timeout: 5_000 });
    const incomplete = await rpc("publish_to_library", { session_code: code });
    assert(!incomplete.isError && incomplete.state.status === "incomplete_draft", `Expected incomplete_draft, got ${JSON.stringify(incomplete.state)}`);
    assert((await page.locator("dialog.library[open]").count()) === 0, "Incomplete dry-run must not open Publish dialog");
    log(`desktop: R4 header displays draft_name and publish_to_library returned incomplete_draft (${incomplete.state.missing_fields.join(", ")})`);

    const rev = await rpc("revert_to_step", { session_code: code, step: 0 });
    assert(!rev.isError && rev.state.step === 0, `revert_to_step(0) failed: ${JSON.stringify(rev.state)}`);

    // Step 6: select_preset("laurelin") + capture_view({ camera: "closeup_crown" }) -> floret_instances > 0 (R1.4 + R4 + R5)
    const laur = await rpc("select_preset", { session_code: code, id: "laurelin" });
    assert(!laur.isError, `select_preset(laurelin) failed: ${JSON.stringify(laur.state)}`);
    assert(laur.state.carried_over_draft.has_metadata === true, "Expected carried_over_draft.has_metadata === true");
    assert(typeof laur.state.age === "number" && typeof laur.state.seed === "number", "select_preset missing age/seed");
    assert(laur.state.metrics.floret_instances > 0, `Expected floret_instances > 0 on Laurelin, got ${laur.state.metrics.floret_instances}`);
    assert(laur.state.metrics.flowering.enabled === true, "Expected flowering.enabled === true on Laurelin");

    const shot5 = await rpc("capture_view", { session_code: code, camera: "closeup_crown" });
    assert(!shot5.isError && shot5.image, `flowering closeup failed: ${JSON.stringify(shot5.state)}`);
    assert(shot5.state.metrics.floret_instances > 0, `Expected floret_instances > 0 in closeup capture`);
    const ext5 = shot5.image.mimeType === "image/jpeg" ? "jpg" : "webp";
    const p5 = `${OUT_DIR}/mcp-5-flowering-closeup.${ext5}`;
    await writeFile(p5, Buffer.from(shot5.image.data, "base64"));
    const m5 = inspectImage(p5);
    assert(m5.alphaMax > 0 && m5.colors > 1, `mcp-5 flowering closeup blank: ${m5.info} ${m5.alpha}`);
    log(`desktop: mcp-5-flowering-closeup florets=${shot5.state.metrics.floret_instances} (${shot5.image.mimeType}, ${Buffer.from(shot5.image.data, "base64").length} B) -> ${m5.info} ${m5.alpha}`);

    // Disconnect resets state and fresh session shows new code
    await page.getByRole("button", { name: "Disconnect" }).click();
    await page.getByRole("button", { name: "Start live session" }).waitFor({ timeout: 5_000 });
    await page.getByRole("button", { name: "Start live session" }).click();
    await page.getByText("Waiting for AI…").waitFor({ timeout: 15_000 });
    const newCode = (await fit.locator(".fit-code strong").innerText()).trim();
    assert(newCode !== code, "Fresh session should show a new session code");
    log(`desktop: Disconnect + fresh session reset verified (new code ${newCode})`);
    assert(errors.length === 0, `Desktop page errors: ${errors.join(" | ")}`);
    await context.close();
  }

  // 2. Phone (390x844) Waiting vs Connected UI screenshots (R3)
  {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 1 });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", e => errors.push("pageerror: " + e.message));
    page.on("console", m => { if (m.type() === "error") errors.push("console: " + m.text()); });

    await page.goto(STUDIO, { waitUntil: "domcontentloaded" });
    await page.getByText(/foliage/).first().waitFor({ timeout: 60_000 });
    await page.getByRole("button", { name: "Show panel" }).click();
    await page.getByRole("button", { name: "AI Fit", exact: true }).click();
    await page.getByRole("button", { name: "Start live session" }).click();
    await page.getByText("Waiting for AI…").waitFor({ timeout: 15_000 });

    const fit = page.locator("section.fit");
    const code = (await fit.locator(".fit-code strong").innerText()).trim();
    await page.screenshot({ path: `${OUT_DIR}/ui-phone-waiting.png` });

    const st = await rpc("get_studio_state", { session_code: code });
    assert(!st.isError, `phone get_studio_state failed: ${st.state}`);
    await page.getByText("AI connected").waitFor({ timeout: 10_000 });
    assert((await fit.locator(".fit-code").count()) === 0, "Phone session code must be hidden after AI connects");
    await page.screenshot({ path: `${OUT_DIR}/ui-phone-connected.png` });

    const overflow = await page.evaluate(() => document.documentElement.scrollWidth > innerWidth);
    assert(!overflow, "Phone layout has horizontal overflow");
    log(`phone: waiting vs connected screenshots captured, code hidden, overflow=${overflow}`);
    assert(errors.length === 0, `Phone page errors: ${errors.join(" | ")}`);
    await context.close();
  }

  await writeFile(`${OUT_DIR}/qa-live.txt`, report.join("\n") + "\n");
  console.log("ALL LIVE HARDWARE WEBGPU MCP CHECKS PASSED");
} finally {
  await browser.close();
}
