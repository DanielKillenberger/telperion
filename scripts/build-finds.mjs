/* Makes the explorer's opening sheet again: `npm run finds:build`.
 *
 * Reads the recipes in apps/site-assets/finds/finds.json, grows and draws
 * each with the generator and renderer of this checkout, and writes the
 * pictures and the measures back, with what tells a tree from the known ones.
 * Run it before a release, and whenever the pictures should show the trees as
 * they grow now; a tree that did not change gives the same file. The command
 * builds that checkout first and runs apps/studio/explore/opening.test.ts
 * last. Needs a graphics card and Playwright's Chromium. */

import { existsSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { createServer } from "vite";

const at = name => new URL("../apps/site-assets/finds/" + name, import.meta.url);
const held = key => readFile(at(key + ".webp")).catch(() => Buffer.alloc(0));
const { finds } = JSON.parse(await readFile(at("finds.json"), "utf8"));
const server = await createServer({ configFile: "vite.site.config.ts", server: { port: 0, host: "127.0.0.1", hmr: false }, logLevel: "error" });
await server.listen();
const browser = await chromium.launch({
  channel: "chromium",
  args: ["--headless=new", "--no-sandbox", "--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-features=Vulkan", "--use-angle=vulkan", "--disable-vulkan-surface"],
});
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 1280 } });
  page.on("pageerror", error => console.error(error.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/use`);
  // A browser still starting refuses its first requests, or offers software in the card's place.
  await page.waitForFunction(async () => {
    const info = (await navigator.gpu?.requestAdapter())?.info;
    return info && !info.isFallbackAdapter && !/swiftshader|llvmpipe/i.test(`${info.architecture} ${info.description}`);
  }, null, { timeout: 15_000, polling: 250 });
  const { opening, unlike, pictures, wind } = await page.evaluate(async recipes =>
    (await import("/apps/studio/explore/bake.ts")).bake(recipes), finds.map(find => find.recipe));
  if (!wind?.data) throw Error("The opening tree has no wind recording.");
  let bytes = 0;
  const other = opening.finds.filter((find, i) => find.shape !== finds[i].shape).map(find => find.key);
  const gallery = [...opening.finds, ...opening.known.map(tree => ({ key: "t_" + tree.id }))];
  for (const [i, { key }] of gallery.entries()) {
    const picture = Buffer.from(pictures[i].split(",")[1], "base64");
    bytes += picture.length;
    // The film is recorded as it plays and never comes out the same twice, so it stays while its tree does.
    if (key === wind.key && !(existsSync(at(key + ".webm")) && picture.equals(await held(key))))
      await writeFile(at(key + ".webm"), Buffer.from(wind.data.split(",")[1], "base64"));
    await writeFile(at(key + ".webp"), picture);
  }
  const short = (_, value) => typeof value === "number" ? Number(value.toPrecision(5)) : value;
  await writeFile(at("finds.json"), JSON.stringify(opening, short, 1) + "\n");
  await writeFile(at("likeness.json"), JSON.stringify(unlike, short) + "\n");
  console.log(`${pictures.length} pictures, ${(bytes / 1e6).toFixed(2)} MB; another tree than before: ${other.join(", ") || "none"}`);
} finally {
  await browser.close();
  await server.close();
}
