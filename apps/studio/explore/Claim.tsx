import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import type { GrowerParams } from "@telperion/render/params";
import { FIND } from "../../../library/claim";
import { LICENCES, LICENCE, maker, remember, trouble, type Trouble } from "../add-tree";
import { Field } from "../AddTree";
import { HumanCheck, humanCheck } from "../HumanCheck";
import { publish, Refused, type Fields } from "../publish";
import { fromKept, type Kept } from "./kept";
import type { Find } from "./finds";
import { day, type Claim } from "./session";

/** A dialog that opens with the page and closes itself. */
function useModal(close: () => void) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => { if (!dialog.current!.open) dialog.current!.showModal(); }, []);
  return { ref: dialog, onClose: close, shut: () => dialog.current!.close() };
}

function CopyLink({ url }: { url: string }) {
  const [said, tell] = useState("");
  return <>
    <button className="accent" onClick={() => navigator.clipboard.writeText(url).then(() => tell("Link copied"), () => tell("Copy it from here"))}>
      {said || "Copy its link"}</button>
    {said.startsWith("Copy it") && <input aria-label="Link to your tree" readOnly value={url} onFocus={event => event.target.select()}/>}
  </>;
}

/** Naming a find and standing it in the library: a name, a finder, one button.
 *  Once claimed, the same dialog shows the card it has there. */
export function ClaimDialog({ params, buildMs, picture, close, claimed, taken, browse }: {
  params: GrowerParams;
  buildMs: number;
  /** The tree as it stands on the canvas. */
  picture(): Promise<Blob>;
  close(): void;
  claimed(claim: Claim, fields: Fields): void;
  /** Somebody else was quicker. */
  taken(): void;
  browse(): void;
}) {
  const { ref, onClose, shut } = useModal(close);
  const [blob, setBlob] = useState<Blob | null>(null);
  const [url, setUrl] = useState("");
  const [name, setName] = useState("");
  const [author, setAuthor] = useState(() => maker().author);
  const [token, setToken] = useState("");
  const [round, again] = useState(0);
  const [wrong, setWrong] = useState<Trouble | null>(null);
  const [doing, tell] = useState(false);
  const [done, finish] = useState<(Claim & { url: string }) | null>(null);
  const task = useRef<AbortController | null>(null);
  useEffect(() => {
    let live = true, made = "";
    picture().then(blob => {
      if (!live) return;
      setBlob(blob);
      setUrl(made = URL.createObjectURL(blob));
    }, () => { if (live) setWrong({ at: "send", say: "The picture of this tree could not be made. Close this and try again." }); });
    return () => { live = false; task.current?.abort(); if (made) URL.revokeObjectURL(made); };
  }, []);
  const verify = useCallback((next: string) => {
    setToken(next);
    if (next) setWrong(held => held?.at === "human" ? null : held);
  }, []);

  async function send(event: FormEvent) {
    event.preventDefault();
    if (doing || !blob) return;
    const refuse = (next: Trouble) => {
      setWrong(next);
      requestAnimationFrame(() => ref.current?.querySelector<HTMLElement>("#add-" + next.at)?.focus());
    };
    if (!name.trim()) return refuse({ at: "name", say: "Give the tree a name." });
    if (!author.trim()) return refuse({ at: "author", say: "Write the name to show as its finder." });
    if (humanCheck && !token) return refuse({ at: "human", say: "Finish the human check first, then claim the tree." });
    const fields: Fields = {
      common_name: name.trim(), author: author.trim(), licence: LICENCE, tags: [FIND],
      scientific_name: "", summary: "", notes: "Found in the explorer.", sources: [], citations: {},
    };
    task.current = new AbortController();
    setWrong(null);
    tell(true);
    try {
      const { id, url } = await publish(params, fields, token, task.current.signal, { picture: { blob, buildMs } });
      remember(fields);
      const claim = { id, name: fields.common_name, author: fields.author, at: Date.now() };
      finish({ ...claim, url });
      claimed(claim, fields);
    } catch (error) {
      if (task.current.signal.aborted) return;
      if (error instanceof Refused) {
        setToken("");
        again(n => n + 1);
        if (error.status === 409) { taken(); return refuse({ at: "send", say: "Somebody has just claimed this very tree. Close this to see who." }); }
      }
      refuse(trouble(error));
    } finally { tell(false); }
  }

  const shown = <div className="picture">{url ? <img src={url} alt="The tree you found"/> : "Taking its picture…"}</div>;
  if (done) return <dialog className="library claim-dialog" ref={ref} aria-label="Your find" onClose={onClose}>
    <h2>It has a name now</h2>
    <article className="find-card">
      {shown}
      <h3>{done.name}</h3>
      <p>Found by {done.author}, {day(done.at)}</p>
      <p className="hint">A find, not a species</p>
    </article>
    <p>It stands in the library, on the shelf of trees people found. Its link opens this very tree.</p>
    <div className="line"><CopyLink url={done.url}/><button onClick={() => { shut(); browse(); }}>See it in the library</button><button onClick={shut}>Done</button></div>
  </dialog>;
  return <dialog className="library claim-dialog" ref={ref} aria-label="Claim this tree" onClose={onClose}
    onCancel={event => { if (doing) event.preventDefault(); }}>
    <h2>Claim this tree</h2>
    <p>Nobody has named it yet. You found it, so you may.</p>
    <form onSubmit={send} noValidate>
      {shown}
      <Field label="Its name" at="name" trouble={wrong}>{aria =>
        <input {...aria} value={name} onChange={event => { setName(event.target.value); setWrong(null); }} maxLength={80} placeholder="e.g. Red umbrella" autoComplete="off"/>}</Field>
      <Field label="Found by" at="author" trouble={wrong} hint="Your name or a nickname. Everyone can read it.">{aria =>
        <input {...aria} value={author} onChange={event => { setAuthor(event.target.value); setWrong(null); }} maxLength={64} autoComplete="nickname"/>}</Field>
      {humanCheck && <HumanCheck round={round} verify={verify}/>}
      {(wrong?.at === "human" || wrong?.at === "send") && <p className="trouble" role="alert">{wrong.say}</p>}
      <p className="hint">It goes into the public library at once, and you cannot take it back yourself. {LICENCES[LICENCE].replace("your tree", "it")} ({LICENCE})</p>
      <div className="line"><button type="button" disabled={doing} onClick={shut}>Not now</button>
        <button className="accent" disabled={doing || !blob}>{doing ? "Claiming…" : "Claim it"}</button></div>
    </form>
  </dialog>;
}

/** The finds kept on this device. */
export function KeptDialog({ kept, close, open, drop }: { kept: readonly Kept[]; close(): void; open(find: Find): void; drop(one: Kept): void }) {
  const { ref, onClose, shut } = useModal(close);
  return <dialog className="library" ref={ref} aria-label="Trees you kept" onClose={onClose}>
    <div className="line"><h2>Trees you kept</h2><button onClick={shut}>Close</button></div>
    <p>They are on this device only. Nobody else sees them until you claim one.</p>
    {!kept.length && <p>Open a tree and choose Keep it, and it waits for you here.</p>}
    <div className="kept">{kept.map((one, i) => <div key={one.recipe}>
      <button className="kept-open" aria-label={`Open kept tree ${i + 1}`} onClick={() => { shut(); open(fromKept(one)); }}><img src={one.picture} alt=""/></button>
      <p><span>{day(one.at)}</span><button aria-label={`Let kept tree ${i + 1} go`} onClick={() => drop(one)}>Let go</button></p>
    </div>)}</div>
  </dialog>;
}
