import { useCallback, useEffect, useRef, useState, type SetStateAction } from "react";
import type { Submitted } from "@telperion/render";
import type { GrowerParams } from "@telperion/render/params";
import { toFamily } from "@telperion/render/family";
import { difference } from "@telperion/render/look";
import { ended } from "./reins";
import { branch, changes, guardedOverrides, uncited, type Entry, type Payload, type Step, type Tools } from "./tools";

interface Snapshot {
  session:string;
  head:number;
  entries:Entry[];
  payload:Payload;
  revision?:string;
}

export function connection(token: string, dev: boolean) {
  const url = dev ? "/__fit" : "http://127.0.0.1:47831/__fit";
  return async (message: object): Promise<Snapshot> => {
    const response = await fetch(url,{
      method:"POST", credentials:"omit", redirect:"error", referrerPolicy:"no-referrer",
      headers: { Authorization:"Bearer " + token, "Content-Type":"application/json" },
      body:JSON.stringify(message),
    });
    if (response.status === 403) throw Error("Pairing refused. Check the code and Studio origin.");
    const result = await response.json();
    if (!response.ok) throw Error(result.error);
    return result;
  };
}

interface Stage {
  working: GrowerParams | null;
  stats: Submitted | null;
  error: string | null;
  busy: boolean;
  canvas: HTMLCanvasElement | null;
  /** Whether a blend or a pair holds the canvas in place of the tree being fitted. */
  other?: boolean;
  capture?: <T>(read: (canvas: HTMLCanvasElement) => T) => Promise<T>;
}

export async function rendered(expected: GrowerParams, read:()=>Stage) {
  // Let React commit the new request and the renderer present its frame.
  const frame = () => new Promise(requestAnimationFrame);
  await frame();
  while (true) {
    const state = read();
    if (state.error) throw Error("build-refused · " + state.error);
    if (state.working === expected && !state.busy) {
      await frame();
      const latest = read();
      if (latest.working === expected && !latest.busy && !latest.error) return latest;
    }
    await frame();
  }
}

declare const __FIT_CORE__: string;
const INTERRUPTED = "interrupted · Studio was given something else to show.";

