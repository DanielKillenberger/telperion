// Playwright runs this in the page. Only numeric counters may leave it.
function growthProgress() {
  const m = window.__landscapeMetrics;
  const probe = window.growthProbe;
  const previous = probe?.previous ?? probe?.checkpoint;
  const count = (value) => Number.isFinite(value) ? value : null;
  return {
    simulated: count(m?.growthStepsSimulated),
    applied: count(m?.growthStepsApplied),
    presented: count(m?.growthStepsPresented),
    totalUpdates: null, // The target is local to growValley.
    treesMature: count(m?.treesMature),
    heroUploads: count(m?.heroUploads),
    skippedFrames: count(m?.skippedFrames),
    totalFrames: count(m?.totalFrames),
    previous: previous ? {
      secondsAgo: count(Math.round((performance.now() - previous.ms) / 1000)),
      simulated: count(previous.simulated),
      applied: count(previous.applied),
      presented: count(previous.presented),
    } : null,
  };
}

export async function reportGrowthTimeout(page, error) {
  if (error.name !== 'TimeoutError') throw error;
  let timer;
  let progress = null;
  try {
    // The renderer itself may be stuck.
    progress = await Promise.race([
      page.evaluate(growthProgress),
      new Promise((resolve) => { timer = setTimeout(resolve, 1000, null); }),
    ]);
  } catch {
    // The page may already have closed. Preserve the readiness failure.
  } finally {
    clearTimeout(timer);
  }
  console.error('landscape readiness timeout:', JSON.stringify(progress ?? 'metrics unavailable'));
  throw error;
}
