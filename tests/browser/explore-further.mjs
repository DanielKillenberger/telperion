// Going on from a tree: moods, small steps with a part kept, further out, other
// ages and seeds, on a computer and on a phone (spec
// the-studio-leads-to-trees-nobody-has-named). Needs WebGPU and nothing of the
// library but its answer; MCP_URL names a local relay and adds an AI client's way.
// SHOTS names a directory for pictures; ONLY picks "computer", "phone", "narrow" or "ai".
// Every fault is said at the end, not only the first.
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { chromium } from "playwright";

const url = new URL(process.env.BROWSER_URL ?? "http://localhost:8788");
assert(["localhost", "127.0.0.1"].includes(url.hostname));
const { SHOTS: shots, ONLY: only, MCP_URL: relay } = process.env;
if (shots) mkdirSync(shots, { recursive: true });
const phone = { deviceScaleFactor: 2, isMobile: true, hasTouch: true };
const screens = {
  computer: { viewport: { width: 1280, height: 900 } },
  phone: { viewport: { width: 390, height: 844 }, ...phone },
  narrow: { viewport: { width: 375, height: 812 }, ...phone },
};
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
const faults = [];

/** Whatever can be pressed lies on the screen, is high enough for a finger and cuts no words. */
const audit = touch => {
  const wrong = [], wide = document.documentElement.clientWidth;
  if (document.documentElement.scrollWidth > wide + 1) wrong.push("the page scrolls sideways");
  for (const el of document.querySelectorAll("button,input,a[href]")) {
    const box = el.getBoundingClientRect(), name = el.getAttribute("aria-label") ?? el.textContent.trim();
    if (!box.width || el.closest("[inert]") || getComputedStyle(el).visibility === "hidden") continue;
    // The moods are a row a thumb pulls in; a card's own buttons lie on the card.
    const row = el.closest(".chips:not(.keeps)"), card = el.closest(".find-bar")?.getBoundingClientRect() ?? { left: 0, right: wide };
    if (!(row && row.scrollWidth > row.clientWidth) && (box.left < card.left - 1 || box.right > card.right + 1)) wrong.push(`${name} runs off its card`);
    if (touch && el.type !== "range" && box.height < 43.5) wrong.push(`${name} is ${Math.round(box.height)} px high`);
    if (el.matches("button") && el.scrollWidth > el.clientWidth + 1) wrong.push(`${name} is cut off`);
  }
  for (const label of document.querySelectorAll(".finds .tile .label")) {
    const tile = label.closest(".tile");
    if (getComputedStyle(tile).overflowY !== "visible" && label.getBoundingClientRect().bottom > tile.getBoundingClientRect().bottom + 1) {
      wrong.push(`${label.textContent} is clipped by its tile`);
    }
  }
  const way = document.querySelector(".more-like")?.getBoundingClientRect();
  for (const el of way ? document.querySelectorAll("header,.lighting-rigs,.dock,.phone-bar") : []) {
    const box = el.getBoundingClientRect();
    if (box.width && box.left < way.right && way.left < box.right && box.top < way.bottom && way.top < box.bottom) wrong.push(`the way into the explorer covers ${el.className}`);
  }
  return wrong;
};

async function open(kind) {
  const context = await browser.newContext(screens[kind] ?? screens.computer), page = await context.newPage();
  page.on("pageerror", error => faults.push(`${kind}: ${error.message}`));
  let n = 0;
  const button = name => page.getByRole("button", { name, exact: true });
  const tiles = page.locator(".finds [data-find]");
  return {
    context, page, button, tiles,
    /** Waits for an address, which follows a click a moment later. */
    at: (want, what) => page.waitForFunction(([want, plain]) => {
      const now = decodeURIComponent(location.pathname + location.search);
      return plain ? now === want : new RegExp(want).test(now);
    }, [want.source ?? want, typeof want === "string"], { timeout: 15_000 }).catch(() => { throw Error(what ?? `never at ${want}`); }),
    path: () => page.evaluate(() => decodeURIComponent(location.pathname + location.search)),
    async shot(name) {
      await page.waitForTimeout(400);
      if (shots) await page.screenshot({ path: `${shots}/${kind}-${String(++n).padStart(2, "0")}-${name}.png` });
      for (const wrong of await page.evaluate(audit, kind !== "computer" && kind !== "ai")) faults.push(`${kind} ${name}: ${wrong}`);
    },
    grown: count => page.waitForFunction(count => document.querySelectorAll(".finds [data-find]").length >= count, count, { timeout: 60_000 }),
    async stands() {
      await page.waitForFunction(() => document.querySelector(".find-still")
        || document.querySelector(".walk > button:first-child:enabled, .trail-acts button:enabled"), null, { timeout: 60_000 });
      if (await page.locator(".find-still").count()) throw Error("INCONCLUSIVE: no WebGPU adapter");
    },
  };
}

