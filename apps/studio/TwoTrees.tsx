import { useCallback, useEffect, useLayoutEffect, useRef, useState, type MutableRefObject, type RefObject } from "react";
import { PRESETS } from "telperion";
import type { SceneRow } from "@telperion/render";
import type { Stage } from "@telperion/render/rust-stage";
import { Icon } from "./Dock";
import { Breadcrumbs, ShareButton } from "./Breadcrumbs";
import { BarButtons, PhoneFoot, PhoneTop, Sheet, type BarButton, type Phone } from "./Phone";
import { buildBreadcrumbs } from "./router";
import {
  FEATURED, SPEEDS, TWILIGHT, cycleOf, familyOf, openingSeconds, phaseAt, presetOf, valueText, wrap, type Cycle,
} from "./two-trees";
import "./two-trees.css";

/* ------------------------------------------------------------------ *
 * TWO TREES, LIVE ON THE STUDIO'S OWN CANVAS
 *
 * One click stands two shipped trees side by side on the stage the
 * editor already has - its canvas, its device, its frame loop - and
 * gives their light a clock a person can play, hold and scrub. The
 * tree being edited is not touched: its dials, scene, view and camera
 * wait where they were and come back with Back to Studio.
 * ------------------------------------------------------------------ */

type Ids = readonly [string, string];

/** The least time between two writes of the playing clock to the page. */
const WRITE_EVERY_MS = 100;

/** What the canvas is asked to hold: `shown` is the pair on it (null
 *  while the first one grows and the single tree is still up), `asked`
 *  the pair wanted, `leaving` set once the single tree is asked back. */
interface Pair { shown: Ids | null; asked: Ids; leaving: boolean }

export interface TwoTrees {
  /** The pair on the canvas, or null while one tree is. */
  shown: Ids | null;
  /** The pair asked for, which differs from `shown` while it grows. */
  asked: Ids | null;
  /** Whether the canvas is the pair's to draw on: single-tree builds
   *  stand aside from the ask until the way back. */
  holding: boolean;
  /** What is growing, in the words the status area shows, or null. */
  status: string | null;
  enter(ids?: Ids): void;
  choose(side: 0 | 1, id: string): void;
  syncTo(ids: Ids): void;
  leave(): void;
  /** A single tree went up: the pair is gone and its dusk with it. */
  restored(): void;
}

/** The Studio's pair, over the stage it already owns. `fail` is the
 *  Studio's error surface; a pair that cannot grow leaves the canvas as
 *  it was and says why there. */
