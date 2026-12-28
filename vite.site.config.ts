import { place } from "./scripts/place.mjs";
import { studioBridge } from "./apps/studio/bridge";
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { presetById } from "./src/browser/presets";
import { alias } from "./vite.workspace";

const pages = ["apps/studio/index.html", "apps/landscape/landscape.html", "apps/gift/gift.html", "apps/use/use.html", "apps/about/about.html"];
const probe = "apps/field-probe/field-probe.html", threeForest = "apps/three-forest/three-forest.html", threeCut = "apps/three-cut/three-cut.html";

/** The release and the commit of this build, for a report of a tree. */
const commit = spawnSync("git", ["rev-parse", "--short=9", "HEAD"], { encoding: "utf8" }).stdout?.trim();
const build = JSON.parse(readFileSync("package.json", "utf8")).version + (commit ? `, commit ${commit}` : "");

const SPA_ROUTE = /^\/(studio$|tree(\/|$)|find(\/|$)|blend(\/|$)|two-trees(\/|$))/;
const ASSET_EXT = /\.[a-z0-9]{1,8}$/i;
/** A gift's one-time page: hidden, linked from nowhere (`apps/gift`). */
const GIFT_ROUTE = /^\/gift\/[A-Za-z0-9_-]+$/;

function moved(url: URL, res: import("node:http").ServerResponse) {
  if (!/^\/grove(?:\.html)?\/?$/.test(url.pathname)) return false;
  res.writeHead(301, { Location: "/landscape" + url.search }).end();
  return true;
}

function rewriteSitePath(pathname: string, probeOnly: boolean, built: boolean): string | null {
  const clean = pathname.length > 1 && pathname.endsWith("/") ? pathname.slice(0, -1) : pathname;
  if (clean === "/" || clean === "/index.html") {
    if (built) return "/index.html";
    return probeOnly ? "/" + probe : "/apps/studio/index.html";
  }
  if (clean === "/landscape" || clean === "/landscape.html") {
    return built ? "/landscape.html" : "/apps/landscape/landscape.html";
  }
  if (clean === "/use" || clean === "/use.html") {
    return built ? "/use.html" : "/apps/use/use.html";
  }
  if (clean === "/about" || clean === "/about.html") {
    return built ? "/about.html" : "/apps/about/about.html";
  }
  if (!probeOnly && GIFT_ROUTE.test(clean)) {
    return built ? "/gift.html" : "/apps/gift/gift.html";
  }
  if (!built && clean === "/field-probe.html") {
    return "/" + probe;
  }
  if (!built && !probeOnly && clean === "/three-forest.html") return "/" + threeForest;
  if (!built && !probeOnly && clean === "/three-cut.html") return "/" + threeCut;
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
        if (moved(url, res)) return;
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
      server.middlewares.use((req, res, next) => {
        const url = new URL(req.url!, "http://localhost");
        if (moved(url, res)) return;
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
        // Vite rewrites the module tag and drops blocking="render". Keep the
        // old page visible until Studio or Landscape has mounted its first view.
        if (entry.type === "asset" && typeof entry.source === "string"
          && ["index.html", "landscape.html"].includes(entry.fileName)) {
          entry.source = entry.source.replace('<script type="module"', '<script type="module" blocking="render"');
        }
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
    optimizeDeps: { entries: probeOnly ? [probe] : [...pages, threeForest] },
    // The probe takes four sample families as input without bundling the catalogue.
    define: {
      __TELPERION_BUILD__: JSON.stringify(build),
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
