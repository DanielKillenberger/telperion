import { useEffect, useRef, useState } from "react";
import { PRESETS } from "telperion";
import { toFamily } from "@telperion/render/family";
import { FIND, isMark } from "../../library/claim";
import { LICENCE } from "../../library/schema";
import type { GrowerParams } from "@telperion/render/params";
import { AddTree, reads, type Typed } from "./AddTree";
import { maker, origin } from "./add-tree";
import { Icon } from "./Dock";
import { draftFor, EMPTY, fields, type DraftState } from "./fit/draft";
import { append, merge, newer, newest, OVERLAP_MS, retry, watch, type Card, type Summary } from "./library-live";
import { day } from "./explore/session";
import type { Fields } from "./publish";
import { libraryTree } from "./trees";
import { Portrait } from "./Portrait";
import "./library.css";

const builtins: Card[] = PRESETS.map(({ id, name }) => ({
  id, common_name: name, scientific_name: "", tags: [id], tier: "official", author: "Telperion",
}));

/** An official card's picture is drawn from the preset this build ships. */
export function OfficialPortrait({ id }: { id: string }) {
  const tree = PRESETS.find(preset => preset.id === id);
  return tree ? <Portrait tree={tree}/> : <span className="portrait" aria-hidden="true">···</span>;
}

/** The link to a tree just added, and the one button that copies it. */
function Added({ url }: { url: string }) {
  const [said, tell] = useState("");
  return <div className="added" role="status">
    <p><strong>Your tree is in the library.</strong>
      <span>{said || "Send the link to a friend: it opens this tree."}</span></p>
    <button className="accent" onClick={() => navigator.clipboard.writeText(url)
      .then(() => tell("Link copied."), () => tell("Select the link and copy it."))}>Copy link</button>
    {said.startsWith("Select") && <input aria-label="Link to your tree" readOnly value={url} onFocus={e => e.target.select()}/>}
  </div>;
}

