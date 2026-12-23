/// <reference types="vite/client" />
import { useEffect, useRef, useState } from "react";

type Widget = { render(el: HTMLElement, options: object): string; remove(id: string): void };
declare global { interface Window { turnstile?: Widget } }
const sitekey = import.meta.env.VITE_TURNSTILE_SITE_KEY;
/** Whether publishing asks the person for Turnstile's human check. */
export const humanCheck = !!sitekey;

/** Turnstile's widget. `round` asks for a new check once a token is spent;
 *  `verify` gets each token, and "" when it runs out. A check that cannot
 *  load says so and comes back by itself with the connection. */
export function HumanCheck({ round, verify }: { round: number; verify(token: string): void }) {
  const panel = useRef<HTMLDivElement>(null);
  const [failed, fail] = useState(false);
  const [turn, again] = useState(0);
  useEffect(() => {
    let id: string | undefined;
    const lost = () => { fail(true); verify(""); return true; };
    const mount = () => {
      id = window.turnstile!.render(panel.current!, {
        sitekey, size: "flexible", "expired-callback": () => verify(""), "error-callback": lost,
        callback: (token: string) => { fail(false); verify(token); },
      });
    };
    let script: HTMLScriptElement | undefined;
    if (window.turnstile) mount();
    else {
      script = document.createElement("script");
      script.src = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
      script.onload = mount;
      script.onerror = lost;
      document.head.append(script);
    }
    return () => {
      if (script) { script.onload = script.onerror = null; script.remove(); }
      if (id) window.turnstile?.remove(id);
    };
  }, [round, turn, verify]);
  useEffect(() => {
    if (!failed) return;
    const retry = () => { fail(false); again(n => n + 1); };
    window.addEventListener("online", retry);
    return () => window.removeEventListener("online", retry);
  }, [failed]);
  return <>
    <div className="human" ref={panel}/>
    {failed && <p className="trouble" role="alert">The human check could not load. Check your connection or your ad blocker.{" "}
      <button type="button" onClick={() => { fail(false); again(n => n + 1); }}>Load it again</button></p>}
  </>;
}
