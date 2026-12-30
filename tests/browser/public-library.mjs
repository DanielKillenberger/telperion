// From a finished tree to a friend's screen, on a computer and on a phone
// (spec anyone-can-add-their-own-tree-to-the-library). Runs against local Pages
// dev with LOCAL_DEV=true and local D1 + R2 (docs/public-library-deploy.md), and
// needs WebGPU: a person adds the tree they see.
// SHOTS names a directory for pictures; ONLY picks "computer" or "phone"; MCP_URL
// names a local relay and adds the way from an AI client.
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { chromium } from "playwright";

const url = new URL(process.env.BROWSER_URL ?? "http://localhost:8788");
assert(["localhost", "127.0.0.1"].includes(url.hostname));
const { SHOTS: shots, ONLY: only, MCP_URL: relay } = process.env;
if (shots) mkdirSync(shots, { recursive: true });
const screens = {
  computer: { viewport: { width: 1280, height: 900 } },
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
};
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });

/** Waits until the tree stands. Without an adapter nothing is proven. */
async function stands(page) {
  await page.waitForFunction(() => document.querySelector(".gpu-help")
    || document.querySelector(".gd-canvas[data-built=true]"), null, { timeout: 90_000 });
  if (await page.locator(".gpu-help").count()) throw Error("INCONCLUSIVE: no WebGPU adapter");
}

/** A dialog's controls lie inside it, are big enough for a finger and cut no words. */
const audit = phone => {
  const at = document.querySelector("dialog[open]"), box = at.getBoundingClientRect(), wrong = [];
  if (at.scrollWidth > at.clientWidth + 1) wrong.push("the dialog scrolls sideways");
  for (const el of at.querySelectorAll("button,input,select,textarea,summary")) {
    const r = el.getBoundingClientRect(), name = el.getAttribute("aria-label") ?? (el.textContent || el.id);
    if (!r.width || el.closest(".tags")) continue;
    if (r.left < box.left - 1 || r.right > box.right + 1) wrong.push(name + " runs out of the dialog");
    if (phone && r.height < 43.5) wrong.push(`${name} is ${r.height} px high`);
    if (el.matches("button") && el.scrollWidth > el.clientWidth + 1) wrong.push(name + " is cut off");
  }
  return wrong;
};

async function open(kind) {
  const context = await browser.newContext(screens[kind]);
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: url.origin });
  const page = await context.newPage(), errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const dialog = page.getByRole("dialog");
  let n = 0;
  const shot = async (name, dialogOpen = true) => {
    await page.waitForTimeout(400);
    if (shots) await page.screenshot({ path: `${shots}/${kind}-${String(++n).padStart(2, "0")}-${name}.png` });
    if (dialogOpen) assert.deepEqual(await page.evaluate(audit, kind === "phone"), [], `${kind} ${name}`);
  };
  return { context, page, errors, dialog, shot, async click(name) {
    if (name === "Add to library" || name === "Browse Library") {
      await page.locator('[data-opens="menu"]').click();
      return page.locator("#phone-sheet").getByRole("button", { name, exact: true }).click();
    }
    return page.getByRole("button", { name, exact: true }).click();
  } };
}

/** A visitor reports the name of the tree on the screen, with the keyboard alone. */
async function reports({ page, dialog, shot }, name) {
  const item = page.getByRole("button", { name: "Report this name", exact: true });
  const asking = page.locator("dialog.report-name"), reason = dialog.getByLabel("What is wrong with it?");
  const press = async at => { await at.focus(); await page.keyboard.press("Enter"); };
  await press(page.locator('[data-opens="menu"]'));
  assert((await item.boundingBox()).height >= 43.5);
  await press(item);
  await asking.getByText(name).waitFor();
  await page.keyboard.press("Escape");
  await asking.waitFor({ state: "detached" });
  assert(await item.evaluate(el => el === document.activeElement), "the focus comes back");
  await page.keyboard.press("Enter");
  await reason.fill("It insults a person.");
  await shot("report");
  const send = async () => {
    await page.waitForTimeout(3500);
    await press(dialog.getByRole("button", { name: "Send report", exact: true }));
  };
  await page.route("**/report", route => route.fulfill({ status: 503, json: { error: "Reports are not available yet" } }));
  await send();
  await dialog.getByRole("alert").filter({ hasText: "not available yet" }).waitFor();
  assert.equal(await reason.inputValue(), "It insults a person.");
  await shot("report-refused");
  await page.unroute("**/report");
  await send();
  await dialog.getByText("We got your report").waitFor();
  await shot("report-thanks");
  await page.keyboard.press("Enter");
  await asking.waitFor({ state: "detached" });
}

