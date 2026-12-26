#!/usr/bin/env python3
"""The local gate (fn-304): the workspace's tests under nextest's `gate`
profile, inside its budgets, running only what a change can affect (fn-322).

  telperion-heavy 8 --threads 4 -- python3 scripts/gate.py [--base <ref>] [--full]
  python3 scripts/gate.py --device [--base <ref>] [--full]

Each of `scripts/ci-key.mjs`'s suites keeps a receipt under its key, written
only after the suite passes. The Rust suites' and the device parts' receipts lie
in `~/.local/state/telperion-gate/receipts/` and count for every checkout: their
key also holds what shapes a run beside the commit (`local_key`). `node` and
`package` read ignored files, `node_modules` and the built Wasm, so theirs stay
in the checkout's `target/gate/receipts/`. A suite whose key has a receipt is
skipped and printed with the key and the run it came from; every other suite runs. The
keys read the commit, so a dirty tree is refused, by name, except for `.flow/`
files no key reads. `--full` ignores the receipts, runs every suite and writes
them again. After a failure the failed tests rerun first, through nextest's
recording (`.config/nextest-user.toml`), and the suites only if those pass.

The tests that open a graphics device run apart from the rest, in parts of a
few minutes, each with a receipt of its own. `--device` runs them, and only
them, and queues several shared parts at once for memory and the card while
keeping the timing part alone: it is started outside the queue, and other jobs
share the card with it. The gate is green only when every suite and every part
has its receipt: whatever has none is named, and the exit code is then 2 when
nothing failed. A device test skips where no card answers, and passes: so the
card is asked before the parts and, in the same turn of the queue, after each
one. A part's receipt is written as soon as it passed and the card still
answers, with the seconds it took, so a stopped run goes on where it stopped
(without `--full`, which starts over). Where the card stops answering, the gate
stops active parts, fails, and runs no further part. The last line of every run
is `gate: exit N`, so a log says how a detached run ended.

Budgets (host, fn-304 R4, ruled 2026-10-22): a test's own wall time is cut
off at 120 s (the profile's slow-timeout) and its peak memory at 4 GiB
(`gate_test.py`, the run's target runner). A test over either sits in
`.config/gate-budgets.toml` with its figures; that list may only shrink
against `--base` (default `master`), and an entry for a test that is gone
or ignored fails as stale. The test run fails past `TOTAL` processor seconds,
1.25 times the declared median rounded up to the minute, so growth the size of
a new sweep fails the change that adds it; a busy desk moves it less than the
clock. Like the median, it counts the test run: the build and the
listing before it are not held to it, so a cold build does not fail the gate. `CARGO_NEXTEST` names the nextest
binary (default `cargo-nextest`); it must be 0.9.145, CI's pin, and the
gate stops first, naming the install command, when it is missing or another.

Two of CI's checks run here too, their commands copied from
`.github/workflows/tests.yml` (fn-314: both failed on the release branch's
PR while the gate passed). The package check (`npm run build`, then
`node scripts/artifact-budgets.mjs`, which holds the ceilings only, with no
PR to read growth from) costs 37 s after a change to the core crate's source
and 2 s warm, so it runs before the test run. The core without geometry
(`cargo build` and `cargo test --lib` with `--no-default-features`) costs
220 s after that change and 139 s warm, nearly all of it its lib tests, so it
runs after the test run, outside `TOTAL`, and also when the test run failed.
Measured 2026-10-24 at four threads, beside another checkout's gate. A check
that fails, or cannot start, fails the gate with its own output.
"""
import argparse
import atexit
import contextlib
import fcntl
import hashlib
import json
import os
import platform
import re
import resource
import shlex
import shutil
import signal
import subprocess
import sys
import time
import tomllib
from functools import cache
from pathlib import Path
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BUDGETS = ".config/gate-budgets.toml"
# The first command's test run, in processor seconds: 868 to 984 over four runs
# beside other jobs, 199 to 242 s on the clock, the median 876 (24 Dec 2026).
# 1.25 x the median, rounded up to the minute.
TOTAL = 1140
# The device parts together, in processor seconds of their tests, as their
# receipts say. The parts share the card and the desk with other jobs, which
# lengthen their time on the clock and not the work they do: 770 with the
# drivers' shader cache empty, alone or beside a second run, and 540 with it
# full (24 Dec 2026). 1.25 x the 770, rounded up to the minute.
DEVICE_TOTAL = 1020


NEXTEST = "0.9.145"
INSTALL = f"cargo install cargo-nextest --version {NEXTEST} --locked"


def binary() -> str:
    return os.environ.get("CARGO_NEXTEST", "cargo-nextest")


def nextest(*args: str, packages: tuple[str, ...] = ()) -> list[str]:
    scope = [w for p in packages for w in ("-p", p)] or ["--workspace"]
    return [binary(), "nextest", *args, "--cargo-profile", "ci", *scope, "--profile", "gate"]


def nextest_at_its_pin() -> str | None:
    """Why the gate's nextest is not CI's pin, in one line; None when it is."""
    try:
        out = subprocess.run([binary(), "nextest", "--version"], capture_output=True, text=True)
    except OSError:
        return f"gate: no cargo-nextest at {binary()!r}; install it: {INSTALL}"
    words = out.stdout.split()
    if out.returncode != 0 or len(words) < 2 or words[1] != NEXTEST:
        found = words[1] if len(words) > 1 else "an unreadable version"
        return f"gate: cargo-nextest {found}, not {NEXTEST}; install it: {INSTALL}"
    return None


