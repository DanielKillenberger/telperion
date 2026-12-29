import { useCallback, useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode, type RefObject } from "react";
import type { Stage } from "@telperion/render/rust-stage";
import { margin } from "./explore/picture";
import { Icon } from "./Dock";

/* ------------------------------------------------------------------ *
 * THE STUDIO ON A PHONE
 *
 * The tree is the screen. Over it lie a slim top row, one bar at the
 * bottom, and at most one sheet the bar's buttons open; Hide clears all
 * of it but the button that brings it back. Every control in here is the
 * desktop's own (`Dock.tsx`, `Lighting.tsx`, `TwoTrees.tsx`): this file
 * decides only where they stand, and tells the stage which part of the
 * canvas they leave free.
 * ------------------------------------------------------------------ */

export type SheetName = "menu" | "grow" | "light" | "motion" | "view" | "trees";

export interface Phone {
  /** Whether the screen is a phone's at all. */
  on: boolean;
  root: RefObject<HTMLElement | null>;
  sheet: SheetName | null;
  hidden: boolean;
  open(sheet: SheetName | null): void;
  /** Closes what is open and gives the focus back to what opened it. */
  close(): void;
  setHidden(hidden: boolean): void;
}

/** A finger must travel this far, in CSS pixels, to be moving the tree. */
const MOVING = 8;
/** The least the keyboard takes: less is the browser's own bars. */
const KEYBOARD = 120;

const opener = (root: HTMLElement | null, name: string) =>
  root?.parentElement?.querySelector<HTMLElement>(`[data-opens="${name}"]`)?.focus({ preventScroll: true });

/** How far the marked controls reach in from each edge. Read from the
 *  layout, so a sheet still sliding in or lifted over a keyboard counts
 *  where it comes to rest. The style says which edge each belongs to
 *  (`phone.css`, which `GrowerDev.tsx` loads after every other sheet). */
export function covered(root: HTMLElement) {
  const insets = { top: 0, right: 0, bottom: 0, left: 0 };
  for (const part of root.querySelectorAll<HTMLElement>("[data-covers]")) {
    if (!part.getClientRects().length) continue;
    const edge = getComputedStyle(part).getPropertyValue("--covers").trim();
    if (edge === "top") insets.top = Math.max(insets.top, part.offsetTop + part.offsetHeight);
    if (edge === "bottom") insets.bottom = Math.max(insets.bottom, root.clientHeight - part.offsetTop);
    if (edge === "right") insets.right = Math.max(insets.right, root.clientWidth - part.offsetLeft);
  }
  return insets;
}

/** The gallery card and live tree share the same square, with space for the figure. */
export function frame(root: HTMLElement, free: ReturnType<typeof covered>) {
  const w = root.clientWidth, h = root.clientHeight;
  const side = Math.max(1, Math.min((w - free.left - free.right) * 0.83, h - free.top - free.bottom));
  const x = (w - side + free.left - free.right) / 2;
  const y = (h - side + free.top - free.bottom) / 2;
  return { left: x, right: w - side - x, top: y, bottom: h - side - y };
}

/** `panel` is whether the editing panel stands on screen, and `setPanel` opens it;
 *  `subject` is what stands on the canvas, whose sheets close with it;
 *  `layout` names whatever else decides which controls stand on screen. */
