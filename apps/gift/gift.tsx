/* ------------------------------------------------------------------ *
 * A GIFT TREE
 *
 * The page a gift's QR code opens: /gift/<token>. Three steps over one
 * live tree - design it in words, carve a face into its trunk, plant it
 * in the valley for good - and then its certificate. Hidden: nothing on
 * the site links here and robots are asked to stay away.
 * ------------------------------------------------------------------ */
import { WebGpuCard, webGpuIssue } from "@telperion/render/webgpu";
import { StrictMode, useCallback, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { decodeMap } from "./face";
import { designGift, GiftError, loadGift, tokenOf, type GiftState } from "./gift-api";
import { FaceStep, type Face } from "./gift-face";
import { Certificate, PlantStep } from "./gift-plant";
import { PLACEMENT, Stage } from "./gift-stage";
import "./gift.css";

type Step = "design" | "face" | "plant";

const CHIPS = [
  "A tall silver birch with golden autumn leaves",
  "An ancient, gnarled oak with a wide crown",
  "A weeping willow in pink blossom",
  "Ein verzauberter Kirschbaum mit dunkler Rinde",
];

function DesignStep({ gift, busy, reply, onDesign, onNext }: {
  gift: GiftState; busy: string | null; reply: string | null;
  onDesign: (words: string) => void; onNext: () => void;
}) {
  const [words, setWords] = useState("");
  const send = (text: string) => {
    if (!text.trim() || busy) return;
    onDesign(text.trim());
    setWords("");
  };
  const out = gift.turnsLeft <= 0;
  return <section className="gift-card" aria-labelledby="design-title">
    <h1 id="design-title">{gift.family ? "Shape your tree" : "Describe your favourite tree"}</h1>
    {reply && <p className="gift-reply" aria-live="polite">{reply}</p>}
    {!gift.family && !reply && <p className="gift-hint">
      Say it in your own words: its kind, shape, colours, blossom or age. It grows right here.</p>}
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
      setGift(state);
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
    return () => { gone = true; stage?.dispose(); stageRef.current = null; };
  }, [token]);

  const design = useCallback(async (words: string) => {
    setBusy("Listening…");
    try {
      const next = await designGift(token, words);
      setGift(next);
      setReply(next.reply);
      const stage = stageRef.current;
      if (stage && next.family) {
        setBusy("Growing… year 1");
        await stage.grow(next.family, year => setBusy(`Growing… year ${year} of ${next.family!.age}`));
      }
    } catch (e) {
      setReply(e instanceof GiftError ? e.message : "The tree could not grow. Try other words.");
      if (e instanceof GiftError && e.status === 409) setGift(await loadGift(token));
    } finally { setBusy(null); }
  }, [token]);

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
        ? <DesignStep gift={gift} busy={busy} reply={reply} onDesign={design} onNext={() => setStep("face")} />
        : step === "face"
          ? <FaceStep stage={stageRef.current!} face={face} onFace={setFace}
              onBack={() => setStep("design")} onNext={() => setStep("plant")} />
          : <PlantStep token={token} gift={gift} stage={stageRef.current!}
              face={face ?? { map: null, placement: PLACEMENT, carving: null }}
              onBack={() => setStep("face")} onPlanted={setGift} />}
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