def entries(text: str) -> dict[str, dict]:
    return {t["name"]: t for t in tomllib.loads(text).get("test", [])}


def shrinks_only(base: str) -> list[str]:
    """The allowlist against its copy on `base`: no new entry, no figure raised."""
    ref = subprocess.run(["git", "rev-parse", "--verify", f"{base}^{{commit}}"],
                         cwd=ROOT, capture_output=True, text=True)
    if ref.returncode != 0:
        sys.exit(f"gate: the base {base!r} does not resolve: {ref.stderr.strip()}")
    now = entries(open(os.path.join(ROOT, BUDGETS)).read())
    old = subprocess.run(["git", "show", f"{base}:{BUDGETS}"], cwd=ROOT,
                         capture_output=True, text=True)
    if old.returncode != 0:
        print(f"gate: {BUDGETS} is not on {base}; this branch sets its baseline")
        return []
    was = entries(old.stdout)
    errors = [f"{name}: new on the allowlist" for name in now if name not in was]
    for name, t in now.items():
        for figure in ("seconds", "mib"):
            if name in was and t[figure] > was[name][figure]:
                errors.append(f"{name}: {figure} raised from {was[name][figure]} to {t[figure]}")
    return errors


def listed_targets(listing: dict) -> list[str]:
    """The target triples resolved by nextest/Cargo for this run."""
    meta = listing.get("rust-build-meta") or {}
    platforms = meta.get("platforms") or {}
    targets = [
        t["platform"]["triple"]
        for t in (platforms.get("targets") or [])
        if isinstance(t, dict) and (t.get("platform") or {}).get("triple")
    ]
    if targets:
        return targets
    tp = [
        t["triple"]
        for t in (meta.get("target-platforms") or [])
        if isinstance(t, dict) and t.get("triple")
    ]
    if tp:
        return tp
    host = ((platforms.get("host") or {}).get("platform") or {}).get("triple")
    return [host] if host else []


def stale(listed: dict[str, dict], alone: bool) -> tuple[list[str], dict[str, set[str]], list[str]]:
    """Allowlisted tests the gate no longer runs and any workspace package no
    suite would run, with each package's tests as its JUnit report names them
    and the target triples resolved by nextest/Cargo."""
    build = nextest("list", "--message-format", "json")
    out = subprocess.run(queued(build, "6") if alone else build, cwd=ROOT,
                         capture_output=True, text=True, check=True).stdout
    listing = json.loads(out)
    runs = set()
    errors = []
    expected: dict[str, set[str]] = {}
    covered = {package for packages in RUST.values() for package in packages} | {"telperion-render"}
    for suite in listing["rust-suites"].values():
        binary = suite["binary-name"]
        package = suite["package-name"]
        if package not in covered:
            errors.append(f"{package}: in no suite, so the gate would not run it")
        for name, case in suite["testcases"].items():
            if not case["ignored"]:
                runs.add(f"{binary} {name}")
                if (package, binary) != ("telperion-tune", "pictures"):
                    expected.setdefault(package, set()).add(f"{suite['binary-id']} {name}")
    errors = sorted(set(errors))
    return (
        errors + [f"{name}: stale, the gate runs no such test" for name in listed if name not in runs],
        expected,
        listed_targets(listing),
    )


RUSTDOC_RUNS = {"", "rust", "should_panic", "no_run", "compile_fail"}


def doc_lines(path: str):
    """Each line of `path`'s doc comments, `///` and `//!` lines and the
    lines of `/** */` and `/*! */` blocks, with its number."""
    block = False
    for number, line in enumerate(open(path, encoding="utf-8"), 1):
        text = line.strip()
        if block:
            yield number, text
            block = "*/" not in text
        elif text.startswith(("///", "//!")):
            yield number, text
        elif text.startswith(("/**", "/*!")) and not text.startswith("/**/"):
            yield number, text
            block = "*/" not in text[3:]


def doc_tests() -> list[str]:
    """Doc comments that open a code fence rustdoc would test. nextest runs no
    doc-tests and the workspace has none (fn-304), so one added fails here."""
    found = []
    for top, _, files in os.walk(os.path.join(ROOT, "crates")):
        for name in (f for f in files if f.endswith(".rs")):
            path = os.path.join(top, name)
            inside = False
            for number, text in doc_lines(path):
                if "```" not in text:
                    continue
                if not inside:
                    langs = {t.strip() for t in text.split("```", 1)[1].split(",")}
                    if langs & RUSTDOC_RUNS or any(t.startswith("edition") for t in langs):
                        found.append(f"{os.path.relpath(path, ROOT)}:{number}: a doc-test "
                                     "the gate would not run; mark its fence `text`")
                inside = not inside
    return found