async function walk(kind) {
  const { context, page, errors, dialog, shot, click } = await open(kind);
  const phone = kind === "phone", name = `Crooked beech ${Date.now()}`;
  const field = label => dialog.getByLabel(label, { exact: true });
  const add = dialog.getByRole("button", { name: "Add to library", exact: true });
  const says = text => dialog.locator(".trouble").filter({ hasText: text }).waitFor({ timeout: 30_000 });
  // The human check, where the build has one, hands over its token within moments.
  const checked = () => page.waitForTimeout(3500);
  const post = answer => page.route("**/api/trees", route => route.request().method() === "POST" ? route.fulfill(answer) : route.fallback());
  const reshape = async () => {
    await click("Change its shape");
    assert.equal(await page.locator(".task").inputValue(), "Sculpt");
    const angle = page.getByLabel("Branch angle slider");
    assert.notEqual(await angle.inputValue(), "0.9");
    await angle.fill("0.9");
  };
  await page.goto(url.href + "tree/european-beech");
  await stands(page);

  // A built-in tree is ours; the form says so and leads to changing it.
  if (phone) {
    assert.equal(await page.locator(".add-pill").count(), 0, "an untouched tree offers nothing");
  }
  await shot("untouched", false);
  await click("Add to library");
  await page.getByText("This is our European beech as it comes").waitFor();
  assert.equal(await dialog.locator("form").count(), 0, "an untouched tree cannot be added under another name");
  await shot("untouched-form");
  await reshape();
  await page.waitForTimeout(600);
  await stands(page);
  await page.locator(".workspace-title").filter({ hasText: /European beech.*40 years/ }).waitFor();
  assert.equal(await page.getByLabel("Branch angle slider").inputValue(), "0.9");
  if (phone) await click("Close Shape");
  await shot("changed", false);
  if (!phone) for (const width of [1024, 1280]) {
    await page.setViewportSize({ width, height: 900 });
    await page.waitForTimeout(400);
    if (width === 1024) await shot("changed-1024", false);
    assert.deepEqual(await page.evaluate(() => {
      const parts = [...document.querySelectorAll("header .brand, header > nav > *, header .site-actions > *")].filter(el => el.checkVisibility());
      const boxes = parts.map(el => [el.textContent, el.getBoundingClientRect()]);
      return boxes.flatMap(([a, r], i) => [
        ...(r.right > innerWidth || r.left < 0 ? [a + " runs off"] : []),
        ...boxes.slice(i + 1).filter(([, q]) => Math.min(r.right, q.right) - Math.max(r.left, q.left) > 1
          && Math.min(r.bottom, q.bottom) - Math.max(r.top, q.top) > 1).map(([b]) => `${a} overlaps ${b}`)]);
    }), [], `the bar at ${width}`);
  }

  // The library keeps the tree alone, so one grown beside a wall is not passed off as it.
  if (!phone) {
    await page.locator(".task").selectOption("Scene");
    await click("Obstacles & Pruning");
    await click("Wall");
    await click("Place beside the tree");
    await page.waitForTimeout(600);
    await stands(page);
    await click("Add to library");
    await dialog.getByText("grew around obstacles").waitFor();
    await shot("walled");
    await click("Remove cuts and obstacles");
    await field("Name of your tree").waitFor();
    await click("Close");
    // A cut that is only tried stands on the canvas too.
    await page.getByRole("button", { name: /^Pruning/ }).click();
    await click("Cut above a plane");
    await click("Preview cut");
    await page.locator(".env-outcome").waitFor({ timeout: 60_000 });
    await click("Add to library");
    await click("Remove cuts and obstacles");
    await field("Name of your tree").waitFor();
    await click("Close");
    // The end of a blend is one of its trees as it comes.
    await page.locator(".task").selectOption("Blend");
    await dialog.getByRole("button", { name: "Silver birch", exact: true }).click();
    await page.locator(".ingredients input").fill("0");
    await stands(page);
    await click("Add to library");
    await dialog.getByText(/This blend is all .+ so far/).waitFor();
    assert.equal(await dialog.locator("form").count(), 0);
    await click("Close");
    // Taken into the editor it is named by its blend, not by the tree it is counted from.
    await page.locator(".ingredients input").fill("1");
    await stands(page);
    await click("Keep this tree");
    await stands(page);
    await click("Add to library");
    await dialog.getByText("More about this tree").click();
    assert.equal(await field("Scientific name").inputValue(), "");
    assert.match(await field("Notes").inputValue(), /^Blended from .+100%/);
    await click("Close");
    await page.goto(url.href + "tree/european-beech");
    await stands(page);
    await click("Add to library");
    await reshape();
    await page.waitForTimeout(600);
    await stands(page);
  }

  // What is missing is said beside its field.
  await click("Add to library");
  await dialog.getByRole("img", { name: "Your tree" }).waitFor({ timeout: 60_000 });
  assert.equal(await field("Licence").count(), 0);
  await page.getByText("Anyone may use your tree for anything, without naming you.").waitFor();
  await shot("form");
  await add.click();
  await says("Give your tree a name");
  await page.waitForFunction(() => document.activeElement.id === "add-name");
  await field("Name of your tree").fill(name);
  await add.click();
  await says("Write your name");
  await shot("no-maker");
  await field("Your name").fill("Mira");
  await dialog.getByText("More about this tree").click();
  assert.equal(await field("Scientific name").inputValue(), "Fagus sylvatica");
  await field("Web addresses of your sources").fill("my grandmother");
  await dialog.getByText("More about this tree").click();
  await checked();
  await add.click();
  await says("starts with https://");
  assert.equal(await field("Web addresses of your sources").inputValue(), "my grandmother");
  await shot("wrong-source");
  await field("Web addresses of your sources").fill("https://example.org/beech");

  // Refusals from outside: each says what to do, and nothing typed is lost.
  await context.setOffline(true);
  await add.click();
  await says("The connection was lost");
  await shot("offline");
  await context.setOffline(false);
  await click("Close");
  await click("Add to library");
  assert.equal(await field("Name of your tree").inputValue(), name, "closing the form keeps what was typed");
  for (const [answer, text, picture] of [
    [{ status: 429, json: { error: "Publish limit reached" }, headers: { "Retry-After": "2040" } }, "Try again in 34 minutes", "limit"],
    [{ status: 403, json: { error: "Turnstile verification failed" } }, "The human check did not go through", "human"],
    [{ status: 413, json: { error: "Picture exceeds 60 KiB" } }, "too detailed to store", "too-large"],
    [{ status: 503, json: { error: "Library unavailable" } }, "The library is not answering", "down"],
  ]) {
    await checked();
    await post(answer);
    await add.click();
    await says(text);
    await shot(picture);
    for (const part of [dialog.locator(".trouble"), add]) assert(await part.evaluate(el => {
      const r = el.getBoundingClientRect(), box = el.closest("dialog").getBoundingClientRect();
      return r.top >= box.top && r.bottom <= box.bottom;
    }), picture + ": what went wrong and the button are both in view");
    await page.unroute("**/api/trees");
    assert.equal(await field("Name of your tree").inputValue(), name);
    assert.equal(await field("Your name").inputValue(), "Mira");
  }

  // Added: first in the library, marked, and its link opens it elsewhere.
  await checked();
  await add.click();
  await dialog.getByText("Your tree is in the library.").waitFor({ timeout: 60_000 });
  const first = dialog.locator(".shelf button").first(), last = dialog.locator(".shelf .next");
  await first.filter({ hasText: name }).waitFor();
  await first.locator("img").evaluate(img => img.decode());
  assert.match(await first.textContent(), /New.*Mira/);
  await shot("added");
  await click("Copy link");
  await dialog.getByText("Link copied.").waitFor();
  const link = await page.evaluate(() => navigator.clipboard.readText());
  assert(link.startsWith(url.origin + "/?tree="));
  // The shelf fetches on as it is scrolled, and ends with the tile.
  while (!await last.count()) {
    await dialog.locator(".hall").evaluate(at => at.scrollTo(0, at.scrollHeight));
    await page.waitForTimeout(100);
  }
  await last.scrollIntoViewIfNeeded();
  assert.match(await last.textContent(), /^Add yours, explore with me/);
  assert(await dialog.getByRole("button", { name: "Close", exact: true }).isVisible());
  await shot("yours-is-next");
  await last.getByRole("button", { name: "Make a tree", exact: true }).click();
  await dialog.waitFor({ state: "hidden" });
  assert.equal(await page.locator(".task").inputValue(), "Sculpt");
  await stands(page);
  await shot("kept", false);

  const friend = await open(phone ? "computer" : "phone");
  await friend.page.goto(link);
  await friend.page.getByText(name).first().waitFor();
  await stands(friend.page);
  await reports(friend, name);
  assert.deepEqual(friend.errors, []);
  await friend.context.close();

  // The next tree starts with its maker, and no name.
  await page.goto(url.href + "tree/european-beech");
  await stands(page);
  await click("Add to library");
  await reshape();
  if (phone) await click("Close Shape");
  await click("Add to library");
  assert.deepEqual([await field("Your name").inputValue(), await field("Name of your tree").inputValue()], ["Mira", ""]);
  await click("Close");

  // The library with nothing in it, and out of reach.
  if (!await page.locator(".task").isVisible()) await click("Shape this tree");
  await page.locator(".task").selectOption("Trees");
  await page.route("**/api/trees?*", route => route.fulfill({ json: { cards: [], cursor: null } }));
  await page.route("**/api/trees/summary", route => route.fulfill({ json: { total: 0, latestCreatedAt: null, revision: "0:" } }));
  await click("Browse Library");
  await dialog.getByText("The library is empty").waitFor();
  await dialog.getByText("Add yours, explore with me").waitFor();
  await shot("empty");
  await click("Close");
  await page.route("**/api/trees?*", route => route.abort());
  await page.route("**/api/trees/summary", route => route.abort());
  await click("Browse Library");
  await dialog.getByText("Library offline").waitFor();
  await dialog.getByText("Add yours, explore with me").waitFor();
  await shot("unreachable");
  await page.unrouteAll();
  await click("Close");

  // Found by name, opened with its maker named; a tree this Studio cannot grow says so.
  await click("Browse Library");
  await click("Community");
  await dialog.getByLabel("Search trees").fill(name);
  await dialog.locator(".shelf button").filter({ hasText: name }).click();
  await dialog.waitFor({ state: "hidden" });
  if (!await page.locator(".task").isVisible()) await click("Shape this tree");
  await page.locator(".task").selectOption("Trees");
  await page.getByText(name + " · Mira · CC0 1.0").click();
  await page.getByText("Started from European beech.").waitFor();
  const api = url.origin + "/api/trees/" + new URL(link).searchParams.get("tree");
  const original = await (await page.request.get(api)).json();
  await page.route(api, route => route.fulfill({ json: { ...original, family_json: { ...original.family_json, age: -1 } } }));
  await page.goto(link);
  const stale = page.getByRole("alert").filter({ hasText: /Stale tree .*age/i });
  await stale.waitFor();
  assert.match(await stale.innerText(), /Showing the default tree/);
  assert.deepEqual(errors, []);
  await context.close();
  console.log(`PASS ${kind}: changed, added, refused in words, seen, copied, opened elsewhere.`);
}

