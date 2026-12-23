import type { BufferGeometry, Material } from "three";

/** One step of detail: a mesh of the whole piece in the piece's own frame, and
 * how far, in metres at a placement scale of 1, its surface may lie from the
 * piece's finest. Steps may share attributes and differ only in their index. */
export interface FoliageStep {
  readonly geometry: BufferGeometry;
  readonly deviation: number;
}

/** A piece of foliage as it is drawn: its steps from coarse to fine, each
 * deviating strictly less than the one before, and the one material all of
 * them share. A piece with no coarser mesh has a single step. Who made the
 * piece is not recorded, and nothing that chooses or draws a step may ask. */
export interface FoliageLadder {
  readonly steps: readonly FoliageStep[];
  readonly material: Material;
}
