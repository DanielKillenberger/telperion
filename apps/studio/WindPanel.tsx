import { useEffect, useRef, useState, type PointerEvent } from "react";
import { Icon, WindSlider, type StageControls } from "./Dock";
import { AHEAD, PAST, draw, sample, type Point } from "./wind-track";
import "./wind.css";

const span = PAST + AHEAD;
const x = (time: number) => (time + PAST) * 100 / span;
const y = (strength: number) => 94 - strength * 88;

export function WindPanel(props: StageControls) {
  const { track, scene, blow, gust } = props;
  const [now, setNow] = useState(() => performance.now());
  const pen = useRef<{ id: number; last: number; points: Point[] } | null>(null);
  const [draft, setDraft] = useState<Point[] | null>(null);
  const base = scene?.windStrength ?? 0;
  useEffect(() => {
    let frame = 0;
    const update = () => {
      cancelAnimationFrame(frame);
      const time = performance.now();
      setNow(time);
      if (time < track.until) frame = requestAnimationFrame(update);
    };
    track.changed = update;
    update();
    return () => { cancelAnimationFrame(frame); track.changed = undefined; };
  }, [track]);

  const current = track.strength(now, base);
  const preview = draft && [{ time: 0, strength: current }, ...draft, { time: AHEAD, strength: base }];
  const curve = Array.from({ length: span / 50 + 1 }, (_, i) => {
    const t = i * 50 - PAST;
    const value = preview && t > 0 ? sample(preview, t) : track.strength(now + t, base);
    return x(t) + "," + y(value);
  }).join(" ");

  function mark(event: PointerEvent<SVGSVGElement>) {
    const stroke = pen.current;
    if (!stroke || event.pointerId !== stroke.id) return;
    const box = event.currentTarget.getBoundingClientRect();
    const t = (event.clientX - box.left) / box.width * span - PAST;
    const time = Math.max(200, Math.min(AHEAD - 200, Math.round(t / 50) * 50));
    const height = (event.clientY - box.top) / box.height;
    const strength = Math.max(0, Math.min(1, (0.94 - height) / 0.88));
    stroke.points = draw(stroke.points, stroke.last, { time, strength });
    stroke.last = time;
    setDraft(stroke.points);
  }

  return <>
    <WindSlider {...props}/>
    <div className="wind-chart">
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img"
        aria-label="Wind strength over time. Drag to draw the next six seconds."
        onPointerDown={event => {
          if (!scene || pen.current || event.button !== 0) return;
          event.currentTarget.setPointerCapture(event.pointerId);
          pen.current = { id: event.pointerId, last: 0, points: [] };
          mark(event);
        }}
        onPointerMove={mark}
        onPointerUp={event => {
          if (pen.current?.id !== event.pointerId) return;
          mark(event);
          blow(pen.current.points);
          pen.current = null;
          setDraft(null);
        }}
        onLostPointerCapture={event => {
          if (event.pointerId !== pen.current?.id) return;
          pen.current = null;
          setDraft(null);
        }}>
        <rect width="25" height="100" fill="#ffffff09"/>
        <path d="M0 50H100 M50 0V100 M75 0V100" stroke="#ffffff20"/>
        <polygon points={"0,100 " + curve + " 100,100"} fill="#d2f29a20"/>
        <polyline points={curve} fill="none" stroke="var(--bud)" strokeWidth="2.5" strokeLinejoin="round"/>
        <path d="M25 0V100" stroke="currentColor" strokeWidth="1.5"/>
      </svg>
      {!preview && !track.stroke.length && now >= track.until && <span className="wind-hint"
        style={base < 0.5 ? { top: 9 } : { bottom: 30 }}>Draw the wind</span>}
      <div className="wind-axis"><span>−2 s</span><b>Now</b><span>+2 s</span><span>+4 s</span><span>+6 s</span></div>
    </div>
    <div className="line wind-actions">
      <button className="accent" disabled={!scene} onClick={gust}><Icon name="wind"/>
        {now < track.gustAt + 3000 ? "Gusting…" : "Send gust"}</button>
      <button disabled={!scene || !track.stroke.length} onClick={() => blow(track.stroke)}>
        <Icon name="replay"/>Replay wind</button>
    </div>
  </>;
}