export function usePhone(stage: RefObject<Stage | null>, { on, covers = false, ready, panel, setPanel, subject, layout }: {
  /** `covers` where a wide screen's controls take room from the tree as well. */
  on: boolean; covers?: boolean; ready: boolean; panel: boolean; setPanel(open: boolean): void; subject: string; layout: string;
}): Phone {
  const root = useRef<HTMLElement>(null);
  const [sheet, setSheet] = useState<SheetName | null>(null);
  const [hidden, setHidden] = useState(false);
  const typing = useRef(false);

  const open = useCallback((next: SheetName | null) => {
    setSheet(next);
    if (on && next) setPanel(false);
  }, [on, setPanel]);
  const close = useCallback(() => {
    if (sheet) requestAnimationFrame(() => opener(root.current, sheet));
    setSheet(null);
    if (!sheet || on) setPanel(false);
  }, [sheet, on, setPanel]);

  /* The panel takes the sheet's place, from wherever it was opened, and the
     focus with it; closed, the focus goes back to Edit. */
  const was = useRef(panel);
  useEffect(() => {
    if (was.current === panel) return;
    was.current = panel;
    if (!panel) return sheet ? undefined : opener(root.current, "edit");
    setSheet(null);
    setHidden(false);
    const drawer = root.current?.querySelector<HTMLElement>("#drawer");
    drawer?.focus({ preventScroll: true });
    if (on) drawer?.querySelector(".env-inspector:has(.env-actions)")?.scrollIntoView({ block: "end" });
  }, [on, panel, sheet]);
  useEffect(() => { if (!on) { setSheet(null); setHidden(false); } }, [on]);
  useEffect(() => setSheet(null), [subject]);

  useLayoutEffect(() => {
    const main = root.current, live = stage.current;
    if (!main || !live || !ready) return;
    if (!on && !covers) { live.setFree(null); return; }
    const glide = !matchMedia("(prefers-reduced-motion: reduce)").matches;
    const say = () => {
      if (typing.current || stage.current !== live) return;
      const free = covered(main);
      const find = main.classList.contains("finding");
      // The wind sheet leaves the whole space above it to the moving crown.
      const useStage = subject === "tree" && sheet === "motion" || !on && subject === "blend";
      const area = useStage ? free : margin(frame(main, free), main.clientWidth);
      live.setFree(hidden ? null : area, glide && !find);
    };
    say();
    const watch = new ResizeObserver(say);
    watch.observe(main);
    main.querySelectorAll("[data-covers]").forEach(part => watch.observe(part));
    return () => watch.disconnect();
  }, [stage, on, covers, ready, hidden, sheet, panel, layout, subject]);

  /* The keyboard covers the bottom of the page without resizing it: the
     controls are lifted over it, and the tree is left where it is. */
  useEffect(() => {
    const view = window.visualViewport;
    if (!on || !view) return;
    const lift = () => {
      const main = root.current;
      if (!main) return;
      const under = view.scale > 1.01 ? 0 : main.offsetTop + main.clientHeight - view.height - view.offsetTop;
      typing.current = under > KEYBOARD;
      main.style.setProperty("--keyboard", `${typing.current ? under : 0}px`);
      main.toggleAttribute("data-typing", typing.current);
      if (typing.current) document.activeElement?.scrollIntoView({ block: "nearest" });
    };
    lift();
    view.addEventListener("resize", lift);
    view.addEventListener("scroll", lift);
    return () => {
      view.removeEventListener("resize", lift);
      view.removeEventListener("scroll", lift);
      typing.current = false;
      root.current?.style.removeProperty("--keyboard");
      root.current?.removeAttribute("data-typing");
    };
  }, [on]);

  /* While a finger moves the tree the controls stand back. It is marked on
     the page itself, so a drag renders nothing. */
  useEffect(() => {
    const canvas = root.current?.querySelector("canvas");
    if (!on || !canvas) return;
    const fingers = new Map<number, [number, number]>();
    const mark = (moving: boolean) => root.current?.toggleAttribute("data-moving", moving);
    const down = (event: globalThis.PointerEvent) => {
      if (event.pointerType !== "mouse") fingers.set(event.pointerId, [event.clientX, event.clientY]);
    };
    const move = (event: globalThis.PointerEvent) => {
      const from = fingers.get(event.pointerId);
      if (from && Math.hypot(event.clientX - from[0], event.clientY - from[1]) > MOVING) mark(true);
    };
    const up = (event: globalThis.PointerEvent) => {
      fingers.delete(event.pointerId);
      if (!fingers.size) mark(false);
    };
    const ends = ["pointerup", "pointercancel", "lostpointercapture"] as const;
    canvas.addEventListener("pointerdown", down);
    canvas.addEventListener("pointermove", move);
    ends.forEach(type => canvas.addEventListener(type, up));
    return () => {
      canvas.removeEventListener("pointerdown", down);
      canvas.removeEventListener("pointermove", move);
      ends.forEach(type => canvas.removeEventListener(type, up));
      mark(false);
    };
  }, [on]);

  return { on, root, sheet, hidden, open, close, setHidden };
}

/** The top row: what is on the canvas, then its buttons, and Hide last, which
 *  stays in its corner as Show when all the rest is gone. */