# `scripts/ci-key.mjs`'s Rust suites, with the packages
# `.github/workflows/tests.yml` runs under each. They share one nextest pool:
# run apart they took 1,649 s against the pool's 1,241 s median (measured
# 2026-11-01), so the pool's JUnit report says which suites came out green.
RUST = {
    "rust-tune": ("telperion-tune",),
    "rust-wasm": ("telperion-materials", "telperion-wasm", "telperion-export", "telperion-studio-export", "telperion-ffi"),
    "rust-core": ("telperion-core",),
}
# The device tests: the render crate in even parts, its tests that time frames,
# and the tuning harness's pictures, each with its suite in `ci-key.mjs` and its
# nextest arguments.
PARTS = 12
TIMED = "rust-render-timing"
TIMES_FRAMES = "binary(timing) | test(/^forest::cost_tests::/)"
PICTURES = "package(telperion-tune) & binary(pictures)"
DEVICE = {
    **{f"rust-render-{n}-of-{PARTS}": ("rust-render", ["-E", f"package(telperion-render) & not ({TIMES_FRAMES})", "--partition", f"slice:{n}/{PARTS}"])
       for n in range(1, PARTS + 1)},
    TIMED: ("rust-render", ["-E", f"package(telperion-render) & ({TIMES_FRAMES})"]),
    "rust-tune-pictures": ("rust-tune", ["-E", PICTURES]),
}
# The desk's queue (docs/heavy-queue.md). A device part waits in it for memory
# and the card together, and holds both only while it runs.
QUEUE = "telperion-heavy"
OWN_RECEIPTS = os.path.join(ROOT, "target", "gate", "receipts")
RECEIPTS = os.path.join(os.environ.get("XDG_STATE_HOME") or os.path.expanduser("~/.local/state"),
                        "telperion-gate", "receipts")
FAILED_RUN = os.path.join(ROOT, "target", "gate", "failed-run")
JUNIT = os.path.join(ROOT, "target", "nextest", "gate", "junit.xml")
USER_CONFIG = os.path.join(ROOT, ".config", "nextest-user.toml")
LOCAL_INPUTS = (BUDGETS, "scripts/gate_test.py", "scripts/gate.py")
# nextest's exit code for a run with failing tests. Any other code from a rerun
# of the failed set (a pruned recording, no such test) falls through to the
# suites; from the suites themselves it means no report to trust, so no receipt.
TESTS_FAILED = 100

# CI's checks, as `.github/workflows/tests.yml` runs them: (job name, commands).
NODE = ("node", [["npm", "test"], ["npm", "run", "typecheck"]])
PACKAGE = ("package", [["npm", "run", "build"], ["node", "scripts/artifact-budgets.mjs"]])
NO_GEOMETRY = ("core without geometry", [
    ["cargo", "build", "--profile", "ci", "-p", "telperion-core", "--no-default-features"],
    ["cargo", "test", "--profile", "ci", "-p", "telperion-core", "--no-default-features", "--lib"],
])
# CI jobs in `.github/workflows/tests.yml` that the local gate does not run:
# printed at the end so a green gate is not mistaken for green CI.
CI_NOT_RUN = (
    ("fmt", "cargo fmt --all --check"),
    (
        "native FFI & C++ harness",
        "cargo test --profile ci -p telperion-materials --all-features && "
        "cargo build --profile ci -p telperion-ffi && "
        "cargo test --profile ci -p telperion-ffi && "
        "g++ -std=c++17 -Wall -Wextra -Werror -Icrates/telperion-ffi/include "
        "crates/telperion-ffi/tests/ffi_smoke.cpp -Ltarget/ci -ltelperion_ffi "
        "-Wl,-rpath,'$ORIGIN' -o target/ci/ffi_smoke && ./target/ci/ffi_smoke && "
        "python3 -m py_compile scripts/fetch-swissalti3d.py && "
        "python3 -m unittest -v scripts/test_fetch_swissalti3d.py && "
        "python3 -m unittest discover -s scripts/tree-check",
    ),
    (
        "bindings (binding, Three.js, Studio export)",
        "npm run test:bindings && npm run test:three && npm run site:build && npm run studio:export:verify",
    ),
    ("three-newest (the Three.js tree on npm's newest three)", "npm run test:three -- --newest"),
    (
        "package tarball check",
        'tarball=$(npm pack --json | jq -r \'.[0].filename\') && '
        'rm -rf dist && tar -xzf "$tarball" --strip-components=1 package/dist && npm run test:dist',
    ),
)


def ci_check(name: str, commands: list[list[str]]) -> list[str]:
    """Run one of CI's checks with its output streamed; its failure, if any."""
    start = time.monotonic()
    error = None
    for argv in commands:
        try:
            code = subprocess.run(argv, cwd=ROOT).returncode
        except OSError as e:
            error = f"{name}: `{' '.join(argv)}` cannot start: {e}"
            break
        if code != 0:
            error = f"{name}: `{' '.join(argv)}` exited {code}"
            break
    print(f"gate: {name} {time.monotonic() - start:.0f} s")
    return [error] if error else []