/** The AI prepares everything; the person does the human check in the Studio. */
async function talk() {
  const { context, page, errors, dialog, shot, click } = await open("computer");
  await page.goto(url.href + "tree/european-beech");
  await stands(page);
  await click("Shape this tree");
  await page.locator(".task").selectOption("AI Fit");
  await click("Start live session");
  const code = (await page.locator(".fit-code strong").textContent()).trim();
  const call = async (name, args = {}) => {
    const response = await fetch(relay, { method: "POST", headers: { "Content-Type": "application/json", Accept: "application/json, text/event-stream" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name, arguments: { session_code: code, ...args } } }) });
    const { isError, content } = (await response.json()).result, { text } = content.find(part => part.type === "text");
    return isError ? text : JSON.parse(text);
  };
  const name = `Storm beech ${Date.now()}`;
  await call("set_tree_metadata", { common_name: name, author: "Mira" });
  const refused = await call("publish_to_library");
  assert.match(String(refused), /our European beech as it comes.*apply_patch/);
  await call("apply_patch", { set: { "/traits/form/shootMaxM": 0.5 }, note: "shorter shoots" });
  await call("capture_view");
  const { payload } = await call("get_publish_payload");
  assert.equal(payload.scientific_name, "Fagus sylvatica");
  // A blend on the canvas makes room: the form holds the AI's tree, never the blend under its name.
  await page.locator(".task").selectOption("Blend");
  await dialog.getByRole("button", { name: "Silver birch", exact: true }).click();
  await stands(page);
  const reply = await call("publish_to_library", { confirm: true });
  console.log("AI reads:", reply.message);
  assert.equal(reply.status, "awaiting_user_confirmation", "this build has no human check");
  assert.match(reply.message, /not in the library yet.*Studio tab.*human check.*Add to library/s);
  assert.equal(await dialog.getByLabel("Name of your tree").inputValue(), name);
  await dialog.getByRole("img", { name: "Your tree" }).waitFor({ timeout: 60_000 });
  await page.waitForTimeout(3500);
  await shot("ai-form");
  await dialog.getByRole("button", { name: "Add to library", exact: true }).click();
  await dialog.getByText("Your tree is in the library.").waitFor({ timeout: 60_000 });
  const { publish, metadata } = await call("get_studio_state");
  assert.equal(metadata.common_name, name, "the tree the AI works on keeps its name");
  const stored = await (await fetch(url.origin + "/api/trees/" + new URL(publish.published.url).searchParams.get("tree"))).json();
  assert.deepEqual([stored.scientific_name, stored.tags_json, stored.provenance_json], [payload.scientific_name, payload.tags, payload.provenance],
    "the library holds what the preview showed");
  assert(publish.published.url.startsWith(url.origin + "/?tree="));
  assert.deepEqual(errors, []);
  await context.close();
  console.log("PASS AI client: prepared by the AI, finished by one human check.");
}

try {
  for (const kind of Object.keys(screens)) if (!only || only === kind) await walk(kind);
  if (relay) await talk();
} finally { await browser.close(); }
