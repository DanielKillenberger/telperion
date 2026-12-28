/* What the page says to the worker that makes a tree, and what it hears. */
import type { Family } from "telperion";
import type { Finish, Look } from "./state";

export type Step = "start" | "improve" | "look" | "causes" | "finish" | "starts";
/** The page asks for a step, or for the best use of `workers` threads. */
export type Ask = { type: "open"; workers: number } | { type: "step"; id: number; step: Step; args: object }
  /** Drop the step being made; the looks so far stay. `unseen` where the page
   *  waits for a step, which is taken back even if it is done by now. */
  | { type: "halt"; unseen: boolean };

export interface Answer {
  text: string;
  /** Which look this is, from 1. */
  look?: number;
  tree?: Family;
  /** The known tree it started from. */
  from?: Family;
  started?: string;
  season?: Look["season"];
  /** Every number asked of the tree, by name. */
  measures?: Record<string, { is: number | null; range: [number, number]; met: boolean }>;
  belief?: string;
  stands?: Finish["stands"];
  gaps?: string[];
  left?: string[];
  starts?: { id: string; flowers: string | null }[];
  picture?: { mimeType: string; data: string };
}
/** A step that needs longer than one call may take. */
export interface Making { status: "making"; seconds: number; trees: number }

export type Told =
  | { type: "answer"; id: number; answer: Answer | Making }
  | { type: "refused"; id: number; error: string }
  | { type: "progress"; trees: number; drawing: boolean };

/** Asked of a worker that grows. */
export interface Grow { id: number; tree: string; sparing: boolean }
export interface Grown { id: number; measures: string | null; /** Whether the worker broke. */ broken?: boolean }

/** Asked of the worker that draws. */
export type Draw =
  | { id: number; type: "stand"; trees: string[] }
  | { id: number; type: "picture"; at: number; family: string; whole: boolean; bare: boolean; camera: number[] };
export interface Drawn { id: number; value?: string | Uint8Array; error?: string }
