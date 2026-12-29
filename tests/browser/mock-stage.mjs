// A stage that draws a label in place of the tree, for the Studio's page where
// headless Chromium has no WebGPU adapter. It takes the place of
// packages/render/rust-stage.ts, and refuses a tree of the age in __mockRefusedAge.
export const MOCK_STAGE_ESM = `
export async function createStage(canvas, options) {
  if (window.__holdStage) await new Promise(release => { window.__startStage = release; });
  window.__failStage = options?.onError;
  window.__mockPokeStarted = options?.poke?.started ?? null;
  const ctx = canvas.getContext('2d');
  const drawBackdrop = (label) => {
    if (!ctx) return;
    canvas.width = Math.max(1, canvas.clientWidth || 800);
    canvas.height = Math.max(1, canvas.clientHeight || 600);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.fillStyle = 'rgba(210, 242, 154, 0.14)';
    ctx.beginPath();
    ctx.arc(canvas.width * 0.5, canvas.height * 0.45, Math.min(canvas.width, canvas.height) * 0.22, 0, Math.PI * 2);
    ctx.fill();
    ctx.fillStyle = 'rgba(246, 250, 246, 0.72)';
    ctx.font = '13px system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText(label, canvas.width * 0.5, canvas.height * 0.46);
  };
  let scene = { windStrength: 0, sunAzimuth: 0.7, sunElevation: 0.6 };
  const show = (family) => {
    if (family.age === window.__mockRefusedAge) throw Error('the stage refused this tree');
    drawBackdrop('Tree preview · age ' + family.age + 'y (mock stage)');
    return { foliageInstances: 28400, floretInstances: 0, bounds: { min: [-3, 0, -3], max: [3, 12, 3] } };
  };
  window.__mockStageColliders = [];
  drawBackdrop('Studio preview (headless mock stage — no WebGPU adapter)');
  return {
    enablePush() {},
    setTree: show,
    expect() {},
    submitStudio: show,
    setFigure() {},
    setEnvironmentPreview(preview) { window.__mockEnvironment = preview; },
    setTool() {},
    aim() {},
    shown() { return Promise.resolve(); },
    setPair() {
      const s = { foliageInstances: 28400, floretInstances: 0, bounds: { min: [-3, 0, -3], max: [3, 12, 3] } };
      return { first: s, second: s };
    },
    setTime() {},
    setPlayback() {},
    playback() { return null; },
    useAutomaticTime() {},
    zoom() {},
    beginGrowth() {
      return {
        committed: () => 1,
        horizon: () => 10,
        growTo: (a) => a,
        draw: () => ({ foliageInstances: 1000, floretInstances: 0, bounds: { min: [-1, 0, -1], max: [1, 4, 1] } }),
        dispose() {},
      };
    },
    setView() {},
    setLodFrozen() {},
    setDiagnosticMode() {},
    scene() { return { ...scene }; },
    setScene(next) { scene = { ...next }; window.__wind = scene.windStrength; },
    addWindEmitter(...args) { (window.__gusts ??= []).push(args); },
    setContacts() {},
    setTrunkCarving() { window.__mockCarved = true; },
    clearTrunkCarving() { window.__mockCarved = false; },
    setColliders(data) {
      window.__mockStageColliders.push(data ? { count: data.runs.length, geomLen: data.geometry.length } : null);
    },
    colliderOverlayStats() {
      const last = window.__mockStageColliders.at(-1);
      return {
        active: Boolean(last && last.count > 0),
        allocated: Boolean(last && last.count > 0),
        count: last ? last.count : 0,
        allocations: window.__mockStageColliders.filter(Boolean).length,
        draws: window.__mockStageColliders.filter(Boolean).length,
      };
    },
    frame() {},
    orbit() { return window.__cachedOrbit ?? null; },
    look(value) { window.__restoredOrbit = value; },
    frameIfWaiting() {},
    waiting() { return false; },
    frameNext() {},
    setFree() {},
    capture(read) { return window.__allowPictures ? Promise.resolve(read(canvas)) : Promise.reject(new Error('capture-unavailable')); },
    stats() { return { drawCalls: 4, triangles: 12000, woodCounted: false, instances: 28400 }; },
    timing() { return Promise.resolve({}); },
    dispose() {},
  };
}
`;
