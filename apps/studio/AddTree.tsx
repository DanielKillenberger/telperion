import { useCallback, useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import type { GrowerParams } from "@telperion/render/params";
import { LICENCES, remember, trouble, type Place, type Trouble } from "./add-tree";
import { HumanCheck, humanCheck } from "./HumanCheck";
import { publish, Refused, type Fields } from "./publish";
import type { ThumbnailCapture } from "./thumbnail";

/** What the form's fields read, each as the person sees it. */
export type Typed = Record<"name" | "author" | "licence" | "species" | "tags" | "notes" | "sources", string>;
const MORE: Place[] = ["species", "tags", "notes", "sources"];

/** The form as it stands before anybody types. */
export const reads = (known: Fields): Typed => ({
  name: known.common_name, author: known.author, licence: known.licence, species: known.scientific_name,
  tags: known.tags.join(", "), notes: known.notes, sources: known.sources.join(" "),
});

type Capture = (signal: AbortSignal, params: GrowerParams) => Promise<ThumbnailCapture>;

/** The library's picture of this tree, taken as the form opens and again when
 *  the tree changes or its tab comes to the front. `take` hands over that
 *  picture, or takes one now and says why it cannot. */
function usePicture(params: GrowerParams, capture?: Capture) {
  const [url, show] = useState("");
  const last = useRef<Promise<ThumbnailCapture | null>>(Promise.resolve(null));
  useEffect(() => {
    if (!capture) return;
    const task = new AbortController();
    let made = "", asking = false;
    const draw = () => {
      if (made || asking || document.hidden) return;
      asking = true;
      // One picture at a time: each moves the camera and puts it back.
      last.current = last.current.then(() => capture(task.signal, params)).then(shot => {
        if (!task.signal.aborted) show(made = URL.createObjectURL(shot.blob));
        return shot;
      }, () => null).finally(() => { asking = false; });
    };
    draw();
    document.addEventListener("visibilitychange", draw);
    return () => {
      document.removeEventListener("visibilitychange", draw);
      task.abort();
      last.current = last.current.then(() => null);
      if (made) URL.revokeObjectURL(made);
      show("");
    };
  }, [params, capture]);
  const take = capture && (async (signal: AbortSignal, tree: GrowerParams) => await last.current ?? capture(signal, tree));
  return { url, take };
}

function Field({ label, at, hint, trouble, children }: {
  label: string; at: Place; hint?: ReactNode; trouble: Trouble | null; children(aria: object): ReactNode;
}) {
  const wrong = trouble?.at === at ? trouble.say : "";
  const said = wrong ? `add-${at}-wrong` : hint ? `add-${at}-hint` : undefined;
  return <div className="field">
    <label htmlFor={"add-" + at}>{label}</label>
    {children({ id: "add-" + at, name: at, "aria-invalid": !!wrong, "aria-describedby": said })}
    {wrong && <p className="trouble" role="alert" id={`add-${at}-wrong`}>{wrong}</p>}
    {hint && !wrong && <p className="hint" id={`add-${at}-hint`}>{hint}</p>}
  </div>;
}

/** The three things the library needs, the rest folded away, and one button.
 *  `typed` outlives the form, so closing it loses nothing. */
export function AddTree({ params, known, typed, type, plain, sculpt, lock, capture, added }: {
  params: GrowerParams;
  known: Fields;
  typed: Partial<Typed>;
  type(next: Partial<Typed>): void;
  /** What to say of a tree nobody has changed yet. */
  plain: string | null;
  sculpt(): void;
  lock(pending: boolean): void;
  capture?: Capture;
  added(published: { id: string; url: string }, fields: Fields): void;
}) {
  const now: Typed = { ...reads(known), ...typed };
  const form = useRef<HTMLFormElement>(null);
  const job = useRef<AbortController | null>(null);
  useEffect(() => () => job.current?.abort(), []);
  const [token, setToken] = useState("");
  const picture = usePicture(params, capture);
  const verify = useCallback((next: string) => {
    setToken(next);
    if (next) setWrong(held => held?.at === "human" ? null : held);
  }, []);
  const [round, again] = useState(0);
  const [wrong, setWrong] = useState<Trouble | null>(null);
  const [doing, tell] = useState("");
  const [more, unfold] = useState(false);
  const refuse = (next: Trouble) => {
    setWrong(next);
    if (MORE.includes(next.at)) unfold(true);
    requestAnimationFrame(() => {
      const field = form.current?.querySelector<HTMLElement>("#add-" + next.at);
      field?.focus({ preventScroll: true });
      form.current?.querySelector(".trouble")?.scrollIntoView({ block: "center" });
    });
  };
  const write = (at: keyof Typed) => ({
    value: now[at],
    onChange: (event: { target: { value: string } }) => {
      type({ ...typed, [at]: event.target.value });
      if (wrong?.at === at) setWrong(null);
    },
  });

  async function send(event: FormEvent) {
    event.preventDefault();
    if (doing) return;
    if (!now.name.trim()) return refuse({ at: "name", say: "Give your tree a name." });
    if (!now.author.trim()) return refuse({ at: "author", say: "Write your name, or a nickname, to show under your tree." });
    if (humanCheck && !token) return refuse({ at: "human", say: "Finish the human check first, then add the tree." });
    const task = job.current = new AbortController();
    const fields: Fields = {
      ...known, common_name: now.name.trim(), author: now.author.trim(), licence: now.licence.trim(),
      scientific_name: now.species.trim(), notes: now.notes.trim(),
      tags: now.tags.split(",").map(tag => tag.trim()).filter(Boolean), sources: now.sources.split(/\s+/).filter(Boolean),
    };
    setWrong(null);
    tell("Taking your tree's picture…");
    lock(true);
    try {
      const published = await publish(params, fields, token, task.signal, { capture: picture.take });
      remember(fields);
      added(published, fields);
    } catch (error) {
      if (task.signal.aborted) return;
      // Only an answered or lost post spends the check; anything earlier keeps it.
      if (error instanceof Refused) { setToken(""); again(n => n + 1); }
      refuse(trouble(error));
    } finally { tell(""); lock(false); }
  }

  const licences = now.licence in LICENCES ? Object.keys(LICENCES) : [now.licence, ...Object.keys(LICENCES)];
  const summary = [now.species, now.tags].filter(Boolean).join(" · ");
  return <form className="add-tree" ref={form} onSubmit={send} noValidate>
    {plain && <p className="plain">{plain}{" "}
      <button type="button" onClick={sculpt}>Change its shape</button></p>}
    {capture && <div className="picture">{picture.url ? <img src={picture.url} alt="Your tree"/> : "Drawing…"}</div>}
    <Field label="Name of your tree" at="name" trouble={wrong}>{aria =>
      <input {...aria} {...write("name")} maxLength={80} placeholder="e.g. Crooked garden birch" autoComplete="off"/>}</Field>
    <Field label="Your name" at="author" trouble={wrong} hint="Shown under your tree. A nickname is fine.">{aria =>
      <input {...aria} {...write("author")} maxLength={64} autoComplete="nickname"/>}</Field>
    <Field label="Licence" at="licence" trouble={wrong} hint={LICENCES[now.licence] ?? "The licence your tree was given in its draft."}>{aria =>
      <select {...aria} {...write("licence")}>{licences.map(name => <option key={name}>{name}</option>)}</select>}</Field>
    <details open={more} onToggle={event => unfold(event.currentTarget.open)}>
      <summary>More about this tree <span>(optional)</span>{summary && !more && <small>{summary}</small>}</summary>
      <Field label="Scientific name" at="species" trouble={wrong}>{aria =>
        <input {...aria} {...write("species")} maxLength={120} placeholder="e.g. Betula pendula"/>}</Field>
      <Field label="Tags, with commas between them" at="tags" trouble={wrong}>{aria =>
        <input {...aria} {...write("tags")} placeholder="birch, garden, old"/>}</Field>
      <Field label="Notes" at="notes" trouble={wrong}>{aria =>
        <textarea {...aria} {...write("notes")} maxLength={4096}/>}</Field>
      <Field label="Web addresses of your sources" at="sources" trouble={wrong}>{aria =>
        <input {...aria} {...write("sources")} placeholder="https://…" inputMode="url"/>}</Field>
      {!!Object.keys(known.citations).length && <p className="hint">Sources for single parameters: {Object.keys(known.citations).join(", ")}</p>}
    </details>
    {humanCheck && <HumanCheck round={round} verify={verify}/>}
    {(wrong?.at === "human" || wrong?.at === "send") && <p className="trouble" role="alert">{wrong.say}{wrong.at === "send" && " What you typed stays here."}</p>}
    <button className="accent" disabled={!!doing}>{doing || "Add to library"}</button>
    <p className="hint">Everyone can see it at once, and you cannot take it back yourself.</p>
  </form>;
}
