/* The colours of a new tree, from what stains a plant. Each pigment takes its own
 * part of the light, more the more there is of it, and what is left is the
 * colour: a mean of colours ends in olive, a sum of pigments does not. */

import type { Draw } from "./causes";

type Light = readonly [number, number, number];
/** How much one measure of each takes of red, green and blue. */
const CHLOROPHYLL: Light = [2, 1.1, 2.6];
const CAROTENE: Light = [0.03, 0.3, 2.6];
/** Red in a sour sap, blue in a mild one. */
const ANTHOCYANIN: readonly [Light, Light] = [[0.15, 2.5, 1.5], [1.3, 2.1, 0.35]];
const TANNIN: Light = [0.45, 1.25, 2.3];
const CORK: Light = [1, 1.04, 1.1];
/** What a waxy or downy face throws back before the light gets in. */
const WAX: Light = [0.42, 0.52, 0.56];

type Stains = readonly (readonly [Light, number])[];
/** What is left of `light` in each channel, under so much wax. */
function through(light: number, stains: Stains, wax = 0): number[] {
  return [0, 1, 2].map(i => wax * WAX[i] + (1 - wax) * light * Math.exp(-stains.reduce((sum, [of, much]) => sum + of[i] * much, 0)));
}
const more = (stains: Stains, by: number): Stains => stains.map(([of, much]) => [of, much * by]);
function colour({ put }: Draw, name: string, channels: readonly number[]) {
  ["Red", "Green", "Blue"].forEach((channel, i) => put(`/material/${name}${channel}`, channels[i]));
}
const anthocyanin = (mild: number) => ANTHOCYANIN[0].map((v, i) => v + mild * (ANTHOCYANIN[1][i] - v)) as unknown as Light;

/** A leaf's two faces and the light it lets through. Says whether it is turning. */
export function leafColours(draw: Draw, years: number, down: number): boolean {
  const { next, lin, log, asleep } = draw;
  // A leaf kept over winter does not turn. One that turns loses its green first,
  // shows the yellow it had, may make red, and browns last.
  const turned = asleep(years > 1 ? 1 : 0.6, () => lin(0.35, 1)), late = next();
  const green = log(0.4, 1.9) * (1 + 0.15 * Math.log(years)) * (1 - turned) ** 1.5;
  const yellow = log(0.12, 0.7) + 0.5 * turned;
  const red = asleep(0.78, () => log(0.4, 1.7)) + turned * asleep(0.45, () => log(0.3, 1.8));
  const brown = turned * Math.max(0, late - 0.6) * 2.2;
  const wax = asleep(0.7, () => lin(0.05, 0.35)) * (1 - turned);
  const stains: Stains = [[CHLOROPHYLL, green], [CAROTENE, yellow], [anthocyanin(next() ** 2), red], [TANNIN, brown]];
  // Hardly ever, a leaf shines in a colour of its own that no pigment has.
  const strange = next() < 0.02, sheen = [next(), next(), next()].map(v => 0.02 + 0.35 * v * v);
  const front = strange ? sheen : through(0.46, stains, wax);
  colour(draw, "leafFront", front);
  // The lower face has less in it, and its down is white.
  const back = Math.min(0.6, wax + 0.06 + 0.35 * down);
  colour(draw, "leafBack", strange ? sheen.map(v => Math.min(1, v * 1.4)) : through(0.5, more(stains, 0.7), back));
  colour(draw, "transmission", strange ? sheen.map(v => Math.min(0.8, v * 2.2)) : through(0.85, more(stains, 0.62)));
  return turned > 0;
}

/** Old bark, young bark and the green or red shoot. */
export function barkColours(draw: Draw, peel: number) {
  const { next, lin, log, asleep } = draw;
  // Cork darkens as it gathers and falls with the bark that peels; tannin reddens.
  const cork = log(0.12, 2.6) * (1 - 0.7 * peel), red = asleep(0.3, () => log(0.15, 1.5));
  const live = asleep(0.8, () => log(0.1, 0.5)), chalk = asleep(0.7, () => lin(0.1, 0.8));
  const bark: Stains = [[CORK, cork], [TANNIN, red], [CHLOROPHYLL, live], [CAROTENE, live]];
  const white = 1 - 0.8 * chalk;
  colour(draw, "bark", through(0.78, more(bark, white)));
  colour(draw, "mature", through(0.72, [...more(bark, white), [CORK, lin(0, 0.7) * (1 - peel)]]));
  // What is shed bares young bark, darker the longer it stands bare.
  if (peel) [["peel", 0.15], ["peelEarly", 0.4], ["peelLate", 0.7]].forEach(([name, age]) =>
    colour(draw, name as string, through(0.8, more(bark, white * (age as number)))));
  colour(draw, "shoot", through(0.5, [[CHLOROPHYLL, log(0.1, 1.2)], [CAROTENE, 0.3], [TANNIN, next()], [anthocyanin(0.2), asleep(0.6, () => log(0.3, 1.6))]]));
}

/** Petals are white where nothing stains them. */
export function petalColours(draw: Draw) {
  const { next, lin, log, asleep } = draw;
  const stains: Stains = [[anthocyanin(next()), asleep(0.25, () => log(0.06, 1.7))], [CAROTENE, asleep(0.6, () => log(0.15, 1.6))]];
  colour(draw, "bloomFront", through(0.9, stains));
  colour(draw, "bloomBack", through(0.84, more(stains, lin(0.4, 1))));
  colour(draw, "bloomEye", through(0.8, [[anthocyanin(next()), log(0.1, 2.2)], [CAROTENE, next()], [CHLOROPHYLL, asleep(0.6, next)]]));
}
