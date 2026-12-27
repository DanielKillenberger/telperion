import { spawn, spawnSync } from 'node:child_process';
import { chmodSync, closeSync, cpSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, rmSync, writeFileSync, realpathSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { SUITES } from './ci-key.mjs';

/* The gate's skip (fn-322 R1, R2): the real gate.py and ci-key.mjs in a small
 * git repository holding every key input, with nextest, npm and cargo replaced
 * by a script that logs what the gate asked it to run. */
const scripts = dirname(fileURLToPath(import.meta.url));
const SHARED = ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.config/nextest.toml'];
const FAKE = `#!/bin/sh
root="$(git rev-parse --show-toplevel)"
# Ends the gate above this call and no other process: only an ancestor that is
# Python running scripts/gate.py in the repository this fake lies in. A computed parent is not
# enough: once the gate is gone, a part it left behind belongs to the desktop's
# own service manager, and a signal to that ends the whole session.
stop_gate() {
  own="$(cd "$(dirname "$0")/.." && pwd -P)" && [ -f "$own/scripts/gate.py" ] || exit 97
  pid="$PPID"
  while [ "\${pid:-0}" -gt 1 ]; do
    args="$(ps -o args= -p "$pid")" program="\${args%% *}"
    case "\${program##*/}:\${args#* } " in
      [Pp]ython:"scripts/gate.py "*|[Pp]ython[0-9]*:"scripts/gate.py "*)
        # A Mac has no /proc.
        cwd="$(readlink "/proc/$pid/cwd" || lsof -a -p "$pid" -d cwd -Fn | sed -n 's/^n//p')"
        [ "$cwd" = "$own" ] && { kill -TERM "$pid"; sleep 5; exit 1; } ;;
    esac
    pid="$(ps -o ppid= -p "$pid" | tr -d ' ')"
  done
  echo 'no gate of this repository above this call: nothing is signalled' >&2
  exit 97
}
if [ "$1" = nextest ] && [ "$2" = --version ]; then echo "cargo-nextest 0.9.145"; exit 0; fi
if [ "$1" = nextest ] && [ "$2" = list ]; then
  resolved_target="$CARGO_BUILD_TARGET"
  if [ -z "$resolved_target" ] && [ -f "$root/.cargo/config.toml" ]; then
    resolved_target="$(sed -n 's/^[[:space:]]*target[[:space:]]*=[[:space:]]*"\\([^"]*\\)".*/\\1/p' "$root/.cargo/config.toml" | head -n 1)"
  fi
  if [ -n "$resolved_target" ]; then
    targets_json="[{\\"platform\\":{\\"triple\\":\\"$resolved_target\\"}}]"
  else
    targets_json='[]'
  fi
  printf '{"rust-build-meta":{"platforms":{"host":{"platform":{"triple":"x86_64-unknown-linux-gnu"}},"targets":%s}},"rust-suites":{' "$targets_json"
  sep=''
  for p in telperion-core telperion-materials telperion-render telperion-wasm telperion-export telperion-studio-export telperion-ffi telperion-tune $EXTRA_PACKAGE; do
    printf '%s"%s":{"binary-name":"%s","binary-id":"%s","package-name":"%s","testcases":{"one":{"ignored":false},"two":{"ignored":false}}}' "$sep" "$p" "$p" "$p" "$p"
    sep=','
  done
  printf '}}'
  exit 0
fi
if [ "$1" = nextest ] && [ "$2" = store ]; then echo "  abc123  2026-11-01  1s  1 KB  1 failed  *latest"; exit 0; fi
echo "$(basename "$0") $*" >> "$root/calls.log"
if [ "$1" = nextest ] && [ "$2" = run ]; then
  mkdir -p "$root/target/nextest/gate"
  junit=junit.xml seconds="$SECONDS_EACH" prev=''
  for arg in "$@"; do
    [ "$prev" = --tool-config-file ] && junit="$(sed -n 's/^path = "\\(.*\\)"$/\\1/p' "\${arg#*:}")"
    case "$seconds $arg" in "by-slice slice:"*) seconds="\${arg#slice:}"; seconds="\${seconds%%/*}" ;; esac
    prev="$arg"
  done
  [ "$seconds" = by-slice ] && seconds=1
  {
    echo "<testsuites time=\\"$seconds\\">"
    prev=''
    for arg in "$@"; do
      if [ "$prev" = -p ]; then
        red=0
        case "$FAIL_ON" in *"$arg"*) red=1 ;; esac
        echo "<testsuite name=\\"$arg\\" failures=\\"$red\\" errors=\\"0\\">"
        echo "<testcase name=\\"one\\" classname=\\"$arg\\"/>"
        case "$CANCEL_IN" in
          *"$arg"*) ;;
          *) echo "<testcase name=\\"two\\" classname=\\"$arg\\"/>" ;;
        esac
        echo "</testsuite>"
      fi
      prev="$arg"
    done
    echo '</testsuites>'
  } > "$root/target/nextest/gate/$junit"
fi
case "$LOSE_CARD $*" in
  yes*a_graphics_card_answers*) grep -q slice: "$root/calls.log" && exit 100 ;;
  kill*a_graphics_card_answers*) grep -q slice: "$root/calls.log" && stop_gate ;;
esac
case "$*" in
  *"$STOP_ON"*) [ -n "$STOP_ON" ] && exit 3 ;;
esac
# The steps a test adds go here.
case "$*" in
  *"$KILL_ON"*) [ -n "$KILL_ON" ] && stop_gate ;;
esac
case "$*" in
  *"$FAIL_ON"*) [ -n "$FAIL_ON" ] && exit 100 ;;
esac
exit 0
`;

/* The shell a part runs in. With WORK_EACH it says that many processor seconds. */
const SHELL = `#!/bin/sh
[ -n "$WORK_EACH" ] || exec /bin/sh "$@"
/bin/sh "$@"; code=$?
times="$(echo "$2" | sed -n 's/.*times > \\([^;]*\\);.*/\\1/p')"
echo "0m\${WORK_EACH}s 0m0.0s 0m0.0s 0m0.0s" > "$times"
exit $code
`;

let repo, state;
const git = (...args) => spawnSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...args], { cwd: repo, encoding: 'utf8' });