export function useTwoTrees(
  stage: RefObject<Stage | null>,
  ready: boolean,
  fail: (message: string) => void,
  initialPair?: Ids | null,
  pageActive = true,
): TwoTrees {
  const [pair, setPair] = useState<Pair | null>(() =>
    initialPair ? { shown: null, asked: initialPair, leaving: false } : null,
  );
  /* The scene the editor was under, to put back. */
  const scene = useRef<SceneRow | null>(null);

  const cached = useRef<{ orbit: ReturnType<Stage["orbit"]>; clock: ReturnType<Stage["playback"]> } | null>(null);
  useLayoutEffect(() => {
    if (!pageActive && pair?.shown && !pair.leaving && stage.current) {
      cached.current = { orbit: stage.current.orbit(), clock: stage.current.playback() };
    }
  }, [pageActive]);

  // A new stage starts with one tree and its own scene; keep an initial
  // deep-linked pair queued until the stage becomes ready.
  useEffect(() => {
    if (ready) return;
    scene.current = null;
    setPair(now => {
      if (!now || now.leaving) return null;
      if (!pageActive) return { ...now, shown: null };
      return now.shown === null ? now : null;
    });
  }, [ready, pageActive]);

  useEffect(() => {
    const live = stage.current;
    if (!ready || pair === null || pair.leaving || pair.shown === pair.asked || live === null) return;
    const { shown, asked } = pair;
    /* Growing two trees holds the thread, so the status is painted first:
       a frame for the commit, then a task so that frame reaches the screen. */
    let timer = 0;
    const frame = requestAnimationFrame(() => {
      timer = window.setTimeout(() => {
        try {
          const under = live.scene();
          live.setPair(familyOf(asked[0]), familyOf(asked[1]));
          if (shown === null) {
            scene.current = under;
            live.setScene({ ...under, ...TWILIGHT });
            const previous = cached.current;
            cached.current = null;
            if (previous?.orbit) live.look(previous.orbit);
            live.setTime(previous?.clock?.seconds ?? openingSeconds(presetOf(asked[0])));
            live.setPlayback(previous?.clock ?? { playing: !matchMedia("(prefers-reduced-motion: reduce)").matches, speed: 1 });
          }
          if (cycleOf(presetOf(asked[0]), presetOf(asked[1])) === null) live.setPlayback({ playing: false });
          setPair({ shown: asked, asked, leaving: false });
        } catch (error) {
          fail(String(error));
          setPair(shown === null ? null : { shown, asked: shown, leaving: false });
        }
      });
    });
    return () => { cancelAnimationFrame(frame); window.clearTimeout(timer); };
  }, [pair, stage, ready, fail]);

  const enter = useCallback((ids?: Ids) => setPair(now => now ?? { shown: null, asked: ids ?? FEATURED, leaving: false }), []);
  const choose = useCallback((side: 0 | 1, id: string) => setPair(now => {
    if (now === null || now.shown === null || now.leaving) return now;
    const asked: Ids = side === 0 ? [id, now.asked[1]] : [now.asked[0], id];
    return { ...now, asked: asked.join() === now.shown.join() ? now.shown : asked };
  }), []);
  const syncTo = useCallback((ids: Ids) => setPair(now => {
    if (now !== null && !now.leaving && now.asked[0] === ids[0] && now.asked[1] === ids[1]) return now;
    return { shown: now?.shown ?? null, asked: ids, leaving: false };
  }), []);
  const leave = useCallback(() => setPair(now => {
    if (!now) return null;
    return now.shown ? { ...now, asked: now.shown, leaving: true } : null;
  }), []);
  const restored = useCallback(() => {
    const under = scene.current;
    scene.current = null;
    if (under !== null) stage.current?.setScene(under);
    // A build that lands while the first pair still grows changes nothing.
    setPair(now => (now !== null && now.shown === null ? now : null));
  }, [stage]);

  const growing = pair !== null && !pair.leaving && pair.shown !== pair.asked;
  return {
    shown: pair?.shown ?? null,
    asked: pair?.asked ?? null,
    holding: pair !== null && !pair.leaving,
    status: pair?.leaving ? "Returning to Studio…" : growing ? "Growing the Two Trees…" : null,
    enter, choose, syncTo, leave, restored,
  };
}

function PairTrees({ two, choose }: { two: TwoTrees; choose(side: 0 | 1, id: string): void }) {
  return <>{(["Left tree", "Right tree"] as const).map((label, side) => <label key={label}>{label}
    <select value={two.asked![side]} disabled={two.status !== null} onChange={event => choose(side as 0 | 1, event.target.value)}>
      {PRESETS.map(tree => <option key={tree.id} value={tree.id}>{tree.name}</option>)}
    </select>
  </label>)}</>;
}

function Zoom({ stage }: { stage: Stage }) {
  return <div className="zoom line" role="group" aria-label="Zoom">
    <button aria-label="Zoom out" onClick={() => stage.zoom(2)}>−</button>
    <button aria-label="Zoom in" onClick={() => stage.zoom(-2)}>+</button>
  </div>;
}

