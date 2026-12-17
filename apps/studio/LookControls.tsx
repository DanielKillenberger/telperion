/* ------------------------------------------------------------------ *
 * THE LOOK ON THE PANEL
 *
 * `?look=<name>` opens a look (`look.ts`) on the dials once the page is
 * up, says where it comes from, and switches between it and the preset
 * under it in place. Which of the two is drawn is read off the dials, so
 * a dial, a preset or reset that moves them off both says so.
 * ------------------------------------------------------------------ */

import { useEffect, useRef, useState, type ReactNode } from "react";

import { PRESETS, type TreePreset } from "telperion";
import { Icon } from "./Dock";
import { Portrait } from "./Portrait";
import { fromRecipe, recipe, resetTree, savedTrees, sourceTree, updateTree, type SavedTree } from "./trees";

import { fetchLook, showing, type Opened } from "@telperion/render/look";
import { normalizeSeed, type GrowerParams } from "@telperion/render/params";

export interface LookState {
  opened: Opened | null;
  loading?: boolean;
  error: string | null;
  dismiss(): void;
}

/** Opens the page's look, if it names one, through `apply`, which puts a
 *  tree on the dials and its seed in the seed box. `?seed=` wins over the
 *  look's own seed. */
export function useLook(
  apply: (params: GrowerParams) => void,
  routeLook?: {
    name: string | null;
    species: string | null;
    explicitSeed: number | null;
    onLoaded?: (found: Opened) => void;
    onFailed?: () => void;
  },
): LookState {
  const [opened, setOpened] = useState<Opened | null>(null);
  const [error, setError] = useState<string | null>(null);

  const lookName = routeLook ? routeLook.name : new URLSearchParams(window.location.search).get("look");
  const lookSpecies = routeLook ? routeLook.species : new URLSearchParams(window.location.search).get("species");
  const [loading, setLoading] = useState(() => lookName !== null);
  const explicitSeedRef = useRef<number | null>(null);
  explicitSeedRef.current = routeLook
    ? routeLook.explicitSeed
    : normalizeSeed(new URLSearchParams(window.location.search).get("seed") ?? "");
  const callbacksRef = useRef({ apply, onLoaded: routeLook?.onLoaded, onFailed: routeLook?.onFailed });
  callbacksRef.current = { apply, onLoaded: routeLook?.onLoaded, onFailed: routeLook?.onFailed };

  useEffect(() => {
    if (lookName === null) {
      setOpened(null);
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    fetchLook(lookName, lookSpecies).then(found => {
      if (cancelled) return;
      setOpened(found);
      setLoading(false);
      if (callbacksRef.current.onLoaded) {
        callbacksRef.current.onLoaded(found);
      } else {
        callbacksRef.current.apply({ ...found.look, seed: explicitSeedRef.current ?? found.look.seed });
      }
    }, (failed: unknown) => {
      if (cancelled) return;
      setLoading(false);
      setError(failed instanceof Error ? failed.message : String(failed));
      callbacksRef.current.onFailed?.();
    });
    return () => { cancelled = true; };
  }, [lookName, lookSpecies]);

  return { opened, loading, error, dismiss: () => setError(null) };
}

/** Where the look comes from, which tree the dials hold, and the switch
 *  between the kept tree and the preset under it, at the seed shown. */
export function LookControls({ state, params, apply }: {
  state: LookState; params: GrowerParams; apply: (params: GrowerParams) => void;
}) {
  const { opened } = state;
  if (opened === null) return null;
  const s = opened.source;
  const from = s === null
    ? `a plain overlay over ${opened.preset}, from no run`
    : `run ${s.run ?? "unnamed"}, revision ${s.revision ?? "unknown"}, round ${s.round ?? "?"} (${s.label ?? "no label"}), ` +
      `${s.kept ?? "?"} kept, tree ${s.key?.slice(0, 12) ?? "unkeyed"}, over ${opened.preset}`;
  const shown = showing(opened, params);
  const drawn = shown === "look" ? "drawn: the kept tree" : shown === "shipped" ? `drawn: ${opened.preset}` :
    "drawn: neither; the parameters have moved off the look and the preset";
  const show = (tree: GrowerParams): void => apply({ ...tree, seed: params.seed });
  return (
    <fieldset>
      <legend>look {opened.name}</legend>
      <p className="gd-note">{from}.</p>
      <p role="status" className={shown === null ? "gd-note gd-warn" : "gd-note"}>{drawn}</p>
      <div className="gd-row">
        <button className="gd-button" type="button" aria-pressed={shown === "look"} onClick={() => show(opened.look)}>
          kept tree
        </button>
        <button className="gd-button" type="button" aria-pressed={shown === "shipped"} onClick={() => show(opened.shipped)}>
          {opened.preset}
        </button>
      </div>
    </fieldset>
  );
}

export function Trees({ state, params, apply, count, select, library, shareUrl }: {
  state: LookState;
  params: GrowerParams;
  apply(params: GrowerParams): void;
  count: number;
  select(tree: TreePreset): void;
  library?: ReactNode;
  shareUrl?: () => string;
}) {
  const [name, setName] = useState("");
  const [notice, setNotice] = useState("");
  const [trees, setTrees] = useState<SavedTree[]>([]);
  const [link, setLink] = useState("");
  const active = sourceTree(params);
  const current = () => recipe(params, state.opened?.preset);
  useEffect(() => { setLink(""); setNotice(""); }, [params]);
  useEffect(() => {
    try { setTrees(savedTrees(localStorage)); }
    catch { setNotice("Saved Looks is unavailable in this browser."); }
  }, []);
  const update = (title: string, save: boolean) => {
    try {
      setTrees(updateTree(localStorage, title, save ? current() : undefined));
      setNotice(save ? "Saved in this browser." : "Look removed.");
      setName("");
    } catch (error) { setNotice(String(error)); }
  };
  const copy = async () => {
    try {
      const url = shareUrl ? shareUrl() : new URL(current(), location.href).href;
      try { await navigator.clipboard.writeText(url); setNotice("Link copied."); }
      catch { setLink(url); setNotice("Select and copy this link."); }
    } catch (error) { setNotice(String(error)); }
  };
  return <>
    <section className="panel-section" aria-label="Built-in Species">
      <div className="panel-section-head">
        <h2>Built-in Species</h2>
        <span className="section-meta">{PRESETS.length} presets</span>
      </div>
      <div className="cards">{PRESETS.map(tree =>
        <button key={tree.id} title={tree.note} aria-label={tree.name.toLowerCase()}
          aria-pressed={active?.id === tree.id} onClick={() => select(tree)}>
          <Portrait tree={tree}/>{tree.name}
        </button>)}</div>
      <div className="line custom">
        <span>{count} custom {count === 1 ? "trait" : "traits"}</span>
        <button onClick={() => apply(resetTree(params))}>Reset to preset</button>
      </div>
    </section>
    {library}
    <section className="panel-section" aria-label="Saved Looks">
      <div className="panel-section-head">
        <h2>Saved Looks</h2>
        {trees.length > 0 && <span className="section-meta">{trees.length} saved</span>}
      </div>
      <p className="section-note">Store custom trees in this browser or share a link.</p>
      <form className="line" onSubmit={event => { event.preventDefault(); update(name.trim(), true); }}>
        <input value={name} aria-label="Tree name" placeholder="Name this look" onChange={e => setName(e.target.value)}/>
        <button className="accent" disabled={!name.trim()}>
          {trees.some(t => t.name === name.trim()) ? "Replace look" : "Save look"}
        </button>
      </form>
      <button className="copy" onClick={copy}><Icon name="link"/>Copy share link</button>
      {notice && <p role="status">{notice}</p>}
      {link && <input aria-label="Share link" readOnly value={link} onFocus={e => e.target.select()} />}
      {trees.map(tree => <div className="line saved" key={tree.name}>
        <button onClick={() => {
          try { apply(fromRecipe(tree.search)); }
          catch (error) { setNotice(String(error)); }
        }}><Portrait tree={tree.search}/><span>{tree.name}</span></button>
        <button aria-label={"Delete " + tree.name} onClick={() => update(tree.name, false)}>Delete</button>
      </div>)}
      <LookControls state={state} params={params} apply={apply} />
    </section>
  </>;
}
