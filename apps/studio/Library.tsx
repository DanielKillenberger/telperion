/// <reference types="vite/client" />
import { useEffect, useRef, useState, type FormEvent, type MutableRefObject } from "react";
import { PRESETS, type TreePreset } from "telperion";
import type { GrowerParams } from "@telperion/render/params";
import { fields, type DraftState } from "./fit/draft";
import { append, merge, newer, newest, OVERLAP_MS, retry, watch, type Card } from "./library-live";
import { publish } from "./publish";
import type { ThumbnailCapture } from "./thumbnail";
import { libraryTree } from "./trees";
import { Portrait } from "./Portrait";
import "./library.css";

const builtins: Card[] = PRESETS.map(({ id, name }) => ({
  id, common_name: name, scientific_name: "", tags: [id], tier: "official", author: "Telperion",
}));

// The frozen seed may predate this Studio build.
function OfficialPortrait({ card, offline }: { card: Card; offline: boolean }) {
  const [sample, set] = useState<TreePreset>();
  useEffect(() => {
    if (offline) return;
    const task = new AbortController();
    fetch("/api/trees/" + card.id, { signal: task.signal })
      .then(response => response.ok ? response.json() : Promise.reject())
      .then(({ family_json }) => set({ ...family_json, id: card.id, name: card.common_name, note: "" }))
      .catch(() => set(undefined));
    return () => task.abort();
  }, [offline, card.id, card.common_name]);
  const tree = offline ? PRESETS.find(t => t.id === card.id) : sample;
  return tree ? <Portrait tree={tree}/> : <span className="portrait" aria-hidden="true">···</span>;
}

function Browser({ select }: { select(params: GrowerParams, id?: string): void }) {
  const [q, search] = useState("");
  const [tier, filter] = useState("");
  const [tag, choose] = useState("");
  const [cards, show] = useState<Card[]>([]);
  const [fetching, wait] = useState(true);
  const [offline, fallback] = useState(false);
  const [cursor, next] = useState("");
  const [more, page] = useState("");
  const [pending, loading] = useState(false);
  const [notice, tell] = useState("");
  // The Library's whole count, and a turn that reloads the first page.
  const [total, count] = useState<number | null>(null);
  const [turn, reload] = useState(0);
  const job = useRef<AbortController | null>(null);
  useEffect(() => () => job.current?.abort(), []);
  // What the watcher reads when the Library changes, without restarting it.
  const view = useRef({ q, tag, tier, cards, offline, fetching, more });
  view.current = { q, tag, tier, cards, offline, fetching, more };
  useEffect(() => {
    const task = new AbortController();
    // The revision whose first page is being read again.
    let reloading = "";
    // A throw leaves the revision unseen, so the watcher offers it again on its next tick.
    const stop = watch(async (now, before) => {
      count(now.total);
      const { q, tag, tier, cards, offline, fetching, more } = view.current;
      if (fetching) throw Error("A page is being read");
      // An unreachable Library is asked again on its own timer, below.
      if (offline) throw Error("The Library is offline");
      // The page read again for this revision arrived: it is at least as new as the summary.
      if (reloading === now.revision) { reloading = ""; return; }
      // Trees were removed: read the first page again.
      const fewer = before ? now.total < before.total : !q && !tag && !tier && !more && now.total < cards.length;
      if (fewer) {
        reloading = now.revision;
        next("");
        reload(n => n + 1);
        throw Error("Reading the Library again");
      }
      const fresh = await newer({ q, tag, tier }, newest(cards) - OVERLAP_MS, task.signal);
      const same = view.current;
      if (same.q !== q || same.tag !== tag || same.tier !== tier || same.fetching) throw Error("The view moved");
      show(held => merge(held, fresh, !!more));
    });
    return () => { task.abort(); stop(); };
  }, []);
  // A page that could not be read is asked for again from the first, whether
  // or not the Library changes meanwhile, until one arrives.
  useEffect(() => {
    if (offline) return retry(() => { next(""); reload(n => n + 1); }, () => view.current.fetching);
  }, [offline]);
  useEffect(() => {
    wait(true);
    const controller = new AbortController();
    const { signal } = controller;
    const timer = setTimeout(async () => {
      try {
        const response = await fetch("/api/trees?" + new URLSearchParams({ q, tag, tier, cursor }), { signal });
        if (!response.ok) throw Error();
        const result = await response.json();
        if (signal.aborted) return;
        if (!Array.isArray(result.cards)) throw Error();
        show(old => cursor ? append(old, result.cards) : result.cards);
        page(result.cursor || "");
        fallback(false);
      } catch {
        if (signal.aborted) return;
        fallback(true);
        page("");
        show(builtins.filter(c => tier !== "community" && (!tag || c.tags.includes(tag)) &&
          c.common_name.toLowerCase().includes(q.toLowerCase())));
      }
      finally { if (!signal.aborted) wait(false); }
    }, 180);
    return () => { clearTimeout(timer); controller.abort(); };
  }, [q, tier, tag, cursor, turn]);

  async function open(card: Card) {
    const task = job.current = new AbortController();
    tell("Opening " + card.common_name + "…");
    loading(true);
    try {
      const { params } = await libraryTree("?tree=" + card.id, task.signal);
      if (!task.signal.aborted) select(params, card.id);
    } catch (error) { tell((error as Error).message); }
    finally { loading(false); }
  }
  const tags = new Set([tag, ...cards.flatMap(c => c.tags)].filter(Boolean));
  const waiting = !offline && total === 0 && !q && !tag && !tier;
  return <>
    <div className="line find">
      <input type="search" aria-label="Search trees" placeholder="Search species…" value={q}
        onChange={e => { search(e.target.value); next(""); }}/>
      {total !== null && !offline && <span className="count" role="status" aria-label="Species in the Library">
        <b>{total}</b> species</span>}
    </div>
    <div className="line">{["", "official", "community"].map(t =>
      <button key={t} aria-pressed={tier === t} onClick={() => { filter(t); next(""); choose(""); }}>
        {t ? t[0].toUpperCase() + t.slice(1) : "All"}</button>)}</div>
    <div className="line tags">{[...tags].map(t => <button key={t} aria-pressed={t === tag}
      onClick={() => { choose(t === tag ? "" : t); next(""); }}>{t}</button>)}</div>
    {offline && <p>Library offline · Only built-in trees are available.</p>}
    {notice && <p role="status">{notice}</p>}
    <div className="shelf">{cards.map(c => <button key={c.id} disabled={pending} onClick={() => open(c)}>
      {c.thumb_key ? <img src={"/api/thumbs/" + c.thumb_key} alt="" loading="lazy" decoding="async"/> :
        <OfficialPortrait card={c} offline={offline}/>}
      <strong>{c.common_name}</strong>
      {c.scientific_name && <span>{c.scientific_name}</span>}
      <span>{c.tier === "official" ? "Official" : c.author}</span>
    </button>)}</div>
    {fetching && !cards.length && <p>Searching…</p>}
    {!fetching && !cards.length && (waiting ? <div className="empty" role="status">
      <strong>The Library is empty</strong>
      <span>Ready and waiting. A species appears here the moment it is published.</span>
    </div> : <p>No matching trees.</p>)}
    {more && !fetching && <button onClick={() => next(more)}>Load more</button>}
  </>;
}

