#!/usr/bin/env python3
"""Counts the instructions of building trees. They repeat on a machine other work
is using, where clock times do not:

  cargo build --release -p telperion-core --example tree_cost
  python3 scripts/count_instructions.py TREE... [--binary NEW] [--against OLD]

A TREE is a preset, `norway-spruce`; with a seed, `norway-spruce:7`; with a file
of rows laid over it, `norway-spruce+rows.json`. The example grows and meshes it
once, one stage after the other, and its line gives the millions of instructions
that process ran. `--against` takes the example built from another commit, copied
aside first, and adds its count and the difference in percent. A commit older
than the example builds with the file copied in.

Count the `release` build, which is what ships: `ci` cuts the code into parts, and
where it cuts moved the count by 1 % between two commits that ship as fast.

Linux on x86-64 only, by the kernel's `perf_event_open`. Where the kernel
refuses the counter the command says so and fails; it never times instead.
"""
import argparse
import ctypes
import os
import platform
import struct
import subprocess
import sys
from pathlib import Path

EXAMPLE = Path(__file__).resolve().parent.parent / "target/release/examples/tree_cost"
SYSCALL = 298  # perf_event_open on x86-64
HARDWARE, INSTRUCTIONS = 0, 1
# disabled | inherit | exclude_kernel | exclude_hv | enable_on_exec
FLAGS = 1 | 1 << 1 | 1 << 5 | 1 << 6 | 1 << 12
ENABLED_AND_RUNNING = 1 | 1 << 1  # read beside the count: its times wanted and had


def counter() -> int:
    """A counter of this process's children, from their `exec` on."""
    if (platform.system(), platform.machine()) != ("Linux", "x86_64"):
        sys.exit("count: perf_event_open is asked on Linux on x86-64 only")
    attributes = struct.pack("IIQQQQQ", HARDWARE, 128, INSTRUCTIONS, 0, 0, ENABLED_AND_RUNNING, FLAGS)
    libc = ctypes.CDLL(None, use_errno=True)
    found = libc.syscall(SYSCALL, attributes.ljust(128, b"\0"), 0, -1, -1, 0)
    if found < 0:
        level = Path("/proc/sys/kernel/perf_event_paranoid")
        sys.exit(f"count: the kernel refused perf_event_open: {os.strerror(ctypes.get_errno())}"
                 f" (perf_event_paranoid is {level.read_text().strip() if level.exists() else 'absent'})")
    return found


def instructions(binary: Path, tree: str) -> int:
    named, _, rows = tree.partition("+")
    preset, _, seed = named.partition(":")
    own = counter()
    try:
        built = subprocess.run([binary, preset, seed or "1", *filter(None, [rows])],
                               env={**os.environ, "RAYON_NUM_THREADS": "1"})
        count, enabled, running = struct.unpack("QQQ", os.read(own, 24))
    finally:
        os.close(own)
    if built.returncode:
        sys.exit(f"count: {binary} did not build {tree}: it ended with {built.returncode}")
    if not count or running < enabled:
        sys.exit(f"count: perf_event_open counted only part of {tree}; another program uses the counters")
    return count


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("trees", nargs="+", metavar="TREE")
    parser.add_argument("--binary", type=Path, default=EXAMPLE)
    parser.add_argument("--against", type=Path)
    args = parser.parse_args()
    for binary in filter(None, (args.binary, args.against)):
        if not os.access(binary, os.X_OK):
            sys.exit(f"count: no program at {binary}; build the example first")
    for tree in args.trees:
        new = instructions(args.binary.resolve(), tree)
        line = f"{tree}  {new / 1e6:.1f} M"
        if args.against:
            old = instructions(args.against.resolve(), tree)
            line += f"  against {old / 1e6:.1f} M  {100 * (new / old - 1):+.3f} %"
        print(line, flush=True)


if __name__ == "__main__":
    main()
