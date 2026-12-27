#!/usr/bin/env python3
"""The tests that need a graphics card, before a pull request is merged:

  python3 scripts/gate.py [--full]

Everything else is GitHub's Tests run on the pull request's head. GitHub has no
card, and a test that finds none skips and passes, so these run here: the render
crate in parts and the tuning harness's pictures, two parts side by side, and
then, alone, the part that times frames. The card is asked before the first part
and after each one; where it stops answering, the run fails and starts no other.

A part keeps a receipt once it passed, in `~/.local/state/telperion-gate/receipts/`
for every checkout, under its `scripts/ci-key.mjs` key and what else shapes a run
(`local_key`). A part with a receipt is skipped, so a stopped or failed run goes
on where it stopped; `--full` starts over. The keys read the commit, so a dirty
tree is refused, by name, except for `.flow/` files no key reads.

A test is stopped at 120 s and fails over its memory (`gate_test.py`); the parts
together fail over `TOTAL` processor seconds. `CARGO_NEXTEST` names the nextest
binary, which must be CI's pin. The last line of every run is `gate: exit N`, so
a log says how a detached run ended.
"""
import argparse
import atexit
import contextlib
import fcntl
import hashlib
import os
import re
import shlex
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from functools import cache
from pathlib import Path
import xml.etree.ElementTree as ET

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The parts together, in processor seconds of their tests, as their receipts say.
# They share the card and the desk with other jobs, which lengthen their time on
# the clock and not the work they do: 770 with the drivers' shader cache empty,
# alone or beside a second run, and 540 with it full (24 Dec 2026). 1.25 x the
# 770, rounded up to the minute.
TOTAL = 1020

NEXTEST = "0.9.145"
INSTALL = f"cargo install cargo-nextest --version {NEXTEST} --locked"

# The render crate in even parts, its tests that time frames, and the tuning
# harness's pictures, each with its suite in `ci-key.mjs` and its nextest arguments.
PARTS = 12
TIMED = "rust-render-timing"
TIMES_FRAMES = "test(/^timing::/) | test(/^forest::cost_tests::/)"
# The slowest of the render crate's tests that ask no card. GitHub runs them.
UNDRAWN = " | ".join(("test(=forest::curve_arena::tests::cut::no_cut_crosses_a_grown_trunks_last_span)",
                      "test(=forest::foliage_select::tests::a_conifer_shoot_keeps_its_cover_at_every_step_and_between_them)",
                      "test(=forest::landscape::stand::tests::slope_root_retraction_keeps_every_root_within_3cm_of_valley_terrain)"))
DRAWN = {
    **{f"rust-render-{n}-of-{PARTS}": ("rust-render", ["-E", f"package(telperion-render) & not ({TIMES_FRAMES} | {UNDRAWN})", "--partition", f"slice:{n}/{PARTS}"])
       for n in range(1, PARTS + 1)},
    TIMED: ("rust-render", ["-E", f"package(telperion-render) & ({TIMES_FRAMES})"]),
    "rust-tune-pictures": ("rust-tune", ["-E", "package(telperion-tune) & binary(pictures)"]),
}
# The parts drawn side by side, at four threads each.
SIDE_BY_SIDE = 2
# A part's exit code when the card no longer answered after it, passed or not.
CARD_GONE = 75
# How nextest ends when a build failed and when a test did.
BUILD_FAILED, TEST_FAILED = 101, 100

RECEIPTS = os.path.join(os.environ.get("XDG_STATE_HOME") or os.path.expanduser("~/.local/state"),
                        "telperion-gate", "receipts")
OWN = os.path.join(ROOT, "target", "gate")
REPORTS = os.path.join(ROOT, "target", "nextest", "gate")
# The settings that change what cargo builds or how a test runs and draws, beside
# those the crates read by name. Not a cache's place, nor the thread counts: they
# change its speed.
SETTINGS = re.compile(r"RUSTC|RUSTFLAGS|RUSTUP_TOOLCHAIN|CARGO_(BUILD_(?!JOBS)|ENCODED|PROFILE|TARGET|UNSTABLE)"
                      r"|CC$|CFLAGS|CXXFLAGS|WGPU_|VK_|GLIBC_TUNABLES|MALLOC_")