export function PhoneTop({ phone, children, below }: { phone: Phone; children: ReactNode; below?: ReactNode }) {
  return <div className="phone-top" data-covers>
    {children}
    <button className="glass phone-hide" onClick={() => phone.setHidden(!phone.hidden)}
      aria-label={phone.hidden ? "Show controls" : "Hide controls"}>
      <Icon name={phone.hidden ? "eye" : "hide"}/>{phone.hidden ? "Show" : "Hide"}
    </button>
    {below}
  </div>;
}

/** Pulls the sheet it heads down and away with a finger. */
function usePull(onClose: () => void) {
  const from = useRef<{ y: number; at: number } | null>(null);
  const sheet = (event: PointerEvent) => event.currentTarget.closest<HTMLElement>("[data-pulls]");
  const end = (event: PointerEvent, lifted: boolean) => {
    const start = from.current, moved = sheet(event);
    from.current = null;
    if (!start || !moved) return;
    const pulled = event.clientY - start.y;
    const flung = pulled > 24 && pulled / Math.max(1, event.timeStamp - start.at) > 0.5;
    moved.style.translate = "";
    if (lifted && (pulled > 70 || flung)) onClose();
  };
  return {
    onPointerDown: (event: PointerEvent) => {
      if ((event.target as Element).closest("button")) return;
      from.current = { y: event.clientY, at: event.timeStamp };
      event.currentTarget.setPointerCapture(event.pointerId);
    },
    onPointerMove: (event: PointerEvent) => {
      const moved = from.current && sheet(event);
      if (moved) moved.style.translate = `0 ${Math.max(0, event.clientY - from.current!.y)}px`;
    },
    onPointerUp: (event: PointerEvent) => end(event, true),
    onPointerCancel: (event: PointerEvent) => end(event, false),
  };
}

export function SheetHead({ title, onClose }: { title: string; onClose(): void }) {
  return <div className="sheet-head" {...usePull(onClose)}>
    <h2>{title}</h2>
    <button aria-label={`Close ${title}`} onClick={onClose}><Icon name="close"/>Close</button>
  </div>;
}

/** One sheet over the bar. It takes the focus when it opens; the tree behind
 *  it stays live, so it is no modal. */
export function Sheet({ title, onClose, children }: { title: string; onClose(): void; children: ReactNode }) {
  const at = useRef<HTMLElement>(null);
  useEffect(() => at.current?.focus({ preventScroll: true }), []);
  return <section ref={at} id="phone-sheet" className="glass sheet" role="dialog" aria-label={title} tabIndex={-1}
    data-covers data-pulls onKeyDown={(event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.target instanceof HTMLInputElement && event.target.type === "text") return;
      event.stopPropagation();
      onClose();
    }}>
    <SheetHead title={title} onClose={onClose}/>
    <div className="sheet-body">{children}</div>
  </section>;
}

export interface BarButton { opens: SheetName; label: string; icon: Parameters<typeof Icon>[0]["name"]; active?: string }

/** The bar's buttons, each opening its sheet or closing it again. `active`
 *  says in words what a button's dot shows: something in there is on. */
export function BarButtons({ phone, buttons, children }: { phone: Phone; buttons: BarButton[]; children?: ReactNode }) {
  return <div className="phone-buttons">
    {buttons.map(({ opens, label, icon, active }) => {
      const open = phone.sheet === opens;
      return <button key={opens} data-opens={opens} aria-expanded={open} aria-controls={open ? "phone-sheet" : undefined}
        aria-label={active ? `${label}, ${active}` : label} onClick={() => open ? phone.close() : phone.open(opens)}>
        <span className={active ? "phone-icon active" : "phone-icon"}><Icon name={icon}/></span>{label}
      </button>;
    })}
    {children}
  </div>;
}

/** What stands at the bottom: the sheet that is open, and the bar under it. */
export function PhoneFoot({ label, sheet, note, children }: {
  label: string; sheet?: ReactNode; note?: string | null; children: ReactNode;
}) {
  return <div className="phone-foot" data-covers>
    {note && <span role="status" className="progress glass">{note}</span>}
    {sheet}
    <section className="glass phone-bar" aria-label={label}>{children}</section>
  </div>;
}