async function walk(kind) {
  const { context, page, button, tiles, path, at, shot, grown, stands } = await open(kind);
  // How long the page stood still at most, while trees grow behind it.
  await page.addInitScript(() => {
    let last = performance.now();
    window.stillest = 0;
    const beat = now => { window.stillest = Math.max(window.stillest, now - last); last = now; requestAnimationFrame(beat); };
    requestAnimationFrame(beat);
  });

  // A mood narrows the sheet and has an address.
  await page.goto(url.href);
  for (const [name, mood] of [["In blossom", "blossom"], ["Red and gold", "red-and-gold"], ["Small trees", "small"], ["Umbrellas", "umbrellas"]]) {
    await page.getByLabel("What kind of tree").selectOption({ label: name });
    await at("/?mood=" + mood);
    await grown(kind === "computer" ? 8 : 4);
    await shot(mood);
  }
  await page.getByLabel("What kind of tree").selectOption("");
  await at("/");
  assert.equal(await tiles.first().getAttribute("data-find"), "o01");

  // Small steps, the bark kept; the tree itself stands first among them.
  await page.locator("[data-find=o28]").click();
  await stands();
  await shot("tree");
  await button("More like this").click();
  await button("You are here").waitFor();
  await button("Keep the bark").click();
  await at("/find/o28/like?keep=bark");
  await page.evaluate(() => { window.stillest = 0; });
  await grown(kind === "computer" ? 12 : 6);
  console.log(`${kind}: the page stood still for ${Math.round(await page.evaluate(() => window.stillest))} ms at most while the sheet grew`);
  await shot("like");
  await button("You are here").click();
  await at("/find/o28");
  await stands();
  await button("Tree actions").click();
  await button("Further out").click();
  assert.equal(await button("Keep the bark").getAttribute("aria-pressed"), "true", "what was kept stays kept at the tree itself");
  await button("Done").click();
  await button("More like this").click();
  await at("/find/o28/like?keep=bark");
  await tiles.nth(1).click();
  await at(/^\/find\/o28~\w{4}~n4/);
  await stands();
  const near = await path();
  await shot("near");

  // Further out, on, and off in another direction; the way leads back too.
  await button("Tree actions").click();
  await button("Further out").click();
  assert.equal(await button("Keep the bark").getAttribute("aria-pressed"), "true", "what was kept stays kept");
  for (let step = 1; step <= 3; step++) {
    if (!await button("One step further").isEnabled()) { await button("Another direction").click(); } else await button("One step further").click();
    await page.waitForTimeout(100);
    await page.waitForFunction(() => /^Growing/.test(document.querySelector(".trail > p")?.textContent ?? "") === false, null, { timeout: 60_000 });
    await stands();
  }
  await at(/^\/find\/o28~\w{4}~n4\w+~f4/);
  // The trail can report the end of a direction before its last tree is drawn.
  await page.locator(".trail-head span").filter({ hasText: /[\d.]+ m tall/ }).waitFor();
  await shot("further");
  const out = await path(), height = await page.locator(".trail-head span").textContent();
  await page.getByRole("slider", { name: "How far from the tree you left" }).press("Home");
  await at(near);
  await stands();
  await shot("trail-start");
  await button("Done").click();

  // Its address alone opens the same tree.
  await page.goto(url.origin + out);
  await stands();
  const tall = /[\d.]+ m tall/.exec(height)[0];
  await page.locator(".find-name").filter({ hasText: tall }).waitFor();

  // The walk is random. Its mature tree can have no viable crown at twelve.
  // Check that exact refusal, and still open a real 12-year-old from the sheet.
  const beside = async name => {
    await button("Tree actions").click();
    await button("Ages and siblings").click();
    await page.waitForFunction(() => document.querySelectorAll(".finds .even .tile:not(.growing)").length === 12, null, { timeout: 90_000 });
    await shot(name);
    assert.equal(await page.locator(".finds .label").count(), 12);
  };
  const openAge = async label => {
    const sheet = await path();
    await button(label).click();
    await stands();
    const age = label.split(",")[0];
    await page.locator(".find-name").filter({ hasText: age + " old" }).waitFor();
    await page.goBack();
    await at(sheet);
    await page.getByRole("heading", { name: "Side by side" }).waitFor();
  };
  await beside("beside");
  if (!await button("12 years").count()) {
    const missing = page.locator(".finds .none").filter({ has: page.getByText("12 years", { exact: true }) });
    assert.equal(await missing.locator("p").innerText(), "What grows here is no tree yet.");
    // Open another age of the walked tree before leaving its own sheet.
    const other = page.getByRole("button", { name: /^\d+ years$/ }).first();
    const current = page.getByRole("button", { name: /^\d+ years, this one$/ });
    const available = await other.count() ? other : current;
    await openAge(await available.getAttribute("aria-label"));
    await page.goto(url.origin + "/find/t_european-beech");
    await stands();
    await beside("beside-beech");
  }
  await openAge("12 years");

  // A known tree goes on from where it stands, and keeps its name until it changes.
  await page.goto(url.origin + "/tree/european-beech");
  await page.locator(".more-like").waitFor({ timeout: 60_000 });
  await page.waitForTimeout(2500);
  await shot("known");
  if (kind === "computer") {
    await page.keyboard.press("h");
    await shot("known-alone");
  }
  await page.locator(".more-like").click();
  await button("You are here").click();
  await stands();
  const known = await path();
  assert.match(known, /^\/find\/t_european-beech(~\w{4}~s\w+)?$/);
  await page.locator(".find-name").filter({ hasText: "European beech" }).waitFor();
  await shot("from-known");
  await button("More like this").click();
  await grown(3);
  await button("You are here").click();
  await stands();
  assert.equal(await path(), known);
  await button("Shape this tree").click();
  await page.locator("#drawer").first().waitFor();
  await context.close();
  console.log(`${kind}: moods, small steps, further out, ages and siblings`);
}

