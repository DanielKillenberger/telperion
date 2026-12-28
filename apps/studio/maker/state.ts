/* What the page knows of a tree an AI is making, for a panel to draw from.
 * `TreeMaker` gives it whole on every change, and null where no tree is being
 * made. Everything is there from the moment it is known, and nothing is taken
 * back, except `finish` when the AI goes on after it. */
import type { GrowerParams } from "@telperion/render/params";

export interface State {
  /** Its names as the AI gave them. */
  species: string;
  scientific: string;
  /** What is happening now: the AI thinks between two steps, trees are grown
   *  and measured, a look is drawn, the tree is finished, or the person has
   *  taken over. */
  doing: "thinking" | "growing" | "drawing" | "finished" | "taken";
  /** Why the AI does this, one sentence in its own words. */
  said: string;
  /** Trees grown in this step so far. */
  trees: number;
  /** The published sizes it works towards, with where they were read. */
  facts: Fact[];
  /** Every look so far, the first first. */
  looks: Look[];
  finish?: Finish;
}

/** A published size: `height_m`, `crown_width_m` and the like. */
export interface Fact { name: string; low?: number; high?: number; source: string }

export interface Look {
  /** Its number, from 1. */
  n: number;
  /** The picture the AI judges by, as a data URL: two of the tree beside a
   *  person, its bark and a spray of its leaves. */
  picture: string;
  /** What the AI said of this step: what was wrong and what it does about it. */
  said: string;
  measures: Measure[];
  /** How many of the measures it meets, of how many. */
  met: number;
  asked: number;
  /** In summer leaf, or in flower where the AI asked for flowers. */
  season: "leaf" | "flower";
  /** The tree itself: `tools.apply(look.tree, {}, …)` puts it back on the canvas. */
  tree: GrowerParams;
}

/** One number asked of the tree: the range asked for and what it reached. */
export interface Measure { name: string; low: number; high: number; is: number | null; met: boolean }

export type Stands = "right" | "off" | "unreached";
export interface Finish {
  /** The look it kept. */
  look: number;
  /** ready, second look, or not reached because of a named part. */
  belief: string;
  /** The AI's word on habit, crown, leaves, bark and fruit. */
  stands: Record<string, Stands>;
  /** What no parameter reached. */
  gaps: string[];
  /** Faults it left though a parameter might mend them. */
  left: string[];
  tree: GrowerParams;
}
