import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";
import { loadModule } from "@telperion/render/module";
import { library, type Species } from "./library-space";
import { fromWalk } from "./mixing";
import { blend, choose, locate, spaceOf, type Spot } from "./tree-space";

interface Mix { ids: string[]; weights: number[]; seed: number }
interface Visit { back: boolean; trees: Species[] }
const empty: Visit = { back: false, trees: [] };
function initial({ ids, weights, seed }: Mix, visit = empty) {
  return { ids: ids.slice(0, weights.length), weights, seed, visit };
}

/** Only the active mix. A visit also remembers pictures of trees that
 * may have no other picture, and whether Back leads to the starting tree. */
export function useExplorer(start?: Mix, attempt = 0, active = true) {
  const [core, setCore] = useState(false);
  useEffect(() => { loadModule().then(() => setCore(true), () => {}); }, [attempt]);
  const species = useSyncExternalStore(library.subscribe, library.snapshot, library.snapshot);
  const ready = useSyncExternalStore(library.subscribe, library.ready, library.ready);
  const [mix, set] = useState(() => start ? initial(start, history.state?.mix)
    : initial({ ids: [], weights: [], seed: 0 }));
  const { ids, weights, seed, visit } = mix;
  const [pin, setPin] = useState<Spot & { id?: string } | null>(null);
  const restore = useCallback((next: Mix, saved?: Visit) => {
    setPin(null);
    set(initial(next, saved));
  }, []);
  const startWith = (first: Species, other: Species, seed: number) => {
    const trees = [first, other];
    restore({ ids: trees.map(tree => tree.id), weights: [.5, .5], seed }, { back: true, trees });
  };
  const change = (index: number, tree?: Species) => {
    const next = [...ids];
    if (tree) next[index] = tree.id;
    else next.splice(index, 1);
    const sum = weights[0] + weights[1];
    const shares = next.length === weights.length ? weights : next.length === 3
      ? [weights[0] * 2/3, weights[1] * 2/3, 1/3] : sum ? [weights[0]/sum, weights[1]/sum] : [.5,.5];
    const trees = visit.trees.filter(t => next.includes(t.id));
    if (tree) trees.push(tree);
    restore({ ids: next, weights: shares, seed }, { ...visit, trees });
  };
  const move = (weights: number[]) => { setPin(null); set(old => ({ ...old, weights })); };

  // A shared mix can name a find or a recipe for which this tab has no card.
  const [walks, read] = useState(new Map<string, Species | null>());
  useEffect(() => {
    let here = true;
    const missing = ids.filter(id => id.startsWith("@") && !visit.trees.some(t => t.id === id));
    if (missing.length) void Promise.all(missing.map(async id => [id, await fromWalk(id).catch(() => null)] as const))
      .then(entries => { if (here) read(new Map(entries)); });
    return () => { here = false; };
  }, [ids, visit.trees, attempt]);
  const trees = useMemo(() => ids.map(id => visit.trees.find(t => t.id === id)
    ?? (id.startsWith("@") ? walks.get(id) : species.find(s => s.id === id))), [ids, visit, walks, species]);
  const needLibrary = trees.some((tree,i) => !tree && !ids[i].startsWith("@"));
  useEffect(() => active && needLibrary ? library.follow() : undefined, [active, needLibrary]);
  const absent = trees.some(tree => !tree);
  const status = !absent ? "ready" : trees.some(tree => tree === null) || needLibrary && ready ? "missing" : "loading";
  const names = trees.map(tree => tree?.name ?? (status === "missing" ? "Unavailable tree" : "Loading tree…"));
  const [a,b,c] = trees.map(tree => tree?.family);
  const plane = useMemo(() => !a || !b || absent ? null : spaceOf([a,b,...(c ? [c] : [])]), [a,b,c,absent]);
  const params = useMemo(() => core && plane ? blend(plane, weights, seed) : null, [core, plane, weights, seed]);

  const dots = useMemo(() => species.map(s => ({ ...locate(s.family), id: s.id, name: s.name, library: s.library })), [species]);
  const spot = pin ?? (params ? locate(params.family) : { x: .5, y: .5 });
  // Read the pin again when a Library tree lands or leaves.
  useEffect(() => {
    if (pin) set(old => ({ ...old, ...choose(dots, pin, pin.id), visit: { ...old.visit, trees: [] } }));
  }, [dots, pin]);
  const place = (at: Spot, id?: string) => setPin({ ...at, id });
  return { ...mix, species, trees, names, plane, params, status, startWith, restore, change, move, dots, spot, place };
}

export type Model = ReturnType<typeof useExplorer>;
