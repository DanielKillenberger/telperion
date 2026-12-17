import { useEffect, useState, type RefObject } from "react";
import type { DiagnosticMode, Renderer } from "./render";
import "./inspect.css";

type Controls = Pick<Renderer, "setDiagnosticMode" | "setLodFrozen">;

export function useInspection(target: RefObject<Controls | null>, ready: boolean) {
  const [frozen, setFrozen] = useState(false);
  const [mode, setMode] = useState<DiagnosticMode>("off");
  useEffect(() => {
    if (ready) target.current?.setLodFrozen(frozen);
  }, [target, ready, frozen]);
  useEffect(() => {
    if (ready) target.current?.setDiagnosticMode(mode);
  }, [target, ready, mode]);
  useEffect(() => {
    const shortcut = (event: KeyboardEvent) => {
      if (!ready || event.defaultPrevented || event.repeat || event.altKey || event.ctrlKey ||
          event.metaKey || event.key.toLowerCase() !== "l") return;
      if (document.querySelector("dialog[open]")) return;
      const el = event.target;
      if (el instanceof HTMLElement && (el.isContentEditable || el.matches("input, textarea, select"))) return;
      event.preventDefault();
      setFrozen(value => !value);
    };
    window.addEventListener("keydown", shortcut);
    return () => window.removeEventListener("keydown", shortcut);
  }, [ready]);
  return { frozen, setFrozen, mode, setMode, ready };
}

export function InspectLod({ frozen, setFrozen, mode, setMode, ready }: ReturnType<typeof useInspection>) {
  return <div className="inspect-lod" role="group" aria-label="Inspect LOD">
    <strong>Inspect LOD</strong>
    <button type="button" disabled={!ready} aria-pressed={frozen} aria-keyshortcuts="L"
      onClick={() => setFrozen(!frozen)}>Freeze LOD <kbd>L</kbd></button>
    <select aria-label="Render mode" disabled={!ready} value={mode}
      onChange={e => setMode(e.target.value as DiagnosticMode)}>
      <option value="off">Off</option>
      <option value="lod-tier">LOD tier</option>
      <option value="foliage-level">Foliage level</option>
      <option value="wind-activity">Wind activity</option>
    </select>
    {mode !== "off" && <span className="inspect-key">{mode === "lod-tier"
      ? "Hero · mint   Mid · amber   Far · violet"
      : mode === "wind-activity" ? "Still · blue   Moving · cyan to red"
      : "Leaves · blue to gold   Clusters · violet to red"}</span>}
  </div>;
}
