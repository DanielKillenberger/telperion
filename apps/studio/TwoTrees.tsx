import { useEffect, useRef, useState } from "react";
import { TWO_TREES } from "telperion";
import { wire } from "telperion/internal/wire";
import { loadModule } from "@telperion/render/module";
import { WebPair } from "@telperion/render/bindings";
import "./two-trees.css";

const twilight = {
  sunRed: .38, sunGreen: .45, sunBlue: .6, skyGlow: .05,
  skyZenithRed: .009, skyZenithGreen: .016, skyZenithBlue: .052,
  skyHorizonRed: .079, skyHorizonGreen: .105, skyHorizonBlue: .18,
};

export function TwoTrees({ seed }: { seed: number }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const [open, setOpen] = useState(false);
  const [status, setStatus] = useState("");
  const [phase, choose] = useState<number | null>(null);
  const seek = useRef<number | null>(null);
  const period = TWO_TREES[0].supernatural.light.period;

  useEffect(() => {
    if (!open) return;
    const surface = canvas.current!;
    let closed = false, request = 0, pair: WebPair | undefined;
    const fail = (error: unknown) => { if (!closed) setStatus(String(error)); };
    async function start() {
      await loadModule();
      if (closed) return;
      const [left, right] = TWO_TREES.map(f => wire({ ...f, skeleton: { ...f.skeleton, seed } }));
      const view = await WebPair.create(surface, left, right, JSON.stringify(twilight));
      if (closed) { view.free(); return; }
      pair = view;
      const start = performance.now();
      function frame(now: number) {
        const ratio = Math.min(2, devicePixelRatio);
        const w = Math.max(1, Math.round(surface.clientWidth * ratio));
        const h = Math.max(1, Math.round(surface.clientHeight * ratio));
        if (surface.width !== w) surface.width = w;
        if (surface.height !== h) surface.height = h;
        try {
          view.frame(w, h, seek.current ?? period / 4 + (now - start) / 1000);
          request = requestAnimationFrame(frame);
        } catch (error) { fail(error); }
      }
      setStatus("");
      request = requestAnimationFrame(frame);
    }
    start().catch(fail);
    return () => { closed = true; cancelAnimationFrame(request); pair?.free(); };
  }, [open, seed, period]);

  return <>
    <button className="pair-open" onClick={() => {
      setStatus("Growing both trees…");
      setOpen(true);
      dialog.current!.showModal();
    }}>View the Two Trees together</button>
    <dialog className="two-trees" ref={dialog} aria-label="Two Trees of Valinor" onClose={() => setOpen(false)}>
      {open && <canvas ref={canvas} aria-label="Telperion and Laurelin"/>}
      <div className="line"><strong>Telperion &amp; Laurelin</strong>
        <button onClick={() => dialog.current!.close()}>Close</button></div>
      {status && <p role="status">{status}</p>}
      <div className="line">
        {["Cycle", "Silver", "Mingling", "Gold"].map((label, i) => {
          const time = i === 0 ? null : (i - 1) * period / 4;
          return <button key={label} aria-pressed={phase === time}
            onClick={() => { seek.current = time; choose(time); }}>{label}</button>;
        })}
      </div>
    </dialog>
  </>;
}