function write(path, text) {
  const full = join(repo, path);
  mkdirSync(dirname(full), { recursive: true });
  writeFileSync(full, text);
}

function commitChange(path) {
  write(path, `changed ${Math.random()}`);
  git('add', '-A');
  git('commit', '-qm', `change ${path}`);
}

/** One command: everything but the drawing tests, or with `--device` those. */
function half(env = {}, ...args) {
  rmSync(join(repo, 'calls.log'), { force: true });
  const run = spawnSync('python3', ['scripts/gate.py', '--base', 'HEAD', ...args], {
    cwd: repo,
    encoding: 'utf8',
    env: {
      ...process.env,
      PATH: `${join(repo, 'fake')}:${process.env.PATH}`,
      CARGO_NEXTEST: join(repo, 'fake', 'cargo-nextest'),
      FAIL_ON: '',
      KILL_ON: '',
      STOP_ON: '',
      CANCEL_IN: '',
      LOSE_CARD: '',
      SECONDS_EACH: '1',
      ...env,
    },
  });
  const log = existsSync(join(repo, 'calls.log')) ? readFileSync(join(repo, 'calls.log'), 'utf8') : '';
  return { ...run, log, ran: ran(log) };
}

/** The whole gate: both commands, the second only when nothing failed. */
function gate(env = {}, ...args) {
  const rest = half(env, ...args);
  if (rest.status !== 0 && rest.status !== 2) return rest;
  const device = half(env, '--device', ...args), both = key => rest[key] + device[key];
  return { status: device.status, stdout: both('stdout'), stderr: both('stderr'), log: both('log'), ran: ran(both('log')) };
}

/** The suites a gate's calls ran, read from the commands, guards aside. */
function ran(log) {
  const lines = log.split('\n');
  const found = [];
  const suite = line => line.includes(' run ') && !line.includes(' -R ');
  if (lines.some(l => l.startsWith('npm run build'))) found.push('package');
  const pool = line => suite(line) && line.includes('-E not (');
  if (lines.some(l => pool(l) && l.includes('-p telperion-tune'))) found.push('rust-tune');
  if (lines.some(l => pool(l) && l.includes('-p telperion-wasm'))) found.push('rust-wasm');
  if (lines.some(l => pool(l) && l.includes('-p telperion-core'))) found.push('rust-core');
  if (lines.some(l => l.startsWith('npm test'))) found.push('node');
  if (lines.some(l => l.includes('--partition slice:'))) found.push('render parts');
  if (lines.some(l => l.includes('-E package(telperion-tune) & binary(pictures)'))) found.push('pictures');
  return found;
}

