import type { GrowerParams } from "@telperion/render/params";
import { fromRecipe, recipe } from "../studio/trees";

const key = "telperion:studio-tree";

export function rememberTree(params: GrowerParams) {
  try {
    localStorage.setItem(key, recipe(params, "ordinary"));
  } catch {
    // Storage can be disabled. The URL bridge works independently.
  }
}

export function studioTree(search: string) {
  const saved = new URLSearchParams(search).get("studioTree") ?? localStorage.getItem(key);
  if (!saved) throw Error("Visit Tree Studio to choose your tree first.");
  return fromRecipe(saved);
}

export function studioLink(params: GrowerParams) {
  return "./index.html?" + new URLSearchParams({ worldTree: recipe(params, "ordinary") });
}

export function initialTree(search: string) {
  return fromRecipe(new URLSearchParams(search).get("worldTree") ?? search);
}
