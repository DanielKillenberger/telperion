// Run against local Pages dev with LOCAL_DEV=true, fresh local D1 + R2.
// Hold the renderer pending so this UI regression is independent of GPU
// availability. The workers still execute the real generator and rasterizer.
import assert from "node:assert/strict";
import { chromium } from "playwright";

const url = new URL(process.env.BROWSER_URL ?? "http://localhost:8788");
assert(["localhost", "127.0.0.1"].includes(url.hostname));
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--disable-gpu"] });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 },
    permissions: ["clipboard-read", "clipboard-write"] });
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.route("**/telperion-render-*.wasm", () => new Promise(() => {}));
  const click = name => page.getByRole("button", { name, exact: true }).click();
  const dialog = page.getByRole("dialog");
  const name = "Test beech " + Date.now();
  await page.goto(url.href, { waitUntil: "domcontentloaded" });
  await click("Publish to Library");
  await page.getByLabel("Common name").fill(name);
  await page.getByLabel("Author handle").fill("@studio");
  await page.getByLabel("Licence").fill("CC0");
  await page.getByLabel("Research notes").fill("Measured in June");
  await page.setViewportSize({ width: 390, height: 844 });
  await dialog.getByRole("button", { name: "Publish to Library" }).click();
  const link = await page.getByLabel("Public link").inputValue();
  assert(link.startsWith(url.origin + "/?tree="));
  await click("Copy link");
  await page.getByText("Link copied.").waitFor();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), link);
  await page.goto(link, { waitUntil: "domcontentloaded" });
  await page.locator(".summary strong").filter({hasText: name}).waitFor();
  await click("Show panel");
  await page.getByText(name + " · @studio · CC0").click();
  await page.getByText("Measured in June").waitFor();
  await click("Browse Library");
  await click("Community");
  await page.getByLabel("Search trees").fill(name);
  await dialog.locator(".shelf button").filter({ hasText: name }).click();
  await dialog.waitFor({ state: "hidden" });
  assert.equal(page.url(), link);
  const api = url.origin + "/api/trees/" + new URL(link).searchParams.get("tree");
  const original = await (await page.request.get(api)).json();
  await page.route(api, route => route.fulfill({ json: {
    ...original, family_json: { ...original.family_json, age: -1 },
  } }));
  await page.reload({ waitUntil: "domcontentloaded" });
  await page.getByRole("alert").filter({ hasText: /Stale tree .*age/i }).waitFor();
  assert.deepEqual(errors, []);
  console.log("Studio published, copied, reopened, attributed, browsed and refused a stale tree.");
} finally { await browser.close(); }
