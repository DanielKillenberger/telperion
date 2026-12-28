/* Holds the tree being made and carries its steps, beside the page. It lives as
 * long as an AI is connected, and its workers end with it. */
import init, { WebMaker } from "./wasm/telperion_maker_wasm.js";
import { Crew } from "./crew";
/** Every start by its number: the whole tree, its bark, its leaves. */
import gallery from "./starts/starts.jpg?url";
import type { Answer, Ask, Making, Step, Told } from "./wire";

const scope = globalThis as unknown as { onmessage: (event: MessageEvent<Ask>) => void; postMessage(message: Told): void };
/** How long one call is let wait, in milliseconds: the relay gives up at 25 s. */
const PATIENCE = 18_000;
/** The most bytes of a picture, as the relay takes it. */
const PICTURE = 250 * 1024;

const accepted = import.meta.glob<string>("./starts/*.tree.json", { query: "?url", import: "default", eager: true });
const readings = import.meta.glob<string>("./starts/*.reading.json", { query: "?url", import: "default", eager: true });

let maker: Promise<WebMaker> | undefined;
let crew: Crew | undefined;
/** Settles once a dropped step has let go of the tree. */
let dropped: Promise<unknown> = Promise.resolve();
/** Counts the times a step was dropped. */
let drops = 0;
/** Whether the last step changed the tree. */
let stands = false;
let job: { work: Promise<Answer>; step: Step; at: number } | null = null;
let trees = 0;

async function read(url: string) {
  const response = await fetch(url);
  if (!response.ok) throw Error(`could not read ${url}`);
  return response;
}
const text = async (url: string) => (await read(url)).text();

async function encoded(blob: Blob): Promise<NonNullable<Answer["picture"]>> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  let binary = "";
  for (let at = 0; at < bytes.length; at += 0x8000) binary += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
  return { mimeType: blob.type, data: btoa(binary) };
}

async function open(workers: number) {
  const url = new URL("./wasm/telperion_maker_wasm_bg.wasm", import.meta.url);
  const module = await WebAssembly.compile(await (await fetch(url)).arrayBuffer());
  await init({ module_or_path: module });
  const reading = async (id: string) => {
    const url = readings[`./starts/${id}.reading.json`];
    return url ? text(url) : null;
  };
  crew = new Crew(workers, module, reading, ({ grown, drawing }) => {
    if (grown) trees++;
    scope.postMessage({ type: "progress", trees, drawing: !!drawing });
  });
  const kept: Record<string, unknown> = {};
  await Promise.all(Object.entries(accepted).map(async ([path, url]) => {
    kept[path.slice("./starts/".length, -".tree.json".length)] = JSON.parse(await text(url));
  }));
  return new WebMaker(crew, JSON.stringify(kept));
}

/** The look's JPEG as small as the relay wants it. */
async function small(jpeg: Uint8Array): Promise<Answer["picture"]> {
  const image = await createImageBitmap(new Blob([jpeg as BlobPart], { type: "image/jpeg" }));
  for (const scale of [1, 0.75, 0.5]) {
    const canvas = new OffscreenCanvas(image.width * scale, image.height * scale);
    canvas.getContext("2d")!.drawImage(image, 0, 0, canvas.width, canvas.height);
    for (const type of ["image/webp", "image/jpeg"]) for (const quality of [0.86, 0.75, 0.6, 0.4]) {
      const blob = await canvas.convertToBlob({ type, quality });
      // A browser that cannot write WebP gives a PNG.
      if (blob.type !== type) break;
      if (blob.size > PICTURE) continue;
      return encoded(blob);
    }
  }
  throw Error("no-picture · This browser could not make the look's picture small enough to send");
}

async function carried(step: "start" | "improve" | "finish", args: object): Promise<Answer> {
  const mine = drops, held = await maker!;
  if (mine !== drops) throw Error("the step was dropped");
  const answer: Answer = JSON.parse(await held[step](JSON.stringify(args)));
  stands = true;
  if (step === "finish") return answer;
  try { return { ...answer, picture: await small(held.picture()) }; }
  catch (error) {
    held.back();
    stands = false;
    throw error;
  }
}

/** The step's answer, or how far it is once a call has waited long enough. */
async function patiently(): Promise<Answer | Making> {
  const { work, at } = job!;
  let bell: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<null>(resolve => { bell = setTimeout(() => resolve(null), PATIENCE); });
  try {
    const answer = await Promise.race([work, late]);
    if (!answer) return { status: "making", seconds: Math.round((performance.now() - at) / 1000), trees };
    job = null;
    return answer;
  } catch (error) {
    job = null;
    throw error;
  } finally {
    clearTimeout(bell);
  }
}

async function taken(step: Step, args: object): Promise<Answer | Making> {
  if (step === "starts") {
    const jpeg = (await read(gallery)).arrayBuffer();
    return { text: "", starts: JSON.parse((await maker!).starts()), picture: await encoded(new Blob([await jpeg], { type: "image/jpeg" })) };
  }
  if (step === "look") {
    if (!job) throw Error("no-look · Nothing is being made; call start_tree or improve_tree");
    return patiently();
  }
  const mine = drops;
  await dropped;
  if (mine !== drops) throw Error("the step was dropped");
  if (job) throw Error("making · The step before is not looked at yet; call look_at_tree");
  if (step === "causes") return JSON.parse((await maker!).causes(JSON.stringify(args)));
  trees = 0;
  stands = false;
  const work = carried(step, args).finally(() => { if (step === "finish") crew?.rest(); });
  work.catch(() => {});
  job = { work, step, at: performance.now() };
  return patiently();
}

/** Drops the step the page still waits for, made by now or not; the looks
 *  before it stay. */
function halt() {
  drops++;
  crew?.halt();
  const work = job?.work.catch(() => {});
  job = null;
  dropped = Promise.all([dropped, work]).then(async () => {
    crew?.free();
    if (stands) (await maker!).back();
    stands = false;
  });
}

scope.onmessage = ({ data }) => {
  if (data.type === "halt") { if (data.unseen) halt(); return; }
  if (data.type === "open") {
    maker = open(data.workers);
    maker.catch(() => {});
    return;
  }
  taken(data.step, data.args).then(
    answer => scope.postMessage({ type: "answer", id: data.id, answer }),
    error => scope.postMessage({ type: "refused", id: data.id, error: String(error?.message ?? error) }));
};
