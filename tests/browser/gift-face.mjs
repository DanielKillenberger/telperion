/* node tests/browser/gift-face.mjs <output-dir> <portrait.jpg> ...
 * Exercise the production-bundled pipeline with only same-origin assets.
 * Export its exact texture for the native trunk and forest proof. */
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, parse } from "node:path";
import { chromium } from "playwright";
import { build, preview } from "vite";

const [, , out, ...images] = process.argv;
if (!images.length) throw Error("Expected an output directory and one or more portraits.");
mkdirSync(out, { recursive: true });
const outDir = mkdtempSync(join(tmpdir(), "gift-face-"));
const config = { configFile: false, publicDir: "apps/site-assets", logLevel: "warn", build: {
  outDir, assetsDir: "", rollupOptions: {
    input: ["apps/gift/face-photo.ts", "apps/gift/face.ts", "apps/gift/webp.ts"],
    preserveEntrySignatures: "strict", output: { entryFileNames: "[name].js" },
  },
} };
let server, browser;
try {
  await build(config);
  server = await preview({ ...config, preview: { host: "127.0.0.1", port: 0 } });
  const url = server.resolvedUrls.local[0];
  browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
  const page = await browser.newPage();
  await page.route("**/*", route => {
    const target = route.request().url();
    if (target === url) return route.fulfill({ body: "<html></html>", contentType: "text/html" });
    return target.startsWith(url) ? route.continue() : route.abort();
  });
  await page.goto(url);
  const setup = await page.evaluate(async () => {
    const start = performance.now();
    const mod = await import("/face-photo.js");
    await mod.prepareFace();
    return performance.now() - start;
  });
  console.log({ setup });
  for (const path of images) {
    const result = await page.evaluate(async base64 => {
      const { portrait, carvePortrait } = await import("/face-photo.js");
      const { frameMap, SIDE } = await import("/face.js");
      const { encodeWebP } = await import("/webp.js");
      const blob = await (await fetch("data:application/octet-stream;base64," + base64)).blob();
      const start = performance.now();
      const source = await portrait(blob);
      const detected = performance.now();
      const texture = carvePortrait(source);
      const map = frameMap(texture);
      const end = performance.now();
      const webp = encodeWebP(map, SIDE, SIDE);
      if (webp.length >= 256 * 1024) throw Error("Map too large");
      const bitmap = await createImageBitmap(new Blob([webp], { type: "image/webp" }),
        { colorSpaceConversion: "none", premultiplyAlpha: "none" });
      const canvas = document.createElement("canvas");
      canvas.width = canvas.height = SIDE;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(bitmap, 0, 0);
      const decoded = ctx.getImageData(0, 0, SIDE, SIDE);
      if (map.some((v, i) => v !== decoded.data[i])) throw Error("WebP bytes changed");
      for (let i = 0; i < map.length; i += 4)
        decoded.data[i + 1] = decoded.data[i + 2] = map[i];
      ctx.putImageData(decoded, 0, 0);
      const adjusted = frameMap(texture, -0.17, 0, 1.25);
      if (adjusted.every((v, i) => v === map[i]) || encodeWebP(adjusted, SIDE, SIDE).length >= 256 * 1024)
        throw Error("Adjusted crop failed");
      return {
        times: { detect: detected - start, carve: end - detected },
        map: new Uint8Array(map).toBase64(), webp: webp.toBase64(),
        preview: canvas.toDataURL().split(",")[1],
      };
    }, readFileSync(path).toString("base64"));
    const base = join(out, parse(path).name);
    writeFileSync(base + ".rgba", Buffer.from(result.map, "base64"));
    writeFileSync(base + "-depth.png", Buffer.from(result.preview, "base64"));
    const webp = Buffer.from(result.webp, "base64");
    writeFileSync(base + ".webp", webp);
    console.log(base, result.times, webp.length);
  }
} finally {
  await browser?.close();
  await server?.close();
  rmSync(outDir, { recursive: true, force: true });
}
