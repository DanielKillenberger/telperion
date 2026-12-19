/* The face step: a photo, framed in a circle, carved into the live trunk.
 * The photo stays in this tab; only the carving map it makes goes on. */
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { frameMap, mapPreview, SIDE } from "./face";
import type { Carving } from "./gift-api";
import { PLACEMENT, type Placement, type Stage } from "./gift-stage";

export interface Face { map: Uint8Array | null; placement: Placement; carving: Carving | null }

const VIEW = 220;
const clamp = (offset: number) => Math.max(-0.15, Math.min(0.15, offset));

interface Photo { image: OffscreenCanvas; texture: OffscreenCanvas; x: number; y: number; zoom: number }

function Slider({ label, min, max, step, value, onChange, ends }: {
  label: string; min: number; max: number; step: number; value: number;
  onChange: (v: number) => void; ends?: [string, string];
}) {
  return <label className="gift-slider">
    <span>{label}</span>
    {ends && <small>{ends[0]}</small>}
    <input type="range" min={min} max={max} step={step} value={value}
      onChange={e => onChange(Number(e.target.value))} />
    {ends && <small>{ends[1]}</small>}
  </label>;
}

export function FaceStep({ stage, face, onFace, onBack, onNext }: {
  stage: Stage; face: Face | null; onFace: (face: Face) => void; onBack: () => void; onNext: () => void;
}) {
  const [photo, setPhoto] = useState<Photo | null>(null);
  const [placement, setPlacement] = useState<Placement>(() => face?.placement ?? {
    ...PLACEMENT, size: Math.min(1.4, Math.max(0.35, 2.3 * stage.radiusAt(PLACEMENT.height))),
  });
  const [map, setMap] = useState<Uint8Array | null>(face?.map ?? null);
  const [problem, setProblem] = useState<string | null>(null);
  const cropRef = useRef<HTMLCanvasElement | null>(null);
  const previewRef = useRef<HTMLCanvasElement | null>(null);
  const drag = useRef<{ x: number; y: number } | null>(null);

  const [busy, setBusy] = useState(false);
  const request = useRef(0);

  useEffect(() => {
    // Warm the local model while the person chooses their photo.
    void import("./face-photo").then(m => m.prepareFace()).catch(() => {});
    return () => { request.current++; };
  }, []);

  const open = async (input: HTMLInputElement) => {
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    const id = ++request.current;
    setBusy(true);
    setProblem(null);
    try {
      const { portrait, carvePortrait } = await import("./face-photo");
      const source = await portrait(file);
      if (id !== request.current) return;
      const texture = carvePortrait(source);
      setPhoto({ image: source.image, texture, x: 0, y: 0, zoom: 1 });
      stage.focusTrunk(placement);
    } catch (e) {
      if (id === request.current)
        setProblem(e instanceof Error ? e.message : "That photo couldn’t be read. Try a JPEG or PNG.");
    } finally {
      if (id === request.current) setBusy(false);
    }
  };

  // Move the aligned photo and finished relief in lockstep, without
  // running the model or rebuilding the depth field during a drag.
  useLayoutEffect(() => {
    if (!photo) return;
    const frame = () => {
      const { x, y, zoom, image, texture } = photo;
      const view = cropRef.current?.getContext("2d");
      const tx = 0.5 - zoom / 2 + x, ty = 0.5 - zoom / 2 + y;
      view?.clearRect(0, 0, VIEW, VIEW);
      view?.drawImage(image, tx * VIEW, ty * VIEW, zoom * VIEW, zoom * VIEW);
      try { setMap(frameMap(texture, tx, ty, zoom)); }
      catch (e) { setProblem(String(e)); setMap(null); }
    };
    if (photo.x === 0 && photo.y === 0 && photo.zoom === 1) return frame();
    const id = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(id);
  }, [photo]);

  useEffect(() => {
    if (!map) return;
    previewRef.current?.getContext("2d")?.putImageData(mapPreview(map), 0, 0);
    try { onFace({ map, placement, carving: stage.carve(map, placement) }); setProblem(null); }
    catch (e) { setProblem(String(e)); }
  }, [map, placement, stage, onFace]);

  const set = (key: keyof Placement) => (value: number) => setPlacement(p => ({ ...p, [key]: value }));

  return <section className="gift-card gift-face" aria-labelledby="face-title">
    <h1 id="face-title">Put your face on the trunk</h1>
    <p className="gift-hint">Your photo stays on this device. Only the carving made from it is planted.</p>
    <div className="gift-pick">
      <label className="gift-button">Take a selfie
        <input type="file" accept="image/*" capture="user" onChange={e => open(e.currentTarget)} /></label>
      <label className="gift-button">Choose a photo
        <input type="file" accept="image/*" onChange={e => open(e.currentTarget)} /></label>
    </div>
    {busy && <p role="status">Carving your portrait on this device…</p>}
    {photo && <div className="gift-crop">
      <canvas ref={cropRef} width={VIEW} height={VIEW} className="gift-circle" aria-label="Drag to frame your face"
        onPointerDown={e => { e.currentTarget.setPointerCapture(e.pointerId); drag.current = { x: e.clientX, y: e.clientY }; }}
        onLostPointerCapture={() => { drag.current = null; }}
        onPointerUp={() => { drag.current = null; }}
        onPointerMove={e => {
          if (!drag.current) return;
          const perPixel = 1 / e.currentTarget.getBoundingClientRect().width;
          const [dx, dy] = [e.clientX - drag.current.x, e.clientY - drag.current.y];
          drag.current = { x: e.clientX, y: e.clientY };
          setPhoto(p => p && { ...p, x: clamp(p.x + dx * perPixel), y: clamp(p.y + dy * perPixel) });
        }} />
      <canvas ref={previewRef} width={SIDE} height={SIDE} className="gift-map" aria-label="The carving" />
      <Slider label="Zoom" min={0.75} max={1.25} step={0.01} value={photo.zoom}
        onChange={zoom => setPhoto(p => p && { ...p, zoom })} />
    </div>}
    {map && <div className="gift-sliders">
      <Slider label="Height" min={0.5} max={2.4} step={0.01} value={placement.height} onChange={set("height")} />
      <Slider label="Around" min={-Math.PI} max={Math.PI} step={0.01} value={placement.angle} onChange={set("angle")} />
      <Slider label="Size" min={0.35} max={1.4} step={0.01} value={placement.size} onChange={set("size")} />
      <Slider label="Style" min={0} max={1} step={0.01} value={placement.style} onChange={set("style")}
        ends={["Carved", "Wood-burned"]} />
    </div>}
    {problem && <p className="gift-problem" role="alert">{problem}</p>}
    <div className="gift-row">
      <button onClick={onBack}>Back</button>
      {map && <button className="gift-look" onClick={() => stage.focusTrunk(placement)}>Look at the face</button>}
      <button className="gift-primary" disabled={busy || !map || face?.map !== map} onClick={onNext}>Next: plant it</button>
    </div>
  </section>;
}
