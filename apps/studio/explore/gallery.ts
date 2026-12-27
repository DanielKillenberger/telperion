import { useEffect, useMemo, useState } from "react";
import { PRESETS, type TreePreset } from "telperion";
import { useClaimedTrees } from "./claimed";
import { fromEntry, OPENING_KEYS } from "./address";
import { opening, openingPicture } from "./finds";
import type { Explore } from "./session";
import type { Tile } from "./sources";

/** Match the two names on the card, independently of punctuation and accents. */
const words = (text: string) => text.toLowerCase().normalize("NFD").replace(/\p{Mark}/gu, "").replace(/[^\p{Letter}\p{Number}]+/gu, " ").trim();

export function species(trees: readonly TreePreset[], query: string, mood?: Set<string>): Tile[] {
  const terms = words(query);
  return trees.filter(tree => {
    if (mood && !mood.has(tree.id)) return false;
    return words(tree.name).includes(terms) || words(tree.note).includes(terms);
  }).map(({ id, name, note }) => {
    const key = fromEntry(id);
    return { key, picture: openingPicture(key), species: { name, note } };
  });
}

/** Preserve the positions of trees that are still growing. */
export function mix(known: Tile[], fresh: readonly Tile[], size: number) {
  const tiles: Tile[] = [];
  let k = 0;
  for (let i = 0; i < size; i++) {
    if (fresh[i]) tiles[tiles.length] = fresh[i];
    else tiles.length++;
    if (i % 3 === 1 && k < known.length) tiles.push(known[k++]);
  }
  return tiles.concat(known.slice(k));
}

export function useGallery({ view, sheet, catalogue, search, setSearch }: Explore, still: boolean) {
  const [data, setData] = useState<Awaited<ReturnType<typeof opening>>>();
  const known = data?.known;
  const [offline, setOffline] = useState(false);
  const mood = view.kind === "all" && view.mood?.id;
  useEffect(() => {
    if (!known) void opening().then(setData, () => setOffline(true));
  }, [mood, known]);
  const query = catalogue === "new" ? "" : search;
  const claimed = catalogue === "claimed" && view.kind === "all";
  const people = useClaimedTrees(claimed, query);
  const only = claimed || view.kind === "all" && (catalogue === "known" || !!query.trim());
  const cards = useMemo(() => {
    if (view.kind !== "all") return sheet;
    const matching = mood ? new Set(known?.filter(tree => tree.moods?.includes(mood)).map(tree => tree.id)) : undefined;
    const trees = species(PRESETS, query, matching);
    // The first device request may be for a whole new sheet. If the
    // adapter refuses, replace unfillable spaces with real photographs.
    const pictures: readonly Tile[] = still && !mood && sheet.tiles.length < sheet.size
      ? OPENING_KEYS.map(key => ({ key, picture: openingPicture(key) })) : sheet.tiles;
    const size = still ? pictures.length : sheet.size;
    const fresh = pictures.map(tile => {
      const entry = data?.finds.find(find => find.key === tile.key);
      const height = (tile.glance ?? entry?.glance)?.height;
      const age = tile.find?.params.family.age ?? (entry && new URLSearchParams(entry.recipe).get("age"));
      return height && age ? { ...tile, dimensions: age + " years · " + Math.round(height) + " m" } : tile;
    });
    const tiles = catalogue === "new" ? fresh : only ? trees : mix(trees, fresh, size);
    return { ...sheet, size: catalogue === "new" ? size : tiles.length, tiles };
  }, [sheet, view, catalogue, query, mood, data, only, still]);
  const empty = only && !cards.size ? mood && !known
    ? offline ? "Connect to load the species filters." : "Checking the species…"
    : "No matching species. Try another name or mood." : "";
  return { cards: claimed ? { ...sheet, tiles: people.tiles, size: people.tiles.length, stopped: false } : cards,
    only, empty: claimed ? people.status : empty, search: query, setSearch, people: claimed ? people : null };
}
