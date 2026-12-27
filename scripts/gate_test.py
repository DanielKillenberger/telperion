#!/usr/bin/env python3
"""The tests' target runner: runs one test process and fails a test whose peak
resident memory passes GATE_MIB, 4 GiB where it is not set. nextest runs each
test in its own process, so the process's peak is the test's. GitHub's jobs
(.github/actions/nextest) and `scripts/gate.py` set it.
"""
import os
import resource
import signal
import subprocess
import sys


def main() -> int:
    cmd = sys.argv[1:]
    if "--list" in cmd:
        os.execv(cmd[0], cmd)
    code = subprocess.call(cmd)
    if code < 0:
        signal.signal(-code, signal.SIG_DFL)
        os.kill(os.getpid(), -code)
    test = f"{os.path.basename(cmd[0]).rsplit('-', 1)[0]} {cmd[cmd.index('--exact') + 1] if '--exact' in cmd else ''}"
    kib, limit = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss, int(os.environ.get("GATE_MIB", "4096"))
    report = os.environ.get("GATE_REPORT")
    if report:
        with open(report, "a") as f:
            f.write(f"{test}\t{kib // 1024}\n")
    if code == 0 and kib > limit * 1024:
        print(f"memory: {test} peaked at {kib / 1024:.1f} MiB, over the {limit} MiB of scripts/gate_test.py", file=sys.stderr)
        return 1
    return code


if __name__ == "__main__":
    sys.exit(main())
