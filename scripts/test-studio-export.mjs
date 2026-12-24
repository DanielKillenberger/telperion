import { createHash } from 'node:crypto';
import { createServer as createHttpServer } from 'node:http';
import { mkdir, readdir, readFile, stat, writeFile } from 'node:fs/promises';
import { extname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { brotliCompressSync } from 'node:zlib';
import { createServer as createViteServer } from 'vite';

/* Browser verification for Studio GLB export and collision capsules (R1–R16).
 * - Exercises the real ES module worker (`apps/studio/export-worker.ts`) and
 *   lazy `telperion-studio-export.wasm` in headless Chromium (both Vite dev
 *   and `dist-site` production build).
 * - Validates every browser-exported GLB with Khronos `gltf-validator` (0 errors,
 *   0 warnings) and imports it with Three.js `GLTFLoader` (finite world bounds,
 *   matrices, skinning joint rotation, materials, instancing, collider extras).
 * - Captures desktop (1280x900) and mobile (390x844) screenshots and checks
 *   WebGPU availability honestly. */

const root = fileURLToPath(new URL('../', import.meta.url));
const outDir = resolve(root, process.env.BROWSER_EVIDENCE ?? '.flow/evidence/studio-glb-export-and-colliders/raw');
await mkdir(outDir, { recursive: true });

const { chromium } = await import(
  process.env.PLAYWRIGHT_MODULE ? pathToFileURL(process.env.PLAYWRIGHT_MODULE).href : 'playwright'
);
const validator = await import('gltf-validator');
const THREE = await import('three');
const { GLTFLoader } = await import('three/examples/jsm/loaders/GLTFLoader.js');
if (typeof globalThis.self === 'undefined') {
  globalThis.self = globalThis;
}

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.webp': 'image/webp',
};

async function serveStaticDir(dir) {
  const server = createHttpServer(async (req, res) => {
    try {
      const urlPath = new URL(req.url ?? '/', 'http://127.0.0.1').pathname;
      const rel = urlPath === '/' ? 'index.html' : urlPath.replace(/^\/+/, '');
      const full = resolve(dir, rel);
      if (!full.startsWith(resolve(dir))) {
        res.writeHead(403).end('forbidden');
        return;
      }
      const data = await readFile(full);
      res.writeHead(200, { 'Content-Type': MIME[extname(full)] ?? 'application/octet-stream' });
      res.end(data);
    } catch {
      res.writeHead(404).end('not found');
    }
  });
  await new Promise((resolveListen) => server.listen(0, '127.0.0.1', resolveListen));
  const { port } = server.address();
  return { server, url: `http://127.0.0.1:${port}` };
}

function parseGlbJson(buf) {
  const view = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  const magic = view.getUint32(0, true);
  if (magic !== 0x46546c67) throw Error(`Invalid GLB magic: 0x${magic.toString(16)}`);
  const version = view.getUint32(4, true);
  if (version !== 2) throw Error(`Unsupported glTF version: ${version}`);
  const totalLen = view.getUint32(8, true);
  if (totalLen !== buf.byteLength) throw Error(`GLB header length ${totalLen} != ${buf.byteLength}`);
  const jsonLen = view.getUint32(12, true);
  const jsonType = view.getUint32(16, true);
  if (jsonType !== 0x4e4f534a) throw Error('Missing JSON chunk');
  const jsonText = new TextDecoder().decode(buf.subarray(20, 20 + jsonLen));
  return JSON.parse(jsonText);
}

function loadWithThree(bytes) {
  const loader = new GLTFLoader();
  const ab = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
  return new Promise((resolveLoad, rejectLoad) => {
    loader.parse(ab, '', resolveLoad, rejectLoad);
  });
}

