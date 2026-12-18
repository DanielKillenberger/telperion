/* The face step: a photo, framed in a circle, carved into the live trunk.
 * The photo stays in this tab; only the carving map it makes goes on. */
import { useEffect, useRef, useState } from "react";
import { carvingMap, faceTone, mapPreview, SIDE, type Crop } from "./face";
import type { Carving } from "./gift-api";
import { PLACEMENT, type Placement, type Stage } from "./gift-stage";

export interface Face { map: Uint8Array | null; placement: Placement; carving: Carving | null }

const VIEW = 220;

interface Photo { bitmap: ImageBitmap; cx: number; cy: number; zoom: number }

function cropOf(photo: Photo): Crop {
  const size = Math.min(photo.bitmap.width, photo.bitmap.height) / photo.zoom;
  const x = Math.min(photo.bitmap.width - size, Math.max(0, photo.cx - size / 2));
  const y = Math.min(photo.bitmap.height - size, Math.max(0, photo.cy - size / 2));
  return { x, y, size };
}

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
  const [placement, setPlacement] = useState<Placement>(face?.placement ?? PLACEMENT);
  const [map, setMap] = useState<Uint8Array | null>(face?.map ?? null);
  const [problem, setProblem] = useState<string | null>(null);
  const cropRef = useRef<HTMLCanvasElement | null>(null);
  const previewRef = useRef<HTMLCanvasElement | null>(null);
  const drag = useRef<{ x: number; y: number } | null>(null);

  const open = async (file: File | undefined) => {
    if (!file) return;
    try {
      const bitmap = await createImageBitmap(file, { imageOrientation: "from-image" });
      setPhoto({ bitmap, cx: bitmap.width / 2, cy: bitmap.height * 0.45, zoom: 1.4 });
      setProblem(null);
      stage.focusTrunk(placement);
    } catch { setProblem("That photo couldn’t be read. Try a JPEG or PNG."); }
  };

  // The crop, its carving map, and the trunk: redrawn once a frame at most.
  useEffect(() => {
    if (!photo) return;
    const frame = requestAnimationFrame(() => {
      const crop = cropOf(photo);
      const view = cropRef.current?.getContext("2d");
      view?.drawImage(photo.bitmap, crop.x, crop.y, crop.size, crop.size, 0, 0, VIEW, VIEW);
      setMap(carvingMap(faceTone(photo.bitmap, crop)));
    });
    return () => cancelAnimationFrame(frame);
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
        <input type="file" accept="image/*" capture="user" onChange={e => open(e.target.files?.[0])} /></label>
      <label className="gift-button">Choose a photo
        <input type="file" accept="image/*" onChange={e => open(e.target.files?.[0])} /></label>
    </div>
    {photo && <div className="gift-crop">
      <canvas ref={cropRef} width={VIEW} height={VIEW} className="gift-circle" aria-label="Drag to frame your face"
        onPointerDown={e => { e.currentTarget.setPointerCapture(e.pointerId); drag.current = { x: e.clientX, y: e.clientY }; }}
        onPointerUp={() => { drag.current = null; }}
        onPointerMove={e => {
          if (!drag.current) return;
          const perPixel = cropOf(photo).size / VIEW;
          const [dx, dy] = [e.clientX - drag.current.x, e.clientY - drag.current.y];
          drag.current = { x: e.clientX, y: e.clientY };
          setPhoto(p => p && { ...p, cx: p.cx - dx * perPixel, cy: p.cy - dy * perPixel });
        }} />
      <canvas ref={previewRef} width={SIDE} height={SIDE} className="gift-map" aria-label="The carving" />
      <Slider label="Zoom" min={1} max={5} step={0.05} value={photo.zoom}
        onChange={zoom => setPhoto(p => p && { ...p, zoom })} />
    </div>}
    {map && <div className="gift-sliders">
      <Slider label="Height" min={0.5} max={2.4} step={0.01} value={placement.height} onChange={set("height")} />
      <Slider label="Around" min={-Math.PI} max={Math.PI} step={0.01} value={placement.angle} onChange={set("angle")} />
      <Slider label="Size" min={0.35} max={1.4} step={0.01} value={placement.size} onChange={set("size")} />
      <Slider label="Style" min={0} max={1} step={0.01} value={placement.style} onChange={set("style")}
        ends={["Carved", "Wood-burned"]} />
      <button className="gift-look" onClick={() => stage.focusTrunk(placement)}>Look at the face</button>
    </div>}
    {problem && <p className="gift-problem" role="alert">{problem}</p>}
    <div className="gift-row">
      <button onClick={onBack}>Back</button>
      <button className="gift-primary" disabled={!map} onClick={onNext}>Next: plant it</button>
    </div>
  </section>;
}
