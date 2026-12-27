/* The renderer's module, initialised once per page for every renderer
 * (./render) on it. wasm-bindgen's init finalises its instance after an
 * await, so two renderers each starting it would instantiate twice and
 * leave the first one's handles in a replaced instance (fn-297 R1). */
import init, { openTree as opened } from "./render/telperion_render.js";
import type { Family } from "telperion";
import { finite } from "telperion/internal/wire";
import { wasmSource } from "telperion/internal/wasm-source";

let loading: Promise<void> | undefined;

/** Starts the module once, from `telperion-render.wasm` beside this file;
 * a later call joins that instance. A refused start is forgotten, so the
 * next call tries again. */
export function loadModule(): Promise<void> {
  loading ??= init({ module_or_path: wasmSource(new URL("./telperion-render.wasm", import.meta.url)) })
    .then(() => undefined, error => { loading = undefined; throw error; });
  return loading;
}

/** A saved tree as today's parameters, whole, or a refusal that names what
 * stopped it: the package's `TreeEngine.open`, by the module the page already
 * has, which must have started. */
export const openTree = (saved: unknown): Family =>
  JSON.parse(opened(JSON.stringify(saved ?? null, finite)));
