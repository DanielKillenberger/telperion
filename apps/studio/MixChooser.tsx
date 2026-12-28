import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { PRESETS, type Family } from "telperion";
import { Icon } from "./Dock";
import { species, words } from "./explore/gallery";
import { Search, Tree } from "./explore/TreeSheet";
import { fromKept, type Kept } from "./explore/kept";
import { heldIds, ingredient, suggestions } from "./mixing";
import { library, type Species } from "./library-space";

export function MixDialog({ title, close, children }: { title: string; close(): void; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current!;
    dialog.showModal();
    return () => dialog.close();
  }, []);
  return <dialog className="mix-dialog" ref={ref} aria-label={title} onCancel={close}
    onKeyDown={event => event.stopPropagation()} onClick={event => { if (event.target === event.currentTarget) close(); }}>
    <article>
      <header><h2>{title}</h2><button aria-label="Close" onClick={close}><Icon name="close"/></button></header>
      {children}
    </article>
  </dialog>;
}

export interface Choice {
  title: string; family: Family; exclude: string[];
  pick(tree: Species): void;
}

export function MixChooser({ choice, trees, kept, close }: {
  choice: Choice; trees: readonly Species[]; kept: Kept[]; close(): void;
}) {
  const [query, search] = useState("");
  useEffect(() => library.follow(), []);
  const held = useMemo(() => heldIds(choice.exclude), [choice]);
  const { close: near, far } = useMemo(() => suggestions(choice.family, held), [choice, held]);
  const own = useMemo(() => kept.flatMap(item => {
    try {
      const find = fromKept(item);
      const params = { ...find.params, seed: item.seed, family: { ...find.params.family, age: item.age } };
      return [ingredient(params, find, item.picture)];
    } catch { return []; }
  }), [kept]);
  const known = species(PRESETS, query).map(tile => tile.key.slice(2));
  const available = trees.filter(tree => !held.includes(tree.id));
  const matching = (tree: Species) => words(tree.name).includes(words(query));
  const group = (name: string, list: Species[]) => list.length > 0 && <section>
    <h3>{name}</h3>
    <div className="mix-cards">{list.map((tree, i) => <Tree key={tree.id + ":" + i} even place={i}
      tile={{ key: tree.id, picture: tree.picture ?? "", species: { name: tree.name, note: "" } }}
      open={() => { close(); choice.pick(tree); }}/>)}</div>
  </section>;
  const byId = (ids: string[]) => ids.map(id => available.find(tree => tree.id === id)!);
  const looking = !!query.trim();
  const rest = available.filter(tree => known.includes(tree.id) && (looking || !near.includes(tree.id) && !far.includes(tree.id)));
  const community = available.filter(tree => tree.library && matching(tree));
  const saved = own.filter(tree => !held.includes(tree.id) && matching(tree));
  return <MixDialog title={choice.title} close={close}>
    <Search label="Search trees" value={query} change={search}/>
    <div className="mix-results">
      {!looking && <div className="suggestions">
        {group("Similar shape", byId(near))}
        {group("Very different", byId(far))}
      </div>}
      {group("Known species", rest)}
      {group("Kept trees", saved)}
      {group("Library", community)}
      {looking && !rest.length && !community.length && !saved.length && <p role="status">No matching trees. Try another name.</p>}
    </div>
  </MixDialog>;
}