/** The same steps by an AI client, in the visitor's own tab. */
async function ask() {
  const { context, page, shot } = await open("ai");
  await page.goto(url.origin + "/tree/european-beech");
  await page.locator(".workspace-title").first().waitFor();
  await page.locator("[data-opens=edit]").click();
  await page.locator(".task").selectOption("AI Fit");
  await page.getByRole("button", { name: "Start live session" }).click();
  const code = (await page.locator(".fit-code strong").textContent()).trim();
  const call = async (name, args = {}) => {
    const response = await fetch(relay, { method: "POST", headers: { "Content-Type": "application/json", Accept: "application/json, text/event-stream" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { session_code: code, ...args } } }) });
    const { isError, content } = (await response.json()).result, { text } = content.find(part => part.type === "text");
    if (isError) throw Error(`${name}: ${text}`);
    const reply = JSON.parse(text);
    if (reply.status === "running") return call(name, { ...args, ...(reply.direction !== undefined && { direction: reply.direction }) });
    console.log(name, JSON.stringify({ step: reply.step, height: reply.metrics?.height_m, kept: reply.kept, direction: reply.direction, status: reply.status, ended: reply.ended, picture: content.some(part => part.type === "image") }));
    return reply;
  };
  await call("find_new_tree", { mood: "small" });
  await shot("found");
  await call("more_like_this", { keep: ["crown"] });
  const { direction } = await call("go_further_out", { keep: ["bark"] });
  await call("go_further_out", { keep: ["bark"], direction });
  await shot("further");
  const claim = await call("claim_tree", { name: "Lantern", finder: "Mira" });
  assert.match(claim.status, /awaiting_user_confirmation|ready_to_publish/);
  await shot("claim");
  await context.close();
}

try {
  for (const kind of Object.keys(screens)) if (!only || only === kind) await walk(kind);
  if (relay && (!only || only === "ai")) await ask();
} finally { await browser.close(); }
assert.deepEqual(faults, []);
console.log("PASS going on from a tree");
