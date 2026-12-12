/* ------------------------------------------------------------------ *
 * THE LOOK ON THE PANEL
 *
 * `?look=<name>` opens a look (`look.ts`) on the dials once the page is
 * up, says where it comes from, and switches between it and the preset
 * under it in place. Which of the two is drawn is read off the dials, so
 * a dial, a preset or reset that moves them off both says so. Accepting
 * a run's tree stays `species <id> --accept`.
 * ------------------------------------------------------------------ */

import { useEffect, useState } from "react";

import { PRESETS, type TreePreset } from "../src/browser/core";
import { Icon } from "./Dock";
import { fromRecipe, recipe, resetTree, savedTrees, sourceTree, updateTree, type SavedTree } from "./trees";

import { fetchLook, showing, type Opened } from "./look";
import { normalizeSeed, type GrowerParams } from "./params";

export interface LookState {
  opened: Opened | null;
  error: string | null;
}

/** Opens the page's look, if it names one, through `apply`, which puts a
 *  tree on the dials and its seed in the seed box. `?seed=` wins over the
 *  look's own seed. */
export function useLook(apply: (params: GrowerParams) => void): LookState {
  const [opened, setOpened] = useState<Opened | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const query = new URLSearchParams(window.location.search);
    const name = query.get("look");
    if (name === null) return;
    let cancelled = false;
    fetchLook(name, query.get("species")).then(found => {
      if (cancelled) return;
      setOpened(found);
      const asked = normalizeSeed(query.get("seed") ?? "");
      apply({ ...found.look, seed: asked ?? found.look.seed });
    }, (failed: unknown) => { if (!cancelled) setError(failed instanceof Error ? failed.message : String(failed)); });
    return () => { cancelled = true; };
  }, [apply]);

  return { opened, error };
}

/** Where the look comes from, which tree the dials hold, and the switch
 *  between the kept tree and the preset under it, at the seed shown. */
export function LookControls({ state, params, apply }: {
  state: LookState; params: GrowerParams; apply: (params: GrowerParams) => void;
}) {
  const { opened, error } = state;
  if (error !== null) return <div role="alert" className="gd-note gd-warn">{error}</div>;
  if (opened === null) return null;
  const s = opened.source;
  const from = s === null
    ? `a plain overlay over ${opened.preset}, from no run`
    : `run ${s.run ?? "unnamed"}, revision ${s.revision ?? "unknown"}, round ${s.round ?? "?"} (${s.label ?? "no label"}), ` +
      `${s.kept ?? "?"} kept, tree ${s.key?.slice(0, 12) ?? "unkeyed"}, over ${opened.preset}`;
  const shown = showing(opened, params);
  const drawn = shown === "look" ? "drawn: the kept tree" : shown === "shipped" ? `drawn: ${opened.preset}` :
    "drawn: neither; the dials have moved off the look and the preset";
  const show = (tree: GrowerParams): void => apply({ ...tree, seed: params.seed });
  return (
    <fieldset>
      <legend>look {opened.name}</legend>
      <p className="gd-note">{from}. accept with species &lt;id&gt; --accept.</p>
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

// Small botanical emblems. Shape comes from shoot habit, and colour from
// the actual upper leaf material, including a legendary override.
function Portrait({ tree }: { tree: TreePreset }) {
  const { apicalControl, crownClearFrac } = tree.traits.form;
  const material = tree.supernatural.enabled ? tree.supernatural.material : tree.material;
  const color = tree.supernatural.enabled
    ? [material.marginRed ?? tree.supernatural.backRed, material.marginGreen ?? tree.supernatural.backGreen,
      material.marginBlue ?? tree.supernatural.backBlue]
    : [tree.material.leafFrontRed, tree.material.leafFrontGreen, tree.material.leafFrontBlue];
  const tint = "rgb(" + color.map(n => Math.round(210 * Math.sqrt(n / Math.max(...color, 0.001)))).join(" ") + ")";
  const spread = 1.53 - apicalControl;
  return <svg viewBox="0 0 64 56" width="66" height="54" aria-hidden="true">
    <path d="M29 52Q33 41 32 10Q33 39 35 52Z" fill="#dec5a1"/>
    <g fill={tint} stroke={tint}>
      {Array.from({length: 25}, (_, i) => {
        const t = i / 25;
        const side = i % 2 ? 1 : -1;
        const y = 8 + t * (35 - crownClearFrac * 35);
        const x = side * (5 + spread * (12 * Math.sin(t*3) + 7*t));
        return tree.canopy.rosetteFronds > 0 ?
          <path key={i} d="M32 17 Q48 -2 58 24 Q46 10 32 17" opacity=".72"
            transform={`rotate(${(t-.5)*106 + (side < 0 ? 180 : 0)} 32 17) translate(0 ${i%4})`} /> :
          tree.traits.form.whorlStrength > 0.5 ?
            <path key={i} d={`M32 ${y-6}l${side*(4+t*17)} ${7+t*3} L32 ${y+3}Z`} opacity=".7"/> :
          <g key={i} opacity={0.38 + (i % 5) * 0.12}>
            <path d={`M32 ${y+7}l${x} -7`} />
            <ellipse cx={32 + x * (0.42 + i%3 * 0.18)} cy={y} rx={spread * 8} ry={5+i%3} />
          </g>;
      })}
    </g>
  </svg>;
}

export function Trees({ state, params, apply, count, select }: {
  state: LookState;
  params: GrowerParams;
  apply(params: GrowerParams): void;
  count: number;
  select(tree: TreePreset): void;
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
    catch { setNotice("My Trees is unavailable in this browser."); }
  }, []);
  const update = (title: string, save: boolean) => {
    try {
      setTrees(updateTree(localStorage, title, save ? current() : undefined));
      setNotice(save ? "Saved in this browser." : "Tree removed.");
      setName("");
    } catch (error) { setNotice(String(error)); }
  };
  const copy = async () => {
    try {
      const url = new URL(current(), location.href).href;
      try { await navigator.clipboard.writeText(url); setNotice("Link copied."); }
      catch { setLink(url); setNotice("Select and copy this link."); }
    } catch (error) { setNotice(String(error)); }
  };
  return <>
    <h2>Choose a tree</h2>
    <div className="cards">{PRESETS.map(tree =>
      <button key={tree.id} title={tree.note} aria-label={tree.name.toLowerCase()}
        aria-pressed={active?.id === tree.id} onClick={() => select(tree)}>
        <Portrait tree={tree}/>{tree.name}
      </button>)}</div>
    <div className="line custom">
      <span>{count} custom {count === 1 ? "trait" : "traits"}</span>
      <button onClick={() => apply(resetTree(params))}>Reset to preset</button>
    </div>
    <h2>My Trees</h2>
    <form className="line" onSubmit={event => { event.preventDefault(); update(name.trim(), true); }}>
      <input value={name} aria-label="Tree name" placeholder="Name your tree" onChange={e => setName(e.target.value)}/>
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
      }}>{tree.name}</button>
      <button aria-label={"Delete " + tree.name} onClick={() => update(tree.name, false)}>Delete</button>
    </div>)}
    <LookControls state={state} params={params} apply={apply} />
  </>;
}
