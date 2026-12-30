export { TreeEngine, initializeTreeCore, ORDINARY, OREGON_WHITE_OAK, NORWAY_SPRUCE, SILVER_BIRCH, presetById, TELPERION, LAURELIN, TWO_TREES, PRESETS } from "./browser/core";
export type { FoliageAnatomy, LeafMask, Family, TreePreset, Outputs, Bounds, Timings, Stages, Diagnostics, TreeOutput, ElementLevel, FarLeaf, TreeStep, SurfaceChunk } from "./browser/core";
export { bakeMaps } from "./browser/maps";
export type { BakedMaps } from "./browser/maps";
export type { CutOptions, CutPlane, CutRegion, CutTool } from "./browser/cut";
// What a cut's worker is asked and answers, for `telperion/three` alone.
export type { CutAnswer, CutFaces, CutHeld, CutMade, CutRequest } from "./browser/cut";
export { TreeMotion, POSE_FLOATS, deformPoint } from "./browser/motion";
export type { Contact, Limb } from "./browser/motion";
export { decodeNormals } from "./browser/wood";
export { LEAF_WORDS, leafWords, leafKey, leafPosition, leafScale, leafRotation, leafTransform } from "./browser/leaf";
export type { LeafReference, LeafWords, Vector } from "./browser/leaf";
