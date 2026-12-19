/* Planting, once and for good, and the certificate that stays after. */
import { useRef, useState } from "react";
import { SIDE } from "./face";
import { GiftError, plantGift, type GiftState } from "./gift-api";
import type { Face } from "./gift-face";
import type { Stage } from "./gift-stage";
import { encodeWebP } from "./webp";

export function PlantStep({ token, gift, stage, face, onBack, onPlanted }: {
  token: string; gift: GiftState; stage: Stage; face: Face;
  onBack: () => void; onPlanted: (gift: GiftState) => void;
}) {
  const [name, setName] = useState("");
  const [dedication, setDedication] = useState("");
  const [inLandscape, setInLandscape] = useState(true);
  const [sure, setSure] = useState(false);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const ready = !!face.map && !!face.carving && !!gift.family;

  const plant = async () => {
    if (!ready || busy) return;
    setBusy(true);
    setProblem(null);
    try {
      stage.focusTrunk(face.placement, true);
      const snapshot = await stage.snapshot().catch(() => null);
      const map = encodeWebP(face.map!, SIDE, SIDE);
      onPlanted(await plantGift(token,
        { carving: face.carving!, recipientName: name, dedication, revision: gift.revision, inLandscape }, map, snapshot));
    } catch (e) {
      setProblem(e instanceof GiftError ? e.message : "Saving failed. Try again.");
      setBusy(false);
    }
  };

  return <>
    {busy && <div className="gift-busy" role="status">{inLandscape ? "Planting…" : "Saving…"}</div>}
    <section className="gift-card gift-plant" aria-labelledby="plant-title">
      <h1 id="plant-title">Save your tree</h1>
      {!ready && <p className="gift-problem">Design your tree and add your face before saving.</p>}
      <fieldset disabled={busy}>
        <legend>Where to share your tree</legend>
        <label><input type="radio" name="visibility" checked={inLandscape}
          onChange={() => { setInLandscape(true); setSure(false); }} /> Plant in the Valley Forest</label>
        <label><input type="radio" name="visibility" checked={!inLandscape}
          onChange={() => { setInLandscape(false); setSure(false); }} /> Unlisted link only · skip planting</label>
      </fieldset>
      <label className="gift-field">Your name (optional)
        <input value={name} disabled={busy} maxLength={40} onChange={e => setName(e.target.value)} autoComplete="given-name" /></label>
      <label className="gift-field">A dedication (optional)
        <textarea value={dedication} disabled={busy} maxLength={280} rows={1} onChange={e => setDedication(e.target.value)} /></label>
      <label className="gift-check">
        <input type="checkbox" disabled={busy} checked={sure} onChange={e => setSure(e.target.checked)} />
        {inLandscape
          ? "I understand this locks my tree and face permanently and shows them in the public Valley Forest."
          : "I’ll lock my tree and face for good. Anyone with the unlisted Studio link can view them. They won’t appear in the public forest."}
      </label>
      {problem && <p className="gift-problem" role="alert">{problem}</p>}
      <div className="gift-row">
        <button onClick={onBack} disabled={busy}>Back</button>
        <button className="gift-primary" disabled={!ready || !sure || busy} onClick={plant}>
          {inLandscape ? "Plant my tree in the forest" : "Save without planting"}</button>
      </div>
    </section>
  </>;
}

export function Certificate({ gift }: { gift: GiftState }) {
  const link = new URL("/tree/gift/" + gift.id, location.origin).href;
  const field = useRef<HTMLInputElement>(null);
  const [status, setStatus] = useState("");
  async function copy() {
    try {
      await navigator.clipboard.writeText(link);
      setStatus("Link copied.");
    } catch {
      field.current?.focus();
      field.current?.select();
      setStatus("Copy the selected link.");
    }
  }
  return <section className="gift-card gift-certificate" aria-labelledby="certificate-title">
    <p className="gift-eyebrow">{gift.inLandscape ? "Planted in Telperion Valley" : "Saved · Unlisted tree"}</p>
    <h1 id="certificate-title">{gift.recipientName ? `${gift.recipientName}’s tree` : "Your tree"}</h1>
    {gift.previewUrl && <img src={gift.previewUrl} alt="Your saved tree with its carved face" width={320} height={320} />}
    {gift.dedication && <p className="gift-dedication">“{gift.dedication}”</p>}
    {gift.inLandscape && gift.clue && <p className="gift-clue">{gift.clue}</p>}
    <div className="gift-destinations">
      <a className="gift-button gift-primary" href={link}>Open your tree in Tree Studio</a>
      {gift.inLandscape && gift.finderUrl &&
        <a className="gift-button" href={gift.finderUrl}>Find it in the Valley Forest</a>}
    </div>
    <label className="gift-link-label" htmlFor="studio-link">Unlisted Tree Studio link</label>
    <div className="gift-prompt">
      <input ref={field} id="studio-link" readOnly value={link} onFocus={e => e.target.select()} />
      <button type="button" onClick={copy}>Copy link</button>
    </div>
    <div className="gift-copy-status" role="status">{status}</div>
  </section>;
}
