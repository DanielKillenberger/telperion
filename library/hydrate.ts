import type { Family } from "../src/browser/parameters.generated";

const RETIRED_HABIT_KEYS = [
  "reachProbeSteps", "apicalDominance", "whorlStrength", "leaderInternode", "lateralsPerStation",
  "lateralPitch", "pitchVariation", "pitchByHeight", "raggedReach", "risePrimary", "riseSecondary",
  "crookedness", "lateralSpacing", "lateralLengthRatio", "lateralOrders", "attractorWeight",
  "twigTipTaper", "sheddingThreshold", "codominance", "forkHeight", "forkHeightSpread", "forkWays",
  "forkDivergence", "forkLean", "forkLeanSpread",
] as const;
const RETIRED_ENVELOPE_KEYS = [
  "height", "crownBase", "spread", "fullness", "shoulder", "irregularity", "lobeScale",
] as const;
const RETIRED_GROWTH_KEYS = [
  "influenceRadius", "killDistance", "stepDistance", "trunkHeight", "maxNodes", "maxTurnPerStep",
] as const;
const RETIRED_TWIG_KEYS = [
  "lengthRatio", "ratioPower", "internodeFactor", "maxInternodes", "laterals", "generations",
  "limbRadius", "reach", "angle", "angleVariation", "vigourVariation", "divergence", "hang",
  "pendulousLength", "pendulousRadius", "curtainSeparation", "sag", "pendulousVariation",
  "curtainDrop", "curtainClearance", "maxDroop", "curtainStepClearance",
] as const;
const RETIRED_RADII_KEYS = [
  "forkExponent", "lengthTaper", "maxTaperExponent", "lateralShare", "forkBalance", "girthHold", "girthFall",
] as const;
const RETIRED_SURFACE_MESSAGES = new Map<string, string>([
  ["lobes", "/surface/lobes is retired: rigid periodic trunk lobes were replaced by continuous organic /surface/cambialFluting (0..=1)"],
  ["lobeDepth", "/surface/lobeDepth is retired: periodic trunk lobe depth was replaced by continuous organic /surface/cambialFluting (0..=1)"],
  ["twistRate", "/surface/twistRate is retired: use continuous helical /surface/spiralGrain (-1..=1)"],
]);

function stripRetiredGroup(parent: Record<string, unknown>, group: string, keys: readonly string[]) {
  const child = parent[group];
  if (!child || typeof child !== "object" || Array.isArray(child)) return;
  const record = child as Record<string, unknown>;
  for (const key of keys) delete record[key];
  if (Object.keys(record).length === 0) delete parent[group];
}

/** Before a tree had a display phase it stood in full summer leaf with its
    flowers `seasonAdvance` past mid-bloom, whatever date they opened. Leaf and
    flower now share one calendar, so the flowers open on the date that puts
    them at that same point when the leaves are full. */
function restInSummer({ bloom, supernatural }: Family) {
  const { lasts } = bloom;
  const advance = bloom.seasonAdvance ?? 0;
  const opening = (shown: number) => (((0.5 - 0.5 * shown - advance) % 1) + 1) % 1;
  bloom.displayPhase = 0.5;
  bloom.seasonAdvance = 0;
  bloom.opens = opening(lasts);
  const glow = supernatural.bloom;
  if (glow?.opens !== undefined || glow?.lasts !== undefined) glow.opens = opening(glow.lasts ?? lasts);
}

/** Frozen library entries can predate added rows or still carry retired legacy
    scaffold/radii/shellDepth/divergence rows. Clone and strip only those exact known
    no-op retired keys before validation and editing. Visually active retired
    surface fluting rows are refused by name with their replacements; unknown
    keys (including inside retired groups) and invalid values still fail. */
