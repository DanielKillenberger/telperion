import { useEffect, useState } from "react";
import { flushSync } from "react-dom";

export const phoneScreen = () => matchMedia("(max-width: 960px) and (pointer: coarse)").matches;

/** A cached page keeps its React state but must leave the device and workers
 * to the next page. Finish effect cleanup before the browser freezes it. */
export function usePageActive() {
  const [active, setActive] = useState(true);
  useEffect(() => {
    if (!phoneScreen()) return;
    const hide = (event: PageTransitionEvent) => {
      if (event.persisted) flushSync(() => setActive(false));
    };
    const show = (event: PageTransitionEvent) => {
      if (event.persisted) setActive(true);
    };
    addEventListener("pagehide", hide);
    addEventListener("pageshow", show);
    return () => {
      removeEventListener("pagehide", hide);
      removeEventListener("pageshow", show);
    };
  }, []);
  return active;
}
