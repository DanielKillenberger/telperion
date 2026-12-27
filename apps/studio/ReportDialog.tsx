import { useEffect, useRef, useState } from "react";
import { BOX, REASONS } from "../../workers/mcp/src/form";
import { Field } from "./AddTree";
import { ASKS, broken, report, TREE_MAX, wish, WRONG_MAX, type Seen, type Words } from "./report";

const EMPTY: Record<keyof Words, string> = { tree: "Say which tree you want.", reason: "Choose what stops it.", wrong: "Say what exactly stops it." };

/** Says what stops a tree: which tree, one reason, what exactly, and the way to
 *  GitHub's filled-in form. What was typed outlives the dialog. */
export function ReportDialog({ open, close, seen }: { open: boolean; close(): void; seen: Seen }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [words, write] = useState<Words>({ tree: "", reason: "", wrong: "" });
  const [wrong, setWrong] = useState<{ at: keyof Words; say: string } | null>(null);
  const [copied, setCopied] = useState("");
  const [byHand, setByHand] = useState(false);
  const [opened, setOpened] = useState(false);
  useEffect(() => {
    const at = dialog.current!;
    if (open && !at.open) at.showModal();
    if (!open && at.open) at.close();
    if (open) { setOpened(false); setByHand(false); setCopied(""); }
  }, [open]);
  const tree = words.tree.trim();
  const { url, paste, into } = open ? report({ ...words, tree, wrong: words.wrong.trim() }, seen) : { url: "" };
  const say = (next: Partial<Words>) => {
    write({ ...words, ...next });
    setOpened(false);
    if (wrong && wrong.at in next) setWrong(null);
  };
  const field = (at: "tree" | "wrong") => ({
    value: words[at], onChange: (event: { target: { value: string } }) => say({ [at]: event.target.value }),
  });
  /** Whether every question is answered; the first that is not gets the focus. */
  const answered = () => {
    const at = (["tree", "reason", "wrong"] as const).find(at => !words[at].trim());
    if (!at) return true;
    setWrong({ at, say: EMPTY[at] });
    dialog.current?.querySelector<HTMLElement>(at === "reason" ? "[name=reason]" : "#add-" + at)?.focus();
    return false;
  };
  const copy = async () => {
    if (!paste || !answered()) return;
    // Without a clipboard the text is shown to be copied by hand.
    try { await navigator.clipboard.writeText(paste); setCopied(paste); } catch { setByHand(true); }
  };
  const ready = !paste || copied === paste || byHand, asked = words.reason && ASKS[words.reason];
  const away = { target: "_blank", rel: "noopener noreferrer" };
  return <dialog className="library" ref={dialog} aria-label="Can’t get the tree you want?" onClose={close}>
    <div className="line"><h2>Can’t get the tree you want?</h2><button onClick={() => dialog.current!.close()}>Close</button></div>
    <form onSubmit={event => event.preventDefault()} noValidate>
      <p className="hint">Get as close to your tree as you can first. <b>All Traits</b> shows every setting and has a search. Then tell us what still stops it. That shows us what to build next.</p>
      <Field label="Which tree is it?" at="tree" trouble={wrong}>{aria =>
        <input {...aria} {...field("tree")} maxLength={TREE_MAX} placeholder="e.g. a baobab, or the old olive tree in our village" autoComplete="off"/>}</Field>
      <fieldset className="reasons" aria-describedby={wrong?.at === "reason" ? "add-reason-wrong" : undefined}>
        <legend>{BOX.reason}</legend>
        {REASONS.map(reason => <label key={reason}>
          <input type="radio" name="reason" checked={words.reason === reason} onChange={() => say({ reason })}/>
          <span><b>{reason}</b>{ASKS[reason].means}</span>
        </label>)}
        {wrong?.at === "reason" && <p className="trouble" role="alert" id="add-reason-wrong">{wrong.say}</p>}
        <p className="hint">You only miss this tree, and do not know what stops it? <a href={wish(tree)} {...away}>Tell us which one</a>.</p>
        <p className="hint">It stops with an error, or the tree comes out broken? <a href={open ? broken(seen) : undefined} {...away}>Tell us what broke</a>.</p>
      </fieldset>
      <Field label={asked ? asked.ask : BOX.wrong} at="wrong" trouble={wrong}
        hint="The tree on your screen goes with it, as the closest one you reached. You can add a photograph on GitHub.">{aria =>
        <textarea {...aria} {...field("wrong")} maxLength={WRONG_MAX} placeholder={asked ? asked.example : undefined}/>}</Field>
      {paste && <div className="plain" role="status">
        {ready ? `${byHand ? "Select this text and copy it. " : "Copied. "}On GitHub, paste it into the box “${into}”.`
          : "This is too much for a link. Copy it first, then paste it on GitHub."}
        {ready && !byHand && <button type="button" onClick={copy}>Copy again</button>}
        {byHand && <textarea aria-label="Text to copy" readOnly value={paste} onFocus={event => event.target.select()}/>}
      </div>}
      {words.reason && <p className="plain">On GitHub, choose <b>{words.reason}</b> once more. A link cannot fill in that choice.</p>}
      <p className="hint">{opened ? "Your report is open in a new tab. Read it there and send it yourself. It is not sent until you do."
        : "We collect reports on GitHub. It opens in a new tab with the rest filled in. Read it there and send it yourself. You need a free account, and everyone can read what you send."}</p>
      {ready ? <a className="accent go" href={url} {...away}
        onClick={event => answered() ? setOpened(true) : event.preventDefault()}>Continue on GitHub <span aria-hidden="true">↗</span></a>
        : <button type="button" className="accent" onClick={copy}>Copy the report</button>}
    </form>
  </dialog>;
}
