import { defineConfig, transformWithEsbuild, type Plugin } from "vite";
import { fileURLToPath } from "node:url";

/* The library call sites name their Wasm as `new URL("./name.wasm",
 * import.meta.url)`, the one form Vite, webpack and Rollup read as an asset
 * reference when a consumer bundles the package, so the file is emitted into
 * the consumer's build beside the script. Vite's own library build inlines
 * every asset that form names as a base64 data URL, before assetsInlineLimit
 * is consulted, and its rewrite would carry a `@vite-ignore` that blinds the
 * consumer's Vite. So the literal is marked ignored before Vite's asset pass
 * and unmarked in the emitted chunk: dist holds the literal, and the build
 * scripts put each file beside its entry. */
const WASM_URL = /new URL\(("\.\/[\w-]+\.wasm"), import\.meta\.url\)/g;
const IGNORED = /new URL\(\s*\/\* @vite-ignore \*\/\s*("\.\/[\w-]+\.wasm"),\s*import\.meta\.url\s*\)/g;
function wasmBesideEntry(): Plugin {
  return {
    name: "telperion:wasm-beside-entry",
    apply: "build",
    enforce: "pre",
    transform: code => code.includes(".wasm\"") ? { code: code.replace(WASM_URL, "new URL(/* @vite-ignore */ $1, import.meta.url)"), map: null } : null,
    renderChunk: code => code.includes("@vite-ignore") ? { code: code.replace(IGNORED, "new URL($1, import.meta.url)"), map: null } : null,
  };
}

/* Vite leaves an ES library's white space in for its consumer's tools; the
 * Three.js light is mostly generated shader text, so its chunk ships without. */
function tightLight(): Plugin {
  return {
    name: "telperion:tight-light",
    apply: "build",
    generateBundle: async (_, { ["three-light.js"]: light }) => {
      if (light?.type === "chunk") light.code = (await transformWithEsbuild(light.code, light.fileName, { minifyWhitespace: true, minifySyntax: true, sourcemap: false })).code;
    },
  };
}

/* `vite build` emits the LIBRARY (`telperion.js`, `core.js`, `presets.js`,
 * `field.js`, `voxelize.js`, `three.js` + `telperion.wasm`): src/index.ts (the
 * engine-agnostic generator core, presets, wood normal decoder and packed
 * leaf helpers), src/field/index.ts (the slim growth-and-field entry a
 * consumer imports without the rest, with the example voxelizer beside it as
 * its own entry), and src/browser/presets.ts (the presets as plain data with
 * no Wasm, fn-317). `telperion.wasm` is placed beside the entries by
 * `scripts/build-wasm.mjs` and fetched at run time, never inlined. The
 * library has no runtime dependencies. Its one optional peer is Three.js,
 * for `telperion/three`: that entry is the workspace's adapter
 * (packages/three/three.ts, the one source of it), with `three` and
 * `telperion` left as the imports they are, so it carries none of either
 * and reads the package's main entry by the package's own name. How it
 * lights a tree is `three-light.js` beside it. */
const EXTERNAL = [/^three($|\/)/, "telperion"];
const CORE = /\/src\/(browser\/(core|motion|wire)\.ts|wasm-source\.ts)$/;
/* The presets compute their constants and touch nothing else; marked so,
 * an entry that never reads them (the field) does not import their chunk
 * for its side effects (fn-366, lever e). */
const PURE = /\/src\/browser\/presets(\.generated)?\.ts$/;
const LIGHT = /\/packages\/three\/light(\.webgpu|\.generated)?\.ts$/;
const chunk: [RegExp, string][] = [[CORE, "core"], [PURE, "presets"], [LIGHT, "three-light"]];

export default defineConfig({
  plugins: [wasmBesideEntry(), tightLight()],
  build: {
    lib: {
      entry: {
        telperion: fileURLToPath(new URL("./src/index.ts", import.meta.url)),
        presets: fileURLToPath(new URL("./src/browser/presets.ts", import.meta.url)),
        field: fileURLToPath(new URL("./src/field/index.ts", import.meta.url)),
        voxelize: fileURLToPath(new URL("./src/field/voxelize.ts", import.meta.url)),
        three: fileURLToPath(new URL("./packages/three/three.ts", import.meta.url)),
      },
      formats: ["es"],
      fileName: (_format, entry) => `${entry}.js`,
    },
    emptyOutDir: false,
    // What the main and field entries share — the core's engine with the
    // motion handle it builds, the parameters' serializer and the Wasm
    // loader — is `core.js`. The presets
    // stay their own entry (`presets.js`), not drawn into `core.js` by its
    // re-export, so a field page never fetches the presets.
    rollupOptions: {
      external: EXTERNAL,
      treeshake: { moduleSideEffects: id => !PURE.test(id) },
      output: { chunkFileNames: "[name].js", manualChunks: id => chunk.find(([re]) => re.test(id))?.[1] },
    },
  },
});
