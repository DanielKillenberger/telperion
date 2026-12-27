import { useEffect, useRef, useState } from "react";
import { Field } from "./AddTree";
import { report, TREE_MAX, WRONG_MAX, type Seen, type Words } from "./report";

/** Says which tree cannot be grown: two questions, and the way to GitHub's
 *  filled-in form. What was typed outlives the dialog. */
export function ReportDialog({ open, close, seen }: { open: boolean; close(): void; seen: Seen }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [words, write] = useState<Words>({ tree: "", wrong: "" });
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
  const { url, paste, into } = open ? report({ tree: words.tree.trim(), wrong: words.wrong.trim() }, seen) : { url: "" };
  const field = (at: keyof Words) => ({
    value: words[at],
    onChange: (event: { target: { value: string } }) => {
      write({ ...words, [at]: event.target.value });
      setOpened(false);
      if (wrong?.at === at) setWrong(null);
    },
  });
  /** Whether both questions are answered; the first that is not gets the focus. */
  const answered = () => {
    const at = (["tree", "wrong"] as const).find(at => !words[at].trim());
    if (!at) return true;
    setWrong({ at, say: at === "tree" ? "Say which tree you want." : "Say what is wrong or missing." });
    dialog.current?.querySelector<HTMLElement>("#add-" + at)?.focus();
    return false;
  };
  const copy = async () => {
    if (!paste || !answered()) return;
    // Without a clipboard the text is shown to be copied by hand.
    try { await navigator.clipboard.writeText(paste); setCopied(paste); } catch { setByHand(true); }
  };
  const ready = !paste || copied === paste || byHand;
  return <dialog className="library" ref={dialog} aria-label="Can’t get the tree you want?" onClose={close}>
    <div className="line"><h2>Can’t get the tree you want?</h2><button onClick={() => dialog.current!.close()}>Close</button></div>
    <form onSubmit={event => event.preventDefault()} noValidate>
      <p className="hint">Some trees cannot be grown here yet. Tell us which one you miss. That shows us what to build next.</p>
      <Field label="Which tree is it?" at="tree" trouble={wrong}>{aria =>
        <input {...aria} {...field("tree")} maxLength={TREE_MAX} placeholder="e.g. a baobab, or the old olive tree in our village" autoComplete="off"/>}</Field>
      <Field label="What is wrong or missing?" at="wrong" trouble={wrong}
        hint="The tree on your screen goes with it, so that we can open the same one. You can add a photograph on GitHub.">{aria =>
        <textarea {...aria} {...field("wrong")} maxLength={WRONG_MAX} placeholder="e.g. The trunk stays thin. The real one is as wide as a car is long."/>}</Field>
      {paste && <div className="plain" role="status">
        {ready ? `${byHand ? "Select this text and copy it. " : "Copied. "}On GitHub, paste it into the box “${into}”.`
          : "This is too much for a link. Copy it first, then paste it on GitHub."}
        {ready && !byHand && <button type="button" onClick={copy}>Copy again</button>}
        {byHand && <textarea aria-label="Text to copy" readOnly value={paste} onFocus={event => event.target.select()}/>}
      </div>}
      <p className="hint">{opened ? "Your report is open in a new tab. Read it there and send it yourself. It is not sent until you do."
        : "We collect reports on GitHub. It opens in a new tab with yours filled in. Read it there and send it yourself. You need a free account, and everyone can read what you send."}</p>
      {ready ? <a className="accent go" href={url} target="_blank" rel="noopener noreferrer"
        onClick={event => answered() ? setOpened(true) : event.preventDefault()}>Continue on GitHub <span aria-hidden="true">↗</span></a>
        : <button type="button" className="accent" onClick={copy}>Copy the report</button>}
    </form>
  </dialog>;
}