async function verifyGlb(label, bytes, options, summary) {
  const gltfJson = parseGlbJson(bytes);
  const report = await validator.validateBytes(bytes, { maxIssues: 50 });
  const errors = report.issues.numErrors;
  const warnings = report.issues.numWarnings;
  const infos = report.issues.numInfos;
  if (errors !== 0 || warnings !== 0) {
    throw Error(
      `${label}: gltf-validator failed (${errors} errors, ${warnings} warnings): ${JSON.stringify(report.issues.messages.slice(0, 5))}`,
    );
  }

  // Verify summary estimates and exact counts against decoded JSON.
  const actualBytes = bytes.byteLength;
  const diff = Math.abs(summary.estimatedBytes - actualBytes);
  const tol = Math.max(Math.floor(actualBytes * 0.15), 64 * 1024);
  if (diff > tol) {
    throw Error(`${label}: estimatedBytes ${summary.estimatedBytes} outside tolerance of actual ${actualBytes} (diff ${diff} > ${tol})`);
  }

  const meshes = gltfJson.meshes ?? [];
  const accessors = gltfJson.accessors ?? [];
  const nodes = gltfJson.nodes ?? [];
  const skins = gltfJson.skins ?? [];
  const meshTris = meshes.map((m) =>
    m.primitives.reduce((acc, p) => acc + accessors[p.indices].count / 3, 0),
  );
  const woodIdx = meshes.findIndex((m) => m.name === 'wood');
  const decodedWoodTris = woodIdx >= 0 ? meshTris[woodIdx] : 0;
  let decodedFoliageTris = 0;
  let decodedCapsules = 0;
  for (const node of nodes) {
    const inst = node.extensions?.EXT_mesh_gpu_instancing?.attributes;
    if (inst) {
      decodedFoliageTris += meshTris[node.mesh] * accessors[inst.TRANSLATION].count;
    }
    if (node.extras?.telperion?.collider) {
      decodedCapsules += 1;
    }
  }
  const decodedJoints = skins[0]?.joints?.length ?? 0;

  if (decodedWoodTris !== summary.woodTriangles) {
    throw Error(`${label}: wood tris ${decodedWoodTris} != summary ${summary.woodTriangles}`);
  }
  if (decodedFoliageTris !== summary.foliageTriangles) {
    throw Error(`${label}: foliage tris ${decodedFoliageTris} != summary ${summary.foliageTriangles}`);
  }
  if (decodedCapsules !== summary.capsuleCount) {
    throw Error(`${label}: capsules ${decodedCapsules} != summary ${summary.capsuleCount}`);
  }
  if (decodedJoints !== summary.jointCount) {
    throw Error(`${label}: joints ${decodedJoints} != summary ${summary.jointCount}`);
  }

  const hasInstExt = (gltfJson.extensionsUsed ?? []).includes('EXT_mesh_gpu_instancing');
  if (!options.foliage && hasInstExt) {
    throw Error(`${label}: disabled foliage must not declare EXT_mesh_gpu_instancing`);
  }
  if (options.skin !== (skins.length > 0)) {
    throw Error(`${label}: skin presence mismatch`);
  }
  if (!options.colliders && decodedCapsules !== 0) {
    throw Error(`${label}: disabled colliders left ${decodedCapsules} collider nodes`);
  }

  // Import into Three.js GLTFLoader and verify finite bounds, matrices, and joint motion.
  const loaded = await loadWithThree(bytes);
  loaded.scene.updateMatrixWorld(true);
  const box = new THREE.Box3().setFromObject(loaded.scene);
  for (const v of [box.min.x, box.min.y, box.min.z, box.max.x, box.max.y, box.max.z]) {
    if (!Number.isFinite(v)) throw Error(`${label}: Three.js scene bounds not finite`);
  }
  let skinnedMesh = null;
  let threeColliderNodes = 0;
  loaded.scene.traverse((obj) => {
    for (const el of obj.matrixWorld.elements) {
      if (!Number.isFinite(el)) throw Error(`${label}: non-finite world matrix on ${obj.name}`);
    }
    if (obj.isSkinnedMesh) skinnedMesh = obj;
    if (obj.userData?.telperion?.collider) threeColliderNodes += 1;
  });
  if (threeColliderNodes !== decodedCapsules) {
    throw Error(`${label}: Three.js saw ${threeColliderNodes} colliders vs ${decodedCapsules}`);
  }

  let jointMotionVerified = false;
  if (options.skin) {
    if (!skinnedMesh || !skinnedMesh.skeleton?.bones?.length) {
      throw Error(`${label}: Three.js GLTFLoader did not construct a SkinnedMesh skeleton`);
    }
    const bone =
      skinnedMesh.skeleton.bones.find((b) => b.children.some((c) => c.userData?.telperion?.collider)) ??
      skinnedMesh.skeleton.bones[0];
    const attached = bone.children.find((c) => c.userData?.telperion?.collider) ?? null;
    const boneIdx = skinnedMesh.skeleton.bones.indexOf(bone);
    const skinIdxAttr = skinnedMesh.geometry.getAttribute('skinIndex');
    let boundVert = -1;
    for (let i = 0; i < skinIdxAttr.count; i += 1) {
      if (skinIdxAttr.getX(i) === boneIdx) {
        const pos = skinnedMesh.geometry.getAttribute('position');
        const p = new THREE.Vector3().fromBufferAttribute(pos, i);
        const bp = new THREE.Vector3();
        bone.getWorldPosition(bp);
        if (p.distanceTo(bp) > 0.05) {
          boundVert = i;
          break;
        }
      }
    }
    if (boundVert < 0) boundVert = 0;
    const beforeVert = new THREE.Vector3().fromBufferAttribute(
      skinnedMesh.geometry.getAttribute('position'),
      boundVert,
    );
    skinnedMesh.applyBoneTransform(boundVert, beforeVert);
    const beforeAttached = attached ? new THREE.Vector3() : null;
    if (attached && beforeAttached) attached.getWorldPosition(beforeAttached);

    bone.rotation.z += 0.35;
    loaded.scene.updateMatrixWorld(true);

    const afterVert = new THREE.Vector3().fromBufferAttribute(
      skinnedMesh.geometry.getAttribute('position'),
      boundVert,
    );
    skinnedMesh.applyBoneTransform(boundVert, afterVert);
    const vertDelta = beforeVert.distanceTo(afterVert);
    if (!(vertDelta > 1e-3)) {
      throw Error(`${label}: rotating scaffold bone ${bone.name} moved bound wood by only ${vertDelta}`);
    }
    if (attached && beforeAttached) {
      const afterAttached = new THREE.Vector3();
      attached.getWorldPosition(afterAttached);
      const colDelta = beforeAttached.distanceTo(afterAttached);
      if (!(colDelta > 1e-3)) {
        throw Error(`${label}: rotating scaffold bone ${bone.name} moved attached collider by only ${colDelta}`);
      }
    }
    jointMotionVerified = true;
  }

  return {
    label,
    bytes: actualBytes,
    estimatedBytes: summary.estimatedBytes,
    estimatePct: Number((((summary.estimatedBytes - actualBytes) / actualBytes) * 100).toFixed(2)),
    woodTriangles: decodedWoodTris,
    foliageTriangles: decodedFoliageTris,
    capsules: decodedCapsules,
    joints: decodedJoints,
    validatorErrors: errors,
    validatorWarnings: warnings,
    validatorInfos: infos,
    jointMotionVerified,
  };
}

