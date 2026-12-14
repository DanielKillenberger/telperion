import { alias } from "../vite.workspace";
import { defineConfig } from "vitest/config";

export default defineConfig({
  resolve: { alias },
  test: {
    root: new URL("..", import.meta.url).pathname,
    include: ["scripts/world-growth-bench.ts"],
    environment: "node",
    testTimeout: 300_000,
    fileParallelism: false,
  },
});
