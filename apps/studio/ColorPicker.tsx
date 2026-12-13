import { useRef, useState, type ReactNode } from "react";
import type { SceneRow } from "@telperion/render";
import { Changed } from "./changed";
import type { Editor } from "./dials";
import {
  applyHdrHex,
  applyOffsetHex,
  decomposeHdr,
  decomposeOffset,
  hexToLinearRgb,
  invertOffset,
  linearRgbToHex,
  readInheritedTriple,
  readTriple,
  resetTriple,
  scaleHdrIntensity,
  scaleOffsetStrength,
  tripleChanged,
  writeTriple,
  type ColorMode,
  type ColorTriple,
  type OffsetSign,
  type Rgb,
  type SceneColorTriple,
} from "./color";
import "./color-picker.css";

function formatLinear(v: number | undefined): string {
  if (v === undefined) return "unset";
  const rounded = Number(v.toFixed(4));
  return Object.is(rounded, -0) ? "0" : String(rounded);
}

function formatOffsetReadout(strength: number, sign: OffsetSign): string {
  const num = strength.toFixed(2);
  if (sign === "neutral") return "0.00";
  if (sign === "lighten") return "+" + num;
  if (sign === "darken") return "−" + num;
  return "±" + num;
}

function offsetSignLabel(sign: OffsetSign): string {
  switch (sign) {
    case "lighten": return "+ Lighten";
    case "darken": return "− Darken";
    case "tint": return "± Tint";
    default: return "Neutral";
  }
}

function rgbKey(rgb: Rgb | undefined): string {
  return rgb ? `${rgb[0]},${rgb[1]},${rgb[2]}` : "unset";
}

export interface ColorControlProps {
  id: string;
  label: string;
  mode: ColorMode;
  value: Rgb | undefined;
  optional?: boolean;
  inheritedValue?: Rgb;
  changed?: boolean;
  onReset?: () => void;
  onChange: (next: Rgb | undefined) => void;
  maxIntensity?: number;
  help?: ReactNode;
}

export function ColorControl({
  id,
  label,
  mode,
  value,
  optional = false,
  inheritedValue,
  changed: isChanged = false,
  onReset,
  onChange,
  maxIntensity = 10,
  help,
}: ColorControlProps) {
  const [hexDraft, setHexDraft] = useState<string | null>(null);
  const [pickerDraft, setPickerDraft] = useState<{ key: string; hex: string } | null>(null);
  const lastNonZero = useRef<Rgb>([1, 1, 1]);

  if (value) {
    const mag = Math.max(Math.abs(value[0]), Math.abs(value[1]), Math.abs(value[2]));
    if (mag > 0) lastNonZero.current = value;
  }

  const currentKey = rgbKey(value);
  const hdrInfo = mode === "hdr" && value ? decomposeHdr(value) : null;
  const offsetInfo = mode === "offset" && value ? decomposeOffset(value) : null;
  const canonicalHex = value
    ? (hdrInfo ? hdrInfo.hex : offsetInfo ? offsetInfo.hex : linearRgbToHex(value))
    : "#808080";
  const swatchHex = pickerDraft && pickerDraft.key === currentKey ? pickerDraft.hex : canonicalHex;

  const commitHex = (raw: string, fromNativePicker: boolean) => {
    if (!value) return;
    let next: Rgb | null = null;
    if (mode === "hdr") next = applyHdrHex(value, raw, maxIntensity);
    else if (mode === "offset") next = applyOffsetHex(value, raw);
    else next = hexToLinearRgb(raw);
    if (!next) return;
    if (fromNativePicker) setPickerDraft({ key: rgbKey(next), hex: raw.toLowerCase() });
    else setPickerDraft(null);
    onChange(next);
  };

  const inheritedHex = inheritedValue
    ? (mode === "offset" ? decomposeOffset(inheritedValue).hex : linearRgbToHex(inheritedValue))
    : null;

  const seedOverride = () => {
    if (inheritedValue) {
      onChange(inheritedValue);
      return;
    }
    onChange(mode === "offset" ? [0, 0, 0] : [0.5, 0.5, 0.5]);
  };

  return <div className="dial cp-dial" data-color-mode={mode}>
    <div className="line">
      <label htmlFor={id}>{label}</label>
      {isChanged && onReset && <Changed label={label} onReset={onReset} />}
      {optional && value === undefined ? (
        <div className="cp-inherited">
          {inheritedHex && <span className="cp-dot" style={{ background: inheritedHex }} aria-hidden="true" />}
          <span className="cp-tag">Inherited</span>
          <button id={id} type="button" className="cp-set" onClick={seedOverride}
            aria-label={`Set ${label} override`}>Set</button>
        </div>
      ) : (
        <div className="cp-actions">
          <div className="cp-pill">
            <input
              id={id}
              className="cp-swatch"
              type="color"
              value={swatchHex}
              aria-label={label}
              onChange={event => {
                setHexDraft(null);
                commitHex(event.target.value, true);
              }}
              onBlur={() => setPickerDraft(null)}
            />
            <input
              className="cp-hex"
              type="text"
              value={hexDraft ?? swatchHex}
              aria-label={`${label} hex`}
              spellCheck={false}
              autoComplete="off"
              maxLength={7}
              onChange={event => setHexDraft(event.target.value)}
              onKeyDown={event => {
                if (event.key === "Enter") event.currentTarget.blur();
                if (event.key === "Escape") setHexDraft(null);
              }}
              onBlur={() => {
                if (hexDraft !== null) commitHex(hexDraft, false);
                setHexDraft(null);
              }}
            />
          </div>
          {optional && <button type="button" className="cp-clear"
            title={`Inherit natural ${label}`} aria-label={`Clear ${label} override`}
            onClick={() => {
              setHexDraft(null);
              setPickerDraft(null);
              onChange(undefined);
            }}>×</button>}
        </div>
      )}
    </div>

    {hdrInfo && value && (
      <div className="cp-sub">
        <div className="cp-sub-head">
          <span>Intensity</span>
          <span className="cp-readout">{hdrInfo.intensity.toFixed(2)}×</span>
        </div>
        <input
          type="range"
          min={0}
          max={maxIntensity}
          step={0.01}
          value={hdrInfo.intensity}
          aria-label={`${label} intensity`}
          onChange={event => {
            setPickerDraft(null);
            onChange(scaleHdrIntensity(value, event.target.valueAsNumber, lastNonZero.current, maxIntensity));
          }}
        />
      </div>
    )}

    {offsetInfo && value && (
      <div className="cp-sub">
        <div className="cp-sub-head">
          <span className={`cp-badge cp-${offsetInfo.sign}`}>{offsetSignLabel(offsetInfo.sign)}</span>
          <span className="cp-readout">{formatOffsetReadout(offsetInfo.strength, offsetInfo.sign)}</span>
          <button
            type="button"
            className="cp-invert"
            disabled={offsetInfo.strength === 0}
            title="Invert offset sign"
            aria-label={`Invert ${label}`}
            onClick={() => {
              setPickerDraft(null);
              onChange(invertOffset(value));
            }}>±</button>
        </div>
        <input
          type="range"
          min={0}
          max={1}
          step={0.005}
          value={offsetInfo.strength}
          aria-label={`${label} strength`}
          onChange={event => {
            setPickerDraft(null);
            onChange(scaleOffsetStrength(value, event.target.valueAsNumber, lastNonZero.current));
          }}
        />
      </div>
    )}

    {help}
  </div>;
}