let viteServer;
let staticServer;
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM_EXECUTABLE,
  headless: true,
  args: ['--no-sandbox', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});

try {
  let devUrl = process.env.BROWSER_URL;
  if (!devUrl) {
    viteServer = await createViteServer({
      configFile: resolve(root, 'vite.site.config.ts'),
      server: { host: '127.0.0.1', port: 0, hmr: false },
      logLevel: 'error',
    });
    await viteServer.listen();
    devUrl = `http://127.0.0.1:${viteServer.httpServer.address().port}`;
  }

  // 1. Dormant check + WebGPU status on Studio page at 1280x900 and 390x844
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1 });
  page.setDefaultTimeout(120_000);
  const requestedUrls = [];
  const consoleErrors = [];
  page.on('request', (req) => requestedUrls.push(req.url()));
  page.on('pageerror', (err) => consoleErrors.push(String(err)));
  await page.goto(devUrl + '/', { waitUntil: 'networkidle' });
  await page.waitForTimeout(800);

  const initialExportRequests = requestedUrls.filter((u) => /studio-export|export-worker/i.test(u));
  if (initialExportRequests.length > 0) {
    throw Error(`R4 violation: initial Studio load requested lazy export assets: ${initialExportRequests.join(', ')}`);
  }
  const initialDiag = await page.evaluate(() => window.telperionExportDiagnostics ?? null);
  if (initialDiag && (initialDiag.workersCreated !== 0 || initialDiag.workersActive !== 0)) {
    throw Error(`R4 violation: initial Studio load created worker: ${JSON.stringify(initialDiag)}`);
  }

  const webGpuStatus = await page.evaluate(async () => {
    const hasCard = document.querySelector('.gpu-help') !== null;
    const hasHeader = document.querySelector('.gd header') !== null;
    let adapterInfo = 'none';
    if ('gpu' in navigator && navigator.gpu) {
      try {
        const adapter = await navigator.gpu.requestAdapter();
        adapterInfo = adapter ? 'adapter-present' : 'no-adapter';
      } catch (e) {
        adapterInfo = `error:${e}`;
      }
    }
    return { hasCard, hasHeader, adapterInfo };
  });

  // 2. Exercise real browser ES module worker + lazy Wasm across all 8 combinations,
  //    detail levels, and representative shipped presets.
  const workerRun = await page.evaluate(async () => {
    const { presetById } = await import('/src/browser/presets.ts');
    const { wire } = await import('/src/browser/wire.ts');
    const { ExportWorkerClient } = await import('/apps/studio/export-client.ts');

    const client = new ExportWorkerClient();
    const cases = [];

    const runCase = async (label, family, options, checkResponsiveness = false) => {
      const wireJson = wire(family);
      let maxLagMs = 0;
      let ticks = 0;
      let lastTick = performance.now();
      let timer = null;
      if (checkResponsiveness) {
        timer = setInterval(() => {
          const now = performance.now();
          maxLagMs = Math.max(maxLagMs, now - lastTick);
          lastTick = now;
          ticks += 1;
        }, 25);
      }
      const stages = [];
      const prep = await client.prepare(cases.length + 1, wireJson, options, (s) => stages.push(s));
      const enc = await client.encode(cases.length + 1, prep.preparedId, (s) => stages.push(s));
      if (timer !== null) clearInterval(timer);

      // Base64 encode in chunks to pass safely back to Node for gltf-validator & Three.js
      const u8 = new Uint8Array(enc.buffer);
      let bin = '';
      const CHUNK = 0x8000;
      for (let i = 0; i < u8.length; i += CHUNK) {
        bin += String.fromCharCode(...u8.subarray(i, i + CHUNK));
      }
      const base64 = btoa(bin);
      return {
        label,
        options,
        summary: prep.summary,
        loadMs: prep.loadMs,
        prepareMs: prep.durationMs,
        encodeMs: enc.durationMs,
        stages,
        maxLagMs,
        ticks,
        base64,
      };
    };

    // Compact oak: all 8 combinations
    const compactOak = structuredClone(presetById('oregon-white-oak'));
    compactOak.age = 15;
    for (const skin of [false, true]) {
      for (const foliage of [false, true]) {
        for (const colliders of [false, true]) {
          const label = `oak15-skin_${skin}-foliage_${foliage}-col_${colliders}`;
          cases.push(
            await runCase(label, compactOak, {
              skin,
              foliage,
              colliders,
              woodDetail: 'full',
              foliageDetail: 'full',
            }),
          );
        }
      }
    }

    // Repeatability check on compact oak default studio settings
    const repeat = await runCase('oak15-repeat', compactOak, {
      skin: false,
      foliage: true,
      colliders: true,
      woodDetail: 'full',
      foliageDetail: 'full',
    });

    // Detail reduction check on reducible oak
    const redOak = structuredClone(compactOak);
    redOak.surface.radialSegments = 24;
    const redFull = await runCase('reducible-full', redOak, {
      skin: true,
      foliage: true,
      colliders: true,
      woodDetail: 'full',
      foliageDetail: 'full',
    });
    const redLight = await runCase('reducible-light', redOak, {
      skin: true,
      foliage: true,
      colliders: true,
      woodDetail: 'light',
      foliageDetail: 'light',
    });

    // Representative shipped presets at shipped ages
    for (const id of ['ordinary', 'oregon-white-oak', 'norway-spruce', 'date-palm', 'telperion']) {
      const fam = presetById(id);
      const isOak = id === 'oregon-white-oak';
      cases.push(
        await runCase(
          `shipped-${id}`,
          fam,
          {
            skin: isOak, // skinned on oak to verify shipped-age Three.js joint deformation
            foliage: true,
            colliders: true,
            woodDetail: 'full',
            foliageDetail: 'full',
          },
          id === 'norway-spruce' || id === 'telperion',
        ),
      );
    }

    // Collider inspection reuse check
    const oakWire = wire(presetById('oregon-white-oak'));
    const inspected = await client.inspectColliders(99, oakWire);

    const diagnostics = client.diagnostics();
    client.dispose();
    return {
      cases,
      repeatBase64: repeat.base64,
      redFull,
      redLight,
      inspected: {
        count: inspected.count,
        maxFitErrorM: inspected.maxFitErrorM,
        durationMs: inspected.durationMs,
      },
      diagnostics,
    };
  });

  // Verify repeatability
  const oakDefaultCase = workerRun.cases.find(
    (c) => c.label === 'oak15-skin_false-foliage_true-col_true',
  );
  const hashA = createHash('sha256').update(Buffer.from(oakDefaultCase.base64, 'base64')).digest('hex');
  const hashB = createHash('sha256').update(Buffer.from(workerRun.repeatBase64, 'base64')).digest('hex');
  if (hashA !== hashB) {
    throw Error(`R1 violation: repeated export bytes differed (${hashA} vs ${hashB})`);
  }

  // Verify detail reduction
  if (!(workerRun.redLight.summary.woodTriangles < workerRun.redFull.summary.woodTriangles)) {
    throw Error('R6 violation: light wood detail did not reduce wood triangles');
  }
  if (!(workerRun.redLight.summary.foliageInstances < workerRun.redFull.summary.foliageInstances)) {
    throw Error('R6 violation: light foliage detail did not reduce foliage instances');
  }
  if (workerRun.redLight.summary.capsuleCount !== workerRun.redFull.summary.capsuleCount) {
    throw Error('R6 violation: detail change altered scaffold capsule count');
  }

  // Validate every GLB with Khronos gltf-validator & Three.js GLTFLoader
  const results = [];
  for (const item of [...workerRun.cases, workerRun.redFull, workerRun.redLight]) {
    const bytes = new Uint8Array(Buffer.from(item.base64, 'base64'));
    const verified = await verifyGlb(item.label, bytes, item.options, item.summary);
    results.push({
      ...verified,
      loadMs: Number(item.loadMs.toFixed(1)),
      prepareMs: Number(item.prepareMs.toFixed(1)),
      encodeMs: Number(item.encodeMs.toFixed(1)),
      maxLagMs: Number(item.maxLagMs.toFixed(1)),
    });
  }

  // 3. Production dist-site smoke test (R16)
  const distSiteDir = resolve(root, 'dist-site');
  const siteFiles = await readdir(distSiteDir);
  const studioExportWasmAsset = siteFiles.find((f) => /^telperion-studio-export.*\.wasm$/.test(f));
  const exportWorkerAsset = siteFiles.find((f) => /^export-worker.*\.js$/.test(f));
  if (!studioExportWasmAsset || !exportWorkerAsset) {
    throw Error(`R16 violation: dist-site missing fingerprinted studio-export wasm (${studioExportWasmAsset}) or worker (${exportWorkerAsset})`);
  }

  staticServer = await serveStaticDir(distSiteDir);
  const prodPage = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  const prodRequests = [];
  prodPage.on('request', (req) => prodRequests.push(req.url()));
  await prodPage.goto(staticServer.url + '/', { waitUntil: 'networkidle' });
  await prodPage.waitForTimeout(500);
  const prodInitialExport = prodRequests.filter((u) => /studio-export|export-worker/i.test(u));
  if (prodInitialExport.length > 0) {
    throw Error(`R16/R4 violation: production dist-site loaded export assets eagerly: ${prodInitialExport.join(', ')}`);
  }
  // Smoke-test the production fingerprinted worker directly
  const prodWorkerGlbBytes = await prodPage.evaluate(async (workerFile) => {
    const w = new Worker('/' + workerFile, { type: 'module' });
    const familyWire = JSON.stringify({ age: 5, skeleton: { seed: 42 } });
    return await new Promise((resolveDone, rejectDone) => {
      w.onerror = (e) => rejectDone(new Error(e.message || 'prod worker error'));
      w.onmessage = (e) => {
        const m = e.data;
        if (m.type === 'error') rejectDone(new Error(m.message));
        if (m.type === 'prepared') {
          w.postMessage({ type: 'encode', requestId: 2, revision: 1, preparedId: m.preparedId });
        }
        if (m.type === 'encoded') {
          w.terminate();
          resolveDone(m.byteLength);
        }
      };
      w.postMessage({
        type: 'prepare',
        requestId: 1,
        revision: 1,
        wire: familyWire,
        options: { skin: false, foliage: true, colliders: true, woodDetail: 'full', foliageDetail: 'full' },
      });
    });
  }, exportWorkerAsset);
  if (!(prodWorkerGlbBytes > 1000)) {
    throw Error(`R16 violation: production worker produced invalid GLB size ${prodWorkerGlbBytes}`);
  }

  // 4. Studio UI layout, accessibility, real worker toggle/download, and screenshots
  //    at desktop (1280x900) and phone (390x844). Uses a lightweight mock Stage ONLY
  //    when headless Chromium lacks a WebGPU adapter so the real GrowerDev UI, CSS,
  //    export-worker.ts, and telperion-studio-export.wasm are exercised end-to-end.
  const MOCK_STAGE_ESM = `
export async function createStage(canvas, options) {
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
    setScene(next) { scene = { ...next }; },
    setContacts() {},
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
    orbit() { return null; },
    look() {},
    frameIfWaiting() {},
    waiting() { return false; },
    frameNext() {},
    setFree() {},
    capture() { return Promise.reject(new Error('capture-unavailable')); },
    stats() { return { drawCalls: 4, triangles: 12000, woodCounted: false, instances: 28400 }; },
    timing() { return Promise.resolve({}); },
    dispose() {},
  };
}
`;

  const uiChecks = {};
  for (const vp of [
    { name: 'desktop', width: 1280, height: 900 },
    { name: 'mobile', width: 390, height: 844 },
  ]) {
    const uiPage = await browser.newPage({
      viewport: { width: vp.width, height: vp.height },
      deviceScaleFactor: 1,
      acceptDownloads: true,
    });
    uiPage.setDefaultTimeout(60_000);
    const uiErrors = [];
    uiPage.on('pageerror', (err) => uiErrors.push(String(err)));
    const usedMockStage = webGpuStatus.adapterInfo !== 'adapter-present';
    if (usedMockStage) {
      await uiPage.route('**/packages/render/rust-stage.ts*', (route) =>
        route.fulfill({ contentType: 'application/javascript; charset=utf-8', body: MOCK_STAGE_ESM }),
      );
    }
    await uiPage.goto(devUrl + '/', { waitUntil: 'networkidle' });
    if (uiErrors.length > 0) {
      throw Error(`${vp.name}: Studio startup failed: ${uiErrors.join('; ')}`);
    }
    // On a phone a control stands in a sheet; this opens the sheet that holds it.
    const reach = async (sheet, selector) => {
      if (vp.name === 'mobile' && !(await uiPage.isVisible(selector))) {
        await uiPage.click(sheet === 'Menu' ? 'button[aria-label="Menu"]' : `.phone-buttons button:has-text("${sheet}")`);
      }
      await uiPage.waitForSelector(`${selector}:not([disabled])`);
      await uiPage.evaluate(() => Promise.all((document.querySelector('.sheet')?.getAnimations() ?? []).map((a) => a.finished)));
    };
    await uiPage.waitForSelector(vp.name === 'mobile' ? '.phone-bar' : '.dock');

    // Verify dormant before clicking either control
    const beforeDiag = await uiPage.evaluate(() => window.telperionExportDiagnostics);
    if (beforeDiag?.workersCreated !== 0) {
      throw Error(`${vp.name}: worker created before user interaction`);
    }

    // Check stage layout: no horizontal overflow, header buttons & canvas pills do not overlap
    const measure = () => uiPage.evaluate(() => {
      const overflowX = document.documentElement.scrollWidth > window.innerWidth;
      const rect = (sel) => {
        const el = document.querySelector(sel);
        if (!el) return null;
        const r = el.getBoundingClientRect();
        return { x: r.x, y: r.y, right: r.right, bottom: r.bottom, width: r.width, height: r.height };
      };
      const overlaps = (a, b) =>
        Boolean(a && b && a.x < b.right && a.right > b.x && a.y < b.bottom && a.bottom > b.y);
      const header = rect('.gd header, .phone-top');
      const exportBtn = rect('button.export-open');
      const twoTreesBtn = rect('button.pair-open');
      const navOverflow = Boolean(
        header &&
          Array.from(document.querySelectorAll('.gd header nav > *')).some(
            (el) => el.getBoundingClientRect().right > header.right - 2,
          ),
      );
      const pokeModes = rect('.poke-modes');
      const collidersBtn = rect('button.colliders-pill');
      const dock = rect('.dock, .phone-bar');
      return {
        overflowX,
        navOverflow,
        header,
        exportBtn,
        twoTreesBtn,
        pokeModes,
        collidersBtn,
        dock,
        exportOverlapsTwoTrees: overlaps(exportBtn, twoTreesBtn),
        collidersOverlapsPoke: overlaps(collidersBtn, pokeModes),
        collidersOverlapsDock: overlaps(collidersBtn, dock),
        exportInsideViewport: Boolean(exportBtn && exportBtn.right <= window.innerWidth && exportBtn.x >= 0),
        collidersInsideViewport: Boolean(collidersBtn && collidersBtn.right <= window.innerWidth && collidersBtn.x >= 0),
      };
    });
    await reach('Menu', 'button.export-open');
    const menuLayout = await measure();
    await reach('View', 'button.colliders-pill');
    const viewLayout = await measure();
    const stageLayout = {
      ...viewLayout,
      overflowX: menuLayout.overflowX || viewLayout.overflowX,
      exportBtn: menuLayout.exportBtn,
      twoTreesBtn: menuLayout.twoTreesBtn,
      exportOverlapsTwoTrees: menuLayout.exportOverlapsTwoTrees,
      exportInsideViewport: menuLayout.exportInsideViewport,
    };
    if (stageLayout.overflowX) throw Error(`${vp.name}: horizontal overflow on stage`);
    if (stageLayout.navOverflow) {
      throw Error(`${vp.name}: header nav item overflows header card (${JSON.stringify(stageLayout.header)} vs ${JSON.stringify({ twoTreesBtn: stageLayout.twoTreesBtn, exportBtn: stageLayout.exportBtn })})`);
    }
    if (stageLayout.exportOverlapsTwoTrees) throw Error(`${vp.name}: Export .glb overlaps Two Trees`);
    if (stageLayout.collidersOverlapsPoke) throw Error(`${vp.name}: Colliders overlaps Orbit/Push pill`);
    if (stageLayout.collidersOverlapsDock) throw Error(`${vp.name}: Colliders overlaps Dock`);
    if (!stageLayout.exportInsideViewport) throw Error(`${vp.name}: Export .glb clipped outside viewport`);
    if (!stageLayout.collidersInsideViewport) {
      throw Error(`${vp.name}: Colliders clipped outside viewport (${JSON.stringify({ pokeModes: stageLayout.pokeModes, collidersBtn: stageLayout.collidersBtn })})`);
    }

    // On mobile, verify Push branches hint (initial + reframe) stays strictly below the header
    if (vp.name === 'mobile') {
      await reach('Motion', '.poke-modes button:nth-of-type(2)');
      await uiPage.click('.poke-modes button:nth-of-type(2)');
      await uiPage.waitForSelector('.poke-hint');
      const checkPokeHint = async (expectedLabel) => {
        const check = await uiPage.evaluate(() => {
          const header = document.querySelector('.phone-top')?.getBoundingClientRect();
          const hint = document.querySelector('.poke-hint')?.getBoundingClientRect();
          const text = document.querySelector('.poke-hint')?.textContent ?? '';
          return {
            headerBottom: header?.bottom ?? 0,
            hintTop: hint?.top ?? 0,
            hintRight: hint?.right ?? 0,
            hintLeft: hint?.left ?? 0,
            viewportWidth: window.innerWidth,
            text,
          };
        });
        if (!check.text.includes(expectedLabel)) {
          throw Error(`mobile: expected poke hint "${expectedLabel}", got "${check.text}"`);
        }
        if (check.hintTop < check.headerBottom) {
          throw Error(`mobile: poke hint "${expectedLabel}" overlaps header (${JSON.stringify(check)})`);
        }
        if (check.hintLeft < 0 || check.hintRight > check.viewportWidth) {
          throw Error(`mobile: poke hint "${expectedLabel}" overflows viewport (${JSON.stringify(check)})`);
        }
      };
      await checkPokeHint('Drag across a branch');
      if (usedMockStage) {
        await uiPage.evaluate(() => window.__mockPokeStarted?.(true));
        await uiPage.waitForFunction(
          () => document.querySelector('.poke-hint')?.textContent?.includes('Reframe'),
        );
        await checkPokeHint('Reframe the tree');
      }
      await reach('Motion', '.poke-modes button:nth-of-type(1)');
      await uiPage.click('.poke-modes button:nth-of-type(1)');
    }

    // Toggle Colliders ON -> wait for real Wasm fit readout
    await reach('View', 'button.colliders-pill');
    await uiPage.click('button.colliders-pill');
    await uiPage.waitForSelector('.colliders-readout .colliders-label');
    const readoutText = await uiPage.locator('.colliders-readout').innerText();
    await uiPage.screenshot({ path: join(outDir, `${vp.name}-colliders.png`) });

    // Open Export .glb dialog -> wait for real Wasm preparation summary
    await reach('Menu', 'button.export-open');
    await uiPage.click('button.export-open');
    await uiPage.waitForSelector('dialog.export-dialog[open]');
    await uiPage.waitForSelector('.export-summary');
    const dialogLayout = await uiPage.evaluate(() => {
      const dlg = document.querySelector('dialog.export-dialog');
      const rect = dlg.getBoundingClientRect();
      const body = document.querySelector('.export-body');
      const dlBtn = document.querySelector('.export-foot button.accent');
      const closeBtn = document.querySelector('button.export-close');
      const fnInput = document.querySelector('#export-filename');
      return {
        dialogRect: { x: rect.x, y: rect.y, width: rect.width, height: rect.height },
        overflowX: dlg.scrollWidth > dlg.clientWidth + 1,
        bodyOverflowX: body ? body.scrollWidth > body.clientWidth + 1 : false,
        dlBtnHeight: dlBtn ? dlBtn.getBoundingClientRect().height : 0,
        closeBtnHeight: closeBtn ? closeBtn.getBoundingClientRect().height : 0,
        fnFontSize: fnInput ? parseFloat(getComputedStyle(fnInput).fontSize) : 0,
        summaryText: document.querySelector('.export-summary')?.textContent ?? '',
      };
    });
    if (dialogLayout.overflowX || dialogLayout.bodyOverflowX) {
      throw Error(`${vp.name}: Export dialog horizontal overflow: ${JSON.stringify(dialogLayout)}`);
    }
    if (vp.name === 'mobile') {
      if (dialogLayout.dlBtnHeight < 44 || dialogLayout.closeBtnHeight < 44) {
        throw Error(`mobile: touch targets below 44px: ${JSON.stringify(dialogLayout)}`);
      }
      if (dialogLayout.fnFontSize < 16) {
        throw Error(`mobile: filename font size ${dialogLayout.fnFontSize}px < 16px`);
      }
    }
    await uiPage.screenshot({ path: join(outDir, `${vp.name}-export-dialog.png`) });

    // Trigger real browser Download .glb event on desktop and validate downloaded file
    let downloadedName = null;
    let downloadedSize = 0;
    if (vp.name === 'desktop') {
      const [download] = await Promise.all([
        uiPage.waitForEvent('download'),
        uiPage.click('.export-foot button.accent'),
      ]);
      downloadedName = download.suggestedFilename();
      const dlPath = join(outDir, downloadedName);
      await download.saveAs(dlPath);
      const dlBytes = new Uint8Array(await readFile(dlPath));
      downloadedSize = dlBytes.byteLength;
      const dlReport = await validator.validateBytes(dlBytes, { maxIssues: 50 });
      if (dlReport.issues.numErrors !== 0 || dlReport.issues.numWarnings !== 0) {
        throw Error(`Browser-downloaded ${downloadedName} failed gltf-validator`);
      }
      await uiPage.waitForSelector('.export-complete');
      await uiPage.screenshot({ path: join(outDir, `${vp.name}-export-complete.png`) });
    }

    // Escape closes dialog and restores focus to Export .glb button
    await uiPage.keyboard.press('Escape');
    await uiPage.waitForSelector('dialog.export-dialog[open]', { state: 'detached' });
    const restoredFocus = await uiPage.evaluate(() =>
      document.activeElement?.classList.contains('export-open') ?? false,
    );
    if (!restoredFocus) {
      throw Error(`${vp.name}: Escape did not restore focus to Export .glb button`);
    }

    // Turn Colliders OFF -> releases overlay resources
    await reach('View', 'button.colliders-pill');
    await uiPage.click('button.colliders-pill');
    const afterOff = await uiPage.evaluate(() => ({
      pressed: document.querySelector('button.colliders-pill')?.getAttribute('aria-pressed'),
      hasReadout: document.querySelector('.colliders-readout') !== null,
      mockLast: window.__mockStageColliders?.at(-1),
    }));
    if (
      afterOff.pressed !== 'false' ||
      afterOff.hasReadout ||
      (usedMockStage && afterOff.mockLast !== null)
    ) {
      throw Error(`${vp.name}: turning Colliders off did not clear overlay: ${JSON.stringify(afterOff)}`);
    }

    uiChecks[vp.name] = {
      uiErrors,
      stageLayout,
      readoutText,
      dialogLayout,
      downloadedName,
      downloadedSize,
      restoredFocus,
    };
    if (uiErrors.length > 0) {
      throw Error(`${vp.name}: console page errors: ${uiErrors.join('; ')}`);
    }
    await uiPage.close();
  }

  // Record raw + Brotli sizes for site-only Wasm modules
  const studioWasmBuf = await readFile(join(root, 'apps/studio/telperion-studio-export.wasm'));
  const renderWasmBuf = await readFile(join(root, 'packages/render/telperion-render.wasm'));
  const sizes = {
    studioExportWasmBytes: studioWasmBuf.byteLength,
    studioExportWasmBrotliBytes: brotliCompressSync(studioWasmBuf).byteLength,
    renderWasmBytes: renderWasmBuf.byteLength,
    renderWasmBrotliBytes: brotliCompressSync(renderWasmBuf).byteLength,
    distSiteWasmAsset: studioExportWasmAsset,
    distSiteWorkerAsset: exportWorkerAsset,
    prodSmokeGlbBytes: prodWorkerGlbBytes,
  };

  const summaryReport = {
    webGpuStatus,
    consoleErrors,
    repeatSha256: hashA,
    inspectedOak: workerRun.inspected,
    sizes,
    uiChecks,
    cases: results,
  };
  await writeFile(join(outDir, 'verify.json'), JSON.stringify(summaryReport, null, 2));

  console.log('\nStudio GLB Export & Colliders Verification PASSED:');
  console.log(`  WebGPU headless status: ${JSON.stringify(webGpuStatus)}`);
  console.log(`  Lazy studio-export.wasm: ${sizes.studioExportWasmBytes.toLocaleString()} B raw, ${sizes.studioExportWasmBrotliBytes.toLocaleString()} B brotli`);
  console.log(`  Renderer wasm:           ${sizes.renderWasmBytes.toLocaleString()} B raw, ${sizes.renderWasmBrotliBytes.toLocaleString()} B brotli`);
  console.log(`  Prod dist-site worker:   ${sizes.distSiteWorkerAsset} -> ${prodWorkerGlbBytes.toLocaleString()} B GLB`);
  console.log(`  Oak collider inspection: ${workerRun.inspected.count} capsules, max error ${(workerRun.inspected.maxFitErrorM * 100).toFixed(2)} cm (${workerRun.inspected.durationMs.toFixed(1)} ms)`);
  console.log(`  Validated ${results.length} browser GLBs (0 validator errors, 0 warnings, all Three.js GLTFLoader + joint motion checks passed):`);
  for (const r of results) {
    console.log(
      `    - ${r.label}: ${r.bytes.toLocaleString()} B (est ${r.estimatePct >= 0 ? '+' : ''}${r.estimatePct}%), wood=${r.woodTriangles}, foliage=${r.foliageTriangles}, caps=${r.capsules}, joints=${r.joints}, prep=${r.prepareMs}ms, enc=${r.encodeMs}ms, infos=${r.validatorInfos}${r.maxLagMs > 0 ? `, mainThreadMaxLag=${r.maxLagMs}ms` : ''}`,
    );
  }
} finally {
  await browser.close();
  await viteServer?.close();
  staticServer?.server?.close();
}
