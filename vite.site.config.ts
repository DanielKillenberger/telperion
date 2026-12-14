import { studioBridge } from "./apps/studio/bridge";
import { copyFileSync, existsSync, readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { presetById } from "./src/browser/presets";
import { alias } from "./vite.workspace";

const pages = ["apps/world/world.html", "apps/studio/index.html", "apps/landscape/landscape.html", "apps/grove/grove.html"];
const probe = "apps/field-probe/field-probe.html";

// Keep URLs independent of the source directories, in dev and on Pages.
function rootPages(probeOnly: boolean): Plugin {
  return {
    name: "telperion:root-pages",
    enforce: "post",
    configureServer(server) {
      server.middlewares.use((req, _, next) => {
        const url = new URL(req.url!, "http://localhost");
        const path = url.pathname === "/" ? (probeOnly ? "/field-probe.html" : "/index.html") : url.pathname;
        const page = [...pages, probe].find(file => path === "/" + basename(file) || path === "/" + basename(file, ".html"));
        if (page) req.url = "/" + page + url.search;
        // Git cannot move local, ignored looks when an existing checkout upgrades.
        const look = /^\/apps\/studio\/looks\/([a-z0-9][a-z0-9-]*\.json)$/.exec(path);
        if (look && !existsSync(resolve(server.config.root, "." + path))) {
          req.url = "/harness/looks/" + look[1] + url.search;
        }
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
    copyFileSync(resolve(target, "wasm32-unknown-unknown/release/telperion_wasm.wasm"),
      "src/browser/telperion.wasm");
  }
  return {
    plugins: [studioBridge(process.env.TUNE_SESSION), !probeOnly && react(), rootPages(probeOnly)],
    server: {
      host: process.env.TUNE_SESSION ? "127.0.0.1" : undefined,
      fs: { deny: [".env", ".env.*", "*.{crt,pem}", "**/.git/**", "**/.tune/**"] },
    },
    resolve: { alias },
    publicDir: "apps/site-assets",
    optimizeDeps: { entries: probeOnly ? [probe] : pages },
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
