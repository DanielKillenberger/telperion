import { useEffect, useRef } from "react";
import type { SceneRow } from "@telperion/render";
import type { Environment } from "@telperion/render/environment";
import type { GrowerParams } from "@telperion/render/params";
import type { Find } from "./explore/finds";
import { clearing } from "./explore/picture";
import { isFindKey } from "./explore/address";
import { decodeRoute } from "./router";
import { fromRecipe, recipe } from "./trees";

/** Only the last successful single tree. This browser can resume it
 * without a library entry, including the starting point for Reset and Undo. */
interface Work { params: GrowerParams; origin: Find | null; light?: SceneRow; environment?: Environment; picture?: string }
const key = "telperion.last-studio-tree";
const first = () => decodeRoute("/tree/japanese-maple/sculpt", "");

// A copy of the last card is enough for the return trip while WebGPU starts.
export function rememberPicture(params: GrowerParams, picture: string) {
  try { sessionStorage.setItem(key, JSON.stringify({ tree: recipe(params), picture })); }
  catch { /* The recipe is kept separately. */ }
}

function read(): Work {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? "null");
    if (saved?.tree && saved.base) {
      const base = fromRecipe(saved.base);
      const preset = { ...base.family, skeleton: { ...base.family.skeleton, seed: base.seed } };
      const params = { ...fromRecipe(saved.tree), preset, library: saved.library, from: saved.from, blend: saved.blend };
      const origin = saved.origin && isFindKey(saved.origin.key)
        ? { key: saved.origin.key, kept: saved.origin.kept === true, params: { ...params, ...fromRecipe(saved.origin.tree), preset } } : null;
      const light = saved.light && Object.values(saved.light).every(Number.isFinite) ? saved.light : undefined;
      let picture: string | undefined;
      try {
        const card = JSON.parse(sessionStorage.getItem(key) ?? "null");
        if (card?.tree === saved.tree && card.picture.startsWith("data:image/")) picture = card.picture;
      } catch { /* A picture is optional. */ }
      return { params, origin, light, environment: saved.environment, picture };
    }
  } catch { /* Private storage may be unavailable or an old row retired. */ }
  return { params: first().params, origin: null, light: clearing, picture: "/finds/t_japanese-maple.webp" };
}

export function initialVisit() {
  if (location.pathname === "/studio" && location.search === "?resume=1") return { ...first(), ...read() };
  const link = decodeRoute(location.pathname, location.search);
  const visit = history.state;
  return {
    ...link, picture: undefined, params: visit?.shaped ?? link.params, origin: visit?.origin ?? null,
    light: visit?.light as SceneRow | undefined, environment: visit?.environment as Environment | undefined,
  };
}

export function useLastWork(params: GrowerParams | null, find: Find | null, light: SceneRow | null, environment: Environment) {
  const last = useRef<Work | null>(null);
  useEffect(() => {
    if (!params || !light) return;
    last.current = { params, origin: find, light, environment };
    const { preset, library, from } = params;
    try {
      localStorage.setItem(key, JSON.stringify({
        tree: recipe(params), library, from, blend: params.blend, light, environment,
        base: recipe({ ...params, family: preset, seed: preset.skeleton.seed }),
        origin: find && { key: find.key, kept: find.kept, tree: recipe(find.params) },
      }));
    } catch { /* The current visit still has the tree. */ }
  }, [params, find, light, environment]);
  return () => last.current ?? read();
}
