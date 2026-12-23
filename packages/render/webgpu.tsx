import { type ReactNode, useState } from "react";
import "./webgpu.css";

type Issue = {
  kind: "missing" | "adapter" | "software" | "device";
  raw: string;
  limit?: string;
};

// Match the renderer's Display messages (device.rs). Shader, generation and
// device-loss errors still belong to the app that encountered them.
export function webGpuIssue(raw: string | null, browser: object = navigator): Issue | null {
  if (raw === null) {
    return "gpu" in browser && browser.gpu ? null : { kind: "missing", raw: "WebGPU is unavailable: navigator.gpu is missing" };
  }
  const message = raw.replace(/^Error:\s*/, "");
  if (/^(FallbackOnly\b|no hardware GPU adapter; the only one offered was the software fallback)/i.test(message)) {
    return { kind: "software", raw };
  }
  if (/^(the GPU device was refused on (?:limits|the device request):|DeviceRefused\b)/i.test(message)) {
    const limit = /^(?:the GPU device was refused on limits|DeviceRefused):\s*(.+)/i.exec(message)?.[1];
    return { kind: "device", raw, limit };
  }
  if (/^(WebGPU is unavailable|No suitable graphics adapter found|no hardware (?:GPU )?adapter|(?:webgpu )?found no adapters)\b/i.test(message)) {
    return { kind: "adapter", raw };
  }
  return null;
}

/** Whether the browser took the graphics processor away: nothing draws again
 * until the page asks for a new device. */
export const deviceLost = (raw: string): boolean => /^(Error:\s*)*the GPU device was lost\b/i.test(raw);

/** An error in the words of someone who only wanted to see a tree. */
export const plainError = (raw: string): string => deviceLost(raw)
  ? "This computer’s graphics processor stopped while drawing, so the picture has frozen. " +
    "The tree is probably more than it can draw at this window size. Try a smaller window, a younger tree or another one."
  : raw;

const headlines = {
  missing: "WebGPU is needed to show live trees",
  adapter: "WebGPU couldn’t access your graphics processor",
  software: "WebGPU needs a hardware graphics adapter",
  device: "The GPU couldn’t start this scene",
};

export function WebGpuCard({ issue, diagnosticClassName, children }: {
  issue: Issue;
  diagnosticClassName?: string;
  children?: ReactNode;
}) {
  const [copy, setCopy] = useState<"idle" | "done" | "manual">("idle");
  const copyLink = async () => {
    try {
      await navigator.clipboard.writeText(window.location.href);
      setCopy("done");
    } catch {
      setCopy("manual");
    }
  };

  return <main className="gpu-help">
    <section role="alert" aria-labelledby="gpu-title">
      <div className="gpu-brand">
        <svg aria-hidden="true" viewBox="0 0 24 24" width="24" height="24" fill="none"
          stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">
          <path d="M4 21Q8 15 16 9M7 17C2 6 14 7 21 3C21 15 16 21 7 17Z"/>
        </svg>
        Telperion
      </div>
      <h1 id="gpu-title">{headlines[issue.kind]}</h1>
      <p>Telperion runs GPU compute shaders directly in your browser to draw trees in real time.</p>
      {issue.kind === "software" && <p>Only software rendering is available on this device.</p>}
      {issue.limit && <p><strong>GPU limit</strong> · {issue.limit}</p>}
      <ul>
        <li><strong>Opened from a chat or social app?</strong>
          Choose “Open in Browser” or copy the link below. Apps like Slack, WhatsApp and X often disable WebGPU.</li>
        <li><strong>Try a supported browser</strong>
          Use the latest desktop Chrome or Edge, or Safari 26+ on macOS or iOS. Chrome 113 introduced WebGPU, but Telperion needs newer features.</li>
        <li><strong>Check hardware acceleration</strong>
          Enable “Use graphics acceleration” in settings. On Linux, check chrome://gpu and the WebGPU flag in chrome://flags.</li>
      </ul>
      {children}
      <div className="gpu-actions">
        <button onClick={copyLink} aria-live="polite">{copy === "done" ? "Copied!" : "Copy page link"}</button>
        <button onClick={() => window.location.reload()}>Try again</button>
      </div>
      {copy === "manual" && <label>Copy this link manually
        <input readOnly value={window.location.href} onFocus={e => e.target.select()}/>
      </label>}
      <details>
        <summary>Technical details</summary>
        <pre className={diagnosticClassName}>{issue.raw}</pre>
      </details>
      <a href="https://killenberger.com">Built by Daniel Killenberger <span aria-hidden="true">↗</span></a>
    </section>
  </main>;
}
