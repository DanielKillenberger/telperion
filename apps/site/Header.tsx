import { useState, type ReactNode } from "react";

const pages = { Explore: "/", Studio: "/studio?resume=1", Landscape: "/landscape" };

export function ReadingLinks({ current }: { current?: string }) {
  return <>
    <a href="/use" aria-current={current === "Use it" ? "page" : undefined}>Use it</a>
    <a href="/about" aria-current={current === "About" ? "page" : undefined}>About</a>
    {current === "Gift" && <span aria-current="page">Gift</span>}
  </>;
}

export function Header({ current, explore, studio, actions, children }: {
  current: keyof typeof pages | "Use it" | "About" | "Gift";
  explore?(): void;
  studio?(): void;
  actions?: ReactNode;
  children?: ReactNode;
}) {
  const [expanded, expand] = useState(false);
  return <header className="site" onKeyDown={e => {
    if (e.key === "Escape" && expanded) {
      expand(false);
      e.currentTarget.querySelector("button")?.focus();
    }
  }} onBlur={e => { if (!e.currentTarget.contains(e.relatedTarget)) expand(false); }}>
    <a className="brand" aria-label="Telperion" href="/" onClick={e => { if (explore) { e.preventDefault(); explore(); } }}>
      <svg aria-hidden="true" viewBox="0 0 32 36" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round">
        <path d="M16 34V3M9 34h14M16 17 8 9m8 8 8-8M16 25 3 15m13 10 13-10M5 24c-4-4-4-10 1-13C7 5 11 2 16 2s9 3 10 9c5 3 5 9 1 13-5 5-17 5-22 0Z"/>
      </svg>Telperion
    </a>
    <nav id="destinations" aria-label="Telperion" data-open={expanded}>
      {Object.entries(pages).map(([name, url]) => {
        const go = name === "Explore" ? explore : name === "Studio" ? studio : null;
        return <a key={name} href={url} aria-current={name === current ? "page" : undefined}
          onClick={e => {
            if (e.metaKey || e.ctrlKey || e.shiftKey) return;
            expand(false);
            if (go) { e.preventDefault(); go(); }
          }}>{name}</a>;
      })}
    </nav>
    <nav className="reading-links" aria-label="Information"><ReadingLinks current={current}/></nav>
    {actions ?? <>
      <button className="sections" aria-label="Site menu" aria-expanded={expanded} aria-controls="site-info" onClick={() => expand(!expanded)}>
        {current in pages ? "•••" : current}
      </button>
      <nav id="site-info" aria-label="More" data-open={expanded}><ReadingLinks current={current}/>{children}</nav>
      <div className="site-actions">{children}</div>
    </>}
  </header>;
}