function Browser({ select, mine, make, report, first, explore }: {
  select(params: GrowerParams): void;
  /** The tree this visit added, marked as new. */
  mine?: string;
  make(): void;
  report(): void;
  /** The shelf it opens on. */
  first: "" | "found";
  /** To the sheet of trees nobody has claimed. */
  explore(): void;
}) {
  const [q, search] = useState("");
  const [shelf, filter] = useState<string>(first);
  const [picked, choose] = useState("");
  // Finds stand on a shelf of their own, which the library keeps under a tag.
  const found = shelf === "found", tier = found ? "" : shelf, tag = found ? FIND : picked;
  const [cards, show] = useState<Card[]>([]);
  const [fetching, wait] = useState(true);
  const [offline, fallback] = useState(false);
  const [cursor, next] = useState("");
  const [more, page] = useState("");
  const [pending, loading] = useState(false);
  const [notice, tell] = useState("");
  // The Library's whole count, and a turn that reloads the first page.
  const [counts, count] = useState<Summary | null>(null);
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
      const held = (at: typeof now) => view.current.tag === FIND ? at.finds ?? 0 : at.total;
      count(now);
      const { q, tag, tier, cards, offline, fetching, more } = view.current;
      if (fetching) throw Error("A page is being read");
      // An unreachable Library is asked again on its own timer, below.
      if (offline) throw Error("The Library is offline");
      // The page read again for this revision arrived: it is at least as new as the summary.
      if (reloading === now.revision) { reloading = ""; return; }
      // Trees were removed: read the first page again.
      const fewer = before ? held(now) < held(before) : !q && (!tag || tag === FIND) && !tier && !more && held(now) < cards.length;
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
        const response = await fetch("/api/trees?" + new URLSearchParams({ q, tag, tier, cursor, limit: "48" }), { signal });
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
    }, cursor ? 0 : 180);
    return () => { clearTimeout(timer); controller.abort(); };
  }, [q, tier, tag, cursor, turn]);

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
  const tags = new Set(found ? [] : [tag, ...cards.flatMap(c => c.tags)].filter(t => t && !isMark(t)));
  const total = counts && (found ? counts.finds ?? 0 : counts.total);
  const waiting = !offline && total === 0 && !q && !picked && !tier;
  // The next page is asked for before the last cards come into view.
  const end = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!more || fetching) return;
    const ahead = new IntersectionObserver(([at]) => { if (at.isIntersecting) next(more); },
      { root: end.current!.parentElement, rootMargin: "1200px" });
    ahead.observe(end.current!);
    return () => ahead.disconnect();
  }, [more, fetching]);
  return <>
    <div className="find">
      <input type="search" aria-label="Search trees" placeholder="Search trees…" value={q}
        onChange={e => { search(e.target.value); next(""); }}/>
      <div className="tiers">{["", "official", "community", "found"].map(t =>
        <button key={t} aria-pressed={shelf === t} onClick={() => { if (t === shelf) return; filter(t); next(""); choose(""); show([]); }}>
          {t ? t[0].toUpperCase() + t.slice(1) : "All"}</button>)}</div>
      {total !== null && !offline && <span className="count" role="status" aria-label="Trees in the library">
        <b>{total}</b> {total === 1 ? "tree" : "trees"}</span>}
      <button className="yours" onClick={make}>Add yours</button>
    </div>
    <div className="hall">
      {(tags.size > 1 || tag) && <div className="line tags">{[...tags].map(t => <button key={t} aria-pressed={t === tag}
        onClick={() => { choose(t === tag ? "" : t); next(""); }}>{t}</button>)}</div>}
      {offline && <p>Library offline · Only built-in trees are available.</p>}
      {notice && <p role="status">{notice}</p>}
      {waiting && !fetching && <p className="empty" role="status">
        <strong>{found ? "Nobody has claimed a tree yet" : "The library is empty"}</strong>
        <span>{found ? "The trees people find and name stand here." : "The first tree in it could be yours."}</span></p>}
      {!fetching && !cards.length && !waiting && <p>No matching trees.</p>}
      <div className="shelf">{cards.map(c => <button key={c.id} disabled={pending} className={c.id === mine ? "mine" : undefined} onClick={() => open(c)}>
        {c.id === mine && <em>New</em>}
        {c.thumb_key ? <img src={"/api/thumbs/" + c.thumb_key} alt="" loading="lazy" decoding="async"/> :
          <OfficialPortrait id={c.id}/>}
        <strong>{c.common_name}</strong>
        {c.scientific_name && <span>{c.scientific_name}</span>}
        <span>{found ? `Found by ${c.author}${c.created_at ? ", " + day(c.created_at) : ""}` : c.tier === "official" ? "Official" : c.author}</span>
        {found && <span>A find, not a species</span>}
      </button>)}
        {found && !fetching && !more && <div className="next">
          <strong>Find one yourself</strong>
          <p>Most of the space between the known trees nobody has looked at yet. Open the sheet, and claim a tree that has no name.</p>
          <div className="line"><button className="accent" onClick={explore}><Icon name="leaf"/>Explore</button></div>
        </div>}
        {!found && (!fetching || !!cards.length) && !more && <div className="next">
          <strong>Add yours, explore with me</strong>
          <p>The species we know are only landmarks, and most of the space between them nobody has looked at yet. Explore it, with your own AI if you like, and add the tree you found or the species you made.</p>
          <p>Some trees cannot be grown yet. Did you try one, and something stops it? Tell us what: a setting that is not there, does the wrong thing or stops too early. We test it, and what is really missing goes on our list. It may wait there for a while.</p>
          <div className="line"><button className="accent" onClick={make}><Icon name="grow"/>Make a tree</button>
            <button onClick={report}>Tell us what stops it</button></div>
        </div>}
      </div>
      {fetching && !cards.length && <p>Searching…</p>}
      {more && <button ref={end} disabled={fetching} onClick={() => next(more)}>Load more</button>}
    </div>
  </>;
}

/** The library's part of the Trees tab: whose tree this is, and the way in.
 *  `add` offers the form too, where the page's own button is out of sight. */
export function LibraryCard({ params, open, add }: { params: GrowerParams; open(mode: LibraryMode): void; add: boolean }) {
  const info = params.library;
  return <section className="panel-section" aria-label="Community Library">
    <div className="panel-section-head">
      <h2>Community Library</h2>
    </div>
    <p className="section-note">Trees people made or found here. Add yours.</p>
    {info && <details className="source">
      <summary>{info.name} · {info.author} · {info.licence}</summary>
      {info.provenance.notes && <p>{info.provenance.notes}</p>}
      {info.provenance.sources.map((url, i) => <p key={i}><a href={url} target="_blank" rel="noreferrer">{url}</a></p>)}
      {Object.entries(info.provenance.citations).map(([row, text]) => <p key={row}>{row} · {text}</p>)}
    </details>}
    <div className="line library-actions">
      <button onClick={() => open("browse")}>Browse Library</button>
      {add && <button className="accent" onClick={() => open("add")}>Add to library</button>}
    </div>
  </section>;
}

