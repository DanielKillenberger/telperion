import { useLayoutEffect, useRef } from "react";
import { covered, frame } from "../Phone";
import type { Place } from "./session";

/** Move the whole stage, including the opening picture, out of its place on the sheet. */
export function useFlight(place: Place, key: string | undefined, failed: boolean) {
  const source = useRef<HTMLButtonElement | null>(null);
  const opened = useRef<{ key: string; square: ReturnType<typeof frame> } | null>(null);
  useLayoutEffect(() => {
    const root = source.current?.closest<HTMLElement>("main");
    if (root && opened.current && place !== "sheet") opened.current.square = frame(root, covered(root));
  });
  useLayoutEffect(() => {
    const card = source.current, root = card?.closest<HTMLElement>("main");
    const stage = root?.querySelector<HTMLElement>(".stage-window");
    if (!card || !root || !stage) return;
    const back = place === "sheet";
    if (!back && (place !== "find" || key !== card.dataset.opens || opened.current)) return;
    const clear = () => { delete root.dataset.flight; };
    if (failed) { clear(); source.current = null; opened.current = null; return; }
    const prior = opened.current;
    if (back) {
      source.current = null;
      opened.current = null;
      if (!prior || prior.key !== card.dataset.find) return;
      card.focus({ preventScroll: true });
    }
    const square = prior?.square ?? frame(root, covered(root));
    if (!back) opened.current = { key: card.dataset.find!, square };
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const rect = (card.querySelector("img") ?? card).getBoundingClientRect(), bounds = root.getBoundingClientRect();
    if (!rect.width || rect.bottom <= bounds.top || rect.top >= bounds.bottom) return;
    const { left, top, right, bottom } = square;
    const scale = rect.width / (bounds.width - left - right);
    const x = rect.x - bounds.x - left * scale, y = rect.y - bounds.y - top * scale;
    root.dataset.flight = back ? "back" : "forward";
    const timing = { fill: "backwards", duration: 740, direction: back ? "reverse" : "normal" } as const;
    const motion = stage.animate([
      { transform: `translate(${x}px, ${y}px) scale(${scale})`,
        clipPath: `inset(${top}px ${right}px ${bottom}px ${left}px round 7px)` },
      { transform: "none", clipPath: "inset(0 round 0)" },
    ], { ...timing, easing: "cubic-bezier(.4,.1,.18,1)" });
    const fade = stage.animate([{ opacity: 0 }, { opacity: 1, offset: 0.24 }, { opacity: 1 }], timing);
    motion.onfinish = clear;
    return () => { motion.cancel(); fade.cancel(); clear(); };
  }, [place, key, failed]);
  return (card: HTMLButtonElement) => {
    opened.current = null;
    source.current = card;
  };
}
