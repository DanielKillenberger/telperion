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
