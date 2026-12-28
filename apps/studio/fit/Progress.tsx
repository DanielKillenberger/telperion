import type { Look, State } from "../maker/state";

const DOING = { thinking: "The AI thinks", growing: "Growing and measuring trees", drawing: "Drawing the look", finished: "Finished", taken: "Stopped" };

/** The tree an AI is making: what happens, why, every look so far, and what is
 *  still wrong at the end. */
export function Progress({ state, restore }: { state: State; restore(look: Look): void }) {
  const { species, doing, said, looks, finish, trees } = state, gaps = [...finish?.gaps ?? [], ...finish?.left ?? []];
  return <div className="fit-making">
    <p role="status"><strong>{species}</strong>: {DOING[doing]}{doing === "growing" && trees > 0 && ` (${trees} so far)`}</p>
    {said && <p>{said}</p>}
    {looks.length > 0 && <ol>{looks.map(look => <li key={look.n}>
      {look.picture && <img src={look.picture} alt={`Look ${look.n} at the ${species}`} loading="lazy"/>}
      <span>Look {look.n}: {look.met} of {look.asked} measures met</span>
      <button onClick={() => restore(look)}>Show this one</button>
    </li>)}</ol>}
    {finish && <>
      <p>The AI’s verdict on look {finish.look}: {finish.belief}.</p>
      {gaps.length > 0 && <><p>Still wrong:</p><ul>{gaps.map(gap => <li key={gap}>{gap}</li>)}</ul></>}
    </>}
  </div>;
}