def timeouts(listed: dict[str, dict], *, part: str = "") -> str:
    """The allowlisted tests' own slow-timeouts, as a nextest tool config."""
    name = f"budgets.{part}.toml" if part else "budgets.toml"
    junit = f"junit.{part}.xml" if part else "junit.xml"
    path = os.path.join(ROOT, "target", "gate", name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(f'[profile.gate.junit]\npath = "{junit}"\n\n')
        for test_name, t in listed.items():
            binary, test = test_name.split(" ", 1)
            f.write("[[profile.gate.overrides]]\n")
            f.write(f"filter = '''binary({binary}) & test(={test})'''\n")
            f.write(f'slow-timeout = {{ period = "{t["seconds"]}s", terminate-after = 1 }}\n\n')
    return path


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout


def node(*args: str) -> str:
    return subprocess.run(["node", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


@cache
def flow_inputs() -> tuple[str, ...]:
    """The paths under `.flow/` the keys read."""
    script = ("import('./scripts/ci-key.mjs').then(({ SUITES }) => console.log("
              "Object.values(SUITES).flatMap(s => s.inputs).join('\\n')))")
    return tuple(p for p in node("-e", script).splitlines() if p.startswith(".flow/"))


def dirty() -> list[str]:
    """What a key built from the commit would not see."""
    status = git("status", "--porcelain", "--untracked-files=all", "--no-renames")
    return read_by_keys([line[3:].strip('"') for line in status.splitlines()])


def read_by_keys(paths: list[str]) -> list[str]:
    return [path for path in paths if not path.startswith(".flow/") or path in flow_inputs()]


def receipt_path(suite: str, key: str) -> str:
    return os.path.join(RECEIPTS if suite in RUST or suite in DEVICE else OWN_RECEIPTS, f"{suite}.{key}")


def receipt(suite: str, key: str) -> list[str]:
    """A receipt's lines: the run it came from, the seconds on the clock and a device
    part's processor seconds. A part's receipt without the last is none: the budget needs them."""
    try:
        with open(receipt_path(suite, key)) as f:
            lines = f.read().splitlines()
    except FileNotFoundError:
        return []
    return [] if suite in DEVICE and len(lines) < 3 else lines


def remove_receipt(suite: str, key: str) -> None:
    with contextlib.suppress(FileNotFoundError):
        os.remove(receipt_path(suite, key))


def device_seconds(kept: dict[str, list[str]], line: int) -> float:
    """What the device parts with a receipt took together, over however many runs."""
    return sum(float(lines[line]) for part in DEVICE if (lines := kept[part]))


@cache
def started_on() -> str:
    """The commit the keys were read from."""
    return git("rev-parse", "HEAD").strip()


def write_receipt(suite: str, key: str, *seconds: float) -> list[str]:
    """Keeps a pass and gives its receipt's lines; none when the files are no longer
    those of the commit the run started on: other checkouts skip the suite on this word."""
    moved = dirty() or read_by_keys(git("diff", "--name-only", started_on(), "HEAD").splitlines())
    if moved:
        print(f"gate: {suite} passed and is not kept, changed since the start: {', '.join(moved)}")
        return []
    lines = [f"{started_on()[:12]}, {time.strftime('%F %T')}, {ROOT}", *map(str, seconds)]
    path = receipt_path(suite, key)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    own = f"{path}.{os.getpid()}.tmp"
    with open(own, "w") as f:
        f.write("".join(f"{line}\n" for line in lines))
    os.replace(own, path)
    return lines


ENFORCED_TARGET = "x86_64-unknown-linux-gnu"


def recorded_env() -> dict[str, str]:
    env = dict(os.environ)
    env["CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER"] = os.path.join(ROOT, "scripts", "gate_test.py")
    env["NEXTEST_EXPERIMENTAL_RECORD"] = "1"
    # A driver cache at its 1 GB default keeps no new shader, so after a shader
    # change each fresh context recompiles: 166 s against 7 s for one test (fn-320).
    # Its own directory, since an application at the default limit wipes a shared
    # cache grown past it. A cache the caller configured is left as it is.
    if not {"__GL_SHADER_DISK_CACHE_PATH", "__GL_SHADER_DISK_CACHE_SIZE"} & env.keys():
        # The driver makes no directory it is named, and then caches nothing.
        cache = os.path.join(ROOT, "target", "gate", "shader-cache")
        os.makedirs(cache, exist_ok=True)
        env["__GL_SHADER_DISK_CACHE_PATH"] = cache
        env["__GL_SHADER_DISK_CACHE_SIZE"] = str(4 << 30)
    return env


def latest_run() -> str | None:
    """The id of the run nextest recorded last."""
    out = subprocess.run([binary(), "nextest", "store", "list", "--user-config-file", USER_CONFIG],
                         cwd=ROOT, capture_output=True, text=True, env=recorded_env()).stdout
    for line in out.splitlines():
        if "*latest" in line:
            return line.split()[0]
    return None


def green_suites(suites: list[str], expected: dict[str, set[str]]) -> list[str]:
    """The suites whose every listed test reported, none failed. nextest also
    exits 100 on a cancelled run, whose report holds only the tests that ended."""
    reported: set[str] = set()
    red: set[str] = set()
    for suite in ET.parse(JUNIT).getroot().iter("testsuite"):
        package = suite.get("name", "").split("::")[0]
        if int(suite.get("failures", "1")) or int(suite.get("errors", "1")):
            red.add(package)
        reported |= {f"{case.get('classname')} {case.get('name')}" for case in suite.iter("testcase")}
    def ran_whole(package: str) -> bool:
        return bool(expected.get(package)) and expected[package] <= reported and package not in red
    return [s for s in suites if all(ran_whole(p) for p in RUST[s])]


def children_seconds() -> float:
    """The processor seconds, user and system, of every command that has ended."""
    used = resource.getrusage(resource.RUSAGE_CHILDREN)
    return used.ru_utime + used.ru_stime


def run_rust(suites: list[str], budgets: str, expected: dict[str, set[str]]) -> tuple[list[str], float, float]:
    """The suites in one pool, the last failed set first: the suites that came
    out green, and the pool's seconds on the clock and of the processor."""
    packages = tuple(p for s in suites for p in RUST[s])
    common = ["--no-fail-fast", "--user-config-file", USER_CONFIG, "--tool-config-file", f"gate:{budgets}",
              "-E", f"not ({PICTURES})"]
    if os.path.exists(FAILED_RUN):
        run_id = open(FAILED_RUN).read().strip()
        print(f"gate: rerunning the failed set of run {run_id} first")
        code = subprocess.run(nextest("run", "-R", run_id, *common, packages=packages),
                              cwd=ROOT, env=recorded_env()).returncode
        if code == TESTS_FAILED:
            return [], 0.0, 0.0
    if os.path.exists(JUNIT):
        os.remove(JUNIT)
    # Some packages alone have other features than the workspace, so another build.
    subprocess.run(nextest("list", packages=packages), cwd=ROOT, stdout=subprocess.DEVNULL)
    start, before = time.monotonic(), children_seconds()
    code = subprocess.run(nextest("run", *common, packages=packages), cwd=ROOT, env=recorded_env()).returncode
    clock, work = time.monotonic() - start, children_seconds() - before
    if code == 0 and os.path.exists(FAILED_RUN):
        os.remove(FAILED_RUN)
    if code == TESTS_FAILED:
        run_id = latest_run()
        if run_id:
            os.makedirs(os.path.dirname(FAILED_RUN), exist_ok=True)
            with open(f"{FAILED_RUN}.tmp", "w") as f:
                f.write(run_id)
            os.replace(f"{FAILED_RUN}.tmp", FAILED_RUN)
    return (green_suites(suites, expected) if code in (0, TESTS_FAILED) else []), clock, work


def queued(argv: list[str], *asks: str, threads: int = 4) -> list[str]:
    """`argv` as a job of the desk's queue."""
    return [QUEUE, *asks, "--threads", str(threads), "--", *argv]


# A part's exit code when the card no longer answered after it, passed or not.
CARD_GONE = 75
# What a part asks the queue for: 4 GB of memory, over a highest peak of 3.1
# in over 200 runs, and 3 GB of the card, over a highest peak of 2.4. The part
# that times frames shares the card while growing and settling and takes quiet
# windows only around its timed frames when `telperion-heavy` supports `quiet`;
# older scripts keep `--card` alone.
PART_ASKS = ("4", "--share", "--gpu", "3")
TIMED_ASKS = ("4", "--card")
TIMES = os.path.join(ROOT, "target", "gate", "times")
# Shared parts queued at once and per-part Rayon threads: 4 parts × 2 threads
# fills the card while keeping simultaneous thread count (8 vs 24 at 6 × 4) and
# SMT/driver contention inside the 1,020 processor-second device budget.
DEVICE_JOBS = 4
PART_THREADS = 2


@cache
def queue_supports_quiet() -> bool:
    """Whether the installed `telperion-heavy` supports `quiet --seconds N`."""
    try:
        out = subprocess.run([QUEUE, "--help"], capture_output=True, text=True, timeout=5)
    except (OSError, subprocess.SubprocessError):
        return False
    return "quiet --seconds" in (out.stdout + out.stderr)


def junit_path(part: str = "") -> str:
    return os.path.join(os.path.dirname(JUNIT), f"junit.{part}.xml") if part else JUNIT


def times_path(part: str = "") -> str:
    return os.path.join(os.path.dirname(TIMES), f"times.{part}") if part else TIMES


def processor_seconds(path: str = TIMES) -> float:
    """What the commands of a part's shell used, from its `times`: user and system."""
    with open(path) as f:
        found = re.findall(r"(\d+)m([\d.]+)s", f.read())
    if len(found) != 4:
        raise ValueError(f"{path} does not hold the four times of the part's shell")
    return sum(int(m) * 60 + float(s) for m, s in found)


def _stop_active(active: dict[str, tuple[subprocess.Popen, list[str], str | None]]) -> set[str]:
    """Terminate running child process groups, wait for all, and return which were signalled."""
    signalled: set[str] = set()
    for part, (proc, _, _) in active.items():
        if proc.poll() is None:
            signalled.add(part)
            with contextlib.suppress(ProcessLookupError, OSError):
                os.killpg(proc.pid, signal.SIGTERM)
    deadline = time.monotonic() + 5.0
    for proc, _, _ in active.values():
        remaining = max(0.0, deadline - time.monotonic())
        try:
            proc.wait(timeout=remaining)
        except subprocess.TimeoutExpired:
            with contextlib.suppress(ProcessLookupError, OSError):
                os.killpg(proc.pid, signal.SIGKILL)
            with contextlib.suppress(OSError):
                proc.wait()
    return signalled


def _cleanup_paths(paths: list[str]) -> None:
    for path in paths:
        with contextlib.suppress(FileNotFoundError):
            os.remove(path)


def _flush_output(path: str | None) -> None:
    if not path:
        return
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            while chunk := f.read(65536):
                sys.stdout.write(chunk)
        sys.stdout.flush()
    except FileNotFoundError:
        pass


def _start_part(part: str, ask: list[str], listed: dict[str, dict], *, capture: bool):
    """Spawn one device part in its own process group. Returns (proc, temp_paths, out_path, junit, times)."""
    env = recorded_env()
    if part == TIMED:
        budgets_file = timeouts(listed)
        junit_file, times_file = JUNIT, TIMES
        _cleanup_paths([junit_file])
        run = nextest("run", *DEVICE[part][1], "--no-fail-fast", "--user-config-file", USER_CONFIG,
                      "--tool-config-file", f"gate:{budgets_file}")
        use_quiet = queue_supports_quiet()
        asks = PART_ASKS if use_quiet else TIMED_ASKS
        if use_quiet:
            env["TELPERION_QUIET"] = "1"
        # One job, so the question does not wait in the queue again.
        both = (f"{shlex.join(run)}; code=$?; LC_ALL=C; times > {shlex.quote(times_file)}; "
                f"{shlex.join(ask)} || exit {CARD_GONE}; exit $code")
        temps: list[str] = []
    else:
        budgets_file = timeouts(listed, part=part)
        junit_file, times_file = junit_path(part), times_path(part)
        _cleanup_paths([junit_file, times_file])
        env["GATE_BUDGETS"] = budgets_file
        env["GATE_TIMES"] = times_file
        run = nextest("run", *DEVICE[part][1], "--no-fail-fast", "--user-config-file", USER_CONFIG)
        asks = PART_ASKS
        # Per-part paths travel in env so work_key() keeps slices pooled for RAM.
        both = (f'{shlex.join(run)} --tool-config-file "gate:$GATE_BUDGETS"; '
                f'code=$?; LC_ALL=C; times > "$GATE_TIMES"; '
                f'{shlex.join(ask)} || exit {CARD_GONE}; exit $code')
        temps = [budgets_file, junit_file, times_file]
    out_path = os.path.join(os.path.dirname(TIMES), f"out.{part}") if capture else None
    part_threads = 4 if part == TIMED else PART_THREADS
    if out_path:
        temps.append(out_path)
        with open(out_path, "wb") as out_fh:
            proc = subprocess.Popen(queued(["sh", "-c", both], *asks, threads=part_threads), cwd=ROOT, env=env,
                                    stdout=out_fh, stderr=subprocess.STDOUT, start_new_session=True)
    else:
        proc = subprocess.Popen(queued(["sh", "-c", both], *asks, threads=part_threads), cwd=ROOT, env=env,
                                start_new_session=True)
    return proc, temps, out_path, junit_file, times_file


def run_device(parts: list[str], keys: dict[str, str], kept: dict[str, list[str]], listed: dict[str, dict]) -> list[str]:
    """Runs device parts as card jobs of their own, queuing shared parts concurrently
    while keeping `TIMED` alone, with each passing receipt in `kept`; what failed. All
    name the whole workspace, as the listing did, so none builds while it holds the card."""
    ask = nextest("run", "--run-ignored", "only", "-E", "test(=a_graphics_card_answers)")
    if subprocess.run(queued(ask, "2", "--share", "--gpu", "1"), cwd=ROOT, env=recorded_env()).returncode:
        return ["the graphics card, which did not answer"]
    batches: list[list[str]] = []
    for part in parts:
        if part == TIMED:
            batches.append([part])
        elif batches and batches[-1][0] != TIMED:
            batches[-1].append(part)
        else:
            batches.append([part])
    failed: set[str] = set()
    active: dict[str, tuple[subprocess.Popen, list[str], str | None]] = {}
    meta: dict[str, tuple[str, str]] = {}
    interrupted = [0]
    prev_handlers = {}

    def on_signal(signum, _frame):
        interrupted[0] = signum

    def finish(part: str, rc: int, temps: list[str], out_path: str | None, junit_file: str, times_file: str) -> bool:
        try:
            _flush_output(out_path)
            if rc == CARD_GONE:
                return True
            if rc:
                failed.add(part)
                return False
            try:
                clock = float(ET.parse(junit_file).getroot().get("time", "0"))
                work = processor_seconds(times_file)
            except (OSError, ET.ParseError, ValueError) as e:
                print(f"gate: {part}: {e}", file=sys.stderr)
                failed.add(part)
                return False
            kept[part] = write_receipt(part, keys[part], clock, work)
            if kept[part]:
                print(f"gate: {part} passed and kept, {clock:.0f} s, {work:.0f} processor seconds")
            return False
        finally:
            _cleanup_paths(temps)

    for sig in (signal.SIGTERM, signal.SIGINT):
        prev_handlers[sig] = signal.signal(sig, on_signal)
    try:
        for batch in batches:
            if interrupted[0]:
                break
            capture = len(batch) > 1
            pending = list(batch)
            while (pending or active) and not interrupted[0]:
                done = [(part, rc) for part in batch
                        if part in active and (rc := active[part][0].poll()) is not None]
                if done:
                    card_gone = False
                    for part, rc in done:
                        _, temps, out_path = active.pop(part)
                        junit_file, times_file = meta.pop(part)
                        if finish(part, rc, temps, out_path, junit_file, times_file):
                            card_gone = True
                    if card_gone:
                        signalled = _stop_active(active)
                        for part in [p for p in batch if p in active]:
                            proc, temps, out_path = active.pop(part)
                            junit_file, times_file = meta.pop(part)
                            terminated = proc.returncode < 0 or proc.returncode in (
                                128 + signal.SIGTERM,
                                128 + signal.SIGKILL,
                            )
                            if part not in signalled or not terminated:
                                finish(part, proc.returncode, temps, out_path, junit_file, times_file)
                            else:
                                _cleanup_paths(temps)
                        return [p for p in parts if p in failed] + ["the graphics card, which stopped answering"]
                    continue
                if pending and len(active) < DEVICE_JOBS:
                    part = pending.pop(0)
                    proc, temps, out_path, junit_file, times_file = _start_part(
                        part, ask, listed, capture=capture)
                    active[part] = (proc, temps, out_path)
                    meta[part] = (junit_file, times_file)
                    continue
                time.sleep(0.02)
    finally:
        if active:
            _stop_active(active)
            for _, temps, _ in active.values():
                _cleanup_paths(temps)
            active.clear()
        for sig, handler in prev_handlers.items():
            signal.signal(sig, handler)
    if interrupted[0] == signal.SIGINT:
        raise KeyboardInterrupt
    if interrupted[0]:
        signal.signal(interrupted[0], signal.SIG_DFL)
        os.kill(os.getpid(), interrupted[0])
    return [p for p in parts if p in failed]


# The settings that change what cargo builds or how a test runs and draws, beside
# those the crates read by name. Not a cache's place, nor the thread counts, which
# the queue sets for one half and not for the other: they change its speed.
SETTINGS = re.compile(r"RUSTC|RUSTFLAGS|RUSTUP_TOOLCHAIN|CARGO_(BUILD_(?!JOBS)|ENCODED|PROFILE|TARGET|UNSTABLE)"
                      r"|CC$|CFLAGS|CXXFLAGS|WGPU_|VK_|GLIBC_TUNABLES|MALLOC_")
THREADS = {"RAYON_NUM_THREADS", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS"}


@cache
def surroundings() -> str:
    """What two checkouts of one commit can differ in: the settings, and cargo's
    own configuration files, which it reads from every folder above."""
    source = subprocess.run(["git", "grep", "-h", "env::var", "HEAD", "--", "crates"],
                            cwd=ROOT, capture_output=True, text=True).stdout
    named = set(re.findall(r'env::var(?:_os)?\("(\w+)"', source)) - THREADS
    found = sorted(f"{k}={v}" for k, v in os.environ.items() if k in named or SETTINGS.match(k))
    home = os.environ.get("CARGO_HOME") or os.path.expanduser("~/.cargo")
    above = [os.path.join(folder, ".cargo") for folder in (ROOT, *map(str, Path(ROOT).parents))]
    for folder in dict.fromkeys([*above, home]):  # home is often one of the folders above
        for name in ("config.toml", "config"):
            with contextlib.suppress(FileNotFoundError, NotADirectoryError), open(os.path.join(folder, name)) as f:
                found.append(f.read())
    return "\n".join(found)


def card_and_driver() -> str:
    try:
        return subprocess.run(["nvidia-smi", "--query-gpu=name,driver_version", "--format=csv,noheader"],
                              capture_output=True, text=True).stdout
    except OSError:
        return ""


def local_key(key: str, card: str = "") -> str:
    """A Rust suite's key for this machine: CI's key; the budgets, the runner and
    this script, which CI does not read; the surroundings; and for a device part
    the card and its driver."""
    objects = git("rev-parse", *[f"HEAD:{path}" for path in LOCAL_INPUTS])
    return f"{key}-{hashlib.sha256(repr((objects, surroundings(), card)).encode()).hexdigest()[:12]}"


def own_unit() -> str:
    try:
        with open("/proc/self/cgroup") as f:
            return os.path.basename(f.read().strip())
    except OSError:  # a Mac has no units
        return "none"


def stand_aside() -> None:
    """As a job of the queue the device half only waits for its parts, jobs of
    their own. scripts/gpu-row.mjs, which times frames once no other job runs,
    knows by this mark not to wait for it."""
    unit = own_unit()
    if unit.startswith("telperion-heavy-"):
        mark = Path(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), f"{unit}.row-waiting")
        mark.touch()
        atexit.register(mark.unlink, missing_ok=True)


def only_run(half: str):
    """This checkout's lock on `half`, held until the process ends; without it,
    another run's name. Two would write the same report and receipts."""
    path = os.path.join(ROOT, "target", "gate", f"{half}.lock")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    held = open(path, "a+")
    try:
        fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        held.seek(0)
        return None, held.read().strip()
    held.truncate(0)
    print(f"pid {os.getpid()}, unit {own_unit()}, started {time.strftime('%F %T')}", file=held, flush=True)
    return held, ""


# How the run ended, for its last line: 1 until `main` returns, so an error that
# stops it early ends its log like any other failure.
OUTCOME = {"code": 1}


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(line_buffering=True)
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", default="master")
    parser.add_argument("--full", action="store_true", help="ignore the receipts and run every suite")
    parser.add_argument("--device", action="store_true", help="run the device parts, and only them")
    args = parser.parse_args()
    atexit.register(lambda: print(f"gate: exit {OUTCOME['code']}"))
    if args.device and not shutil.which(QUEUE):
        print(f"gate: no {QUEUE} to queue the device parts with; docs/heavy-queue.md installs it", file=sys.stderr)
        return 1
    half = "device" if args.device else "rest"
    held, other = only_run(half)
    if not held:
        print(f"gate: this checkout's {half} half already runs: {other}", file=sys.stderr)
        return 1
    if args.device:
        stand_aside()
        os.environ.setdefault("TELPERION_HEAVY_SINCE", str(time.time()))
    found = dirty()
    if found:
        print("gate: the keys read the commit; commit or remove first:\n  " + "\n  ".join(found), file=sys.stderr)
        return 1
    started_on()
    keys = {suite: local_key(node("scripts/ci-key.mjs", suite)) for suite in RUST}
    keys["node"] = keys["package"] = node("scripts/ci-key.mjs", "node")
    card = card_and_driver()
    drawn = {suite: local_key(node("scripts/ci-key.mjs", suite), card) for suite, _ in DEVICE.values()}
    keys |= {part: drawn[suite] for part, (suite, _) in DEVICE.items()}
    # Read once: another checkout may write or remove a receipt at any time.
    kept = {suite: receipt(suite, key) for suite, key in keys.items()}
    running = []
    for suite, key in keys.items():
        if args.device != (suite in DEVICE):
            continue
        if args.full:
            # A run that fails must not leave an earlier green receipt behind it.
            remove_receipt(suite, key)
            kept[suite] = []
        if kept[suite]:
            print(f"gate: {suite} skipped, green receipt {key} from {kept[suite][0]}")
        else:
            print(f"gate: {suite} runs, key {key}")
            running.append(suite)
    rust = [suite for suite in RUST if suite in running]
    parts = [part for part in DEVICE if part in running]
    listed = entries(open(os.path.join(ROOT, BUDGETS)).read())
    errors = shrinks_only(args.base) + doc_tests()
    if rust or parts:
        missing = nextest_at_its_pin()
        if missing:
            print(missing, file=sys.stderr)
            return 1
        before = time.monotonic()
        problems, expected, targets = stale(listed, args.device)
        errors += problems
        print(f"gate: build and listing {time.monotonic() - before:.0f} s")
        unenforced = [t for t in targets if t != ENFORCED_TARGET]
        if unenforced or not targets:
            shown = ", ".join(unenforced) if unenforced else f"{platform.system()} {platform.machine()}"
            print(
                f"gate: per-test memory limit (scripts/gate_test.py) is not enforced for "
                f"{shown} (only {ENFORCED_TARGET})"
            )
    if "package" in running and not errors:
        package = ci_check(*PACKAGE)
        errors += package
        if not package:
            write_receipt("package", keys["package"])
    if errors:
        print("gate: before the run\n  " + "\n  ".join(errors), file=sys.stderr)
        return 1
    failed = []
    if rust:
        green, clock, work = run_rust(rust, timeouts(listed), expected)
        print(f"gate: the test run {clock:.0f} s, {work:.0f} processor seconds against {TOTAL}")
        after = ci_check(*NO_GEOMETRY) if "rust-core" in rust else []
        if work > TOTAL:
            print(f"gate: {work - TOTAL:.0f} processor seconds over its budget of {TOTAL}", file=sys.stderr)
            failed.append("the test run's budget")
            green = []
        for suite in rust:
            if suite in green and not (suite == "rust-core" and after):
                write_receipt(suite, keys[suite])
            else:
                failed.append(suite)
    if "node" in running:
        after = ci_check(*NODE)
        if after:
            failed.append("node")
        else:
            write_receipt("node", keys["node"])
    if parts:
        failed = run_device(parts, keys, kept, listed)
    # What has none yet may have one now, from the other half or another checkout.
    kept = {suite: kept[suite] or receipt(suite, key) for suite, key in keys.items()}
    drawn_for = device_seconds(kept, 2)
    if args.device:
        print(f"gate: the device parts {device_seconds(kept, 1):.0f} s, {drawn_for:.0f} processor seconds "
              f"against {DEVICE_TOTAL}")
    if drawn_for > DEVICE_TOTAL:
        failed.append("the device parts' budget; --device --full measures it again")
    without = [suite for suite in keys if suite not in failed and not kept[suite]]
    if without:
        print("gate: did not run: " + ", ".join(without), file=sys.stderr)
    if failed:
        print("gate: failed: " + ", ".join(failed), file=sys.stderr)
        return 1
    if without:
        print("gate: not green yet", file=sys.stderr)
        return 2
    print("gate: green")
    print("gate: CI jobs not run here (.github/workflows/tests.yml):")
    for job, cmd in CI_NOT_RUN:
        print(f"  {job}: {cmd}")
    return 0


if __name__ == "__main__":
    OUTCOME["code"] = main()
    sys.exit(OUTCOME["code"])