type Widget = { render(el: HTMLElement, options: object): string; remove(id: string): void };
declare global { interface Window { turnstile?: Widget } }
const sitekey = import.meta.env.VITE_TURNSTILE_SITE_KEY;
/** Whether publishing asks the person for Turnstile's human check. */
export const humanCheck = !!sitekey;

function Publish({ params, citations, draft, locked, lock, captureThumbnail }: {
  params: GrowerParams; citations: Record<string, string>; draft: DraftState; locked: boolean; lock(pending: boolean): void;
  captureThumbnail?: (signal: AbortSignal, params: GrowerParams) => Promise<ThumbnailCapture>;
}) {
  const filled = fields(draft.draft, citations);
  const job = useRef<AbortController | null>(null);
  useEffect(() => () => job.current?.abort(), []);
  const panel = useRef<HTMLDivElement>(null);
  const [token, verify] = useState("");
  const [attempt, reset] = useState(0);
  const [notice, tell] = useState("");
  const [shared, share] = useState("");
  // A tree an AI client publishes while this form is open ends the form too.
  const [before] = useState(draft.draft.published);
  const link = shared || (draft.draft.published !== before ? draft.draft.published?.url ?? "" : "");
  const [pending, sending] = useState(false);
  useEffect(() => {
    if (!sitekey || link) return;
    const script = document.createElement("script");
    let id: string;
    const mount = () => {
      id = window.turnstile!.render(panel.current!, {
        sitekey, callback: verify, "expired-callback": () => verify(""), size: "flexible",
      });
    };
    if (window.turnstile) mount();
    else {
      script.src = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
      script.onload = mount;
      script.onerror = () => tell("Cannot load Turnstile. Check your connection.");
      document.head.append(script);
    }
    return () => {
      script.onload = null;
      script.remove();
      if (id) window.turnstile?.remove(id);
    };
  }, [attempt, link]);

  async function send(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (pending) return;
    const task = job.current = new AbortController();
    const data = new FormData(event.currentTarget);
    const field = (key: string) => String(data.get(key) ?? "").trim();
    sending(true);
    lock(true);
    try {
      const published = await publish(params, {
        ...filled, common_name: field("name"), scientific_name: field("species"), author: field("author"),
        licence: field("licence"), tags: field("tags").split(",").map(t => t.trim()).filter(Boolean),
        notes: field("notes"), sources: field("urls").split(/\s+/).filter(Boolean),
      }, token, task.signal, {
        drawing: () => tell("Drawing your portrait…"),
        capture: captureThumbnail,
      });
      draft.set({ ...draft.current(), published });
      share(published.url);
      tell("");
    } catch (error) {
      tell((error as Error).message);
      verify("");
      reset(n => n + 1);
    } finally { sending(false); lock(false); }
  }
  if (link) return <>
    <p>Your tree is live.</p>
    <input aria-label="Public link" readOnly value={link} onFocus={e => e.target.select()}/>
    <button className="accent" onClick={() => navigator.clipboard.writeText(link)
      .then(() => tell("Link copied."), () => tell("Select the link to copy it manually."))}>Copy link</button>
    <p role="status">{notice}</p>
  </>;
  return <form onSubmit={send}>
    <p>Anyone can open this tree and see your attribution. Studio generates the portrait automatically.</p>
    <label>Common name<input name="name" required maxLength={80} defaultValue={filled.common_name || params.library?.name}/></label>
    <label>Scientific name (optional)<input name="species" maxLength={120} defaultValue={filled.scientific_name}/></label>
    <label>Tags (comma separated)<input name="tags" placeholder="oak, deciduous" defaultValue={filled.tags.join(", ")}/></label>
    <label>Author handle<input name="author" required maxLength={64} defaultValue={filled.author}/></label>
    <label>Licence<input name="licence" required maxLength={80} placeholder="e.g. CC BY 4.0" defaultValue={filled.licence}/></label>
    <label>Research notes and attribution (optional)<textarea name="notes" maxLength={4096} defaultValue={filled.notes}/></label>
    <label>Reference URLs (space separated)<input name="urls" placeholder="https://…" defaultValue={filled.sources.join(" ")}/></label>
    {!!Object.keys(filled.citations).length && <p>Row citations: {Object.keys(filled.citations).join(", ")}</p>}
    <div ref={panel}/>
    {notice && <p role="status">{notice}</p>}
    <button className="accent" disabled={pending || locked || !!sitekey && !token}>Publish to Library</button>
  </form>;
}

