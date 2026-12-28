import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import type { SceneRow, View } from "@telperion/render";
import type { GrowerParams } from "@telperion/render/params";
import type { Stage } from "@telperion/render/rust-stage";
import type { Created } from "../../../workers/mcp/src/protocol";
import { publish, publishing } from "../publish";
import { GrowthWorkerClient } from "../growth-client";
import { libraryTree, sourceTree } from "../trees";
import type { DraftState } from "./draft";
import { contactSheet, createChecks, type Meter } from "./check";
import { ask, connect, mcpUrl, prompt, startSession, type Host, type Open, type Status } from "./mcp-client";
import { READS } from "./mcp-tools";
import type { Look, State as MakerState } from "../maker/state";
import { Reins } from "./reins";
import { Progress } from "./Progress";
import type { FitSession } from "./session";

export function pill(status: Status) {
  switch (status.kind) {
    case "connecting": return "Connecting…";
    case "waiting": return "Waiting for AI…";
    case "connected": return "AI connected";
    case "working": return READS.includes(status.tool) ? "AI inspecting tree…" : "AI editing tree…";
    case "applied": return `Applied Step ${status.step}`;
    case "offline": return status.reason === "expired" ? "Session expired" :
      status.reason === "replaced" ? "Opened in another tab" : "Disconnected";
  }
}

function Copy({ text, label, children = "Copy", className }:
  { text: string; label?: string; children?: string; className?: string }) {
  const [done, setDone] = useState(false);
  return <button className={className} aria-label={label} onClick={() => navigator.clipboard.writeText(text).then(() => {
    setDone(true);
    setTimeout(() => setDone(false), 1500);
  })}>{done ? children.replace("Copy", "✓ Copied") : children}</button>;
}

/** What the AI Fit tab reaches of the rest of Studio. */
export interface Studio {
  handBack: HTMLDivElement | null;
  selectTab(tab: "Sculpt" | "AI Fit"): void;
  view: View;
  setView(view: View): void;
  stage(): Stage | null;
  scene(): SceneRow | null;
  /** Throws the renderer's words for a row it will not have. */
  setScene(patch: SceneRow): void;
  draft: DraftState;
  /** Whether publishing asks the person for a human check. */
  human: boolean;
  /** Whether the Two Trees hold the canvas. */
  occupied: boolean;
  openPublish(): void;
  /** Says whether an AI client's session is open. */
  live(open: boolean): void;
  /** The agent has asked for this tree, which is about to grow. */
  choose(tree: GrowerParams): void;
}

/** How long a lost line may take to come back before the tree being made is let go, in milliseconds. */
const LOST = 300_000;

const frames = () => new Promise<void>(done => requestAnimationFrame(() => requestAnimationFrame(() => done())));

async function community(query: string) {
  const response = await fetch("/api/trees?" + new URLSearchParams({ q: query, tier: "community" }));
  if (!response.ok || !response.headers.get("content-type")?.includes("application/json")) throw Error("offline");
  const { cards } = await response.json();
  return (cards as Record<string, unknown>[]).map(({ id, common_name, scientific_name, author, tags }) =>
    ({ id, name: common_name, scientific_name, author, tags, tier: "community" }));
}

/** Tracks an in-flight MCP publication so disconnecting, reconnecting, unmounting,
 *  or an unexpected `offline` socket transition immediately aborts the upload. */
export function createPublishLifecycle() {
  let active: AbortController | null = null;
  const cancel = () => {
    const task = active;
    active = null;
    task?.abort();
  };
  return {
    cancel,
    async run<T>(work: (signal: AbortSignal) => Promise<T>): Promise<T> {
      const task = new AbortController();
      active = task;
      try {
        return await work(task.signal);
      } finally {
        if (active === task) active = null;
      }
    },
    connect(created: Created, host: Host, onStatus: (status: Status) => void, open?: Open) {
      cancel();
      const link = connect(created, host, next => {
        if (next.kind === "offline") cancel();
        onStatus(next);
      }, open);
      return {
        close() {
          cancel();
          link.close();
        },
      };
    },
  };
}

/** Builds for the tree check in a worker of their own, beside the one that grows the page's tree. */
function meter(): Meter {
  let client: GrowthWorkerClient | null = null;
  return {
    measure: wire => (client ??= new GrowthWorkerClient()).measure(wire),
    rest() { client?.dispose(); client = null; },
  };
}