/** `found` is browsing that opens on the shelf of finds. */
export type LibraryMode = "browse" | "found" | "add";

/** Why the tree on the canvas cannot be added as it stands, and the way on. */
export interface Hold { say: string; act?: string; run?(): void }

/** The library over the Studio: its shelf, or the form that adds this tree to
    it. `citations` are the sources the Fit timeline holds for the rows its
    current step moved, published with the tree as its row citations. `ask`
    counts an AI client's requests for the form, which starts it afresh. */
export function LibraryDialog({ mode, open, close, params, citations, draft, ask, blend, hold, session, make, report, explore, select, keep }: {
  mode: LibraryMode | null;
  open(mode: LibraryMode): void;
  close(): void;
  params: GrowerParams;
  citations: Record<string, string>;
  draft: DraftState;
  ask: number;
  /** The species of the blend on the canvas. */
  blend: string[] | null;
  hold: Hold | null;
  /** Whether an AI client or a fit still works on the draft's tree. */
  session: boolean;
  /** Where the last tile leads: to making a tree, or to saying which one cannot be made. */
  make(): void;
  report(): void;
  explore(): void;
  select(params: GrowerParams): void;
  /** The tree on the canvas is the library's now, under this name. */
  keep(params: GrowerParams): void;
}) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [locked, lock] = useState(false);
  const [typed, type] = useState<Partial<Typed>>({});
  const [added, setAdded] = useState("");
  const [mine, setMine] = useState(draft.draft.published?.id);
  useEffect(() => {
    const at = dialog.current!;
    if (mode && !at.open) at.showModal();
    if (!mode && at.open) at.close();
    if (!mode) setAdded("");
  }, [mode]);
  // What an AI client or the AI Fit tab writes later wins over what stood here.
  const given = draft.draft;
  const before = useRef(given);
  useEffect(() => {
    const was = reads(fields(before.current, {})), is = reads(fields(given, {}));
    before.current = given;
    type(held => Object.fromEntries(Object.entries(held).filter(([at]) => was[at as keyof Typed] === is[at as keyof Typed])));
  }, [given]);
  // A tree an AI client adds while the form is open ends the form too.
  const last = useRef(given.published?.id);
  useEffect(() => {
    const now = given.published;
    if (now?.id === last.current) return;
    last.current = now?.id;
    setMine(now?.id);
    if (now && mode === "add") { setAdded(now.url); open("browse"); }
  }, [given.published, mode, open]);

  // The draft is the fitted tree's; a blend has its own name and no research yet.
  const known = blend ? fields({ ...EMPTY, ...maker() }, {}, origin(params, blend)) : fields(draftFor(given, params), citations, origin(params, null));
  const title = mode === "add" ? "Add your tree to the library" : "Community Library";
  return <dialog className={mode && mode !== "add" ? "library wide" : "library"} ref={dialog} aria-label={title}
    onCancel={event => { if (locked) event.preventDefault(); }} onClose={close}>
    <div className="line"><h2>{title}</h2><button disabled={locked} onClick={() => dialog.current!.close()}>Close</button></div>
    {mode && mode !== "add" && <>
      {added && <Added url={added}/>}
      <Browser mine={mine} first={mode === "found" ? "found" : ""} explore={() => { close(); explore(); }} select={next => { close(); select(next); }}
        make={make} report={report}/>
    </>}
    {mode === "add" && hold && <>
      <p className="plain" role="status">{hold.say}</p>
      {hold.run && <button className="accent" onClick={hold.run}>{hold.act}</button>}
    </>}
    {mode === "add" && !hold && <AddTree key={ask} params={params} known={known} typed={typed} type={type}
      lock={lock} added={(published, sent) => {
        const { common_name, author, notes, sources, citations } = sent;
        type({});
        setMine(published.id);
        setAdded(published.url);
        open("browse");
        // The names belong to the tree that has them. The next one starts with only its
        // maker, and a tree still being fitted keeps what it was added with. Its timeline
        // keeps its own citations, which follow each row's next change.
        if (!session) draft.set({ ...EMPTY, ...maker(), published });
        else if (!blend) draft.set({ ...sent, citations: given.citations, published, made: given.made });
        keep({ ...params, blend: undefined, preset: toFamily(params), library: { id: published.id, name: common_name, author, licence: LICENCE, provenance: { notes, sources, citations } } });
      }}/>}
  </dialog>;
}
