/* The baked maps a tree's bark and leaves are drawn with, as textures. They
 * are baked off the page's thread (`bakeMaps`), so a tree is drawn plain until
 * they come and then turns to them within a moment, with no shader compiled
 * again. Trees of one species share one set, freed with the last of them. */
import { ClampToEdgeWrapping, DataTexture, LinearFilter, LinearMipmapLinearFilter, RepeatWrapping } from "three";
import { bakeMaps, type BakedMaps } from "telperion";

/** What a material reads of one bark or leaf: its two maps, and how far it
 * has turned to them from its plain colour. */
export interface Surface { maps: readonly [{ value: DataTexture }, { value: DataTexture }]; shown: { value: number } }
/** A surface, and what its maps are baked from. */
export interface Baking { surface: Surface; inputs: readonly number[]; repeats: boolean }

const texture = (data: Uint8Array, edge: number, repeats: boolean) => {
  const wrap = repeats ? RepeatWrapping : ClampToEdgeWrapping, mipmaps: { data: Uint8Array; width: number; height: number }[] = [];
  for (let at = 0, width = edge; width; at += 4 * width * width, width >>= 1) mipmaps.push({ data: data.subarray(at, at + 4 * width * width), width, height: width });
  return Object.assign(new DataTexture(mipmaps[0].data, edge, edge), {
    mipmaps, wrapS: wrap, wrapT: wrap, magFilter: LinearFilter, minFilter: LinearMipmapLinearFilter, anisotropy: 4, needsUpdate: true,
  });
};
/** A surface before its maps have come. */
export function bare(repeats: boolean): Surface {
  const flat = () => ({ value: texture(new Uint8Array([128, 128, 128, 255]), 1, repeats) });
  return { maps: [flat(), flat()], shown: { value: 0 } };
}

/** A surface of one colour, each map its `mean`, that needs no baking. */
export function still(mean: readonly (readonly number[])[]): Surface {
  const [a, b] = mean.map(own => ({ value: texture(new Uint8Array(own), 1, false) }));
  return { maps: [a, b], shown: { value: 1 } };
}

interface Shared { users: number; textures: Promise<DataTexture[]> }
const shared = new Map<string, Shared>();
function take(inputs: readonly number[], edge: number, repeats: boolean): { textures: Promise<DataTexture[]>; release(): void } {
  const key = `${edge}:${inputs.join()}`;
  let held = shared.get(key);
  if (!held) {
    const textures = bakeMaps(inputs, edge).then(({ maps }: BakedMaps) => maps.map(map => texture(map, edge, repeats)));
    shared.set(key, held = { users: 0, textures });
    // The next tree of the species asks again.
    textures.catch(() => shared.delete(key));
  }
  const own = held;
  own.users++;
  return {
    textures: own.textures,
    release: () => {
      if (--own.users) return;
      if (shared.get(key) === own) shared.delete(key);
      own.textures.then(all => all.forEach(t => t.dispose()), () => {});
    },
  };
}

/** Milliseconds a surface takes to turn from its plain colour to its maps. */
const TURN = 250;
/** Bakes what `bakings` need at `edge` texels a side and turns their surfaces
 * to it, all at once, when what they `also` need has come. `ready` settles
 * when they are drawn whole, or refuses by name where no worker could bake
 * them: once the others have come all the same, since a cut waits for those. */
export function dress(bakings: readonly Baking[], edge: number, also: readonly Promise<void>[] = []): { ready: Promise<void>; dispose(): void } {
  let gone = false;
  const plain = bakings.flatMap(({ surface }) => surface.maps.map(map => map.value));
  const taken = bakings.map(({ inputs, repeats }) => take(inputs, edge, repeats));
  const ready = Promise.all([Promise.all(taken.map(t => t.textures)), ...also]).then(async ([all]) => {
    if (gone || !all.length) return;
    all.forEach((textures, k) => textures.forEach((map, i) => { bakings[k].surface.maps[i].value = map; }));
    plain.splice(0).forEach(map => map.dispose());
    const from = performance.now();
    for (let share = 0; share < 1 && !gone;) {
      await new Promise(requestAnimationFrame);
      share = Math.min(1, (performance.now() - from) / TURN);
      for (const { surface } of bakings) surface.shown.value = share;
    }
  }).catch(async why => {
    await Promise.allSettled(also);
    throw why;
  });
  return {
    ready,
    dispose: () => {
      gone = true;
      taken.forEach(t => t.release());
      plain.forEach(map => map.dispose());
    },
  };
}
