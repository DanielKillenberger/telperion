/* ------------------------------------------------------------------ *
 * A GIFT TREE
 *
 * The page a gift's QR code opens: /gift/<token>. Three steps over one
 * live tree - design it in words, carve a face into its trunk, plant it
 * in the valley for good - and then its certificate. Hidden: nothing on
 * the site links here and robots are asked to stay away.
 * ------------------------------------------------------------------ */
import { WebGpuCard, webGpuIssue } from "@telperion/render/webgpu";
import { StrictMode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { decodeMap } from "./face";
import type { Designer } from "./chnl-client";
import { giftRelay } from "./gift-mcp";
import { offline } from "./gift-design";
import { GiftError, loadGift, saveDraft, startSession, tokenOf, type GiftState } from "./gift-api";
import { FaceStep, type Face } from "./gift-face";
import { Certificate, PlantStep } from "./gift-plant";
import { PLACEMENT, Stage } from "./gift-stage";
import "./gift.css";

type Step = "design" | "face" | "plant";

// Read a direct invite once and remove it from this history entry before
// the page starts. Never put an invite in a query string or local storage.
let invite = new URLSearchParams(location.hash.slice(1)).get("chnl");
if (invite !== null) history.replaceState(null, "", location.pathname + location.search);

const CHIPS = [
  "A tall silver birch with golden autumn leaves",
  "An ancient, gnarled oak with a wide crown",
  "A weeping willow in pink blossom",
  "Ein verzauberter Kirschbaum mit dunkler Rinde",
];

function DesignStep({ gift, busy, reply, reconnect, onDesign, onNext }: {
  gift: GiftState; busy: string | null; reply: string | null;
  reconnect: (() => void) | null; onDesign: (words: string) => Promise<boolean>; onNext: () => void;
}) {
  const [words, setWords] = useState("");
  const send = (text: string) => {
    if (!text.trim() || busy) return;
    setWords(text);
    void onDesign(text.trim()).then(ok => { if (ok) setWords(""); });
  };
  const out = gift.turnsLeft <= 0;
  return <section className="gift-card" aria-labelledby="design-title">
    <h1 id="design-title">{gift.family ? "Shape your tree" : "Describe your favourite tree"}</h1>
    {reply && <p className="gift-reply" aria-live="polite">{reply}</p>}
    {!gift.family && !reply && <p className="gift-hint">
      Say it in your own words: its kind, shape, colours, blossom or age. It grows right here.</p>}
    {reconnect && !out && <button disabled={!!busy} onClick={reconnect}>Reconnect</button>}
    <form className="gift-prompt" onSubmit={e => { e.preventDefault(); send(words); }}>
      <input value={words} onChange={e => setWords(e.target.value)} maxLength={500} disabled={!!busy || out}
        placeholder={out ? "No changes left" : "Describe your tree…"} aria-label="Describe your tree" />
      <button type="submit" disabled={!!busy || out || !words.trim()}>Grow</button>
    </form>
    {!gift.family && <div className="gift-chips">
      {CHIPS.map(chip => <button key={chip} type="button" disabled={!!busy} onClick={() => send(chip)}>{chip}</button>)}
    </div>}
    <div className="gift-row">
      <span className="gift-turns">{gift.turnsLeft} {gift.turnsLeft === 1 ? "change" : "changes"} left</span>
      {gift.family && <button className="gift-primary" disabled={!!busy} onClick={onNext}>
        Next: your face on the trunk</button>}
    </div>
  </section>;
}

function GiftPage({ token }: { token: string }) {
  const relay = useRef<ReturnType<typeof giftRelay> | null>(null);
  const live = useRef(false);
  function closeRelay() {
    relay.current?.close();
    relay.current = null;
  }
  const designer = useRef<Designer | null>(null);
  const [disconnected, setDisconnected] = useState(false);
  const [saveError, setSaveError] = useState("");
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const stageRef = useRef<Stage | null>(null);
  const [gift, setGift] = useState<GiftState | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [gpu, setGpu] = useState<string | null | undefined>(undefined);
  const [step, setStep] = useState<Step>("design");
  const [busy, setBusy] = useState<string | null>(null);
  const [reply, setReply] = useState<string | null>(null);
  const [face, setFace] = useState<Face | null>(null);

  useEffect(() => {
    let stage: Stage | null = null, gone = false;
    (async () => {
      let state: GiftState;
      try { state = await loadGift(token); }
      catch (e) { setError((e as Error).message); return; }
      if (gone) return;
      setGift(state);
      if (state.status === "draft" && state.carving) {
        const c = state.carving;
        setFace({ map: null, carving: null, placement: {
          size: c.yMax - c.yMin, height: (c.yMax + c.yMin) / 2, angle: c.yaw, style: Math.max(0, (c.burn - 0.2) / 0.8),
        } });
      }
      if (webGpuIssue(null)) { setGpu("WebGPU is unavailable: navigator.gpu is missing"); return; }
      try { stage = await Stage.open(canvasRef.current!); }
      catch (e) { setGpu(String(e)); return; }
      if (gone) { stage.dispose(); return; }
      stageRef.current = stage;
      setGpu(null);
      if (state.family) stage.show(state.family);
      const c = state.carving;
      if (state.status === "planted" && c && state.faceUrl) {
        const map = await decodeMap(state.faceUrl).catch(() => null);
        if (map && !gone) stage.renderer.setTrunkCarving(map, c.yMin, c.yMax, c.yaw, c.halfAngle, c.relief, c.burn);
      }
    })();
    return () => { gone = true; closeRelay(); designer.current?.close(); stageRef.current?.dispose(); stageRef.current = null; };
  }, [token]);

  async function connect() {
    if (designer.current) return designer.current;
    const direct = invite;
    invite = null;
    const session = direct !== null ? { mode: "chnl" as const, channelUrl: direct } : await startSession(token);
    const client = session.mode === "local_dev"
      ? { ask: async (state: GiftState, words: string) => offline(state, words), close() {} }
      : await (await import("./chnl-client")).join(session.channelUrl, () => {
        designer.current = null;
        closeRelay();
        setDisconnected(true);
        setReply("Designer disconnected. Reconnect to keep designing.");
      });
    if (!stageRef.current) { client.close(); throw Error("Closed"); }
    live.current = session.mode === "chnl";
    designer.current = client;
    setDisconnected(false);
    return client;
  }

  async function design(words?: string) {
    if (!gift || busy) return false;
    setBusy("Connecting to your tree designer…");
    try {
      const client = await connect();
      const stage = stageRef.current!;
      if (live.current) relay.current ??= giftRelay(stage, gift, setBusy);
      const mcp = await relay.current?.begin();
      if (!words) {
        relay.current?.finish();
        setReply("Connected. Tell me what to grow.");
        return true;
      }
      setBusy("Listening…");
      const answer = await client.ask(gift, words, mcp);
      const edited = relay.current?.finish();
      if (!edited) closeRelay();
      const next = await saveDraft(token, {
        revision: gift.revision, design: edited ?? answer.design, clue: answer.clue,
      });
      setGift(next);
      setReply(answer.reply);
      if (!edited && next.family) {
        setBusy("Growing… year 1");
        await stage.grow(next.family, year => setBusy(`Growing… year ${year} of ${next.family!.age}`));
      }
      return true;
    } catch (e) {
      closeRelay();
      const stage = stageRef.current;
      if (gift.family) stage?.show(gift.family);
      else if (stage?.stats) {
        // A failed first edit has no saved tree to redraw. Open a clean meadow.
        stage.dispose();
        stageRef.current = null;
        try {
          const empty = await Stage.open(stage.canvas);
          if (canvasRef.current) stageRef.current = empty;
          else empty.dispose();
        } catch (error) { setGpu(String(error)); }
      }
      if (!designer.current) setDisconnected(true);
      setReply(e instanceof GiftError ? e.message : "The tree could not grow. Try again.");
      if (e instanceof GiftError && e.status === 409) location.reload();
      return false;
    } finally { setBusy(null); }
  }

  async function finishCarving() {
    if (!gift || busy || !face?.carving) return;
    setBusy("Saving your design…");
    setSaveError("");
    try {
      setGift(await saveDraft(token, { revision: gift.revision, carving: face.carving }));
      setStep("plant");
    } catch (e) {
      setSaveError(e instanceof GiftError ? e.message : "Could not save this carving. Try again.");
    } finally { setBusy(null); }
  }

  if (error) return <main className="gift-message"><h1>This gift can’t be opened</h1><p>{error}</p></main>;
  const issue = gpu ? webGpuIssue(gpu) : null;
  const planted = gift?.status === "planted";

  return <div className="gift-page">
    <canvas ref={canvasRef} className="gift-canvas" aria-label="Your tree, live" />
    {gpu && (issue ? <WebGpuCard issue={issue} /> : <main className="gift-message">
      <h1>Your tree can’t be drawn here</h1><p>{gpu}</p></main>)}
    {gift && gpu === null && <>
      {!planted && <nav className="gift-steps" aria-label="Steps">
        {(["design", "face", "plant"] as Step[]).map((s, i) =>
          <span key={s} aria-current={step === s ? "step" : undefined}>{i + 1} {["Design", "Face", "Plant"][i]}</span>)}
      </nav>}
      {busy && <div className="gift-busy" role="status">{busy}</div>}
      {planted ? <Certificate gift={gift} /> : step === "design"
        ? <DesignStep gift={gift} busy={busy} reply={reply} onDesign={design}
            reconnect={disconnected ? () => void design() : null} onNext={() => { closeRelay(); setStep("face"); }} />
        : step === "face"
          ? <>
              {saveError && <div className="gift-busy" role="alert">{saveError}</div>}
              <div inert={!!busy}>
                <FaceStep stage={stageRef.current!} face={face} onFace={setFace}
                  onBack={() => { stageRef.current!.designView(); setStep("design"); }} onNext={finishCarving} />
              </div>
            </>
          : <PlantStep token={token} gift={gift} stage={stageRef.current!}
              face={face ?? { map: null, placement: PLACEMENT, carving: null }}
              onBack={() => setStep("face")} onPlanted={planted => {
                designer.current?.close(true);
                designer.current = null;
                setGift(planted);
              }} />}
    </>}
  </div>;
}

function Root() {
  const token = tokenOf(window.location.pathname);
  if (!token) return <main className="gift-message"><h1>This gift link is incomplete</h1>
    <p>Scan the QR code again, or check that the whole link was copied.</p></main>;
  return <GiftPage token={token} />;
}

createRoot(document.getElementById("root")!).render(<StrictMode><Root /></StrictMode>);
