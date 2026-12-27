import { useState, type ReactNode } from "react";
import "./site.css";

const pages = { Explore: "/", Landscape: "/landscape", "Use it": "/use", About: "/about" };

export function Header({ current, explore, landscape, children }: {
  current: keyof typeof pages | "Gift";
  explore?(): void;
  landscape?: string;
  children?: ReactNode;
}) {
  const [expanded, expand] = useState(false);
  return <header className="site" onKeyDown={e => {
    if (e.key === "Escape" && expanded) {
      expand(false);
      e.currentTarget.querySelector("button")?.focus();
    }
  }} onBlur={e => { if (!e.currentTarget.contains(e.relatedTarget)) expand(false); }}>
    <a className="brand" href="/" onClick={e => { if (explore) { e.preventDefault(); explore(); } }}>
      <svg aria-hidden="true" viewBox="0 0 32 36" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round">
        <path d="M16 34V3M9 34h14M16 17 8 9m8 8 8-8M16 25 3 15m13 10 13-10M5 24c-4-4-4-10 1-13C7 5 11 2 16 2s9 3 10 9c5 3 5 9 1 13-5 5-17 5-22 0Z"/>
      </svg>Telperion
    </a>
    <button className="sections" aria-expanded={expanded} aria-controls="destinations" onClick={() => expand(!expanded)}>
      {current} <span aria-hidden="true">⌄</span>
    </button>
    <nav id="destinations" aria-label="Telperion" data-open={expanded}>
      {Object.entries(pages).map(([name, url]) => {
        const go = name === "Explore" ? explore : null;
        return <a key={name} title={name === "Landscape" && landscape ? "Plant it in the valley" : undefined} href={name === "Landscape" && landscape || url} aria-current={name === current ? "page" : undefined}
          onClick={e => {
            if (e.metaKey || e.ctrlKey || e.shiftKey) return;
            expand(false);
            if (go) { e.preventDefault(); go(); }
          }}>{name}</a>;
      })}
      {current === "Gift" && <span aria-current="page">Gift</span>}
    </nav>
    <div className="site-actions">{children}</div>
  </header>;
}