THREADS = {"RAYON_NUM_THREADS", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS"}  # four each, whatever the caller set


def binary() -> str:
    return os.environ.get("CARGO_NEXTEST", "cargo-nextest")


def nextest(*args: str) -> list[str]:
    """All name the whole workspace, so that only the first one builds."""
    return [binary(), "nextest", *args, "--cargo-profile", "ci", "--workspace", "--profile", "gate"]


def nextest_at_its_pin() -> str | None:
    """Why the nextest here is not CI's pin, in one line; None when it is."""
    try:
        out = subprocess.run([binary(), "nextest", "--version"], capture_output=True, text=True)
    except OSError:
        return f"gate: no cargo-nextest at {binary()!r}; install it: {INSTALL}"
    words = out.stdout.split()
    if out.returncode != 0 or len(words) < 2 or words[1] != NEXTEST:
        found = words[1] if len(words) > 1 else "an unreadable version"
        return f"gate: cargo-nextest {found}, not {NEXTEST}; install it: {INSTALL}"
    return None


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


def read_by_keys(paths: list[str]) -> list[str]:
    return [path for path in paths if not path.startswith(".flow/") or path in flow_inputs()]


def dirty() -> list[str]:
    """What a key built from the commit would not see."""
    status = git("status", "--porcelain", "--untracked-files=all", "--no-renames")
    return read_by_keys([line[3:].strip('"') for line in status.splitlines()])


@cache
def started_on() -> str:
    """The commit the keys were read from."""
    return git("rev-parse", "HEAD").strip()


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


@cache
def card_and_driver() -> str:
    try:
        return subprocess.run(["nvidia-smi", "--query-gpu=name,driver_version", "--format=csv,noheader"],
                              capture_output=True, text=True).stdout
    except OSError:
        return ""


def local_key(suite: str) -> str:
    """The suite's key on this machine: CI's, this script, which CI does not
    read, the surroundings, and the card with its driver."""
    beside = hashlib.sha256(repr((git("rev-parse", "HEAD:scripts/gate.py"), surroundings(), card_and_driver())).encode()).hexdigest()[:12]
    return f"{node('scripts/ci-key.mjs', suite)}-{beside}"


def receipt_path(part: str, key: str) -> str:
    return os.path.join(RECEIPTS, f"{part}.{key}")


def receipt(part: str, key: str) -> list[str]:
    """A receipt's lines: the run it came from, and the part's seconds on the
    clock and of the processor."""
    try:
        with open(receipt_path(part, key)) as f:
            return f.read().splitlines()
    except FileNotFoundError:
        return []


def write_receipt(part: str, key: str, *seconds: float) -> list[str]:
    """Keeps a pass and gives its receipt's lines; none when the files are no longer
    those of the commit the run started on: other checkouts skip the part on this word."""
    moved = dirty() or read_by_keys(git("diff", "--name-only", started_on(), "HEAD").splitlines())
    if moved:
        print(f"gate: {part} passed and is not kept, changed since the start: {', '.join(moved)}")
        return []
    lines = [f"{started_on()[:12]}, {time.strftime('%F %T')}, {ROOT}", *map(str, seconds)]
    path = receipt_path(part, key)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    own = f"{path}.{os.getpid()}.tmp"
    with open(own, "w") as f:
        f.write("".join(f"{line}\n" for line in lines))
    os.replace(own, path)
    return lines


def drawing_env() -> dict[str, str]:
    env = dict(os.environ)
    env["CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER"] = os.path.join(ROOT, "scripts", "gate_test.py")
    # A driver cache at its 1 GB default keeps no new shader, so after a shader
    # change each fresh context recompiles: 166 s against 7 s for one test (fn-320).
    # A directory of the gates' own, since an application at the default limit wipes a shared
    # cache grown past it. A cache the caller configured is left as it is.
    if not {"__GL_SHADER_DISK_CACHE_PATH", "__GL_SHADER_DISK_CACHE_SIZE"} & env.keys():
        # The driver makes no directory it is named, and then caches nothing.
        shaders = os.path.join(os.path.dirname(RECEIPTS), "shaders")
        os.makedirs(shaders, exist_ok=True)
        env["__GL_SHADER_DISK_CACHE_PATH"] = shaders
        env["__GL_SHADER_DISK_CACHE_SIZE"] = str(4 << 30)
    # The driver keeps shaders by the program's name, and each of our seventy test
    # programs made the same ones anew: 22 s for a first forest, 0.4 s when found
    # under one name (27 Dec 2026).
    env.setdefault("__GL_SHADER_DISK_CACHE_APP_NAME", "telperion")
    return env


def reports_to(part: str) -> str:
    """A nextest tool config that names the part's own report."""
    path = os.path.join(OWN, f"report.{part}.toml")
    with open(path, "w") as f:
        f.write(f'[profile.gate.junit]\npath = "{part}.xml"\n')
    return path


def processor_seconds(path: str) -> float:
    """What the commands of a part's shell used, from its `times`: user and system."""
    with open(path) as f:
        found = re.findall(r"(\d+)m([\d.]+)s", f.read())
    if len(found) != 4:
        sys.exit(f"gate: {path} does not hold the four times of the part's shell")
    return sum(int(m) * 60 + float(s) for m, s in found)


def said_while_running(command: list[str], env: dict[str, str]) -> tuple[int, str]:
    """How a command ended and what it said, passed on line by line."""
    lines = []
    with subprocess.Popen(command, cwd=ROOT, env=env, text=True, errors="replace",
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as run:
        for line in run.stdout:
            sys.stdout.write(line)
            lines.append(line)
    return run.returncode, "".join(lines)


def failed_build(said: str) -> str:
    """The build that failed, by its crate and target; shows the compiler's first error."""
    said = re.sub(r"\x1b\[[\d;]*m", "", said)
    first = re.search(r"^error(\[\w+\])?: .+(\n.+)*", said, re.MULTILINE)
    if first:
        print(f"gate: the build failed, first with:\n{first[0]}")
    named = re.findall(r"could not compile `([^`]+)`( \([^)]*\))?", said)
    named += re.findall(r"custom build command for `([^`\s]+)[^`]*`()", said)
    return "the build of " + (", ".join(dict.fromkeys(map("".join, named))) or "the workspace")


def draw(parts: list[str], keys: dict[str, str], kept: dict[str, list[str]]) -> list[str]:
    """Runs the parts, with their receipts in `kept`; what failed."""
    env = drawing_env()
    ask = nextest("run", "--run-ignored", "only", "-E", "test(=headless::a_graphics_card_answers)")
    code, said = said_while_running(ask, env)
    if code == BUILD_FAILED:
        return [failed_build(said)]
    if code:
        return ["the graphics card, which did not answer" if code == TEST_FAILED
                else f"nextest, which ended with {code} before the card was asked"]
    failed, gone = [], []

    def run_part(part: str) -> None:
        if gone:
            return
        report, times = os.path.join(REPORTS, f"{part}.xml"), os.path.join(OWN, f"times.{part}")
        with contextlib.suppress(FileNotFoundError):
            os.remove(report)
        run = nextest("run", *DRAWN[part][1], "--no-fail-fast", "--tool-config-file", f"gate:{reports_to(part)}")
        both = (f"{shlex.join(run)}; code=$?; LC_ALL=C; times > {shlex.quote(times)}; "
                f"[ $code = {BUILD_FAILED} ] && exit $code; "
                f"{shlex.join(ask)}; card=$?; [ $card = {TEST_FAILED} ] && exit {CARD_GONE}; "
                f"[ $card = 0 ] || exit $card; exit $code")
        ended = subprocess.run(["sh", "-c", both], cwd=ROOT, env=env, text=True, errors="replace",
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        sys.stdout.write(ended.stdout)
        if ended.returncode == CARD_GONE:
            gone.append("the graphics card, which stopped answering")
        elif ended.returncode == BUILD_FAILED:
            gone.append(failed_build(ended.stdout))
        elif ended.returncode:
            failed.append(part)
        # A pass counts for nothing once the card went, though it answered this part
        # again: its tests may have skipped meanwhile.
        if not ended.returncode and not gone:
            clock, work = float(ET.parse(report).getroot().get("time", "0")), processor_seconds(times)
            kept[part] = write_receipt(part, keys[part], clock, work)
            if kept[part]:
                sys.stdout.write(f"gate: {part} passed and kept, {clock:.0f} s, {work:.0f} processor seconds\n")

    with ThreadPoolExecutor(SIDE_BY_SIDE) as pool:
        list(pool.map(run_part, [part for part in parts if part != TIMED]))
    if TIMED in parts:
        run_part(TIMED)
    return [part for part in parts if part in failed] + gone[:1]


def only_run():
    """This checkout's lock, held until the process ends; without it, another
    run's name. Two would write the same reports and receipts."""
    os.makedirs(OWN, exist_ok=True)
    held = open(os.path.join(OWN, "lock"), "a+")
    try:
        fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        held.seek(0)
        return None, held.read().strip()
    held.truncate(0)
    print(f"pid {os.getpid()}, started {time.strftime('%F %T')}", file=held, flush=True)
    return held, ""


# How the run ended, for its last line: 1 until `main` returns, so an error that
# stops it early ends its log like any other failure.
OUTCOME = {"code": 1}


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(line_buffering=True)
    parser = argparse.ArgumentParser()
    parser.add_argument("--full", action="store_true", help="ignore the receipts and draw every part")
    # The command as it was until 27 Dec 2026, when there was another half.
    parser.add_argument("--device", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    atexit.register(lambda: print(f"gate: exit {OUTCOME['code']}"))
    held, other = only_run()
    if not held:
        print(f"gate: this checkout already runs one: {other}", file=sys.stderr)
        return 1
    os.environ.update(dict.fromkeys(THREADS, "4"))
    found = dirty()
    if found:
        print("gate: the keys read the commit; commit or remove first:\n  " + "\n  ".join(found), file=sys.stderr)
        return 1
    missing = nextest_at_its_pin()
    if missing:
        print(missing, file=sys.stderr)
        return 1
    started_on()
    suites = {suite: local_key(suite) for suite in {suite for suite, _ in DRAWN.values()}}
    keys = {part: suites[suite] for part, (suite, _) in DRAWN.items()}
    if args.full:
        # A run that fails must not leave an earlier green receipt behind it.
        for part, key in keys.items():
            with contextlib.suppress(FileNotFoundError):
                os.remove(receipt_path(part, key))
    kept = {part: receipt(part, key) for part, key in keys.items()}
    for part, lines in kept.items():
        print(f"gate: {part} " + (f"skipped, green receipt from {lines[0]}" if lines else "runs"))
    parts = [part for part, lines in kept.items() if not lines]
    failed = draw(parts, keys, kept) if parts else []
    clock, work = (sum(float(lines[line]) for lines in kept.values() if lines) for line in (1, 2))
    print(f"gate: the parts {clock:.0f} s, {work:.0f} processor seconds against {TOTAL}")
    if work > TOTAL:
        failed.append("the parts' budget; --full measures it again")
    without = [part for part in keys if part not in failed and not kept[part]]
    if without:
        print("gate: without a receipt: " + ", ".join(without), file=sys.stderr)
    if failed:
        print("gate: failed: " + ", ".join(failed), file=sys.stderr)
    if failed or without:
        return 1
    print("gate: green, the tests that draw")
    return 0


if __name__ == "__main__":
    OUTCOME["code"] = main()
    sys.exit(OUTCOME["code"])
