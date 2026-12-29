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
/* The workers that bake a tree's maps and cut a tree are scripts of the
 * package's own, `bake.js` and `cut.js`, named the same way for the same reason.
 * Vite bundles a worker it sees whatever mark it carries, so until the chunk is
 * written it is hidden. */
const WORKER = /new URL\("[./\w]*\/(bake|cut)\.ts", import\.meta\.url\)/g, HIDDEN = /TELPERION_WORKER_(\w+)/g;
function filesBesideEntry(): Plugin {
  return {
    name: "telperion:files-beside-entry",
    apply: "build",
    enforce: "pre",
    transform: code => code.includes(".wasm\"") || code.search(WORKER) >= 0
      ? { code: code.replace(WORKER, "TELPERION_WORKER_$1").replace(WASM_URL, "new URL(/* @vite-ignore */ $1, import.meta.url)"), map: null } : null,
    renderChunk: code => code.includes("@vite-ignore") || code.search(HIDDEN) >= 0
      ? { code: code.replace(IGNORED, "new URL($1, import.meta.url)").replace(HIDDEN, "new URL(\"./$1.js\", import.meta.url)"), map: null } : null,
  };
}

/* Vite leaves an ES library's white space in for its consumer's tools; the
 * Three.js light and bark are mostly generated shader text, so their chunks
 * ship without; so does line of sight, which a page may load by itself. */
function tightShaders(): Plugin {
  return {
    name: "telperion:tight-shaders",
    apply: "build",
    generateBundle: async (_, bundle) => {
      for (const chunk of [bundle["three-light.js"], bundle["three-bark.js"], bundle["three-marks.js"], bundle["three-stalk.js"], bundle["three-cone.js"], bundle["three-cut.js"], bundle["sight.js"]]) {
        if (chunk?.type === "chunk") chunk.code = (await transformWithEsbuild(chunk.code, chunk.fileName, { minifyWhitespace: true, minifySyntax: true, minifyIdentifiers: chunk === bundle["three-cut.js"], sourcemap: false })).code;
      }
    },
  };
}

/* `vite build` emits the LIBRARY (`telperion.js`, `core.js`, `presets.js`,
 * `field.js`, `voxelize.js`, `sight.js`, `three.js` + `telperion.wasm`):
 * src/index.ts (the engine-agnostic generator core, presets, wood normal decoder and packed
 * leaf helpers), src/field/index.ts (the slim growth-and-field entry a
 * consumer imports without the rest, with the example voxelizer beside it as
 * its own entry), src/sight/index.ts (line of sight, with no Wasm), and
 * src/browser/presets.ts (the presets as plain data with no Wasm, fn-317). `telperion.wasm` is placed beside the entries by
 * `scripts/build-wasm.mjs` and fetched at run time, never inlined. The
 * library has no runtime dependencies. Its one optional peer is Three.js,
 * for `telperion/three`: that entry is the workspace's adapter
 * (packages/three/three.ts, the one source of it), with `three` and
 * `telperion` left as the imports they are, so it carries none of either
 * and reads the package's main entry by the package's own name. How it
 * lights a tree is `three-light.js` beside it, and how it draws the bark up
 * close `three-bark.js`, with `three-marks.js` for a bark that has pores or
 * peels and `three-stalk.js` for the stalks of flowers, and
 * `three-cone.js` for how a flower becomes a cone, each of which that entry
 * fetches when it meets one. `bake.js` is the worker the main entry starts to
 * bake a tree's maps (src/browser/bake.ts). What cuts a tree is
 * `three-cut.js`, fetched for the first cut, with its worker `cut.js`
 * (src/browser/cut.ts) and the wood inside in the language the page draws in,
 * `three-cut-glsl.js` or `three-cut-wgsl.js`; both it and the entry read
 * `three-bend.js`. */
const EXTERNAL = [/^three($|\/)/, "telperion", "telperion/three"];
const CORE = /\/src\/(browser\/(core|motion|wire)\.ts|wasm-source\.ts)$/;
/* The presets compute their constants and touch nothing else; marked so,
 * an entry that never reads them (the field) does not import their chunk
 * for its side effects (fn-366, lever e). */
const PURE = /\/src\/browser\/presets(\.generated)?\.ts$/;
const LIGHT = /\/packages\/three\/(light(\.webgpu|\.generated)?|leaf)\.ts$/;
const BARK = /\/packages\/three\/(bark(-\w+\.generated)?|surface(\.webgpu)?)\.ts$/;
const MARKS = /\/packages\/three\/marks(-\w+\.generated)?\.ts$/;
const STALK = /\/packages\/three\/stalk(\.generated)?\.ts$/;
const CONE = /\/packages\/three\/cone(\.generated)?\.ts$/;
const BEND = /\/packages\/three\/bend\.ts$/;
const CUT = /\/packages\/three\/cut(face|mesh|piece|stems)?\.ts$/;
const CUT_GLSL = /\/packages\/three\/cut\.generated\.ts$/;
const CUT_WGSL = /\/packages\/three\/cut-wgsl\.generated\.ts$/;
const chunk: [RegExp, string][] = [[CORE, "core"], [PURE, "presets"], [LIGHT, "three-light"], [BARK, "three-bark"], [MARKS, "three-marks"], [STALK, "three-stalk"], [CONE, "three-cone"], [BEND, "three-bend"], [CUT, "three-cut"], [CUT_GLSL, "three-cut-glsl"], [CUT_WGSL, "three-cut-wgsl"]];

export default defineConfig({
  plugins: [filesBesideEntry(), tightShaders()],
  build: {
    lib: {
      entry: {
        telperion: fileURLToPath(new URL("./src/index.ts", import.meta.url)),
        presets: fileURLToPath(new URL("./src/browser/presets.ts", import.meta.url)),
        field: fileURLToPath(new URL("./src/field/index.ts", import.meta.url)),
        voxelize: fileURLToPath(new URL("./src/field/voxelize.ts", import.meta.url)),
        sight: fileURLToPath(new URL("./src/sight/index.ts", import.meta.url)),
        bake: fileURLToPath(new URL("./src/browser/bake.ts", import.meta.url)),
        cut: fileURLToPath(new URL("./src/browser/cut.ts", import.meta.url)),
        three: fileURLToPath(new URL("./packages/three/three.ts", import.meta.url)),
        forest: fileURLToPath(new URL("./packages/three/forest.ts", import.meta.url)),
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
