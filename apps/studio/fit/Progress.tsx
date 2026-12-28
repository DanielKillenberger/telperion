import { useRef, type ReactNode } from "react";
import type { Fact, Look, State } from "../maker/state";
import "./progress.css";

const activity = {
  thinking: "AI thinking", growing: "Growing trees", drawing: "Drawing the tree",
  finished: "Finished", taken: "You have the tree",
};

const labels: Record<string, string> = {
  height_m: "Height", crown_width_m: "Crown width", trunk_diameter_m: "Trunk diameter",
  clear_trunk_open_m: "Clear trunk", leaf_length_m: "Leaf length", leaf_width_m: "Leaf width",
};

/** Both columns use the same unit. The range comes from the cited fact,
 * not the solver's tolerance or its other, uncited goals. */
export function comparison(fact: Fact, look?: Look) {
  const { name } = fact;
  const low = Number.isFinite(fact.low) ? fact.low : undefined;
  const high = Number.isFinite(fact.high) ? fact.high : undefined;
  const key = name === "trunk_diameter_m" ? "trunk_m" : name === "clear_trunk_open_m" ? "clear_trunk_m" : name;
  const reached = look?.measures.find(m => m.name === key || m.name === name)?.is;
  const cm = name.startsWith("leaf_") || name === "trunk_diameter_m";
  const size = (n: number) => Number((n * (cm ? 100 : 1)).toPrecision(3));
  const unit = cm ? " cm" : " m";
  const published = low === undefined ? (high === undefined ? null : "up to " + size(high))
    : high === undefined ? "at least " + size(low)
    : low === high ? size(low) : size(low) + "–" + size(high);
  return {
    label: labels[name] ?? name.replaceAll("_", " "),
    actual: typeof reached === "number" && Number.isFinite(reached) ? size(reached) + unit : "—",
    published: published === null ? "—" : published + unit,
  };
}

function Sizes({ facts, look }: { facts: Fact[]; look?: Look }) {
  if (!facts.length) return null;
  return <table className="making-sizes">
    {look && <caption>Look {look.n} · Average across seeds</caption>}
    <thead><tr><th scope="col">Size</th><th scope="col">Average</th><th scope="col">Published</th></tr></thead>
    <tbody>{facts.map(fact => {
      const { label, actual, published } = comparison(fact, look);
      return <tr key={fact.name}>
        <th scope="row">{label}</th><td>{actual}</td><td>{published}</td>
      </tr>;
    })}</tbody>
  </table>;
}

interface Props {
  state: State;
  restore(look: Look): void;
  actions: ReactNode;
  connection?: string;
  restoreDisabled?: boolean;
  children: ReactNode;
}

export function Progress({ state, restore, actions, connection, restoreDisabled, children }: Props) {
  const history = useRef<HTMLHeadingElement>(null);
  const { species, scientific, doing, said, facts, looks } = state;
  const finish = doing === "finished" || doing === "taken" ? state.finish : undefined;
  const look = finish ? looks.find(item => item.n === finish.look) : looks.at(-1);
  const gaps = finish ? [...finish.gaps, ...finish.left] : [];
  if (finish && finish.belief !== "ready") {
    gaps.unshift(finish.belief.replace(/^second look/, "Needs review"));
  }
  const active = !connection && doing !== "finished" && doing !== "taken";
  const sources = facts.filter(fact => typeof fact.source === "string" && fact.source.trim());
  return <section className="making" aria-label="Making a tree">
    <div className="making-body">
      <div className="making-top">
        <div className="making-state" data-active={active} role="status">
          {connection ?? activity[doing]}
        </div>
        {looks.length > 0 && <button onClick={() => {
          history.current?.focus();
          history.current?.scrollIntoView({ block: "start" });
        }}>History ({looks.length})</button>}
      </div>
      <h2>{species}</h2>
      {scientific && <p><i>{scientific}</i></p>}
      {finish && <p className="making-reason">Look {finish.look} · Kept by eye</p>}
      {!finish && said && <p className="making-reason">{said}</p>}
      {!!gaps.length && <details><summary>What still needs work</summary>
        {gaps.map((gap, i) => <p key={i}>{gap}</p>)}
      </details>}
      {look && look.asked > 0 && <p className="making-count">
        {look.met} of {look.asked} measures met
      </p>}
      <Sizes facts={facts} look={look}/>
      {sources.length > 0 && <details><summary>Sources</summary>{sources.map(fact =>
        <p key={fact.name}><strong>{labels[fact.name] ?? fact.name}</strong> {fact.source}</p>)}</details>}
      {!!looks.length && <div className="making-looks">
        <h3 tabIndex={-1} ref={history}>History</h3>
        {looks.slice().reverse().map(item => <article key={item.n}>
          {item.picture && <span><img src={item.picture} alt={`Look ${item.n} at the ${species}`}/></span>}
          <div>
            <div className="making-top">
              <strong>Look {item.n}{finish?.look === item.n && " · Kept by eye"}</strong>
              <button disabled={restoreDisabled} onClick={() => restore(item)} aria-label={`Use look ${item.n}`}>Use</button>
            </div>
            {item.asked > 0 && <p>{item.met} of {item.asked} measures met</p>}
            {item.said && <p>{item.said}</p>}
          </div>
        </article>)}
      </div>}
      <div className="making-session">{children}</div>
    </div>
    <div className="making-actions">{actions}</div>
  </section>;
}
