import { useEffect, useState } from "react";
import { flushSync } from "react-dom";

export const phoneScreen = () => typeof matchMedia === "function" && matchMedia("(max-width: 960px) and (pointer: coarse)").matches;

// One-shot jobs can outlive the panel that requested them. Drop their
// Wasm heaps before freezing and repeat unfinished work on return.
export function suspendJob(stop: () => void, resume: () => void) {
  if (!phoneScreen()) return () => {};
  const hide = (event: PageTransitionEvent) => {
    if (!event.persisted) return;
    stop();
    window.addEventListener("pageshow", resume, { once: true });
  };
  window.addEventListener("pagehide", hide);
  return () => {
    window.removeEventListener("pagehide", hide);
    window.removeEventListener("pageshow", resume);
  };
}

/** A cached page keeps its React state but must leave the device and workers
 * to the next page. Finish effect cleanup before the browser freezes it. */
export function usePageActive() {
  const [active, setActive] = useState(true);
  useEffect(() => suspendJob(
    () => flushSync(() => setActive(false)),
    () => setActive(true),
  ), []);
  return active;
}

// An idle Studio draws no frames, so it may never see a draw error.
// Browsers without a readable configuration still report errors on draw.
interface ConfiguredCanvas {
  getConfiguration?(): {
    device: {
      lost: Promise<unknown>;
      destroy(): void;
      queue: { onSubmittedWorkDone(): Promise<void> };
    };
  } | null;
}

function canvasDevice(canvas: HTMLCanvasElement) {
  const context = canvas.getContext("webgpu") as ConfiguredCanvas | null;
  return context?.getConfiguration?.()?.device;
}

export function drawingQueue(canvas: HTMLCanvasElement) {
  return canvasDevice(canvas)?.queue;
}

export function watchDevice(canvas: HTMLCanvasElement, lost: () => void) {
  const device = canvasDevice(canvas);
  let watching = true;
  void device?.lost.then(() => { if (watching) lost(); });
  return () => {
    watching = false;
    if (phoneScreen()) device?.destroy();
  };
}
