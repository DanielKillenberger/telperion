import { removeResearch, type DraftState } from "./draft";

/** The specimen's names and research, as an AI client or the person set
 *  them: what Add to library will send. */
export function Specimen({ draft: { draft, set } }: { draft: DraftState }) {
  const names = [["Common name", draft.common_name], ["Scientific name", draft.scientific_name],
    ["Author", draft.author], ["Licence", draft.licence], ["Tags", draft.tags.join(", ")], ["Summary", draft.summary]]
    .filter(([, value]) => value);
  const cited = Object.entries(draft.citations);
  const empty = !names.length && !draft.notes && !draft.sources.length && !cited.length;
  return <section className="fit-card" aria-labelledby="fit-specimen">
    <h3 id="fit-specimen">Specimen for the library</h3>
    {empty ? <p>Names and research attached here, by you or a connected AI, fill the Add to library form.</p> : <>
      {!!names.length && <dl className="fit-names">{names.map(([label, value]) =>
        <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}</dl>}
      {!!draft.sources.length && <ul className="fit-sources" aria-label="Reference URLs">{draft.sources.map(url =>
        <li key={url}><a href={url} target="_blank" rel="noreferrer">{url}</a>
          <button aria-label={"Remove " + url} onClick={() => set(removeResearch(draft, { url }))}>×</button></li>)}</ul>}
      {!!cited.length && <ul className="fit-sources" aria-label="Row citations">{cited.map(([path, text]) =>
        <li key={path}><span><code>{path}</code> · {text}</span>
          <button aria-label={"Remove citation for " + path} onClick={() => set(removeResearch(draft, { citation_path: path }))}>×</button></li>)}</ul>}
      {draft.published && <p>Published: <a href={draft.published.url} target="_blank" rel="noreferrer">{draft.published.url}</a></p>}
    </>}
    <label className="fit-field">
      <span>Research notes (shared with the AI and published)</span>
      <textarea value={draft.notes} maxLength={4096} onChange={e => set({ ...draft, notes: e.target.value })}
        placeholder="Species, field notes, links to sources…"/>
    </label>
  </section>;
}