export function useFit(initial: GrowerParams, stage: Stage, seed: (s:string)=>void) {
  const [steps,setSteps] = useState(() => [branch([],0,initial,"Starting tree")]);
  const [head,setHead] = useState(0);
  const [local,setLocal] = useState<Snapshot>();
  const [error,setError] = useState("");
  const current = useRef(initial);
  const [params,display] = useState(initial);
  const active = useRef({steps,head,stage,local});
  active.current = {steps,head,stage,local};
  const request = useRef<ReturnType<typeof connection> | null>(null);
  const queue = useRef(Promise.resolve());
  // While the tree check shows its specimens, the page's address stays that of the tree being fitted.
  const [away,setAway] = useState(false);
  const aside = useRef(false);
  const gestures = useRef<{step:number;params:GrowerParams} | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const show = useCallback((next: GrowerParams) => {
    current.current = next;
    display(next);
    seed(String(next.seed));
  },[seed]);

  const sync = useCallback((op:object) => {
    const send = request.current;
    const result = queue.current.then(async () => {
      if (!send || send !== request.current) return;
      const snapshot = await send(op);
      if (send !== request.current || !snapshot.payload) return;
      const {family,seed} = snapshot.payload;
      const previous = active.current.local;
      if (!previous || previous.head !== snapshot.head) {
        show({family,seed,preset:previous ? current.current.preset : family});
      }
      active.current.local = snapshot;
      setLocal(snapshot);
      setError("");
    });
    queue.current = result.catch(e => {
      if (send === request.current) setError(String(e));
    });
    return result;
  },[show]);

  useEffect(() => {
    if (!local) return;
    const timer = setInterval(() => {
      void sync({op:"sync",revision:active.current.local?.revision});
    },400);
    return () => clearInterval(timer);
  },[!!local,sync]);

  const commit = useCallback((step:Step) => {
    const state = active.current;
    if (step.iter === state.steps.length) {
      state.steps = [...state.steps,step];
      setSteps(state.steps);
    }
    state.head = step.iter;
    setHead(step.iter);
    show(step.params);
  },[show]);

  /** `source` cites the step's wood rows, so the caller is not asked for one. */
  const setParams = useCallback((action:SetStateAction<GrowerParams>, source?:string) => {
    const {steps,head,local} = active.current;
    if (!local && current.current !== steps[head].params) {
      setError("pending · Wait for the model edit to finish.");
      seed(String(current.current.seed));
      return false;
    }
    const pending = gestures.current;
    const from = pending && pending.step === local?.head ? pending.params : current.current;
    const next = typeof action === "function" ? action(from) : action;
    const set = changes(current.current,next);
    if (local) {
      if ("/age" in set || "/skeleton/seed" in set || next.preset !== current.current.preset) {
        setError("brief-row · Disconnect to switch tree, age or seed.");
        seed(String(current.current.seed));
        return false;
      }
      window.clearTimeout(timer.current);
      gestures.current = null;
      if (Object.keys(set).length) {
        gestures.current = {step:local.head,params:next};
        timer.current = window.setTimeout(() => {
          gestures.current = null;
          void sync({op:"apply_patch",step:local.head,set});
        },120);
      }
      return true;
    }
    const unchanged = next.preset === current.current.preset && Object.keys(set).length === 0;
    const missing = unchanged ? uncited(steps[head]) : [];
    if (unchanged && !missing.length && next.blend === current.current.blend) return true;
    const rows: Record<string,string> = {};
    const guarded = unchanged ? missing : next.preset !== current.current.preset ? guardedOverrides(next)
      : Object.keys(set).filter(path => path.startsWith("/traits/wood/"));
    if (guarded.length) {
      const citation = source ?? window.prompt("Source for " + guarded.join(", "))?.trim();
      if (!citation) {
        setError("unsourced · " + guarded.join(", "));
        return false;
      }
      for (const path of guarded) rows[path] = citation;
    }
    setError("");
    commit(branch(steps,head,next,"Studio",rows));
    return true;
  },[commit,seed,sync]);

  /** Restores a specimen from URL / browser history without prompting or
   *  inventing wood provenance: reuses an existing step's genuine citations
   *  when the specimen matches one, and leaves new uncited URL overrides
   *  honestly uncited. */
  const restoreParams = useCallback((next: GrowerParams) => {
    const {steps,head,local} = active.current;
    if (local) return false;
    const target = toFamily(next);
    let cited: Step | undefined;
    for (let i = steps.length - 1; i >= 0; i--) {
      const step = steps[i];
      if (difference(toFamily(step.params), target) === null &&
          difference(step.params.preset, next.preset) === null &&
          difference(step.params.library ?? null, next.library ?? null) === null) {
        // An ordinary link can be missing the citation a previous step has.
        // Prefer the exact visit when an endpoint and a kept mix look alike.
        if (step.params.blend === next.blend) { cited = step; break; }
        if (!next.blend) cited ??= step;
      }
    }
    setError("");
    commit(cited ?? branch(steps,head,next,"URL",{}));
    return true;
  },[commit]);

  function disconnect() {
    gestures.current = null;
    window.clearTimeout(timer.current);
    request.current = null;
    active.current.local = undefined;
    setLocal(undefined);
    setError("");
    show(active.current.steps[active.current.head].params);
  }

  async function pair(token:string,dev:boolean) {
    request.current = connection(token,dev);
    await sync({op:"sync"});
  }

  const wait = (expected:GrowerParams) => rendered(expected,() => {
    if (current.current !== expected || active.current.local) throw Error("stale-step");
    if (aside.current && active.current.stage.other) throw Error(INTERRUPTED);
    return active.current.stage;
  });
  const tools: Tools = {
    head:() => active.current.head,
    params:() => current.current,
    async wait() {
      await wait(current.current);
    },
    async capture(encode = canvas => canvas.toDataURL("image/png")) {
      const { canvas, capture } = await wait(current.current);
      if (!canvas?.width || !canvas.height) throw Error("capture-unavailable");
      return capture ? capture(encode) : encode(canvas);
    },
    async apply(next,rows,note = "Fit",signal) {
      const {steps,head} = active.current;
      // One edit grows at a time, whoever sent it, so each starts from a committed step.
      if (current.current !== steps[head].params) throw Error("pending · Wait for the edit in progress to finish.");
      const previous = current.current;
      show(next);
      try {
        await (signal ? Promise.race([wait(next),ended(signal)]) : wait(next));
        commit(branch(steps,head,next,note,rows));
      } catch (e) {
        if (current.current === next) show(previous);
        throw e;
      }
    },
    async aside(trees,look,restore) {
      const {steps,head} = active.current;
      const own = steps[head].params;
      if (aside.current || current.current !== own) throw Error("pending · Wait for the edit in progress to finish.");
      let shown = own;
      const alone = () => current.current === shown && !active.current.local && !active.current.stage.other;
      const stage = () => {
        if (!alone()) throw Error(INTERRUPTED);
        return active.current.stage;
      };
      aside.current = true;
      setAway(true);
      try {
        for (const [index,tree] of trees.entries()) {
          shown = tree;
          if (current.current !== tree) show(tree);
          await rendered(tree,stage);
          await look(index);
          stage();
        }
      } finally {
        if (current.current === shown) show(shown = own);
        // A refused or interrupted build is told by what threw first.
        await rendered(shown,stage).catch(() => {});
        try { await restore(alone()); }
        finally {
          aside.current = false;
          setAway(false);
        }
      }
    },
    async revert(step,signal) {
      if (active.current.local) return sync({op:"revert_to_step",step});
      const selected = active.current.steps[step];
      if (!selected) throw Error("no-iteration");
      const previous = active.current.steps[active.current.head];
      commit(selected);
      try { await (signal ? Promise.race([wait(selected.params),ended(signal)]) : wait(selected.params)); }
      catch (e) {
        if (signal?.aborted && current.current === selected.params) commit(previous);
        throw e;
      }
    },
  };

  function payload():Payload {
    if (local) return local.payload;
    if (params !== steps[head].params || !stage.stats || stage.working !== params || stage.busy || stage.error) throw Error("Wait for a successful build");
    const missing = uncited(steps[head]);
    if (missing.length) throw Error("unsourced · " + missing.join(", ") + ". Cite the changes in All Traits before export.");
    const {bounds,foliageInstances} = stage.stats;
    return {schema_revision:1,core_version:__FIT_CORE__,family:toFamily(params),
      age:params.family.age,seed:params.seed,metrics:{height:bounds.max[1]-bounds.min[1], foliageInstances},
      provenance:{rows:steps[head].rows}};
  }
  /** The timeline and build as they stand now, not as last rendered. */
  const live = () => {
    const {steps,head,stage,local} = active.current;
    const settled = stage.working === current.current && !stage.busy && !stage.error;
    return {steps,head,stats:settled ? stage.stats : null,paired:!!local};
  };
  // An edit still growing is on the canvas before it is a step, and may yet be refused.
  const placed = local ? params : steps[head].params;
  return {params,placed,setParams,restoreParams,tools,live,away,head:local?.head ?? head,entries:local?.entries ?? steps,
    session:local?.session,pairedPayload:local?.payload,
    citations:local?.payload?.provenance.rows ?? steps[head].rows,disconnect,pair,payload,error,setError,
    message:(text:string,photos:string[])=>sync({op:"message",step:local?.head,text,photos})};
}

export type FitSession = ReturnType<typeof useFit>;
