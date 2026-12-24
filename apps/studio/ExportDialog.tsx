import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { Icon } from "./Dock";
import {
  createGlbDownload,
  DEFAULT_EXPORT_OPTIONS,
  deriveFilename,
  ExportCancelledError,
  formatBytes,
  sanitizeFilename,
  type DetailLevel,
  type DownloadEnv,
  type DownloadHandle,
  type ExportWorkerClient,
  type PreparedExportResult,
  type SpecimenSnapshot,
  type WorkerExportOptions,
} from "./export-client";

export interface ExportDialogProps {
  open: boolean;
  onClose(): void;
  clientRef: RefObject<ExportWorkerClient>;
  snapshot: SpecimenSnapshot | null;
  busyReason: string;
  downloadEnv?: DownloadEnv;
}

const OPTION_DEBOUNCE_MS = 120;

export function ExportDialog({
  open,
  onClose,
  clientRef,
  snapshot,
  busyReason,
  downloadEnv,
}: ExportDialogProps) {
  const dialogRef = useRef<HTMLDialogElement | null>(null);
  const [options, setOptions] = useState<WorkerExportOptions>(DEFAULT_EXPORT_OPTIONS);
  const [filename, setFilename] = useState("");
  const editedRevisionRef = useRef<number | null>(null);

  const [phase, setPhase] = useState<
    "idle" | "preparing" | "ready" | "writing" | "complete" | "error"
  >("idle");
  const [stageLabel, setStageLabel] = useState("Preparing geometry");
  const [elapsedSec, setElapsedSec] = useState(0);
  const [prepared, setPrepared] = useState<PreparedExportResult | null>(null);
  const [download, setDownload] = useState<DownloadHandle | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [retryTick, setRetryTick] = useState(0);

  const revisionRef = useRef<number | null>(null);
  revisionRef.current = snapshot?.revision ?? null;
  const openRef = useRef(open);
  openRef.current = open;
  const encodeTokenRef = useRef(0);
  const downloadRef = useRef<DownloadHandle | null>(null);
  downloadRef.current = download;

  const clearDownload = useCallback(() => {
    if (downloadRef.current !== null) {
      downloadRef.current.revoke();
      downloadRef.current = null;
      setDownload(null);
    }
  }, []);

  // Derive filename when specimen changes unless the user edited it for this revision.
  useEffect(() => {
    if (!snapshot) return;
    if (editedRevisionRef.current !== snapshot.revision) {
      setFilename(deriveFilename(snapshot));
    }
  }, [snapshot]);

  // Synchronize native <dialog> modal open/close state and focus restoration.
  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (open && !dialog.open) {
      dialog.showModal();
    } else if (!open && dialog.open) {
      dialog.close();
    }
  }, [open]);

  // Elapsed timer during synchronous Rust worker operations (never fabricated %).
  useEffect(() => {
    if (phase !== "preparing" && phase !== "writing") {
      setElapsedSec(0);
      return;
    }
    const started = performance.now();
    setElapsedSec(0);
    const id = window.setInterval(() => {
      setElapsedSec((performance.now() - started) / 1000);
    }, 100);
    return () => window.clearInterval(id);
  }, [phase]);

  // Cleanup when dialog closes or unmounts. Always cancel pending export work
  // and invalidate any in-flight encode callback (already uploaded collider
  // previews stay cached on the WebGPU stage independently).
  const handleClose = useCallback(() => {
    encodeTokenRef.current += 1;
    clearDownload();
    setPrepared(null);
    setError(null);
    setPhase("idle");
    clientRef.current.cancel("Export dialog closed");
    onClose();
  }, [clearDownload, clientRef, onClose]);

  // Debounced preparation whenever dialog is open and specimen or options change.
  useEffect(() => {
    if (!open) return;
    encodeTokenRef.current += 1;
    clearDownload();
    setPrepared(null);
    setError(null);

    if (busyReason || snapshot === null) {
      setPhase("idle");
      return;
    }

    let active = true;
    const targetRev = snapshot.revision;
    const targetWire = snapshot.wire;
    const targetOptions = { ...options };

    setPhase("preparing");
    setStageLabel("Preparing geometry");

    const timer = window.setTimeout(() => {
      if (!active) return;
      clientRef.current
        .prepare(targetRev, targetWire, targetOptions, (stage) => {
          if (active) setStageLabel(stage);
        })
        .then(
          (res) => {
            if (!active || revisionRef.current !== targetRev) return;
            setPrepared(res);
            setPhase("ready");
            setError(null);
          },
          (err: unknown) => {
            if (!active || err instanceof ExportCancelledError) return;
            if (revisionRef.current !== targetRev) return;
            setPhase("error");
            setError(err instanceof Error ? err.message : String(err));
          },
        );
    }, OPTION_DEBOUNCE_MS);

    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [open, snapshot, options, busyReason, retryTick, clearDownload, clientRef]);

  const handleDownload = useCallback(async () => {
    if (!prepared || !snapshot || busyReason) return;
    const targetRev = prepared.revision;
    const token = ++encodeTokenRef.current;
    const fallback = deriveFilename(snapshot);
    const safeName = sanitizeFilename(filename, fallback);
    setFilename(safeName);
    clearDownload();
    setPhase("writing");
    setStageLabel("Writing GLB");
    setError(null);

    try {
      const encoded = await clientRef.current.encode(
        prepared.revision,
        prepared.preparedId,
        (stage) => {
          if (openRef.current && encodeTokenRef.current === token) {
            setStageLabel(stage);
          }
        },
      );
      if (!openRef.current || encodeTokenRef.current !== token || revisionRef.current !== targetRev) {
        return;
      }
      const handle = clientRef.current.registerDownload(
        createGlbDownload(encoded.buffer, safeName, downloadEnv),
      );
      setDownload(handle);
      handle.trigger();
      setPhase("complete");
      // The Blob now holds the GLB bytes for "Download again"; reclaim worker Wasm memory.
      clientRef.current.reclaimMemory();
    } catch (err) {
      if (err instanceof ExportCancelledError) {
        if (openRef.current && encodeTokenRef.current === token && revisionRef.current === targetRev && prepared) {
          setPhase("ready");
        }
        return;
      }
      if (!openRef.current || encodeTokenRef.current !== token || revisionRef.current !== targetRev) {
        return;
      }
      setPhase("error");
      setError(err instanceof Error ? err.message : String(err));
    }
  }, [prepared, snapshot, busyReason, filename, clearDownload, clientRef, downloadEnv]);

  const handleCancelExport = useCallback(() => {
    encodeTokenRef.current += 1;
    clientRef.current.cancel("Export cancelled by user");
    setPrepared(null);
    setPhase("idle");
    // Re-prepare cleanly if still open and ready so user can adjust or retry.
    if (open && snapshot && !busyReason) {
      setRetryTick((n) => n + 1);
    }
  }, [clientRef, open, snapshot, busyReason]);

  const handleDownloadAgain = useCallback(() => {
    if (!downloadRef.current) return;
    try {
      downloadRef.current.trigger();
    } catch (err) {
      setPhase("error");
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  const updateOption = <K extends keyof WorkerExportOptions>(
    key: K,
    value: WorkerExportOptions[K],
  ) => {
    setOptions((prev) => ({ ...prev, [key]: value }));
  };

  const summary = prepared?.summary ?? null;
  const totalRenderedTris = summary ? summary.woodTriangles + summary.foliageTriangles : 0;
  const canDownload =
    !busyReason && snapshot !== null && prepared !== null && (phase === "ready" || phase === "complete");

  return (
    <dialog
      ref={dialogRef}
      className="glass export-dialog"
      aria-labelledby="export-dialog-title"
      onCancel={(event) => {
        event.preventDefault();
        handleClose();
      }}
      onClick={(event) => {
        if (event.target === dialogRef.current) handleClose();
      }}
    >
      <div className="export-sheet">
        <header className="export-head">
          <h2 id="export-dialog-title">Export .glb</h2>
          <button
            type="button"
            className="export-close"
            aria-label="Close export dialog"
            onClick={handleClose}
          >
            ×
          </button>
        </header>

        <div className="export-body">
          <div className="export-specimen">
            {snapshot ? (
              <p className="export-specimen-meta">
                <strong>{snapshot.name}</strong> · {snapshot.age}{" "}
                {snapshot.age === 1 ? "year" : "years"} · seed {snapshot.seed}
              </p>
            ) : (
              <p className="export-specimen-meta">Waiting for an accepted tree…</p>
            )}
            <label className="export-filename-label" htmlFor="export-filename">
              Filename
            </label>
            <input
              id="export-filename"
              type="text"
              className="export-filename"
              value={filename}
              disabled={!snapshot || phase === "writing"}
              onChange={(event) => {
                editedRevisionRef.current = snapshot?.revision ?? null;
                setFilename(event.target.value);
              }}
              aria-describedby="export-filename-hint"
            />
            <span id="export-filename-hint" className="export-hint">
              Saved locally as a glTF 2.0 binary (.glb). No data leaves your browser.
            </span>
          </div>

          <section className="export-group" aria-label="Include in export">
            <h3>Include</h3>
            <label className="export-check">
              <input
                type="checkbox"
                checked={options.skin}
                disabled={phase === "writing"}
                onChange={(e) => updateOption("skin", e.target.checked)}
              />
              <span>
                <strong>Skinned rig</strong>
                <small>Adds MotionHierarchy joints and skin weights. No animation clips.</small>
              </span>
            </label>

            <label className="export-check">
              <input
                type="checkbox"
                checked={options.foliage}
                disabled={phase === "writing"}
                onChange={(e) => updateOption("foliage", e.target.checked)}
              />
              <span>
                <strong>Foliage</strong>
                <small>Includes instanced leaves and flowers. Requires instancing support.</small>
              </span>
            </label>

            <label className="export-check">
              <input
                type="checkbox"
                checked={options.colliders}
                disabled={phase === "writing"}
                onChange={(e) => updateOption("colliders", e.target.checked)}
              />
              <span>
                <strong>Collision capsules</strong>
                <small>
                  Stores fitted capsule shapes in glTF extras for your engine to build physics
                  bodies.
                </small>
              </span>
            </label>
          </section>

          <section className="export-group" aria-label="Export geometry detail">
            <h3>Detail</h3>
            <div className="export-detail-row">
              <label htmlFor="export-wood-detail">
                <strong>Wood</strong>
                <small>Lower settings reduce roundness and geometry.</small>
              </label>
              <select
                id="export-wood-detail"
                value={options.woodDetail}
                disabled={phase === "writing"}
                onChange={(e) => updateOption("woodDetail", e.target.value as DetailLevel)}
              >
                <option value="full">Full</option>
                <option value="balanced">Balanced</option>
                <option value="light">Light</option>
              </select>
            </div>

            <div className="export-detail-row">
              <label htmlFor="export-foliage-detail">
                <strong>Foliage</strong>
                <small>Lower settings keep a smaller share of leaves.</small>
              </label>
              <select
                id="export-foliage-detail"
                value={options.foliageDetail}
                disabled={!options.foliage || phase === "writing"}
                onChange={(e) => updateOption("foliageDetail", e.target.value as DetailLevel)}
              >
                <option value="full">Full</option>
                <option value="balanced">Balanced</option>
                <option value="light">Light</option>
              </select>
            </div>
          </section>

          <div className="export-status-box">
            {busyReason ? (
              <div role="status" className="export-live">
                <p className="export-busy-msg">{busyReason}</p>
              </div>
            ) : phase === "error" && error ? (
              <div role="alert" className="export-error-box">
                <p className="export-error-msg">{error}</p>
                <div className="export-retry-row">
                  <button type="button" onClick={() => setRetryTick((n) => n + 1)}>
                    Retry
                  </button>
                  {(options.woodDetail !== "light" ||
                    (options.foliage && options.foliageDetail !== "light")) && (
                    <button
                      type="button"
                      onClick={() =>
                        setOptions((prev) => ({
                          ...prev,
                          woodDetail: "light",
                          foliageDetail: "light",
                        }))
                      }
                    >
                      Try Light detail
                    </button>
                  )}
                  {options.foliage && (
                    <button type="button" onClick={() => updateOption("foliage", false)}>
                      Try without foliage
                    </button>
                  )}
                  {options.skin && (
                    <button type="button" onClick={() => updateOption("skin", false)}>
                      Try static wood
                    </button>
                  )}
                </div>
              </div>
            ) : phase === "preparing" || phase === "writing" ? (
              <div role="status" aria-live="polite" className="export-live export-progress">
                <span className="export-spinner" aria-hidden="true" />
                <span>
                  {stageLabel}… <span className="export-elapsed">{elapsedSec.toFixed(1)}s</span>
                </span>
              </div>
            ) : phase === "complete" && download ? (
              <div role="status" aria-live="polite" className="export-live export-complete">
                <p className="export-done-line">
                  <strong>Downloaded {formatBytes(download.byteLength)}</strong>{" "}
                  <span>({download.byteLength.toLocaleString()} bytes)</span>
                </p>
                {summary && (
                  <p className="export-substats">
                    {summary.woodTriangles.toLocaleString()} wood tris
                    {options.foliage
                      ? ` · ${summary.foliageTriangles.toLocaleString()} rendered foliage tris`
                      : ""}
                    {options.colliders ? ` · ${summary.capsuleCount} capsules` : ""}
                    {options.skin ? ` · ${summary.jointCount} joints` : ""}
                  </p>
                )}
              </div>
            ) : summary ? (
              <div role="status" aria-live="polite" className="export-live export-summary">
                <div className="export-summary-top">
                  <span>≈ {totalRenderedTris.toLocaleString()} rendered triangles</span>
                  <strong>≈ {formatBytes(summary.estimatedBytes)}</strong>
                </div>
                <p className="export-substats">
                  {summary.woodTriangles.toLocaleString()} wood
                  {options.foliage
                    ? ` · ${summary.foliageTriangles.toLocaleString()} rendered foliage (${summary.foliageInstances.toLocaleString()} instances; ${summary.foliageElementTriangles.toLocaleString()} stored element tris)`
                    : " · no foliage"}
                </p>
                <p className="export-substats">
                  {options.colliders
                    ? `${summary.capsuleCount.toLocaleString()} ${summary.capsuleCount === 1 ? "capsule" : "capsules"}`
                    : "No capsules"}
                  {options.skin ? ` · ${summary.jointCount.toLocaleString()} joints` : " · Static wood"}
                </p>
              </div>
            ) : (
              <div role="status" className="export-live">
                <p className="export-substats">Select options to prepare export.</p>
              </div>
            )}
          </div>

          <section className="export-group" aria-label="Grow trees in your own project">
            <h3>Grow trees in your project</h3>
            <p className="export-links">
              <a href="https://www.npmjs.com/package/telperion">npm package</a> for JavaScript. With
              Three.js 0.187 or 0.188 its trees have Studio's bark relief, leaf veins and light in the
              crown.{" "}
              <a href="https://github.com/DanielKillenberger/telperion/blob/master/CHANGELOG.md">
                What is new
              </a>
            </p>
            <p className="export-links">
              <a href="https://github.com/DanielKillenberger/telperion/blob/master/docs/unreal-plugin.md">
                Unreal Engine 5.9 plugin
              </a>{" "}
              for Linux (beta), as a ready-made download. The trees grow, sway and fall in the game.
            </p>
          </section>
        </div>

        <footer className="export-foot">
          {phase === "writing" ? (
            <button type="button" onClick={handleCancelExport}>
              Cancel export
            </button>
          ) : (
            <button type="button" onClick={handleClose}>
              Cancel
            </button>
          )}

          {phase === "complete" && download ? (
            <button type="button" className="accent" onClick={handleDownloadAgain}>
              <Icon name="download" />
              Download again
            </button>
          ) : (
            <button
              type="button"
              className="accent"
              disabled={!canDownload}
              onClick={handleDownload}
            >
              <Icon name="download" />
              {phase === "writing" ? "Writing GLB…" : "Download .glb"}
            </button>
          )}
        </footer>
      </div>
    </dialog>
  );
}
