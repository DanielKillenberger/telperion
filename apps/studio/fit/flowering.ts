import type { GrowerParams } from "@telperion/render/params";

/** Whether the tree flowers, by which rows, and what to try where nothing does. */
export function floweringStatus(params: GrowerParams, floret_instances: number) {
  const superEnabled = Boolean(params.family.supernatural.enabled);
  const activePaths: string[] = [];
  let maxShare = 0;
  let overridden = false;
  if (superEnabled) {
    for (const [key, value] of Object.entries(params.family.supernatural.flowering ?? {})) {
      if (typeof value !== "number") continue;
      overridden = true;
      if (value > 0) {
        activePaths.push(`/supernatural/flowering/${key}`);
        if (value > maxShare) maxShare = value;
      }
    }
  }
  if (!overridden && params.family.bloom.flowering > 0) {
    activePaths.push("/bloom/flowering");
    maxShare = params.family.bloom.flowering;
  }
  for (const row of ["lateralFlowering", "oldWoodFlowering"] as const) {
    const share = params.family.bloom[row];
    if (share <= 0) continue;
    activePaths.push(`/bloom/${row}`);
    maxShare = Math.max(maxShare, share);
  }
  const enabled = maxShare > 0;
  const hint = floret_instances > 0
    ? undefined
    : enabled
      ? "Check the season, age and surviving buds. Axillary clusters need leafy shoots."
      : overridden
        ? "Raise a /supernatural/flowering age share or clear the overrides to use /bloom/flowering."
        : "Raise /bloom/flowering above zero to flower naturally, /bloom/lateralFlowering to flower along young shoots, or /bloom/oldWoodFlowering on older wood.";
  return {
    enabled,
    floret_instances,
    ...(enabled && { max_share: maxShare, active_paths: activePaths }),
    ...(hint && { hint }),
  };
}
