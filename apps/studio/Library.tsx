/// <reference types="vite/client" />
import { useEffect, useRef, useState, type FormEvent } from "react";
import { PRESETS } from "telperion";
import { CORE_VERSION, PARAMETERS_REVISION } from "telperion/internal/parameters";
import { toFamily } from "@telperion/render/family";
import type { GrowerParams } from "@telperion/render/params";
import { libraryJob, libraryTree } from "./trees";
import { Portrait } from "./Portrait";
import "./library.css";

type Card = {
  id: string; common_name: string; scientific_name: string; tags: string[];
  tier: string; author: string; thumb_key?: string;
};
const builtins: Card[] = PRESETS.map(({ id, name }) => ({
  id, common_name: name, scientific_name: "", tags: [id], tier: "official", author: "Telperion",
}));

function Browser({ select }: { select(params: GrowerParams): void }) {
  const [q, search] = useState("");
  const [tier, filter] = useState("");
  const [tag, choose] = useState("");
  const [cards, show] = useState<Card[]>([]);
  const [offline, fallback] = useState(false);
  const [cursor, next] = useState("");
  const [more, page] = useState("");
  const [pending, loading] = useState(false);
  const [notice, tell] = useState("");
  const job = useRef<AbortController | null>(null);
  useEffect(() => () => job.current?.abort(), []);
  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;
    const timer = setTimeout(async () => {
      try {
        const response = await fetch("/api/trees?" + new URLSearchParams({ q, tag, tier, cursor }), { signal });
        if (!response.ok) throw Error();
        const result = await response.json();
        if (signal.aborted) return;
        if (!Array.isArray(result.cards)) throw Error();
        show(old => cursor ? old.concat(result.cards) : result.cards);
        page(result.cursor || "");
        fallback(false);
      } catch {
        if (signal.aborted) return;
        fallback(true);
        page("");
        show(builtins.filter(c => tier !== "community" && (!tag || c.tags.includes(tag)) &&
          c.common_name.toLowerCase().includes(q.toLowerCase())));
      }
    }, 180);
    return () => { clearTimeout(timer); controller.abort(); };
  }, [q, tier, tag, cursor]);

  async function open(card: Card) {
    const task = job.current = new AbortController();
    tell("Opening " + card.common_name + "…");
    loading(true);
    try {
      const { params } = await libraryTree("?tree=" + card.id, task.signal);
      if (!task.signal.aborted) select(params);
    } catch (error) { tell((error as Error).message); }
    finally { loading(false); }
  }
  const tags = new Set([tag, ...cards.flatMap(c => c.tags)].filter(Boolean));
  return <>
    <input type="search" aria-label="Search trees" placeholder="Search by name or author" value={q}
      onChange={e => { search(e.target.value); next(""); }}/>
    <div className="line">{["", "official", "community"].map(t =>
      <button key={t} aria-pressed={tier === t} onClick={() => { filter(t); next(""); choose(""); }}>
        {t ? t[0].toUpperCase() + t.slice(1) : "All"}</button>)}</div>
    <div className="line tags">{[...tags].map(t => <button key={t} aria-pressed={t === tag}
      onClick={() => { choose(t === tag ? "" : t); next(""); }}>{t}</button>)}</div>
    {offline && <p>Library offline · Only built-in trees are available.</p>}
    {notice && <p role="status">{notice}</p>}
    <div className="shelf">{cards.map(c => <button key={c.id} disabled={pending} onClick={() => open(c)}>
      {c.thumb_key ? <img src={"/api/thumbs/" + c.thumb_key} alt=""/> :
        <Portrait tree={PRESETS.find(t => t.id === c.id)!}/>}
      <strong>{c.common_name}</strong>
      <span>{c.scientific_name || (c.tier === "official" ? "Official" : c.author)}</span>
    </button>)}</div>
    {!cards.length && <p>No matching trees.</p>}
    {more && <button onClick={() => next(more)}>Load more</button>}
  </>;
}

type Widget = { render(el: HTMLElement, options: object): string; remove(id: string): void };
declare global { interface Window { turnstile?: Widget } }
const sitekey = import.meta.env.VITE_TURNSTILE_SITE_KEY;

function Publish({ params }: { params: GrowerParams }) {
  const panel = useRef<HTMLDivElement>(null);
  const [token, verify] = useState("");
  const [attempt, reset] = useState(0);
  const [notice, tell] = useState("");
  const [link, share] = useState("");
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
    const data = new FormData(event.currentTarget);
    const field = (key: string) => String(data.get(key) ?? "").trim();
    const family = toFamily(params);
    sending(true);
    tell("Drawing your portrait…");
    try {
      const { blob, buildMs } = await libraryJob(family, true);
      const json = new Blob([JSON.stringify({
        family, seed: params.seed, age: family.age, core_version: CORE_VERSION, params_revision: PARAMETERS_REVISION,
        common_name: field("name"), scientific_name: field("species"), author: field("author"),
        licence: field("licence"), tags: field("tags").split(",").map(t => t.trim()).filter(Boolean),
        summary: "", provenance: { notes: field("notes"), sources: field("urls").split(/\s+/).filter(Boolean), citations: {} },
        metrics: { buildMs },
      })]);
      tell("Publishing…");
      const response = await fetch("/api/trees", { method: "POST", body: new Blob([json, blob]),
        headers: { "X-Tree-Bytes": String(json.size), "X-Turnstile-Token": token } });
      if (!response.headers.get("content-type")?.includes("application/json")) throw Error("Publishing is offline.");
      const result = await response.json();
      if (!response.ok) throw Error(result.error);
      share(new URL(result.url, location.origin).href);
      tell("");
    } catch (error) {
      tell((error as Error).message);
      verify("");
      reset(n => n + 1);
    } finally { sending(false); }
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
    <label>Common name<input name="name" required maxLength={80} defaultValue={params.libraryName}/></label>
    <label>Scientific name (optional)<input name="species" maxLength={120}/></label>
    <label>Tags (comma separated)<input name="tags" placeholder="oak, deciduous"/></label>
    <label>Author handle<input name="author" required maxLength={64}/></label>
    <label>Licence<input name="licence" required maxLength={80} placeholder="e.g. CC BY 4.0"/></label>
    <label>Research notes and attribution (optional)<input name="notes" maxLength={4096}/></label>
    <label>Reference URLs (space separated)<input name="urls" placeholder="https://…"/></label>
    <div ref={panel}/>
    {notice && <p role="status">{notice}</p>}
    <button className="accent" disabled={pending || !!sitekey && !token}>Publish to Library</button>
  </form>;
}

export function Library({ params, select }: { params: GrowerParams; select(params: GrowerParams): void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [mode, set] = useState("");
  const open = (mode: string) => { set(mode); dialog.current!.showModal(); };
  return <>
    <div className="line library-actions">
      <button onClick={() => open("Tree library")}>Library</button>
      <button className="accent" onClick={() => open("Publish to Library")}>Publish to Library</button>
    </div>
    <dialog className="library" ref={dialog} aria-label={mode} onClose={() => set("")}>
      <div className="line"><h2>{mode}</h2><button onClick={() => dialog.current!.close()}>Close</button></div>
      {mode === "Tree library" && <Browser select={p => { dialog.current!.close(); select(p); }}/>}
      {mode === "Publish to Library" && <Publish params={params}/>}
    </dialog>
  </>;
}
