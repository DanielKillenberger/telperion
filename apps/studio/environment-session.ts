import { useCallback, useEffect, useMemo, useRef, useState, type RefObject } from "react";
import type { View } from "@telperion/render";
import type { Stage } from "@telperion/render/rust-stage";
import type { GrowerParams } from "@telperion/render/params";
import { presetToParams } from "@telperion/render/family";
import {
  cutNothing,
  isOpen,
  type CutEvent,
  type CutOutcome,
  type CutRegion,
  type Environment,
  type Obstacle,
} from "@telperion/render/environment";
import type { Held, Scene } from "./grow-in";
import { presetOf } from "./two-trees";
import {
  START, edit, place, previewOf, redo, replaced, undo, withCut,
  type History, type Scenario, type Shape,
} from "./environment";
import { begun, chosen, regrown, restated, type Draft } from "./environment-draft";
import { cutting, moving, placing, type Chosen } from "./environment-tools";

/* ------------------------------------------------------------------ *
 * THE SCENE BEING EDITED, FOR ONE STUDIO SESSION
 *
 * Holds the scene's history beside the tree's parameters, says what each
 * build grows through, and takes back whatever the grower refuses. It
 * grows nothing itself: the panel's one build effect asks `scene()` what
 * to pass with the family, and tells it how the build went.
 * ------------------------------------------------------------------ */

export interface Notice { tone: "error" | "info"; text: string }
export interface Play { kind: "grow" | "year"; from?: number }

interface Deps {
  stage: RefObject<Stage | null>;
  held: RefObject<Held | null>;
  canvas: RefObject<HTMLCanvasElement | null>;
  ready: boolean;
  params: GrowerParams;
  /** Puts a whole specimen on the dials and frames it; false where the
   *  dials refused it, and said why themselves. */
  apply(next: GrowerParams): boolean;
  /** Moves the age alone, the camera left where it is; false as above. */
  grow(age: number): boolean;
  /** The editor is showing and one tree has the canvas. */
  editing: boolean;
  paired: boolean;
  /** The tree on the canvas grows under the open sky whatever the scene
   *  holds: none of it is drawn there. */
  isolated: boolean;
  /** A build is on its way: the wood on the canvas is not the scene's yet. */
  busy: boolean;
  view: View;
  setView(view: View): void;
  wind(): number;
  setWind(value: number): void;
  /** The drawn tree's top and widest reach from its trunk, metres. */
  top: number;
  reach: number;
  /** Gives the canvas to a tool where the panel would cover it. */
  compact(): void;
}

