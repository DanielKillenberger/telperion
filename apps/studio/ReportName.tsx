import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import type { Trouble } from "./add-tree";
import { Field } from "./AddTree";
import { HumanCheck, humanCheck } from "./HumanCheck";
import { reportName, trouble, type NamedTree } from "./report-name";

/** Asks once whether to report this tree's name, with room for a reason, and thanks. */
export function ReportName({ tree, close }: { tree: NamedTree; close(): void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => { if (!dialog.current!.open) dialog.current!.showModal(); }, []);
  const [reason, write] = useState("");
  const [token, setToken] = useState("");
  const [round, again] = useState(0);
  const [wrong, setWrong] = useState<Trouble | null>(null);
  const [doing, tell] = useState(false);
  const [done, finish] = useState(false);
  const verify = useCallback((next: string) => {
    setToken(next);
    if (next) setWrong(held => held?.at === "human" ? null : held);
  }, []);

  async function send(event: FormEvent) {
    event.preventDefault();
    if (doing) return;
    if (humanCheck && !token) return setWrong({ at: "human", say: "Finish the human check first, then send the report." });
    setWrong(null);
    tell(true);
    try {
      await reportName(tree.id, reason, token);
      finish(true);
    } catch (error) {
      setToken("");
      again(n => n + 1);
      setWrong(trouble(error));
    } finally { tell(false); }
  }

  const title = done ? "Thank you" : "Report this name";
  return <dialog className="library report-name" ref={dialog} aria-label={title} onClose={close}>
    <div className="line"><h2>{title}</h2><button autoFocus={done} key={title} onClick={() => dialog.current!.close()}>Close</button></div>
    {done ? <p role="status">We got your report and will look at this name.</p> : <form onSubmit={send} noValidate>
      <p className="named"><strong>{tree.name}</strong> by {tree.author}</p>
      <p className="hint">Is one of these names offensive? Tell us, and we decide what happens. Until then the tree stays.</p>
      <Field label="What is wrong with it? (optional)" at="reason" trouble={null}>{aria =>
        <textarea {...aria} value={reason} onChange={event => write(event.target.value)} maxLength={300}/>}</Field>
      {humanCheck && <HumanCheck round={round} verify={verify}/>}
      {wrong && <p className="trouble" role="alert">{wrong.say}</p>}
      <button className="accent" disabled={doing}>{doing ? "Sending…" : "Send report"}</button>
    </form>}
  </dialog>;
}
