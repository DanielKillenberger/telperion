import { WebNearWind } from "./render/telperion_render.js";
import { loadModule } from "./module";

/** An answer to the request posted, or why there is none. */
export type NearWindAnswer = Uint8Array | { readonly error: string };

interface WorkerScope {
  onmessage: ((ev: MessageEvent<Uint8Array>) => void) | null;
  postMessage(message: NearWindAnswer, transfer?: Transferable[]): void;
}

const scope = globalThis as unknown as WorkerScope;
const wind = loadModule().then(() => new WebNearWind());

scope.onmessage = ({ data }) => {
  void wind
    .then((solvers) => {
      const answer = solvers.answer(data);
      scope.postMessage(answer, [answer.buffer as ArrayBuffer]);
    })
    .catch((err: unknown) => {
      scope.postMessage({ error: err instanceof Error ? err.message : String(err) });
    });
};