export function useEnvironment(deps: Deps, initial?: Environment) {
  const [history, setHistory] = useState<History>(() =>
    initial ? { ...START, present: { environment: initial } } : START);
  const [mode, setMode] = useState<"lighting" | "environment">("lighting");
  const [face, setFace] = useState<"obstacles" | "pruning">("obstacles");
  const [expanded, setExpanded] = useState<string | null>(null);
  const [selected, setSelected] = useState<string | null>(null);
  const [adding, setAdding] = useState<Shape | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [seek, setSeek] = useState<{ at: number; before: boolean; age: number } | null>(null);
  const [compare, setCompare] = useState(false);
  const [hidden, setHidden] = useState(false);
  const [notice, setNotice] = useState<Notice | null>(null);
  const [refused, setRefused] = useState<Obstacle | null>(null);
  const [outcomes, setOutcomes] = useState<Record<string, CutOutcome>>({});
  const [turn, setTurn] = useState(0);
  const [builtKey, setBuiltKey] = useState("");

  const environment = history.present.environment;
  const age = deps.params.family.age;
  const editing = deps.editing && mode === "environment";

  /* What the next build grows through: the scene, less its obstacles
     while the open sky is compared, with a cut being tried in its place
     and one being placed again left out. */
  const built = useMemo<Environment>(() => {
    const tried = draft?.region && draft.state !== "editing" ? { id: draft.id, year: draft.year, region: draft.region } : null;
    const cuts = tried ? withCut(environment.cuts, tried) : draft ? environment.cuts.filter((cut) => cut.id !== draft.id) : environment.cuts;
    return { obstacles: compare ? [] : environment.obstacles, cuts };
  }, [environment, draft, compare]);
  const at = useMemo(() => (draft ? { at: Math.min(draft.year, age), before: false }
    : seek && seek.age === age ? { at: seek.at, before: seek.before } : null), [draft, seek, age]);
  const key = useMemo(() => JSON.stringify([built, at, turn]), [built, at, turn]);
  const plain = isOpen(built) && !at;

  /* The wood on the canvas is the scene's only once its build has landed. */
  const busy = deps.busy || (builtKey !== "" && key !== builtKey);
  const live = useRef({ history, draft, key, params: deps.params, busy, environment, deps });
  live.current = { history, draft, key, params: deps.params, busy, environment, deps };
  const good = useRef({ history, params: deps.params });
  const made = useRef<Record<string, CutOutcome>>({});
  const playing = useRef<Play | null>(null);
  const saved = useRef<{ wind: number; view: View } | null>(null);
  /** The cut as it stood when the press now choosing it went down. */
  const pressed = useRef<Draft | null>(null);
  const sent = useRef("null");
  const transient = useRef<{ ghost?: Obstacle | null; moving?: Obstacle | null }>({});

  const commit = useCallback((next: Environment, swap?: History["present"]["swap"]) => {
    // A playback asked of the scene as it was is not played on another.
    playing.current = null;
    setHistory((h) => edit(h, next, swap));
    setNotice(null);
    setRefused(null);
    setCompare(false);
  }, []);

  const endCut = useCallback(() => {
    const before = saved.current;
    saved.current = null;
    if (before) {
      live.current.deps.setWind(before.wind);
      live.current.deps.setView(before.view);
    }
    setDraft(null);
  }, []);

  /* The canvas's preview: every obstacle as the editor holds it, and the
     cut being placed or looked at. Restated only when it changes, so a
     still editor asks for no frame. */
  const cuts = useMemo<CutRegion[]>(() => {
    if (draft) return draft.shown ? [draft.shown] : draft.region ? [draft.region] : [];
    return at && !hidden ? environment.cuts.filter((cut) => cut.year === at.at).map((cut) => cut.region) : [];
  }, [draft, at, environment, hidden]);
  const shown = useMemo(() => ({
    obstacles: hidden || compare ? [] : environment.obstacles,
    selected: editing ? selected : null,
    refused: hidden || compare ? null : refused,
    cuts,
    reach: deps.reach,
    off: deps.paired || deps.isolated,
  }), [environment, hidden, compare, editing, selected, refused, cuts, deps.reach, deps.paired, deps.isolated]);
  /* Restated to the canvas only when it differs from what is there: a
     scene with nothing to show asks for no preview and no frame. */
  const flash = useCallback((next: typeof transient.current) => {
    transient.current = next;
    const { obstacles, off, ...rest } = shownRef.current;
    const preview = off ? null : previewOf({ obstacles, cuts: [] }, { ...rest, ...next });
    const text = JSON.stringify(preview);
    if (text === sent.current) return;
    sent.current = text;
    live.current.deps.stage.current?.setEnvironmentPreview(preview);
  }, []);
  const shownRef = useRef(shown);
  shownRef.current = shown;
  useEffect(() => {
    // A new stage starts with no preview on it.
    if (!deps.ready) sent.current = "null";
    else flash({});
  }, [shown, deps.ready, flash]);

  const choose = useCallback((to: Chosen | null) => setDraft((d) => (
    !d ? d : to ? chosen(d, to) : pressed.current ?? d)), []);

  /* The canvas's tool follows what the editor is doing. Its callbacks
     read the session as it stands, so a drag is never cut short by the
     state it changes on the way. */
  const cutMode = draft ? (draft.plane ? "plane" : "branch") : null;
  useEffect(() => {
    const stage = deps.stage.current;
    if (!stage || !editing) return;
    const tool = cutMode ? cutting(stage, cutMode === "plane", (ray, reach) => {
      const now = live.current;
      if (now.busy || now.draft?.state === "trying") return null;
      pressed.current = now.draft;
      return now.deps.held.current?.growth?.pickWood(ray, reach) ?? null;
    }, () => deps.canvas.current?.clientHeight ?? 1, choose)
      : adding ? placing(stage, adding, () => live.current.environment.obstacles, (ghost) => flash({ ghost }), (placed) => {
        commit({ ...live.current.environment, obstacles: [...live.current.environment.obstacles, placed] });
        setSelected(placed.id);
        setAdding(null);
      })
      : hidden || compare ? null : moving(stage, (id) => live.current.environment.obstacles.find((o) => o.id === id),
        setSelected, (moved) => flash({ moving: moved }), (moved) => commit(replaced(live.current.environment, moved)));
    stage.setTool(tool);
    return () => stage.setTool(null);
  }, [deps.stage, deps.canvas, deps.ready, editing, cutMode, adding, hidden, compare, choose, commit, flash]);

  /* Leaving the editor puts down whatever it was holding, and the tree is
     the scene's at its own age again: no year looked back at, no open sky
     compared. */
  useEffect(() => {
    if (editing) return;
    setAdding(null);
    setSeek(null);
    setCompare(false);
    if (saved.current || live.current.draft) endCut();
  }, [editing, endCut]);
  /* A cut is placed on the tree the dials describe: one that was tried is
     tried again when that tree changes, a year past its age comes back to
     it, and wood chosen on another specimen is let go. */
  const tree = useMemo(() => JSON.stringify({ ...deps.params, family: { ...deps.params.family, age: 0 } }), [deps.params]);
  const grown = useRef({ tree, age });
  useEffect(() => {
    const was = grown.current;
    grown.current = { tree, age };
    if (was.tree === tree && was.age === age) return;
    setDraft((d) => d && regrown(d, age, was.tree !== tree));
  }, [tree, age]);
  /* The side a scene card chose is kept only while a scene stands. */
  const open = isOpen(environment);
  useEffect(() => { if (open) deps.stage.current?.aim(null); }, [open, deps.stage]);

  const step = (move: typeof undo) => {
    const { history: next, params } = move(history);
    if (next === history) return;
    // A specimen the dials refuse stays where it is, and so does the scene.
    if (params && !deps.apply(params)) return;
    endCut();
    playing.current = null;
    setHistory(next);
    setNotice(null);
    setRefused(null);
    setSeek(null);
    if (!next.present.environment.obstacles.some((o) => o.id === selected)) setSelected(null);
  };

  const play = (kind: Play["kind"], from?: number) => {
    playing.current = { kind, from };
    setSeek(null);
    setTurn((n) => n + 1);
  };

  const startCut = (plane: boolean, existing?: CutEvent) => {
    if (!saved.current) {
      saved.current = { wind: deps.wind(), view: deps.view };
      deps.setWind(0);
      if (deps.view === "leaf") deps.setView("whole");
    }
    setAdding(null);
    setSelected(null);
    setNotice(null);
    // A cut is chosen on the scene's own tree, never the open sky's.
    setCompare(false);
    setFace("pruning");
    setDraft(begun(plane, Math.max(1, Math.round(at?.at ?? age)), age, deps.top, environment.cuts, existing));
    deps.compact();
  };

  const joinCut = (d: Draft) => {
    if (!d.region || d.year > age) return;
    const next = edit(live.current.history, { ...environment, cuts: withCut(environment.cuts, { id: d.id, year: d.year, region: d.region }) });
    // The build that tried it is the build of the scene it joins.
    good.current = { history: next, params: deps.params };
    setHistory(next);
    setSeek({ at: d.year, before: false, age });
    endCut();
  };

  const join = useRef(joinCut);
  join.current = joinCut;

  const succeeded = useCallback(() => {
    const now = live.current;
    good.current = { history: now.history, params: now.params };
    setBuiltKey(now.key);
    const d = now.draft;
    if (d?.state !== "trying") return;
    const outcome = made.current[d.id];
    if (!outcome || cutNothing(outcome)) {
      setNotice({ tone: "info", text: "No living wood in this region" });
      setDraft({ ...d, state: "editing", apply: false });
    } else if (d.apply) join.current(d);
    else setDraft({ ...d, state: "tried" });
  }, []);
  /** Takes back what the grower refused; false where the scene was not
   *  what failed, and the panel's own recovery has it. */
  const failed = useCallback((error: unknown): boolean => {
    const now = live.current;
    const text = error instanceof Error ? error.message : String(error);
    if (now.draft?.state === "trying") {
      setDraft({ ...now.draft, state: "editing", apply: false });
      setNotice({ tone: "error", text });
      return true;
    }
    if (now.history === good.current.history) return false;
    const lost = now.history.present;
    const kept = good.current.history.present.environment.obstacles.map((o) => JSON.stringify(o));
    setRefused(lost.environment.obstacles.find((o) => !kept.includes(JSON.stringify(o))) ?? null);
    setHistory(good.current.history);
    setNotice({ tone: "error", text });
    if (lost.swap) now.deps.apply(good.current.params);
    return true;
  }, []);
  const cutMade = useCallback((event: CutEvent, outcome: CutOutcome) => {
    made.current[event.id] = outcome;
    setOutcomes((all) => ({ ...all, [event.id]: outcome }));
  }, []);

  return {
    mode, setMode, history, environment, built, at, key, selected, adding, draft, compare, hidden, notice, outcomes,
    open,
    /** What a build under the open sky leaves out of its key: nothing
     *  where the scene is empty and stands at its own age. */
    grown: plain ? "" : key,
    /** The tools showing, and the cut whose row is open. */
    face: draft ? "pruning" as const : face,
    setFace,
    expanded,
    expand: setExpanded,
    /** Opens a cut's row from outside the panel, at its year when grown,
     *  putting down a cut or an obstacle being placed: the row is not
     *  shown beside either. */
    show(cut: CutEvent) {
      endCut();
      setAdding(null);
      setMode("environment");
      setFace("pruning");
      setExpanded(cut.id);
      if (cut.year <= age) setSeek({ at: cut.year, before: false, age });
    },
    /** A scene edit is on its way to the canvas. */
    pending: builtKey !== "" && key !== builtKey,
    /** The Dock's own playback waits while a cut is being placed. */
    locked: draft !== null,
    bare: deps.view === "bare",
    select: setSelected,
    setHidden,
    dismiss() {
      setNotice(null);
      setRefused(null);
    },
    /** Escape puts down the tool in hand; false where there was none. */
    escape(): boolean {
      if (!adding && !draft) return false;
      setAdding(null);
      if (draft) endCut();
      return true;
    },

    /** What a build passes beside the family; nothing under the open sky. */
    scene(asked?: Play | null): Scene | undefined {
      if (isOpen(built) && !at && asked?.from === undefined) return undefined;
      return { environment: built, seek: asked ? undefined : at ?? undefined, from: asked?.from };
    },
    /** The playback the next build was asked to be, taken once. */
    takePlay(): Play | null {
      const asked = playing.current;
      playing.current = null;
      return asked;
    },
    play,
    succeeded, failed, cutMade,

    load(scenario: Scenario) {
      const from = deps.params;
      const base = presetToParams(presetOf(scenario.preset));
      const to = { ...base, seed: scenario.seed, family: { ...base.family, age: scenario.age } };
      if (!deps.apply(to)) return;
      endCut();
      deps.stage.current?.aim(scenario.view);
      commit(scenario.environment, { from, to, demo: true });
      playing.current = { kind: "grow", from: scenario.from };
      setSeek(null);
      setSelected(null);
      setAdding(null);
    },
    /** The scene a card loaded, on the tree that stood before it. */
    mine: history.present.swap?.demo ? () => {
      const swap = history.present.swap!;
      if (!deps.apply(swap.from)) return;
      commit(environment, { from: deps.params, to: swap.from });
      playing.current = { kind: "grow" };
    } : null,
    add(shape: Shape | null) {
      endCut();
      setAdding(shape);
      setSelected(null);
      if (shape) deps.compact();
    },
    /** Places one where a pointer cannot: at a step from the trunk. */
    drop(shape: Shape) {
      const placed = place(shape, [2, 0, 0], environment.obstacles);
      commit({ ...environment, obstacles: [...environment.obstacles, placed] });
      setSelected(placed.id);
      setAdding(null);
    },
    change: (next: Obstacle) => commit(replaced(environment, next)),
    remove(id: string) {
      commit({ ...environment, obstacles: environment.obstacles.filter((o) => o.id !== id) });
      setSelected(null);
    },
    /** A different visit has its own cuts and obstacles, never an undo step on this tree. */
    restore(scene?: Environment, year?: typeof seek) {
      endCut();
      playing.current = null;
      setHistory(scene ? { ...START, present: { environment: scene } } : START);
      setNotice(null);
      setRefused(null);
      setCompare(false);
      setSelected(null);
      setAdding(null);
      setExpanded(null);
      setSeek(year ?? null);
      setHidden(false);
    },
    clear() {
      endCut();
      commit({ obstacles: [], cuts: [] });
      setSelected(null);
      setSeek(null);
    },
    undo: history.past.length ? () => step(undo) : null,
    redo: history.future.length ? () => step(redo) : null,
    setCompare(on: boolean) {
      setAdding(null);
      if (on) endCut();
      setCompare(on);
    },

    startCut,
    endCut,
    toggleBare: () => deps.setView(deps.view === "bare" ? (saved.current?.view === "bare" ? "whole" : saved.current?.view ?? "whole") : "bare"),
    /** Restates the cut being placed; a year or a plane's height or tilt. */
    setCut(patch: { year?: number; height?: number; tilt?: number }) {
      setDraft((d) => d && restated(d, patch));
    },
    /** Makes the cut on the tree to see what it takes; `apply` keeps it. */
    tryCut(apply: boolean) {
      if (!draft?.region || draft.year > age) return;
      if (draft.state === "tried") {
        if (apply) joinCut(draft);
        return;
      }
      delete made.current[draft.id];
      setNotice(null);
      setDraft({ ...draft, state: "trying", apply });
    },
    removeCut(id: string) {
      commit({ ...environment, cuts: environment.cuts.filter((cut) => cut.id !== id) });
      setSeek(null);
    },
    look: (cut: CutEvent, before: boolean) => setSeek({ at: cut.year, before, age }),
    home: () => setSeek(null),
    replay: (cut: CutEvent) => play("grow", Math.max(0, cut.year - 2)),
    growMore() {
      if (!deps.grow(age + 20)) return;
      playing.current = { kind: "grow", from: age };
      setSeek(null);
    },
  };
}

export type EnvironmentSession = ReturnType<typeof useEnvironment>;
