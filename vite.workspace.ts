import { fileURLToPath } from "node:url";
import { compilerOptions } from "./tsconfig.json";

// Dev, site builds and Vitest use the same source entries as TypeScript.
// The wire codec, parameter metadata and Wasm reader stay workspace-only.
export const alias = Object.entries(compilerOptions.paths).map(([name, [path]]) => ({
  find: new RegExp(`^${name}$`),
  replacement: fileURLToPath(new URL(path, import.meta.url)),
}));
