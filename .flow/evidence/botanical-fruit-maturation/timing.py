"""Paired idle-RTX ABBA. Run through telperion-heavy with the base binary path."""
import json
from pathlib import Path
from statistics import median
import subprocess
import sys
import time

raw = Path(__file__).parent / "raw"
base, head = sys.argv[1], "target/ci/examples/headless"
def sample(label, binary, family=None):
    report = raw / f"{label}.json"
    if "--resume" in sys.argv and label.startswith("pair") and report.exists():
        previous = json.loads(report.read_text())
        if previous["verdict"] == "valid":
            return previous["total_p50_ms"]
        assert previous["verdict"] == "contended"
        report.rename(report.with_suffix(f".contended-{time.time_ns()}.json"))
    command = [binary, "--preset", "yoshino-cherry", "--seed", "1",
               "--size", "1024x1024", "--no-figure", "--out", str(raw / f"{label}.png"),
               "--timing", str(report)]
    if family:
        command.extend(["--family", str(raw / f"{family}.json")])
    subprocess.run(command, check=True)
    result = json.loads(report.read_text())
    if result["verdict"] != "valid":
        sys.exit(f"{label} {result['verdict']}. Resume with --resume when idle.")
    return result["total_p50_ms"]

quiet = 0
for _ in range(100):
    state = subprocess.check_output(["nvidia-smi", "--query-gpu=utilization.gpu,power.draw,clocks.gr,memory.used",
                                     "--format=csv,noheader,nounits"], text=True)
    print("GPU utilization, power, clock, memory", state, flush=True)
    quiet = quiet + 1 if int(state.split(",")[0]) <= 12 else 0
    if quiet == 3:
        break
    time.sleep(2)
else:
    sys.exit("GPU busy. Defer formal run.")
confirm = "--confirm" in sys.argv
sample("confirm-warmup" if confirm else "warmup", head)
a, b = [], []
for i in (range(5, 25) if confirm else range(5)):
    for j, binary in enumerate([base, head, head, base]):
        (a if binary == base else b).append(sample(f"pair{i}-{j}", binary))
print("Base", a, "candidate", b, "median delta %", 100 * (median(b) / median(a) - 1), flush=True)
if confirm:
    for i in range(5):
        for j in range(4):
            report = json.loads((raw / f"pair{i}-{j}.json").read_text())
            (a if j in [0,3] else b).append(report["total_p50_ms"])
    print("Aggregate", median(a), median(b), "delta %", 100 * (median(b)/median(a)-1), flush=True)
    sys.exit(0)
for tree in ["apple", "citrus", "rowan", "cannonball", "jabuticaba"]:
    for state in ["before", "after"]:
        sample(f"time-{tree}-{state}", base if state == "before" else head, f"{tree}-{state}")
