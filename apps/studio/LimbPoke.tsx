import { useCallback, useLayoutEffect, useRef, useState, type RefObject } from "react";
import type { Guide, PokeSettings, Stage } from "@telperion/render/rust-stage";
import "./limb-poke.css";

export const initialPoke: PokeSettings = { enabled: false, pin: false, radiusFraction: .1, strength: 1 };

export function useLimbPoke(stage: RefObject<Stage | null>, unavailable: string, drawer: boolean) {
  const [settings, set] = useState(initialPoke);
  const [pinned, setPinned] = useState(false);
  const [open, show] = useState(false);
  const [hint, suggest] = useState<"start" | "reframe" | null>(null);
  const overlay = useRef<SVGSVGElement>(null);
  const chevron = useRef<HTMLButtonElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const enabled = settings.enabled && !unavailable && !drawer;
  const update = (patch: Partial<PokeSettings>) => set(prev => ({ ...prev, ...patch }));

  useLayoutEffect(() => {
    stage.current?.poke?.configure({ ...settings, enabled });
    if (unavailable) stage.current?.poke?.release();
    if (unavailable || drawer) {
      show(false);
      if (settings.enabled) update({ enabled: false });
    }
  }, [stage, settings, enabled, unavailable, drawer]);

  function close() {
    show(false);
    chevron.current?.focus();
  }
  function release() {
    stage.current?.poke?.release();
    button.current?.focus();
  }
  const escape = useCallback(() => {
    if (open) close();
    else if (pinned) release();
    else if (enabled) update({ enabled: false });
    else return false;
    return true;
  }, [open, pinned, enabled, stage]);
  const events = {
    guide(value: Guide | null) {
      const svg = overlay.current;
      if (!svg) return;
      svg.style.display = value ? "block" : "none";
      if (!value) return;
      const { x, y, radius, state, angle } = value;
      svg.dataset.state = state;
      svg.style.width = svg.style.height = 2 * radius + "px";
      svg.style.transform = `translate(${x-radius}px,${y-radius}px)`;
      svg.style.setProperty("--direction", angle + "rad");
    },
    pinned(value: boolean) {
      setPinned(value);
      if (value) update({ enabled: false });
    },
    started(needsFrame: boolean) { show(false); suggest(needsFrame ? "reframe" : null); },
  };
  function toggle() {
    if (pinned) stage.current?.poke?.release();
    update({ enabled: !enabled });
    suggest(enabled ? null : "start");
    show(false);
  }
  return { events, escape, enabled, settings, pinned, open, hint, overlay, button, chevron,
    update, close, show, release, toggle, drawer, unavailable };
}

export function PokeSettingsPanel({ settings, size, update, close }: {
  settings: PokeSettings; size: number; update(patch: Partial<PokeSettings>): void; close(): void;
}) {
  const metres = (size * settings.radiusFraction).toLocaleString("en", { maximumSignificantDigits: 3 }) + " m";
  const strength = settings.strength.toFixed(1) + "×";
  return <div className="glass poke-panel" role="group" aria-label="Branch settings">
    <div><strong>Push branches</strong><button aria-label="Close settings" onClick={close}>×</button></div>
    <label><span>Radius <output>{metres}</output></span>
      <input aria-label="Radius" type="range" min=".025" max=".25" step=".001" value={settings.radiusFraction}
        aria-valuetext={metres} onChange={e => update({ radiusFraction: e.target.valueAsNumber })}/>
    </label>
    <label><span>Push <output>{strength}</output></span>
      <input aria-label="Push" type="range" min=".1" max="4" step=".1" value={settings.strength}
        aria-valuetext={strength} onChange={e => update({ strength: e.target.valueAsNumber })}/>
      <span className="poke-scale">Gentle <span>Firm</span></span>
    </label>
    <label className="line"><input type="checkbox" checked={settings.pin}
      onChange={e => update({ pin: e.target.checked })}/>Pin obstacle</label>
  </div>;
}

export function LimbPoke({ tool, size }: { tool: ReturnType<typeof useLimbPoke>; size: number }) {
  const { enabled, settings, pinned, open, hint, drawer, unavailable } = tool;
  return <>
    <svg ref={tool.overlay} aria-hidden="true" className="poke-guide" viewBox="-50 -50 100 100">
      <defs><radialGradient id="poke-fill">
        <stop stopColor="#d2f29a" stopOpacity="0"/>
        <stop offset="1" stopColor="#d2f29a" stopOpacity=".16"/>
      </radialGradient></defs>
      <circle r="50" fill="url(#poke-fill)" stroke="#101d18" strokeWidth="4" vectorEffect="non-scaling-stroke"/>
      <circle r="50" fill="none" stroke="#d2f29a" strokeWidth="2" vectorEffect="non-scaling-stroke"/>
      <path d="M43.3 -25 A50 50 0 0 1 43.3 25" fill="none" stroke="white" strokeWidth="4"
        vectorEffect="non-scaling-stroke"/>
      <path d="M0 13V0 M-7 0H7L4 -5V-11H-4V-5Z" fill="#20301b" stroke="#efffd4" strokeWidth="2"/>
    </svg>
    <div className="gd-canvas-tools">
      {!drawer && <div className="glass poke-pill" title={unavailable || undefined}>
        <button ref={tool.button} aria-pressed={enabled} aria-label="Push branches" disabled={!!unavailable}
          onClick={tool.toggle}>
          <svg width="21" height="21" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
            <path d="M8 21 3 14q-1-3 2-2l3 3V6a1.5 1.5 0 0 1 3 0v6-3a1.5 1.5 0 0 1 3 0v3-1a1.5 1.5 0 0 1 3 0v2q3-2 3 1v3l-2 4Z M14 5q1-4 7-4-1 5-7 4Z"/>
          </svg>
          {enabled ? "Pushing" : pinned ? "Pinned" : "Push branches"}
        </button>
        <button ref={tool.chevron} aria-label="Push settings" aria-expanded={open} disabled={!!unavailable}
          onClick={() => tool.show(!open)}>▾</button>
        {open && <PokeSettingsPanel settings={settings} size={size} update={tool.update} close={tool.close}/>}
        {enabled && hint && !open && <span className="glass poke-hint" role="status">{hint === "reframe" ?
          "Reframe the tree to push branches." : settings.pin ?
          "Place a sphere. Release it whenever you like." : "Drag through the crown. Let go to release."}</span>}
      </div>}
      {pinned && <div className="glass poke-pill"><button onClick={tool.release}>Release</button></div>}
      <span className="poke-status" role="status">{unavailable || (pinned ? "Obstacle pinned" :
        enabled ? "Drag to push branches" : "Drag to orbit")}</span>
    </div>
  </>;
}