/** `citations` are the sources the Fit timeline holds for the rows its
    current step moved, published with the tree as its row citations. */
/** `ask` counts an AI client's requests to open the filled Publish form;
    `seen` is the last one answered, kept across this panel's remounts. */
export function Library({ params, citations = {}, draft, ask, seen, captureThumbnail, select }: {
  params: GrowerParams; citations?: Record<string, string>; draft?: DraftState;
  ask?: number; seen?: MutableRefObject<number>;
  captureThumbnail?: (signal: AbortSignal, params: GrowerParams) => Promise<ThumbnailCapture>;
  select(params: GrowerParams, id?: string): void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [locked, lock] = useState(false);
  const info = params.library;
  const [mode, set] = useState("");
  const open = (mode: string) => { set(mode); if (!dialog.current!.open) dialog.current!.showModal(); };
  useEffect(() => {
    if (!seen || ask === undefined || ask <= seen.current) return;
    seen.current = ask;
    open("Publish to Library");
  }, [ask, seen]);
  return <section className="panel-section" aria-label="Community Library">
    <div className="panel-section-head">
      <h2>Community Library</h2>
    </div>
    <p className="section-note">Browse shared species or publish your current tree.</p>
    {info && <details className="source">
      <summary>{info.name} · {info.author} · {info.licence}</summary>
      {info.provenance.notes && <p>{info.provenance.notes}</p>}
      {info.provenance.sources.map((url, i) => <p key={i}><a href={url} target="_blank" rel="noreferrer">{url}</a></p>)}
      {Object.entries(info.provenance.citations).map(([row, text]) => <p key={row}>{row} · {text}</p>)}
    </details>}
    <div className="line library-actions">
      <button onClick={() => open("Community Library")}>Browse Library</button>
      <button className="accent" onClick={() => open("Publish to Library")}>Publish to Library</button>
    </div>
    <dialog className="library" ref={dialog} aria-label={mode}
      onCancel={event => { if (locked) event.preventDefault(); }} onClose={() => set("")}>
      <div className="line"><h2>{mode}</h2><button disabled={locked} onClick={() => dialog.current!.close()}>Close</button></div>
      {mode === "Community Library" && <Browser select={(p, id) => { dialog.current!.close(); select(p, id); }}/>}
      {mode === "Publish to Library" && draft && <Publish key={ask} params={params} citations={citations} draft={draft} locked={locked} lock={lock} captureThumbnail={captureThumbnail}/>}
    </dialog>
  </section>;
}
