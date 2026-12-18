/* ------------------------------------------------------------------ *
 * THE OFFLINE DESIGNER
 *
 * Local development has no model key, so words map to a design by
 * keywords alone: a species from the first name it recognises, then
 * nudges for form, colour, bloom and age. Deterministic: the same words
 * on the same tree give the same design. Production never uses it; with
 * no key there the designer refuses (`gift-design.ts`).
 * ------------------------------------------------------------------ */

import type { Family } from "../src/browser/parameters.generated";
import { CATALOGUE } from "../src/browser/presets.generated";
import { designWindow, readRow, SPECIES, type Design } from "./gift-rows";

// A tree's own name wins over a colour or a theme: "a silver birch with
// golden leaves" is a birch, and the two legendary trees answer only to
// their names or to being called a silver, golden, moon or sun tree.
const SPECIES_WORDS: [RegExp, string][] = [
  [/\b(oak|eiche|acorn)/, "oregon-white-oak"],
  [/\b(spruce|fichte|fir|tanne|christmas|weihnacht|conifer)/, "norway-spruce"],
  [/\b(pine|kiefer|föhre|foehre)/, "scots-pine"],
  [/\b(maple|ahorn|japan)/, "japanese-maple"],
  [/\b(beech|buche)/, "european-beech"],
  [/\b(birch|birke)/, "silver-birch"],
  [/\b(willow|weide|weeping)/, "weeping-willow"],
  [/\b(palm|palme|tropic|date)/, "date-palm"],
  [/\b(cherry|kirsch|sakura|blossom|blüte|bluete)/, "yoshino-cherry"],
  [/\b(telperion|(silver|moon) tree|(silber|mond)baum)/, "telperion"],
  [/\b(laurelin|(golden|gold|sun) tree|(gold|sonnen)baum)/, "laurelin"],
];

type Nudge = [RegExp, (rows: Map<string, number>, at: (path: string) => number) => void];

const NUDGES: Nudge[] = [
  [/\b(tall|slender|hoch|schlank|narrow)/, (r, at) => { r.set("/traits/form/apicalControl", at("/traits/form/apicalControl") + 0.2); r.set("/traits/form/lateralAngleTarget", at("/traits/form/lateralAngleTarget") - 0.25); }],
  [/\b(wide|broad|spreading|breit|ausladend|round)/, (r, at) => { r.set("/traits/form/apicalControl", at("/traits/form/apicalControl") - 0.2); r.set("/traits/form/lateralAngleTarget", at("/traits/form/lateralAngleTarget") + 0.3); }],
  [/\b(droop|weeping|hängend|haengend|trauer)/, (r, at) => { r.set("/traits/form/twigDroopLo", at("/traits/form/twigDroopLo") + 0.8); r.set("/traits/form/twigDroopHi", at("/traits/form/twigDroopHi") + 2); }],
  [/\b(twist|gnarl|magic|spiral|knorrig|verdreht|zauber|wild)/, r => { r.set("/skeleton/bias/supernatural/enabled", 1); r.set("/skeleton/bias/supernatural/writheAmplitude", 0.1); r.set("/skeleton/bias/supernatural/spiralRate", 1.5); }],
  [/\b(bloom|flower|blossom|blüh|blueh|blüte|bluete)/, r => r.set("/bloom/flowering", 0.7)],
  [/\b(pink|rosa)/, r => { r.set("/bloom/flowering", 0.7); rgb(r, "bloomFront", [0.95, 0.62, 0.74]); }],
  [/\b(red|rot|autumn|herbst|fire|feuer)/, r => leaves(r, [0.34, 0.05, 0.03])],
  [/\b(yellow|gelb|golden)/, r => leaves(r, [0.3, 0.22, 0.02])],
  [/\b(purple|violet|lila)/, r => leaves(r, [0.12, 0.03, 0.14])],
  [/\b(blue|blau)/, r => leaves(r, [0.03, 0.08, 0.16])],
  [/\b(white bark|silver bark|pale|weisse rinde|weiße rinde)/, r => rgb(r, "bark", [0.72, 0.7, 0.66])],
  [/\b(dark|black|dunkel|schwarz)/, r => rgb(r, "bark", [0.04, 0.035, 0.03])],
  [/\b(lush|dense|dicht|üppig|ueppig|big leaves|grosse blätter)/, (r, at) => r.set("/canopy/size", at("/canopy/size") * 1.3)],
  [/\b(lobe|oak leaves|gelappt)/, r => { r.set("/element/lobeCount", 5); r.set("/element/lobeDepth", 0.6); }],
];

function rgb(rows: Map<string, number>, part: string, [r, g, b]: number[]) {
  rows.set(`/material/${part}Red`, r);
  rows.set(`/material/${part}Green`, g);
  rows.set(`/material/${part}Blue`, b);
}

function leaves(rows: Map<string, number>, colour: number[]) {
  rgb(rows, "leafFront", colour);
  rgb(rows, "leafBack", colour.map(c => Math.min(1, c * 1.5)));
}

/** A design read from words by keyword, against the current tree. */
export function designFromWords(words: string, current: { family: Family | null; species: string }): Design {
  const text = words.toLowerCase();
  const named = SPECIES_WORDS.find(([pattern]) => pattern.test(text))?.[1];
  const species = named ?? current.species;
  const base = (named && named !== current.species) || !current.family ? null : current.family;
  const at = (path: string) => Number((base ? readRow(base, path) : presetValue(species, path)) ?? 0);
  const rows = new Map<string, number>();
  for (const [pattern, nudge] of NUDGES) if (pattern.test(text)) nudge(rows, at);
  let age = base?.age ?? undefined;
  if (/\b(old|ancient|big|huge|alt|uralt|gross|groß|riesig)/.test(text)) age = 58;
  if (/\b(young|small|little|jung|klein)/.test(text)) age = 16;
  // A nudge past a row's design window stops at its edge.
  const inside = (path: string, value: number) => {
    const window = designWindow(path);
    return window ? Math.min(window[1], Math.max(window[0], value)) : value;
  };
  return {
    species, age, rows: [...rows].map(([path, value]) => ({ path, value: inside(path, value) })),
    newSpecimen: /\b(another|different|new one|other|andere|neu)/.test(text),
  };
}

function presetValue(species: string, path: string) {
  const entry = CATALOGUE.find(e => e.id === species);
  return entry ? readRow(entry.family, path) : undefined;
}

/** A friendly offline reply and a clue for the tree the words chose. */
export function wordsReply(species: string, applied: number) {
  const name = SPECIES.find(s => s.id === species)?.name ?? "tree";
  const reply = applied
    ? `Here is your ${name.toLowerCase()}, shaped by your words. Tell me what to change next.`
    : `Here is a ${name.toLowerCase()}. Describe its shape, colours or blossom to change it.`;
  const clue = `Where the valley path bends and the wind goes quiet, a ${name.toLowerCase()} keeps a face in its bark.`;
  return { reply, clue };
}
