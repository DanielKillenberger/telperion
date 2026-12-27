/* The renderer's module, initialised once per page for every renderer
 * (./render) on it. wasm-bindgen's init finalises its instance after an
 * await, so two renderers each starting it would instantiate twice and
 * leave the first one's handles in a replaced instance (fn-297 R1). */
import init, { openTree as opened } from "./render/telperion_render.js";
import type { Family } from "telperion";
import { finite } from "telperion/internal/wire";
import { wasmSource } from "telperion/internal/wasm-source";

let compiling: Promise<WebAssembly.Module> | undefined;
let loading: Promise<void> | undefined;

async function compile(): Promise<WebAssembly.Module> {
  const source = await wasmSource(new URL("./telperion-render.wasm", import.meta.url));
  if (!(source instanceof Response)) return WebAssembly.compile(source as BufferSource);
  if (!source.ok) throw new Error(`failed to fetch Wasm: ${source.status} ${source.statusText} fetching '${source.url}'`);
  // A server that names another type can still be read whole.
  const streams = source.headers.get("Content-Type") === "application/wasm";
  return streams ? WebAssembly.compileStreaming(source) : WebAssembly.compile(await source.arrayBuffer());
}

/** The module from `telperion-render.wasm` beside this file, fetched and
 * compiled once per page. A worker sent it runs without either
 * (`startModule`). A refused one is forgotten, so the next call tries again. */
export function compileModule(): Promise<WebAssembly.Module> {
  compiling ??= compile().catch(error => { compiling = undefined; throw error; });
  return compiling;
}

/** Starts the module once; a later call joins that instance. A refused start
 * is forgotten too. */
export const loadModule = (): Promise<void> => startModule();

/** `loadModule` with the module another thread compiled, if it could. */
export function startModule(compiled?: WebAssembly.Module): Promise<void> {
  loading ??= init({ module_or_path: compiled ?? compileModule() })
    .then(() => undefined, error => { loading = undefined; throw error; });
  return loading;
}

/** A saved tree as today's parameters, whole, or a refusal that names what
 * stopped it: the package's `TreeEngine.open`, by the module the page already
 * has, which must have started. */
export const openTree = (saved: unknown): Family =>
  JSON.parse(opened(JSON.stringify(saved ?? null, finite)));
