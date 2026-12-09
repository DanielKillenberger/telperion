import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { budgets, check, declaredGrowth, findBase } from './artifact-budgets.mjs';

/* The two size limits (docs/principles.md), on recorded sizes: the owner's
 * ceilings, and the per-PR growth share over the base, read through an
 * injected reader so nothing here touches the network. */
const b = await budgets();
// The rows fn-170's replays were written against, frozen at 240f66578 when
// fn-366 (14 Nov 2026) lowered telperion.wasm's ceiling below fn-170's
// 1,410,330-byte module: those two tests hold the growth rule on fn-170's
// sizes, which the live ceiling no longer admits.
const frozen = JSON.parse(readFileSync(new URL('artifact-budgets.fn170-frozen.json', import.meta.url), 'utf8'));
const recorded = Object.fromEntries(b.artifacts.map(a => [a.path, a.baselineBytes]));
const frozenRecorded = Object.fromEntries(frozen.artifacts.map(a => [a.path, a.baselineBytes]));
const FIELD = 'dist/telperion-render.wasm';
const MAIN = 'dist/telperion.wasm';
// fn-150's first slim build: 355,100 to 526,965 bytes (its FRICTION.md),
// replayed against the frozen fn-170 manifest after the render module left npm.
const fn150 = { base: { ...frozenRecorded, [FIELD]: 355_100 }, head: { ...frozenRecorded, [FIELD]: 526_965 } };
// fn-170's fork rule: master 1,395,510 and 358,698 bytes to its CI build,
// whose main module was 1,410,330 bytes (+1.1 percent).
const fn170 = { base: { ...frozenRecorded, [MAIN]: 1_395_510 }, head: { ...frozenRecorded, [MAIN]: 1_410_330 } };
const on = (/** @type {Record<string, number>} */ sizes) => ({ label: 'abcd1234', sizes });

describe('artifact ceilings', () => {
  it('fail an artifact over its ceiling, naming the ceiling and its reason', () => {
    const main = b.artifacts.find(a => a.path === MAIN);
    expect(check(b, recorded)).toEqual([]);
    expect(check(b, { ...recorded, [MAIN]: main.ceilingBytes + 1 })).toEqual([
      `${MAIN}: ${main.ceilingBytes + 1} bytes, over its ceiling ${main.ceilingBytes} (${main.reason}); crossing a ceiling is an owner decision`,
    ]);
  });

  it('fail an artifact the recipe did not build', () => {
    const { 'dist/field.js': _, ...missing } = recorded;
    expect(check(b, missing)).toEqual([expect.stringMatching(/^dist\/field\.js: not built/)]);
  });
});

describe('growth per PR', () => {
  it('fails fn-150s rejected slim build, naming the base and the growth', () => {
    const fails = check(frozen, fn150.head, { base: on(fn150.base) });
    expect(fails).toContain(
      `${FIELD}: 526965 bytes, +48.4% over 355100 on the base abcd1234, above the 5% growth share per PR; name telperion-render.wasm in the PR's Decisions section, or shrink the artifact`,
    );
  });

  it('passes fn-170s fork rule under the budget file as it stands', () => {
    expect(check(frozen, fn170.head, { base: on(fn170.base) })).toEqual([]);
  });

  it('passes exactly the share and fails one byte more', () => {
    const base = on({ ...recorded, 'dist/field.js': 2_720 });
    expect(check(b, { ...recorded, 'dist/field.js': 2_856 }, { base })).toEqual([]);
    expect(check(b, { ...recorded, 'dist/field.js': 2_857 }, { base })).toHaveLength(1);
  });

  it('passes a growth the Decisions section names, and only that one', () => {
    const grown = { ...frozenRecorded, [FIELD]: 380_000, [MAIN]: 1_500_000 };
    const body = [
      '## Change', 'telperion.wasm is not declared here.',
      '## Decisions', '- D1: the leaf plan grows `dist/telperion-render.wasm` by 5 percent.',
      '## Open', '- telperion.wasm grows too.',
    ].join('\r\n');
    const declared = declaredGrowth(frozen, body);
    expect([...declared]).toEqual([FIELD]);
    const base = on({ ...frozenRecorded, [FIELD]: 355_100, [MAIN]: 1_400_000 });
    expect(check(frozen, grown, { base, declared })).toEqual([expect.stringMatching(/^dist\/telperion\.wasm: 1500000 bytes, \+7\.1%/)]);
    expect(declaredGrowth(frozen, '## Decisions\n- telperion-render.wasm and telperion.json')).toEqual(new Set(['dist/telperion-render.wasm']));
  });
});

describe('the base', () => {
  const run = (/** @type {number} */ id) => ({ id, sha: String(id).padStart(40, '0'), url: `run/${id}` });
  // Newest first, two to a page: runs 5 and 4, then 3 and 2, then 1.
  const pages = [[run(5), run(4)], [run(3), run(2)], [run(1)]];
  /** A reader over recorded runs: which are ancestors, which still hold a package. */
  const reader = (/** @type {Set<number>} */ ancestors, /** @type {Record<number, Record<string, number>>} */ packages) => ({
    runs: async (/** @type {number} */ page) => pages[page - 1] ?? [],
    isAncestor: async (/** @type {string} */ sha) => ancestors.has(Number(sha)),
    packageSizes: async (/** @type {number} */ id) => packages[id] ?? null,
  });

  it('is the newest green master ancestor with its package, past the first page', async () => {
    const base = await findBase(reader(new Set([3, 2, 1]), { 3: fn170.base, 2: fn150.base, 5: fn150.base }), 'head', []);
    expect(base).toEqual({ label: `${'0'.repeat(8)} (run/3)`, sizes: fn170.base });
  });

  it('is absent when the newest ancestor package expired or no run is an ancestor', async () => {
    expect(await findBase(reader(new Set([2, 1]), { 1: fn170.base, 5: fn150.base }), 'head', [])).toBeNull();
    expect(await findBase(reader(new Set(), { 5: fn150.base }), 'head', [])).toBeNull();
  });
});
