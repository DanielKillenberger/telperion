import { Fragment, useEffect, useRef, useState } from "react";
import { Icon } from "./Dock";
import type { BreadcrumbAction, BreadcrumbSegment } from "./router";
import "./breadcrumbs.css";

export function Breadcrumbs({
  items,
  onAction,
}: {
  items: BreadcrumbSegment[];
  onAction(action: BreadcrumbAction): void;
}) {
  return (
    <nav className="breadcrumbs" aria-label="Breadcrumb">
      <ol>
        {items.map((item, idx) => (
          <li key={item.id} className={item.current ? "crumb-current" : undefined}>
            {idx > 0 && (
              <span className="crumb-sep" aria-hidden="true">
                ›
              </span>
            )}
            {item.speciesTokens ? (
              <span className="crumb-blend" aria-current={item.current ? "page" : undefined}>
                {item.speciesTokens.map((tok, ti) => (
                  <Fragment key={tok.id}>
                    {ti > 0 && (
                      <span className="crumb-dot" aria-hidden="true">
                        ·
                      </span>
                    )}
                    <button
                      type="button"
                      className="crumb-link crumb-token"
                      title={`Open ${tok.label}`}
                      onClick={() => onAction({ kind: "preset", presetId: tok.presetId })}
                    >
                      {tok.label}
                    </button>
                  </Fragment>
                ))}
              </span>
            ) : item.action ? (
              <button
                type="button"
                className={item.emphasize ? "crumb-link crumb-species" : "crumb-link"}
                onClick={() => onAction(item.action!)}
              >
                {item.emphasize ? <strong>{item.label}</strong> : item.label}
              </button>
            ) : item.emphasize ? (
              <strong className="crumb-pill" aria-current={item.current ? "page" : undefined}>
                {item.label}
              </strong>
            ) : (
              <span className="crumb-text" aria-current={item.current ? "page" : undefined}>
                {item.label}
              </span>
            )}
          </li>
        ))}
      </ol>
    </nav>
  );
}

async function copyText(text: string): Promise<boolean> {
  if (typeof navigator !== "undefined" && navigator.clipboard?.writeText) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // Fall through to execCommand fallback.
    }
  }
  if (typeof document === "undefined") return false;
  const textarea = document.createElement("textarea");
  textarea.value = text;
  textarea.setAttribute("readonly", "");
  textarea.style.position = "fixed";
  textarea.style.opacity = "0";
  textarea.style.pointerEvents = "none";
  document.body.appendChild(textarea);
  textarea.select();
  try {
    return document.execCommand("copy");
  } catch {
    return false;
  } finally {
    textarea.remove();
  }
}

export function ShareButton({
  onBeforeCopy,
  className = "share-link",
}: {
  onBeforeCopy?: () => void;
  className?: string;
}) {
  const [state, setState] = useState<"idle" | "copied" | "failed">("idle");
  const timerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    };
  }, []);

  const handleCopy = async () => {
    onBeforeCopy?.();
    const ok = await copyText(window.location.href);
    setState(ok ? "copied" : "failed");
    if (timerRef.current !== null) window.clearTimeout(timerRef.current);
    timerRef.current = window.setTimeout(() => {
      setState("idle");
      timerRef.current = null;
    }, 1800);
  };

  return (
    <button
      type="button"
      className={state === "copied" ? `${className} copied` : className}
      title="Copy shareable link to this view"
      aria-label={state === "copied" ? "Link copied" : "Share link"}
      onClick={() => {
        void handleCopy();
      }}
    >
      <Icon name={state === "copied" ? "check" : "link"} />
      <span>{state === "copied" ? "Copied" : state === "failed" ? "Copy failed" : "Share"}</span>
      {state !== "idle" && (
        <span className="sr-live" role="status" aria-live="polite">
          {state === "copied" ? "Share link copied to clipboard" : "Could not copy share link"}
        </span>
      )}
    </button>
  );
}
