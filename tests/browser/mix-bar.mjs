// BROWSER_URL points to npm run dev. The two nearest shares are never
// allowed to overlay stage controls, even if pointer-events is none.
import assert from "node:assert/strict";
import { chromium } from "playwright";

const browser = await chromium.launch({ headless:true, args: ["--enable-unsafe-webgpu", "--enable-features=Vulkan",
  "--use-angle=vulkan", "--disable-vulkan-surface", "--ignore-gpu-blocklist"] });
const site = process.env.BROWSER_URL ?? "http://localhost:5173";
const issues = [];
try {
  for (const [width, height] of [[1280,900], [1920,1080], [3440,1440], [390,844], [375,812]]) {
    const page = await browser.newPage({ viewport: { width, height }, isMobile: width < 500, hasTouch: width < 500 });
    await page.route("**/api/trees**", route => route.fulfill({ json: { cards: [], cursor: null, total: 0 } }));
    page.on("pageerror", error => issues.push(error.message));
    for (const count of [2,3]) {
      await page.goto(site + "/blend?a=japanese-maple&b=silver-birch&panel=hidden" + (count === 3 ? "&c=norway-spruce" : ""));
      await page.locator(".gd-canvas[data-built=true]").waitFor();
      const shares = page.locator(".weights span, .mix-share");
      await shares.first().waitFor();
      assert.equal(await shares.count(), count);
      for (const label of ["Light", "Wind", "View"]) {
        const control = page.getByRole("button", { name: label, exact: true });
        const b = await control.boundingBox();
        assert(b && b.width >= 44 && b.height >= 44 && b.y + b.height <= height);
        for (const r of await shares.evaluateAll(all => all.map(el => el.getBoundingClientRect().toJSON()))) {
          if (b.x < r.right && b.x + b.width > r.left && b.y < r.bottom && b.y + b.height > r.top) {
            issues.push(width + " / " + count + " trees overlap " + label);
          }
        }
      }
    }
    await page.close();
  }
  assert.deepEqual(issues, []);
  console.log("PASS two and three trees clear Light, Wind and View at all five sizes");
} finally { await browser.close(); }