export function hydrate<T extends Family>(family: T): T {
  const copy = structuredClone(family);
  const raw = copy as unknown as Record<string, unknown>;
  delete raw.shellDepth;
  // No grown tree read it: `/traits/form/phyllotaxisRad` turns the leaves.
  const canopyRows = raw.canopy;
  if (canopyRows && typeof canopyRows === "object" && !Array.isArray(canopyRows))
    delete (canopyRows as Record<string, unknown>).divergence;
  const sk = raw.skeleton;
  if (sk && typeof sk === "object" && !Array.isArray(sk)) {
    const skeleton = sk as Record<string, unknown>;
    for (const k of ["attractors", "samplingAttemptsPerAttractor", "step"]) delete skeleton[k];
    stripRetiredGroup(skeleton, "habit", RETIRED_HABIT_KEYS);
    stripRetiredGroup(skeleton, "envelope", RETIRED_ENVELOPE_KEYS);
    stripRetiredGroup(skeleton, "growth", RETIRED_GROWTH_KEYS);
    const bias = skeleton.bias;
    if (bias && typeof bias === "object" && !Array.isArray(bias)) {
      const b = bias as Record<string, unknown>;
      delete b.gravitropism;
      delete b.lean;
    }
    const twigs = skeleton.twigs;
    if (twigs && typeof twigs === "object" && !Array.isArray(twigs)) {
      const tw = twigs as Record<string, unknown>;
      for (const k of RETIRED_TWIG_KEYS) delete tw[k];
      const twig = tw.twig;
      if (twig && typeof twig === "object" && !Array.isArray(twig)) {
        const t = twig as Record<string, unknown>;
        delete t.length;
        delete t.bearingDiameter;
      }
    }
  }
  const radii = raw.radii;
  if (radii && typeof radii === "object" && !Array.isArray(radii)) {
    const r = radii as Record<string, unknown>;
    for (const k of RETIRED_RADII_KEYS) delete r[k];
  }
  const surf = raw.surface;
  if (surf && typeof surf === "object" && !Array.isArray(surf)) {
    const s = surf as Record<string, unknown>;
    for (const [k, message] of RETIRED_SURFACE_MESSAGES)
      if (Object.hasOwn(s, k)) throw Error(message);
  }
  const { form, wood } = copy.traits;
  const { light } = copy.supernatural;
  const { element, canopy, surface, material, bloom } = copy;
  if (bloom.flowering === undefined) bloom.flowering = 0;
  if (bloom.axillaryShare === undefined) bloom.axillaryShare = 0;
  if (bloom.corollaFusion === undefined) bloom.corollaFusion = 0;
  if (bloom.bilateralSymmetry === undefined) bloom.bilateralSymmetry = 0;
  if (bloom.lowerLipScale === undefined) bloom.lowerLipScale = 0;
  if (bloom.oldWoodFlowering === undefined) bloom.oldWoodFlowering = 0;
  bloom.lateralFlowering ??= 0;
  // A stalk was as thick as the stamens drawn before it had a width of its own.
  const { enabled, bloom: glow } = copy.supernatural;
  bloom.pedicelWidth ??= (enabled ? glow?.stamenWidth : undefined) ?? bloom.stamenWidth ?? 0.0004;
  bloom.pedicelVariation ??= 0;
  bloom.spreadVariation ??= 0;
  bloom.stalkBranching ??= 0;
  if (bloom.fruitSet === undefined) bloom.fruitSet = 0;
  if (bloom.ovaryExpansion === undefined) bloom.ovaryExpansion = 1;
  if (bloom.axialExpansion === undefined) bloom.axialExpansion = 1;
  if (bloom.displayPhase === undefined) restInSummer(copy);
  bloom.budburst ??= 0.26;
  bloom.senescence ??= 0.63;
  bloom.senescenceDuration ??= 0.2;
  bloom.anthocyanin ??= 0;
  if (bloom.seasonAdvance === undefined) bloom.seasonAdvance = 0;
  if (material.fruitRed === undefined) material.fruitRed = 0.55;
  if (material.fruitGreen === undefined) material.fruitGreen = 0.06;
  if (material.fruitBlue === undefined) material.fruitBlue = 0.02;
  if (material.fruitRoughness === undefined) material.fruitRoughness = 0.45;
  if (material.innerBarkRed === undefined) material.innerBarkRed = 0;
  if (material.innerBarkGreen === undefined) material.innerBarkGreen = 0;
  if (material.innerBarkBlue === undefined) material.innerBarkBlue = 0;
  if (material.innerBarkExposure === undefined) material.innerBarkExposure = 0;
  // An older family's stalks keep the shoot's colour.
  for (const [row, value] of [
    ["stalkRed", 0.24], ["stalkGreen", 0.27], ["stalkBlue", 0.09],
    ["cupRed", 0.26], ["cupGreen", 0.07], ["cupBlue", 0.05], ["stalkShare", 0],
  ] as const) if (material[row] === undefined) material[row] = value;
  // An older family's bark carries the moss every bark was drawn with.
  if (material.barkMoss === undefined) material.barkMoss = 0.5;
  if (surface.cambialFluting === undefined) surface.cambialFluting = 0;
  if (surface.spiralGrain === undefined) surface.spiralGrain = 0;
  if (material.leafFormVariation === undefined) material.leafFormVariation = 0;
  if (material.leafChromaVariation === undefined) material.leafChromaVariation = 0;
  if (form.limbLift === undefined) form.limbLift = 0;
  if (form.apicalRelax === undefined) form.apicalRelax = 0;
  if (form.apicalRelaxHeightM === undefined) form.apicalRelaxHeightM = 0;
  if (form.sympodialOrderDecay === undefined) form.sympodialOrderDecay = 0;
  if (form.crownClearStrength === undefined) form.crownClearStrength = 0;
  if (form.oppositeBranching === undefined) form.oppositeBranching = 0;
  if (form.basitony === undefined) form.basitony = 0;
  if (form.basalStoolSpread === undefined) form.basalStoolSpread = 0;
  if (form.basalBudRelease === undefined) form.basalBudRelease = 0;
  if (form.basalDecumbency === undefined) form.basalDecumbency = 0;
  if (form.limbSettleYears === undefined) form.limbSettleYears = 0;
  if (form.crownArrest === undefined) form.crownArrest = 0;
  if (wood.storageParenchyma === undefined) wood.storageParenchyma = 0;
  if (wood.storageFocus === undefined) wood.storageFocus = 0.5;
  if (canopy.oppositeLeaves === undefined) canopy.oppositeLeaves = 0;
  if (canopy.axillaryFlush === undefined) canopy.axillaryFlush = 0;
  if (canopy.apicalTuft === undefined) canopy.apicalTuft = 0;
  if (canopy.basalShedding === undefined) canopy.basalShedding = 0;
  if (canopy.caulineStemShare === undefined) canopy.caulineStemShare = 0;
  if (canopy.leafSplay === undefined) canopy.leafSplay = 0;
  if (form.shootOrthotropy === undefined) form.shootOrthotropy = 0;
  if (canopy.branchRosette === undefined) canopy.branchRosette = 0;
  if (canopy.leafletFanSpread === undefined) canopy.leafletFanSpread = 0;
  if (canopy.leafletFanArc === undefined) canopy.leafletFanArc = 180;
  if (canopy.pinnaContinuation === undefined) canopy.pinnaContinuation = 0;
  if (canopy.leafletTaper === undefined) canopy.leafletTaper = 0;
  if (canopy.leafletJoin === undefined) canopy.leafletJoin = 0;
  if (light.lustre === undefined) light.lustre = 0;
  if (light.throat === undefined) light.throat = 0;
  if (element.marginRoll === undefined) element.marginRoll = 0;
  if (material.leafBackPubescence === undefined) material.leafBackPubescence = 0;
  if (element.scaleAppress === undefined) element.scaleAppress = 0;
  if (canopy.sprayFlatten === undefined) canopy.sprayFlatten = 0;
  return copy;
}
