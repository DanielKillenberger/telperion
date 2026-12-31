// Offline checks only. Run from the repository root, with full local history.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { paths, SUITES } from '../../../scripts/ci-key.mjs';

const git = (...args) => execFileSync('git', args, {
  encoding: 'utf8', env: { ...process.env, GIT_NO_LAZY_FETCH: '1' },
}).trim();
const at = '13123f5bb636b9d3bfc005f754c659bf4551dbe9';
const read = path => git('show', at + ':' + path);
assert.equal(readFileSync('scripts/ci-key.mjs', 'utf8').trim(), read('scripts/ci-key.mjs'));
const pairs = readFileSync(new URL('pairs.txt', import.meta.url), 'utf8').trim().split('\n');
const history = git('log', '-11', '--first-parent', '--grep=(#[0-9]', '--format=%s %P %H', at)
  .split('\n').reverse().map(line => line.replace(/^.*\(#(\d+)\) /, '$1 '));
assert.deepEqual(pairs, history);

const all = 'rust-core,rust-render,rust-wasm,rust-tune,node,modules,three,bindings,package';
const expected = {
  620: '', 619: all, 627: 'node,bindings', 628: 'node', 623: all, 629: 'node,package',
  615: all, 632: 'node,package', 630: 'rust-render,rust-tune,node,modules,bindings',
  631: all, 633: 'package',
};
const cases = [];
for (const row of pairs) {
  const [id, base, head] = row.split(' ');
  const files = git('diff', '--no-renames', '--name-only', base, head).split('\n');
  // #620 changes only ignored paths. Every other pair has a non-doc input.
  const tests = files.some(f => !/^(\.flow|docs)\//.test(f) && !f.endsWith('.md'));
  assert.equal(tests, id !== '620');
  const examples = files.some(f => ['README.md', 'docs/imports.md', 'docs/sight.md',
    '.github/workflows/examples.yml'].includes(f));
  assert.equal(examples, id === '619');
  const changed = Object.keys(SUITES).filter(s => paths(s).some(p =>
    files.some(f => f === p || f.startsWith(p + '/'))));
  assert.equal(changed.join(','), expected[id]);
  if (id === '620' || id === '633') continue;
  // Route using the post-change rules. Only #619 itself changes the key script.
  assert.equal(git('diff', '--name-only', head, at, '--', 'scripts/ci-key.mjs',
    '.github/workflows/tests.yml', '.github/workflows/examples.yml'), '');
  for (const rev of [base, head]) {
    assert.equal(git('ls-tree', rev, '.cargo'), '');
    assert.equal(git('rev-parse', rev + ':Cargo.toml'), git('rev-parse', at + ':Cargo.toml'));
  }
  cases.push({ id, head, changed });
}
assert.equal(git('rev-parse', at + ':.cargo/config.toml'), '92ea9ae328955ea633c36351de09c2e534fb03ef');
assert.equal(cases.length, 9);
console.log('Verified first parents, path intersections and overlay preconditions:', cases.map(c => c.id).join(','));

const report = read('.flow/evidence/a-rust-edit-reaches-its-test-sooner-and-uses-less-cpu/RESULT.md');
const trials = report.split('\n').filter(s => /^\| [123], /.test(s))
  .map(s => s.split('|').slice(2, 6).map(Number));
assert.equal(trials.length, 3);
const names = ['mesh::rigged_tests::growth_transition_tracks_survivors_without_changing_summer',
  'params::tests::age_round_trips_and_refuses_invalid_values'];
for (const name of names) assert.ok(report.includes(name));
assert.ok(report.includes('passed both, filtered 1,513 and ignored none'));
function valid(t) {
  return t.exit === 0 && t.filtered === 1513 && t.ignored === 0 &&
    t.names.length === 2 && names.every(n => t.names.includes(n) && t.result[n] === 'pass') &&
    [t.wall, t.cpu].every(x => Number.isFinite(x) && x > 0);
}
function sample(row, arm) {
  // Transcribe the common outcomes in the retained summary, not individual logs.
  return { exit: 0, filtered: 1513, ignored: 0, names, result: Object.fromEntries(names.map(n => [n, 'pass'])),
    wall: row[arm], cpu: row[arm + 2] };
}
const arms = [0, 1].map(i => trials.map(row => sample(row, i)));
assert.ok(arms.flat().every(valid));
for (const metric of ['wall', 'cpu']) {
  const [a, b] = arms.map(ts => ts.map(t => t[metric]).sort((x, y) => x - y));
  assert.ok(b[2] < a[0]);
  console.log(metric, a[1], '->', b[1], 'ratio', (a[1] / b[1]).toFixed(3));
}
const good = arms[1][0];
assert.ok(!valid({ ...good, names: names.slice(0, 1) }));
assert.ok(!valid({ ...good, result: { ...good.result, [names[1]]: 'wrong' } }));
assert.ok(report.includes('returned\n101'));
assert.ok(!valid({ ...good, exit: 101, result: { ...good.result, [names[1]]: 'fail' } }));

const log = read('.flow/specs/open/telperion-1-0.md');
assert.ok(log.includes('1040.941/1020 s versus 757.271'));
assert.ok(log.includes('Same 775 test names'));
function aggregate(count, cpu) {
  return count === 775 && Number.isFinite(cpu) && cpu > 0 && cpu <= 1020;
}
assert.ok(aggregate(775, 757.271));
assert.ok(!aggregate(775, 1040.941));
assert.ok(!aggregate(774, 757.271));

// In a replay the verifier supplies the ordered test names for that revision.
// Synthetic names let this offline check exercise missing and duplicated rows.
const manifest = Array.from({ length: 775 }, (_, i) => 'test-' + i);
function gate({ count, cpu, measurements }) {
  return aggregate(count, cpu) && Array.isArray(measurements) && measurements.length === count &&
    manifest.every((name, i) => {
      const m = measurements[i];
      return m?.name === name && Number.isSafeInteger(m.rssKiB) && m.rssKiB > 0 &&
        m.rssKiB <= 1048576 && Number.isFinite(m.seconds) && m.seconds > 0 && m.seconds <= 120;
    });
}

// Synthetic contract checks only. Tokens stand for independently verified evidence.
const contracts = cases.map(({ id, head, changed }) => ({
  id, head, checks: ['focused', 'outputs', 'Tests', 'QA', ...changed,
    ...(['619', '627'].includes(id) ? ['live'] : []),
    ...(id === '619' ? ['Examples'] : []),
    ...(['623', '615', '630', '631'].includes(id) ? ['guards'] : []),
    ...(changed.includes('rust-render') ? ['gate'] : [])],
}));
function complete(batch) {
  return batch.length === contracts.length && contracts.every(({ id, head, checks }, i) => {
    const r = batch[i];
    return r.id === id && r.head === head && checks.every(k => r.passed[k] === head)
      && (!checks.includes('gate') || gate(r));
  });
}
const mock = () => contracts.map(({ id, head, checks }) => ({
  id, head, passed: Object.fromEntries(checks.map(k => [k, head])), count: 775, cpu: 900,
  measurements: checks.includes('gate') ? manifest.map(name => ({ name, rssKiB: 100000, seconds: 1 })) : [],
}));
assert.ok(complete(mock()));
assert.ok(!complete(mock().slice(1)));
const duplicate = mock();
duplicate[1] = duplicate[0];
assert.ok(!complete(duplicate));
for (const [i, c] of contracts.entries()) {
  for (const k of c.checks) {
    const rows = mock();
    delete rows[i].passed[k];
    assert.ok(!complete(rows));
    rows[i].passed[k] = 'stale';
    assert.ok(!complete(rows));
  }
}
const over = mock();
over.at(-1).cpu = 1040.941;
assert.ok(!complete(over));
console.log('Rejected missing/wrong tests, exit 101, incomplete/duplicate cases, missing/stale proofs and overrun.');
console.log('No batch executed or timed.');

// Test the denominator with invented timestamps only. Never time historical
// cases by summing overlapping children or by dropping time spent on failures.
function score(batch, start, end) {
  return complete(batch) && Number.isFinite(end - start) && end > start
    ? 3600 * contracts.length / (end - start) : null;
}
assert.equal(score(mock(), 100, 3700), 9);
assert.equal(score(mock(), 100, 7300), 4.5);
assert.equal(score(over, 100, 3700), null);
assert.equal(score(duplicate, 100, 3700), null);
assert.equal(score(mock(), 100, 100), null);
console.log('Synthetic elapsed-time and no-credit controls passed.');

const gateCases = contracts.filter(c => c.checks.includes('gate')).map(c => c.id);
assert.deepEqual(gateCases, ['619', '623', '615', '630', '631']);
const glide = read('.flow/evidence/the-drawing-tests-grow-each-bare-birch-once/RESULT.md');
const peaks = glide.split('\n').filter(line => line.startsWith('| Glide '))
  .flatMap(line => line.split('|')[4].split(',').map(Number));
assert.deepEqual(peaks, [1595492, 1617416, 1599260, 1529000, 1575396, 1603228]);
for (const id of gateCases) {
  const batch = mock();
  const row = batch.find(r => r.id === id);
  const data = row.measurements;
  const boundary = { name: manifest.at(-1), rssKiB: 1048576, seconds: 120 };
  data[774] = boundary;
  row.cpu = 1020;
  assert.equal(score(batch, 100, 3700), 9);
  for (const invalid of [
    ...[1048577, ...peaks, undefined, null, NaN, Infinity, -1, 0, 1.5, '1'].map(rssKiB => ({ rssKiB })),
    ...[120.001, undefined, null, NaN, Infinity, -1, 0, '1'].map(seconds => ({ seconds })),
    { name: manifest[0] },
  ]) {
    data[774] = { ...boundary, ...invalid };
    assert.equal(score(batch, 100, 3700), null);
  }
  delete data[774];
  assert.equal(score(batch, 100, 3700), null);
  data.pop();
  assert.equal(score(batch, 100, 3700), null);
  delete row.measurements;
  assert.equal(score(batch, 100, 3700), null);
}
console.log('All five gate cases accepted exact limits and rejected all six glide peaks, invalid and absent data.');

// Release-only cardinality control. Case indices stand for the seven fixed
// species/age entries. No timings or measurements are synthesized.
const readings = ['webgl', 'webgpu'].flatMap(backend =>
  Array.from({ length: 70 }, (_, i) => [backend, Math.floor(i / 10), i % 10].join('/')));
function coverage(keys) {
  return keys.length === readings.length && readings.every(k => keys.includes(k));
}
assert.ok(coverage(readings));
assert.ok(!coverage(readings.slice(0, 70)));
assert.ok(!coverage([...readings.slice(1), readings[1]]));
console.log('Synthetic missing backend and duplicate seed rejected.');