/** The pair's top row on a phone: the way back, the two names, and Hide. */
export function PairTop({ phone, two, frozen, onLeave }: {
  phone: Phone; two: TwoTrees; frozen: boolean; onLeave(): void;
}) {
  return <PhoneTop phone={phone}>
    <button className="glass phone-menu" aria-label="Back to Studio" disabled={two.status !== null} onClick={onLeave}>
      <Icon name="back"/>
    </button>
    <div className="glass phone-name">
      <strong>{two.shown!.map(id => presetOf(id).name).join(" & ")}</strong>
      <span role="status">{two.status ?? (frozen ? "LOD frozen" : "Two Trees")}</span>
    </div>
  </PhoneTop>;
}

/** The pair's top row: the way back, which trees, and the camera. */
export function PairBar({
  two,
  frozen,
  stage,
  onLeave,
  onStudio,
  onChoose,
  onBeforeCopy,
}: {
  two: TwoTrees;
  frozen?: boolean;
  stage: Stage;
  onLeave?: () => void;
  onStudio?: () => void;
  onChoose?: (side: 0 | 1, id: string) => void;
  onBeforeCopy?: () => void;
}) {
  const asked = two.asked!;
  const busy = two.status !== null;
  const leave = onLeave ?? two.leave;
  const studio = onStudio ?? leave;
  const choose = onChoose ?? two.choose;
  const crumbs = buildBreadcrumbs({ route: { mode: "two-trees", pair: [asked[0], asked[1]] }, treeName: "Two Trees" });
  return <header className="glass pair-bar">
    <button aria-label="Back to Studio" disabled={busy} onClick={leave}>
      <Icon name="back"/><span>Back<span className="extra"> to Studio</span></span>
    </button>
    <div className="pair-title">
      <Breadcrumbs items={crumbs} onAction={() => { if (!busy) studio(); }} />
      <span className="pair-names">{frozen ? "LOD frozen · L to resume" : two.shown!.map(id => presetOf(id).name).join(" & ")}</span>
    </div>
    {two.status && <span role="status" className="gd-note">{two.status}</span>}
    <details className="choose">
      <summary>Choose trees</summary>
      <div className="glass">
        <PairTrees two={two} choose={choose}/>
      </div>
    </details>
    <ShareButton onBeforeCopy={onBeforeCopy} />
    <Zoom stage={stage}/>
    <button onClick={() => stage.frame()}><Icon name="frame"/>Frame both</button>
  </header>;
}

/** The light's clock: play or hold it, scrub it, jump to a named
 *  instant, change its speed. `listen` is where the stage's frame
 *  callback reports the time, so the scrubber follows playback by
 *  writing two elements and never by re-rendering the Studio. */
