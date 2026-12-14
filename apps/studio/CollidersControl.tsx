import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import type { Stage } from "@telperion/render/rust-stage";
import { Icon } from "./Dock";
import {
  ExportCancelledError,
  formatFitErrorCm,
  type ColliderInspectionResult,
  type ExportWorkerClient,
  type SpecimenSnapshot,
} from "./export-client";

export interface CollidersState {
  enabled: boolean;
  status: "off" | "fitting" | "ready" | "error";
  stageLabel: string;
  result: ColliderInspectionResult | null;
  error: string | null;
  blockedReason: string;
  toggle(): void;
  setEnabled(next: boolean): void;
  retry(): void;
  hide(): void;
  cancel(): void;
}

/** Manages dormant-by-default collision capsule fitting and live renderer overlay upload.
 *  Performs zero worker creation, fitting, or GPU allocation until the user enables it. */
export function useColliders(
  clientRef: RefObject<ExportWorkerClient>,
  stageRef: RefObject<Stage | null>,
  snapshot: SpecimenSnapshot | null,
  blockedReason: string,
  exportDialogOpen: boolean,
  initialEnabled = false,
  onToggle?: (next: boolean) => void,
): CollidersState {
  const [enabled, setEnabledState] = useState(initialEnabled);
  const [status, setStatus] = useState<"off" | "fitting" | "ready" | "error">("off");
  const [stageLabel, setStageLabel] = useState("Fitting capsules");
  const [result, setResult] = useState<ColliderInspectionResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const cacheRef = useRef<ColliderInspectionResult | null>(null);
  const revisionRef = useRef<number | null>(null);
  revisionRef.current = snapshot?.revision ?? null;

  const clearOverlay = useCallback(() => {
    try {
      stageRef.current?.setColliders?.(null);
    } catch {
      // Stage may already be disposed or switching into pair mode.
    }
  }, [stageRef]);

  const hide = useCallback(() => {
    setEnabledState(false);
    setStatus("off");
    setError(null);
    setResult(null);
    cacheRef.current = null;
    clearOverlay();
    if (!exportDialogOpen) {
      clientRef.current.cancel("Colliders hidden");
    }
  }, [clearOverlay, clientRef, exportDialogOpen]);

  const setEnabled = useCallback((next: boolean) => {
    if (!next) {
      hide();
    } else {
      setError(null);
      setEnabledState(true);
    }
  }, [hide]);

  const toggle = useCallback(() => {
    const next = !enabled;
    onToggle?.(next);
    setEnabled(next);
  }, [enabled, onToggle, setEnabled]);

  const retry = useCallback(() => {
    cacheRef.current = null;
    setError(null);
    setAttempt((n) => n + 1);
  }, []);

  const cancel = useCallback(() => {
    hide();
  }, [hide]);

  useEffect(() => {
    if (!enabled) return;

    // Immediately hide stale overlay during rebuild, playback, pair, or leaf view.
    if (blockedReason || snapshot === null) {
      clearOverlay();
      return;
    }

    // Reuse cached fit for the same accepted revision while inspection stays active.
    if (cacheRef.current !== null && cacheRef.current.revision === snapshot.revision) {
      const cached = cacheRef.current;
      setResult(cached);
      setStatus("ready");
      setError(null);
      try {
        stageRef.current?.setColliders?.(
          cached.count > 0 ? { geometry: cached.geometry, runs: cached.runs } : null,
        );
      } catch (err) {
        setStatus("error");
        setError(err instanceof Error ? err.message : String(err));
      }
      return;
    }

    // Never leave old specimen capsules on screen while fitting the new revision.
    clearOverlay();
    // Yield the shared worker while the export dialog is open; once the dialog
    // closes, this effect re-runs and completes collider inspection automatically.
    if (exportDialogOpen) {
      setStatus("off");
      return;
    }
    let active = true;
    setStatus("fitting");
    setStageLabel("Fitting capsules");
    setError(null);
    const targetRev = snapshot.revision;

    clientRef.current
      .inspectColliders(targetRev, snapshot.wire, (stage) => {
        if (active) setStageLabel(stage);
      })
      .then(
        (fitted) => {
          if (!active || revisionRef.current !== targetRev) return;
          cacheRef.current = fitted;
          setResult(fitted);
          setStatus("ready");
          setError(null);
          try {
            stageRef.current?.setColliders?.(
              fitted.count > 0 ? { geometry: fitted.geometry, runs: fitted.runs } : null,
            );
          } catch (err) {
            setStatus("error");
            setError(err instanceof Error ? err.message : String(err));
          }
        },
        (err: unknown) => {
          if (!active) return;
          if (err instanceof ExportCancelledError) {
            setStatus("off");
            return;
          }
          if (revisionRef.current !== targetRev) return;
          setStatus("error");
          setError(err instanceof Error ? err.message : String(err));
          clearOverlay();
        },
      );

    return () => {
      active = false;
    };
  }, [enabled, blockedReason, snapshot, exportDialogOpen, attempt, clearOverlay, clientRef, stageRef]);

  return {
    enabled,
    status,
    stageLabel,
    result,
    error,
    blockedReason,
    toggle,
    setEnabled,
    retry,
    hide,
    cancel,
  };
}

export function CollidersControl({ tool }: { tool: CollidersState }) {
  const disabled = !tool.enabled && !!tool.blockedReason;
  return (
    <div className="colliders-wrap">
      <button
        type="button"
        className={tool.enabled ? "glass colliders-pill active" : "glass colliders-pill"}
        aria-pressed={tool.enabled}
        aria-label={tool.enabled ? "Hide collision capsules" : "Show collision capsules"}
        disabled={disabled}
        title={
          tool.blockedReason ||
          (tool.enabled
            ? "Hide fitted collision capsule wireframe"
            : "Preview fitted trunk and limb collision capsules")
        }
        onClick={tool.toggle}
      >
        <span className="colliders-dot" aria-hidden="true" />
        <Icon name="capsule" />
        <span>Colliders</span>
      </button>

      {tool.enabled && tool.status === "fitting" && (
        <div role="status" className="glass colliders-readout">
          <span className="export-spinner" aria-hidden="true" />
          <span>{tool.stageLabel}…</span>
          <button type="button" className="readout-action" onClick={tool.cancel}>
            Cancel
          </button>
        </div>
      )}

      {tool.enabled && tool.status === "ready" && tool.result && !tool.blockedReason && (
        <div role="status" className="glass colliders-readout">
          <span className="colliders-badge" aria-hidden="true">◉</span>
          <span className="colliders-label">Colliders on</span>
          <span className="colliders-stat">
            {tool.result.count.toLocaleString()}{" "}
            {tool.result.count === 1 ? "capsule" : "capsules"}
          </span>
          <span className="colliders-stat">
            Max fit error {formatFitErrorCm(tool.result.maxFitErrorM)}
          </span>
        </div>
      )}

      {tool.enabled && tool.status === "error" && tool.error && (
        <div role="alert" className="glass colliders-readout colliders-error">
          <span>{tool.error}</span>
          <div className="colliders-actions">
            <button type="button" className="readout-action" onClick={tool.retry}>
              Retry
            </button>
            <button type="button" className="readout-action" onClick={tool.hide}>
              Hide
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
