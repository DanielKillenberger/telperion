// BROWSER_URL points at npm run dev. A local, read-only card stands in for Pages.
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { CATALOGUE } from "../../src/browser/presets.generated.ts";

const id = "3f2b9c1e-7a4d-4e8b-9c0f-5d6a7b8c9d0e";
const family = structuredClone(CATALOGUE.find(tree => tree.id === "japanese-maple").family);
family.age = 23;
family.skeleton.seed = 39;
family.traits.form.apicalControl = .51;
const card = { id, common_name: "Autumn maple", author: "Ada", tier: "community", tags: [],
  thumb_key: "maple", family_json: family, seed: 39, age: 23, created_at: 5 };

const site = process.env.BROWSER_URL ?? "http://localhost:5173";
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
const errors = [];

async function visit(width, height) {
  const phone = width < 500;
  const page = await browser.newPage({ viewport: { width, height }, isMobile: phone, hasTouch: phone });
  page.setDefaultTimeout(12500);
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
  page.on("response", r => { if (r.status() >= 400) errors.push(r.url()); });
  await page.route("**/api/trees**", route => {
    assert.equal(route.request().method(), "GET");
    const address = new URL(route.request().url());
    if (address.searchParams.has("tag")) return route.fulfill({ json: { cards: [] } });
    return route.fulfill({ json: address.pathname.endsWith(id) ? card
      : { cards: [card], cursor: null, total: 1, latestCreatedAt: 5, revision: "1" } });
  });
  await page.route("**/api/thumbs/maple", route => route.fulfill({ path: "apps/site-assets/finds/t_japanese-maple.webp" }));
  const button = name => page.getByRole("button", { name, exact: true });
  const click = name => button(name).click();
  const check = async name => {
    await page.waitForTimeout(550);
    if (process.env.SHOTS) await page.screenshot({ path: process.env.SHOTS + "/" + name + "-" + width + ".png" });
    const targets = ".mix-open, .mix-two, .mix-source summary, .mix-dialog button, .mix-dialog input, .mix-dialog summary, .leave-mix, .explorer button, .explorer input, .keep-mix";
    const small = await page.locator(targets).evaluateAll(items => items.flatMap(el => {
      const r = el.getBoundingClientRect();
      return !r.width || r.width >= 43.5 && r.height >= 43.5 ? [] : [el.outerHTML.slice(0, 96)];
    }));
    assert.deepEqual(small, [], name + " targets");
    console.log(width, name, page.url().slice(0,110));
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
  };
  const built = () => page.locator(".gd-canvas[data-built=true]").waitFor();
  const pick = async (query, name) => {
    await page.getByRole("searchbox", { name: "Search trees" }).fill(query);
    await page.getByRole("dialog").getByRole("button", { name, exact: true }).click();
  };
  const opening = "/tree/japanese-maple/sculpt?age=35&seed=17";
  try {
    await page.goto(site + opening);
    await built();
    await check("start");
    await click("Mix");
    await page.getByText("Similar shape").waitFor();
    assert.equal(await page.locator(".suggestions img").count(), 6);
    assert.equal(await page.locator(".mix-cards [data-find=t_japanese-maple],.mix-cards [data-find=japanese-maple]").count(), 0);
    await check("choose");
    assert.equal(new URL(page.url()).pathname, "/tree/japanese-maple/sculpt");
    await pick("betula", "Silver birch");
    await page.locator(".explorer").waitFor();
    await built();
    await page.locator(".mix-steps img").nth(2).waitFor();
    await check("mix");
    const range = page.locator(".ingredients input");
    const rail = await range.boundingBox();
    await page.mouse.move(rail.x + rail.width / 2, rail.y + rail.height / 2);
    await page.mouse.down();
    await page.mouse.move(rail.x + rail.width * .8, rail.y + rail.height / 2, { steps: 10 });
    assert(Number(await range.inputValue()) > .75, "slider tracks before release");
    await page.mouse.up();
    await range.focus();
    await page.keyboard.press("Home");
    await built();
    await page.getByText(/35 years old/).first().waitFor();
    await page.locator(".mix-steps button").first().click();
    await built();
    assert.deepEqual(await page.locator(".mix-share").allTextContents(), ["75%", "25%"]);
    await check("quarter");
    await click("+ Add a third tree");
    await pick("spruce", "Norway spruce");
    await built();
    await check("three");
    await range.last().fill("1");
    assert.deepEqual(await page.locator(".mix-share").allTextContents(), ["0%", "0%", "100%"]);
    await range.last().fill("0.5");
    assert.deepEqual(await page.locator(".mix-share").allTextContents(), ["25%", "25%", "50%"]);
    await click("Compare in detail");
    await page.locator(".space-map").waitFor();
    await built();
    assert.equal(await page.locator(".comparison details[open]").count(), 0);
    assert.equal(await page.locator(".space-map line").count(), 3);
    await check("compare");
    await page.keyboard.press("Escape");
    await click("− Remove third tree");
    await built();
    await click("Keep this tree");
    await page.locator(".mix-source").waitFor();
    await built();
    await check("keep");
    assert.match(await page.locator(".mix-source").innerText(), /Japanese maple and Silver birch/);
    await page.goBack();
    await page.locator(".explorer").waitFor();
    await range.fill("0.27");
    await click("Leave mix");
    await page.waitForURL(site + opening);
    await built();
    await page.goForward();
    await page.locator(".explorer").waitFor();
    assert.equal(await range.inputValue(), "0.27");
    await page.goForward();
    await page.locator(".mix-source").waitFor();

    await page.goto(site);
    await check("explore");
    await click("Mix two trees");
    await page.locator("[data-find=o01]").click();
    await page.getByText("Pick another tree to mix with it.").waitFor();
    await check("held");
    await page.locator("[data-find=o26]").click();
    await page.locator(".explorer").waitFor();
    await built();
    const leaves = Number(await page.locator(".gd-canvas").getAttribute("data-foliage"));
    if (phone && leaves >= 250000) await page.getByText("Half and half").waitFor();
    else await page.locator(".mix-steps img").nth(2).waitFor();
    await check("pair");
    await click("Leave mix");
    await page.locator(".finds:not([inert])").waitFor();
    await page.locator("[data-find=o01]").click();
    await built();
    await check("find");
    await click("Mix");
    await pick("birch", "Silver birch");
    await page.locator(".explorer").waitFor();
    await built();
    await click("Leave mix");
    await page.waitForURL("**/find/o01");
    await built();
    if (!phone) {
      await page.goto(site + "/?tree=" + id + "&tab=sculpt");
      await built();
      await click("Mix");
      await pick("birch", "Silver birch");
      await page.locator(".explorer").waitFor();
      await range.fill("0");
      await built();
      await page.getByText(/23 years old/).first().waitFor();
      assert.equal(new URL(page.url()).searchParams.get("a"), id);
      assert.equal(new URL(page.url()).searchParams.get("seed"), "39");
      await click("Leave mix");
      await page.locator(".workspace-title").getByText("Autumn maple").waitFor();
      await page.getByLabel("Branch angle slider").fill("0.91");
      await built();
      await click("Mix");
      await pick("birch", "Silver birch");
      await page.waitForURL("**/blend?*");
      assert.match(new URL(page.url()).searchParams.get("a"), /^@r_/);
      const address = page.url();
      await click("Leave mix");
      await built();
      assert.equal(await page.getByLabel("Branch angle slider").inputValue(), "0.91");
      await page.goto(site);
      await page.goto(address);
      await page.locator(".ingredient img").nth(1).waitFor();
      await built();
      await page.goto(site + "/blend?a=" + id.replace("3f2b", "3f2c") + "&b=silver-birch");
      await page.locator(".unresolved").waitFor();
      assert(await button("Keep this tree").isDisabled());
      await page.locator(".ingredient button").first().click();
      await pick("autumn", "Autumn maple");
      await built();
      await page.getByText("Autumn maple", { exact: true }).first().waitFor();
    }
    if (width === 390) {
      await page.goto(site + "/blend?a=oregon-white-oak&b=norway-spruce&seed=1");
      await built();
      const steps = page.locator(".mix-steps button");
      await page.getByText("Half and half").waitFor();
      assert.deepEqual(await steps.allTextContents(), ["More oak", "Half and half", "More spruce"]);
      await check("heavy");
      for (const index of [0, 1, 2]) {
        await steps.nth(index).click();
        await built();
        assert.equal(await range.inputValue(), String((index + 1) / 4));
      }
      assert.equal(await steps.locator("img").count(), 0);
      await check("visited");
    }
    console.log("PASS", width);
  } catch (error) {
    await check("failure");
    console.log((await page.locator("body").innerText()).slice(0,420));
    errors.push(error.message.slice(0,420));
  } finally { await page.close(); }
}

try {
  for (const [w,h] of [[1280,900], [390,844], [375,812]]) {
    if (!process.env.WIDTH || w === Number(process.env.WIDTH)) await visit(w,h);
  }
  assert.deepEqual(errors, []);
} finally { await browser.close(); }
