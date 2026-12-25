import { place } from "./scripts/place.mjs";
import { studioBridge } from "./apps/studio/bridge";
import { existsSync, readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { presetById } from "./src/browser/presets";
import { alias } from "./vite.workspace";

const pages = ["apps/studio/index.html", "apps/landscape/landscape.html", "apps/grove/grove.html", "apps/gift/gift.html"];
const probe = "apps/field-probe/field-probe.html", threeForest = "apps/three-forest/three-forest.html", threeNative = "apps/three-native/three-native.html";

const SPA_ROUTE = /^\/(tree(\/|$)|blend(\/|$)|two-trees(\/|$))/;
const ASSET_EXT = /\.[a-z0-9]{1,8}$/i;
/** A gift's one-time page: hidden, linked from nowhere (`apps/gift`). */
const GIFT_ROUTE = /^\/gift\/[A-Za-z0-9_-]+$/;

function rewriteSitePath(pathname: string, probeOnly: boolean, built: boolean): string | null {
  const clean = pathname.length > 1 && pathname.endsWith("/") ? pathname.slice(0, -1) : pathname;
  if (clean === "/" || clean === "/index.html") {
    if (built) return "/index.html";
    return probeOnly ? "/" + probe : "/apps/studio/index.html";
  }
  if (clean === "/grove" || clean === "/grove.html") {
    return built ? "/grove.html" : "/apps/grove/grove.html";
  }
  if (clean === "/landscape" || clean === "/landscape.html") {
    return built ? "/landscape.html" : "/apps/landscape/landscape.html";
  }
  if (!probeOnly && GIFT_ROUTE.test(clean)) {
    return built ? "/gift.html" : "/apps/gift/gift.html";
  }
  if (!built && clean === "/field-probe.html") {
    return "/" + probe;
  }
  if (!built && !probeOnly && clean === "/three-forest.html") return "/" + threeForest;
  if (!built && !probeOnly && clean === "/three-native.html") return "/" + threeNative;
  if (!probeOnly && SPA_ROUTE.test(clean) && !ASSET_EXT.test(clean)) {
    return built ? "/index.html" : "/apps/studio/index.html";
  }
  return null;
}

// Keep URLs independent of the source directories, in dev, preview and on Pages.
function rootPages(probeOnly: boolean): Plugin {
  return {
    name: "telperion:root-pages",
    enforce: "post",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const url = new URL(req.url!, "http://localhost");
        // The hosted site's list of planted gifts: none stand in a local valley.
        if (url.pathname === "/api/landscape/gifts") {
          res.setHeader("Content-Type", "application/json");
          return res.end('{"gifts":[]}');
        }
        const rewritten = rewriteSitePath(url.pathname, probeOnly, false);
        if (rewritten) req.url = rewritten + url.search;
        // Git cannot move local, ignored looks when an existing checkout upgrades.
        const look = /^\/apps\/studio\/looks\/([a-z0-9][a-z0-9-]*\.json)$/.exec(url.pathname);
        if (look && !existsSync(resolve(server.config.root, "." + url.pathname))) {
          req.url = "/harness/looks/" + look[1] + url.search;
        }
        next();
      });
    },
    configurePreviewServer(server) {
      server.middlewares.use((req, _, next) => {
        const url = new URL(req.url!, "http://localhost");
        const rewritten = rewriteSitePath(url.pathname, probeOnly, true);
        if (rewritten) req.url = rewritten + url.search;
        next();
      });
    },
    generateBundle(_, bundle) {
      for (const file of pages) {
        const entry = bundle[file];
        delete bundle[file];
        entry.fileName = basename(file);
        bundle[entry.fileName] = entry;
      }
    },
  };
}

export default defineConfig(({ command, mode }) => {
  const probeOnly = mode === "field-probe";
  // The library's wasm:build also populates dist/. Stage only the browser
  // binding here. Vite fingerprints both Wasm URLs, including in workers.
  if (command === "build") {
    const target = resolve(process.env.CARGO_TARGET_DIR ?? "target");
    place("src/browser/telperion.wasm",
      readFileSync(resolve(target, "wasm32-unknown-unknown/release/telperion_wasm.wasm")));
  }
  return {
    plugins: [studioBridge(process.env.TUNE_SESSION), !probeOnly && react(), rootPages(probeOnly)],
    server: {
      host: process.env.TUNE_SESSION ? "127.0.0.1" : undefined,
      fs: { deny: [".env", ".env.*", "*.{crt,pem}", "**/.git/**", "**/.tune/**"] },
    },
    resolve: { alias },
    publicDir: "apps/site-assets",
    optimizeDeps: { entries: probeOnly ? [probe] : [...pages, threeForest, threeNative] },
    // The probe takes four sample families as input without bundling the catalogue.
    define: {
      __FIT_CORE__: JSON.stringify(readFileSync("crates/telperion-core/Cargo.toml","utf8").match(/^version = "([^"]+)"/m)![1]),
      ...(command === "serve" ? {
      __PROBE_PRESETS__: JSON.stringify(["oregon-white-oak", "silver-birch", "norway-spruce", "date-palm"].map(presetById)),
    } : {}),
    },
    worker: { format: "es" },
    build: {
      outDir: "dist-site",
      assetsDir: "",
      rollupOptions: { input: pages },
    },
  };
});