/** The render parts a gate's calls ran, by number. */
const parts = run => [...run.log.matchAll(/--partition slice:(\d+)\//g)].map(m => Number(m[1])).sort((a, b) => a - b);

/** Changes the fake nextest until it is written anew. */
const fakeNextest = (from, to) => {
  expect(FAKE).toContain(from);
  writeFileSync(join(repo, 'fake', 'cargo-nextest'), FAKE.replace(from, to));
};

const DEVICE = ['render parts', 'pictures'];
const REST = ['package', 'rust-tune', 'rust-wasm', 'rust-core', 'node'];
const ALL = [...REST, ...DEVICE];

beforeEach(() => {
  repo = mkdtempSync(join(tmpdir(), 'telperion-gate-'));
  // The receipts other checkouts read, never the desk's own.
  state = mkdtempSync(join(tmpdir(), 'telperion-gate-state-'));
  process.env.XDG_STATE_HOME = state;
  git('init', '-q');
  write('.gitignore', 'target/\ncalls.log\n__pycache__/\nfake/\n');
  write('.config/gate-budgets.toml', '');
  const ciInputs = ['.github/workflows/tests.yml', '.github/actions/suite/action.yml',
    '.github/actions/nextest/action.yml', '.github/actions/wasm-bindgen/action.yml'];
  const inputs = [...new Set(Object.values(SUITES).flatMap(s => s.inputs))];
  for (const input of [...SHARED, ...ciInputs, ...inputs]) {
    if (input.startsWith('scripts/')) continue;
    // A path with no extension stands for a directory, as the key sees it.
    write(/\.[a-z]+$/.test(input) ? input : `${input}/file`, input);
  }
  for (const script of ['gate.py', 'ci-key.mjs']) cpSync(join(scripts, script), join(repo, 'scripts', script), { recursive: true });
  for (const input of inputs.filter(i => i.startsWith('scripts/') && !/gate\.py|ci-key\.mjs/.test(i))) write(input, `// ${input}\n`);
  write('.config/nextest-user.toml', '');
  write('scripts/gate_test.py', '# the memory runner\n');
  mkdirSync(join(repo, 'fake'));
  for (const tool of ['cargo-nextest', 'npm', 'cargo', 'sh']) {
    writeFileSync(join(repo, 'fake', tool), tool === 'sh' ? SHELL : FAKE);
    chmodSync(join(repo, 'fake', tool), 0o755);
  }
  git('add', '-A');
  git('commit', '-qm', 'fixture');
});

afterEach(() => [repo, state].forEach(dir => rmSync(dir, { recursive: true, force: true })));

describe('the gate reruns only what a change can affect', () => {
  it('runs every suite with no receipt, and none on a rerun, naming each key', () => {
    const first = gate();
    expect(first.status, first.stderr).toBe(0);
    expect(first.ran).toEqual(ALL);
    const second = gate();
    expect(second.status, second.stderr).toBe(0);
    expect(second.ran).toEqual([]);
    for (const suite of ['rust-core', 'rust-wasm', 'rust-tune', 'rust-render-1-of-12', 'rust-tune-pictures', 'node', 'package']) {
      expect(second.stdout).toMatch(new RegExp(`${suite} skipped, green receipt receipt-`));
    }
  });

  it('reruns only the suites a change reaches', () => {
    gate();
    commitChange('crates/telperion-render/file');
    expect(gate().ran).toEqual(['package', 'rust-tune', 'node', ...DEVICE]);
    commitChange('crates/telperion-core/tests/pins/oak.json');
    expect(gate().ran).toEqual(ALL);
    commitChange('apps/file');
    expect(gate().ran).toEqual(['package', 'node']);
    commitChange('packages/file');
    expect(gate().ran).toEqual(['package', 'node']);
  });

  it('reruns the node checks for a browser source change', () => {
    gate();
    commitChange('src/file');
    expect(gate().ran).toEqual(['package', 'node']);
  });

  it.each(['Cargo.lock', 'rust-toolchain.toml', '.config/nextest.toml', 'Cargo.toml'])(
    'reruns everything when the shared input %s changes',
    shared => {
      gate();
      commitChange(shared);
      expect(gate().ran).toEqual(ALL);
    },
  );

  it('reruns everything when the key script changes', () => {
    gate();
    const script = join(repo, 'scripts', 'ci-key.mjs');
    writeFileSync(script, `${readFileSync(script, 'utf8')}\n// changed\n`);
    git('add', '-A');
    git('commit', '-qm', 'key');
    expect(gate().ran).toEqual(ALL);
  });

  it('runs nothing for a change only to .flow/ or a top-level Markdown file', () => {
    gate();
    commitChange('.flow/specs/other.md');
    commitChange('STRATEGY.md');
    const run = gate();
    expect(run.status, run.stderr).toBe(0);
    expect(run.log).toBe('');
  });

  it('leaves no receipt for a failed suite and runs it again, its failed set first', () => {
    const failed = gate({ FAIL_ON: '-p telperion-wasm' });
    expect(failed.status).toBe(1);
    expect(failed.stderr).toMatch(/failed: rust-wasm/);
    const next = gate();
    expect(next.status, next.stderr).toBe(0);
    expect(next.ran).toEqual(['rust-wasm', ...DEVICE]);
    const lines = next.log.trim().split('\n');
    expect(lines[0]).toMatch(/run -R abc123 .*-p telperion-wasm/);
    expect(lines[1]).not.toMatch(/ -R /);
    expect(gate().ran).toEqual([]);
  });

  it('stops at the failed set when it still fails', () => {
    gate({ FAIL_ON: '-p telperion-wasm' });
    const still = gate({ FAIL_ON: '-R abc123' });
    expect(still.status).toBe(1);
    expect(still.log.split('\n').filter(l => l.includes('-p telperion-wasm') && !l.includes(' -R '))).toEqual([]);
  });

  it('leaves no receipt for a suite interrupted mid-run', () => {
    const killed = gate({ KILL_ON: '-p telperion-wasm' });
    expect(killed.status).not.toBe(0);
    expect(gate().ran).toContain('rust-wasm');
  });

  it('leaves no green receipt behind a --full run that fails', () => {
    gate();
    expect(gate({ FAIL_ON: '-p telperion-wasm' }, '--full').status).toBe(1);
    expect(gate().ran).toEqual(['rust-wasm']);
  });

  it('removes each receipt before a --full run that is interrupted', () => {
    gate();
    gate({ KILL_ON: '-p telperion-wasm' }, '--full');
    expect(gate().ran).toEqual(expect.arrayContaining(['rust-wasm', 'rust-core']));
  });

  it('writes no receipt for a package a cancelled run left part way', () => {
    const run = gate({ FAIL_ON: '-p telperion-wasm', CANCEL_IN: 'telperion-core' });
    expect(run.status).toBe(1);
    expect(gate().ran).toEqual(['rust-wasm', 'rust-core', ...DEVICE]);
  });

  it('reruns the Rust suites when a budget or the memory runner changes', () => {
    gate();
    write('.config/gate-budgets.toml', '# tightened\n');
    git('add', '-A');
    git('commit', '-qm', 'budget');
    expect(gate().ran).toEqual(['rust-tune', 'rust-wasm', 'rust-core', ...DEVICE]);
    commitChange('scripts/gate_test.py');
    expect(gate().ran).toEqual(['rust-tune', 'rust-wasm', 'rust-core', ...DEVICE]);
  });

  it('reruns the tune suite alone when the tuning harness changes', () => {
    gate();
    commitChange('crates/telperion-tune/file');
    expect(gate().ran).toEqual(['rust-tune', 'pictures']);
  });

  it('writes no Rust receipt when nextest stops without a verdict', () => {
    const run = gate({ STOP_ON: 'run --no-fail-fast' });
    expect(run.status).toBe(1);
    expect(gate().ran).toEqual(['rust-tune', 'rust-wasm', 'rust-core', ...DEVICE]);
  });

  it('runs the suites in one pool', () => {
    const lines = half({}).log.split('\n').filter(l => l.includes('nextest run'));
    expect(lines.length).toBe(1);
    expect(lines[0]).toMatch(/-p telperion-tune -p telperion-materials -p telperion-wasm -p telperion-export -p telperion-studio-export -p telperion-ffi -p telperion-core/);
  });

  it('runs the device tests in parts, two side by side and the timed one alone', () => {
    // A slice waits until two run at once; every part says how many run beside it.
    // In a replacement `$$$$` writes `$$`, the shell's own number.
    const folder = join(repo, 'target', 'beside');
    fakeNextest('echo "$(basename "$0") $*" >> "$root/calls.log"', `$&
part='' ; case "$*" in *slice:*) part=slice ;; *"-E package(telperion-render) & (binary(timing)"*) part=timed ;; *pictures*) part=pictures ;; esac
if [ -n "$part" ]; then
  mkdir -p "${folder}"; touch "${folder}/run.$$$$" "${folder}/seen.$$$$"
  if [ $part = slice ]; then
    for i in 1 2 3 4 5 6 7 8 9 10; do [ "$(ls "${folder}"/seen.* | wc -l)" -ge 2 ] || sleep 0.5; done
  fi
  sleep 0.1
  echo "$part $(ls "${folder}"/run.* | wc -l)" >> "${folder}/counts"
  rm "${folder}/run.$$$$"
fi`);
    const lines = half({}, '--device').log.trim().split('\n');
    expect(lines.filter(l => l.includes('package(telperion-render) & (binary(timing) | test(/^forest::cost_tests::/))'))).toHaveLength(1);
    expect(lines.filter(l => l.includes('package(telperion-render) & not (binary(timing) | test(/^forest::cost_tests::/)) --partition'))).toHaveLength(12);
    // The card is asked before the parts and after each.
    expect(lines.filter(l => l.includes('a_graphics_card_answers'))).toHaveLength(15);
    const counts = readFileSync(join(folder, 'counts'), 'utf8').trim().split('\n');
    expect(counts).toHaveLength(14);
    expect(Math.max(...counts.map(line => Number(line.split(' ')[1])))).toBe(2);
    expect(counts.at(-1)).toBe('timed 1');
    writeFileSync(join(repo, 'fake', 'cargo-nextest'), FAKE);
    expect(gate().ran).toEqual(REST);
  });

  it('reads each part its own report', () => {
    half();
    // Each slice takes its number in seconds: 1 to 12, and 1 for each of the other two.
    const run = half({ SECONDS_EACH: 'by-slice' }, '--device');
    expect(run.status, run.stderr).toBe(0);
    expect(run.stdout).toContain('gate: the device parts 80 s,');
    for (const n of [1, 5, 12]) expect(run.stdout).toContain(`rust-render-${n}-of-12 passed and kept, ${n} s,`);
  });

  it('is not green on one half, names what did not run, and is green once both passed', () => {
    const rest = half({});
    expect(rest.status).toBe(2);
    expect(rest.ran).toEqual(REST);
    expect(rest.stderr).toMatch(/did not run: rust-render-1-of-12, .*rust-render-12-of-12, rust-render-timing, rust-tune-pictures/);
    expect(rest.stdout).not.toContain('gate: green');
    const device = half({}, '--device');
    expect(device.status, device.stderr).toBe(0);
    expect(device.ran).toEqual(DEVICE);
    expect(device.stdout).toContain('gate: green');
  });

  it('is not green on the device half alone', () => {
    const device = half({}, '--device');
    expect(device.status).toBe(2);
    expect(device.stderr).toMatch(/did not run: rust-tune, rust-wasm, rust-core, node, package\n/);
  });

  it('is not green when the other half passed on another commit', () => {
    half({});
    commitChange('crates/telperion-core/file');
    expect(half({}, '--device').status).toBe(2);
  });

  it('keeps the parts that passed and runs a failed one again', () => {
    half({});
    const failed = half({ FAIL_ON: '--partition slice:3/' }, '--device');
    expect(failed.status).toBe(1);
    expect(failed.stderr).toMatch(/failed: rust-render-3-of-12\n/);
    expect(parts(failed)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    const next = half({}, '--device');
    expect(next.status, next.stderr).toBe(0);
    expect(parts(next)).toEqual([3]);
    expect(next.ran).toEqual(['render parts']);
  });

  it('runs no part and names them all when no card answers', () => {
    const run = gate({ FAIL_ON: 'a_graphics_card_answers' });
    expect(run.status).toBe(1);
    expect(run.ran).toEqual(REST);
    expect(run.stderr).toMatch(/failed: the graphics card, which did not answer/);
    expect(run.stderr).toMatch(/did not run: rust-render-1-of-12, .*rust-tune-pictures/);
  });

  it('goes on where a stopped run stopped, also one started with --full', () => {
    half();
    // Part 3 ends the gate once 1 and 2 are kept, while a later one still runs.
    fakeNextest('# The steps a test adds go here.', `case "$*" in
  *slice:3/*) while [ "$(ls "${state}"/telperion-gate/receipts/rust-render-[12]-of-12.* 2>/dev/null | wc -l)" -lt 2 ]; do sleep 0.02; done ;;
  *slice:[4-9]/*) sleep 5 ;;
esac
$&`);
    expect(half({ KILL_ON: 'slice:3/' }, '--device', '--full').status).not.toBe(0);
    writeFileSync(join(repo, 'fake', 'cargo-nextest'), FAKE);
    const next = half({}, '--device');
    expect(next.status, next.stderr).toBe(0);
    expect(parts(next)).toEqual([3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
    expect(next.stdout).toMatch(/rust-render-3-of-12 passed and kept, 1 s, \d+ processor seconds\n/);
    expect(next.stdout).toMatch(/gate: the device parts 14 s, \d+ processor seconds against/);
    expect(next.stdout).toMatch(/gate: exit 0\n$/);
  });

  it('keeps no part after which the card is gone, and runs no further one', () => {
    half();
    const lost = half({ LOSE_CARD: 'yes' }, '--device');
    expect(lost.status).toBe(1);
    expect(lost.stderr).toMatch(/failed: the graphics card, which stopped answering/);
    const begun = [1, 2];
    expect(begun).toEqual(expect.arrayContaining(parts(lost)));
    expect(lost.ran).toEqual(['render parts']);
    // Nor does it go on when that part failed as the card went.
    const both = half({ LOSE_CARD: 'yes', FAIL_ON: 'slice:1/' }, '--device');
    expect(both.stderr).toMatch(/failed: the graphics card, which stopped answering/);
    expect(begun).toEqual(expect.arrayContaining(parts(both)));
    expect(half({ LOSE_CARD: 'kill' }, '--device').status).not.toBe(0);
    expect(half({}, '--device').ran).toEqual(DEVICE);
  });

  it('keeps no part that was still running when the card went, though it answers again', () => {
    fakeNextest('# The steps a test adds go here.', `case "$*" in
  *slice:2/*) while [ ! -f "$root/target/lost" ]; do sleep 0.05; done; sleep 1 ;;
  *a_graphics_card_answers*) grep -q slice:1/ "$root/calls.log" && [ ! -f "$root/target/lost" ] && touch "$root/target/lost" && exit 100 ;;
esac
$&`);
    const lost = half({}, '--device');
    expect(lost.stderr).toMatch(/failed: the graphics card, which stopped answering/);
    expect(parts(lost)).toEqual([1, 2]);
    // A part that failed meanwhile is still named.
    rmSync(join(repo, 'target', 'lost'));
    expect(half({ FAIL_ON: 'slice:2/' }, '--device').stderr).toMatch(/failed: rust-render-2-of-12, the graphics card, which/);
    writeFileSync(join(repo, 'fake', 'cargo-nextest'), FAKE);
    expect(parts(half({}, '--device'))).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  });

  it('gives everything four threads, whatever the caller set', () => {
    fakeNextest('# The steps a test adds go here.', 'echo "threads $RAYON_NUM_THREADS $CARGO_BUILD_JOBS $RUST_TEST_THREADS" >> "$root/target/threads"\n$&');
    const wide = { RAYON_NUM_THREADS: '16', CARGO_BUILD_JOBS: '16', RUST_TEST_THREADS: '16' };
    half(wide);
    half(wide, '--device');
    expect(new Set(readFileSync(join(repo, 'target', 'threads'), 'utf8').trim().split('\n'))).toEqual(new Set(['threads 4 4 4']));
  });

  it('has a fake that signals nothing when no gate of its repository is above it', () => {
    // Two shells stand above the fake, so even an unchecked grandparent is one of
    // them; the outer one names the gate's script without being the gate, and so
    // does the Python above it.
    write('target/other.py', 'import subprocess, sys\nsys.exit(subprocess.run(sys.argv[2:]).returncode)\n');
    for (const env of [{ KILL_ON: 'slice:3/', LOSE_CARD: '' }, { KILL_ON: '', LOSE_CARD: 'kill' }]) {
      write('calls.log', '--partition slice:1/\n');
      const run = spawnSync('python3', ['target/other.py', 'scripts/gate.py', 'sh', '-c', `sh -c '"$0" "$@"; echo "fake $?"' "$@"; echo "shell $?"`, 'scripts/gate.py',
        join(repo, 'fake', 'cargo-nextest'), 'nextest', 'slice:3/', 'a_graphics_card_answers'],
      { cwd: repo, encoding: 'utf8', env: { ...process.env, STOP_ON: '', FAIL_ON: '', ...env } });
      expect(run.stdout).toBe('fake 97\nshell 0\n');
      expect(run.stderr).toContain('nothing is signalled');
    }
  });

  it('is not green when the parts together did too much work, over however many runs', () => {
    half();
    const limit = Number(readFileSync(join(repo, 'scripts/gate.py'), 'utf8').match(/^DEVICE_TOTAL = (\d+)/m)[1]);
    // The thirteen parts that pass stay just inside; the one run again goes over.
    const inside = half({ WORK_EACH: `${Math.floor((limit - 1) / 13)}`, FAIL_ON: 'slice:3/' }, '--device');
    expect(inside.stderr).not.toContain('budget');
    const slow = half({ WORK_EACH: '10' }, '--device');
    expect(parts(slow)).toEqual([3]);
    expect(slow.status).toBe(1);
    expect(slow.stderr).toMatch(/failed: the device parts' budget/);
    // No half turns green over it, and only measuring again clears it.
    expect(half().status).toBe(1);
    expect(half({}, '--device').status).toBe(1);
    expect(half({}, '--device', '--full').status).toBe(0);
  });

  it('is green when a busy neighbour made the parts slow on the clock alone', () => {
    half();
    const slow = half({ SECONDS_EACH: '100000', WORK_EACH: '1' }, '--device');
    expect(slow.status, slow.stderr).toBe(0);
    expect(slow.stdout).toContain('gate: the device parts 1400000 s, 14 processor seconds against');
  });

  it('measures a part again whose receipt has no seconds', () => {
    gate();
    const folder = join(state, 'telperion-gate', 'receipts');
    for (const name of readdirSync(folder)) writeFileSync(join(folder, name), git('rev-parse', 'HEAD').stdout);
    expect(half().ran).toEqual([]);
    expect(half({}, '--device').ran).toEqual(DEVICE);
  });

  it('skips what another checkout of the same commit has proven, and names that run', () => {
    gate();
    const first = realpathSync(repo), at = git('rev-parse', 'HEAD').stdout.slice(0, 12);
    repo = `${first}-second`;
    try {
      cpSync(first, repo, { recursive: true, filter: path => path !== join(first, 'target') });
      const same = gate();
      expect(same.status, same.stderr).toBe(0);
      expect(same.ran, 'what reads ignored files is proven in each checkout').toEqual(['package', 'node']);
      expect(same.stdout).toMatch(new RegExp(`rust-render-1-of-12 skipped, green receipt \\S+ from ${at}, \\S+ \\S+, ${first}\n`));
      expect(half({ RUSTFLAGS: '-g' }).ran, 'other settings').toEqual(['rust-tune', 'rust-wasm', 'rust-core']);
      write('fake/nvidia-smi', '#!/bin/sh\necho another driver\n');
      chmodSync(join(repo, 'fake', 'nvidia-smi'), 0o755);
      expect(gate().ran, 'another driver').toEqual(DEVICE);
      commitChange('crates/telperion-render/file');
      expect(gate().ran, 'a changed crate').toEqual(['package', 'rust-tune', 'node', ...DEVICE]);
      write('crates/telperion-render/file', 'std::env::var_os("LARGE"); std::env::var("RAYON_NUM_THREADS")');
      git('commit', '-qam', 'a setting');
      expect(half({}, '--device').ran).toEqual(DEVICE);
      expect(half({ LARGE: '' }, '--device').ran, 'a setting a test reads, also empty').toEqual(DEVICE);
      expect(half({ RAYON_NUM_THREADS: '4' }, '--device').ran, 'the threads change only the speed').toEqual([]);
    } finally {
      rmSync(repo, { recursive: true, force: true });
      repo = first;
    }
  });

  it('keeps no pass of a checkout whose files changed under it', () => {
    fakeNextest('# The steps a test adds go here.', 'case "$*" in *slice:*) echo x > "$root/src/late" ;; esac\n$&');
    const run = half({}, '--device');
    expect(run.status).toBe(2);
    expect(run.stdout).toContain('rust-render-1-of-12 passed and is not kept, changed since the start: src/late');
    rmSync(join(repo, 'src', 'late'));
    writeFileSync(join(repo, 'fake', 'cargo-nextest'), FAKE);
    expect(half({}, '--device').ran).toEqual(DEVICE);
  });

  it('holds the test run to its processor seconds, not to the clock', () => {
    const limit = readFileSync(join(repo, 'scripts/gate.py'), 'utf8').replace(/^TOTAL = \d+$/m, 'TOTAL = 2');
    write('scripts/gate.py', limit);
    git('commit', '-qam', 'a small budget');
    const fake = join(repo, 'fake', 'cargo-nextest');
    const during = command => writeFileSync(fake, FAKE.replace('"$2" = run ]; then\n', `$&  ${command}\n`));
    during('sleep 4');
    const slow = half();
    expect(slow.status, slow.stderr).toBe(2);
    during("python3 -c 'import time\nwhile time.process_time() < 3: pass'");
    const heavy = half({}, '--full');
    writeFileSync(fake, FAKE);
    expect(heavy.status).toBe(1);
    expect(heavy.stderr).toMatch(/processor seconds over its budget of 2/);
    expect(half().ran, 'no Rust receipt').toEqual(['rust-tune', 'rust-wasm', 'rust-core']);
  });

  it('ends its log with its exit code, also when an error stops it early', () => {
    for (const [flag, env] of [['--base=nowhere', {}], ['--base=HEAD', { CARGO_NEXTEST: '/nowhere' }]]) {
      const log = join(repo, 'target', 'all.log');
      mkdirSync(dirname(log), { recursive: true });
      const out = openSync(log, 'w');
      const run = spawnSync('python3', ['scripts/gate.py', flag], { cwd: repo, env: { ...process.env, ...env }, stdio: ['ignore', out, out] });
      closeSync(out);
      expect(run.status).toBe(1);
      expect(readFileSync(log, 'utf8')).toMatch(/\ngate: exit 1\n$/);
    }
  });

  it('stops at once when the same half already runs in this checkout, and names that run', async () => {
    const env = { ...process.env, PATH: `${join(repo, 'fake')}:${process.env.PATH}`, CARGO_NEXTEST: join(repo, 'fake', 'cargo-nextest') };
    fakeNextest('if [ "$1" = nextest ] && [ "$2" = list ]; then', '$&\n  touch "$root/target/waits"; exec sleep 60');
    const first = spawn('python3', ['scripts/gate.py', '--base', 'HEAD', '--device'], { cwd: repo, env, stdio: 'ignore', detached: true });
    try {
      while (!existsSync(join(repo, 'target', 'waits'))) await new Promise(done => setTimeout(done, 50));
      const second = half({}, '--device');
      expect(second.status).toBe(1);
      expect(second.stderr).toMatch(new RegExp(`^gate: this checkout's device half already runs: pid ${first.pid}, started \\S+ \\S+\n$`));
      expect(second.log).toBe('');
      writeFileSync(join(repo, 'fake', 'cargo-nextest'), FAKE);
      expect(half().ran, 'the other half runs').toEqual(REST);
    } finally {
      process.kill(-first.pid, 'SIGKILL');
    }
    await new Promise(done => setTimeout(done, 200));
    expect(half({}, '--device').ran, 'a killed run leaves no lock').toEqual(DEVICE);
  });

  it('keeps the other half its receipts when one half runs --full', () => {
    gate();
    expect(half({}, '--device', '--full').ran).toEqual(DEVICE);
    expect(gate().ran).toEqual([]);
  });

  it('gives the driver a roomy cache of its own, unless the caller configured one', () => {
    const fake = join(repo, 'fake', 'cargo-nextest');
    const seen = join(repo, 'target', 'cache-seen');
    const body = readFileSync(fake, 'utf8').replace(
      'echo "$(basename "$0") $*" >> "$root/calls.log"',
      `echo "$(basename "$0") $*" >> "$root/calls.log"\nmkdir -p "$root/target"; echo "$__GL_SHADER_DISK_CACHE_PATH $__GL_SHADER_DISK_CACHE_SIZE" > "${seen}"`,
    );
    writeFileSync(fake, body);
    const unset = { __GL_SHADER_DISK_CACHE_PATH: undefined, __GL_SHADER_DISK_CACHE_SIZE: undefined };
    gate(unset);
    expect(readFileSync(seen, 'utf8').trim()).toBe(
      `${join(realpathSync(repo), 'target', 'gate', 'shader-cache')} ${4 * 2 ** 30}`,
    );
    expect(existsSync(join(repo, 'target', 'gate', 'shader-cache'))).toBe(true);
    commitChange('crates/telperion-core/file');
    gate({ ...unset, __GL_SHADER_DISK_CACHE_SIZE: '123' });
    expect(readFileSync(seen, 'utf8').trim()).toBe('123');
    commitChange('crates/telperion-core/other');
    gate({ ...unset, __GL_SHADER_DISK_CACHE_PATH: '/elsewhere' });
    expect(readFileSync(seen, 'utf8').trim()).toBe('/elsewhere');
  });

  it('writes no receipt for a suite the report does not mention', () => {
    const fake = join(repo, 'fake', 'cargo-nextest');
    writeFileSync(fake, readFileSync(fake, 'utf8').replace('<testsuite name=', '<other name='));
    const run = gate();
    expect(run.status).toBe(1);
    expect(gate().ran).toEqual(['rust-tune', 'rust-wasm', 'rust-core']);
  });

  it('holds the node receipt back until both its commands pass', () => {
    const failed = gate({ FAIL_ON: 'run typecheck' });
    expect(failed.status).toBe(1);
    expect(gate().ran).toEqual(['node', ...DEVICE]);
  });

  it('holds the core receipt back until the core without geometry passes', () => {
    const failed = gate({ FAIL_ON: '--no-default-features --lib' });
    expect(failed.status).toBe(1);
    expect(gate().ran).toEqual(['rust-core', ...DEVICE]);
  });

  it('refuses a dirty tree by name, and allows bookkeeping under .flow/', () => {
    gate();
    write('crates/telperion-core/new.rs', 'dirty');
    const refused = gate();
    expect(refused.status).toBe(1);
    expect(refused.stderr).toContain('crates/telperion-core/new.rs');
    expect(refused.log).toBe('');
    rmSync(join(repo, 'crates/telperion-core/new.rs'));
    write('.flow/tmp-notes.md', 'bookkeeping');
    expect(gate().status).toBe(0);
  });

  it('refuses a dirty .flow/ file a key reads', () => {
    gate();
    write('.flow/evidence/fn19/protocol.json', 'dirty');
    const refused = gate();
    expect(refused.status).toBe(1);
    expect(refused.stderr).toContain('.flow/evidence/fn19/protocol.json');
  });

  it('runs every suite under --full whatever receipts exist', () => {
    gate();
    expect(gate({}, '--full').ran).toEqual(ALL);
  });

  it('fails when a workspace package is in no suite', () => {
    const run = gate({ EXTRA_PACKAGE: 'telperion-new' });
    expect(run.status).toBe(1);
    expect(run.stderr).toMatch(/telperion-new: in no suite/);
  });

  it('flushes its own lines before a piped or redirected run dies mid-flight', () => {
    const killed = gate({ KILL_ON: '-p telperion-wasm' });
    expect(killed.status).not.toBe(0);
    expect(killed.stdout).toMatch(/gate: rust-wasm runs, key /);
    expect(killed.stdout).toMatch(/gate: build and listing /);

    mkdirSync(join(repo, 'target'), { recursive: true });
    const outPath = join(repo, 'target', 'gate.out');
    const fd = openSync(outPath, 'w');
    try {
      spawnSync('python3', ['scripts/gate.py', '--base', 'HEAD'], {
        cwd: repo,
        stdio: ['ignore', fd, 'pipe'],
        env: {
          ...process.env,
          PATH: `${join(repo, 'fake')}:${process.env.PATH}`,
          CARGO_NEXTEST: join(repo, 'fake', 'cargo-nextest'),
          FAIL_ON: '',
          KILL_ON: '-p telperion-wasm',
          STOP_ON: '',
          CANCEL_IN: '',
        },
      });
    } finally {
      closeSync(fd);
    }
    const logged = readFileSync(outPath, 'utf8');
    expect(logged).toMatch(/gate: rust-wasm runs, key /);
    expect(logged).toMatch(/gate: build and listing /);
  });

  it('records the failed run before reading or judging the JUnit report', () => {
    const fake = join(repo, 'fake', 'cargo-nextest');
    const original = readFileSync(fake, 'utf8');
    writeFileSync(fake, original.replace('<testsuites>', '<broken'));
    const failed = gate({ FAIL_ON: '-p telperion-wasm' });
    expect(failed.status).not.toBe(0);
    expect(readFileSync(join(repo, 'target', 'gate', 'failed-run'), 'utf8').trim()).toBe('abc123');

    writeFileSync(fake, original);
    const next = gate();
    expect(next.status, next.stderr).toBe(0);
    expect(next.log.trim().split('\n')[0]).toMatch(/run -R abc123 /);
  });

  it('says plainly when the per-test memory limit is not enforced off x86-64 Linux GNU', () => {
    const mac = gate({ CARGO_BUILD_TARGET: 'aarch64-apple-darwin' });
    expect(mac.status, mac.stderr).toBe(0);
    expect(mac.stdout).toMatch(/per-test memory limit.*not enforced.*aarch64-apple-darwin/);

    commitChange('crates/telperion-core/file');
    const musl = gate({ CARGO_BUILD_TARGET: 'x86_64-unknown-linux-musl' });
    expect(musl.status, musl.stderr).toBe(0);
    expect(musl.stdout).toMatch(/per-test memory limit.*not enforced.*x86_64-unknown-linux-musl/);

    write('.cargo/config.toml', '[build]\ntarget = "x86_64-unknown-linux-musl"\n');
    git('add', '-A');
    git('commit', '-qm', 'cargo config target');
    commitChange('crates/telperion-core/config-target');
    const cfgMusl = gate({ CARGO_BUILD_TARGET: '' });
    expect(cfgMusl.status, cfgMusl.stderr).toBe(0);
    expect(cfgMusl.stdout).toMatch(/per-test memory limit.*not enforced.*x86_64-unknown-linux-musl/);

    rmSync(join(repo, '.cargo', 'config.toml'));
    git('add', '-A');
    git('commit', '-qm', 'remove cargo config target');
    commitChange('crates/telperion-core/other');
    const linux = gate({ CARGO_BUILD_TARGET: 'x86_64-unknown-linux-gnu' });
    expect(linux.status, linux.stderr).toBe(0);
    expect(linux.stdout).not.toMatch(/per-test memory limit.*not enforced/);
  });

  it('names the CI jobs it did not run and their commands at the end without running them', () => {
    const run = gate();
    expect(run.status, run.stderr).toBe(0);
    expect(run.stdout).toMatch(/gate: CI jobs not run here \(\.github\/workflows\/tests\.yml\):/);
    expect(run.stdout).toContain('fmt: cargo fmt --all --check');
    expect(run.stdout).toContain('native FFI & C++ harness:');
    expect(run.stdout).toContain('cargo test --profile ci -p telperion-ffi');
    expect(run.stdout).toContain('ffi_smoke.cpp');
    expect(run.stdout).toContain('npm run studio:export:verify');
    expect(run.stdout).toContain('package tarball check:');
    expect(run.stdout).toContain('npm pack --json');
    expect(run.stdout).toContain('npm run test:dist');
    expect(run.log).not.toContain('studio:export:verify');
    expect(run.log).not.toContain('test:dist');
  });
});
