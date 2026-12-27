import { readFileSync } from "node:fs";
import { alias } from "./vite.workspace";
import { defineConfig } from "vitest/config";

// Adapter and harness units run in Node; native invariants run with cargo test.
export default defineConfig({
  resolve: { alias },
  plugins: [
    /* The MCP Worker bundles the tree check's rubric as text. */
    { name: "markdown-as-text", transform: (code, id) => id.endsWith(".md") ? `export default ${JSON.stringify(code)}` : undefined },
    /* The Pages function gets the tree core as a compiled module. */
    { name: "wasm-as-module", enforce: "pre", load: id => id.endsWith(".wasm")
      ? `export default new WebAssembly.Module(Uint8Array.from(atob("${readFileSync(id, "base64")}"), c => c.charCodeAt(0)))` : undefined },
  ],
  test: {
    include: ["src/**/*.test.ts", "{packages,apps,tests,workers}/**/*.test.ts", "scripts/**/*.test.mjs"],
    environment: "node",
    globalSetup: ["tests/release-binaries.setup.ts"],
    /* A preset built in full is seconds of work now that the tree
       branches to the twig; the default 5 s was a timeout on the tree's
       size, not on a regression. */
    testTimeout: 60_000,
  },
});
