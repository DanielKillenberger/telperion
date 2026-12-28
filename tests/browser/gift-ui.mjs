// Run against npm run dev. Hold the API and stage independently, including
// teardown in either order, without needing a designer or a hardware GPU.
import assert from "node:assert/strict";
import { chromium } from "playwright";

const url = new URL("/gift/" + "a".repeat(43), process.env.GIFT_ORIGIN ?? "http://localhost:5173");
const browser = await chromium.launch();
const errors = [];
async function open() {
  const page = await browser.newPage({ viewport: { width: 375, height: 667 } });
  page.setDefaultTimeout(5000);
  page.on("pageerror", e => errors.push(e.message));
  await page.addInitScript(() => {
    if (!navigator.gpu) Object.defineProperty(navigator, "gpu", { value: {} });
  });
  await page.route("**/apps/gift/gift-stage.ts*", r => r.fulfill({
    contentType: "text/javascript",
    body: `
      export const PLACEMENT = {};
      window.opens = window.disposals = 0;
      export class Stage {
        static async open() {
          window.opens++;
          await new Promise((resolve, reject) => {
            window.ready = resolve;
            window.refuse = () => reject(Error("No suitable graphics adapter found"));
          });
          return new Stage();
        }
        dispose() { window.disposals++; }
        grow() {}
      }`,
  }));
  // Keep the real React root to trigger an actual unmount.
  await page.route("**/apps/gift/gift.tsx*", async r => {
    const response = await r.fetch();
    const body = (await response.text()).replace(
      'createRoot(document.getElementById("root"))', '(window.rootHandle = $&)');
    await r.fulfill({ response, body });
  });
  const gift = Promise.withResolvers();
  const retry = Promise.withResolvers();
  let attempts = 0;
  await page.route("**/api/gifts/**", async r => {
    if (r.request().url().endsWith("/session")) {
      if (!attempts++) return r.fulfill({ status: 503, json: { error: "No tree designer is available." } });
      await retry.promise;
      return r.fulfill({ json: { mode: "local_dev" } });
    }
    if (r.request().url().endsWith("/draft"))
      return r.fulfill({ json: { status: "draft", family: { age: 12 }, turnsLeft: 99 } });
    return r.fulfill(await gift.promise);
  });
  await page.goto(url.href);
  await page.waitForFunction(() => window.opens === 1);
  await page.getByText("Opening your gift…").waitFor();
  return { page, gift, retry };
}

try {
  const { page, gift, retry } = await open();
  gift.resolve({ json: { status: "unused", turnsLeft: 100 } });
  await page.getByText("Preparing 3D forest…").waitFor();
  const spinner = () => page.locator(".gift-busy").evaluate(el => el.getAnimations({ subtree: true }).length);
  assert.ok(await spinner());
  assert.ok(await page.locator(".gift-busy").evaluate(el =>
    parseFloat(getComputedStyle(el, "::before").borderTopWidth) > 0), "the spinning ring has a visible edge");
  await page.emulateMedia({ reducedMotion: "reduce" });
  assert.equal(await spinner(), 0);
  await page.emulateMedia({ reducedMotion: "no-preference" });
  assert.ok(await page.locator(".gift-chips").evaluate(strip =>
    strip.scrollWidth > strip.clientWidth && new Set([...strip.children].map(b => b.offsetTop)).size === 1));
  const prompt = page.getByRole("textbox");
  await prompt.fill("An oak");
  const grow = page.getByRole("button", { name: "Grow", exact: true });
  assert.ok(await grow.isDisabled());
  assert.equal(await page.locator(".gift-chips button:enabled").count(), 0);
  await page.evaluate(() => window.ready());
  await grow.click();
  await page.getByRole("alert").waitFor();
  await page.getByText("Reconnect").click();
  await page.locator(".gift-busy").waitFor();
  assert.ok(await spinner());
  assert.equal(await page.getByText(/No tree designer/).count(), 0);
  retry.resolve();
  await page.getByText(/Connected\./).waitFor();
  assert.equal(await prompt.inputValue(), "An oak");
  await grow.click();
  await page.getByRole("button", { name: "Minimize" }).click();
  assert.ok(await prompt.isHidden());
  await page.getByRole("button", { name: "Expand" }).click();
  assert.ok(await prompt.isVisible());
  await page.evaluate(() => window.rootHandle.unmount());
  assert.equal(await page.evaluate(() => window.disposals), 1);
  await page.close();

  for (const first of ["unmount", "error", "stage"]) {
    const { page, gift } = await open();
    if (first === "stage") await page.evaluate(() => window.ready());
    if (first === "unmount") await page.evaluate(() => window.rootHandle.unmount());
    gift.resolve({ status: 404, json: { error: "Unknown gift" } });
    if (first !== "unmount") await page.getByText("Unknown gift").waitFor();
    if (first !== "stage") await page.evaluate(() => window.ready());
    await page.waitForFunction(() => window.disposals === 1);
    await page.close();
  }
  for (const status of ["draft", "planted"]) {
    const { page, gift } = await open();
    gift.resolve({ json: {
      status, family: { age: 12 }, id: "tree", turnsLeft: 99, previewUrl: "/favicon.svg",
      dedication: "A long dedication. ".repeat(14), clue: "An extra clue. ".repeat(12),
    } });
    await page.getByText("Preparing 3D forest…").waitFor();
    if (status === "planted") {
      await page.getByText("Your tree", { exact: true }).waitFor();
      const pill = await page.locator(".gift-busy").boundingBox();
      const card = await page.locator(".gift-certificate").boundingBox();
      assert.ok(pill.y + pill.height < card.y, "loading pill must clear a tall certificate");
      const phone = page.viewportSize();
      await page.setViewportSize({ width: 1280, height: 900 });
      const wide = await page.locator(".gift-certificate").boundingBox();
      const message = await page.locator(".gift-busy").boundingBox();
      assert.ok(message.x + message.width < wide.x, "loading message sits beside the certificate");
      assert.ok(wide.y + wide.height <= 900, "the certificate fits below the desktop header");
      await page.setViewportSize(phone);
    } else assert.ok(await page.getByRole("button", { name: /Next:/ }).isDisabled());
    await page.evaluate(() => window.refuse());
    await page.locator(".gpu-help").waitFor();
    assert.equal(await page.locator(".gift-card, .gift-busy").count(), 0);
    await page.close();
  }
  assert.deepEqual(errors, []);
  console.log("Gift UI passed");
} finally {
  await browser.close();
}