function tripleDescription(triple: ColorTriple): string {
  const meaning = triple.red.row.meaning;
  if (/^The green channel of /i.test(triple.green.row.meaning)) return meaning;
  return meaning
    .replace(/([A-Za-z0-9/]+)Red\b/g, "$1{Red,Green,Blue}")
    .replace(/\bRed\b/g, "RGB")
    .replace(/\bred channel\b/gi, "RGB channels");
}

export function TraitColorPicker({
  triple,
  params,
  setParams,
  label = triple.label,
}: Editor & {
  triple: ColorTriple;
  label?: string;
}) {
  const { values, raw } = readTriple(triple, params.family);
  const inherited = readInheritedTriple(triple, params.family);
  const isChanged = tripleChanged(triple, params.family, params.preset);
  const redRow = triple.red.row;
  const unitSummary = triple.mode === "offset"
    ? "offset (−1..1)"
    : redRow.unit === "reflectance"
      ? "reflectance (linear)"
      : `${redRow.unit} (0..1)`;

  const help = (
    <details className="help">
      <summary>{unitSummary}</summary>
      {tripleDescription(triple)}
      {redRow.applies && <p>Inactive when {redRow.applies}</p>}
      <ul className="cp-paths">
        <li><code>{triple.red.row.path}</code><span>{formatLinear(raw[0])}</span></li>
        <li><code>{triple.green.row.path}</code><span>{formatLinear(raw[1])}</span></li>
        <li><code>{triple.blue.row.path}</code><span>{formatLinear(raw[2])}</span></li>
      </ul>
    </details>
  );

  return <ColorControl
    id={"gd-" + triple.id}
    label={label}
    mode={triple.mode}
    value={values}
    optional={triple.optional}
    inheritedValue={inherited}
    changed={isChanged}
    onReset={() => setParams(prev => ({ ...prev, family: resetTriple(triple, prev.family, prev.preset) }))}
    onChange={next => setParams(prev => ({ ...prev, family: writeTriple(triple, prev.family, next) }))}
    help={help}
  />;
}

export function SceneColorPicker({
  triple,
  scene,
  baseline,
  change,
}: {
  triple: SceneColorTriple;
  scene: SceneRow;
  baseline?: SceneRow;
  change: (patch: SceneRow) => void;
}) {
  const value: Rgb = [scene[triple.redKey], scene[triple.greenKey], scene[triple.blueKey]];
  const hasBaseline = baseline !== undefined
    && Number.isFinite(baseline[triple.redKey])
    && Number.isFinite(baseline[triple.greenKey])
    && Number.isFinite(baseline[triple.blueKey]);
  const isChanged = hasBaseline && (
    value[0] !== baseline[triple.redKey]
    || value[1] !== baseline[triple.greenKey]
    || value[2] !== baseline[triple.blueKey]
  );
  const help = (
    <details className="help">
      <summary>{triple.hdr ? "HDR linear radiance" : "linear reflectance"}</summary>
      <ul className="cp-paths">
        <li><code>{triple.redKey}</code><span>{formatLinear(value[0])}</span></li>
        <li><code>{triple.greenKey}</code><span>{formatLinear(value[1])}</span></li>
        <li><code>{triple.blueKey}</code><span>{formatLinear(value[2])}</span></li>
      </ul>
    </details>
  );

  return <ColorControl
    id={"gd-scene-" + triple.id}
    label={triple.label}
    mode={triple.hdr ? "hdr" : "reflectance"}
    value={value}
    changed={isChanged}
    onReset={hasBaseline ? () => change({
      [triple.redKey]: baseline[triple.redKey],
      [triple.greenKey]: baseline[triple.greenKey],
      [triple.blueKey]: baseline[triple.blueKey],
    }) : undefined}
    maxIntensity={triple.max}
    onChange={next => {
      if (!next) return;
      change({
        [triple.redKey]: next[0],
        [triple.greenKey]: next[1],
        [triple.blueKey]: next[2],
      });
    }}
    help={help}
  />;
}