export function LightCycle({ stage, cycle, listen, phone }: {
  stage: Stage;
  cycle: Cycle | null;
  listen: MutableRefObject<((seconds: number) => void) | null>;
  /** On a phone, its bar and sheets, with the pair's other controls. */
  phone?: { at: Phone; two: TwoTrees; onChoose(side: 0 | 1, id: string): void; onStudio(): void; onBeforeCopy(): void };
}) {
  const range = useRef<HTMLInputElement>(null);
  const clock = useRef<HTMLOutputElement>(null);
  const [playing, setPlaying] = useState(() => stage.playback()?.playing ?? false);
  const [speed, setSpeed] = useState(() => stage.playback()?.speed ?? 1);
  const [phase, setPhase] = useState<string | null>(null);
  const [said, say] = useState("");

  /* When the page was last written. Playback reports every frame and the
     page takes ten a second: the thumb moves about a pixel in that time,
     and a page left alone between them composites for free. A seek or a
     hold is written exactly. */
  const written = useRef(-Infinity);

  const show = useCallback((seconds: number, exact = false) => {
    if (cycle === null) return;
    const now = performance.now();
    if (!exact && now - written.current < WRITE_EVERY_MS) return;
    written.current = now;
    const at = wrap(seconds, cycle.period);
    if (range.current) {
      range.current.value = String(at);
      range.current.setAttribute("aria-valuetext", valueText(cycle, seconds));
    }
    if (clock.current) clock.current.textContent = `${at.toFixed(1)} s`;
    setPhase(phaseAt(cycle, seconds)?.name ?? null);
  }, [cycle]);
  useEffect(() => {
    listen.current = show;
    // Another pair is up: its clock may have been held for want of a light.
    setPlaying(stage.playback()?.playing ?? false);
    show(stage.playback()?.seconds ?? 0, true);
    return () => { listen.current = null; };
    // The phone's bar and the wide strip each write to their own slider.
  }, [show, stage, listen, !phone]);

  const run = (next: boolean) => {
    stage.setPlayback({ playing: next });
    setPlaying(next);
    if (!next) show(stage.playback()?.seconds ?? 0, true);
  };
  /* A seek holds: the instant asked for stays up to be looked at. */
  const seek = (seconds: number) => { run(false); stage.setTime(seconds); show(seconds, true); };
  const still = <p>Neither tree carries a light that moves.</p>;
  const play = <button className="accent" aria-label={playing ? "Pause the light cycle" : "Play the light cycle"}
    onClick={() => run(!playing)}><Icon name={playing ? "pause" : "play"}/></button>;
  const now = <span>{phase && <>{phase} · </>}<output ref={clock}/></span>;
  const scrub = cycle && <input ref={range} type="range" aria-label="Light cycle position" min={0} max={cycle.period} step={0.01}
    defaultValue={0} onChange={event => seek(event.target.valueAsNumber)}/>;
  const rate = <select aria-label="Playback speed" value={speed} onChange={event => {
    const next = Number(event.target.value);
    stage.setPlayback({ speed: next });
    setSpeed(next);
  }}>{SPEEDS.map(value => <option key={value} value={value}>{value}×</option>)}</select>;
  const phases = cycle && cycle.checkpoints.length > 0 && <div className="phases" role="group" aria-label="Jump to a phase">
    {cycle.checkpoints.map(point => <button key={point.name} aria-label={point.name} aria-current={phase === point.name}
      onClick={() => { seek(point.seconds); say(point.name); }}>{point.label}</button>)}
  </div>;
  const aloud = <span className="said" role="status">{said}</span>;

  if (phone) {
    const { at, two, onChoose, onStudio, onBeforeCopy } = phone;
    const buttons: BarButton[] = [
      { opens: "trees", label: "Trees", icon: "leaf" },
      { opens: "view", label: "View", icon: "frame" },
    ];
    if (cycle) buttons.unshift({ opens: "light", label: "Light", icon: "sun" });
    const sheet = at.sheet === "light" && cycle ? <Sheet key="light" title="Light cycle" onClose={at.close}>
      {phases}<label className="line speed">Speed {rate}</label></Sheet>
      : at.sheet === "trees" ? <Sheet key="trees" title="Trees" onClose={at.close}>
        <PairTrees two={two} choose={onChoose}/><button onClick={onStudio}>One tree in Studio</button></Sheet>
      : at.sheet === "view" ? <Sheet key="view" title="View" onClose={at.close}><div className="line">
        <button onClick={() => stage.frame()}><Icon name="frame"/>Frame both</button><Zoom stage={stage}/></div></Sheet>
      : null;
    return <PhoneFoot label="Light cycle" sheet={sheet}>
      {cycle ? <div className="phone-cycle">{play}<div>{now}{scrub}</div></div> : still}
      <BarButtons phone={at} buttons={buttons}><ShareButton onBeforeCopy={onBeforeCopy}/></BarButtons>
      {aloud}
    </PhoneFoot>;
  }
  if (cycle === null) return <section className="cycle glass" aria-label="Light cycle">{still}</section>;
  return <section className="cycle glass" aria-label="Light cycle">
    {play}
    <div className="now">
      <strong>Light Cycle</strong>
      {now}
    </div>
    {scrub}
    {rate}
    {phases}
    {aloud}
  </section>;
}
