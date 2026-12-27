// From the sheet of finds to a tree with a name, on a computer and on a phone
// (spec the-studio-leads-to-trees-nobody-has-named). Runs against the same local
// Pages dev as public-library.mjs, needs WebGPU, and claims one local tree a run:
// a find of its own seed, so a store can be used again.
import assert from "node:assert/strict";
import { chromium } from "playwright";

const url = new URL(process.env.BROWSER_URL ?? "http://localhost:8788");
assert(["localhost", "127.0.0.1"].includes(url.hostname));
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
const screens = {
  computer: { viewport: { width: 1280, height: 900 } },
  phone: { viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true },
};

async function walk(kind) {
  const context = await browser.newContext(screens[kind]);
  const page = await context.newPage(), errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const button = name => page.getByRole("button", { name, exact: true });
  const main = page.locator(".find-acts .claim");
  const stands = async says => {
    await page.waitForFunction(() => document.querySelector(".find-still") || document.querySelector(".find-acts .claim:enabled"), null, { timeout: 90_000 });
    if (await page.locator(".find-still").count()) throw Error("INCONCLUSIVE: no WebGPU adapter");
    await main.filter({ hasText: says }).waitFor();
  };
  const path = () => page.evaluate(() => location.pathname + location.search);

  // The way back keeps the sheet's place.
  await page.goto(url.href);
  await page.locator("[data-find=o20]").scrollIntoViewIfNeeded();
  const scrolled = () => page.locator(".finds").evaluate(sheet => Math.round(sheet.scrollTop));
  const before = await scrolled();
  await page.locator("[data-find=o20]").click();
  await stands("Claim this tree");
  assert.match(await path(), /^\/find\/o20/);
  await button("All trees").click();
  assert.equal(await scrolled(), before);
  assert.equal(await path(), "/");

  // A find taken into the Studio, left for another and come back to is still a find there.
  await page.locator("[data-find=o01]").click();
  await stands("Claim this tree");
  await button("Shape it").click();
  await page.locator(kind === "phone" ? ".phone-name" : ".summary").first().waitFor();
  await button("Explore").click();
  await page.locator("[data-find=o02]").click();
  await stands("Claim this tree");
  await button("Known trees").click();
  await page.waitForTimeout(1500);
  if (kind === "phone") await page.locator('.phone-menu').click();
  await page.getByRole("button", { name: "Add to library" }).first().click();
  await page.getByText("This tree is as you found it.").waitFor();
  await button("Go and claim it").click();
  await stands("Claim this tree");
  assert.match(await path(), /^\/find\/o01/);

  // Named and claimed; its link opens the same tree for everybody.
  const seed = Date.now() % 2 ** 31, name = `Lantern ${seed}`;
  await page.goto(`${url.href}find/o07?seed=${seed}`);
  await stands("Claim this tree");
  await main.click();
  const dialog = page.getByRole("dialog");
  await dialog.getByLabel("Its name").fill(name);
  await dialog.getByLabel("Found by").fill("Mira");
  await page.waitForTimeout(3500);
  await dialog.getByRole("button", { name: "Claim it", exact: true }).click();
  await dialog.getByText("It has a name now").waitFor({ timeout: 30_000 });
  await dialog.getByText("A find, not a species").waitFor();
  await dialog.getByRole("button", { name: "Done" }).click();
  await page.locator(".find-name h2").filter({ hasText: name }).waitFor();
  const link = url.origin + await path();
  await page.goto(link);
  await stands("Shape it further");
  assert.equal(await page.locator(".find-name h2").textContent(), name);

  // Somebody else who finds it reads whose it is.
  await page.goto(`${url.href}find/o07?seed=${seed}`);
  await stands("Shape it further");
  assert.match(await page.locator(".find-name").textContent(), new RegExp(`${name}.*Found by Mira`));

  // It stands on the shelf of finds and on no other.
  const listed = async query => (await (await fetch(`${url.href}api/trees?${query}`)).json()).cards.some(card => card.common_name === name);
  assert.equal(await listed("tag=found-in-explorer&limit=24"), true);
  assert.equal(await listed("limit=48"), false);
  assert.deepEqual(errors, []);
  await context.close();
  console.log(`${kind}: found, claimed and opened by its link`);
}

try {
  for (const kind of Object.keys(screens)) await walk(kind);
} finally { await browser.close(); }
