import { copyFileSync } from "node:fs";
import { resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig(({ command }) => {
  // The library's wasm:build also populates dist/. Stage only the browser
  // binding here. Vite fingerprints both Wasm URLs, including in workers.
  if (command === "build") {
    const target = resolve(process.env.CARGO_TARGET_DIR ?? "target");
    copyFileSync(resolve(target, "wasm32-unknown-unknown/release/telperion_wasm.wasm"),
      "src/browser/telperion.wasm");
  }
  return {
    plugins: [react()],
    publicDir: false,
    worker: { format: "es" },
    build: {
      outDir: "dist-site",
      rollupOptions: { input: ["index.html", "landscape.html", "grove.html"] },
    },
  };
});