/** The hosted MCP session card: start, share the code, watch the AI work. */
export function Live({ fit, studio }: { fit: FitSession; studio: Studio }) {
  const url = mcpUrl(import.meta.env.VITE_TELPERION_MCP_URL, location.origin, location.hostname);
  const [created, setCreated] = useState<Created | null>(null);
  const [status, setStatus] = useState<Status>({ kind: "connecting" });
  const [joined, setJoined] = useState(false);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const link = useRef<ReturnType<typeof connect> | null>(null);
  const lifecycle = useRef<ReturnType<typeof createPublishLifecycle> | null>(null);
  if (lifecycle.current === null) lifecycle.current = createPublishLifecycle();
  const tab = useRef<Created | null>(null);
  tab.current = created;
  // The socket outlives renders, so the host reads the latest props.
  const props = useRef({ fit, studio });
  props.current = { fit, studio };
  const [making, setMaking] = useState<MakerState | null>(null);
  const [sessionTools, setSessionTools] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const [taken, setTaken] = useState(false);
  const [without, setWithout] = useState<string | null>(null);
  const [host] = useState<Host>(() => {
    const stage = () => props.current.studio.stage();
    const visible = () => document.visibilityState !== "hidden";
    const reins = new Reins(setTaken), studio = () => props.current.studio;
    return {
      reins,
      get tools() { return reins.held(props.current.fit.tools); },
      live: () => props.current.fit.live(),
      view: () => props.current.studio.view,
      setView: reins.guard(view => studio().setView(view)),
      camera: () => stage()?.orbit() ?? null,
      look: reins.guard(orbit => stage()?.look(orbit)),
      frame: reins.guard(() => stage()?.frame()),
      reframe: reason => { if (reason !== "basics") stage()?.frameNext(); },
      settle: frames,
      scene: () => props.current.studio.scene(),
      setScene: reins.guard(patch => studio().setScene(patch)),
      async open(id) {
        const { params } = await libraryTree("?tree=" + id, new AbortController().signal);
        props.current.studio.choose(params);
        return params;
      },
      community,
      draft: () => props.current.studio.draft.current(),
      setDraft: reins.guard(draft => studio().draft.set(draft)),
      get human() { return props.current.studio.human; },
      openPublish: reins.guard(() => studio().openPublish()),
      send: fields => lifecycle.current!.run(signal =>
        publish(props.current.fit.tools.params(), fields, "", signal),
      ),
      busy: publishing,
      visible,
      occupied: () => props.current.studio.occupied,
      check: {
        checks: createChecks(meter()),
        base: () => sourceTree(props.current.fit.tools.params())?.id ?? null,
        page: () => location.pathname.startsWith("/tree/gift/") ? null : location.pathname + location.search,
        aside: (...given) => props.current.fit.tools.aside!(...given),
        sheet: contactSheet,
        async ask(what, body) {
          if (!tab.current) throw Error("The live session has ended");
          return ask(url, tab.current, what, body);
        },
      },
    };
  });
  const reins = host.reins!, { live } = studio, session = !!created;
  useEffect(() => live(session), [live, session]);
  useEffect(() => {
    const seen = () => void host.maker?.easel.turn();
    document.addEventListener("visibilitychange", seen);
    return () => document.removeEventListener("visibilitychange", seen);
  }, [host]);
  const leave = useRef(() => {});
  useEffect(() => () => leave.current(), []);

  const lost = useRef<number | undefined>(undefined);
  /** Counts the connections begun or ended, so one given up while it opens stays shut. */
  const turn = useRef(0);
  /** Ends what the AI had under way and gives back all it held. */
  const over = () => {
    turn.current++;
    window.clearTimeout(lost.current);
    reins.end();
    host.maker?.end();
    host.maker = undefined;
    host.check?.checks.stop();
  };
  const open = async (session: Created, anew = false) => {
    const mine = ++turn.current;
    const { Maker, unable } = await import("./maker-tools");
    const why = await unable();
    if (mine !== turn.current) return;
    setWithout(why);
    reins.begin(anew);
    host.maker ??= new Maker(host, setMaking);
    link.current?.close();
    setJoined(false);
    // The code is shown only now that the page is there to answer it.
    setCreated(session);
    link.current = lifecycle.current!.connect(session, host, next => {
      setStatus(next);
      if (next.kind === "connected" || next.kind === "applied") setJoined(true);
      if (next.kind === "offline") setJoined(false);
      // A dropped line may come back and go on; an ended session does not.
      window.clearTimeout(lost.current);
      if (next.kind === "offline" && next.reason !== "disconnected") over();
      else if (next.kind === "offline") lost.current = window.setTimeout(over, LOST);
    });
  };
  const start = async () => {
    setBusy(true);
    setError("");
    try {
      over();
      const mine = turn.current, session = await startSession(url);
      if (mine !== turn.current) return;
      await open(session, true);
    } catch (e) {
      setError(String(e instanceof Error ? e.message : e));
    } finally {
      setBusy(false);
    }
  };
  const stop = () => {
    lifecycle.current?.cancel();
    link.current?.close();
    over();
    link.current = null;
    setJoined(false);
    setSessionTools(false);
    setCreated(null);
  };
  leave.current = () => {
    lifecycle.current?.cancel();
    link.current?.close();
    over();
  };
  /** The person shapes the tree from here; what the AI has under way is dropped. */
  const take = () => {
    reins.take();
    const why = Error("taken-over");
    host.maker?.easel.clear();
    host.maker?.tree.halt(why);
    host.check?.checks.stop();
    lifecycle.current?.cancel();
  };
  const give = () => { setSessionTools(false); reins.give(); host.maker?.tree.resume(); };
  const restore = async (look: Look) => {
    setError("");
    setRestoring(true);
    take();
    try {
      // The aborted edit rolls back in its promise handler before the next frame.
      await frames();
      await fit.tools.apply(look.tree, {}, `Back to look ${look.n}`);
      host.maker?.easel.stands(names => studio.draft.set(names(host.draft())));
      studio.selectTab("Sculpt");
    } catch (error) {
      setError(String(error));
    } finally {
      setRestoring(false);
    }
  };
  const offline = status.kind === "offline";
  const showSetup = !joined && !offline;
  const edit = () => { take(); studio.selectTab("Sculpt"); };
  const handBack = taken && created && !offline && studio.handBack && createPortal(
    <button className="accent" disabled={restoring} onClick={() => { give(); studio.selectTab("AI Fit"); }}>Let the AI go on</button>,
    studio.handBack,
  );
  if (created && making && !sessionTools) {
    const finished = making.doing === "finished" || making.doing === "taken" ? making.finish : undefined;
    const connection = !joined && status.kind !== "working" ? pill(status) : undefined;
    return <>{handBack}<Progress state={making} connection={connection}
      restoreDisabled={restoring || fit.away} restore={restore} actions={<>
      {offline ? <button className="accent" onClick={() => void open(created)}>Reconnect</button>
        : <button className={finished ? "" : "accent"} disabled={restoring} onClick={edit}>
          {restoring ? "Restoring…" : taken ? "Shape" : "Take over"}
        </button>}
      {finished && <button className="accent" disabled={restoring || fit.away} onClick={studio.openPublish}>
        {fit.tools.params() === finished.tree ? "Review for library" : "Review current tree"}
      </button>}
      {(error || fit.error) && <p role="alert">{error || fit.error}</p>}
    </>}>
      <button disabled={restoring} onClick={() => setSessionTools(true)}>Session &amp; timeline</button>
      <button disabled={restoring} onClick={stop}>Disconnect</button>
    </Progress></>;
  }
  return <section className="fit-card" aria-labelledby="fit-live">
    {handBack}
    {making && <button className="accent" onClick={() => setSessionTools(false)}>Back to {making.species}</button>}
    <h3 id="fit-live">Connect Claude / ChatGPT / agent</h3>
    <p>Ask your own AI for a tree by name, such as “make me a hemlock”, and it takes shape here in a few minutes. Any Claude, ChatGPT or coding agent that can add an MCP server will do; no API key needed.</p>
    {created && <p>Keep this tab open while the AI works. It can make a tree of a named species while you look elsewhere; to change this tree by hand it needs the tab in view.</p>}
    {!created ? <button className="accent" disabled={busy} onClick={start}>{busy ? "Starting…" : "Start live session"}</button> : <>
      <div className="line">
        <span className="fit-pill" data-kind={status.kind} role="status">{pill(status)}</span>
        {offline && <button className="accent" onClick={() => status.reason === "expired" ? start() : void open(created)}>
          {status.reason === "expired" ? "Start new session" : "Reconnect"}</button>}
      </div>
      {without && <p>{without.replace("unable · ", "")}</p>}
      {joined && !taken && <button onClick={edit}>Take over</button>}
      {taken && <p role="status">You have the tree. The AI can look, but nothing it sends changes it.</p>}
      {showSetup && <>
        <div className="fit-code">
          <span>Session code</span>
          <strong>{created.sessionCode}</strong>
          <Copy text={created.sessionCode} label="Copy session code"/>
        </div>
        <div className="fit-field">
          <span>MCP URL</span>
          <code>{url}</code>
          <Copy text={url} label="Copy MCP URL"/>
        </div>
        <Copy className="accent" text={prompt(created.sessionCode, url, studio.draft.draft.notes)}>Copy prompt for Claude / ChatGPT</Copy>
        <details>
          <summary>How to add the MCP URL</summary>
          <ul>
            <li><strong>Claude.ai</strong> Settings → Connectors → Add custom connector, paste the URL.</li>
            <li><strong>ChatGPT</strong> Settings → Apps &amp; Connectors → Advanced → Developer mode, then Create with the URL and no authentication.</li>
            <li><strong>Claude Code</strong> <code>claude mcp add --transport http telperion {url}</code></li>
            <li><strong>Codex</strong> add to <code>~/.codex/config.toml</code>:
              <pre>{`[mcp_servers.telperion]\nurl = "${url}"`}</pre></li>
            <li><strong>Cursor</strong> Settings → MCP → Add, with <code>{`{"url": "${url}"}`}</code></li>
          </ul>
        </details>
      </>}
      <button onClick={stop}>Disconnect</button>
    </>}
    {error && <p role="alert">{error}</p>}
  </section>;
}
