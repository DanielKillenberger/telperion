import { alias } from "./vite.workspace";
import { defineConfig } from "vitest/config";

// Adapter and harness units run in Node; native invariants run with cargo test.
export default defineConfig({
  resolve: { alias },
  /* The MCP Worker bundles the tree check's rubric as text. */
  plugins: [{ name: "markdown-as-text", transform: (code, id) => id.endsWith(".md") ? `export default ${JSON.stringify(code)}` : undefined }],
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
