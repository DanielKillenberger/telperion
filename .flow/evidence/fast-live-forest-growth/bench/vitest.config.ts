import { alias } from "../../../../vite.workspace";
import { defineConfig } from "vitest/config";

// The worker-side growth benchmark (RESULT.md): run from the repository root,
//   npx vitest run --config .flow/evidence/fast-live-forest-growth/bench/vitest.config.ts
export default defineConfig({
  resolve: { alias },
  test: {
    root: new URL("../../../..", import.meta.url).pathname,
    include: [".flow/evidence/fast-live-forest-growth/bench/*.bench.ts"],
    environment: "node",
    testTimeout: 1_800_000,
    fileParallelism: false,
  },
});
