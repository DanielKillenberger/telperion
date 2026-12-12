import { copyFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { presetById } from "./src/browser/presets";
import { alias } from "./vite.workspace";

const pages = ["apps/studio/index.html", "apps/landscape/landscape.html", "apps/grove/grove.html"];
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
        const page = [...pages, probe].find(file => path === "/" + basename(file));
        if (page) req.url = "/" + page + url.search;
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
    plugins: [!probeOnly && react(), rootPages(probeOnly)],
    resolve: { alias },
    publicDir: false,
    optimizeDeps: { entries: probeOnly ? [probe] : pages },
    // The probe takes four sample families as input without bundling the catalogue.
    define: command === "serve" ? {
      __PROBE_PRESETS__: JSON.stringify(["oregon-white-oak", "silver-birch", "norway-spruce", "date-palm"].map(presetById)),
    } : {},
    worker: { format: "es" },
    build: {
      outDir: "dist-site",
      assetsDir: "",
      rollupOptions: { input: pages },
    },
  };
});
